use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use futures::{Stream, StreamExt};
use http_body_util::{BodyExt, Empty};
use hyper::{StatusCode, Uri};
use hyper_tls::HttpsConnector;
use hyper_util::client::legacy::Client;
use hyper_util::rt::TokioExecutor;
use serde::de::DeserializeOwned;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use tokio::sync::{watch, Mutex};

pub use crate::client::error::{DelayedResponseError, Error};
use crate::client::model::StreamSpec;
use crate::client::utils::circular_buffer::CircularBuffer;
use crate::dto::message::EventDto;

mod error;
/// Request and subscription specification types for [`MegaphoneClient`].
pub mod model;
mod utils;

const MAX_RETRIES: u32 = 3;
const INITIAL_RETRY_DELAY: Duration = Duration::from_millis(250);

struct StreamSubscription {
    stream_id: String,
    tx: UnboundedSender<EventDto>,
}

struct ChannelReader {
    channel: Arc<str>,
    subscriptions: Vec<StreamSubscription>,
    changed: watch::Sender<()>,
}

struct PollingState {
    reader: Option<ChannelReader>,
    event_ids: CircularBuffer<String>,
}

/// Async HTTP long-polling client for reading typed event streams from a
/// Megaphone broker.
///
/// A single `MegaphoneClient` maintains at most one active channel reader at a
/// time and can multiplex multiple logical stream IDs over that channel. When
/// all active stream subscriptions are dropped, the background polling task
/// stops and cancels the in-flight HTTP request.
pub struct MegaphoneClient {
    url: String,
    state: Arc<Mutex<PollingState>>,
}

impl MegaphoneClient {
    /// Creates a new client targeting the broker's read base URL (for example,
    /// `"http://127.0.0.1:3000/read"`).
    ///
    /// `buf_len` sets the capacity of the bounded in-memory ring buffer used
    /// to deduplicate events by `event_id`. Pass `0` to disable deduplication.
    pub fn new(url: &str, buf_len: usize) -> Self {
        Self {
            url: url.to_owned(),
            state: Arc::new(Mutex::new(PollingState {
                reader: None,
                event_ids: CircularBuffer::new(buf_len),
            })),
        }
    }

    /// Reads the channel selected by the initializer and returns a stream of
    /// deserialized messages for the requested logical stream IDs.
    ///
    /// The `initializer` callback receives the currently active consumer
    /// channel address, if any, and should return a [`StreamSpec`] containing
    /// the consumer address to read from and the stream IDs to subscribe to.
    ///
    /// - If `initializer` returns the same channel address that is already
    ///   being polled, the new stream subscriptions are attached to the
    ///   existing reader.
    /// - Selecting a different channel ends the previous subscriptions.
    /// - HTTP 409, 429, 5xx and transport errors are retried up to three
    ///   times after 250 ms, 500 ms and 1 s. A clean poll resets this count.
    ///   A terminal response or exhausted retries ends the stream without
    ///   yielding an error item. Run the initializer again to reconnect.
    /// - Each yielded item is `Result<Message, serde_json::Error>` so
    ///   deserialization failures can be handled per event.
    pub async fn new_unbounded_stream<Initializer, InitErr, Fut, Message>(
        &mut self,
        initializer: Initializer,
    ) -> Result<impl Stream<Item = Result<Message, serde_json::error::Error>>, InitErr>
    where
        Initializer: Fn(Option<String>) -> Fut,
        InitErr: From<Error>,
        Fut: Future<Output = Result<StreamSpec, InitErr>>,
        Message: DeserializeOwned,
    {
        let rx = self.initialize_stream(initializer).await?;
        let stream = tokio_stream::wrappers::UnboundedReceiverStream::new(rx)
            .map(|msg| serde_json::from_value(msg.body));
        Ok(stream)
    }

    /// Subscribes via `initializer` and waits for a single deserialized event,
    /// then drops the subscription.
    ///
    /// Useful for request/response workflows where the backend responds
    /// asynchronously over a Megaphone channel. Returns an error if
    /// initialization fails, the channel closes before any matching event
    /// arrives, or the event body cannot be deserialized into `Message`.
    pub async fn delayed_response<Initializer, InitErr, Fut, Message>(
        &mut self,
        initializer: Initializer,
    ) -> Result<Message, DelayedResponseError>
    where
        Initializer: Fn(Option<String>) -> Fut,
        InitErr: From<Error> + ToString,
        Fut: Future<Output = Result<StreamSpec, InitErr>>,
        Message: DeserializeOwned,
    {
        let mut rx = self
            .initialize_stream(initializer)
            .await
            .map_err(|err| DelayedResponseError::InitializationError(err.to_string()))?;

        let event = rx
            .recv()
            .await
            .ok_or(DelayedResponseError::MissingResponse)?;

        serde_json::from_value(event.body)
            .map_err(|err| DelayedResponseError::DeserializationError(err.to_string()))
    }

    async fn initialize_stream<Initializer, InitErr, Fut>(
        &mut self,
        initializer: Initializer,
    ) -> Result<UnboundedReceiver<EventDto>, InitErr>
    where
        Initializer: Fn(Option<String>) -> Fut,
        InitErr: From<Error>,
        Fut: Future<Output = Result<StreamSpec, InitErr>>,
    {
        let previous = self
            .state
            .lock()
            .await
            .reader
            .as_ref()
            .map(|reader| reader.channel.to_string());
        let spec = initializer(previous).await?;
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let subscriptions = spec
            .streams
            .into_iter()
            .map(|stream_id| StreamSubscription {
                stream_id,
                tx: tx.clone(),
            });
        let mut state = self.state.lock().await;

        if let Some(reader) = state
            .reader
            .as_mut()
            .filter(|reader| reader.channel.as_ref() == spec.channel)
        {
            reader.subscriptions.extend(subscriptions);
            reader.changed.send_replace(());
            return Ok(rx);
        }

        let url = format!("{}/{}", self.url.trim_end_matches('/'), spec.channel);
        let uri = url.parse().map_err(|_| Error::InvalidUrl { url })?;
        let channel: Arc<str> = spec.channel.into();
        let (changed, updates) = watch::channel(());
        state.reader = Some(ChannelReader {
            channel: channel.clone(),
            subscriptions: subscriptions.collect(),
            changed,
        });
        let state = self.state.clone();

        tokio::spawn(async move {
            tokio::select! {
                _ = Self::poll(uri, &state, &channel) => {}
                _ = Self::stop_when_unused(&state, &channel, updates) => {}
            }
            let mut state = state.lock().await;
            if state
                .reader
                .as_ref()
                .is_some_and(|reader| Arc::ptr_eq(&reader.channel, &channel))
            {
                state.reader = None;
            }
        });
        Ok(rx)
    }

    async fn stop_when_unused(
        state: &Mutex<PollingState>,
        channel: &Arc<str>,
        mut updates: watch::Receiver<()>,
    ) {
        loop {
            let senders = {
                let mut state = state.lock().await;
                let Some(reader) = state
                    .reader
                    .as_mut()
                    .filter(|reader| Arc::ptr_eq(&reader.channel, channel))
                else {
                    return;
                };
                reader.subscriptions.retain(|sub| !sub.tx.is_closed());
                if reader.subscriptions.is_empty() {
                    state.reader = None;
                    return;
                }
                reader
                    .subscriptions
                    .iter()
                    .map(|sub| sub.tx.clone())
                    .collect::<Vec<_>>()
            };

            tokio::select! {
                _ = updates.changed() => {}
                _ = futures::future::join_all(senders.iter().map(UnboundedSender::closed)) => {}
            }
        }
    }

    async fn poll(uri: Uri, state: &Mutex<PollingState>, channel: &Arc<str>) {
        let client = Client::builder(TokioExecutor::new())
            .build::<_, Empty<bytes::Bytes>>(HttpsConnector::new());
        let mut failures = 0;
        loop {
            let mut response = match client.get(uri.clone()).await {
                Ok(response) if response.status().is_success() => response,
                Ok(response) => {
                    let status = response.status();
                    log::warn!("HTTP {status} reading channel");
                    if (status == StatusCode::CONFLICT
                        || status == StatusCode::TOO_MANY_REQUESTS
                        || status.is_server_error())
                        && Self::retry(&mut failures).await
                    {
                        continue;
                    }
                    break;
                }
                Err(err) => {
                    log::warn!("Error reading channel - {err}");
                    if Self::retry(&mut failures).await {
                        continue;
                    }
                    break;
                }
            };

            let mut pending = Vec::new();
            let mut interrupted = false;
            while let Some(frame) = response.body_mut().frame().await {
                match frame {
                    Ok(frame) => {
                        if let Ok(bytes) = frame.into_data() {
                            for fragment in bytes.split_inclusive(|byte| *byte == b'\n') {
                                pending.extend_from_slice(fragment);
                                if pending.ends_with(b"\n") {
                                    Self::deliver(&pending, state, channel).await;
                                    pending.clear();
                                }
                            }
                        }
                    }
                    Err(err) => {
                        log::warn!("Error in received chunk - {err}");
                        interrupted = true;
                        break;
                    }
                }
            }
            if !interrupted {
                failures = 0;
            } else if !Self::retry(&mut failures).await {
                break;
            }
        }
    }

    async fn retry(failures: &mut u32) -> bool {
        if *failures >= MAX_RETRIES {
            return false;
        }
        tokio::time::sleep(INITIAL_RETRY_DELAY * (1 << *failures)).await;
        *failures += 1;
        true
    }

    async fn deliver(line: &[u8], state: &Mutex<PollingState>, channel: &Arc<str>) {
        if line.iter().all(u8::is_ascii_whitespace) {
            return;
        }
        let event: EventDto = match serde_json::from_slice(line) {
            Ok(event) => event,
            Err(err) => {
                log::warn!("Error deserializing event - {err}");
                return;
            }
        };
        let mut state = state.lock().await;
        let Some(reader) = state
            .reader
            .as_ref()
            .filter(|reader| Arc::ptr_eq(&reader.channel, channel))
        else {
            return;
        };
        if state.event_ids.contains(&event.event_id) {
            return;
        }
        for sub in reader
            .subscriptions
            .iter()
            .filter(|sub| sub.stream_id == event.stream_id)
        {
            let _ = sub.tx.send(event.clone());
        }
        state.event_ids.push(event.event_id);
    }
}
