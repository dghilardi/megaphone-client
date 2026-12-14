# Megaphone client library
[![Test Status](https://github.com/dghilardi/megaphone-client/workflows/Tests/badge.svg?event=push)](https://github.com/dghilardi/megaphone-client/actions)
[![Crate](https://img.shields.io/crates/v/megaphone.svg)](https://crates.io/crates/megaphone)
[![API](https://docs.rs/megaphone/badge.svg)](https://docs.rs/megaphone)

Async Rust client to read [Megaphone](https://github.com/dghilardi/megaphone) channels.

**[Documentation](https://dghilardi.github.io/megaphone-website/docs/#sdk-rust)**

## Installation

```toml
[dependencies]
megaphone = { version = "0.10", features = ["client"] }
# Used by the example below
anyhow = "1"
futures = "0.3"
serde = { version = "1", features = ["derive"] }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

## Usage

```rust
use futures::StreamExt;
use megaphone::client::{model::StreamSpec, MegaphoneClient};

#[derive(serde::Deserialize, Debug)]
struct ChatMessage {
    user: String,
    text: String,
}

// Replace with a call to your backend, which creates the channel and returns its consumer address.
async fn join_chat_room() -> anyhow::Result<String> {
    Ok(std::env::var("CONSUMER_ADDRESS")?)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut client = MegaphoneClient::new("http://localhost:3000/read", 100);

    let mut stream = client
        .new_unbounded_stream::<_, anyhow::Error, _, ChatMessage>(|_current_channel| async {
            let consumer_address = join_chat_room().await?;
            Ok(StreamSpec { channel: consumer_address, streams: vec![String::from("main-chat")] })
        })
        .await?;

    while let Some(msg) = stream.next().await {
        println!("{:?}", msg?);
    }
    Ok(())
}
```

The [documentation](https://dghilardi.github.io/megaphone-website/docs/#sdk-rust) covers the channel handshake, single responses and error recovery.
