//! Anonymous port casualties and observed gunfire, derived from world facts.

use alloc::collections::BTreeMap;
use serde::{Serialize, Serializer, ser::SerializeStruct};

use crate::fact::{EntityId, Fact, FactPayload};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct PortShot {
    pub shooter: EntityId,
    pub station: EntityId,
    pub module: u32,
    pub x_mm: i64,
    pub y_mm: i64,
    pub tick: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct PortVictim {
    pub station: EntityId,
    pub slot: u32,
    pub module: u32,
    pub x_mm: i64,
    pub y_mm: i64,
    pub dead_at: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct PortPresence {
    pub character: EntityId,
    pub station: EntityId,
    pub module: u32,
    pub x_mm: i64,
    pub y_mm: i64,
    pub armed: bool,
    pub present: bool,
    pub tick: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct PortPolice {
    pub station: EntityId,
    pub module: u32,
    pub alert_tick: u64,
    pub observed: Option<u32>,
    pub warnings: u32,
    pub target: Option<EntityId>,
    pub fired: bool,
    pub closed: bool,
    #[serde(skip_serializing_if = "is_zero")]
    pub shots: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shot_tick: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub firing_officer: Option<EntityId>,
    #[serde(skip_serializing_if = "is_false")]
    pub cuffed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub escort_post: Option<u32>,
    #[serde(skip_serializing_if = "is_false")]
    pub detained: bool,
}

fn is_zero(value: &u32) -> bool {
    *value == 0
}
fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Clone, Debug, Default)]
pub(crate) struct PortIncidents {
    shots: BTreeMap<EntityId, PortShot>,
    victims: BTreeMap<(EntityId, u32), PortVictim>,
    presences: BTreeMap<EntityId, PortPresence>,
    police: BTreeMap<EntityId, PortPolice>,
}

impl Serialize for PortIncidents {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_struct("PortIncidents", 4)?;
        state.serialize_field(
            "shots",
            &self.shots.values().collect::<alloc::vec::Vec<_>>(),
        )?;
        state.serialize_field(
            "victims",
            &self.victims.values().collect::<alloc::vec::Vec<_>>(),
        )?;
        state.serialize_field(
            "presences",
            &self.presences.values().collect::<alloc::vec::Vec<_>>(),
        )?;
        state.serialize_field(
            "police",
            &self.police.values().collect::<alloc::vec::Vec<_>>(),
        )?;
        state.end()
    }
}

impl PortIncidents {
    pub(crate) fn is_unused(&self) -> bool {
        self.shots.is_empty()
            && self.victims.is_empty()
            && self.presences.is_empty()
            && self.police.is_empty()
    }

    pub(crate) fn shot_at(&self, station: EntityId) -> Option<PortShot> {
        self.shots.get(&station).copied()
    }

    pub(crate) fn victim(&self, station: EntityId, slot: u32) -> Option<PortVictim> {
        self.victims.get(&(station, slot)).copied()
    }

    pub(crate) fn victims_at(&self, station: EntityId) -> impl Iterator<Item = PortVictim> + '_ {
        self.victims
            .range((station, 0)..=(station, u32::MAX))
            .map(|(_, victim)| *victim)
    }

    pub(crate) fn presence(&self, character: EntityId) -> Option<PortPresence> {
        self.presences.get(&character).copied()
    }

    pub(crate) fn presences_at(
        &self,
        station: EntityId,
    ) -> impl Iterator<Item = (EntityId, PortPresence)> + '_ {
        self.presences
            .iter()
            .filter(move |(_, presence)| presence.present && presence.station == station)
            .map(|(character, presence)| (*character, *presence))
    }

    pub(crate) fn police_at(&self, station: EntityId) -> Option<PortPolice> {
        self.police.get(&station).copied()
    }

    pub(crate) fn police_incidents(&self) -> impl Iterator<Item = PortPolice> + '_ {
        self.police.values().copied()
    }

    pub(crate) fn follow(&mut self, fact: &Fact) {
        let FactPayload::Declared(declared) = fact.payload() else {
            return;
        };
        let field = |key| declared.fields.get(key).copied();
        let id = |key| {
            field(key)
                .and_then(|value| u64::try_from(value).ok())
                .map(EntityId)
        };
        let module = || field("module").and_then(|value| u32::try_from(value).ok());
        match declared.fact.name.as_str() {
            "station.presence.reported" => {
                if let (
                    Some(character),
                    Some(station),
                    Some(module),
                    Some(x_mm),
                    Some(y_mm),
                    Some(armed),
                    Some(present),
                ) = (
                    id("character"),
                    id("station"),
                    module(),
                    field("x_mm"),
                    field("y_mm"),
                    field("armed"),
                    field("present"),
                ) {
                    self.presences.insert(
                        character,
                        PortPresence {
                            character,
                            station,
                            module,
                            x_mm,
                            y_mm,
                            armed: armed != 0,
                            present: present != 0,
                            tick: fact.tick(),
                        },
                    );
                }
            }
            // A player who left the game walks nowhere, and the client reports no last step.
            crate::needs::REST_CHANGED
                if field("rest") == Some(crate::needs::Rest::Away.code()) =>
            {
                if let Some(presence) =
                    id("character").and_then(|character| self.presences.get_mut(&character))
                {
                    presence.present = false;
                }
            }
            "station.shot.fired" => {
                if let (Some(shooter), Some(station), Some(module), Some(x_mm), Some(y_mm)) = (
                    id("shooter"),
                    id("station"),
                    module(),
                    field("x_mm"),
                    field("y_mm"),
                ) {
                    self.shots.insert(
                        station,
                        PortShot {
                            shooter,
                            station,
                            module,
                            x_mm,
                            y_mm,
                            tick: fact.tick(),
                        },
                    );
                    if self.police.get(&station).is_none_or(|police| police.closed) {
                        self.police.insert(
                            station,
                            PortPolice {
                                station,
                                module,
                                alert_tick: fact.tick(),
                                observed: None,
                                warnings: 0,
                                target: Some(shooter),
                                fired: false,
                                closed: false,
                                shots: 0,
                                shot_tick: None,
                                firing_officer: None,
                                cuffed: false,
                                escort_post: None,
                                detained: false,
                            },
                        );
                    }
                }
            }
            "station.police.reported" => {
                if let (Some(station), Some(count)) = (id("station"), field("victims"))
                    && let Some(police) = self.police.get_mut(&station)
                {
                    police.observed = u32::try_from(count).ok();
                }
            }
            "station.police.warned" => {
                if let (Some(station), Some(target), Some(number)) =
                    (id("station"), id("target"), field("number"))
                    && let Some(police) = self.police.get_mut(&station)
                {
                    police.target = Some(target);
                    police.warnings = u32::try_from(number).unwrap_or(police.warnings);
                }
            }
            "station.police.fired" => {
                if let Some(station) = id("station")
                    && let Some(police) = self.police.get_mut(&station)
                {
                    police.fired = true;
                    police.shots = police.shots.saturating_add(1);
                    police.shot_tick = Some(fact.tick());
                    police.firing_officer = id("officer");
                }
            }
            "station.police.cuffed" => {
                if let (Some(station), Some(target)) = (id("station"), id("target"))
                    && let Some(police) = self.police.get_mut(&station)
                    && police.target == Some(target)
                {
                    police.cuffed = true;
                    police.escort_post = field("post").and_then(|v| u32::try_from(v).ok());
                    if let Some(presence) = self.presences.get_mut(&target) {
                        presence.armed = false;
                    }
                }
            }
            "station.police.escort.progressed" => {
                if let (Some(station), Some(target), Some(module), Some(x_mm), Some(y_mm)) = (
                    id("station"),
                    id("target"),
                    module(),
                    field("x_mm"),
                    field("y_mm"),
                ) && let Some(police) = self.police.get_mut(&station)
                    && police.cuffed
                    && police.target == Some(target)
                {
                    police.detained = field("arrived") == Some(1);
                    self.presences.insert(
                        target,
                        PortPresence {
                            character: target,
                            station,
                            module,
                            x_mm,
                            y_mm,
                            armed: false,
                            present: true,
                            tick: fact.tick(),
                        },
                    );
                }
            }
            "station.police.bail.paid" => {
                if let (Some(station), Some(target)) = (id("station"), id("target"))
                    && let Some(police) = self.police.get_mut(&station)
                    && police.target == Some(target)
                {
                    police.cuffed = false;
                    police.detained = false;
                    police.closed = true;
                }
            }
            "station.police.cleared" => {
                if let Some(station) = id("station")
                    && let Some(police) = self.police.get_mut(&station)
                {
                    police.closed = true;
                }
            }
            "station.passer.killed" => {
                if let (Some(station), Some(slot), Some(module), Some(x_mm), Some(y_mm)) = (
                    id("station"),
                    field("slot").and_then(|v| u32::try_from(v).ok()),
                    module(),
                    field("x_mm"),
                    field("y_mm"),
                ) {
                    self.victims.insert(
                        (station, slot),
                        PortVictim {
                            station,
                            slot,
                            module,
                            x_mm,
                            y_mm,
                            dead_at: fact.tick(),
                        },
                    );
                }
            }
            _ => {}
        }
    }
}
