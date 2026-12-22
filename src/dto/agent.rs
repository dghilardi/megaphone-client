use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Summary of a virtual agent managed by a broker instance.
#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct VirtualAgentItemDto {
    /// Virtual agent name.
    pub name: String,
    /// UTC timestamp when the virtual agent entered its current state.
    pub since: DateTime<Utc>,
    /// Whether the virtual agent is still in its warmup period.
    pub warming_up: bool,
    /// Current replication/piping mode of the virtual agent.
    pub mode: VirtualAgentModeDto,
    /// Number of active channels currently held by this virtual agent.
    pub channels_count: usize,
}

/// Operating mode of a virtual agent on a broker instance.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VirtualAgentModeDto {
    /// Primary owner of channels for this virtual agent.
    Master,
    /// Replica receiving replicated channel traffic.
    Replica,
    /// Forwarding channel traffic to another broker during migration.
    Piped,
}

/// Request body for adding a virtual agent via the management API.
#[derive(Serialize, Deserialize)]
pub struct AddVirtualAgentReqDto {
    /// Name of the virtual agent to create.
    pub name: String,
}

/// Request body for piping a virtual agent to another broker.
#[derive(Serialize, Deserialize)]
pub struct PipeVirtualAgentReqDto {
    /// Name of the virtual agent to pipe.
    pub name: String,
    /// Target broker gRPC endpoint.
    pub target: String,
}

/// Generic success payload returned by broker write and management endpoints.
#[derive(Serialize, Deserialize)]
pub struct BasicOutcomeDto {
    /// Outcome status value.
    pub status: OutcomeStatus,
}

impl BasicOutcomeDto {
    /// Returns a [`BasicOutcomeDto`] with [`OutcomeStatus::Ok`].
    pub fn ok() -> Self {
        Self {
            status: OutcomeStatus::Ok,
        }
    }
}

/// Status value used in [`BasicOutcomeDto`].
#[derive(Serialize, Deserialize)]
#[serde(rename_all="SCREAMING_SNAKE_CASE")]
pub enum OutcomeStatus {
    /// Operation completed successfully.
    Ok,
}