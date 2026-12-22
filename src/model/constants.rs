/// Bit flags encoded into channel feature bitmasks.
pub mod features {
    /// Channel delivers events as an HTTP chunked NDJSON stream.
    pub const CHAN_CHUNKED_STREAM: u32 = 1 << 0;
}

/// Negotiable channel protocol names.
pub mod protocols {
    /// HTTP long-polled newline-delimited JSON event stream (v1).
    pub const HTTP_STREAM_NDJSON_V1: &str = "HTTP_STREAM_NDJSON_V1";
}