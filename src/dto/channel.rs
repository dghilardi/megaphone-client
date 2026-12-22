use std::collections::{HashMap, HashSet};
use std::str::FromStr;

use anyhow::anyhow;
use serde::{Deserialize, Serialize};

/// Request body for `POST /create`.
#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all="camelCase")]
pub struct ChannelCreateReqDto {
    /// Protocols supported by the client, sorted by preference (first is preferred).
    #[serde(default)]
    pub protocols: Vec<String>,
}

/// Response body returned by `POST /create`.
#[derive(Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct ChannelCreateResDto {
    /// Deprecated channel identifier; use [`Self::producer_address`] and [`Self::consumer_address`].
    #[deprecated(since = "0.10.0", note = "use producer_address and consumer_address instead")]
    #[serde(default)]
    pub channel_id: String,
    /// Backend-only address used to write events into the channel.
    pub producer_address: String,
    /// Client-facing address used to read events from the channel via `/read/{consumer_address}`.
    pub consumer_address: String,
    /// Deprecated virtual agent name; now embedded in the channel addresses.
    #[deprecated(since = "0.10.0", note = "agent name is embedded in producer_address and consumer_address")]
    #[serde(default)]
    pub agent_name: String,
    /// Protocols supported by the created channel.
    #[serde(default)]
    pub protocols: Vec<String>,
}

/// Request body for `POST /write-batch`.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteBatchReqDto {
    /// Target producer channel addresses to write into.
    #[serde(alias = "channelIds")]
    pub channels: HashSet<String>,
    /// Ordered list of messages to deliver to each channel.
    pub messages: Vec<ChanMessage>,
}

/// Single message entry in a [`WriteBatchReqDto`].
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ChanMessage {
    /// Logical stream identifier.
    pub stream_id: String,
    /// JSON event payload.
    pub body: serde_json::Value,
}

/// Response body returned by `POST /write-batch`.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteBatchResDto {
    /// Per-channel delivery failures encountered while processing the batch.
    pub failures: Vec<MessageDeliveryFailure>,
}

/// Describes a single failed message delivery within a batch write.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageDeliveryFailure {
    /// Channel address that failed.
    pub channel: String,
    /// Zero-based index of the message in [`WriteBatchReqDto::messages`].
    pub index: usize,
    /// Broker error code, for example `NOT_FOUND`, `TIMEOUT` or `SKIPPED`.
    pub reason: String,
}

/// Request body for `POST /channelsExists`.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChanExistsReqDto {
    /// Channel addresses to check for existence.
    #[serde(alias = "channelIds")]
    pub channels: HashSet<String>,
}

/// Response body returned by `POST /channelsExists`.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChanExistsResDto {
    /// Map from each requested channel address to whether it currently exists.
    pub channels: HashMap<String, bool>,
}

/// Query parameters for listing channels on the management API.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelsListParams {
    /// Reserved for agent selection. The broker currently ignores this field.
    #[serde(default)]
    pub agents: HashSet<String>,
    /// Number of channels to skip.
    #[serde(default)]
    pub skip: usize,
    /// Maximum number of channels to return (defaults to `50`).
    #[serde(default = "default_limit")]
    pub limit: usize,
}

fn default_limit() -> usize {
    50
}

/// Summary of an active channel returned by the management API.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelInfoDto {
    /// Full channel address.
    pub address: String,
    /// Virtual agent identifier owning the channel.
    pub agent_id: String,
}

impl FromStr for ChannelInfoDto {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            address: String::from(s),
            agent_id: s.split('.')
                .next()
                .map(ToString::to_string)
                .ok_or_else(|| anyhow!("Cannot extract agent from {s}"))?,
        })
    }
}