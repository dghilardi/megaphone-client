/// Channel and stream subscription parameters returned by a
/// [`crate::client::MegaphoneClient`] initializer callback.
pub struct StreamSpec {
    /// Consumer channel address returned by the broker on channel creation.
    pub channel: String,
    /// Logical stream IDs to subscribe to on `channel` (for example, `"progress"`).
    pub streams: Vec<String>,
}