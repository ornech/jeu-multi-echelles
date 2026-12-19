//! Counters and price readings (`specs/noyau/comptoir-et-terminal-commercial.md`).
//!
//! A counter is a place contained in a station. A character is present at one counter at most;
//! a reading is what a character observed of a price, dated by the tick of the observation.

use alloc::{collections::BTreeMap, vec::Vec};

use serde::Serialize;
use serde::ser::{SerializeStruct, Serializer};

use crate::fact::{EntityId, FactPayload};
use crate::rule::TypeRef;

pub const COUNTER_DECLARED: &str = "commerce.counter.declared";
pub const COUNTER_ENTERED: &str = "commerce.counter.entered";
pub const COMMISSION_ASSIGNED: &str = "commerce.commission.assigned";
pub const COUNTER_LEFT: &str = "commerce.counter.left";
pub const PRICE_OBSERVED: &str = "market.price.observed";
pub const CLERK_HIT: &str = "commerce.clerk.hit";
pub const CLERK_MAX_HP: u32 = 3;

const VERSION: u32 = 1;

/// One dated reading of a price, in thousandths of a credit per market unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Reading {
    pub tick: u64,
    pub price: i64,
}

/// One line of a basket: an offer, the container that will carry it and the quantity taken
/// (`None` takes what is left of the offer).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BasketLine {
    pub contract: EntityId,
    pub container: Option<EntityId>,
    pub quantity: Option<i64>,
}

/// What the validation found for one line of a basket.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineVerdict {
    Accepted,
    /// The offer is unknown, taken, expired or not published at this counter.
    Unavailable,
    /// The container is not carried by the vessel.
    WrongContainer,
    /// The quantity exceeds what is left; `available` is the quantity that can be proposed.
    Reduced {
        available: i64,
    },
    /// The container's remaining capacity is too small.
    Capacity {
        available: i64,
    },
    /// The deposits of the basket exceed what the account holds.
    Deposit,
}

/// A line with its verdict: the revised basket the character gets back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineReview {
    pub line: BasketLine,
    pub verdict: LineVerdict,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Commerce {
    sellers: BTreeMap<EntityId, EntityId>,
    commissions: BTreeMap<EntityId, (EntityId, i64)>,
    counters: BTreeMap<EntityId, EntityId>,
    clerk_hits: BTreeMap<EntityId, u32>,
    clerk_dead_at: BTreeMap<EntityId, u64>,
    faction_hits: BTreeMap<(EntityId, EntityId), u32>,
    faction_dead_at: BTreeMap<(EntityId, EntityId), u64>,
    present: BTreeMap<EntityId, EntityId>,
    readings: BTreeMap<EntityId, BTreeMap<EntityId, BTreeMap<i64, Vec<Reading>>>>,
}

/// Canonical JSON has string keys only: maps are written as lists of pairs.
impl Serialize for Commerce {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_struct(
            "Commerce",
            (if self.faction_hits.is_empty() { 5 } else { 7 })
                + usize::from(!self.sellers.is_empty())
                + usize::from(!self.commissions.is_empty()),
        )?;
        if !self.sellers.is_empty() {
            state.serialize_field("sellers", &self.sellers.iter().collect::<Vec<_>>())?;
        }
        if !self.commissions.is_empty() {
            state.serialize_field("commissions", &self.commissions.iter().collect::<Vec<_>>())?;
        }
        state.serialize_field("counters", &self.counters.iter().collect::<Vec<_>>())?;
        state.serialize_field("clerk_hits", &self.clerk_hits.iter().collect::<Vec<_>>())?;
        if !self.faction_hits.is_empty() {
            state.serialize_field(
                "faction_hits",
                &self.faction_hits.iter().collect::<Vec<_>>(),
            )?;
            state.serialize_field(
                "faction_dead_at",
                &self.faction_dead_at.iter().collect::<Vec<_>>(),
            )?;
        }
        state.serialize_field(
            "clerk_dead_at",
            &self.clerk_dead_at.iter().collect::<Vec<_>>(),
        )?;
        state.serialize_field("present", &self.present.iter().collect::<Vec<_>>())?;
        let readings = self
            .readings
            .iter()
            .flat_map(|(observer, by_station)| {
                by_station.iter().flat_map(move |(station, by_good)| {
                    by_good
                        .iter()
                        .map(move |(good, series)| (observer, station, good, series))
                })
            })
            .collect::<Vec<_>>();
        state.serialize_field("readings", &readings)?;
        state.end()
    }
}

impl Commerce {
    pub fn fact_types() -> [TypeRef; 6] {
        [
            COMMISSION_ASSIGNED,
            COUNTER_DECLARED,
            COUNTER_ENTERED,
            COUNTER_LEFT,
            PRICE_OBSERVED,
            CLERK_HIT,
        ]
        .map(|name| TypeRef {
            name: name.into(),
            version: VERSION,
        })
    }

    pub(crate) fn is_declaration(fact: &TypeRef) -> bool {
        fact.name == COUNTER_DECLARED && fact.version == VERSION
    }

    pub(crate) fn is_unused(&self) -> bool {
        self.counters.is_empty()
            && self.clerk_hits.is_empty()
            && self.clerk_dead_at.is_empty()
            && self.present.is_empty()
            && self.readings.is_empty()
    }

    pub(crate) fn follow(&mut self, payload: &FactPayload) {
        let FactPayload::Declared(fact) = payload else {
            return;
        };
        let field = |name: &str| fact.fields.get(name).copied();
        let id = |name: &str| field(name).map(|value| EntityId(value as u64));
        match fact.fact.name.as_str() {
            COUNTER_DECLARED => {
                if let (Some(counter), Some(station)) = (id("counter"), id("station")) {
                    self.counters.insert(counter, station);
                }
            }
            CLERK_HIT => {
                if let (Some(counter), Some(issuer)) = (id("counter"), id("issuer")) {
                    let hits = self.faction_hits.entry((counter, issuer)).or_default();
                    *hits = hits.saturating_add(1).min(CLERK_MAX_HP);
                    if *hits == CLERK_MAX_HP {
                        if let Some(tick) = field("tick").and_then(|n| u64::try_from(n).ok()) {
                            self.faction_dead_at
                                .entry((counter, issuer))
                                .or_insert(tick);
                        }
                    }
                    return;
                }
                if let Some(counter) = id("counter") {
                    let hits = self.clerk_hits.entry(counter).or_default();
                    *hits = hits.saturating_add(1).min(CLERK_MAX_HP);
                    if *hits == CLERK_MAX_HP && !self.clerk_dead_at.contains_key(&counter) {
                        if let Some(tick) =
                            field("tick").and_then(|value| u64::try_from(value).ok())
                        {
                            self.clerk_dead_at.insert(counter, tick);
                        }
                    }
                }
            }
            COMMISSION_ASSIGNED => {
                if let (Some(contract), Some(issuer), Some(rate)) =
                    (id("contract"), id("issuer"), field("rate"))
                {
                    self.commissions.entry(contract).or_insert((issuer, rate));
                }
            }
            COUNTER_ENTERED => {
                if let (Some(character), Some(counter)) = (id("character"), id("counter")) {
                    self.present.insert(character, counter);
                    self.sellers.remove(&character);
                    if let Some(issuer) = id("issuer") {
                        self.sellers.insert(character, issuer);
                    }
                }
            }
            COUNTER_LEFT => {
                if let Some(character) = id("character") {
                    self.present.remove(&character);
                    self.sellers.remove(&character);
                }
            }
            PRICE_OBSERVED => {
                if let (Some(observer), Some(station), Some(good), Some(tick), Some(price)) = (
                    id("observer"),
                    id("station"),
                    field("good"),
                    field("tick"),
                    field("price"),
                ) {
                    self.readings
                        .entry(observer)
                        .or_default()
                        .entry(station)
                        .or_default()
                        .entry(good)
                        .or_default()
                        .push(Reading {
                            tick: tick as u64,
                            price,
                        });
                }
            }
            _ => {}
        }
    }

    pub(crate) fn seller_for(&self, character: EntityId) -> Option<EntityId> {
        self.sellers.get(&character).copied()
    }

    pub(crate) fn commission(&self, contract: EntityId, gross: i64) -> Option<(EntityId, i64)> {
        self.commissions.get(&contract).map(|(issuer, rate)| {
            (
                *issuer,
                (i128::from(gross) * i128::from(*rate) / 100) as i64,
            )
        })
    }

    /// The station a counter belongs to.
    pub fn station_of(&self, counter: EntityId) -> Option<EntityId> {
        self.counters.get(&counter).copied()
    }

    pub fn clerk_hp(&self, counter: EntityId) -> Option<u32> {
        self.counters.contains_key(&counter).then(|| {
            CLERK_MAX_HP.saturating_sub(self.clerk_hits.get(&counter).copied().unwrap_or(0))
        })
    }

    pub fn clerk_dead_at(&self, counter: EntityId) -> Option<u64> {
        self.clerk_dead_at.get(&counter).copied()
    }

    pub fn faction_clerk(&self, counter: EntityId, issuer: EntityId) -> Option<(u32, Option<u64>)> {
        self.counters.contains_key(&counter).then(|| {
            (
                CLERK_MAX_HP.saturating_sub(
                    self.faction_hits
                        .get(&(counter, issuer))
                        .copied()
                        .unwrap_or(0),
                ),
                self.faction_dead_at.get(&(counter, issuer)).copied(),
            )
        })
    }

    /// The counter of a station (the first declared, counters being unique per station).
    pub fn counter_of(&self, station: EntityId) -> Option<EntityId> {
        self.counters
            .iter()
            .find_map(|(counter, owner)| (*owner == station).then_some(*counter))
    }

    pub fn is_counter(&self, place: EntityId) -> bool {
        self.counters.contains_key(&place)
    }

    pub fn counter_present(&self, character: EntityId) -> Option<EntityId> {
        self.present.get(&character).copied()
    }

    /// Whether the character stands at the counter of `station`.
    pub fn is_at_station_counter(&self, character: EntityId, station: EntityId) -> bool {
        self.counter_present(character)
            .and_then(|counter| self.station_of(counter))
            == Some(station)
    }

    /// Readings of one observer for one station and good, oldest first.
    pub fn series(&self, observer: EntityId, station: EntityId, good: i64) -> &[Reading] {
        self.readings
            .get(&observer)
            .and_then(|by_station| by_station.get(&station))
            .and_then(|by_good| by_good.get(&good))
            .map_or(&[], Vec::as_slice)
    }

    /// The last reading of an observer for each station and good it read, by station then good.
    pub fn latest(&self, observer: EntityId) -> Vec<(EntityId, i64, Reading)> {
        self.readings
            .get(&observer)
            .into_iter()
            .flat_map(|by_station| by_station.iter())
            .flat_map(|(station, by_good)| {
                by_good
                    .iter()
                    .filter_map(move |(good, series)| Some((*station, *good, *series.last()?)))
            })
            .collect()
    }
}
