//! Routine of the crew (`specs/noyau/routine-de-l-equipage.md`): the watch each crew member
//! keeps in turn, the day plan that follows it and the room of each segment, deduced from the
//! crew, the plan, the data and the tick, with no fact. No activity, genre, profession nor
//! length is written here: the routine definition gives them.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use serde::Serialize;

use crate::fact::{DaySegment, DeckPlan, EntityId, Fact, FactPayload, SegmentPart, Workplace};
use crate::presence::{arrival_ticks, route};
use crate::time::TickDuration;

const TICK_MS: u64 = TickDuration::REGION_DEFAULT_MS;
const MINUTE_MS: u64 = 60_000;
const DAY_MINUTES: u64 = 1_440;

/// Ticks in `minutes` of the world, rounded down.
fn ticks(minutes: u64) -> u64 {
    minutes * MINUTE_MS / TICK_MS
}

/// Where the routine puts a crew member at a tick (section 3.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoutineAt {
    pub activity: String,
    pub room: String,
    /// The walk under way to `room`: the room left and the tick of arrival.
    pub walking: Option<(String, u64)>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Definition {
    segments: Vec<DaySegment>,
    workplaces: Vec<Workplace>,
    watch_cap: u64,
    fallback_genre: String,
    relief_wait: u64,
    ship_time_offset: u64,
}

/// A stretch of a member's day: an activity in one room, from `start` ticks after the start of
/// its watch until the next leg.
#[derive(Clone, Debug)]
struct Leg<'a> {
    activity: &'a str,
    room: String,
    start: u64,
    watch: bool,
}

/// The routine of the crews of a region.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Routine {
    definition: Option<Definition>,
    /// The profession of each character, from its initial affiliation.
    #[serde(skip)]
    professions: BTreeMap<EntityId, String>,
    /// The characters an account controls: they follow no routine.
    #[serde(skip)]
    controlled: BTreeSet<EntityId>,
    /// The crew of each vessel.
    #[serde(skip)]
    crews: BTreeMap<EntityId, BTreeSet<EntityId>>,
}

/// The single room of `genre` in `plan`.
fn room_of_genre(plan: &DeckPlan, genre: &str) -> Option<String> {
    let mut rooms = plan.pieces.iter().filter(|p| p.kind == genre);
    let room = rooms.next()?;
    rooms.next().is_none().then(|| room.piece.clone())
}

impl Routine {
    pub(crate) fn is_unused(&self) -> bool {
        self.definition.is_none()
    }

    pub(crate) fn follow(&mut self, fact: &Fact) {
        match fact.payload() {
            FactPayload::CrewRoutineDefined {
                segments,
                workplaces,
                watch_cap_minutes,
                fallback_genre,
                relief_wait_minutes,
                ship_time_offset_minutes,
                ..
            } => {
                self.definition = Some(Definition {
                    segments: segments.clone(),
                    workplaces: workplaces.clone(),
                    watch_cap: ticks(*watch_cap_minutes),
                    fallback_genre: fallback_genre.clone(),
                    relief_wait: ticks(*relief_wait_minutes),
                    ship_time_offset: ticks(*ship_time_offset_minutes),
                });
            }
            FactPayload::CharacterInitialAffiliationAssigned {
                character,
                profession,
                ..
            } => {
                self.professions.insert(*character, profession.clone());
            }
            FactPayload::CharacterControlAssigned { character, .. } => {
                self.controlled.insert(*character);
            }
            FactPayload::VesselCrewMemberAssigned {
                vessel, character, ..
            } => {
                for crew in self.crews.values_mut() {
                    crew.remove(character);
                }
                self.crews.entry(*vessel).or_default().insert(*character);
            }
            _ => {}
        }
    }

    /// Whether `character` follows a routine aboard `vessel` (section 3.2).
    pub(crate) fn follows(&self, character: EntityId, vessel: EntityId) -> bool {
        self.definition.is_some()
            && !self.controlled.contains(&character)
            && self
                .crews
                .get(&vessel)
                .is_some_and(|crew| crew.contains(&character))
    }

    /// The watchkeepers of `vessel`, by entity identifier (section 3.3).
    fn watchkeepers(&self, vessel: EntityId) -> Vec<EntityId> {
        self.crews.get(&vessel).map_or_else(Vec::new, |crew| {
            crew.iter()
                .filter(|c| !self.controlled.contains(c))
                .copied()
                .collect()
        })
    }

    /// The length of a watch for `keepers` watchkeepers: the day shared out, at most the
    /// ceiling of the data.
    fn watch_length(definition: &Definition, keepers: usize) -> u64 {
        let day = ticks(DAY_MINUTES);
        (day / keepers.max(1) as u64).min(definition.watch_cap)
    }

    /// The legs of a day of `character` in `plan`, from the start of its watch.
    fn legs<'a>(
        definition: &'a Definition,
        profession: Option<&str>,
        plan: &DeckPlan,
        watch: u64,
    ) -> Option<Vec<Leg<'a>>> {
        let day = ticks(DAY_MINUTES);
        let length_of = |segment: &DaySegment| match segment.part {
            Some(SegmentPart::Watch) => watch,
            Some(SegmentPart::Rest) => 0,
            None => ticks(segment.minutes.unwrap_or(0)),
        };
        let fixed: u64 = definition.segments.iter().map(length_of).sum();
        let fallback = room_of_genre(plan, &definition.fallback_genre)?;
        let room_or_fallback = |room: Option<String>| room.unwrap_or_else(|| fallback.clone());
        let has_room = |id: &str| plan.pieces.iter().any(|p| p.piece == id);
        let mut legs = Vec::new();
        let mut start = 0;
        for segment in &definition.segments {
            let length = match segment.part {
                Some(SegmentPart::Rest) => day.saturating_sub(fixed),
                _ => length_of(segment),
            };
            let watch = segment.part == Some(SegmentPart::Watch);
            let mut push = |room: String, length: u64, start: u64| {
                if length > 0 {
                    legs.push(Leg {
                        activity: &segment.activity,
                        room,
                        start,
                        watch,
                    });
                }
            };
            if let Some(genre) = &segment.genre {
                push(room_or_fallback(room_of_genre(plan, genre)), length, start);
            } else {
                let rooms: Vec<&String> = definition
                    .workplaces
                    .iter()
                    .find(|w| Some(w.profession.as_str()) == profession)
                    .map_or_else(Vec::new, |w| w.rooms.iter().collect());
                if rooms.is_empty() {
                    push(fallback.clone(), length, start);
                } else {
                    let parts = rooms.len() as u64;
                    let share = length / parts;
                    let mut at = start;
                    for (n, room) in rooms.iter().enumerate() {
                        let this = if n as u64 + 1 == parts {
                            start + length - at
                        } else {
                            share
                        };
                        let room = has_room(room).then(|| (*room).clone());
                        push(room_or_fallback(room), this, at);
                        at += this;
                    }
                }
            }
            start += length;
        }
        (!legs.is_empty()).then_some(legs)
    }

    /// Where the routine puts `character` of `vessel` at `tick` in `plan`, walking at `speed`
    /// millimetres per second; `None` if it follows no routine (section 3.4 and 3.5).
    pub(crate) fn at(
        &self,
        character: EntityId,
        vessel: EntityId,
        plan: &DeckPlan,
        speed: u64,
        tick: u64,
    ) -> Option<RoutineAt> {
        if !self.follows(character, vessel) {
            return None;
        }
        let definition = self.definition.as_ref()?;
        let keepers = self.watchkeepers(vessel);
        let rank = keepers.iter().position(|c| *c == character)? as u64;
        let watch = Self::watch_length(definition, keepers.len());
        let legs = Self::legs(
            definition,
            self.professions.get(&character).map(String::as_str),
            plan,
            watch,
        )?;
        let day = ticks(DAY_MINUTES);
        let offset = (definition.ship_time_offset + rank * watch) % day;
        // Ticks since the start of the member's current day, and that start.
        let local = (tick + day - offset) % day;
        let day_start = i128::from(tick) - i128::from(local);
        let index = legs
            .iter()
            .rposition(|leg| leg.start <= local)
            .unwrap_or(legs.len() - 1);
        let leg = &legs[index];
        let walk = |from: &str, to: &str| {
            let length = route(plan, from, to, &[]).unwrap_or(0);
            arrival_ticks(length, speed)
        };
        let here = || RoutineAt {
            activity: leg.activity.into(),
            room: leg.room.clone(),
            walking: None,
        };
        // On the way to a watch that starts the next leg: leaves early, arrives on time. A walk
        // that would leave at or before the zero state is not walked (section 3.5).
        let next = &legs[(index + 1) % legs.len()];
        if next.watch && next.room != leg.room {
            let next_start = if index + 1 == legs.len() {
                day_start + i128::from(day)
            } else {
                day_start + i128::from(next.start)
            };
            let departure = next_start - i128::from(walk(&leg.room, &next.room));
            if departure > 0 && i128::from(tick) >= departure {
                return Some(RoutineAt {
                    activity: next.activity.into(),
                    room: next.room.clone(),
                    walking: Some((leg.room.clone(), next_start as u64)),
                });
            }
        }
        let previous = &legs[(index + legs.len() - 1) % legs.len()];
        if leg.watch || previous.room == leg.room {
            return Some(here());
        }
        let departure = day_start + i128::from(leg.start);
        let arrival = departure + i128::from(walk(&previous.room, &leg.room));
        if departure > 0 && i128::from(tick) < arrival {
            return Some(RoutineAt {
                walking: Some((previous.room.clone(), arrival as u64)),
                ..here()
            });
        }
        Some(here())
    }

    /// The watchkeeper of `vessel` at `tick` by the routine: the member whose watch covers it,
    /// if any (section 3.3).
    pub(crate) fn watchkeeper(&self, vessel: EntityId, tick: u64) -> Option<EntityId> {
        let definition = self.definition.as_ref()?;
        let keepers = self.watchkeepers(vessel);
        let watch = Self::watch_length(definition, keepers.len());
        if watch == 0 {
            return None;
        }
        let day = ticks(DAY_MINUTES);
        let local = (tick + day - definition.ship_time_offset % day) % day;
        keepers.get((local / watch) as usize).copied()
    }
}
