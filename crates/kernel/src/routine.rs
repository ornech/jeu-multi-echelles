//! Routine of the crew (`specs/noyau/routine-de-l-equipage.md`): the watch each crew member
//! keeps in turn, the day plan that follows it and the room of each segment, deduced from the
//! crew, the plan, the data and the tick, with no fact. No activity, genre, profession nor
//! length is written here: the routine definition gives them.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use serde::Serialize;

use crate::fact::{
    BreakKind, DaySegment, DeckPlan, EntityId, Fact, FactPayload, SegmentPart, Workplace,
};
use crate::rng::{Context, ContextKind, DrawKey, DrawType, bounded};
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
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Definition {
    segments: Vec<DaySegment>,
    workplaces: Vec<Workplace>,
    watch_cap: u64,
    fallback_genre: String,
    relief_wait: u64,
    ship_time_offset: u64,
    ordered_work: u64,
    pause: u64,
    pause_genre: String,
    commanding_professions: Vec<String>,
    no_order_activities: Vec<String>,
    breaks: Vec<BreakKind>,
    break_every: u64,
    break_activities: Vec<String>,
}

/// A stretch of a member's day: an activity in one room, from `start` ticks after the start of
/// its watch until the next leg.
#[derive(Clone, Debug)]
struct Leg<'a> {
    activity: &'a str,
    room: String,
    start: u64,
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
    /// The played characters serving aboard the vessel of another one: they command nothing.
    #[serde(skip)]
    guests: BTreeSet<EntityId>,
    /// The crew of each vessel.
    #[serde(skip)]
    crews: BTreeMap<EntityId, BTreeSet<EntityId>>,
    /// The seed of the counter-based draws, from the header of the FactLog (section 3.7).
    #[serde(skip)]
    seed: u64,
}

/// The room of `genre` in `plan` for the member of crew rank `seat`: with several rooms of
/// that genre, the room of rank `seat` modulo their number, by room identifier (section 3.4).
fn room_of_genre(plan: &DeckPlan, genre: &str, seat: usize) -> Option<String> {
    let mut rooms: Vec<&String> = plan
        .pieces
        .iter()
        .filter(|p| p.kind == genre && !p.private_to_captain)
        .map(|p| &p.piece)
        .collect();
    rooms.sort();
    (!rooms.is_empty()).then(|| rooms[seat % rooms.len()].clone())
}

impl Routine {
    pub(crate) fn is_unused(&self) -> bool {
        self.definition.is_none()
    }

    pub(crate) fn follow(&mut self, fact: &Fact) {
        match crate::crew_guest::service_change(fact) {
            Some((guest, true)) => {
                self.guests.insert(guest);
            }
            Some((guest, false)) => {
                self.guests.remove(&guest);
            }
            None => {}
        }
        match fact.payload() {
            FactPayload::CrewRoutineDefined {
                segments,
                workplaces,
                watch_cap_minutes,
                fallback_genre,
                relief_wait_minutes,
                ship_time_offset_minutes,
                ordered_work_minutes,
                pause_minutes,
                pause_genre,
                commanding_professions,
                no_order_activities,
                breaks,
                break_every_minutes,
                break_activities,
                ..
            } => {
                self.definition = Some(Definition {
                    segments: segments.clone(),
                    workplaces: workplaces.clone(),
                    watch_cap: ticks(*watch_cap_minutes),
                    fallback_genre: fallback_genre.clone(),
                    relief_wait: ticks(*relief_wait_minutes),
                    ship_time_offset: ticks(*ship_time_offset_minutes),
                    ordered_work: ticks(*ordered_work_minutes),
                    pause: ticks(*pause_minutes),
                    pause_genre: pause_genre.clone(),
                    commanding_professions: commanding_professions.clone(),
                    no_order_activities: no_order_activities.clone(),
                    breaks: breaks.clone(),
                    break_every: ticks(*break_every_minutes),
                    break_activities: break_activities.clone(),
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
        seat: usize,
        watch: u64,
    ) -> Option<Vec<Leg<'a>>> {
        let day = ticks(DAY_MINUTES);
        let length_of = |segment: &DaySegment| match segment.part {
            Some(SegmentPart::Watch) => watch,
            Some(SegmentPart::Rest) => 0,
            None => ticks(segment.minutes.unwrap_or(0)),
        };
        let fixed: u64 = definition.segments.iter().map(length_of).sum();
        let fallback = room_of_genre(plan, &definition.fallback_genre, seat)?;
        let room_or_fallback = |room: Option<String>| room.unwrap_or_else(|| fallback.clone());
        let has_room = |id: &str| plan.pieces.iter().any(|p| p.piece == id);
        let mut legs = Vec::new();
        let mut start = 0;
        for segment in &definition.segments {
            let length = match segment.part {
                Some(SegmentPart::Rest) => day.saturating_sub(fixed),
                _ => length_of(segment),
            };
            let mut push = |room: String, length: u64, start: u64| {
                if length > 0 {
                    legs.push(Leg {
                        activity: &segment.activity,
                        room,
                        start,
                    });
                }
            };
            if let Some(genre) = &segment.genre {
                push(
                    room_or_fallback(room_of_genre(plan, genre, seat)),
                    length,
                    start,
                );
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

    /// Where the routine puts `character` of `vessel` at `tick` in `plan`: the room of its
    /// segment from the segment's first tick; `None` if it follows no routine (section 3.4 and
    /// 3.5).
    pub(crate) fn at(
        &self,
        character: EntityId,
        vessel: EntityId,
        plan: &DeckPlan,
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
            self.seat(character),
            watch,
        )?;
        let day = ticks(DAY_MINUTES);
        let offset = (definition.ship_time_offset + rank * watch) % day;
        // Ticks since the start of the member's current day.
        let local = (tick + day - offset) % day;
        let index = legs
            .iter()
            .rposition(|leg| leg.start <= local)
            .unwrap_or(legs.len() - 1);
        let leg = &legs[index];
        let end = legs.get(index + 1).map_or(day, |next| next.start);
        if let Some(pause) = self.break_at(
            definition,
            character,
            vessel,
            plan,
            tick + day - offset,
            leg,
            end,
        ) {
            return Some(pause);
        }
        Some(RoutineAt {
            activity: leg.activity.into(),
            room: leg.room.clone(),
        })
    }

    /// The break `character` of `vessel` takes at `abs` ticks of its own time, if any: in each
    /// window of `break_every`, one kind of break drawn among those with a room in `plan`, at a
    /// drawn start, kept only if it fits wholly in `leg`, which ends at `end` (section 3.7).
    #[allow(clippy::too_many_arguments)]
    fn break_at(
        &self,
        definition: &Definition,
        character: EntityId,
        vessel: EntityId,
        plan: &DeckPlan,
        abs: u64,
        leg: &Leg<'_>,
        end: u64,
    ) -> Option<RoutineAt> {
        let every = definition.break_every;
        if every == 0
            || !definition
                .break_activities
                .iter()
                .any(|a| a == leg.activity)
        {
            return None;
        }
        let seat = self.seat(character);
        let kinds: Vec<(&BreakKind, String)> = definition
            .breaks
            .iter()
            .filter_map(|kind| room_of_genre(plan, &kind.genre, seat).map(|room| (kind, room)))
            .collect();
        if kinds.is_empty() {
            return None;
        }
        let window = abs / every;
        let key = DrawKey {
            seed: self.seed,
            entity: character,
            context: Context::new(ContextKind::Bubble, vessel.0).ok()?,
            local_tick: window,
            draw_type: DrawType::Pause,
        };
        let (kind, room) = &kinds[bounded(&key, 0, kinds.len() as u64).ok()? as usize];
        let length = ticks(kind.minutes);
        if length > every {
            return None;
        }
        let start = window * every + bounded(&key, 1, every - length + 1).ok()?;
        if abs < start || abs >= start + length {
            return None;
        }
        let day = ticks(DAY_MINUTES);
        let local_start = start % day;
        if local_start < leg.start || local_start + length > end {
            return None;
        }
        Some(RoutineAt {
            activity: kind.activity.clone(),
            room: room.clone(),
        })
    }

    /// Sets the seed of the draws of the breaks.
    pub(crate) fn set_seed(&mut self, seed: u64) {
        self.seed = seed;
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

    /// The crew of `vessel`, by entity identifier: the crew number is the rank from 1
    /// (`specs/noyau/ordres-a-l-equipage.md`, section 3.2).
    pub(crate) fn crew(&self, vessel: EntityId) -> Vec<EntityId> {
        self.crews
            .get(&vessel)
            .map_or_else(Vec::new, |crew| crew.iter().copied().collect())
    }

    /// The vessel whose crew `character` belongs to.
    pub(crate) fn vessel_of(&self, character: EntityId) -> Option<EntityId> {
        self.crews
            .iter()
            .find_map(|(vessel, crew)| crew.contains(&character).then_some(*vessel))
    }

    pub(crate) fn is_controlled(&self, character: EntityId) -> bool {
        self.controlled.contains(&character)
    }

    /// Whether `character` may give an order: its profession is one of the data's.
    pub(crate) fn commands(&self, character: EntityId) -> bool {
        if self.guests.contains(&character) {
            return false;
        }
        let (Some(definition), Some(profession)) =
            (self.definition.as_ref(), self.professions.get(&character))
        else {
            return false;
        };
        definition.commanding_professions.contains(profession)
    }

    /// Whether `activity` bars any order.
    pub(crate) fn bars_orders(&self, activity: &str) -> bool {
        self.definition
            .as_ref()
            .is_some_and(|d| d.no_order_activities.iter().any(|a| a == activity))
    }

    /// The ticks an ordered work and a pause last.
    pub(crate) fn order_lengths(&self) -> Option<(u64, u64)> {
        let d = self.definition.as_ref()?;
        Some((d.ordered_work, d.pause))
    }

    /// The longest wait for a late relief, in ticks.
    pub(crate) fn relief_wait(&self) -> Option<u64> {
        Some(self.definition.as_ref()?.relief_wait)
    }

    /// The rank of `character` in the crew of its vessel, by entity identifier, members an
    /// account controls included; 0 outside any crew (section 3.4).
    fn seat(&self, character: EntityId) -> usize {
        self.vessel_of(character)
            .and_then(|vessel| self.crew(vessel).iter().position(|c| *c == character))
            .unwrap_or(0)
    }

    /// The room of `genre` in `plan` for `member`, or of the fallback genre.
    fn room_or_fallback(
        &self,
        plan: &DeckPlan,
        member: EntityId,
        genre: Option<&str>,
    ) -> Option<String> {
        let definition = self.definition.as_ref()?;
        let seat = self.seat(member);
        genre
            .and_then(|genre| room_of_genre(plan, genre, seat))
            .or_else(|| room_of_genre(plan, &definition.fallback_genre, seat))
    }

    fn segment_genre(&self, part: SegmentPart) -> Option<&str> {
        let definition = self.definition.as_ref()?;
        let segment = definition.segments.iter().find(|s| s.part == Some(part))?;
        segment.genre.as_deref()
    }

    /// The room of the watch in `plan` for `member`.
    pub(crate) fn watch_room(&self, plan: &DeckPlan, member: EntityId) -> Option<String> {
        self.room_or_fallback(plan, member, self.segment_genre(SegmentPart::Watch))
    }

    /// The room of the rest of the day in `plan` for `member`, where a relieved watchkeeper
    /// goes.
    pub(crate) fn rest_room(&self, plan: &DeckPlan, member: EntityId) -> Option<String> {
        self.room_or_fallback(plan, member, self.segment_genre(SegmentPart::Rest))
    }

    /// The room of a pause in `plan` for `member`.
    pub(crate) fn pause_room(&self, plan: &DeckPlan, member: EntityId) -> Option<String> {
        let genre = self.definition.as_ref()?.pause_genre.as_str();
        self.room_or_fallback(plan, member, Some(genre))
    }

    /// The watch of `vessel` under way at `tick` by the routine: its watchkeeper, its first
    /// tick and its end.
    pub(crate) fn watch_at(&self, vessel: EntityId, tick: u64) -> Option<(EntityId, u64, u64)> {
        let keeper = self.watchkeeper(vessel, tick)?;
        let definition = self.definition.as_ref()?;
        let watch = Self::watch_length(definition, self.watchkeepers(vessel).len());
        let day = ticks(DAY_MINUTES);
        let local = (tick + day - definition.ship_time_offset % day) % day;
        let start = tick - local % watch;
        Some((keeper, start, start + watch))
    }

    /// The first tick, at or after `from`, of a watch of `member` aboard `vessel`.
    pub(crate) fn next_watch(&self, vessel: EntityId, member: EntityId, from: u64) -> Option<u64> {
        let definition = self.definition.as_ref()?;
        let keepers = self.watchkeepers(vessel);
        let rank = keepers.iter().position(|c| *c == member)? as u64;
        let watch = Self::watch_length(definition, keepers.len());
        let day = ticks(DAY_MINUTES);
        let offset = (definition.ship_time_offset + rank * watch) % day;
        let local = (from + day - offset) % day;
        Some(if local == 0 { from } else { from + day - local })
    }
}
