//! Facts: the subset of the envelope needed so far
//! (`schemas/facts/envelope.schema.json`).

use alloc::collections::BTreeMap;
use alloc::string::String;
use serde::Serialize;

/// Entity identifier: 64-bit unsigned integer (`specs/noyau/entites.md`, EN-E01).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(transparent)]
pub struct EntityId(pub u64);

/// Message parameters by name. A `BTreeMap`, never a hashed map: iteration
/// order is deterministic (`docs/decisions/2026-11-21-noyau-no-std.md`, D2).
pub type MessageParams = BTreeMap<String, String>;

/// Envelope `kind` of a fact. Only the kinds written so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactKind {
    World,
}

/// Typed payload: one variant per fact type and version.
///
/// Serialized (`untagged`) as the bare payload object of the schema in
/// `schemas/facts/`: the fact type and version travel in the envelope, not here.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum FactPayload {
    /// `logbook.entry.recorded` v1.
    LogbookEntryRecorded {
        logbook: EntityId,
        /// Identity of the author: entity id of the robot or of the character.
        author: EntityId,
        message_id: String,
        params: MessageParams,
    },
    /// `vessel.departure.occurred` v1: fact of the world, written by the world engine.
    VesselDepartureOccurred {
        vessel: EntityId,
        /// Identifier of the base the vessel left.
        base: String,
    },
}

impl FactPayload {
    /// Fact type name (`domain.object.past_verb`).
    pub fn fact_type(&self) -> &'static str {
        match self {
            FactPayload::LogbookEntryRecorded { .. } => "logbook.entry.recorded",
            FactPayload::VesselDepartureOccurred { .. } => "vessel.departure.occurred",
        }
    }

    pub fn type_version(&self) -> u32 {
        match self {
            FactPayload::LogbookEntryRecorded { .. }
            | FactPayload::VesselDepartureOccurred { .. } => 1,
        }
    }

    pub fn kind(&self) -> FactKind {
        match self {
            FactPayload::LogbookEntryRecorded { .. }
            | FactPayload::VesselDepartureOccurred { .. } => FactKind::World,
        }
    }

    /// Whether the schema of this type lists `world-engine` in `x-emitters`.
    #[cfg(feature = "test-support")]
    pub fn is_emitted_by_world_engine(&self) -> bool {
        matches!(self, FactPayload::VesselDepartureOccurred { .. })
    }
}

/// A recorded fact. Fields are private-by-API: the log only hands out `&Fact`,
/// so a recorded fact is never modified (JI-I1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fact {
    pub(crate) id: String,
    pub(crate) tick: u64,
    pub(crate) sequence: u32,
    pub(crate) executor: Option<EntityId>,
    pub(crate) causation: Option<String>,
    pub(crate) payload: FactPayload,
}

impl Fact {
    /// `<region>-t<tick, 15 digits>-<sequence, 8 digits>`.
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn tick(&self) -> u64 {
        self.tick
    }
    /// Order number within the tick, starting at 0.
    pub fn sequence(&self) -> u32 {
        self.sequence
    }
    /// Entity that performed the action, if any.
    pub fn executor(&self) -> Option<EntityId> {
        self.executor
    }
    /// Identifier of the fact that caused this one, if any (`causation_id`).
    pub fn causation(&self) -> Option<&str> {
        self.causation.as_deref()
    }
    pub fn payload(&self) -> &FactPayload {
        &self.payload
    }
    pub fn fact_type(&self) -> &'static str {
        self.payload.fact_type()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_serializes_as_the_bare_schema_object() {
        let mut params = MessageParams::new();
        params.insert(String::from("base"), String::from("B1"));
        let payload = FactPayload::LogbookEntryRecorded {
            logbook: EntityId(1),
            author: EntityId(3),
            message_id: String::from("takeoff"),
            params,
        };
        let json = serde_json::to_string(&payload).unwrap();
        assert_eq!(
            json,
            r#"{"logbook":1,"author":3,"message_id":"takeoff","params":{"base":"B1"}}"#
        );
    }
}
