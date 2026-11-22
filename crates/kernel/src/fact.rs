//! Facts: the subset of the envelope needed so far
//! (`schemas/facts/envelope.schema.json`).

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Serialize;

use crate::registry::SystemCategory;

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

/// Owner of a vessel: a character or an organisation, exactly one of the two
/// (MCD-7). Serialized as `{"character": id}` or `{"organisation": id}`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Owner {
    Character(EntityId),
    Organisation(EntityId),
}

/// A component of a system, as carried by `vessel.registration.completed`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ComponentSpec {
    pub component: EntityId,
    /// Initial state: the one of the vessel type recipe.
    pub state: String,
}

/// A system of a vessel, as carried by `vessel.registration.completed`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SystemSpec {
    pub system: EntityId,
    pub category: SystemCategory,
    pub components: Vec<ComponentSpec>,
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
    /// `place.creation.completed` v1: creation fact (`CreationFact`).
    PlaceCreationCompleted {
        place: EntityId,
        /// CONTENIR_LIEU (0,1): absent for a place that is not inside another.
        #[serde(skip_serializing_if = "Option::is_none")]
        enclosing_place: Option<EntityId>,
        reason: String,
    },
    /// `character.creation.completed` v1.
    CharacterCreationCompleted {
        character: EntityId,
        /// SE_TROUVER_PERSONNAGE (1,1).
        place: EntityId,
        reason: String,
    },
    /// `vessel.registration.completed` v1.
    VesselRegistrationCompleted {
        vessel: EntityId,
        owner: Owner,
        vessel_type: String,
        /// CONSTITUER_LIEU (1,1): the place the vessel constitutes.
        place: EntityId,
        /// AMARRER: the vessel is created moored here (MCD-8).
        moored_at: EntityId,
        permanent_identity: String,
        name: String,
        flag: String,
        systems: Vec<SystemSpec>,
        reason: String,
    },
    /// `logbook.creation.completed` v1.
    LogbookCreationCompleted {
        logbook: EntityId,
        /// DÉTENIR_DROITS (1,1).
        rights_holder: EntityId,
        /// PLACER_ORIGINAL (1,1).
        original_vessel: EntityId,
        reason: String,
    },
    /// `robot.creation.completed` v1.
    RobotCreationCompleted {
        robot: EntityId,
        /// SERVIR_JOURNAL (1,1).
        logbook: EntityId,
        /// SE_TROUVER_ROBOT (1,1).
        place: EntityId,
        /// ÉQUIPER_ROBOT (1,1): the fact creates the interface port.
        interface_port: EntityId,
        interface_type: String,
        reason: String,
    },
}

impl FactPayload {
    /// Fact type name (`domain.object.past_verb`).
    pub fn fact_type(&self) -> &'static str {
        match self {
            FactPayload::LogbookEntryRecorded { .. } => "logbook.entry.recorded",
            FactPayload::VesselDepartureOccurred { .. } => "vessel.departure.occurred",
            FactPayload::PlaceCreationCompleted { .. } => "place.creation.completed",
            FactPayload::CharacterCreationCompleted { .. } => "character.creation.completed",
            FactPayload::VesselRegistrationCompleted { .. } => "vessel.registration.completed",
            FactPayload::LogbookCreationCompleted { .. } => "logbook.creation.completed",
            FactPayload::RobotCreationCompleted { .. } => "robot.creation.completed",
        }
    }

    /// Every type written so far is at version 1.
    pub fn type_version(&self) -> u32 {
        1
    }

    /// Every type written so far has kind `world`.
    pub fn kind(&self) -> FactKind {
        FactKind::World
    }

    /// Whether this is one of the five creation facts.
    pub fn is_creation(&self) -> bool {
        matches!(
            self,
            FactPayload::PlaceCreationCompleted { .. }
                | FactPayload::CharacterCreationCompleted { .. }
                | FactPayload::VesselRegistrationCompleted { .. }
                | FactPayload::LogbookCreationCompleted { .. }
                | FactPayload::RobotCreationCompleted { .. }
        )
    }

    /// Whether the schema of this type lists `world-engine` in `x-emitters`.
    #[cfg(feature = "test-support")]
    pub fn is_emitted_by_world_engine(&self) -> bool {
        self.is_creation() || matches!(self, FactPayload::VesselDepartureOccurred { .. })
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
