use chrono::{DateTime, Utc};
use rand::RngExt;
use rand::distr::Alphanumeric;
use serde::{Deserialize, Serialize};

/// Event envelope delivered as a single NDJSON line when reading a channel.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct EventDto {
    /// Logical stream identifier within the channel (serialized as `sid`).
    #[serde(rename = "sid")]
    pub stream_id: String,
    /// Unique event identifier used for client-side deduplication (serialized as `eid`).
    #[serde(rename = "eid")]
    pub event_id: String,
    /// UTC timestamp assigned when the event was created (serialized as `ts`).
    #[serde(rename = "ts")]
    pub timestamp: DateTime<Utc>,
    /// Arbitrary JSON payload for the event.
    pub body: serde_json::Value,
}

impl EventDto {
    /// Creates a new event for `stream_id` with a random 23-character
    /// alphanumeric `event_id` and the current UTC timestamp.
    pub fn new(
        stream_id: String,
        body: serde_json::Value,
    ) -> Self {
        Self {
            stream_id,
            event_id: rand::rng()
                .sample_iter(&Alphanumeric)
                .take(23)
                .map(char::from)
                .collect(),
            timestamp: Utc::now(),
            body,
        }
    }
}
