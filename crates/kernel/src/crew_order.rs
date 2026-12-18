//! Orders of the commander to a crew member and the return to the routine
//! (`specs/noyau/ordres-a-l-equipage.md`), and the wait of an outgoing watchkeeper for a late
//! relief (`specs/noyau/routine-de-l-equipage.md`, section 3.5). The state of each member
//! follows from the facts alone; no profession, genre, activity nor length is written here.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde::Serialize;

use crate::catalog::Catalog;
use crate::fact::{CrewOrderEnd, CrewOrderKind, EntityId, Fact, FactPayload};
use crate::intent::{CrewCommand, CrewRefusal, IntentRejection};
use crate::market::as_pairs;
use crate::presence::{Presence, RoomOf, route};

/// What a crew member follows (section 3.7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CrewState {
    Routine,
    Order {
        kind: CrewOrderKind,
        room: Option<String>,
        until_tick: Option<u64>,
    },
    Rejoining,
}

/// Why a member is out of its routine.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) enum Hold {
    /// Under an order; `room` once known, `until` once its end is.
    Order {
        kind: CrewOrderKind,
        ordered_by: EntityId,
        room: Option<String>,
        until: Option<u64>,
    },
    /// Relieved of its watch by a `watch` order, until `until`.
    Relieved { until: u64 },
    /// Back to its routine at its next change of room.
    Rejoining,
}

/// A crew member out of its routine.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Held {
    pub(crate) vessel: EntityId,
    pub(crate) hold: Hold,
    /// The tick the hold began.
    pub(crate) since: u64,
    /// The last tick something happened to it (its start, a change of room, its leader's) and the fact that did: what it owes at that tick has that cause.
    pub(crate) last: u64,
    pub(crate) cause: String,
    /// The room where it stands.
    pub(crate) room: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Handover {
    pub(crate) to: EntityId,
    pub(crate) until: u64,
}

/// A late relief that arrived before the wait ran out: its fact is owed at `tick`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Late {
    tick: u64,
    waiting: EntityId,
    late: EntityId,
    waited: u64,
    cause: String,
}

/// The orders under way in a region.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Orders {
    #[serde(serialize_with = "as_pairs")]
    pub(crate) held: BTreeMap<EntityId, Held>,
    /// The watch handed over by an order, by vessel.
    #[serde(serialize_with = "as_pairs")]
    pub(crate) handovers: BTreeMap<EntityId, Handover>,
    /// The first tick of the last watch whose late relief is settled, by vessel.
    #[serde(serialize_with = "as_pairs")]
    settled: BTreeMap<EntityId, u64>,
    #[serde(serialize_with = "as_pairs")]
    late: BTreeMap<EntityId, Late>,
}

impl Orders {
    pub(crate) fn is_empty(&self) -> bool {
        self.held.is_empty()
            && self.handovers.is_empty()
            && self.settled.is_empty()
            && self.late.is_empty()
    }
}

/// The facts an accepted order writes (section 3.3 to 3.5): what it supersedes, its own fact,
/// and what follows from it at the same tick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OrderFacts {
    pub(crate) before: Vec<FactPayload>,
    pub(crate) main: FactPayload,
    pub(crate) after: Vec<FactPayload>,
}

/// What is owed aboard at a tick: its tick, its cause and its fact.
pub(crate) type Due = (u64, String, FactPayload);

impl Presence {
    /// The hold of `character` at `tick`, unless it is back in its routine: a relieved
    /// watchkeeper is, once its relief ends, if it stands in the room of its routine.
    pub(crate) fn held_at<'a>(
        &self,
        character: EntityId,
        tick: u64,
        catalog: &Catalog,
        class_of: impl Fn(EntityId) -> Option<&'a str> + Copy,
    ) -> Option<&Held> {
        let held = self.orders.held.get(&character)?;
        if let Hold::Relieved { until } = held.hold
            && until <= tick
            && self.routine_room(character, until, catalog, class_of) == Some(held.room.clone())
        {
            return None;
        }
        Some(held)
    }

    /// The room the routine gives `character` at `tick`: where it stands.
    fn routine_room<'a>(
        &self,
        character: EntityId,
        tick: u64,
        catalog: &Catalog,
        class_of: impl Fn(EntityId) -> Option<&'a str> + Copy,
    ) -> Option<String> {
        self.routine_of(character, tick, catalog, class_of)
            .map(|at| at.room)
    }

    /// The room where `character` stands.
    fn standing<'a>(
        &self,
        character: EntityId,
        tick: u64,
        catalog: &Catalog,
        class_of: impl Fn(EntityId) -> Option<&'a str> + Copy,
    ) -> String {
        match self.room_of(character, tick, catalog, class_of) {
            RoomOf::InRoom { room, .. } => room,
            RoomOf::NotAboard => String::new(),
        }
    }

    /// The outgoing watchkeeper of `vessel` that waits at `tick` for a late relief, with the
    /// first tick of the watch it waits to hand over (section 3.5 of the routine).
    pub(crate) fn waiting<'a>(
        &self,
        vessel: EntityId,
        tick: u64,
        catalog: &Catalog,
        class_of: impl Fn(EntityId) -> Option<&'a str> + Copy,
    ) -> Option<(EntityId, u64)> {
        if self
            .orders
            .handovers
            .get(&vessel)
            .is_some_and(|h| tick < h.until)
        {
            return None;
        }
        let (late, start, _) = self.routine.watch_at(vessel, tick)?;
        let wait = self.routine.relief_wait()?;
        if tick > start + wait || self.orders.settled.get(&vessel) == Some(&start) {
            return None;
        }
        let held = self.held_at(late, tick, catalog, class_of)?;
        if held.since > start {
            return None;
        }
        let waiting = self.routine.watchkeeper(vessel, start.checked_sub(1)?)?;
        if waiting == late || self.held_at(waiting, tick, catalog, class_of).is_some() {
            return None;
        }
        Some((waiting, start))
    }

    /// The watchkeeper of `vessel` at `tick`: the one an order gave the watch to, the outgoing
    /// one waiting for a late relief, or the one of the routine if it keeps to it.
    pub(crate) fn effective_watchkeeper<'a>(
        &self,
        vessel: EntityId,
        tick: u64,
        catalog: &Catalog,
        class_of: impl Fn(EntityId) -> Option<&'a str> + Copy,
    ) -> Option<EntityId> {
        if let Some(handover) = self.orders.handovers.get(&vessel)
            && tick < handover.until
        {
            return Some(handover.to);
        }
        if let Some((waiting, _)) = self.waiting(vessel, tick, catalog, class_of) {
            return Some(waiting);
        }
        let keeper = self.routine.watchkeeper(vessel, tick)?;
        self.held_at(keeper, tick, catalog, class_of)
            .is_none()
            .then_some(keeper)
    }

    /// What `character` follows at `tick` (section 3.7).
    pub(crate) fn crew_state<'a>(
        &self,
        character: EntityId,
        tick: u64,
        catalog: &Catalog,
        class_of: impl Fn(EntityId) -> Option<&'a str> + Copy,
    ) -> CrewState {
        match self.held_at(character, tick, catalog, class_of) {
            None => CrewState::Routine,
            Some(Held {
                hold: Hold::Order {
                    kind, room, until, ..
                },
                room: here,
                ..
            }) => CrewState::Order {
                kind: *kind,
                room: room.clone().or_else(|| Some(here.clone())),
                until_tick: *until,
            },
            Some(_) => CrewState::Rejoining,
        }
    }

    /// Takes into account a fact about orders, once the routine and the rooms have.
    pub(crate) fn follow_orders<'a>(
        &mut self,
        fact: &Fact,
        catalog: &Catalog,
        class_of: impl Fn(EntityId) -> Option<&'a str> + Copy,
    ) {
        let tick = fact.tick();
        let id = fact.id().to_string();
        match fact.payload() {
            FactPayload::CrewOrderAccepted {
                vessel,
                member,
                ordered_by,
                kind,
                room,
                until_tick,
                ..
            } => {
                let here = self.standing(*member, tick, catalog, class_of);
                self.orders.held.insert(
                    *member,
                    Held {
                        vessel: *vessel,
                        hold: Hold::Order {
                            kind: *kind,
                            ordered_by: *ordered_by,
                            room: room.clone(),
                            until: *until_tick,
                        },
                        since: tick,
                        last: tick,
                        cause: id,
                        room: here,
                    },
                );
            }
            FactPayload::CrewWatchHandedOver {
                vessel,
                from,
                to,
                until_tick,
            } => {
                self.orders.handovers.insert(
                    *vessel,
                    Handover {
                        to: *to,
                        until: *until_tick,
                    },
                );
                let ordered = matches!(
                    self.orders.held.get(from),
                    Some(Held {
                        hold: Hold::Order { .. },
                        ..
                    })
                );
                if !ordered && self.routine.follows(*from, *vessel) {
                    let here = self.standing(*from, tick, catalog, class_of);
                    self.orders.held.insert(
                        *from,
                        Held {
                            vessel: *vessel,
                            hold: Hold::Relieved { until: *until_tick },
                            since: tick,
                            last: tick,
                            cause: id,
                            room: here,
                        },
                    );
                }
            }
            FactPayload::CrewOrderEnded {
                vessel,
                member,
                kind,
                ..
            } => {
                if *kind == CrewOrderKind::Watch
                    && self
                        .orders
                        .handovers
                        .get(vessel)
                        .is_some_and(|h| h.to == *member)
                {
                    self.orders.handovers.remove(vessel);
                }
                if let Some(held) = self.orders.held.get_mut(member) {
                    held.hold = Hold::Rejoining;
                    held.last = tick;
                    held.cause = id;
                }
                self.settle(*member, tick, catalog, class_of);
            }
            FactPayload::CrewWatchReliefLate {
                vessel,
                waiting,
                waited_ticks,
                ..
            } => {
                self.orders
                    .settled
                    .insert(*vessel, tick.saturating_sub(*waited_ticks));
                self.orders.late.remove(vessel);
                // The outgoing watchkeeper leaves the bridge for the room of its routine.
                let bridge = Self::plan_of(catalog, class_of(*vessel))
                    .and_then(|plan| self.routine.watch_room(plan, *waiting));
                if let Some(bridge) = bridge {
                    self.orders.held.insert(
                        *waiting,
                        Held {
                            vessel: *vessel,
                            hold: Hold::Rejoining,
                            since: tick,
                            last: tick,
                            cause: id,
                            room: bridge,
                        },
                    );
                    self.settle(*waiting, tick, catalog, class_of);
                }
            }
            FactPayload::CharacterRoomChanged {
                character,
                vessel,
                from,
                to,
            } => {
                if let Some(held) = self.orders.held.get_mut(character) {
                    match &mut held.hold {
                        Hold::Order {
                            kind: CrewOrderKind::Pause,
                            room: room @ None,
                            ..
                        } => *room = Some(to.clone()),
                        Hold::Relieved { until } if *until <= tick => held.hold = Hold::Rejoining,
                        _ => {}
                    }
                } else if self.routine.follows(*character, *vessel) {
                    self.orders.held.insert(
                        *character,
                        Held {
                            vessel: *vessel,
                            hold: Hold::Rejoining,
                            since: tick,
                            last: tick,
                            cause: id.clone(),
                            room: from.clone(),
                        },
                    );
                }
                let lengths = self.routine.order_lengths();
                if let Some(held) = self.orders.held.get_mut(character) {
                    held.room = to.clone();
                    held.last = tick;
                    held.cause = id.clone();
                    if let Hold::Order {
                        kind,
                        room: Some(target),
                        until: until @ None,
                        ..
                    } = &mut held.hold
                        && target == to
                        && let Some((work, pause)) = lengths
                    {
                        match kind {
                            CrewOrderKind::Work => *until = Some(tick + work),
                            CrewOrderKind::Pause => *until = Some(tick + pause),
                            CrewOrderKind::Watch
                            | CrewOrderKind::Follow
                            | CrewOrderKind::Handle => {}
                        }
                    }
                }
                self.relief_arrived(*character, tick, &id, catalog, class_of);
                self.settle(*character, tick, catalog, class_of);
                self.leader_moved(*character, tick, &id);
            }
            FactPayload::VesselCrewMemberAssigned {
                vessel, character, ..
            } => {
                if self
                    .orders
                    .held
                    .get(character)
                    .is_some_and(|held| held.vessel != *vessel)
                {
                    self.orders.held.remove(character);
                }
                self.leader_moved(*character, tick, &id);
            }
            _ => {}
        }
    }

    /// Marks what follows `leader` as owing something at `tick`.
    fn leader_moved(&mut self, leader: EntityId, tick: u64, cause: &str) {
        for held in self.orders.held.values_mut() {
            if let Hold::Order {
                kind: CrewOrderKind::Follow,
                ordered_by,
                ..
            } = held.hold
                && ordered_by == leader
            {
                held.last = tick;
                held.cause = cause.to_string();
            }
        }
    }

    /// A member on its way back that stands in the room of its routine is back in it.
    fn settle<'a>(
        &mut self,
        character: EntityId,
        tick: u64,
        catalog: &Catalog,
        class_of: impl Fn(EntityId) -> Option<&'a str> + Copy,
    ) {
        let Some(held) = self.orders.held.get(&character) else {
            return;
        };
        if held.hold == Hold::Rejoining
            && self.routine_room(character, tick, catalog, class_of) == Some(held.room.clone())
        {
            self.orders.held.remove(&character);
        }
    }

    /// A late watchkeeper that reaches the bridge while the outgoing one waits relieves it:
    /// the late relief is owed at this tick, with the time waited.
    fn relief_arrived<'a>(
        &mut self,
        character: EntityId,
        tick: u64,
        cause: &str,
        catalog: &Catalog,
        class_of: impl Fn(EntityId) -> Option<&'a str> + Copy,
    ) {
        let Some(held) = self.orders.held.get(&character) else {
            return;
        };
        let vessel = held.vessel;
        if held.hold != Hold::Rejoining
            || self.routine.watchkeeper(vessel, tick) != Some(character)
            || self.routine_room(character, tick, catalog, class_of) != Some(held.room.clone())
        {
            return;
        }
        if let Some((waiting, start)) = self.waiting(vessel, tick, catalog, class_of) {
            self.orders.late.insert(
                vessel,
                Late {
                    tick,
                    waiting,
                    late: character,
                    waited: tick - start,
                    cause: cause.to_string(),
                },
            );
        }
    }

    /// The first fact the orders owe at or before `tick`, if any: by tick, then by member.
    pub(crate) fn order_due<'a>(
        &self,
        tick: u64,
        catalog: &Catalog,
        class_of: impl Fn(EntityId) -> Option<&'a str> + Copy,
    ) -> Option<Due> {
        let mut dues: Vec<Due> = Vec::new();
        for late in self
            .orders
            .late
            .iter()
            .map(|(vessel, late)| (*vessel, late))
        {
            let (vessel, late) = late;
            dues.push((
                late.tick,
                late.cause.clone(),
                FactPayload::CrewWatchReliefLate {
                    vessel,
                    waiting: late.waiting,
                    late: late.late,
                    waited_ticks: late.waited,
                },
            ));
        }
        for (&member, held) in &self.orders.held {
            if let Some(due) = self.held_due(member, held, tick, catalog, class_of) {
                dues.push(due);
            }
            if let Some(due) = self.relief_expired(member, held, catalog, class_of) {
                dues.push(due);
            }
        }
        dues.into_iter()
            .filter(|(at, _, _)| *at <= tick)
            .min_by_key(|(at, _, _)| *at)
    }

    /// What a held member owes: the end of its order, or a change of room.
    fn held_due<'a>(
        &self,
        member: EntityId,
        held: &Held,
        tick: u64,
        catalog: &Catalog,
        class_of: impl Fn(EntityId) -> Option<&'a str> + Copy,
    ) -> Option<Due> {
        let walk_to = |room: &str, at: u64| {
            let payload = self.walk(member, room, at, catalog, class_of).ok()?;
            Some((at, held.cause.clone(), payload))
        };
        let ended = |kind, reason, at| {
            let payload = FactPayload::CrewOrderEnded {
                vessel: held.vessel,
                member,
                kind,
                reason,
                code: None,
            };
            Some((at, held.cause.clone(), payload))
        };
        match &held.hold {
            Hold::Order {
                kind,
                until: Some(until),
                ..
            } => ended(*kind, CrewOrderEnd::Done, *until),
            Hold::Order {
                kind: CrewOrderKind::Follow,
                ordered_by,
                ..
            } => {
                if self.routine.vessel_of(*ordered_by) != Some(held.vessel) {
                    return ended(CrewOrderKind::Follow, CrewOrderEnd::Left, held.last);
                }
                let RoomOf::InRoom { room, .. } =
                    self.room_of(*ordered_by, held.last, catalog, class_of)
                else {
                    return None;
                };
                (room != held.room)
                    .then(|| walk_to(&room, held.last))
                    .flatten()
            }
            Hold::Order { .. } => None,
            Hold::Relieved { until } => {
                if *until > tick {
                    return None;
                }
                let room = self.routine_room(member, *until, catalog, class_of)?;
                (room != held.room)
                    .then(|| walk_to(&room, *until))
                    .flatten()
            }
            Hold::Rejoining => {
                let room = self.routine_room(member, held.last, catalog, class_of)?;
                (room != held.room)
                    .then(|| walk_to(&room, held.last))
                    .flatten()
            }
        }
    }

    /// The late relief owed when the wait for `late` runs out before it reaches the bridge.
    fn relief_expired<'a>(
        &self,
        late: EntityId,
        held: &Held,
        catalog: &Catalog,
        class_of: impl Fn(EntityId) -> Option<&'a str> + Copy,
    ) -> Option<Due> {
        let vessel = held.vessel;
        let start = self.routine.next_watch(vessel, late, held.since)?;
        if self
            .orders
            .settled
            .get(&vessel)
            .is_some_and(|settled| *settled >= start)
            || self.orders.late.contains_key(&vessel)
        {
            return None;
        }
        let wait = self.routine.relief_wait()?;
        let end = start + wait;
        self.held_at(late, start, catalog, class_of)?;
        let (waiting, from) = self.waiting(vessel, start, catalog, class_of)?;
        (from == start).then(|| {
            (
                end,
                held.cause.clone(),
                FactPayload::CrewWatchReliefLate {
                    vessel,
                    waiting,
                    late,
                    waited_ticks: wait,
                },
            )
        })
    }

    /// The facts of the order `command` of `commander` to the crew member numbered `number`
    /// at `tick`, or its refusal, in the order of section 3.3.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn order<'a>(
        &self,
        commander: EntityId,
        number: u64,
        command: &CrewCommand,
        by_intercom: bool,
        tick: u64,
        catalog: &Catalog,
        class_of: impl Fn(EntityId) -> Option<&'a str> + Copy,
    ) -> Result<OrderFacts, IntentRejection> {
        let refused = |refusal| Err(IntentRejection::Crew(refusal));
        let routine = &self.routine;
        // 1. The commander belongs to a crew, and its profession commands.
        let Some(vessel) = routine
            .vessel_of(commander)
            .filter(|_| routine.commands(commander))
        else {
            return refused(CrewRefusal::NotInCommand);
        };
        // 2. Another member of that crew, that no account controls.
        let crew = routine.crew(vessel);
        let member = usize::try_from(number)
            .ok()
            .and_then(|n| n.checked_sub(1))
            .and_then(|i| crew.get(i).copied())
            .filter(|m| *m != commander && !routine.is_controlled(*m));
        let Some(member) = member else {
            return refused(CrewRefusal::UnknownMember);
        };
        // 3. In the same room, unless the order comes by the intercom (section 3.10): the
        // commander then reaches a member of its vessel wherever it is, but must still stand
        // aboard.
        let room = |character| match self.room_of(character, tick, catalog, class_of) {
            RoomOf::InRoom { vessel: v, room } if v == vessel => Some(room),
            _ => None,
        };
        let here = match (room(commander), room(member)) {
            (Some(a), Some(b)) if by_intercom || a == b => b,
            _ => return refused(CrewRefusal::OutOfEarshot),
        };
        // 4. Not in an activity that bars orders.
        let held = self.held_at(member, tick, catalog, class_of);
        if held.is_none()
            && let Some(at) = self.routine_of(member, tick, catalog, class_of)
            && routine.bars_orders(&at.activity)
        {
            return refused(CrewRefusal::Asleep);
        }
        let Some(plan) = Self::plan_of(catalog, class_of(vessel)) else {
            return refused(CrewRefusal::OutOfEarshot);
        };
        let (work, pause) = routine.order_lengths().unwrap_or_default();
        let current = match held.map(|h| &h.hold) {
            Some(Hold::Order {
                kind, ordered_by, ..
            }) => Some((*kind, *ordered_by)),
            _ => None,
        };
        let superseded = |kind| FactPayload::CrewOrderEnded {
            vessel,
            member,
            kind,
            reason: CrewOrderEnd::Superseded,
            code: None,
        };
        let accepted = |kind, room: Option<String>, until_tick| FactPayload::CrewOrderAccepted {
            vessel,
            member,
            ordered_by: commander,
            kind,
            room,
            until_tick,
            direction: None,
            container: None,
        };
        let walk = |character, to: &str| {
            (here != to)
                .then(|| self.walk(character, to, tick, catalog, class_of).ok())
                .flatten()
        };
        let mut facts = OrderFacts {
            before: current
                .map(|(kind, _)| superseded(kind))
                .into_iter()
                .collect(),
            main: FactPayload::CrewOrderEnded {
                vessel,
                member,
                kind: CrewOrderKind::Follow,
                reason: CrewOrderEnd::Released,
                code: None,
            },
            after: Vec::new(),
        };
        // 5. What each order needs.
        match command {
            CrewCommand::Work { room } => {
                let Some(target) = plan.pieces.iter().find(|p| p.piece == *room) else {
                    return Err(IntentRejection::Move(
                        crate::presence::MoveRefusal::RoomUnknown,
                    ));
                };
                if target.private_to_captain {
                    return Err(IntentRejection::Move(
                        crate::presence::MoveRefusal::PrivateCabin,
                    ));
                }
                if route(plan, &here, &target.piece, &[]).is_none() {
                    return Err(IntentRejection::Move(
                        crate::presence::MoveRefusal::RoomUnreachable,
                    ));
                }
                let until = (here == *room).then_some(tick + work);
                facts.main = accepted(CrewOrderKind::Work, Some(room.clone()), until);
                facts.after.extend(walk(member, room));
            }
            CrewCommand::Pause => {
                let room = routine
                    .pause_room(plan, member)
                    .unwrap_or_else(|| here.clone());
                let until = (here == room).then_some(tick + pause);
                facts.main = accepted(CrewOrderKind::Pause, Some(room.clone()), until);
                facts.after.extend(walk(member, &room));
            }
            CrewCommand::Follow => {
                facts.main = accepted(CrewOrderKind::Follow, None, None);
            }
            CrewCommand::Watch => {
                let Some((keeper, _, end)) = routine.watch_at(vessel, tick) else {
                    return refused(CrewRefusal::NoWatch);
                };
                let effective = self.effective_watchkeeper(vessel, tick, catalog, class_of);
                if effective == Some(member) {
                    return refused(CrewRefusal::AlreadyOnWatch);
                }
                let bridge = routine
                    .watch_room(plan, member)
                    .unwrap_or_else(|| here.clone());
                facts.main = accepted(CrewOrderKind::Watch, Some(bridge.clone()), Some(end));
                let from = effective.unwrap_or(keeper);
                if from != member {
                    let from_held = self.held_at(from, tick, catalog, class_of);
                    if let Some(Hold::Order { kind, .. }) = from_held.map(|h| &h.hold) {
                        facts.after.push(FactPayload::CrewOrderEnded {
                            vessel,
                            member: from,
                            kind: *kind,
                            reason: CrewOrderEnd::Superseded,
                            code: None,
                        });
                    }
                    facts.after.push(FactPayload::CrewWatchHandedOver {
                        vessel,
                        from,
                        to: member,
                        until_tick: end,
                    });
                }
                facts.after.extend(walk(member, &bridge));
                let relieved = from != member
                    && self.held_at(from, tick, catalog, class_of).is_none()
                    && routine.follows(from, vessel);
                if relieved
                    && let Some(rest) = routine.rest_room(plan, from)
                    && let RoomOf::InRoom { room: at, .. } =
                        self.room_of(from, tick, catalog, class_of)
                    && at != rest
                {
                    facts
                        .after
                        .extend(self.walk(from, &rest, tick, catalog, class_of).ok());
                }
            }
            CrewCommand::Handle {
                direction,
                container,
            } => {
                facts.main = FactPayload::CrewOrderAccepted {
                    vessel,
                    member,
                    ordered_by: commander,
                    kind: CrewOrderKind::Handle,
                    room: None,
                    until_tick: None,
                    direction: Some(*direction),
                    container: *container,
                };
            }
            CrewCommand::Release => {
                let kind = match current {
                    Some((kind @ (CrewOrderKind::Follow | CrewOrderKind::Handle), by))
                        if by == commander =>
                    {
                        kind
                    }
                    _ => return refused(CrewRefusal::NotFollowing),
                };
                facts.before.clear();
                facts.main = FactPayload::CrewOrderEnded {
                    vessel,
                    member,
                    kind,
                    reason: CrewOrderEnd::Released,
                    code: None,
                };
            }
        }
        Ok(facts)
    }
}
