# Megaphone client library
[![Test Status](https://github.com/dghilardi/megaphone-client/workflows/Tests/badge.svg?event=push)](https://github.com/dghilardi/megaphone-client/actions)
[![Crate](https://img.shields.io/crates/v/megaphone.svg)](https://crates.io/crates/megaphone)
[![API](https://docs.rs/megaphone/badge.svg)](https://docs.rs/megaphone)

Client library that can be used to subscribe to megaphone channels

## Polling and recovery

The client assembles NDJSON lines across HTTP frames and starts another request
after a normal poll ends. Transport failures and HTTP 409, 429 and 5xx are
retried up to three consecutive times with exponential backoff. HTTP 404 and
other terminal failures close the channel's streams. To recover an expired
channel, run the application's channel handshake again. Dropping the last
subscription cancels the active request. A deduplication buffer size of zero
disables deduplication.
