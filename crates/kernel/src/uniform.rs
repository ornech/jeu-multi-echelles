//! Uniform ownership and worn appearance derived from accepted facts.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;
use serde::Serialize;
use serde::ser::{SerializeStruct, Serializer};

use crate::fact::{EntityId, Fact, FactPayload};

#[derive(Clone, Debug, Default)]
pub(crate) struct Uniforms {
    taken: BTreeMap<EntityId, EntityId>,
    owned: BTreeMap<EntityId, BTreeSet<EntityId>>,
    worn: BTreeMap<EntityId, Option<EntityId>>,
}

impl Serialize for Uniforms {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_struct("Uniforms", 3)?;
        state.serialize_field("taken", &self.taken.iter().collect::<Vec<_>>())?;
        state.serialize_field("owned", &self.owned.iter().collect::<Vec<_>>())?;
        state.serialize_field("worn", &self.worn.iter().collect::<Vec<_>>())?;
        state.end()
    }
}

impl Uniforms {
    pub(crate) fn is_unused(&self) -> bool {
        self.taken.is_empty() && self.worn.is_empty()
    }

    pub(crate) fn taken(&self, victim: EntityId) -> bool {
        self.taken.contains_key(&victim)
    }

    pub(crate) fn inventory(&self, wearer: EntityId) -> Vec<EntityId> {
        self.owned
            .get(&wearer)
            .map_or_else(Vec::new, |owned| owned.iter().copied().collect())
    }

    pub(crate) fn worn(&self, wearer: EntityId) -> Option<Option<EntityId>> {
        self.worn.get(&wearer).copied()
    }

    pub(crate) fn follow(&mut self, fact: &Fact) {
        let FactPayload::Declared(declared) = fact.payload() else {
            return;
        };
        let id = |field: &str| {
            declared
                .fields
                .get(field)
                .and_then(|value| u64::try_from(*value).ok())
                .map(EntityId)
        };
        match declared.fact.name.as_str() {
            "character.uniform.taken" => {
                if let (Some(victim), Some(taker), Some(uniform)) =
                    (id("victim"), id("taker"), id("uniform"))
                {
                    self.taken.insert(victim, taker);
                    self.owned.entry(taker).or_default().insert(uniform);
                }
            }
            "character.outfit.changed" => {
                if let (Some(wearer), Some(uniform)) = (id("wearer"), id("uniform")) {
                    self.worn
                        .insert(wearer, (uniform.0 != 0).then_some(uniform));
                }
            }
            _ => {}
        }
    }
}
