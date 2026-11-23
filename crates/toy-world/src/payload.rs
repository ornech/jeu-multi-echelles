// PROVISIONAL(toy-world): payload of the toy.* facts ; exit: gate G1 passed (see PROVISIONAL.md).
use kernel::{CheckpointData, FactKind, Payload};
use serde::Serialize;

/// Payload of the facts of the toy world. Holders are entity identifiers.
/// Serialized without a tag: the type is in the envelope (`fact_type`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum ToyPayload {
    Transferred {
        from: u64,
        to: u64,
        unit: String,
        amount: u64,
    },
    Created {
        holder: u64,
        unit: String,
        amount: u64,
        reason: String,
    },
    Destroyed {
        holder: u64,
        unit: String,
        amount: u64,
        reason: String,
    },
    Checkpointed {
        world_time_ms: i64,
        region_tick: u64,
        state_hash: String,
    },
}

impl Payload for ToyPayload {
    fn fact_type(&self) -> &'static str {
        match self {
            ToyPayload::Transferred { .. } => "toy.transferred",
            ToyPayload::Created { .. } => "toy.created",
            ToyPayload::Destroyed { .. } => "toy.destroyed",
            ToyPayload::Checkpointed { .. } => "region.checkpointed",
        }
    }
    fn type_version(&self) -> u32 {
        1
    }
    fn kind(&self) -> FactKind {
        match self {
            ToyPayload::Checkpointed { .. } => FactKind::System,
            _ => FactKind::World,
        }
    }
    fn as_checkpoint(&self) -> Option<CheckpointData> {
        match self {
            ToyPayload::Checkpointed {
                world_time_ms,
                region_tick,
                state_hash,
            } => Some(CheckpointData {
                world_time_ms: *world_time_ms,
                region_tick: *region_tick,
                state_hash: state_hash.clone(),
            }),
            _ => None,
        }
    }
    fn checkpoint(data: CheckpointData) -> Self {
        ToyPayload::Checkpointed {
            world_time_ms: data.world_time_ms,
            region_tick: data.region_tick,
            state_hash: data.state_hash,
        }
    }
}
