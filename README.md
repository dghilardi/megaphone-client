[![Megaphone](https://dghilardi.github.io/megaphone-website/brand/v1/readme.png)](https://dghilardi.github.io/megaphone-website/)

# Megaphone for Rust

[![Test Status](https://github.com/dghilardi/megaphone-client/workflows/Tests/badge.svg?event=push)](https://github.com/dghilardi/megaphone-client/actions)
[![Crate](https://img.shields.io/crates/v/megaphone.svg)](https://crates.io/crates/megaphone)
[![API](https://docs.rs/megaphone/badge.svg)](https://docs.rs/megaphone)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/dghilardi/megaphone-client/blob/main/LICENSE)

Async Rust client for reading typed event streams from a [Megaphone](https://github.com/dghilardi/megaphone) broker over HTTP long polling. Without the `client` feature, this crate provides the shared protocol DTOs and feature models.

[Rust guide](https://dghilardi.github.io/megaphone-website/docs/#sdk-rust) · [docs.rs](https://docs.rs/megaphone/) · [Crates.io](https://crates.io/crates/megaphone) · [Source](https://github.com/dghilardi/megaphone-client) · [Issues](https://github.com/dghilardi/megaphone-client/issues)

## Installation

Add `megaphone` with the `client` feature enabled:

```toml
[dependencies]
megaphone = { version = "0.10", features = ["client"] }
# Used by the quick start below
anyhow = "1"
futures = "0.3"
serde = { version = "1", features = ["derive"] }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

## Quick start

Start a local broker in one terminal:

```sh
docker run --rm -p 127.0.0.1:3000:3000 \
  -e MEGAPHONE_AGENT=main \
  -e MEGAPHONE_AGENT_WARMUP_SECS=0 \
  -e MEGAPHONE_ALLOW_CONSUMER_WRITE=false \
  dghila/megaphone:0.11.4
```

In a second terminal, save this as `src/main.rs` in your Cargo project and run `cargo build` before creating the channel. Unread channels can expire during the first build.

```rust
use futures::StreamExt;
use megaphone::client::{model::StreamSpec, MegaphoneClient};

#[derive(serde::Deserialize, Debug)]
struct Progress {
    percent: u8,
}

// Replace with a call to your backend, which creates the channel, keeps the
// producer address, and returns the consumer address to authorized clients.
async fn join_job_updates() -> anyhow::Result<String> {
    Ok(std::env::var("CONSUMER_ADDRESS")?)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut client = MegaphoneClient::new("http://127.0.0.1:3000/read", 100);

    let mut stream = client
        .new_unbounded_stream::<_, anyhow::Error, _, Progress>(|_current_channel| async {
            let consumer_address = join_job_updates().await?;
            Ok(StreamSpec {
                channel: consumer_address,
                streams: vec![String::from("progress")],
            })
        })
        .await?;

    if let Some(update) = stream.next().await {
        let progress = update?;
        println!("progress: {}%", progress.percent);
    }
    Ok(())
}
```

With curl and jq installed, create a channel and write a job `progress` event to its producer address:

```sh
CHANNEL=$(curl -fsS -X POST http://127.0.0.1:3000/create)
PRODUCER=$(printf '%s' "$CHANNEL" | jq -r .producerAddress)
export CONSUMER_ADDRESS=$(printf '%s' "$CHANNEL" | jq -r .consumerAddress)

curl -fsS -X POST "http://127.0.0.1:3000/write/$PRODUCER/progress" \
  -H 'Content-Type: application/json' \
  -d '{"percent":42}'
cargo run
```

You should see `progress: 42%`.

The [Rust guide](https://dghilardi.github.io/megaphone-website/docs/#sdk-rust) and [API docs](https://docs.rs/megaphone/) cover the backend handshake, single delayed responses, and error recovery.

## Limitations

- **Single active reader per channel**: give each independent reader its own channel. A single `MegaphoneClient` can multiplex multiple logical stream IDs on the same channel.
- **In-memory buffering, no replay**: Megaphone buffers recent events in memory only and provides no replay API. Keep durable job or application state on your backend. If a channel expires, fetch the latest state from your backend and open a new channel.
- **Bounded deduplication**: `MegaphoneClient::new` accepts a deduplication ring-buffer capacity (`0` disables deduplication).
- **Lifecycle**: dropping all active stream subscriptions cancels the underlying HTTP long-poll request.

## License

Licensed under the [MIT License](https://github.com/dghilardi/megaphone-client/blob/main/LICENSE).
