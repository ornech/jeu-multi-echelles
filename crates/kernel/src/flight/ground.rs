//! The watch of the ground (specs/noyau/pilotage-auto-manuel.md, section 4.5): the engine looks
//! ahead of every vessel no plan flies, adrift or under the hand of its pilot. At the last tick
//! that still allows it, it brakes the vessel off the body in its way and brings it to a station.
//! A vessel that cannot do it by itself is kept off the ground by a tug.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::manual::LONGEST_MS;
use super::{
    Around, Burn, Course, Drift, Flight, FlightError, Leg, NM_PER_M, TICK_MS, Trip, declared,
    entity, field, integer, time_of,
};
use crate::EntityKind;
use crate::fact::EntityId;
use crate::market::ComponentFact;
use crate::route::{Manner, Route, difference, minus};
use crate::rule::DeclaredFact;
use crate::space::{Round, SpaceError, TripEnd};
use crate::trajectory::{Motion, Trajectory};
use crate::vector::{length, unit};

pub(crate) const GROUND_AVOIDED: &str = "vessel.ground.avoided";
/// A vessel stops at least this high above the ground.
const HEIGHT_NM: i128 = 1_000 * NM_PER_M;
/// How many times the highest thrust of the vessel its tug may brake it with. Past that, or once
/// it touches the ground, the tug holds it at once.
/// Provisional: a rescue always comes in time (the same section).
const TUG_THRUSTS: [i64; 7] = [1, 2, 4, 8, 16, 32, 64];

/// What takes a vessel along when no plan does.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Piece {
    Fall(Drift),
    /// The change of thrust, and the tick at which the engine takes the flight back.
    Thrust(String, Option<u64>),
}

/// A vessel watched: when it is kept off the ground, if it is to meet one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Ground {
    piece: Piece,
    /// The fact that left the vessel to itself.
    cause: String,
    at: Option<u64>,
}

impl Ground {
    pub(super) fn deadline_tick(&self) -> Option<u64> {
        self.at
    }

    pub(super) fn deadline_ms(&self) -> Option<i64> {
        self.at.and_then(|tick| time_of(tick).ok())
    }
}

/// How a vessel is kept off the ground: what the fact says.
#[derive(Clone, Copy)]
struct Escape {
    destination: EntityId,
    acceleration_mm_s2: i64,
    assisted: bool,
}

/// A body ahead of a vessel, and when it is met.
struct Meeting {
    body: Round,
    at_ms: i64,
}

type Near = (EntityId, Option<EntityKind>);

impl Flight {
    fn piece(&self, vessel: EntityId) -> Option<Piece> {
        match self.courses.get(&vessel)? {
            Course::Adrift(drift) | Course::Alongside { drift, .. } => Some(Piece::Fall(*drift)),
            Course::Circling(circling) => Some(Piece::Fall(circling.centre)),
            Course::Flying(trip) => trip
                .manual
                .as_ref()
                .map(|manual| Piece::Thrust(trip.cause.clone(), manual.braking)),
            _ => None,
        }
    }

    /// Looks again ahead of the vessels whose way the fact `cause` changed.
    pub(super) fn watch_grounds(&mut self, cause: &str, tick: u64, around: &Around) {
        if !self.watches_ground {
            return;
        }
        let watched: Vec<(EntityId, Piece)> = self
            .courses
            .keys()
            .filter_map(|&vessel| Some((vessel, self.piece(vessel)?)))
            .collect();
        let mut known = core::mem::take(&mut self.grounds);
        for (vessel, piece) in watched {
            let ground = match known.remove(&vessel) {
                Some(ground) if ground.piece == piece => ground,
                _ => Ground {
                    // A way that cannot be computed is not watched.
                    at: self.avoided_at(vessel, tick, around).ok().flatten(),
                    piece,
                    cause: cause.to_string(),
                },
            };
            self.grounds.insert(vessel, ground);
        }
    }

    /// When the vessel is to be kept off the ground if nothing changes, from the notice given
    /// before a braking on.
    pub(crate) fn announced_ground(&self, vessel: EntityId, time_ms: i64) -> Option<i64> {
        time_of(self.grounds.get(&vessel)?.at?)
            .ok()
            .filter(|at_ms| at_ms - time_ms <= self.braking_notice_ms)
    }

    /// The fact that keeps a vessel off the ground, by `tick`: the first by tick, then by vessel.
    pub(super) fn next_avoidance(&self, tick: u64, around: &Around) -> Option<ComponentFact> {
        let (at, vessel, ground) = self
            .grounds
            .iter()
            .filter_map(|(&vessel, ground)| Some((ground.at?, vessel, ground)))
            .filter(|&(at, ..)| at <= tick)
            .min_by_key(|&(at, vessel, _)| (at, vessel))?;
        let (escape, fuel) = self.avoidance(vessel, at, around).ok()?;
        Some(ComponentFact {
            tick: at,
            cause: ground.cause.clone(),
            fact: declared(
                GROUND_AVOIDED,
                [
                    ("vessel_id", integer(vessel)),
                    ("destination", integer(escape.destination)),
                    ("acceleration", escape.acceleration_mm_s2),
                    ("assisted", i64::from(escape.assisted)),
                    ("fuel_kg", fuel),
                ],
            ),
        })
    }

    /// The last tick after `tick` at which the vessel can still stop above the ground ahead; the
    /// next one when it is too late.
    fn avoided_at(
        &self,
        vessel: EntityId,
        tick: u64,
        around: &Around,
    ) -> Result<Option<u64>, FlightError> {
        let next = tick + 1;
        let Some(meeting) = self.meeting(vessel, tick, around)? else {
            return Ok(None);
        };
        let thrust = self.acceleration_cap(vessel, around.cargo)?;
        let stops = |tick: u64| {
            let time_ms = time_of(tick)?;
            let from = self.moved(vessel, time_ms, around)?;
            Ok::<_, FlightError>(
                time_ms < meeting.at_ms && braking(from, &meeting.body, time_ms, thrust)?.is_some(),
            )
        };
        let (mut early, mut late) = (
            next,
            u64::try_from(meeting.at_ms / TICK_MS).unwrap_or(0) + 1,
        );
        while late.saturating_sub(early) > 1 {
            let middle = early + (late - early) / 2;
            if stops(middle)? {
                early = middle;
            } else {
                late = middle;
            }
        }
        self.avoidance(vessel, early, around).map(|_| Some(early))
    }

    /// The body ahead of a vessel after `tick`.
    fn meeting(
        &self,
        vessel: EntityId,
        tick: u64,
        around: &Around,
    ) -> Result<Option<Meeting>, FlightError> {
        let now_ms = time_of(tick)?;
        let line;
        let (from, flown, start_ms, until_ms) = match self.courses.get(&vessel) {
            Some(Course::Flying(trip)) => {
                let given_back = trip.manual.as_ref().and_then(|manual| manual.braking);
                let until = given_back.map_or(Ok(trip.end_ms), time_of)?;
                let until = until.min(trip.end_ms);
                (trip.origin, &trip.trajectory, trip.departure_ms, until)
            }
            _ => {
                let drift = self.falling(vessel).ok_or(FlightError::NotAdrift)?;
                line = Trajectory::under(drift.motion(drift.start_ms)?, [0, 0], LONGEST_MS);
                let until = drift.start_ms.saturating_add(LONGEST_MS);
                (drift.from, &line, drift.start_ms, until)
            }
        };
        let span = ((now_ms - start_ms).max(0), until_ms - start_ms);
        // The bodies move too: twice the thrust of the vessel is more than what brings them closer.
        let thrust = 2 * self.acceleration_cap(vessel, around.cargo)?;
        Ok(around
            .space
            .grounded(near(from, around), flown, start_ms, span, thrust)?
            .map(|(at, body)| Meeting {
                body,
                at_ms: start_ms + at,
            }))
    }

    fn falling(&self, vessel: EntityId) -> Option<Drift> {
        match self.piece(vessel)? {
            Piece::Fall(drift) => Some(drift),
            Piece::Thrust(..) => None,
        }
    }

    /// Where the vessel nobody steers is, and how fast.
    fn moved(
        &self,
        vessel: EntityId,
        time_ms: i64,
        around: &Around,
    ) -> Result<Motion, FlightError> {
        Ok(match self.courses.get(&vessel) {
            Some(Course::Flying(trip)) => trip.motion(time_ms)?,
            Some(Course::Circling(circling)) => circling.drift_at(time_ms)?.motion(time_ms)?,
            _ => self
                .drifting(vessel, around, time_ms)?
                .ok_or(FlightError::NotAdrift)?
                .motion(time_ms)?,
        })
    }

    /// The place whose system frames the way of the vessel.
    fn framed_by(&self, vessel: EntityId) -> Option<EntityId> {
        match self.courses.get(&vessel)? {
            Course::Flying(trip) => Some(trip.origin),
            _ => self.drifts_from(vessel),
        }
    }

    /// How a vessel is kept off the ground at `tick`, and the fuel its own engines would burn:
    /// by itself, towards its destination or else the nearest station, when it can; by a tug
    /// otherwise.
    fn avoidance(
        &self,
        vessel: EntityId,
        tick: u64,
        around: &Around,
    ) -> Result<(Escape, i64), FlightError> {
        let from = near(
            self.framed_by(vessel).ok_or(FlightError::NotFlying)?,
            around,
        );
        let time_ms = time_of(tick)?;
        let at = self.moved(vessel, time_ms, around)?;
        let nearest = nearest_station(from, &at, time_ms, around)?;
        let kept = self.destinations.get(&vessel).copied().filter(|&kept| {
            around.space.is_attached(kept)
                && around.space.orbited(kept).is_none()
                && around.space.same_system(from, near(kept, around))
        });
        let mut order = Escape {
            destination: nearest,
            acceleration_mm_s2: self.acceleration_cap(vessel, around.cargo)?,
            assisted: false,
        };
        let damaged = matches!(around.interceptions.damage(vessel, tick), Some((damage, _)) if damage.propulsion);
        for destination in kept.into_iter().chain([nearest]).filter(|_| !damaged) {
            order.destination = destination;
            if let Ok(trip) = self.escape(vessel, order, around, tick, "")
                && !trip.runs_dry
            {
                return Ok((order, trip.burned(trip.end_ms)?));
            }
        }
        order.destination = nearest;
        order.assisted = true;
        let mut trip = self.escape(vessel, order, around, tick, "")?;
        trip.fuel_flow_g_s = self
            .burn(vessel, order.acceleration_mm_s2, around)?
            .fuel_flow_g_s;
        let fuel = trip.kilograms(trip.trajectory.duration_ms);
        let fuel = i64::try_from(fuel).map_err(|_| FlightError::Overflow)?;
        Ok((order, fuel))
    }

    /// The flight that keeps a vessel off the ground: it stops above it, then goes to a station.
    fn escape(
        &self,
        vessel: EntityId,
        order: Escape,
        around: &Around,
        tick: u64,
        cause: &str,
    ) -> Result<Trip, FlightError> {
        let time_ms = time_of(tick)?;
        let origin = self.framed_by(vessel).ok_or(FlightError::NotFlying)?;
        let from = self.moved(vessel, time_ms, around)?;
        // From before this tick: the ground may already be passed.
        let meeting = self
            .meeting(vessel, tick.saturating_sub(1), around)?
            .ok_or(FlightError::NoFeasiblePlan)?;
        let burn = self.burn(vessel, order.acceleration_mm_s2, around)?;
        let (thrusts, burned) = if order.assisted {
            (&TUG_THRUSTS[..], 0)
        } else {
            (&TUG_THRUSTS[..1], self.burned_so_far(vessel, time_ms)?)
        };
        let mut stopped = None;
        for thrust in thrusts {
            if stopped.is_none() && time_ms < meeting.at_ms {
                let acceleration = burn.acceleration_mm_s2.saturating_mul(*thrust);
                stopped = braking(from, &meeting.body, time_ms, acceleration)?;
            }
        }
        let stopped = match stopped {
            Some(stopped) => stopped,
            None if order.assisted => {
                Trajectory::starting(self.held(vessel, time_ms, &meeting, around)?)
            }
            None => return Err(FlightError::NoFeasiblePlan),
        };
        let away_ms = time_ms + stopped.duration_ms;
        let still = Trajectory::under(stopped.end()?, [0, 0], LONGEST_MS);
        let home = around.space.trip(
            TripEnd::Moving {
                near: near(origin, around),
                motion: &|at_ms| still.motion(at_ms - away_ms),
                manner: Manner::Sharp,
            },
            TripEnd::Place(near(order.destination, around)),
            away_ms,
            burn.acceleration_mm_s2,
        )?;
        let fuel_flow_g_s = if order.assisted {
            0
        } else {
            burn.fuel_flow_g_s
        };
        let leg = Leg {
            vessel_to: order.destination,
            burn: Burn {
                fuel_flow_g_s,
                ..burn
            },
            fuel: self.tank(vessel) - burned,
            tick,
            cause,
        };
        let mut trip = Trip::new(origin, None, stopped.then(home), time_ms, &leg)?;
        trip.assisted = order.assisted;
        Ok(trip)
    }

    /// The vessel at rest above the body: where it is, or where it met the ground.
    fn held(
        &self,
        vessel: EntityId,
        time_ms: i64,
        meeting: &Meeting,
        around: &Around,
    ) -> Result<Motion, FlightError> {
        let at_ms = time_ms.min(meeting.at_ms);
        let vessel = self.moved(vessel, at_ms, around)?;
        let away = minus(&vessel, &meeting.body.motion(at_ms)?);
        let mut held = meeting.body.motion(time_ms)?;
        for (position, away) in held.position_nm.iter_mut().zip(away) {
            *position += away;
        }
        Ok(held)
    }

    /// The fuel the flight or the circle under way has burned.
    fn burned_so_far(&self, vessel: EntityId, time_ms: i64) -> Result<i64, FlightError> {
        match self.courses.get(&vessel) {
            Some(Course::Flying(trip)) => trip.burned(time_ms),
            Some(Course::Circling(circling)) => Ok(circling.burned(time_ms)),
            _ => Ok(0),
        }
    }

    /// Takes into account a recorded avoidance.
    pub(super) fn follow_avoidance(
        &mut self,
        vessel: EntityId,
        fact: &DeclaredFact,
        cause: &str,
        around: &Around,
        tick: u64,
    ) -> Option<()> {
        let order = Escape {
            destination: field(fact, "destination").ok().and_then(entity)?,
            acceleration_mm_s2: field(fact, "acceleration").ok()?,
            assisted: field(fact, "assisted").ok()? != 0,
        };
        let trip = self.escape(vessel, order, around, tick, cause).ok()?;
        let burned = self.burned_so_far(vessel, trip.departure_ms).ok()?;
        self.destroy(vessel, burned);
        self.due.retain(|&(_, due)| due != vessel);
        self.cast_off(&[vessel], trip.departure_ms);
        // Whoever was joining it finds it gone.
        for course in self.courses.values_mut() {
            if let Course::Flying(joining) = course
                && joining.target.is_some()
                && !joining.clearance
                && joining.destination == vessel
            {
                joining.pursuit = true;
            }
        }
        self.destinations.insert(vessel, order.destination);
        self.start(vessel, trip, tick)
    }
}

fn near(place: EntityId, around: &Around) -> Near {
    (place, around.entities.known().get(&place).copied())
}

/// The braking of a vessel, seen from a body, until it is at rest above it; none when it would
/// come too low.
fn braking(
    from: Motion,
    body: &Round,
    time_ms: i64,
    thrust_mm_s2: i64,
) -> Result<Option<Trajectory>, SpaceError> {
    let speed = difference(&from, &body.motion(time_ms)?);
    let thrust = i128::from(thrust_mm_s2.max(1));
    let kick = unit(speed).map(|axis| -axis * thrust);
    // um/s over mm/s^2 is a millisecond.
    let duration_ms = i64::try_from(length(speed) / thrust).map_err(|_| SpaceError::Overflow)?;
    let braked = Trajectory::under(from, kick, duration_ms);
    let route = Route::new(&[], thrust_mm_s2.saturating_mul(2));
    Ok(route
        .keeps_above(&braked, time_ms, body, HEIGHT_NM)?
        .then_some(braked))
}

/// The station of the system of `from` nearest to a vessel.
fn nearest_station(
    from: Near,
    at: &Motion,
    time_ms: i64,
    around: &Around,
) -> Result<EntityId, FlightError> {
    let mut nearest: Option<(i128, EntityId)> = None;
    for place in around.space.attached_places() {
        let place = near(place, around);
        if around.space.orbited(place.0).is_some() || !around.space.same_system(from, place) {
            continue;
        }
        let away = length(minus(&around.space.motion_of(place, time_ms)?, at));
        if nearest.is_none_or(|(least, _)| away < least) {
            nearest = Some((away, place.0));
        }
    }
    nearest
        .map(|(_, place)| place)
        .ok_or(FlightError::Space(SpaceError::UnknownPlace))
}
