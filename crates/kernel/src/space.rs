//! Bodies on circular orbits, the places they carry, their motion, and the estimate of a trip
//! between two of those places (specs/noyau/positions-orbitales.md). Integers only; no value
//! of the world.
//!
//! A position is computed when it is read: no fact, no state change, and only the bodies asked
//! for are consulted (PO-I2, PO-I4).

use alloc::collections::BTreeMap;
use alloc::string::String;

use serde::Serialize;

use crate::creation::EntityKind;
use crate::fact::{EntityId, FactPayload};
use crate::market::as_pairs;
use crate::trajectory::{self, Motion, Trajectory, whole};

use bodies::{Bodies, Body, Orbit};

const DAY_MS: i128 = 86_400_000;
const QUARTER_TURN_NDEG: i64 = 90_000_000_000;
const FULL_TURN_NDEG: i64 = 4 * QUARTER_TURN_NDEG;
/// Radians per nanodegree, in units of 2^-94: round(pi * 2^94 / 180e9).
const RADIANS_PER_NDEG_Q94: u128 = 345_698_074_044_765_396;
/// Fraction bits of a sine or a cosine.
const FRACTION: u32 = 62;
/// Fraction bits of a nanodegree kept on an angle.
const ANGLE_FRACTION: u32 = 20;
/// Micrometres per second, per metre of radius and nanodegree per day, in units of 2^-94.
const SPEED_Q94: u128 = RADIANS_PER_NDEG_Q94 * 1_000_000 / 86_400;
const NM_PER_M: i128 = 1_000_000_000;

/// Why a declaration or a computation was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpaceError {
    BodyExists,
    UnknownCenter,
    BadOrbit,
    UnknownPlace,
    UnknownBody,
    PlaceAttached,
    UnattachedPlace,
    SameBody,
    DifferentCenter,
    BadTime,
    BadAcceleration,
    NotConverged,
    Overflow,
}

impl SpaceError {
    /// Refusal code of section 3.8.
    pub fn code(self) -> &'static str {
        match self {
            Self::BodyExists => "space_body_exists",
            Self::UnknownCenter => "space_unknown_center",
            Self::BadOrbit => "space_bad_orbit",
            Self::UnknownPlace => "space_unknown_place",
            Self::UnknownBody => "space_unknown_body",
            Self::PlaceAttached => "space_place_attached",
            Self::UnattachedPlace => "travel_unattached_place",
            Self::SameBody => "travel_same_body",
            Self::DifferentCenter => "travel_different_center",
            Self::BadTime => "travel_bad_time",
            Self::BadAcceleration => "travel_bad_acceleration",
            Self::NotConverged => "travel_not_converged",
            Self::Overflow => "depassement",
        }
    }
}

/// Position of a body in the common plane, centred on its central body, in metres.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OrbitalPoint {
    pub x_m: i64,
    pub y_m: i64,
}

/// Estimate of a trip: it records nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TravelEstimate {
    pub duration_ms: i64,
    pub arrival_ms: i64,
    /// When the thrust changes direction, from the departure.
    pub switch_ms: i64,
    /// Straight-line distance from the departure point to the arrival point.
    pub distance_m: i64,
}

/// The bodies of the world, reachable one at a time by their identifier: nothing can walk
/// them (PO-I4).
mod bodies {
    use alloc::collections::BTreeMap;
    use alloc::string::String;

    use serde::Serialize;

    #[derive(Clone, Debug, PartialEq, Eq, Serialize)]
    pub(super) struct Orbit {
        pub center: String,
        pub radius_m: i64,
        pub mean_motion_ndeg_per_day: i64,
        pub initial_phase_ndeg: i64,
    }

    #[derive(Clone, Debug, PartialEq, Eq, Serialize)]
    pub(super) struct Body {
        pub designation: String,
        /// Mean radius, in metres (specs/noyau/vue-pilote.md, section 3.1).
        pub radius_m: i64,
        /// `None` for a central body.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub orbit: Option<Orbit>,
    }

    #[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
    #[serde(transparent)]
    pub(super) struct Bodies {
        map: BTreeMap<String, Body>,
        #[cfg(feature = "test-support")]
        #[serde(skip)]
        pub probe: super::probe::Probe,
    }

    impl Bodies {
        pub(super) fn get(&self, id: &str) -> Option<&Body> {
            #[cfg(feature = "test-support")]
            self.probe.count_body();
            self.map.get(id)
        }

        pub(super) fn insert(&mut self, id: String, body: Body) {
            self.map.insert(id, body);
        }

        pub(super) fn is_empty(&self) -> bool {
            self.map.is_empty()
        }
    }
}

/// Test support: what the reads consulted (PO-T05). Not a part of the state.
#[cfg(feature = "test-support")]
mod probe {
    use core::sync::atomic::{AtomicUsize, Ordering};

    #[derive(Debug, Default)]
    pub(super) struct Probe {
        bodies: AtomicUsize,
    }

    impl Probe {
        pub(super) fn count_body(&self) {
            self.bodies.fetch_add(1, Ordering::Relaxed);
        }

        pub(super) fn bodies(&self) -> usize {
            self.bodies.load(Ordering::Relaxed)
        }
    }

    impl Clone for Probe {
        fn clone(&self) -> Self {
            Probe {
                bodies: AtomicUsize::new(self.bodies()),
            }
        }
    }

    impl PartialEq for Probe {
        fn eq(&self, _: &Self) -> bool {
            true
        }
    }

    impl Eq for Probe {}
}

/// The bodies and the places attached to them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Space {
    bodies: Bodies,
    #[serde(serialize_with = "as_pairs")]
    attachments: BTreeMap<EntityId, String>,
}

impl Space {
    /// A world without bodies holds nothing here: its snapshot does not change.
    pub(crate) fn is_empty(&self) -> bool {
        self.bodies.is_empty() && self.attachments.is_empty()
    }

    /// Whether a body definition not yet recorded is accepted.
    pub(crate) fn check_body(&self, payload: &FactPayload) -> Result<(), SpaceError> {
        let FactPayload::SpaceBodyDefined {
            body,
            central_body,
            orbit_radius_m,
            mean_motion_ndeg_per_day,
            initial_phase_ndeg,
            ..
        } = payload
        else {
            return Ok(());
        };
        if self.bodies.get(body).is_some() {
            return Err(SpaceError::BodyExists);
        }
        match (
            central_body,
            orbit_radius_m,
            mean_motion_ndeg_per_day,
            initial_phase_ndeg,
        ) {
            (None, None, None, None) => Ok(()),
            (Some(center), Some(radius), Some(motion), Some(phase)) => {
                if *radius <= 0 || *motion <= 0 || !(0..FULL_TURN_NDEG).contains(phase) {
                    return Err(SpaceError::BadOrbit);
                }
                match self.bodies.get(center) {
                    Some(Body { orbit: None, .. }) => Ok(()),
                    _ => Err(SpaceError::UnknownCenter),
                }
            }
            _ => Err(SpaceError::BadOrbit),
        }
    }

    /// Whether an attachment not yet recorded is accepted; `place` is the kind of the entity
    /// it names.
    pub(crate) fn check_attachment(
        &self,
        payload: &FactPayload,
        place: Option<EntityKind>,
    ) -> Result<(), SpaceError> {
        let FactPayload::PlaceBodyDeclared { place: id, body } = payload else {
            return Ok(());
        };
        if place != Some(EntityKind::Place) {
            return Err(SpaceError::UnknownPlace);
        }
        if self.bodies.get(body).is_none() {
            return Err(SpaceError::UnknownBody);
        }
        if self.attachments.contains_key(id) {
            return Err(SpaceError::PlaceAttached);
        }
        Ok(())
    }

    /// Takes into account a recorded fact: only the two space facts change anything.
    pub(crate) fn follow(&mut self, payload: &FactPayload) {
        match payload {
            FactPayload::SpaceBodyDefined {
                body,
                designation,
                mean_radius_m,
                central_body,
                orbit_radius_m,
                mean_motion_ndeg_per_day,
                initial_phase_ndeg,
                ..
            } => {
                let orbit = match (
                    central_body,
                    orbit_radius_m,
                    mean_motion_ndeg_per_day,
                    initial_phase_ndeg,
                ) {
                    (Some(center), Some(radius), Some(motion), Some(phase)) => Some(Orbit {
                        center: center.clone(),
                        radius_m: *radius,
                        mean_motion_ndeg_per_day: *motion,
                        initial_phase_ndeg: *phase,
                    }),
                    _ => None,
                };
                let designation = designation.clone();
                self.bodies.insert(
                    body.clone(),
                    Body {
                        designation,
                        radius_m: *mean_radius_m,
                        orbit,
                    },
                );
            }
            FactPayload::PlaceBodyDeclared { place, body } => {
                self.attachments.insert(*place, body.clone());
            }
            _ => {}
        }
    }

    pub(crate) fn is_attached(&self, place: EntityId) -> bool {
        self.attachments.contains_key(&place)
    }

    /// The body a place is attached to; `place` is the kind of the entity it names.
    fn attached(&self, id: EntityId, place: Option<EntityKind>) -> Result<&str, SpaceError> {
        if place != Some(EntityKind::Place) {
            return Err(SpaceError::UnknownPlace);
        }
        self.attachments
            .get(&id)
            .map(String::as_str)
            .ok_or(SpaceError::UnattachedPlace)
    }

    /// The central body an attached body belongs to, itself when it is central, and its
    /// orbit, absent when it is central.
    fn frame<'a>(&'a self, body: &'a str) -> Result<(&'a str, Option<&'a Orbit>), SpaceError> {
        let orbit = self
            .bodies
            .get(body)
            .ok_or(SpaceError::UnknownBody)?
            .orbit
            .as_ref();
        Ok((orbit.map_or(body, |orbit| &orbit.center), orbit))
    }

    /// Label key of the body a place is attached to.
    pub(crate) fn body_designation(&self, place: (EntityId, Option<EntityKind>)) -> Option<&str> {
        let body = self.attached(place.0, place.1).ok()?;
        self.bodies.get(body).map(|b| b.designation.as_str())
    }

    /// Label key of the central body of the body a place is attached to.
    pub(crate) fn central_designation(
        &self,
        place: (EntityId, Option<EntityKind>),
    ) -> Option<&str> {
        let body = self.attached(place.0, place.1).ok()?;
        let center = self.frame(body).ok()?.0;
        self.bodies.get(center).map(|b| b.designation.as_str())
    }

    pub(crate) fn position(
        &self,
        place: (EntityId, Option<EntityKind>),
        time_ms: i64,
    ) -> Result<OrbitalPoint, SpaceError> {
        check_time(time_ms)?;
        let body = self.attached(place.0, place.1)?;
        point(self.frame(body)?.1, time_ms)
    }

    pub(crate) fn distance(
        &self,
        from: (EntityId, Option<EntityKind>),
        to: (EntityId, Option<EntityKind>),
        time_ms: i64,
    ) -> Result<i64, SpaceError> {
        check_time(time_ms)?;
        let first = self.attached(from.0, from.1)?;
        let second = self.attached(to.0, to.1)?;
        let ((center, start), (other, end)) = (self.frame(first)?, self.frame(second)?);
        if center != other {
            return Err(SpaceError::DifferentCenter);
        }
        segment(point(start, time_ms)?, point(end, time_ms)?)
    }

    /// The trajectory under continuous thrust to where the destination will be on arrival,
    /// at the velocity it will have (specs/noyau/trajectoire-a-bascule-libre.md).
    pub(crate) fn trajectory(
        &self,
        from: (EntityId, Option<EntityKind>),
        to: (EntityId, Option<EntityKind>),
        departure_ms: i64,
        acceleration_mm_s2: i64,
    ) -> Result<Trajectory, SpaceError> {
        check_time(departure_ms)?;
        if acceleration_mm_s2 <= 0 {
            return Err(SpaceError::BadAcceleration);
        }
        let first = self.attached(from.0, from.1)?;
        let second = self.attached(to.0, to.1)?;
        if first == second {
            return Err(SpaceError::SameBody);
        }
        let ((center, start), (other, end)) = (self.frame(first)?, self.frame(second)?);
        if center != other {
            return Err(SpaceError::DifferentCenter);
        }
        let arrival = |duration_ms| {
            let arrival_ms = departure_ms
                .checked_add(duration_ms)
                .ok_or(SpaceError::Overflow)?;
            motion(end, arrival_ms)
        };
        trajectory::solve(motion(start, departure_ms)?, arrival, acceleration_mm_s2)
    }

    /// The trajectory from a place to where a vessel drifting around the central body of
    /// `near` will be, at its velocity (specs/noyau/rendez-vous.md, section 3.4).
    pub(crate) fn interception(
        &self,
        from: (EntityId, Option<EntityKind>),
        near: (EntityId, Option<EntityKind>),
        target: impl Fn(i64) -> Result<Motion, SpaceError>,
        departure_ms: i64,
        acceleration_mm_s2: i64,
    ) -> Result<Trajectory, SpaceError> {
        check_time(departure_ms)?;
        let first = self.attached(from.0, from.1)?;
        let second = self.attached(near.0, near.1)?;
        let ((center, start), (other, _)) = (self.frame(first)?, self.frame(second)?);
        if center != other {
            return Err(SpaceError::DifferentCenter);
        }
        let arrival = |duration_ms| {
            target(
                departure_ms
                    .checked_add(duration_ms)
                    .ok_or(SpaceError::Overflow)?,
            )
        };
        trajectory::solve(motion(start, departure_ms)?, arrival, acceleration_mm_s2)
    }

    /// The trajectory from a vessel drifting around the central body of `near` to where a
    /// place will be, at its velocity (specs/noyau/reprise-et-remorquage.md, section 3.3).
    pub(crate) fn departure(
        &self,
        near: (EntityId, Option<EntityKind>),
        from: Motion,
        to: (EntityId, Option<EntityKind>),
        departure_ms: i64,
        acceleration_mm_s2: i64,
    ) -> Result<Trajectory, SpaceError> {
        check_time(departure_ms)?;
        let first = self.attached(near.0, near.1)?;
        let second = self.attached(to.0, to.1)?;
        let ((center, _), (other, end)) = (self.frame(first)?, self.frame(second)?);
        if center != other {
            return Err(SpaceError::DifferentCenter);
        }
        let arrival = |duration_ms| {
            let arrival_ms = departure_ms
                .checked_add(duration_ms)
                .ok_or(SpaceError::Overflow)?;
            motion(end, arrival_ms)
        };
        trajectory::solve(from, arrival, acceleration_mm_s2)
    }

    pub(crate) fn estimate(
        &self,
        from: (EntityId, Option<EntityKind>),
        to: (EntityId, Option<EntityKind>),
        departure_ms: i64,
        acceleration_mm_s2: i64,
    ) -> Result<TravelEstimate, SpaceError> {
        let trajectory = self.trajectory(from, to, departure_ms, acceleration_mm_s2)?;
        let duration_ms = trajectory.duration_ms;
        Ok(TravelEstimate {
            duration_ms,
            arrival_ms: departure_ms
                .checked_add(duration_ms)
                .ok_or(SpaceError::Overflow)?,
            switch_ms: trajectory.switch_ms,
            distance_m: segment(trajectory.at(0)?.0, trajectory.at(duration_ms)?.0)?,
        })
    }

    /// Test support: bodies consulted since the start.
    #[cfg(feature = "test-support")]
    pub(crate) fn consulted(&self) -> usize {
        self.bodies.probe.bodies()
    }
}

fn check_time(time_ms: i64) -> Result<(), SpaceError> {
    if time_ms < 0 {
        Err(SpaceError::BadTime)
    } else {
        Ok(())
    }
}

/// Position in nanometres at a time of 0 or more, and the cosine and sine of the angle there.
fn place(orbit: &Orbit, time_ms: i64) -> Result<([i128; 2], [i128; 2]), SpaceError> {
    let travelled = i128::from(orbit.mean_motion_ndeg_per_day) * i128::from(time_ms);
    let fraction = ((travelled % DAY_MS) << ANGLE_FRACTION) / DAY_MS;
    let angle = (i128::from(orbit.initial_phase_ndeg) + travelled / DAY_MS)
        .rem_euclid(i128::from(FULL_TURN_NDEG));
    let angle = i64::try_from(angle).map_err(|_| SpaceError::Overflow)?;
    let (cos, sin) = cos_sin(angle);
    // What is left of a nanodegree turns the point by an angle too small to need a series.
    let rest = (fraction.unsigned_abs() * RADIANS_PER_NDEG_Q94) >> (94 - FRACTION + ANGLE_FRACTION);
    let rest = rest as i128;
    let turned = [
        cos - ((sin * rest) >> FRACTION),
        sin + ((cos * rest) >> FRACTION),
    ];
    let mut position = [0; 2];
    for axis in 0..2 {
        // A radius times a cosine stays below 2^126.
        let product = i128::from(orbit.radius_m) * turned[axis];
        let metres = product >> FRACTION;
        let part = product - (metres << FRACTION);
        position[axis] =
            metres * NM_PER_M + ((part * NM_PER_M + (1 << (FRACTION - 1))) >> FRACTION);
    }
    Ok((position, turned))
}

/// Where a body stands at a time of 0 or more: a central one, which has no orbit, stays at
/// the origin.
fn point(orbit: Option<&Orbit>, time_ms: i64) -> Result<OrbitalPoint, SpaceError> {
    let position = match orbit {
        Some(orbit) => place(orbit, time_ms)?.0,
        None => [0, 0],
    };
    Ok(OrbitalPoint {
        x_m: whole(position[0], NM_PER_M)?,
        y_m: whole(position[1], NM_PER_M)?,
    })
}

/// Position and velocity of a body at a time of 0 or more: tangent to its circle, in the
/// sense of its motion; a central body is at rest (section 3.1 of the trajectory).
fn motion(orbit: Option<&Orbit>, time_ms: i64) -> Result<Motion, SpaceError> {
    let Some(orbit) = orbit else {
        return Ok(Motion {
            position_nm: [0, 0],
            velocity_um_s: [0, 0],
        });
    };
    let (position_nm, [cos, sin]) = place(orbit, time_ms)?;
    // Radius times mean motion, in um/s.
    let rate = (u128::from(orbit.mean_motion_ndeg_per_day.unsigned_abs()) * SPEED_Q94) >> 32;
    let speed = i128::try_from(rate)
        .ok()
        .and_then(|rate| rate.checked_mul(i128::from(orbit.radius_m)))
        .ok_or(SpaceError::Overflow)?
        >> (94 - 32);
    let along = |part: i128| {
        let product = speed.checked_mul(part).ok_or(SpaceError::Overflow)?;
        whole(product, 1 << FRACTION)
    };
    Ok(Motion {
        position_nm,
        velocity_um_s: [along(-sin)?, along(cos)?],
    })
}

/// Test support of the trajectory: the motion on an orbit given by its radius, mean motion
/// and initial phase, or at rest at the centre.
#[cfg(test)]
pub(crate) fn orbit_motion(
    orbit: Option<(i64, i64, i64)>,
    time_ms: i64,
) -> Result<Motion, SpaceError> {
    let orbit = orbit.map(
        |(radius_m, mean_motion_ndeg_per_day, initial_phase_ndeg)| Orbit {
            center: String::new(),
            radius_m,
            mean_motion_ndeg_per_day,
            initial_phase_ndeg,
        },
    );
    motion(orbit.as_ref(), time_ms)
}

/// Cosine and sine, in units of 2^-62, of an angle from 0 to a full turn excluded.
fn cos_sin(angle_ndeg: i64) -> (i128, i128) {
    let quadrant = angle_ndeg / QUARTER_TURN_NDEG;
    let rest = angle_ndeg % QUARTER_TURN_NDEG;
    // The series are summed up to an eighth of a turn; beyond, the complement swaps them.
    let (cos, sin) = if rest <= QUARTER_TURN_NDEG / 2 {
        series(rest)
    } else {
        let (cos, sin) = series(QUARTER_TURN_NDEG - rest);
        (sin, cos)
    };
    match quadrant {
        0 => (cos, sin),
        1 => (-sin, cos),
        2 => (-cos, -sin),
        _ => (sin, -cos),
    }
}

/// Taylor series of the cosine and the sine of an angle up to an eighth of a turn.
fn series(angle_ndeg: i64) -> (i128, i128) {
    let x = (u128::from(angle_ndeg.unsigned_abs()) * RADIANS_PER_NDEG_Q94) >> (94 - FRACTION);
    let mut term: u128 = 1 << FRACTION;
    let (mut cos, mut sin) = (0i128, 0i128);
    let mut order: u32 = 0;
    // Below an eighth of a turn each term is smaller than the one before: it reaches 0.
    while term != 0 {
        // A term is at most 2^62.
        let signed = if order % 4 < 2 {
            term as i128
        } else {
            -(term as i128)
        };
        if order.is_multiple_of(2) {
            cos += signed;
        } else {
            sin += signed;
        }
        order += 1;
        term = ((term * x) >> FRACTION) / u128::from(order);
    }
    (cos, sin)
}

/// Length of the segment between two points, in whole metres, rounded down.
fn segment(a: OrbitalPoint, b: OrbitalPoint) -> Result<i64, SpaceError> {
    let square = |from: i64, to: i64| u128::from(from.abs_diff(to)).pow(2);
    let sum = square(a.x_m, b.x_m)
        .checked_add(square(a.y_m, b.y_m))
        .ok_or(SpaceError::Overflow)?;
    i64::try_from(sum.isqrt()).map_err(|_| SpaceError::Overflow)
}
