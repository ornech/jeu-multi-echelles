//! Health of individual crew members, derived from the accepted hits, care and rest.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Serialize;
use serde::ser::{SerializeStruct, Serializer};

use crate::fact::{EntityId, Fact, FactPayload};
use crate::rule::DeclaredFact;

#[derive(Clone, Debug, Default)]
pub(crate) struct CrewHealth {
    max_hp: Option<u32>,
    hits: BTreeMap<EntityId, u32>,
    dead_at: BTreeMap<EntityId, u64>,
    dead_room: BTreeMap<EntityId, (EntityId, String)>,
}

impl Serialize for CrewHealth {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_struct("CrewHealth", 4)?;
        state.serialize_field("max_hp", &self.max_hp)?;
        state.serialize_field("hits", &self.hits.iter().collect::<Vec<_>>())?;
        state.serialize_field("dead_at", &self.dead_at.iter().collect::<Vec<_>>())?;
        state.serialize_field("dead_room", &self.dead_room.iter().collect::<Vec<_>>())?;
        state.end()
    }
}

impl CrewHealth {
    pub(crate) fn is_unused(&self) -> bool {
        self.max_hp.is_none()
    }

    pub(crate) fn set_max_hp(&mut self, max_hp: Option<u32>) {
        self.max_hp = max_hp;
    }

    pub(crate) fn hp(&self, character: EntityId) -> Option<u32> {
        self.max_hp
            .map(|max| max.saturating_sub(self.hits.get(&character).copied().unwrap_or(0)))
    }

    /// Hit points lost and not given back.
    pub(crate) fn wounds(&self, character: EntityId) -> u32 {
        self.hits.get(&character).copied().unwrap_or(0)
    }

    pub(crate) fn dead_at(&self, character: EntityId) -> Option<u64> {
        self.dead_at.get(&character).copied()
    }

    pub(crate) fn dead_room(&self, character: EntityId) -> Option<(EntityId, &str)> {
        self.dead_room
            .get(&character)
            .map(|(vessel, room)| (*vessel, room.as_str()))
    }

    pub(crate) fn follow(&mut self, fact: &Fact, room: Option<(EntityId, String)>) {
        let FactPayload::Declared(hit) = fact.payload() else {
            return;
        };
        self.follow_recovery(hit);
        let target = match hit.fact.name.as_str() {
            "character.projectile.hit" => "target",
            crate::interception::WOUNDED => "character",
            _ => return,
        };
        let Some(target) = hit
            .fields
            .get(target)
            .and_then(|id| u64::try_from(*id).ok())
            .map(EntityId)
        else {
            return;
        };
        let Some(max) = self.max_hp else {
            return;
        };
        // A hit without damage (police fire, older logs) removes one point.
        let damage = hit
            .fields
            .get("hp_loss")
            .and_then(|damage| u32::try_from(*damage).ok())
            .filter(|damage| *damage > 0)
            .unwrap_or(1);
        let hits = self.hits.entry(target).or_default();
        *hits = hits.saturating_add(damage).min(max);
        if *hits == max && !self.dead_at.contains_key(&target) {
            self.dead_at.insert(target, fact.tick());
            if let Some(room) = room {
                self.dead_room.insert(target, room);
            }
        }
    }
    /// Care gives every point back, rest gives some, and a character who was down stands again
    /// with one point.
    fn follow_recovery(&mut self, fact: &DeclaredFact) {
        let Some(character) = fact
            .fields
            .get("character")
            .and_then(|id| u64::try_from(*id).ok())
            .map(EntityId)
        else {
            return;
        };
        match fact.fact.name.as_str() {
            "station.clinic.care.purchased" => {
                self.hits.remove(&character);
            }
            crate::needs::REST_CHANGED => {
                let healed = fact
                    .fields
                    .get("healed")
                    .and_then(|points| u32::try_from(*points).ok())
                    .unwrap_or(0);
                if let Some(hits) = self.hits.get_mut(&character) {
                    *hits = hits.saturating_sub(healed);
                }
            }
            crate::needs::RECOVERED => {
                if let Some(max) = self.max_hp {
                    self.hits.insert(character, max.saturating_sub(1));
                }
                self.dead_at.remove(&character);
                self.dead_room.remove(&character);
            }
            _ => {}
        }
    }
}
