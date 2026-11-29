//! Distress calls (specs/noyau/appels-de-detresse.md): which vessel calls for help, why and
//! since when. A call changes nothing else. Integers only; no value of the world.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};

use serde::Serialize;

use crate::creation::{Entities, EntityKind};
use crate::fact::{EntityId, Fact, FactPayload};
use crate::market::{ComponentFact, as_pairs};
use crate::rule::{DeclaredFact, TypeRef};
use crate::time::TickDuration;

pub(crate) const DECLARED: &str = "vessel.distress.declared";
pub(crate) const CANCELLED: &str = "vessel.distress.cancelled";
/// The flight fact that makes a vessel call.
const EXHAUSTED: &str = "vessel.flight.exhausted";
const VERSION: u32 = 1;

/// The nature a vessel that runs dry declares: a convention between the data and the code, the
/// only nature the component names (DS-I5).
const FUEL_EXHAUSTION: &str = "fuel_exhaustion";

const TICK_MS: i64 = TickDuration::REGION_DEFAULT_MS as i64;

/// Why a definition or a distress fact was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DistressError {
    NatureExists,
    BadDefinition,
    UnknownVessel,
    UnknownNature,
    AlreadyDeclared,
    NoCall,
    /// The type definition of the fact lacks a field the component needs.
    MissingField,
}

impl DistressError {
    /// Refusal code of section 3.6.
    pub fn code(self) -> &'static str {
        match self {
            Self::NatureExists => "distress_nature_exists",
            Self::BadDefinition => "distress_bad_definition",
            Self::UnknownVessel => "distress_unknown_vessel",
            Self::UnknownNature => "distress_unknown_nature",
            Self::AlreadyDeclared => "distress_already_declared",
            Self::NoCall => "distress_none",
            Self::MissingField => "champs_non_conformes",
        }
    }
}

/// A call under way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DistressCall {
    pub vessel: EntityId,
    /// The code of the nature.
    pub nature: i64,
    pub transponder_code: i64,
    /// World time of the declaration.
    pub since_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Nature {
    identifier: String,
    transponder_code: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
struct Call {
    nature: i64,
    since_ms: i64,
}

/// A call the engine owes to a vessel that has just run dry.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Owed {
    tick: u64,
    /// The exhaustion fact.
    cause: String,
    vessel: i64,
    nature: i64,
}

/// The distress calls of a region.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Distress {
    /// By code.
    #[serde(serialize_with = "as_pairs")]
    natures: BTreeMap<i64, Nature>,
    #[serde(serialize_with = "as_pairs")]
    calls: BTreeMap<EntityId, Call>,
    /// Written before anything else, so never pending between two writes.
    #[serde(skip)]
    owed: Option<Owed>,
}

fn field(fact: &DeclaredFact, name: &str) -> Result<i64, DistressError> {
    fact.fields
        .get(name)
        .copied()
        .ok_or(DistressError::MissingField)
}

fn entity(value: i64) -> Option<EntityId> {
    u64::try_from(value).ok().map(EntityId)
}

impl Distress {
    /// The source fact types of the component, which a world with distress natures defines.
    pub fn fact_types() -> [TypeRef; 2] {
        [DECLARED, CANCELLED].map(|name| TypeRef {
            name: name.into(),
            version: VERSION,
        })
    }

    pub(crate) fn is_distress_type(fact: &TypeRef) -> bool {
        Self::fact_types().iter().any(|t| t.name == fact.name)
    }

    /// A world without distress nature holds nothing to hash: its snapshot does not change
    /// (DS-I4).
    pub(crate) fn is_unused(&self) -> bool {
        self.natures.is_empty()
    }

    /// Whether a distress nature not yet recorded is accepted.
    pub(crate) fn check_definition(&self, payload: &FactPayload) -> Result<(), DistressError> {
        let FactPayload::DistressNatureDefined {
            nature,
            code,
            transponder_code,
            ..
        } = payload
        else {
            return Ok(());
        };
        if *code <= 0 || *transponder_code <= 0 {
            return Err(DistressError::BadDefinition);
        }
        if self.natures.contains_key(code) || self.natures.values().any(|n| n.identifier == *nature)
        {
            return Err(DistressError::NatureExists);
        }
        Ok(())
    }

    /// Whether a distress fact is accepted.
    pub(crate) fn check(
        &self,
        fact: &DeclaredFact,
        entities: &Entities,
    ) -> Result<(), DistressError> {
        if fact.fact.version != VERSION || !Self::is_distress_type(&fact.fact) {
            return Ok(());
        }
        let vessel = entity(field(fact, "vessel_id")?)
            .filter(|id| entities.known().get(id) == Some(&EntityKind::Vessel))
            .ok_or(DistressError::UnknownVessel)?;
        let current = self.calls.get(&vessel);
        if fact.fact.name == CANCELLED {
            return current.map(drop).ok_or(DistressError::NoCall);
        }
        let nature = field(fact, "nature")?;
        if !self.natures.contains_key(&nature) {
            return Err(DistressError::UnknownNature);
        }
        if current.is_some_and(|call| call.nature == nature) {
            return Err(DistressError::AlreadyDeclared);
        }
        Ok(())
    }

    /// Takes into account the next recorded fact.
    pub(crate) fn follow(&mut self, fact: &Fact) {
        let declared = match fact.payload() {
            FactPayload::DistressNatureDefined {
                nature,
                code,
                transponder_code,
                ..
            } => {
                let defined = Nature {
                    identifier: nature.to_string(),
                    transponder_code: *transponder_code,
                };
                self.natures.insert(*code, defined);
                return;
            }
            FactPayload::Declared(declared) if declared.fact.version == VERSION => declared,
            _ => return,
        };
        let Ok(id) = field(declared, "vessel_id") else {
            return;
        };
        let Some(vessel) = entity(id) else {
            return;
        };
        match declared.fact.name.as_str() {
            DECLARED => {
                let Ok(nature) = field(declared, "nature") else {
                    return;
                };
                let since_ms = i64::try_from(fact.tick())
                    .map_or(i64::MAX, |tick| tick.saturating_mul(TICK_MS));
                self.calls.insert(vessel, Call { nature, since_ms });
                self.owed = None;
            }
            CANCELLED => {
                self.calls.remove(&vessel);
            }
            EXHAUSTED if !self.calls.contains_key(&vessel) => {
                let dry = self
                    .natures
                    .iter()
                    .find(|(_, n)| n.identifier == FUEL_EXHAUSTION);
                self.owed = dry.map(|(&nature, _)| Owed {
                    tick: fact.tick(),
                    cause: fact.id().to_string(),
                    vessel: id,
                    nature,
                });
            }
            _ => {}
        }
    }

    /// The call the engine owes at `tick` or before.
    pub(crate) fn next_due(&self, tick: u64) -> Option<ComponentFact> {
        let owed = self.owed.as_ref().filter(|owed| owed.tick <= tick)?;
        let fields = [("vessel_id", owed.vessel), ("nature", owed.nature)];
        Some(ComponentFact {
            tick: owed.tick,
            cause: owed.cause.clone(),
            fact: DeclaredFact {
                fact: TypeRef {
                    name: DECLARED.into(),
                    version: VERSION,
                },
                fields: fields
                    .into_iter()
                    .map(|(name, value)| (String::from(name), value))
                    .collect(),
            },
        })
    }

    /// The calls under way, by vessel.
    pub(crate) fn calls(&self) -> impl Iterator<Item = DistressCall> + '_ {
        self.calls.iter().filter_map(|(&vessel, call)| {
            let nature = self.natures.get(&call.nature)?;
            Some(DistressCall {
                vessel,
                nature: call.nature,
                transponder_code: nature.transponder_code,
                since_ms: call.since_ms,
            })
        })
    }
}
