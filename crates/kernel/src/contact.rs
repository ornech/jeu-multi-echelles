//! Fact-derived temporary knockouts and lasting damage to interior objects.
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use serde::Serialize;

use crate::fact::{EntityId, Fact, FactPayload};

pub const CREW: u8 = 1;
pub const STATION_STAFF: u8 = 2;
pub const PASSER: u8 = 3;
pub const CLERK: u8 = 4;
pub const TRADE_CLERK: u8 = 5;
pub const TECHNICIAN: u8 = 6;
pub const OBJECT: u8 = 7;
pub const PLAYER: u8 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ContactState {
    pub place: EntityId,
    pub kind: u8,
    pub target: u64,
    pub aux: u64,
    pub until: u64,
    pub hits: u32,
    pub broken: bool,
    pub attacker: u64,
    pub last_tick: u64,
}

impl ContactState {
    /// Player contacts use a character entity as their target, unlike local handles.
    pub fn targets_player(&self) -> bool {
        self.kind == PLAYER
    }
}

#[derive(Clone, Debug, Default, Serialize)]
pub(crate) struct Contacts {
    pub(crate) states: BTreeMap<(EntityId, u8, u64, u64), ContactState>,
    policy: Option<ContactPolicy>,
}

#[derive(Clone, Copy, Debug, Serialize)]
struct ContactPolicy {
    knockout_real_ms: u64,
    knockout_punches: u64,
    decor_punches: u64,
}

impl Contacts {
    pub(crate) fn is_unused(&self) -> bool {
        self.states.is_empty() && self.policy.is_none()
    }

    pub(crate) fn load_policy<'a>(&mut self, layouts: impl Iterator<Item = &'a str>) {
        if self.policy.is_some() {
            return;
        }
        for text in layouts {
            let Ok(layout) = serde_json::from_str::<serde_json::Value>(text) else {
                continue;
            };
            if let (Some(knockout_real_ms), Some(knockout_punches), Some(decor_punches)) = (
                layout["knockout_real_ms"].as_u64(),
                layout["knockout_punches"].as_u64(),
                layout["decor_punches"].as_u64(),
            ) {
                self.policy = Some(ContactPolicy {
                    knockout_real_ms,
                    knockout_punches,
                    decor_punches,
                });
                return;
            }
        }
    }

    pub(crate) fn policy(&self) -> Option<(u64, u64, u64)> {
        self.policy.map(|policy| {
            (
                policy.knockout_real_ms,
                policy.knockout_punches,
                policy.decor_punches,
            )
        })
    }

    pub(crate) fn get(
        &self,
        place: EntityId,
        kind: u8,
        target: u64,
        aux: u64,
    ) -> Option<ContactState> {
        self.states.get(&(place, kind, target, aux)).copied()
    }

    pub(crate) fn at(&self, place: EntityId, _tick: u64) -> Vec<ContactState> {
        self.states
            .range((place, 0, 0, 0)..=(place, u8::MAX, u64::MAX, u64::MAX))
            .map(|(_, state)| *state)
            .collect()
    }

    pub(crate) fn follow(&mut self, fact: &Fact) {
        let FactPayload::Declared(changed) = fact.payload() else {
            return;
        };
        if changed.fact.name == "contact.repaired" {
            let field = |key| {
                changed
                    .fields
                    .get(key)
                    .and_then(|value| u64::try_from(*value).ok())
            };
            if let (Some(place), Some(target)) = (field("place"), field("target")) {
                let key = (EntityId(place), OBJECT, target, 0);
                if let Some(state) = self.states.get_mut(&key) {
                    state.hits = 0;
                    state.broken = false;
                    state.attacker = 0;
                    state.last_tick = fact.tick();
                }
            }
            return;
        }
        if changed.fact.name != "contact.resulted" {
            return;
        }
        let field = |key| {
            changed
                .fields
                .get(key)
                .and_then(|value| u64::try_from(*value).ok())
        };
        let (
            Some(place),
            Some(kind),
            Some(target),
            Some(aux),
            Some(until),
            Some(hits),
            Some(attacker),
        ) = (
            field("place"),
            field("kind"),
            field("target"),
            field("aux"),
            field("until"),
            field("hits"),
            field("attacker"),
        )
        else {
            return;
        };
        let Ok(kind) = u8::try_from(kind) else {
            return;
        };
        let Ok(hits) = u32::try_from(hits) else {
            return;
        };
        let state = ContactState {
            place: EntityId(place),
            kind,
            target,
            aux,
            until,
            hits,
            broken: kind == OBJECT
                && self
                    .policy
                    .is_some_and(|policy| u64::from(hits) >= policy.decor_punches),
            attacker,
            last_tick: fact.tick(),
        };
        self.states.insert((state.place, kind, target, aux), state);
    }
}
