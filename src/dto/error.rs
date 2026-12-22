use serde::{Deserialize, Serialize};

/// Error response body returned by the Megaphone broker HTTP API.
#[derive(Deserialize, Serialize)]
pub struct ErrorDto {
    /// Machine-readable error code.
    pub code: String,
    /// Human-readable error description.
    pub message: String,
}

