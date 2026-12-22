//! Async Rust client and shared protocol types for
//! [Megaphone](https://dghilardi.github.io/megaphone-website/).
//!
//! Megaphone is a self-hosted HTTP broker that streams backend events to
//! clients over short-lived channels using newline-delimited JSON (NDJSON)
//! over HTTP long polling.
//!
//! # Features
//!
//! - `client`: enables the async `client::MegaphoneClient` for subscribing
//!   to typed event streams over HTTP/HTTPS.
//! - `examples`: enables dependencies required by the crate's example binaries.
//!
//! Without optional features enabled, this crate exposes the shared protocol
//! [`dto`] and [`model`] types used by both brokers and clients.
//!
//! # Example
//!
//! Enable the `client` feature in `Cargo.toml` and subscribe to a stream:
//!
//! ```no_run
//! # #[cfg(feature = "client")]
//! # async fn run() -> anyhow::Result<()> {
//! use futures::StreamExt;
//! use megaphone::client::{model::StreamSpec, MegaphoneClient};
//!
//! #[derive(serde::Deserialize, Debug)]
//! struct Progress {
//!     percent: u8,
//! }
//!
//! let mut client = MegaphoneClient::new("http://127.0.0.1:3000/read", 100);
//! let mut stream = client
//!     .new_unbounded_stream::<_, anyhow::Error, _, Progress>(|_current_channel| async {
//!         Ok(StreamSpec {
//!             channel: std::env::var("CONSUMER_ADDRESS")?,
//!             streams: vec![String::from("progress")],
//!         })
//!     })
//!     .await?;
//!
//! while let Some(update) = stream.next().await {
//!     let progress = update?;
//!     println!("progress: {}%", progress.percent);
//! }
//! # Ok(())
//! # }
//! ```
//!
//! See the [Rust client guide](https://dghilardi.github.io/megaphone-website/docs/#sdk-rust)
//! for backend handshake patterns, channel lifetimes, and error recovery.

/// Shared HTTP API data transfer objects for channels, events, virtual agents, and errors.
pub mod dto;
/// Protocol constants and channel feature bitmasks.
pub mod model;
/// Async HTTP long-polling client for reading Megaphone channels.
#[cfg(feature = "client")]
pub mod client;
