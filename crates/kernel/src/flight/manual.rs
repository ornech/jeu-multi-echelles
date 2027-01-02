//! The thrust commanded by hand (specs/noyau/pilotage-auto-manuel.md): in MANUAL a vessel flies
//! under one thrust along a fixed axis until its pilot changes it. The engine warns before the
//! last tick at which it can still brake, then takes the flight back unless the pilot acted.

use alloc::vec::Vec;

use serde::Serialize;

use super::{
    Around, Course, ENGINE_CUT, Flight, FlightError, Leg, NM_PER_M, TICK_MS, Trip, declared, field,
    integer, time_of,
};
use crate::fact::EntityId;
use crate::propulsion::SETPOINT_MAX;
use crate::route::Manner;
use crate::rule::DeclaredFact;
use crate::space::OrbitalPoint;
use crate::trajectory::{KICK, Motion, Trajectory, whole};

pub(crate) const THRUST_CHANGED: &str = "vessel.thrust.changed";
pub(crate) const BRAKING_ALARM: &str = "vessel.braking.alarm";
pub(crate) const BRAKING_MISSED: &str = "vessel.braking.missed";
/// Who flies the vessel (`vessel.thrust.changed`, field `mode`).
pub(crate) const MODE_AUTO: i64 = 1;
pub(crate) const MODE_MANUAL: i64 = 2;
/// Why the thrust changed (the same fact, field `cause`).
pub(crate) const BY_PILOT: i64 = 1;
const AT_BRAKING_POINT: i64 = 2;
/// Fraction bits of the axis.
const AXIS: u32 = 30;
/// A vessel left to itself in MANUAL drifts for good after 90 days: the same straight line.
pub(super) const LONGEST_MS: i64 = 90 * 86_400_000;
/// The braking point is looked for by steps of an hour at most.
const LONGEST_STEP_MS: i64 = 3_600_000;
/// A vessel is too late when it needs more than the way left by one part in this many: the
/// rounding of a braking under way is not a delay.
const LATE_PARTS: i128 = 200;

/// The thrust a pilot commands, and what the engine watches meanwhile.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(super) struct Manual {
    setpoint: i64,
    backward: bool,
    /// Towards the destination when the pilot took the vessel over, in units of 2^-30.
    axis: [i64; 2],
    /// The acceleration of the plan left, taken up again when it is enough.
    programmed_mm_s2: i64,
    /// The last tick at which the vessel can still brake, when there is one ahead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) braking: Option<u64>,
    /// The physical instant of the braking point. Older snapshots only have `braking`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) braking_ms: Option<i64>,
    warned: bool,
    /// The vessel can no longer stop before its destination, and the engine said so.
    missed: bool,
    /// The tick this thrust, or the last word of the engine on it, dates from.
    since: u64,
}

/// The thrust of a vessel flown by hand, as its cockpit shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ManualThrust {
    pub setpoint: i64,
    pub backward: bool,
    /// The world time of the braking point ahead.
    pub braking_ms: Option<i64>,
    /// The alarm that precedes it was given.
    pub warned: bool,
    pub missed: bool,
    /// Where the destination is, and how fast it goes, in mm/s.
    pub aim: OrbitalPoint,
    pub aim_velocity_mm_s: [i64; 2],
}

/// What the engine writes next about a vessel flown by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Watch {
    Alarm,
    Braking,
    End,
}

/// The way left to a destination along an axis, in nanometres, and how fast it is closing, in
/// micrometres a second.
#[derive(Clone, Copy, Debug)]
struct Way {
    left_nm: i128,
    closing_um_s: i128,
}

impl Way {
    fn along(axis: [i64; 2], own: &Motion, aim: &Motion) -> Result<Self, FlightError> {
        let (mut left, mut closing) = (0i128, 0i128);
        for ((unit, (from, to)), (own_speed, aim_speed)) in axis
            .into_iter()
            .zip(own.position_nm.into_iter().zip(aim.position_nm))
            .zip(own.velocity_um_s.into_iter().zip(aim.velocity_um_s))
        {
            let unit = i128::from(unit);
            left += to
                .checked_sub(from)
                .and_then(|way| way.checked_mul(unit))
                .ok_or(FlightError::Overflow)?;
            closing += (i128::from(own_speed) - i128::from(aim_speed)) * unit;
        }
        Ok(Self {
            left_nm: left >> AXIS,
            closing_um_s: closing >> AXIS,
        })
    }

    /// Seen from the side the vessel goes to, 1 forward and -1 backward along the axis.
    fn towards(self, side: i128) -> Self {
        Self {
            left_nm: self.left_nm * side,
            closing_um_s: self.closing_um_s * side,
        }
    }

    fn is_closing(self) -> bool {
        self.left_nm.signum() * self.closing_um_s.signum() > 0
    }

    /// Whether the way to stop, stretched by `parts` in `LATE_PARTS`, takes the whole way left.
    fn needs_all(self, acceleration_mm_s2: i64, parts: i128) -> bool {
        // (um/s)^2 over mm/s^2 is a nanometre.
        let square = self.closing_um_s.saturating_mul(self.closing_um_s);
        let room = (2 * i128::from(acceleration_mm_s2)).saturating_mul(self.left_nm.abs());
        square >= room.saturating_add(room / LATE_PARTS * parts)
    }

    /// The braking point is reached: at the highest thrust, the vessel only just stops.
    fn is_reached(self, highest_mm_s2: i64) -> bool {
        self.left_nm <= 0 || (self.closing_um_s > 0 && self.needs_all(highest_mm_s2, 0))
    }
}

impl Manual {
    pub(super) fn precise_deadline_ms(&self, departure_ms: i64, notice_ms: i64) -> Option<i64> {
        let braking_ms = self
            .braking_ms
            .or_else(|| self.braking.and_then(|tick| time_of(tick).ok()))?;
        if self.warned {
            Some(braking_ms)
        } else {
            Some((braking_ms - notice_ms).max(departure_ms))
        }
    }

    fn acceleration(setpoint: i64, limit_mm_s2: i64) -> i64 {
        let share = i128::from(limit_mm_s2) * i128::from(setpoint) / i128::from(SETPOINT_MAX);
        i64::try_from(share)
            .unwrap_or(limit_mm_s2)
            .max(setpoint.signum())
    }

    /// What comes next, and at which tick; `end` is that of the end of the flight.
    fn next(&self, notice_ms: i64, end: u64) -> (u64, Watch) {
        let Some(braking) = self.braking else {
            return (end, Watch::End);
        };
        if self.warned {
            return (braking, Watch::Braking);
        }
        (
            warning_tick(braking, notice_ms).clamp(self.since.saturating_add(1), braking),
            Watch::Alarm,
        )
    }

    fn shown(&self, aim: Motion) -> Result<ManualThrust, FlightError> {
        let [x_m, y_m] = aim.position_nm.map(|part| whole(part, NM_PER_M));
        let [x, y] = aim.velocity_um_s.map(|part| whole(i128::from(part), 1_000));
        Ok(ManualThrust {
            setpoint: self.setpoint,
            backward: self.backward,
            braking_ms: self.braking.and_then(|tick| time_of(tick).ok()),
            warned: self.warned,
            missed: self.missed,
            aim: OrbitalPoint {
                x_m: x_m?,
                y_m: y_m?,
            },
            aim_velocity_mm_s: [x?, y?],
        })
    }
}

/// The tick reached when the notice before `braking` starts.
fn warning_tick(braking: u64, notice_ms: i64) -> u64 {
    let at = time_of(braking).unwrap_or(i64::MAX) - notice_ms;
    u64::try_from(at.div_euclid(TICK_MS)).unwrap_or(0)
}

impl Trip {
    /// The tick of the next fact the engine owes a vessel flown by hand or not.
    pub(super) fn due_after(&self, tick: u64, notice_ms: i64) -> Option<u64> {
        let end = self.reached_after(tick)?;
        Some(match &self.manual {
            Some(manual) => manual.next(notice_ms, end).0,
            None => end,
        })
    }

    pub(super) fn motion(&self, time_ms: i64) -> Result<Motion, FlightError> {
        Ok(self.trajectory.motion(time_ms - self.departure_ms)?)
    }
}

impl Flight {
    /// When the engine next writes about the flight `trip`, started or last spoken of at `tick`.
    pub(super) fn due_of(&self, trip: &Trip, tick: u64) -> Option<u64> {
        trip.due_after(tick, self.braking_notice_ms)
    }

    /// Whether the engines of a vessel burn: on a flight, unless its pilot cut the thrust, on
    /// that of its tug, and around a vessel it circles. The automatic approach of a dock uses
    /// them too, unless the vessel `hides`: it then glides with cold engines.
    pub(crate) fn is_thrusting(&self, vessel: EntityId, hides: bool) -> bool {
        match self.flown(vessel) {
            Some(trip) => {
                !trip.assisted
                    && trip
                        .manual
                        .as_ref()
                        .is_none_or(|manual| manual.setpoint != 0)
            }
            None => match self.courses.get(&vessel) {
                Some(Course::Approaching { .. }) => !hides,
                course => matches!(course, Some(Course::Circling(_))),
            },
        }
    }

    /// The thrust of the vessel of `trip` as its cockpit shows it; `None` when it flies its plan.
    pub(super) fn thrust_shown(
        trip: &Trip,
        time_ms: i64,
        around: &Around,
    ) -> Result<Option<ManualThrust>, FlightError> {
        trip.manual
            .as_ref()
            .map(|manual| manual.shown(Self::aim(trip, time_ms, around)?))
            .transpose()
    }

    /// Where the vessel of `trip` is to go, at `time_ms`.
    fn aim(trip: &Trip, time_ms: i64, around: &Around) -> Result<Motion, FlightError> {
        Ok(match &trip.target {
            Some(drift) => drift.motion(time_ms)?,
            None => around.space.motion_of(
                (
                    trip.destination,
                    around.entities.known().get(&trip.destination).copied(),
                ),
                time_ms,
            )?,
        })
    }

    /// The unit vector from the vessel of `trip` to its destination.
    fn axis(trip: &Trip, time_ms: i64, around: &Around) -> Result<[i64; 2], FlightError> {
        let (own, aim) = (trip.motion(time_ms)?, Self::aim(trip, time_ms, around)?);
        // In micrometres, a square fits.
        let way = [0, 1].map(|axis| (aim.position_nm[axis] - own.position_nm[axis]) / 1_000);
        let length = way[0]
            .checked_mul(way[0])
            .zip(way[1].checked_mul(way[1]))
            .and_then(|(x, y)| x.checked_add(y))
            .ok_or(FlightError::Overflow)?
            .isqrt();
        if length == 0 {
            return Err(FlightError::NotFlying);
        }
        let unit =
            |part: i128| i64::try_from((part << AXIS) / length).map_err(|_| FlightError::Overflow);
        Ok([unit(way[0])?, unit(way[1])?])
    }

    fn way_at(
        trip: &Trip,
        axis: [i64; 2],
        time_ms: i64,
        around: &Around,
    ) -> Result<Way, FlightError> {
        Way::along(
            axis,
            &trip.motion(time_ms)?,
            &Self::aim(trip, time_ms, around)?,
        )
    }

    /// Sets the braking point ahead of the thrust of `trip`, from `manual.since` on. A vessel
    /// that is `late`, or was and still is, is only watched once it has turned back.
    fn watch(
        trip: &Trip,
        manual: &mut Manual,
        late: bool,
        around: &Around,
    ) -> Result<(), FlightError> {
        let start_ms = time_of(manual.since)?;
        let way = Self::way_at(trip, manual.axis, start_ms, around)?;
        let side = way.closing_um_s.signum();
        let reached = way.is_closing() && way.towards(side).is_reached(trip.limit_mm_s2);
        manual.missed = late || (manual.missed && reached);
        let thrust = i128::from(trip.acceleration_mm_s2) * if manual.backward { -1 } else { 1 };
        // The thrust stops the vessel, then takes it the other way: um/s over mm/s^2 is a
        // millisecond.
        let turns_ms = (thrust * way.closing_um_s <= 0)
            .then(|| (-way.closing_um_s).checked_div(thrust))
            .flatten()
            .and_then(|wait| i64::try_from(wait).ok())
            .and_then(|wait| start_ms.checked_add(wait))
            .filter(|&turns_ms| turns_ms < trip.end_ms);
        let mut found = None;
        if way.is_closing() && !manual.missed {
            let until_ms = turns_ms.unwrap_or(trip.end_ms);
            found = Self::first_reached(trip, manual, side, (start_ms, until_ms), around)?;
        }
        if let (None, Some(turns_ms)) = (found, turns_ms) {
            let side = thrust.signum();
            let way = Self::way_at(trip, manual.axis, turns_ms, around)?.towards(side);
            if way.left_nm > 0 {
                let span = (turns_ms, trip.end_ms);
                found = Self::first_reached(trip, manual, side, span, around)?;
            }
        }
        let found_ms = found;
        let found = found_ms.and_then(|at_ms| u64::try_from(at_ms.div_euclid(TICK_MS)).ok());
        // Past or within the tick: nothing to warn of, the engine tells at the next one.
        manual.warned = found.is_some_and(|tick| tick <= manual.since);
        manual.braking = found.map(|tick| tick.max(manual.since.saturating_add(1)));
        manual.braking_ms = found_ms;
        Ok(())
    }

    /// The first instant between two at which the braking point is reached.
    fn first_reached(
        trip: &Trip,
        manual: &Manual,
        side: i128,
        (from_ms, until_ms): (i64, i64),
        around: &Around,
    ) -> Result<Option<i64>, FlightError> {
        let reached = |time_ms: i64| {
            Self::way_at(trip, manual.axis, time_ms, around)
                .map(|way| way.towards(side).is_reached(trip.limit_mm_s2))
        };
        if reached(from_ms)? {
            return Ok(Some(from_ms));
        }
        let (mut short, mut step) = (from_ms, 1);
        let mut long = loop {
            let next = short.saturating_add(step).min(until_ms);
            if reached(next)? {
                break next;
            }
            if next >= until_ms {
                return Ok(None);
            }
            (short, step) = (next, (step * 2).min(LONGEST_STEP_MS));
        };
        while long - short > 1 {
            let middle = short + (long - short) / 2;
            if reached(middle)? {
                long = middle;
            } else {
                short = middle;
            }
        }
        Ok(Some(long))
    }

    /// What a change of thrust does: the flight it starts, none when it commands what the vessel
    /// already does.
    pub(super) fn plan_thrust(
        &self,
        fact: &DeclaredFact,
        around: &Around,
        tick: u64,
        cause: &str,
    ) -> Result<Option<Trip>, FlightError> {
        let vessel = Self::vessel(field(fact, "vessel_id")?, around)?;
        let trip = self.steered(vessel)?;
        if field(fact, "mode")? == MODE_MANUAL {
            let (setpoint, backward) = (field(fact, "setpoint")?, field(fact, "backward")? != 0);
            return self.taken_over((vessel, trip), (setpoint, backward), around, tick, cause);
        }
        let Some(manual) = &trip.manual else {
            return Ok(None);
        };
        let acceleration = field(fact, "acceleration")?;
        self.given_back((vessel, trip, manual), acceleration, around, tick, cause)
            .map(Some)
    }

    /// The flight of a vessel whose thrust can be commanded: neither a tug, nor a vessel a tug
    /// brings back, nor one on its way to a jump.
    fn steered(&self, vessel: EntityId) -> Result<&Trip, FlightError> {
        match self.courses.get(&vessel) {
            Some(Course::Flying(trip))
                if trip.clearance || trip.towed.is_some() || trip.assisted =>
            {
                Err(FlightError::InManoeuvre)
            }
            Some(Course::Flying(trip)) => Ok(trip),
            _ => Err(FlightError::NotFlying),
        }
    }

    /// The flight under the thrust a pilot commands.
    fn taken_over(
        &self,
        (vessel, trip): (EntityId, &Trip),
        (setpoint, backward): (i64, bool),
        around: &Around,
        tick: u64,
        cause: &str,
    ) -> Result<Option<Trip>, FlightError> {
        if !(0..=SETPOINT_MAX).contains(&setpoint) {
            return Err(FlightError::BadSetpoint);
        }
        let flown = trip.manual.as_ref();
        if flown.is_some_and(|m| (m.setpoint, m.backward) == (setpoint, backward)) {
            return Ok(None);
        }
        let time_ms = time_of(tick)?;
        let axis = match flown {
            Some(manual) => manual.axis,
            None => Self::axis(trip, time_ms, around)?,
        };
        let mut burn = trip.burn();
        burn.acceleration_mm_s2 = Manual::acceleration(setpoint, trip.limit_mm_s2);
        let push = i128::from(burn.acceleration_mm_s2) * if backward { -1 } else { 1 };
        let kick = axis.map(|unit| (i128::from(unit) * push) << (KICK - AXIS));
        let trajectory = Trajectory::under(trip.motion(time_ms)?, kick, LONGEST_MS);
        let leg = Leg {
            vessel_to: trip.destination,
            burn,
            fuel: self.fuel_left(vessel, trip, time_ms)?,
            tick,
            cause,
        };
        let mut piece = Trip::new(trip.origin, trip.target, trajectory, time_ms, &leg)?;
        piece.pursuit = trip.pursuit;
        let mut manual = Manual {
            setpoint,
            backward,
            axis,
            programmed_mm_s2: flown.map_or(trip.acceleration_mm_s2, |m| m.programmed_mm_s2),
            braking: None,
            braking_ms: None,
            warned: false,
            missed: flown.is_some_and(|m| m.missed),
            since: tick,
        };
        Self::watch(&piece, &mut manual, false, around)?;
        piece.manual = Some(manual);
        Ok(Some(piece))
    }

    fn fuel_left(&self, vessel: EntityId, trip: &Trip, time_ms: i64) -> Result<i64, FlightError> {
        let fuel = self.tank(vessel) - trip.burned(time_ms)?;
        if fuel <= 0 {
            return Err(FlightError::EmptyTank);
        }
        Ok(fuel)
    }

    /// The flight the engine takes back at `acceleration`, up to the destination of the plan left.
    fn given_back(
        &self,
        (vessel, trip, manual): (EntityId, &Trip, &Manual),
        acceleration: i64,
        around: &Around,
        tick: u64,
        cause: &str,
    ) -> Result<Trip, FlightError> {
        let time_ms = time_of(tick)?;
        let way = Self::way_at(trip, manual.axis, time_ms, around)?;
        if way.is_closing() && way.needs_all(trip.limit_mm_s2, 1) {
            return Err(FlightError::NoFeasiblePlan);
        }
        let leg = Leg {
            vessel_to: trip.destination,
            burn: self.burn(vessel, acceleration, around)?,
            fuel: self.fuel_left(vessel, trip, time_ms)?,
            tick,
            cause,
        };
        let drift = trip.drift_at(time_ms)?;
        let mut taken = match trip.target {
            Some(target) => {
                let from = (trip.origin, Some(drift));
                Self::interception_trip(from, target, Manner::Gentle(None), &leg, around)?
            }
            None => Self::trip_home(drift, &leg, around)?,
        };
        if taken.runs_dry {
            return Err(FlightError::NoFeasiblePlan);
        }
        taken.pursuit = trip.pursuit;
        Ok(taken)
    }

    /// The acceleration a vessel flown by hand gets its plan back at: the one programmed when it
    /// still stops the vessel, else the highest.
    fn acceleration_back(
        trip: &Trip,
        manual: &Manual,
        time_ms: i64,
        around: &Around,
    ) -> Result<i64, FlightError> {
        let way = Self::way_at(trip, manual.axis, time_ms, around)?;
        let short = way.is_closing() && way.needs_all(manual.programmed_mm_s2, 0);
        Ok(if short {
            trip.limit_mm_s2
        } else {
            manual.programmed_mm_s2
        })
    }

    /// The fields of the fact that gives the flight back to the engine.
    fn back_to_auto(
        &self,
        vessel: EntityId,
        cause: i64,
        around: &Around,
        tick: u64,
    ) -> Result<Vec<(&'static str, i64)>, FlightError> {
        let trip = self.steered(vessel)?;
        let acceleration = match &trip.manual {
            Some(manual) => {
                let acceleration = Self::acceleration_back(trip, manual, time_of(tick)?, around)?;
                self.given_back((vessel, trip, manual), acceleration, around, tick, "")?;
                acceleration
            }
            None => trip.acceleration_mm_s2,
        };
        Ok(alloc::vec![
            ("vessel_id", integer(vessel)),
            ("mode", MODE_AUTO),
            ("cause", cause),
            ("destination", integer(trip.destination)),
            ("acceleration", acceleration),
        ])
    }

    /// The fact by which a pilot gives the flight back to the engine at `tick`.
    pub(crate) fn auto_command(
        &self,
        vessel: EntityId,
        around: &Around,
        tick: u64,
    ) -> Result<DeclaredFact, FlightError> {
        self.back_to_auto(vessel, BY_PILOT, around, tick)
            .map(|fields| declared(THRUST_CHANGED, fields))
    }

    /// The fact by which a pilot commands the thrust.
    pub(crate) fn thrust_command(vessel: EntityId, setpoint: i64, backward: bool) -> DeclaredFact {
        declared(
            THRUST_CHANGED,
            [
                ("vessel_id", integer(vessel)),
                ("mode", MODE_MANUAL),
                ("cause", BY_PILOT),
                ("setpoint", setpoint),
                ("backward", i64::from(backward)),
            ],
        )
    }

    /// What the engine writes about a vessel flown by hand, before its tank runs dry.
    pub(super) fn owed_by_hand(
        &self,
        vessel: EntityId,
        trip: &Trip,
        around: &Around,
        tick: u64,
    ) -> Option<(&'static str, Vec<(&'static str, i64)>)> {
        let manual = trip.manual.as_ref()?;
        let id = ("vessel_id", integer(vessel));
        let destination = ("destination", integer(trip.destination));
        let braking = manual
            .braking_ms
            .or_else(|| manual.braking.and_then(|braking| time_of(braking).ok()));
        match manual.next(self.braking_notice_ms, u64::MAX).1 {
            Watch::Alarm => {
                let braking_at = braking?;
                let alarm_at = (braking_at - self.braking_notice_ms).max(trip.departure_ms);
                let fields = alloc::vec![
                    id,
                    destination,
                    ("alarm_at", alarm_at),
                    ("braking_at", braking_at),
                ];
                Some((BRAKING_ALARM, fields))
            }
            Watch::Braking => Some(
                match self.back_to_auto(vessel, AT_BRAKING_POINT, around, tick) {
                    Ok(fields) => (THRUST_CHANGED, fields),
                    Err(_) => {
                        let fields = alloc::vec![id, destination, ("braking_at", braking?)];
                        (BRAKING_MISSED, fields)
                    }
                },
            ),
            Watch::End if trip.runs_dry => None,
            Watch::End => Some((ENGINE_CUT, alloc::vec![id])),
        }
    }

    /// Takes into account a recorded change of thrust.
    pub(super) fn change_thrust(
        &mut self,
        vessel: EntityId,
        fact: &DeclaredFact,
        cause: &str,
        around: &Around,
        tick: u64,
    ) -> Option<()> {
        let trip = self.plan_thrust(fact, around, tick, cause).ok()??;
        let (burned, _) = self.if_cut(vessel, tick, around).ok()?;
        self.destroy(vessel, burned);
        self.due.retain(|&(_, due)| due != vessel);
        self.start(vessel, trip, tick)
    }

    /// Takes into account what the engine said of a braking point: the alarm, or that it is
    /// missed.
    pub(super) fn follow_braking(
        &mut self,
        vessel: EntityId,
        missed: bool,
        around: &Around,
        tick: u64,
    ) -> Option<()> {
        let Some(Course::Flying(trip)) = self.courses.get(&vessel) else {
            return None;
        };
        let mut trip = trip.clone();
        let mut manual = trip.manual.take()?;
        if missed {
            manual.since = tick;
            // One that cannot be computed is not watched any more.
            if Self::watch(&trip, &mut manual, true, around).is_err() {
                manual.braking = None;
            }
        } else {
            manual.warned = true;
        }
        trip.manual = Some(manual);
        let due = self.due_of(&trip, tick)?;
        self.due.retain(|&(_, due)| due != vessel);
        self.due.insert((due, vessel));
        self.courses.insert(vessel, Course::Flying(trip));
        Some(())
    }
}
