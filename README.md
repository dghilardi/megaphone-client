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

let mut client = MegaphoneClient::new("http://localhost:3000/read", 100);

// Ask your backend for a channel, then return its consumer address.
let mut stream = client
    .new_unbounded_stream::<_, anyhow::Error, _, ChatMessage>(|_current_channel| async {
        let consumer_address = join_chat_room().await?;
        Ok(StreamSpec { channel: consumer_address, streams: vec![String::from("main-chat")] })
    })
    .await?;

while let Some(msg) = stream.next().await {
    println!("{:?}", msg?);
}
```

The [documentation](https://dghilardi.github.io/megaphone-website/docs/#sdk-rust) covers the channel handshake, single responses and error recovery.
