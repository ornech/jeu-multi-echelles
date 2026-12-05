//! Presence aboard (`specs/noyau/presence-a-bord.md`): the room of its vessel where a character
//! stands, and its changes of room, which take effect at the tick they are decided. No room genre
//! is written here: the presence convention gives them.

use alloc::collections::{BTreeMap, BinaryHeap};
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Reverse;

use serde::Serialize;

use crate::catalog::Catalog;
use crate::crew_order::{Due, Orders};
use crate::fact::{DeckPiece, DeckPlan, EntityId, Fact, FactPayload};
use crate::market::as_pairs;
use crate::routine::{Routine, RoutineAt};

/// Where a character is aboard (section 3.6): the truth of the engine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RoomOf {
    InRoom { vessel: EntityId, room: String },
    NotAboard,
}

/// Why a move was refused (section 3.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveRefusal {
    NotInRoom,
    RoomUnknown,
    SameRoom,
    RoomUnreachable,
    CrewOnly,
}

impl MoveRefusal {
    pub fn reason(self) -> &'static str {
        match self {
            MoveRefusal::NotInRoom => "presence.not_in_room",
            MoveRefusal::RoomUnknown => "presence.room_unknown",
            MoveRefusal::SameRoom => "presence.same_room",
            MoveRefusal::RoomUnreachable => "presence.room_unreachable",
            MoveRefusal::CrewOnly => "presence.crew_only",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Convention {
    starting_genre: String,
    crew_only_genres: Vec<String>,
}

/// The rooms of a region.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Presence {
    convention: Option<Convention>,
    /// The room a change of room led to; a crew member absent from it stands in the starting room.
    #[serde(serialize_with = "as_pairs")]
    rooms: BTreeMap<EntityId, (EntityId, String)>,
    /// The routine of the crew members no account controls
    /// (`specs/noyau/routine-de-l-equipage.md`).
    #[serde(skip_serializing_if = "Routine::is_unused")]
    pub(crate) routine: Routine,
    /// The orders under way (`specs/noyau/ordres-a-l-equipage.md`).
    #[serde(skip_serializing_if = "Orders::is_empty")]
    pub(crate) orders: Orders,
    /// The speech definition (`specs/noyau/paroles-de-l-equipage.md`, section 3.1).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) speech: Option<crate::speech::Definition>,
    /// Index of the crews: the vessel of each crew member, given by the entities.
    #[serde(skip)]
    crew_vessel: BTreeMap<EntityId, EntityId>,
}

/// The centre of a rectangle of the plan, in millimetres.
fn centre(rect: [u64; 4]) -> (u64, u64) {
    (
        rect[0] * 1000 + rect[2] * 500,
        rect[1] * 1000 + rect[3] * 500,
    )
}

fn manhattan(a: (u64, u64), b: (u64, u64)) -> u64 {
    a.0.abs_diff(b.0) + a.1.abs_diff(b.1)
}

fn piece<'a>(plan: &'a DeckPlan, id: &str) -> Option<&'a DeckPiece> {
    plan.pieces.iter().find(|p| p.piece == id)
}

/// The shortest way from `from` to `to` through the doors, as its length in millimetres
/// (section 3.4); at equal length, the first by the identifiers of its rooms. A room whose
/// genre is in `closed` is neither entered nor crossed.
pub(crate) fn route(plan: &DeckPlan, from: &str, to: &str, closed: &[String]) -> Option<u64> {
    let start = piece(plan, from)?;
    let open = |p: &DeckPiece| !closed.contains(&p.kind);
    let mut best: BTreeMap<&str, (u64, Vec<&str>)> = BTreeMap::new();
    let mut queue = BinaryHeap::new();
    queue.push(Reverse((0u64, vec![start.piece.as_str()])));
    while let Some(Reverse((length, path))) = queue.pop() {
        let here = *path.last()?;
        if best.contains_key(here) {
            continue;
        }
        best.insert(here, (length, path.clone()));
        if here == to {
            return Some(length);
        }
        let here_centre = centre(piece(plan, here)?.rect);
        for door in &plan.doors {
            let next = match &door.between {
                [a, b] if a == here => b,
                [a, b] if b == here => a,
                _ => continue,
            };
            let Some(next_piece) = piece(plan, next).filter(|p| open(p)) else {
                continue;
            };
            let door_centre = centre(door.rect);
            let step = manhattan(here_centre, door_centre)
                + manhattan(door_centre, centre(next_piece.rect));
            let mut longer = path.clone();
            longer.push(next_piece.piece.as_str());
            queue.push(Reverse((length + step, longer)));
        }
    }
    None
}

impl Presence {
    pub(crate) fn is_unused(&self) -> bool {
        self.convention.is_none()
            && self.rooms.is_empty()
            && self.speech.is_none()
            && self.routine.is_unused()
            && self.orders.is_empty()
    }

    pub(crate) fn follow<'a>(
        &mut self,
        fact: &Fact,
        catalog: &Catalog,
        class_of: impl Fn(EntityId) -> Option<&'a str> + Copy,
    ) {
        self.follow_rooms(fact);
        self.follow_orders(fact, catalog, class_of);
    }

    fn follow_rooms(&mut self, fact: &Fact) {
        self.routine.follow(fact);
        if let Some(speech) = crate::speech::Definition::from_fact(fact) {
            self.speech = Some(speech);
        }
        match fact.payload() {
            FactPayload::PresenceConventionDefined {
                starting_genre,
                crew_only_genres,
                ..
            } => {
                self.convention = Some(Convention {
                    starting_genre: starting_genre.clone(),
                    crew_only_genres: crew_only_genres.clone(),
                });
            }
            FactPayload::VesselCrewMemberAssigned {
                vessel, character, ..
            } => {
                self.crew_vessel.insert(*character, *vessel);
            }
            FactPayload::CharacterRoomChanged {
                character,
                vessel,
                to,
                ..
            } => {
                self.rooms.insert(*character, (*vessel, to.clone()));
            }
            _ => {}
        }
    }

    pub(crate) fn plan_of<'a>(catalog: &'a Catalog, class: Option<&str>) -> Option<&'a DeckPlan> {
        catalog.vessel_class(class?).map(|c| &c.plan)
    }

    /// The room of the starting genre in a plan, if there is exactly one.
    fn starting_room(&self, plan: &DeckPlan) -> Option<String> {
        let genre = &self.convention.as_ref()?.starting_genre;
        let mut rooms = plan.pieces.iter().filter(|p| &p.kind == genre);
        let room = rooms.next()?;
        rooms.next().is_none().then(|| room.piece.clone())
    }

    /// Where `character` stands at `tick`; `class_of` gives the class of a vessel. A crew
    /// member that follows its routine stands where the routine puts it.
    pub(crate) fn room_of<'a>(
        &self,
        character: EntityId,
        tick: u64,
        catalog: &Catalog,
        class_of: impl Fn(EntityId) -> Option<&'a str> + Copy,
    ) -> RoomOf {
        // Out of its routine: where its order or its return brought it.
        if let Some(held) = self.held_at(character, tick, catalog, class_of) {
            return RoomOf::InRoom {
                vessel: held.vessel,
                room: held.room.clone(),
            };
        }
        if let Some(at) = self.routine_of(character, tick, catalog, class_of) {
            let vessel = self.crew_vessel[&character];
            // An outgoing watchkeeper waiting for a late relief stays on the bridge.
            if self
                .waiting(vessel, tick, catalog, class_of)
                .is_some_and(|(waiting, _)| waiting == character)
                && let Some(bridge) = Self::plan_of(catalog, class_of(vessel))
                    .and_then(|plan| self.routine.watch_room(plan, character))
            {
                return RoomOf::InRoom {
                    vessel,
                    room: bridge,
                };
            }
            return RoomOf::InRoom {
                vessel,
                room: at.room,
            };
        }
        if let Some((vessel, room)) = self.rooms.get(&character) {
            return RoomOf::InRoom {
                vessel: *vessel,
                room: room.clone(),
            };
        }
        let Some(&vessel) = self.crew_vessel.get(&character) else {
            return RoomOf::NotAboard;
        };
        match Self::plan_of(catalog, class_of(vessel)).and_then(|p| self.starting_room(p)) {
            Some(room) => RoomOf::InRoom { vessel, room },
            None => RoomOf::NotAboard,
        }
    }

    /// Where the routine puts `character` at `tick`, if it follows one
    /// (`specs/noyau/routine-de-l-equipage.md`, section 3.6).
    pub(crate) fn routine_of<'a>(
        &self,
        character: EntityId,
        tick: u64,
        catalog: &Catalog,
        class_of: impl Fn(EntityId) -> Option<&'a str> + Copy,
    ) -> Option<RoutineAt> {
        let vessel = *self.crew_vessel.get(&character)?;
        let plan = Self::plan_of(catalog, class_of(vessel))?;
        self.routine.at(character, vessel, plan, tick)
    }

    /// The fact a move of `character` to `room` at `tick` produces, or its refusal
    /// (section 3.3).
    pub(crate) fn walk<'a>(
        &self,
        character: EntityId,
        room: &str,
        tick: u64,
        catalog: &Catalog,
        class_of: impl Fn(EntityId) -> Option<&'a str> + Copy,
    ) -> Result<FactPayload, MoveRefusal> {
        let RoomOf::InRoom { vessel, room: from } =
            self.room_of(character, tick, catalog, class_of)
        else {
            return Err(MoveRefusal::NotInRoom);
        };
        let (Some(convention), Some(plan)) = (
            self.convention.as_ref(),
            Self::plan_of(catalog, class_of(vessel)),
        ) else {
            return Err(MoveRefusal::NotInRoom);
        };
        let target = piece(plan, room).ok_or(MoveRefusal::RoomUnknown)?;
        if from == room {
            return Err(MoveRefusal::SameRoom);
        }
        let crew = self.crew_vessel.get(&character) == Some(&vessel);
        let closed: &[String] = if crew {
            &[]
        } else {
            &convention.crew_only_genres
        };
        if closed.contains(&target.kind) {
            return Err(MoveRefusal::CrewOnly);
        }
        if route(plan, &from, room, closed).is_none() {
            return Err(if route(plan, &from, room, &[]).is_some() {
                MoveRefusal::CrewOnly
            } else {
                MoveRefusal::RoomUnreachable
            });
        }
        Ok(FactPayload::CharacterRoomChanged {
            character,
            vessel,
            from,
            to: room.to_string(),
        })
    }

    /// What the orders owe at or before `tick`.
    pub(crate) fn next_due<'a>(
        &self,
        tick: u64,
        catalog: &Catalog,
        class_of: impl Fn(EntityId) -> Option<&'a str> + Copy,
    ) -> Option<Due> {
        self.order_due(tick, catalog, class_of)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fact::DeckDoor;

    fn room(id: &str, kind: &str, rect: [u64; 4]) -> DeckPiece {
        DeckPiece {
            piece: id.into(),
            kind: kind.into(),
            rect,
            category: None,
        }
    }

    fn door(a: &str, b: &str, rect: [u64; 4]) -> DeckDoor {
        DeckDoor {
            between: [a.into(), b.into()],
            rect,
        }
    }

    /// A ring of four rooms: `a` reaches `c` through `b` (short, closed genre) or `d` (long).
    fn ring() -> DeckPlan {
        DeckPlan {
            hull: [40, 40],
            pieces: vec![
                room("a", "open", [0, 0, 10, 10]),
                room("b", "closed", [10, 0, 10, 10]),
                room("c", "open", [10, 10, 10, 10]),
                room("d", "open", [0, 10, 10, 30]),
                room("e", "open", [30, 30, 10, 10]),
            ],
            doors: vec![
                door("a", "b", [10, 4, 1, 2]),
                door("b", "c", [14, 10, 2, 1]),
                door("a", "d", [4, 10, 2, 1]),
                door("d", "c", [10, 14, 1, 2]),
            ],
            exterior_doors: Vec::new(),
        }
    }

    /// PA-T04: a closed genre is neither entered nor crossed; a longer way around it is taken.
    #[test]
    fn pa_t04_a_closed_genre_is_avoided() {
        let plan = ring();
        let closed = vec!["closed".to_string()];
        // Through b: (5,5)->(10,5)->(15,5) + (15,5)->(15,10)->(15,15) = 20 m.
        assert_eq!(route(&plan, "a", "c", &[]), Some(20_000));
        // Through d: (5,5)->(5,10)->(5,25) + (5,25)->(10,15)->(15,15) = 20 + 20 m.
        assert_eq!(route(&plan, "a", "c", &closed), Some(40_000));
        assert_eq!(route(&plan, "a", "b", &closed), None);
    }

    /// PA-T05: a room no door reaches has no way.
    #[test]
    fn pa_t05_a_room_without_door_is_unreachable() {
        assert_eq!(route(&ring(), "a", "e", &[]), None);
    }
}
