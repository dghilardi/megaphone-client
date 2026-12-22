use thiserror::Error;

/// Error returned when initializing a [`crate::client::MegaphoneClient`] stream.
#[derive(Error, Debug)]
pub enum Error {
    /// The read URL constructed from the base URL and channel address is not a valid URI.
    #[error("Invalid url '{url}'")]
    InvalidUrl {
        /// The malformed URL that failed to parse.
        url: String,
    },
}

/// Error returned by [`crate::client::MegaphoneClient::delayed_response`].
#[derive(Error, Debug)]
pub enum DelayedResponseError {
    /// The stream initializer failed before polling started.
    #[error("Initialization error - {0}")]
    InitializationError(String),
    /// The channel closed before a matching event was received.
    #[error("Missing response")]
    MissingResponse,
    /// The received event body could not be deserialized into the target type.
    #[error("Deserialization error - {0}")]
    DeserializationError(String),
}