//! Anonymous port casualties and observed gunfire, derived from world facts.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;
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
    /// How many anonymous passers the target killed.
    #[serde(skip_serializing_if = "is_zero")]
    pub killed: u32,
    /// The target fired again after the officers came.
    #[serde(skip_serializing_if = "is_false")]
    pub persisted: bool,
    /// What the officers decided about the target.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sanction: Option<PortSanction>,
    /// The reinforcements called so far; the officers of the port are the wave zero.
    #[serde(skip_serializing_if = "is_zero")]
    pub wave: u32,
    /// When the current reinforcements came.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wave_tick: Option<u64>,
    /// The shots of the current reinforcements.
    #[serde(skip_serializing_if = "is_zero")]
    pub wave_shots: u32,
    /// The officers stopped a wanted person, who did nothing new.
    #[serde(skip_serializing_if = "is_false")]
    pub wanted: bool,
}

/// A fine and what the offender could not pay at once; an amount of zero is a reminder of
/// the law.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct PortSanction {
    pub amount: i64,
    pub owed: i64,
}

/// Somebody hit by a shot of the target of an incident.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub(crate) enum Struck {
    Character(EntityId),
    Clerk {
        counter: EntityId,
        issuer: Option<EntityId>,
    },
}

/// How serious the acts of the target are: it decides what the officers do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Gravity {
    /// Shots without a victim: a reminder of the law, then a fine.
    Harmless,
    /// Somebody wounded, or a weapon kept out after the warnings: handcuffs, a fine and
    /// expulsion.
    Serious,
    /// Somebody dead, or an officer shot at: arrest and bail.
    Fatal,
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
    /// Who the target of the open incident of a station hit, in its port.
    struck: BTreeSet<(EntityId, Struck)>,
    /// The characters the officers of a station already dealt with.
    known: BTreeSet<(EntityId, EntityId)>,
    /// The tick until which the port of a station is closed to a character.
    bans: BTreeMap<(EntityId, EntityId), u64>,
    /// What a character still owes a station for its fines.
    fines: BTreeMap<(EntityId, EntityId), i64>,
    /// The officers drawn from the inhabitants of a station, in the order they came.
    officers: BTreeMap<EntityId, Vec<EntityId>>,
    /// The officers of the current reinforcements of a station.
    deployed: BTreeMap<EntityId, Vec<EntityId>>,
    /// The bail each authority wants from a character.
    wanted: BTreeMap<(EntityId, EntityId), i64>,
}

impl Serialize for PortIncidents {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let added = [
            self.struck.is_empty(),
            self.known.is_empty(),
            self.bans.is_empty(),
            self.fines.is_empty(),
            self.officers.is_empty(),
            self.deployed.is_empty(),
            self.wanted.is_empty(),
        ];
        let added = added.into_iter().filter(|empty| !empty).count();
        let mut state = serializer.serialize_struct("PortIncidents", 4 + added)?;
        state.serialize_field("shots", &self.shots.values().collect::<Vec<_>>())?;
        state.serialize_field("victims", &self.victims.values().collect::<Vec<_>>())?;
        state.serialize_field("presences", &self.presences.values().collect::<Vec<_>>())?;
        state.serialize_field("police", &self.police.values().collect::<Vec<_>>())?;
        // A world without sanctions keeps the hash it had before them.
        if !self.struck.is_empty() {
            state.serialize_field("struck", &self.struck)?;
        }
        if !self.known.is_empty() {
            state.serialize_field("known", &self.known)?;
        }
        if !self.bans.is_empty() {
            state.serialize_field("bans", &self.bans.iter().collect::<Vec<_>>())?;
        }
        if !self.fines.is_empty() {
            state.serialize_field("fines", &self.fines.iter().collect::<Vec<_>>())?;
        }
        if !self.officers.is_empty() {
            state.serialize_field("officers", &self.officers)?;
        }
        if !self.deployed.is_empty() {
            state.serialize_field("deployed", &self.deployed)?;
        }
        if !self.wanted.is_empty() {
            state.serialize_field("wanted", &self.wanted.iter().collect::<Vec<_>>())?;
        }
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

    pub(crate) fn struck_at(&self, station: EntityId) -> impl Iterator<Item = Struck> + '_ {
        self.struck
            .iter()
            .filter(move |(place, _)| *place == station)
            .map(|(_, struck)| *struck)
    }

    /// Whether the officers of the station already dealt with the character.
    pub(crate) fn is_known(&self, station: EntityId, character: EntityId) -> bool {
        self.known.contains(&(station, character))
    }

    pub(crate) fn banned_until(&self, station: EntityId, character: EntityId) -> Option<u64> {
        self.bans.get(&(station, character)).copied()
    }

    /// The unpaid fines, as (station, character, amount).
    pub(crate) fn fines(&self) -> impl Iterator<Item = (EntityId, EntityId, i64)> + '_ {
        self.fines
            .iter()
            .map(|((station, character), owed)| (*station, *character, *owed))
    }

    /// The officers drawn from the inhabitants of the station, dead or alive.
    pub(crate) fn officers_of(&self, station: EntityId) -> &[EntityId] {
        self.officers.get(&station).map_or(&[], |officers| officers)
    }

    /// How many officers were drawn from the inhabitants, in every station.
    pub(crate) fn officers_drawn(&self) -> usize {
        self.officers.values().map(Vec::len).sum()
    }

    /// The officers of the current reinforcements of the station.
    pub(crate) fn deployed_at(&self, station: EntityId) -> &[EntityId] {
        self.deployed.get(&station).map_or(&[], |officers| officers)
    }

    /// The bail the authority wants from the character.
    pub(crate) fn wanted_by(&self, authority: EntityId, character: EntityId) -> Option<i64> {
        self.wanted.get(&(authority, character)).copied()
    }

    /// The wanted characters, as (authority, character, bail).
    pub(crate) fn wanted(&self) -> impl Iterator<Item = (EntityId, EntityId, i64)> + '_ {
        self.wanted
            .iter()
            .map(|((authority, character), bail)| (*authority, *character, *bail))
    }

    /// Records that `attacker` hit somebody in the port of `station`, when the officers are
    /// already after this shooter.
    fn strike(&mut self, station: EntityId, attacker: EntityId, struck: Struck) {
        if self
            .police
            .get(&station)
            .is_some_and(|police| !police.closed && police.target == Some(attacker))
        {
            self.struck.insert((station, struck));
        }
    }

    /// Closes the incident of a station: its target is known there from now on.
    fn close(&mut self, station: EntityId) {
        let Some(police) = self.police.get_mut(&station) else {
            return;
        };
        police.closed = true;
        police.cuffed = false;
        police.detained = false;
        if let Some(target) = police.target {
            self.known.insert((station, target));
        }
        self.struck.retain(|(place, _)| *place != station);
        self.deployed.remove(&station);
    }

    /// Opens the incident of a station about `target`.
    fn open(&mut self, station: EntityId, module: u32, target: EntityId, tick: u64, wanted: bool) {
        self.police.insert(
            station,
            PortPolice {
                station,
                module,
                alert_tick: tick,
                // Nothing to look for when the officers stop somebody they were after.
                observed: wanted.then_some(0),
                warnings: 0,
                target: Some(target),
                fired: false,
                closed: false,
                shots: 0,
                shot_tick: None,
                firing_officer: None,
                cuffed: false,
                escort_post: None,
                detained: false,
                killed: 0,
                persisted: false,
                sanction: None,
                wave: 0,
                wave_tick: None,
                wave_shots: 0,
                wanted,
            },
        );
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
                        self.open(station, module, shooter, fact.tick(), false);
                    } else if let Some(police) = self.police.get_mut(&station)
                        && police.target == Some(shooter)
                        && police.observed.is_some()
                    {
                        police.persisted = true;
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
                    if police.wave > 0 {
                        police.wave_shots = police.wave_shots.saturating_add(1);
                    }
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
                    && self
                        .police
                        .get(&station)
                        .is_some_and(|police| police.target == Some(target))
                {
                    self.close(station);
                }
            }
            "station.police.deployed" => {
                if let (Some(station), Some(officer), Some(wave)) = (
                    id("station"),
                    id("officer"),
                    field("wave").and_then(|wave| u32::try_from(wave).ok()),
                ) {
                    if field("drawn") == Some(1) {
                        self.officers.entry(station).or_default().push(officer);
                    }
                    if wave > 0
                        && let Some(police) = self.police.get_mut(&station)
                    {
                        let deployed = self.deployed.entry(station).or_default();
                        if police.wave != wave {
                            police.wave = wave;
                            police.wave_tick = Some(fact.tick());
                            police.wave_shots = 0;
                            police.warnings = 0;
                            deployed.clear();
                        }
                        deployed.push(officer);
                    }
                }
            }
            "station.police.wanted.spotted" => {
                if let (Some(station), Some(target), Some(module)) =
                    (id("station"), id("target"), module())
                {
                    self.open(station, module, target, fact.tick(), true);
                }
            }
            "station.police.wanted.issued" => {
                if let (Some(authority), Some(target), Some(amount)) =
                    (id("authority"), id("target"), field("amount"))
                {
                    self.wanted.insert((authority, target), amount);
                }
            }
            "station.police.wanted.settled" => {
                if let (Some(authority), Some(target)) = (id("authority"), id("target")) {
                    self.wanted.remove(&(authority, target));
                }
            }
            // The navy collected in space what the police of its State was waiting for; the customs
            // leave what a carrier could not pay to it.
            crate::interception::BAIL | crate::interception::FINED | crate::customs::INSPECTED => {
                if let (Some(authority), Some(target), Some(due), Some(paid)) = (
                    id("organization"),
                    id("character"),
                    field("due"),
                    field("paid"),
                ) {
                    if declared.fact.name == crate::interception::BAIL {
                        self.wanted.remove(&(authority, target));
                    }
                    if due > paid {
                        let owed = self.fines.entry((authority, target)).or_default();
                        *owed = owed.saturating_add(due - paid);
                    }
                }
            }
            "station.police.cleared" => {
                if let Some(station) = id("station") {
                    self.close(station);
                }
            }
            "station.police.sanctioned" => {
                if let (Some(station), Some(target), Some(amount), Some(owed)) =
                    (id("station"), id("target"), field("amount"), field("owed"))
                    && let Some(police) = self.police.get_mut(&station)
                    && police.target == Some(target)
                {
                    police.sanction = Some(PortSanction { amount, owed });
                    if police.cuffed {
                        // No longer held at the post: the officers walk it to its vessel.
                        police.detained = false;
                        police.escort_post = None;
                    } else {
                        self.close(station);
                    }
                    if owed > 0 {
                        let due = self.fines.entry((station, target)).or_default();
                        *due = due.saturating_add(owed);
                    }
                }
            }
            "station.police.expelled" => {
                if let (Some(station), Some(target), Some(until)) = (
                    id("station"),
                    id("target"),
                    field("until").and_then(|until| u64::try_from(until).ok()),
                ) {
                    self.close(station);
                    self.bans.insert((station, target), until);
                    if let Some(presence) = self.presences.get_mut(&target) {
                        presence.present = false;
                    }
                }
            }
            "station.police.fine.collected" => {
                if let (Some(station), Some(target), Some(amount)) =
                    (id("station"), id("target"), field("amount"))
                    && let Some(due) = self.fines.get_mut(&(station, target))
                {
                    *due = due.saturating_sub(amount);
                    if *due <= 0 {
                        self.fines.remove(&(station, target));
                    }
                }
            }
            "character.projectile.hit" => {
                if let (Some(attacker), Some(target), Some(place)) =
                    (id("attacker"), id("target"), id("place"))
                {
                    self.strike(place, attacker, Struck::Character(target));
                }
            }
            crate::commerce::CLERK_HIT => {
                if let (Some(attacker), Some(counter), Some(station)) =
                    (id("attacker"), id("counter"), id("station"))
                {
                    let issuer = id("issuer");
                    self.strike(station, attacker, Struck::Clerk { counter, issuer });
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
                    if let Some(police) = self.police.get_mut(&station)
                        && !police.closed
                        && police.target == id("attacker")
                    {
                        police.killed = police.killed.saturating_add(1);
                    }
                }
            }
            _ => {}
        }
    }
}
