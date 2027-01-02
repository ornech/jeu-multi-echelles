//! Bodies on circular orbits, around a central body or around one another, the places they
//! carry (specs/noyau/positions-des-etablissements.md), their motion, and the estimate of a trip
//! between two of those places (specs/noyau/positions-orbitales.md). Integers only; no value
//! of the world.
//!
//! A position is computed when it is read: no fact, no state change, and only the bodies asked
//! for are consulted (PO-I2, PO-I4).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

use crate::creation::EntityKind;
use crate::fact::{EntityId, FactPayload, PlaceAnchor};
#[cfg(feature = "local-3d-experiment")]
use crate::local_3d::{Local3dTemplate, central_angle_ndeg};
use crate::market::as_pairs;
#[cfg(feature = "local-3d-experiment")]
use crate::native_3d::{Native3dDiagnostic, Native3dRequest};
use crate::route::{DepartureCalibration, GroundKinematicProfile, Manner, Route, Stop, leaves};
use crate::trajectory::{Motion, Trajectory, whole};

use bodies::{Bodies, Body, Circle, Orbit, Rotation};

const DAY_MS: i128 = 86_400_000;
const QUARTER_TURN_NDEG: i64 = 90_000_000_000;
pub(crate) const FULL_TURN_NDEG: i64 = 4 * QUARTER_TURN_NDEG;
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
    BadAnchor,
    PlaceWithoutRotation,
    PlaceWithoutOrbit,
    UnattachedPlace,
    SameBody,
    DifferentCenter,
    BadTime,
    BadAcceleration,
    NotConverged,
    /// A bounded optimization stopped before its optimum: not a physical refusal.
    #[cfg(feature = "local-3d-experiment")]
    BudgetExceeded,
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
            Self::BadAnchor => "space_bad_anchor",
            Self::PlaceWithoutRotation => "space_place_without_rotation",
            Self::PlaceWithoutOrbit => "space_place_without_orbit",
            Self::UnattachedPlace => "travel_unattached_place",
            Self::SameBody => "travel_same_body",
            Self::DifferentCenter => "travel_different_center",
            Self::BadTime => "travel_bad_time",
            Self::BadAcceleration => "travel_bad_acceleration",
            Self::NotConverged => "travel_not_converged",
            #[cfg(feature = "local-3d-experiment")]
            Self::BudgetExceeded => "travel_budget_exceeded",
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
    /// When the vessel starts braking for good, from the departure.
    pub switch_ms: i64,
    /// Straight-line distance from the departure point to the arrival point.
    pub distance_m: i64,
}

/// A read-only trace of route construction and its physical trajectory.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NavigationDiagnostic {
    pub departure_ms: i64,
    pub duration_ms: i64,
    pub braking_elapsed_ms: i64,
    pub route_decisions: Vec<NavigationRouteDecision>,
    pub body: Option<NavigationDiagnosticBody>,
    pub stages: Vec<NavigationDiagnosticStage>,
    pub segments: Vec<NavigationDiagnosticSegment>,
    pub samples: Vec<NavigationDiagnosticSample>,
}

/// A branch observed while the kernel constructs the physical route, never an attitude order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NavigationRouteDecision {
    pub source: &'static str,
    pub branch: &'static str,
    pub first_segment_index: usize,
    pub last_segment_index: usize,
    pub acceleration_mm_s2: i64,
    pub ground_clearance_percent: i128,
    pub profile_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NavigationDiagnosticBody {
    pub designation: String,
    pub center_x_m: i64,
    pub center_y_m: i64,
    pub radius_m: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NavigationDiagnosticStage {
    pub name: String,
    pub elapsed_ms: i64,
    pub position_x_m: i64,
    pub position_y_m: i64,
    pub altitude_m: Option<i64>,
    pub segment_index: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NavigationDiagnosticSegment {
    pub index: usize,
    pub start_ms: i64,
    pub end_ms: i64,
    pub position_x_m: i64,
    pub position_y_m: i64,
    pub position_x_mm: i64,
    pub position_y_mm: i64,
    pub velocity_x_um_s: i64,
    pub velocity_y_um_s: i64,
    pub thrust_x_nm_s2: i64,
    pub thrust_y_nm_s2: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NavigationDiagnosticSample {
    pub elapsed_ms: i64,
    pub position_x_m: i64,
    pub position_y_m: i64,
    pub velocity_x_mm_s: i64,
    pub velocity_y_mm_s: i64,
    pub altitude_m: Option<i64>,
    pub segment_index: usize,
}

/// What stands between a vessel and its destination
/// (specs/noyau/saut-et-emergence.md, rule 1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Obstacle {
    pub what: ObstacleName,
    /// How far aside a vessel moves to see past it, in metres, across its line.
    pub aside_m: i64,
    /// Whether it moves to the left of its line, the shortest way.
    pub left: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ObstacleName {
    /// Label key of the body.
    Body(String),
    Place(EntityId),
}

/// How far from the destination a body no longer counts, in metres: the vessel emerges on the
/// free side of what surrounds its destination. CHOIX FICTIF provisoire.
const FREE_SIDE_M: i128 = 5_000_000_000;
/// How near a line passes another station without being held, in metres.
/// CHOIX FICTIF provisoire.
pub(crate) const STATION_KEEP_OFF_M: i64 = 10_000;
/// How far beyond a station a vessel waits beside it, in metres: out of the reach within which
/// the station forbids a jump.
const WAITING_M: i64 = 12_000;
/// How deep a line may graze a body, in metres: a ground base stands on it.
const GRAZE_M: i64 = 1_000;

/// The bodies of the world, reachable one at a time by their identifier: nothing can walk
/// them (PO-I4).
mod bodies {
    use alloc::collections::BTreeMap;
    use alloc::string::String;

    use serde::Serialize;

    /// A circle travelled at a constant rate: an orbit, or a place turning around its body.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(super) struct Circle {
        pub radius_m: i64,
        pub mean_motion_ndeg_per_day: i64,
        pub initial_phase_ndeg: i64,
    }

    #[derive(Clone, Debug, PartialEq, Eq, Serialize)]
    pub(super) struct Orbit {
        pub center: String,
        pub radius_m: i64,
        pub mean_motion_ndeg_per_day: i64,
        pub initial_phase_ndeg: i64,
    }

    impl Orbit {
        pub(super) fn circle(&self) -> Circle {
            Circle {
                radius_m: self.radius_m,
                mean_motion_ndeg_per_day: self.mean_motion_ndeg_per_day,
                initial_phase_ndeg: self.initial_phase_ndeg,
            }
        }
    }

    /// The rotation of a body on itself (specs/noyau/positions-des-etablissements.md, 3.2).
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
    pub(super) struct Rotation {
        pub initial_ndeg: i64,
        pub ndeg_per_day: i64,
    }

    #[derive(Clone, Debug, PartialEq, Eq, Serialize)]
    pub(super) struct Body {
        pub designation: String,
        /// Mean radius, in metres (specs/noyau/vue-pilote.md, section 3.1).
        pub radius_m: i64,
        /// `None` for a central body.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub orbit: Option<Orbit>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub rotation: Option<Rotation>,
        /// Gravitational parameter, in thousands of m³/s² (millionths of km³/s²).
        #[serde(skip_serializing_if = "Option::is_none")]
        pub gm_micro_km3_s2: Option<i64>,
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

/// Where a place stands from its body (specs/noyau/positions-des-etablissements.md, 3.3).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Attachment {
    body: String,
    anchor: PlaceAnchor,
    distance_m: i64,
    angle_ndeg: i64,
}

/// A place at the centre of its body is written as the body alone, as before the anchors.
impl Serialize for Attachment {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if self.anchor == PlaceAnchor::Centre {
            return serializer.serialize_str(&self.body);
        }
        let mut out = serializer.serialize_struct("Attachment", 4)?;
        out.serialize_field("body", &self.body)?;
        out.serialize_field("anchor", &self.anchor)?;
        out.serialize_field("distance_m", &self.distance_m)?;
        out.serialize_field("angle_ndeg", &self.angle_ndeg)?;
        out.end()
    }
}

/// Where a place moves: the circles from the place up to the body of its system, which stands
/// at the origin of the frame.
struct Track<'a> {
    root: &'a str,
    system: &'a str,
    body: &'a str,
    attachment: &'a Attachment,
    circles: Vec<Circle>,
    /// How far beyond the place itself, in metres.
    height_m: i64,
}

/// A body a route goes round, moving in the frame of its system.
pub(crate) struct Round {
    name: String,
    pub(crate) radius_m: i64,
    circles: Vec<Circle>,
}

impl Round {
    pub(crate) fn motion(&self, time_ms: i64) -> Result<Motion, SpaceError> {
        motion(&self.circles, time_ms)
    }

    /// Test support of the routes: a body on an orbit given as in `orbit_motion`.
    #[cfg(test)]
    pub(crate) fn drawn(radius_m: i64, orbit: Option<(i64, i64, i64)>) -> Self {
        Round {
            name: String::new(),
            radius_m,
            circles: orbit_circles(orbit),
        }
    }
}

/// An end of a trip.
#[derive(Clone, Copy)]
pub(crate) enum TripEnd<'a> {
    /// A place, left gently, or reached by the last way to a berth.
    Place((EntityId, Option<EntityKind>)),
    /// The point where a vessel waits beside a place, reached gently.
    Beside((EntityId, Option<EntityKind>)),
    /// What moves in the frame of the system of the place `near`, by the time of the world.
    Moving {
        near: (EntityId, Option<EntityKind>),
        motion: &'a dyn Fn(i64) -> Result<Motion, SpaceError>,
        manner: Manner<'a>,
    },
}

/// The bodies and the places attached to them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Space {
    bodies: Bodies,
    #[serde(serialize_with = "as_pairs")]
    attachments: BTreeMap<EntityId, Attachment>,
    /// The central bodies with a body turning around one of their satellites: their systems
    /// are the bodies just below them (specs/noyau/positions-des-etablissements.md, 3.1).
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    deep_roots: BTreeSet<String>,
    /// The bodies around each body: read from the orbits, not a part of the state.
    #[serde(skip)]
    satellites: BTreeMap<String, Vec<String>>,
    /// Local diagnostic route profile; it is deliberately not part of the world state.
    #[serde(skip)]
    ground_kinematics: GroundKinematicProfile,
    #[serde(skip)]
    ground_clearance_percent: i128,
    #[serde(skip)]
    ground_profile_id: String,
    #[serde(skip)]
    departure_calibration: Option<DepartureCalibration>,
}

impl Space {
    pub(crate) fn set_departure_calibration(&mut self, calibration: Option<DepartureCalibration>) {
        self.departure_calibration = calibration;
    }
    pub(crate) fn set_ground_profile(
        &mut self,
        id: String,
        clearance_percent: i128,
        profile: GroundKinematicProfile,
    ) {
        self.ground_profile_id = id;
        self.ground_clearance_percent = clearance_percent;
        self.ground_kinematics = profile;
    }

    pub(crate) fn ground_profile_id(&self) -> &str {
        &self.ground_profile_id
    }

    pub(crate) fn ground_clearance_percent(&self) -> i128 {
        if self.ground_clearance_percent == 0 {
            crate::route::DEFAULT_GROUND_CLEARANCE_PERCENT
        } else {
            self.ground_clearance_percent
        }
    }

    pub(crate) fn ground_kinematics(&self) -> GroundKinematicProfile {
        self.ground_kinematics
    }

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
            rotation_initial_ndeg,
            rotation_ndeg_per_day,
            gm_micro_km3_s2,
            ..
        } = payload
        else {
            return Ok(());
        };
        if self.bodies.get(body).is_some() {
            return Err(SpaceError::BodyExists);
        }
        match (rotation_initial_ndeg, rotation_ndeg_per_day) {
            (None, None) => {}
            (Some(initial), Some(rate)) if (0..FULL_TURN_NDEG).contains(initial) && *rate != 0 => {}
            _ => return Err(SpaceError::BadOrbit),
        }
        if gm_micro_km3_s2.is_some_and(|gm| gm <= 0) {
            return Err(SpaceError::BadOrbit);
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
                // Central or itself in orbit: defined before, so the hierarchy has no cycle.
                self.bodies
                    .get(center)
                    .map(|_| ())
                    .ok_or(SpaceError::UnknownCenter)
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
        let FactPayload::PlaceBodyDeclared {
            place: id,
            body,
            anchor,
            distance_m,
            angle_ndeg,
        } = payload
        else {
            return Ok(());
        };
        if place != Some(EntityKind::Place) {
            return Err(SpaceError::UnknownPlace);
        }
        let carrier = self.bodies.get(body).ok_or(SpaceError::UnknownBody)?;
        if self.attachments.contains_key(id) {
            return Err(SpaceError::PlaceAttached);
        }
        match (anchor, distance_m, angle_ndeg) {
            (None, None, None) => Ok(()),
            (Some(anchor), Some(distance), Some(angle)) => {
                if *distance < 0 || !(0..FULL_TURN_NDEG).contains(angle) {
                    return Err(SpaceError::BadAnchor);
                }
                match anchor {
                    PlaceAnchor::Centre if *distance != 0 || *angle != 0 => {
                        Err(SpaceError::BadAnchor)
                    }
                    PlaceAnchor::Rotation if carrier.rotation.is_none() => {
                        Err(SpaceError::PlaceWithoutRotation)
                    }
                    PlaceAnchor::Alignment if carrier.orbit.is_none() => {
                        Err(SpaceError::PlaceWithoutOrbit)
                    }
                    _ => Ok(()),
                }
            }
            _ => Err(SpaceError::BadAnchor),
        }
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
                rotation_initial_ndeg,
                rotation_ndeg_per_day,
                gm_micro_km3_s2,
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
                let rotation = match (rotation_initial_ndeg, rotation_ndeg_per_day) {
                    (Some(initial), Some(rate)) => Some(Rotation {
                        initial_ndeg: *initial,
                        ndeg_per_day: *rate,
                    }),
                    _ => None,
                };
                // A body around a satellite: the root of the satellite gets systems.
                if let Some(orbit) = &orbit
                    && let Ok(chain) = self.chain(&orbit.center)
                    && chain.len() >= 2
                    && let Some((root, _)) = chain.last()
                {
                    let root = String::from(*root);
                    self.deep_roots.insert(root);
                }
                if let Some(orbit) = &orbit {
                    let around = self.satellites.entry(orbit.center.clone()).or_default();
                    around.push(body.clone());
                }
                self.bodies.insert(
                    body.clone(),
                    Body {
                        designation: designation.clone(),
                        radius_m: *mean_radius_m,
                        orbit,
                        rotation,
                        gm_micro_km3_s2: *gm_micro_km3_s2,
                    },
                );
            }
            FactPayload::PlaceBodyDeclared {
                place,
                body,
                anchor,
                distance_m,
                angle_ndeg,
            } => {
                self.attachments.insert(
                    *place,
                    Attachment {
                        body: body.clone(),
                        anchor: anchor.unwrap_or(PlaceAnchor::Centre),
                        distance_m: distance_m.unwrap_or(0),
                        angle_ndeg: angle_ndeg.unwrap_or(0),
                    },
                );
            }
            _ => {}
        }
    }

    pub(crate) fn is_attached(&self, place: EntityId) -> bool {
        self.attachments.contains_key(&place)
    }

    /// The attachment of a place; `place` is the kind of the entity it names.
    fn attached(&self, id: EntityId, place: Option<EntityKind>) -> Result<&Attachment, SpaceError> {
        if place != Some(EntityKind::Place) {
            return Err(SpaceError::UnknownPlace);
        }
        self.attachments.get(&id).ok_or(SpaceError::UnattachedPlace)
    }

    /// A body, then its central body, up to the central body without orbit; each read once.
    fn chain<'a>(&'a self, body: &'a str) -> Result<Vec<(&'a str, &'a Body)>, SpaceError> {
        let mut chain = Vec::new();
        let mut at = body;
        loop {
            let found = self.bodies.get(at).ok_or(SpaceError::UnknownBody)?;
            chain.push((at, found));
            match &found.orbit {
                Some(orbit) => at = &orbit.center,
                None => return Ok(chain),
            }
        }
    }

    /// The system of a chain: the body just below its root when the root has systems, the root
    /// otherwise, as in a world of one level.
    fn system_of<'a>(&self, chain: &[(&'a str, &'a Body)]) -> &'a str {
        let root = chain[chain.len() - 1].0;
        if chain.len() >= 2 && self.deep_roots.contains(root) {
            chain[chain.len() - 2].0
        } else {
            root
        }
    }

    /// The circles of a place, from the place up to the body of its system.
    fn track(&self, place: (EntityId, Option<EntityKind>)) -> Result<Track<'_>, SpaceError> {
        let attachment = self.attached(place.0, place.1)?;
        let chain = self.chain(&attachment.body)?;
        let system = self.system_of(&chain);
        let mut circles = Vec::new();
        let turned = |rate: i64, phase: i64| Circle {
            radius_m: attachment.distance_m,
            mean_motion_ndeg_per_day: rate,
            initial_phase_ndeg: (phase + attachment.angle_ndeg).rem_euclid(FULL_TURN_NDEG),
        };
        let carrier = chain[0].1;
        match attachment.anchor {
            PlaceAnchor::Centre => {}
            PlaceAnchor::Rotation => {
                let rotation = carrier.rotation.ok_or(SpaceError::PlaceWithoutRotation)?;
                circles.push(turned(rotation.ndeg_per_day, rotation.initial_ndeg));
            }
            PlaceAnchor::Alignment => {
                let orbit = carrier
                    .orbit
                    .as_ref()
                    .ok_or(SpaceError::PlaceWithoutOrbit)?;
                circles.push(turned(
                    orbit.mean_motion_ndeg_per_day,
                    orbit.initial_phase_ndeg,
                ));
            }
        }
        for (_, body) in chain.iter().take_while(|(name, _)| *name != system) {
            if let Some(orbit) = &body.orbit {
                circles.push(orbit.circle());
            }
        }
        Ok(Track {
            root: chain[chain.len() - 1].0,
            system,
            body: &attachment.body,
            attachment,
            circles,
            height_m: 0,
        })
    }

    /// The mean radius and the gravitational parameter of the body a vessel can orbit at a
    /// place: the place stands at its centre and the body has a known parameter
    /// (specs/noyau/mise-en-orbite.md, section 3.1).
    pub(crate) fn orbited(&self, place: EntityId) -> Option<(i64, i64)> {
        let attachment = self.attachments.get(&place)?;
        let body = self.bodies.get(&attachment.body)?;
        (attachment.anchor == PlaceAnchor::Centre)
            .then_some(body.gm_micro_km3_s2)
            .flatten()
            .map(|gm| (body.radius_m, gm))
    }

    /// The places attached to a body, by identifier.
    pub(crate) fn attached_places(&self) -> impl Iterator<Item = EntityId> + '_ {
        self.attachments.keys().copied()
    }

    /// The circles from the body of a system up to its root.
    fn above(&self, system: &str) -> Result<Vec<Circle>, SpaceError> {
        let mut circles = Vec::new();
        let mut at = system;
        while let Some(orbit) = &self.bodies.get(at).ok_or(SpaceError::UnknownBody)?.orbit {
            circles.push(orbit.circle());
            at = &orbit.center;
        }
        Ok(circles)
    }

    /// Label key of the body a place is attached to.
    pub(crate) fn body_designation(&self, place: (EntityId, Option<EntityKind>)) -> Option<&str> {
        let attachment = self.attached(place.0, place.1).ok()?;
        self.bodies
            .get(&attachment.body)
            .map(|b| b.designation.as_str())
    }

    /// Whether a jump emergence offset from a place lies inside its parent body.
    pub(crate) fn emergence_below_surface(
        &self,
        station: (EntityId, Option<EntityKind>),
        side_m: [i128; 2],
        time_ms: i64,
    ) -> Result<bool, SpaceError> {
        let track = self.track(station)?;
        let radius_nm = i128::from(
            self.bodies
                .get(track.body)
                .ok_or(SpaceError::UnknownBody)?
                .radius_m,
        )
        .checked_mul(NM_PER_M)
        .ok_or(SpaceError::Overflow)?;
        let station_nm = self.motion_of(station, time_ms)?.position_nm;
        // `motion_of` is in the body's system frame. Keep the centre in that same frame;
        // `above(body)` would add the system's orbit around the root a second time.
        let body_circles: Vec<_> = self
            .chain(track.body)?
            .into_iter()
            .take_while(|(name, _)| *name != track.system)
            .filter_map(|(_, body)| body.orbit.as_ref().map(Orbit::circle))
            .collect();
        let centre_nm = motion(&body_circles, time_ms)?.position_nm;
        let mut distance_squared = 0i128;
        for axis in 0..2 {
            let side_nm = side_m[axis]
                .checked_mul(NM_PER_M)
                .ok_or(SpaceError::Overflow)?;
            let offset = station_nm[axis]
                .checked_sub(centre_nm[axis])
                .and_then(|value| value.checked_add(side_nm))
                .ok_or(SpaceError::Overflow)?;
            distance_squared = distance_squared
                .checked_add(offset.checked_mul(offset).ok_or(SpaceError::Overflow)?)
                .ok_or(SpaceError::Overflow)?;
        }
        Ok(distance_squared
            < radius_nm
                .checked_mul(radius_nm)
                .ok_or(SpaceError::Overflow)?)
    }

    /// Where a place stands off the centre of its body: whether it keeps its direction from the
    /// central body instead of turning with its own, its distance in metres and its angle.
    pub(crate) fn stand(&self, place: EntityId) -> Option<(bool, i64, i64)> {
        let attachment = self.attachments.get(&place)?;
        (attachment.anchor != PlaceAnchor::Centre).then_some((
            attachment.anchor == PlaceAnchor::Alignment,
            attachment.distance_m,
            attachment.angle_ndeg,
        ))
    }

    /// Label key of the system of the body a place is attached to: the body at the origin of
    /// the frame of the place.
    pub(crate) fn central_designation(
        &self,
        place: (EntityId, Option<EntityKind>),
    ) -> Option<&str> {
        let system = self.track(place).ok()?.system;
        self.bodies.get(system).map(|b| b.designation.as_str())
    }

    pub(crate) fn position(
        &self,
        place: (EntityId, Option<EntityKind>),
        time_ms: i64,
    ) -> Result<OrbitalPoint, SpaceError> {
        check_time(time_ms)?;
        point(&self.track(place)?.circles, time_ms)
    }

    /// Position and velocity of a place, in the frame of its system.
    pub(crate) fn motion_of(
        &self,
        place: (EntityId, Option<EntityKind>),
        time_ms: i64,
    ) -> Result<Motion, SpaceError> {
        check_time(time_ms)?;
        motion(&self.track(place)?.circles, time_ms)
    }

    /// Where a vessel waits beside a place: straight above it, seen from its body, and turning
    /// with it.
    pub(crate) fn motion_beside(
        &self,
        place: (EntityId, Option<EntityKind>),
        time_ms: i64,
    ) -> Result<Motion, SpaceError> {
        check_time(time_ms)?;
        motion(&self.track(place)?.raised().circles, time_ms)
    }

    /// Whether a trajectory that starts at `start_ms`, in the frame of the system of `near`,
    /// meets none of its bodies.
    pub(crate) fn is_clear(
        &self,
        near: (EntityId, Option<EntityKind>),
        flown: &Trajectory,
        start_ms: i64,
    ) -> Result<bool, SpaceError> {
        let bodies = self.system_bodies(self.track(near)?.system)?;
        let route = Route::new(&bodies, 1_000);
        for body in &bodies {
            match route.entered(flown, start_ms, body, flown.duration_ms)? {
                None => {}
                // Just off the ground and going up: a straight way out never comes back.
                Some(0) if leaves(flown, start_ms, body)? => {}
                Some(_) => return Ok(false),
            }
        }
        Ok(true)
    }

    /// The first body a trajectory that starts at `start_ms`, in the frame of the system of
    /// `near`, meets between two instants of it, and when.
    pub(crate) fn grounded(
        &self,
        near: (EntityId, Option<EntityKind>),
        flown: &Trajectory,
        start_ms: i64,
        (from, until): (i64, i64),
        acceleration_mm_s2: i64,
    ) -> Result<Option<(i64, Round)>, SpaceError> {
        let route = Route::new(&[], acceleration_mm_s2);
        let (mut first, mut until) = (None, until);
        for body in self.system_bodies(self.track(near)?.system)? {
            if let Some(at) = route.grounded(flown, start_ms, &body, (from, until))? {
                until = at;
                first = Some((at, body));
            }
        }
        Ok(first)
    }

    /// Whether two places belong to one system.
    pub(crate) fn same_system(
        &self,
        first: (EntityId, Option<EntityKind>),
        second: (EntityId, Option<EntityKind>),
    ) -> bool {
        matches!((self.track(first), self.track(second)), (Ok(a), Ok(b)) if a.system == b.system)
    }

    /// Distance between two places, in the frame of their system, or of their root when their
    /// systems differ (section 3.4).
    pub(crate) fn distance(
        &self,
        from: (EntityId, Option<EntityKind>),
        to: (EntityId, Option<EntityKind>),
        time_ms: i64,
    ) -> Result<i64, SpaceError> {
        let (a, b) = self.ends(from, to, time_ms)?;
        segment(a, b)
    }

    /// The vector from one place to another, in metres: the frames of the systems differ only
    /// by a translation, so its direction holds in the system of either place.
    pub(crate) fn offset(
        &self,
        from: (EntityId, Option<EntityKind>),
        to: (EntityId, Option<EntityKind>),
        time_ms: i64,
    ) -> Result<(i64, i64), SpaceError> {
        let (a, b) = self.ends(from, to, time_ms)?;
        let delta = |p: i64, q: i64| q.checked_sub(p).ok_or(SpaceError::Overflow);
        Ok((delta(a.x_m, b.x_m)?, delta(a.y_m, b.y_m)?))
    }

    /// Both places in a common frame: their system, or their root when their systems differ.
    fn ends(
        &self,
        from: (EntityId, Option<EntityKind>),
        to: (EntityId, Option<EntityKind>),
        time_ms: i64,
    ) -> Result<(OrbitalPoint, OrbitalPoint), SpaceError> {
        check_time(time_ms)?;
        let (first, second) = (self.track(from)?, self.track(to)?);
        if first.system == second.system {
            return Ok((
                point(&first.circles, time_ms)?,
                point(&second.circles, time_ms)?,
            ));
        }
        if first.root != second.root {
            return Err(SpaceError::DifferentCenter);
        }
        let whole_track = |track: &Track| -> Result<Vec<Circle>, SpaceError> {
            let mut circles = track.circles.clone();
            circles.extend(self.above(track.system)?);
            Ok(circles)
        };
        Ok((
            point(&whole_track(&first)?, time_ms)?,
            point(&whole_track(&second)?, time_ms)?,
        ))
    }

    /// What hides the destination `to` from a vessel at `own_m`, in the frame of the system of
    /// `frame`: the nearest body or station its line crosses. A body around the vessel or around
    /// its destination hides nothing.
    pub(crate) fn obstacle(
        &self,
        (frame, own_m): ((EntityId, Option<EntityKind>), [i128; 2]),
        to: (EntityId, Option<EntityKind>),
        time_ms: i64,
    ) -> Result<Option<Obstacle>, SpaceError> {
        check_time(time_ms)?;
        let at = |circles: &[Circle]| {
            point(circles, time_ms).map(|p| [i128::from(p.x_m), i128::from(p.y_m)])
        };
        let (left, aim) = (self.track(frame)?, self.track(to)?);
        if left.root != aim.root {
            return Err(SpaceError::DifferentCenter);
        }
        let system = at(&self.above(left.system)?)?;
        let own = [own_m[0] + system[0], own_m[1] + system[1]];
        let mut circles = aim.circles.clone();
        circles.extend(self.above(aim.system)?);
        let end = at(&circles)?;
        let line = [end[0] - own[0], end[1] - own[1]];
        let length = (line[0].pow(2) + line[1].pow(2)).isqrt();
        if length == 0 {
            return Ok(None);
        }
        let limit = (length / 2).max(length - FREE_SIDE_M);
        let away =
            |a: [i128; 2], b: [i128; 2]| ((a[0] - b[0]).pow(2) + (a[1] - b[1]).pow(2)).isqrt();
        let mut nearest: Option<(i128, Obstacle)> = None;
        let mut met = |centre: [i128; 2], radius_m: i64, graze_m: i64, what: ObstacleName| {
            let (radius, hidden) = (i128::from(radius_m), i128::from(radius_m - graze_m));
            let from = [centre[0] - own[0], centre[1] - own[1]];
            let along = ((from[0] * line[0] + from[1] * line[1]) / length).clamp(0, limit);
            let closest = [0, 1].map(|axis| own[axis] + line[axis] * along / length);
            if away(centre, closest) >= hidden
                || away(centre, own) < hidden
                || away(centre, end) < hidden
                || nearest.as_ref().is_some_and(|(found, _)| *found <= along)
            {
                return;
            }
            // How far to the left of the centre the line passes.
            let miss = (from[0] * line[1] - from[1] * line[0]) / length;
            let aside = (radius * 5 / 4 - miss.abs()).max(0) * length / (length - along);
            if let Ok(aside_m) = i64::try_from(aside) {
                let left = miss >= 0;
                nearest = Some((
                    along,
                    Obstacle {
                        what,
                        aside_m,
                        left,
                    },
                ));
            }
        };
        let mut seen = BTreeSet::new();
        for (&place, attachment) in &self.attachments {
            let chain = self.chain(&attachment.body)?;
            for (index, (name, body)) in chain.iter().enumerate() {
                if seen.insert(*name) {
                    let circles: Vec<Circle> = chain[index..]
                        .iter()
                        .filter_map(|(_, body)| body.orbit.as_ref().map(|orbit| orbit.circle()))
                        .collect();
                    let what = ObstacleName::Body(body.designation.clone());
                    met(at(&circles)?, body.radius_m, GRAZE_M, what);
                }
            }
            if place != to.0 && attachment.anchor != PlaceAnchor::Centre {
                let track = self.track((place, Some(EntityKind::Place)))?;
                let mut circles = track.circles;
                circles.extend(self.above(track.system)?);
                let what = ObstacleName::Place(place);
                met(at(&circles)?, STATION_KEEP_OFF_M, 0, what);
            }
        }
        Ok(nearest.map(|(_, obstacle)| obstacle))
    }

    /// The bodies of a system: the one at its origin, then those around it.
    fn system_bodies(&self, system: &str) -> Result<Vec<Round>, SpaceError> {
        let satellites = self.satellites.get(system);
        core::iter::once(system)
            .chain(satellites.into_iter().flatten().map(String::as_str))
            .map(|name| {
                let body = self.bodies.get(name).ok_or(SpaceError::UnknownBody)?;
                let orbit = body.orbit.as_ref().filter(|_| name != system);
                Ok(Round {
                    name: name.into(),
                    radius_m: body.radius_m,
                    circles: orbit.map(Orbit::circle).into_iter().collect(),
                })
            })
            .collect()
    }

    /// The trip under thrust between two ends of the same system, reached where the second one
    /// will be then, at its velocity, round the bodies in the way
    /// (specs/noyau/trajectoire-a-bascule-libre.md).
    pub(crate) fn trip(
        &self,
        from: TripEnd<'_>,
        to: TripEnd<'_>,
        departure_ms: i64,
        acceleration_mm_s2: i64,
    ) -> Result<Trajectory, SpaceError> {
        self.trip_with_decision(from, to, departure_ms, acceleration_mm_s2)
            .map(|(trajectory, _)| trajectory)
    }

    fn trip_with_decision(
        &self,
        from: TripEnd<'_>,
        to: TripEnd<'_>,
        departure_ms: i64,
        acceleration_mm_s2: i64,
    ) -> Result<(Trajectory, &'static str), SpaceError> {
        check_time(departure_ms)?;
        if acceleration_mm_s2 <= 0 {
            return Err(SpaceError::BadAcceleration);
        }
        let track = |end| match end {
            TripEnd::Place(place) => self.track(place),
            TripEnd::Beside(place) => self.track(place).map(Track::raised),
            TripEnd::Moving { near, .. } => self.track(near),
        };
        let (first, second) = (track(from)?, track(to)?);
        // Two places at the same spot of the same body.
        if let (TripEnd::Place(_), TripEnd::Place(_)) = (from, to)
            && first.attachment == second.attachment
        {
            return Err(SpaceError::SameBody);
        }
        if first.system != second.system {
            return Err(SpaceError::DifferentCenter);
        }
        let bodies = self.system_bodies(first.system)?;
        let (leaving, landing) = (first.on_circles(), second.on_circles());
        let stop = |end, track: &Track<'_>, place| match end {
            TripEnd::Place(_) | TripEnd::Beside(_) => Stop {
                motion: place,
                manner: track.manner(&bodies),
                berth: matches!(end, TripEnd::Place(_)),
            },
            TripEnd::Moving { motion, manner, .. } => Stop {
                motion,
                manner,
                berth: false,
            },
        };
        Route::new(&bodies, acceleration_mm_s2)
            .with_ground_clearance_percent(self.ground_clearance_percent())
            .expect("the active ground clearance is valid")
            .with_ground_kinematics(self.ground_kinematics)
            .expect("the active ground profile is valid")
            .with_departure_calibration(self.departure_calibration)
            .expect("the local departure calibration is valid")
            .plan_with_decision(
                &stop(from, &first, &leaving),
                &stop(to, &second, &landing),
                departure_ms,
            )
    }

    pub(crate) fn estimate(
        &self,
        from: (EntityId, Option<EntityKind>),
        to: (EntityId, Option<EntityKind>),
        departure_ms: i64,
        acceleration_mm_s2: i64,
    ) -> Result<TravelEstimate, SpaceError> {
        let (from, to) = (TripEnd::Place(from), TripEnd::Place(to));
        let trajectory = self.trip(from, to, departure_ms, acceleration_mm_s2)?;
        let duration_ms = trajectory.duration_ms;
        Ok(TravelEstimate {
            duration_ms,
            arrival_ms: departure_ms
                .checked_add(duration_ms)
                .ok_or(SpaceError::Overflow)?,
            switch_ms: trajectory.braking_ms()?,
            distance_m: segment(trajectory.at(0)?.0, trajectory.at(duration_ms)?.0)?,
        })
    }

    /// Independent XYZ surface route, confined to this opt-in diagnostic feature.
    #[cfg(feature = "local-3d-experiment")]
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn native_3d_route(
        &self,
        from: (EntityId, Option<EntityKind>),
        to: (EntityId, Option<EntityKind>),
        latitudes_ndeg: [i64; 2],
        departure_ms: i64,
        acceleration_mm_s2: i64,
        sample_step_ms: i64,
        waypoint_offset_deg: f64,
        initial_heading_deg: f64,
        angular_velocity_limit_deg_s: f64,
        angular_acceleration_limit_deg_s2: f64,
    ) -> Result<Native3dDiagnostic, SpaceError> {
        self.native_3d_route_with_clearance(
            from,
            to,
            latitudes_ndeg,
            departure_ms,
            acceleration_mm_s2,
            sample_step_ms,
            waypoint_offset_deg,
            initial_heading_deg,
            angular_velocity_limit_deg_s,
            angular_acceleration_limit_deg_s2,
            self.ground_clearance_percent(),
            None,
            false,
            None,
            crate::D4Timing::LocalCaps,
            None,
        )
    }

    /// Sweep-only variant that pins D3 while varying the exact D4 contour clearance.
    #[cfg(feature = "local-3d-experiment")]
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn native_3d_route_with_clearance(
        &self,
        from: (EntityId, Option<EntityKind>),
        to: (EntityId, Option<EntityKind>),
        latitudes_ndeg: [i64; 2],
        departure_ms: i64,
        acceleration_mm_s2: i64,
        sample_step_ms: i64,
        waypoint_offset_deg: f64,
        initial_heading_deg: f64,
        angular_velocity_limit_deg_s: f64,
        angular_acceleration_limit_deg_s2: f64,
        clearance_percent: i128,
        departure_transition_direction_xyz_body_fixed: Option<[f64; 3]>,
        corrected_d4: bool,
        jerk_limit_m_s3: Option<f64>,
        d4_timing: crate::D4Timing,
        terminal: Option<crate::TerminalApproach>,
    ) -> Result<Native3dDiagnostic, SpaceError> {
        let first = self.attached(from.0, from.1)?;
        let last = self.attached(to.0, to.1)?;
        let body = self
            .bodies
            .get(&first.body)
            .ok_or(SpaceError::UnknownBody)?;
        if first.body != last.body
            || first.anchor != PlaceAnchor::Rotation
            || last.anchor != PlaceAnchor::Rotation
            || first.distance_m != body.radius_m
            || last.distance_m != body.radius_m
            || from.0 == to.0
        {
            return Err(SpaceError::DifferentCenter);
        }
        let rotation = body.rotation.ok_or(SpaceError::BadOrbit)?;
        let lift = self.departure_calibration.unwrap_or(DepartureCalibration {
            lift_height_m: 30,
            lift_duration_ms: 11_000,
            hover_duration_ms: 0,
        });
        Native3dRequest {
            radius_m: body.radius_m,
            gravitational_parameter_thousands_m3_s2: body.gm_micro_km3_s2,
            latitudes_ndeg,
            longitudes_ndeg: [first.angle_ndeg, last.angle_ndeg],
            rotation_initial_ndeg: rotation.initial_ndeg,
            rotation_ndeg_per_day: rotation.ndeg_per_day,
            departure_ms,
            acceleration_mm_s2,
            clearance_percent,
            lift_height_m: lift.lift_height_m,
            lift_duration_ms: lift.lift_duration_ms,
            sample_step_ms,
            waypoint_offset_deg,
            initial_heading_deg,
            angular_velocity_limit_deg_s,
            angular_acceleration_limit_deg_s2,
            departure_transition_direction_xyz_body_fixed,
            corrected_d4,
            jerk_limit_m_s3,
            d4_timing,
            terminal,
        }
        .build()
    }

    /// A diagnostic-only equatorial proxy with the same central separation as two real
    /// ground sites. The cloned attachment never enters the persistent world.
    #[cfg(feature = "local-3d-experiment")]
    #[allow(clippy::float_arithmetic)] // Converts orbital integer states for the local XYZ diagnostic.
    pub(crate) fn local_3d_template(
        &self,
        from: (EntityId, Option<EntityKind>),
        to: (EntityId, Option<EntityKind>),
        latitudes_ndeg: [i64; 2],
        departure_ms: i64,
        acceleration_mm_s2: i64,
        sample_step_ms: i64,
    ) -> Result<Local3dTemplate, SpaceError> {
        let first = self.attached(from.0, from.1)?;
        let last = self.attached(to.0, to.1)?;
        let body = self
            .bodies
            .get(&first.body)
            .ok_or(SpaceError::UnknownBody)?;
        if first.body != last.body
            || first.anchor != PlaceAnchor::Rotation
            || last.anchor != PlaceAnchor::Rotation
            || first.distance_m != body.radius_m
            || last.distance_m != body.radius_m
            || from.0 == to.0
        {
            return Err(SpaceError::DifferentCenter);
        }
        let rotation = body.rotation.ok_or(SpaceError::BadOrbit)?;
        let angle = central_angle_ndeg(
            latitudes_ndeg[0],
            first.angle_ndeg,
            latitudes_ndeg[1],
            last.angle_ndeg,
        )?;
        let half = FULL_TURN_NDEG / 2;
        let longitude_delta =
            (last.angle_ndeg - first.angle_ndeg + half).rem_euclid(FULL_TURN_NDEG) - half;
        let sign = if longitude_delta < 0 { -1 } else { 1 };
        let mut proxy = self.clone();
        proxy
            .attachments
            .get_mut(&to.0)
            .ok_or(SpaceError::UnknownPlace)?
            .angle_ndeg = (first.angle_ndeg + sign * angle).rem_euclid(FULL_TURN_NDEG);
        let diagnostic =
            proxy.diagnostic_route(from, to, departure_ms, acceleration_mm_s2, sample_step_ms)?;
        if diagnostic
            .route_decisions
            .first()
            .is_none_or(|decision| decision.branch != "ground_hop")
        {
            return Err(SpaceError::BadOrbit);
        }
        let track = self.track(from)?;
        let rounds = self.system_bodies(track.system)?;
        let round = rounds
            .iter()
            .find(|candidate| candidate.name == first.body)
            .ok_or(SpaceError::UnknownBody)?;
        let mut centres = Vec::with_capacity(diagnostic.samples.len());
        for sample in &diagnostic.samples {
            let time = departure_ms + sample.elapsed_ms;
            let at = round.motion(time)?;
            let before = round.motion(time - 1_000)?;
            let after = round.motion(time + 1_000)?;
            let position = at.position_nm.map(|value| value as f64 / 1e9);
            let velocity = at.velocity_um_s.map(|value| value as f64 / 1e6);
            let acceleration = [0, 1]
                .map(|axis| (after.velocity_um_s[axis] - before.velocity_um_s[axis]) as f64 / 2e6);
            centres.push([position, velocity, acceleration]);
        }
        Ok(Local3dTemplate {
            diagnostic,
            radius_m: body.radius_m,
            latitudes_ndeg,
            from_longitude_ndeg: first.angle_ndeg,
            to_longitude_ndeg: last.angle_ndeg,
            rotation_initial_ndeg: rotation.initial_ndeg,
            rotation_ndeg_per_day: rotation.ndeg_per_day,
            sign,
            centres,
        })
    }

    /// Builds a deterministic diagnostic trace without advancing or mutating the world.
    pub(crate) fn diagnostic_route(
        &self,
        from: (EntityId, Option<EntityKind>),
        to: (EntityId, Option<EntityKind>),
        departure_ms: i64,
        acceleration_mm_s2: i64,
        sample_step_ms: i64,
    ) -> Result<NavigationDiagnostic, SpaceError> {
        if sample_step_ms <= 0 {
            return Err(SpaceError::BadTime);
        }
        let from_track = self.track(from)?;
        let body = self
            .bodies
            .get(from_track.body)
            .filter(|_| from_track.attachment.anchor != PlaceAnchor::Centre)
            .map(|body| NavigationDiagnosticBody {
                designation: body.designation.clone(),
                center_x_m: 0,
                center_y_m: 0,
                radius_m: body.radius_m,
            });
        let (trajectory, route_branch) = self.trip_with_decision(
            TripEnd::Place(from),
            TripEnd::Place(to),
            departure_ms,
            acceleration_mm_s2,
        )?;
        let duration_ms = trajectory.duration_ms;
        let legs = trajectory.legs(departure_ms)?;
        let segments = legs
            .iter()
            .enumerate()
            .map(|(index, leg)| NavigationDiagnosticSegment {
                index,
                start_ms: leg.start_ms - departure_ms,
                end_ms: leg.end_ms - departure_ms,
                position_x_m: leg.position_mm.0 / 1_000,
                position_y_m: leg.position_mm.1 / 1_000,
                position_x_mm: leg.position_mm.0,
                position_y_mm: leg.position_mm.1,
                velocity_x_um_s: leg.velocity_um_s.0,
                velocity_y_um_s: leg.velocity_um_s.1,
                thrust_x_nm_s2: leg.thrust_nm_s2.0,
                thrust_y_nm_s2: leg.thrust_nm_s2.1,
            })
            .collect::<Vec<_>>();

        let body_info = body.as_ref().map(|body| (body.radius_m, from_track.body));
        let altitude = |_elapsed_ms: i64, point: OrbitalPoint| -> Option<i64> {
            let (radius_m, _) = body_info?;
            // Trajectory coordinates are expressed in the system frame used by `trip`: the
            // central body of that system is the origin. Orbital motion above that system is not
            // part of this local route frame.
            let dx = i128::from(point.x_m) * NM_PER_M;
            let dy = i128::from(point.y_m) * NM_PER_M;
            let square = dx
                .checked_mul(dx)
                .and_then(|x| dy.checked_mul(dy).and_then(|y| x.checked_add(y)))?;
            let distance_m = square.isqrt() / NM_PER_M;
            i64::try_from(distance_m - i128::from(radius_m)).ok()
        };
        let mut times = BTreeSet::new();
        let mut elapsed_ms = 0;
        while elapsed_ms < duration_ms {
            times.insert(elapsed_ms);
            elapsed_ms = (elapsed_ms + sample_step_ms).min(duration_ms);
        }
        times.insert(duration_ms);
        for segment in &segments {
            times.insert(segment.start_ms);
            times.insert(segment.end_ms);
        }
        let mut samples = Vec::new();
        for elapsed_ms in times {
            let (point, velocity) = trajectory.at(elapsed_ms)?;
            let segment_index = segments
                .iter()
                .position(|segment| elapsed_ms <= segment.end_ms)
                .unwrap_or_else(|| segments.len().saturating_sub(1));
            samples.push(NavigationDiagnosticSample {
                elapsed_ms,
                position_x_m: point.x_m,
                position_y_m: point.y_m,
                velocity_x_mm_s: velocity.0,
                velocity_y_mm_s: velocity.1,
                altitude_m: altitude(elapsed_ms, point),
                segment_index,
            });
        }

        let stage = |name: &str, sample: &NavigationDiagnosticSample| NavigationDiagnosticStage {
            name: name.into(),
            elapsed_ms: sample.elapsed_ms,
            position_x_m: sample.position_x_m,
            position_y_m: sample.position_y_m,
            altitude_m: sample.altitude_m,
            segment_index: Some(sample.segment_index),
        };
        let mut stages = Vec::new();
        if let Some(first) = samples.first() {
            stages.push(stage("initial_place", first));
        }
        if body.is_some() {
            stages.push(NavigationDiagnosticStage {
                name: "body_center".into(),
                elapsed_ms: 0,
                position_x_m: 0,
                position_y_m: 0,
                altitude_m: None,
                segment_index: None,
            });
        }
        for segment in &segments {
            if let Some(sample) = samples
                .iter()
                .find(|sample| sample.elapsed_ms == segment.start_ms)
            {
                stages.push(stage("connection_start", sample));
            }
            if let Some(sample) = samples
                .iter()
                .find(|sample| sample.elapsed_ms == segment.end_ms)
            {
                stages.push(stage("physical_segment_end", sample));
            }
        }
        if let Some(sample) = samples
            .iter()
            .filter(|sample| sample.altitude_m.is_some())
            .min_by_key(|sample| sample.altitude_m)
        {
            stages.push(stage("contour_minimum", sample));
        }
        if let Some((radius_m, _)) = body_info {
            let clearance = i128::from(radius_m) * self.ground_clearance_percent() / 100;
            if let Some(sample) = samples.iter().find(|sample| {
                sample
                    .altitude_m
                    .is_some_and(|altitude| i128::from(altitude) >= clearance)
            }) {
                stages.push(stage("clearance_reached", sample));
            }
        }
        if let Some(last) = samples.last() {
            stages.push(stage("arrival_place", last));
        }

        Ok(NavigationDiagnostic {
            departure_ms,
            duration_ms,
            braking_elapsed_ms: trajectory.braking_ms()?,
            route_decisions: alloc::vec![NavigationRouteDecision {
                source: "Route::plan_with_decision",
                branch: route_branch,
                first_segment_index: 0,
                last_segment_index: segments.len().saturating_sub(1),
                acceleration_mm_s2,
                ground_clearance_percent: self.ground_clearance_percent(),
                profile_id: self.ground_profile_id().into(),
            }],
            body,
            stages,
            segments,
            samples,
        })
    }

    /// Test support: bodies consulted since the start.
    #[cfg(feature = "test-support")]
    pub(crate) fn consulted(&self) -> usize {
        self.bodies.probe.bodies()
    }
}

impl Track<'_> {
    /// The motion of the place, by the time of the world.
    fn on_circles(&self) -> impl Fn(i64) -> Result<Motion, SpaceError> + '_ {
        |time_ms| motion(&self.circles, time_ms)
    }

    /// The point where a vessel waits beside the place.
    fn raised(mut self) -> Self {
        // The first circle of a place at the centre of its body is the orbit of that body.
        if self.attachment.anchor != PlaceAnchor::Centre
            && let Some(circle) = self.circles.first_mut()
        {
            circle.radius_m += WAITING_M;
            self.height_m = WAITING_M;
        }
        self
    }

    /// How a vessel leaves the place or comes to it: over the ground of its body, or straight
    /// to a station.
    fn manner<'b>(&self, bodies: &'b [Round]) -> Manner<'b> {
        let body = bodies.iter().find(|body| body.name == self.body);
        match (self.attachment.anchor, body) {
            (PlaceAnchor::Centre, _) | (_, None) => Manner::Gentle(None),
            (_, Some(body)) if self.attachment.distance_m + self.height_m <= body.radius_m => {
                Manner::Grazing(body)
            }
            (_, Some(body)) => Manner::Gentle(Some(body)),
        }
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
fn place(orbit: &Circle, time_ms: i64) -> Result<([i128; 2], [i128; 2]), SpaceError> {
    let travelled = i128::from(orbit.mean_motion_ndeg_per_day) * i128::from(time_ms);
    let fraction = (travelled.rem_euclid(DAY_MS) << ANGLE_FRACTION) / DAY_MS;
    let angle = (i128::from(orbit.initial_phase_ndeg) + travelled.div_euclid(DAY_MS))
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

/// Where a place stands at a time of 0 or more: the sum of its circles; without any, at the
/// origin.
fn point(circles: &[Circle], time_ms: i64) -> Result<OrbitalPoint, SpaceError> {
    let position = motion(circles, time_ms)?.position_nm;
    Ok(OrbitalPoint {
        x_m: whole(position[0], NM_PER_M)?,
        y_m: whole(position[1], NM_PER_M)?,
    })
}

/// Position and velocity on a circle at a time of 0 or more: tangent to it, in the sense of
/// the motion (section 3.1 of the trajectory).
fn circle_motion(orbit: &Circle, time_ms: i64) -> Result<Motion, SpaceError> {
    let (position_nm, [cos, sin]) = place(orbit, time_ms)?;
    // Radius times mean motion, in um/s; a negative motion turns backwards.
    let rate = (u128::from(orbit.mean_motion_ndeg_per_day.unsigned_abs()) * SPEED_Q94) >> 32;
    let speed = i128::try_from(rate)
        .ok()
        .and_then(|rate| rate.checked_mul(i128::from(orbit.radius_m)))
        .ok_or(SpaceError::Overflow)?
        >> (94 - 32);
    let speed = speed * i128::from(orbit.mean_motion_ndeg_per_day.signum());
    let along = |part: i128| {
        let product = speed.checked_mul(part).ok_or(SpaceError::Overflow)?;
        whole(product, 1 << FRACTION)
    };
    Ok(Motion {
        position_nm,
        velocity_um_s: [along(-sin)?, along(cos)?],
    })
}

/// Position and velocity of a place: the sums over its circles; at rest at the origin without
/// any (section 3.4).
fn motion(circles: &[Circle], time_ms: i64) -> Result<Motion, SpaceError> {
    let mut sum = Motion {
        position_nm: [0, 0],
        velocity_um_s: [0, 0],
    };
    for circle in circles {
        let part = circle_motion(circle, time_ms)?;
        for axis in 0..2 {
            sum.position_nm[axis] = sum.position_nm[axis]
                .checked_add(part.position_nm[axis])
                .ok_or(SpaceError::Overflow)?;
            sum.velocity_um_s[axis] = sum.velocity_um_s[axis]
                .checked_add(part.velocity_um_s[axis])
                .ok_or(SpaceError::Overflow)?;
        }
    }
    Ok(sum)
}

/// Test support of the trajectory: the motion on an orbit given by its radius, mean motion
/// and initial phase, or at rest at the centre.
#[cfg(test)]
pub(crate) fn orbit_motion(
    orbit: Option<(i64, i64, i64)>,
    time_ms: i64,
) -> Result<Motion, SpaceError> {
    motion(&orbit_circles(orbit), time_ms)
}

#[cfg(test)]
fn orbit_circles(orbit: Option<(i64, i64, i64)>) -> Vec<Circle> {
    orbit
        .map(
            |(radius_m, mean_motion_ndeg_per_day, initial_phase_ndeg)| Circle {
                radius_m,
                mean_motion_ndeg_per_day,
                initial_phase_ndeg,
            },
        )
        .into_iter()
        .collect()
}

/// A circle a vessel travels around a place at a constant rate, from the point it enters it at
/// (specs/noyau/mise-en-orbite.md, section 3.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Ring {
    pub(crate) start_ms: i64,
    /// Where it starts, from the place.
    pub(crate) x_m: i64,
    pub(crate) y_m: i64,
    pub(crate) radius_m: i64,
    /// Negative for a retrograde orbit.
    pub(crate) mean_motion_ndeg_per_day: i64,
}

impl Ring {
    /// Position and velocity from the place: the turn made since the start, applied to the
    /// point of the start.
    pub(crate) fn motion(&self, time_ms: i64) -> Result<Motion, SpaceError> {
        let circle = Circle {
            radius_m: self.radius_m,
            mean_motion_ndeg_per_day: self.mean_motion_ndeg_per_day,
            initial_phase_ndeg: 0,
        };
        let turned = circle_motion(&circle, time_ms - self.start_ms)?;
        let (x, y) = (i128::from(self.x_m), i128::from(self.y_m));
        let radius = i128::from(self.radius_m);
        let [px, py] = turned.position_nm;
        let [vx, vy] = turned.velocity_um_s.map(i128::from);
        let speed = |value: i128| i64::try_from(value / radius).map_err(|_| SpaceError::Overflow);
        Ok(Motion {
            position_nm: [(px * x - py * y) / radius, (px * y + py * x) / radius],
            velocity_um_s: [speed(vx * x - vy * y)?, speed(vx * y + vy * x)?],
        })
    }

    /// The same circle, told from where it passes at `time_ms`.
    pub(crate) fn entered_at(&self, time_ms: i64) -> Result<Self, SpaceError> {
        let metres = |nm: i128| i64::try_from(nm / NM_PER_M).map_err(|_| SpaceError::Overflow);
        let [x_nm, y_nm] = self.motion(time_ms)?.position_nm;
        Ok(Self {
            start_ms: time_ms,
            x_m: metres(x_nm)?,
            y_m: metres(y_nm)?,
            ..*self
        })
    }
}

/// The mean motion of a circular orbit, in nanodegrees a day: the speed is the square root of
/// the gravitational parameter over the radius.
pub(crate) fn orbital_motion(gm_micro_km3_s2: i64, radius_m: i64) -> Result<i64, SpaceError> {
    let (Ok(gm), Ok(radius)) = (u128::try_from(gm_micro_km3_s2), u128::try_from(radius_m)) else {
        return Err(SpaceError::BadOrbit);
    };
    if radius == 0 {
        return Err(SpaceError::BadOrbit);
    }
    // The parameter is in thousands of m³/s²: times 10^15, the root is in um/s.
    let speed = (gm * 1_000_000_000_000_000 / radius).isqrt();
    let motion = (speed << 80) / ((SPEED_Q94 >> 14) * radius);
    i64::try_from(motion).map_err(|_| SpaceError::Overflow)
}

/// Cosine and sine, in units of 2^-62, of an angle from 0 to a full turn excluded.
pub(crate) fn cos_sin(angle_ndeg: i64) -> (i128, i128) {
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

#[cfg(test)]
mod orbit_tests {
    use super::{Ring, orbital_motion};

    /// MO-T02: Jupiter weighs 1.267e8 km³/s²; 139 822 km from its centre, the third law of
    /// Kepler gives a period of 8 h 07 min and a speed of 30.1 km/s.
    #[test]
    fn mo_t02_the_motion_follows_the_mass_of_the_body() {
        let motion = orbital_motion(126_686_534_000_000, 139_822_000).unwrap();
        let hours = 24.0 * 360e9 / motion as f64;
        assert!((hours - 8.105).abs() < 0.01, "{hours} h");
        assert!(orbital_motion(1, 0).is_err());
    }

    /// MO-T03: the vessel stays on its circle, starts at its point, comes back after a turn, and
    /// a negative motion mirrors a positive one.
    #[test]
    fn mo_t03_the_ring_starts_at_its_point_and_closes() {
        let ring = |motion| Ring {
            start_ms: 1_000,
            x_m: 60_000_000,
            y_m: 80_000_000,
            radius_m: 100_000_000,
            mean_motion_ndeg_per_day: motion,
        };
        // A turn in a day.
        let direct = ring(360_000_000_000);
        let metres = |nm: [i128; 2]| nm.map(|nm| nm / 1_000_000_000);
        for days in [0, 1] {
            let at = direct.motion(1_000 + days * 86_400_000).unwrap();
            assert_eq!(metres(at.position_nm), [60_000_000, 80_000_000]);
            // 100 000 km in a day over 2 pi: 7 272 m/s, across the radius.
            let [vx, vy] = at.velocity_um_s.map(|um| um / 1_000_000);
            assert_eq!([vx, vy], [-5_817, 4_363]);
        }
        let quarter = metres(direct.motion(1_000 + 21_600_000).unwrap().position_nm);
        assert!(quarter[0].abs_diff(-80_000_000) <= 1 && quarter[1].abs_diff(60_000_000) <= 1);
        let back = metres(
            ring(-360_000_000_000)
                .motion(1_000 + 21_600_000)
                .unwrap()
                .position_nm,
        );
        assert!(back[0].abs_diff(80_000_000) <= 1 && back[1].abs_diff(-60_000_000) <= 1);
    }
}

#[cfg(test)]
mod ground_profile_tests {
    use super::Space;
    use crate::route::GroundKinematicProfile;
    use alloc::format;

    #[test]
    fn explicit_clearance_is_not_clamped_to_the_historical_default() {
        let reference = Space::default();
        assert_eq!(reference.ground_clearance_percent(), 25);

        let mut explicit_25 = Space::default();
        explicit_25.set_ground_profile("explicit-25".into(), 25, GroundKinematicProfile::REFERENCE);
        let mut explicit_15 = Space::default();
        explicit_15.set_ground_profile("explicit-15".into(), 15, GroundKinematicProfile::REFERENCE);

        assert_eq!(explicit_25.ground_clearance_percent(), 25);
        assert_eq!(explicit_15.ground_clearance_percent(), 15);

        for clearance in [1, 2, 5, 10, 15] {
            let mut explicit = Space::default();
            explicit.set_ground_profile(
                format!("explicit-{clearance}"),
                clearance,
                GroundKinematicProfile::REFERENCE,
            );
            assert_eq!(
                explicit.ground_clearance_percent(),
                clearance,
                "explicit {clearance}% must not be clamped"
            );
        }
    }
}

#[cfg(test)]
mod emergence_safety_tests {
    use super::{Attachment, Body, EntityId, EntityKind, Orbit, PlaceAnchor, Rotation, Space};

    #[test]
    fn emergence_safety_uses_the_destinations_system_frame() {
        let mut space = Space::default();
        space.deep_roots.insert("sun".into());
        space.bodies.insert(
            "sun".into(),
            Body {
                designation: "Sun".into(),
                radius_m: 696_000_000,
                orbit: None,
                rotation: None,
                gm_micro_km3_s2: None,
            },
        );
        let radius = 3_389_514;
        space.bodies.insert(
            "mars".into(),
            Body {
                designation: "Mars".into(),
                radius_m: radius,
                orbit: Some(Orbit {
                    center: "sun".into(),
                    radius_m: 228_000_000_000,
                    mean_motion_ndeg_per_day: 524_000_000,
                    initial_phase_ndeg: 0,
                }),
                rotation: Some(Rotation {
                    initial_ndeg: 0,
                    ndeg_per_day: 0,
                }),
                gm_micro_km3_s2: None,
            },
        );
        space.attachments.insert(
            EntityId(1),
            Attachment {
                body: "mars".into(),
                anchor: PlaceAnchor::Rotation,
                distance_m: radius,
                angle_ndeg: 0,
            },
        );
        let destination = (EntityId(1), Some(EntityKind::Place));
        assert!(
            space
                .emergence_below_surface(destination, [-(radius as i128), 0], 13_560_000)
                .unwrap()
        );
        assert!(
            !space
                .emergence_below_surface(destination, [200_000_000, 0], 13_560_000)
                .unwrap()
        );
    }

    #[test]
    fn midpoint_between_colonies_cannot_be_a_jump_emergence() {
        let radius = 469_700;
        let mut space = Space::default();
        space.bodies.insert(
            "ceres".into(),
            Body {
                designation: "Ceres".into(),
                radius_m: radius,
                orbit: None,
                rotation: Some(Rotation {
                    initial_ndeg: 0,
                    ndeg_per_day: 0,
                }),
                gm_micro_km3_s2: None,
            },
        );
        space.attachments.insert(
            EntityId(1),
            Attachment {
                body: "ceres".into(),
                anchor: PlaceAnchor::Rotation,
                distance_m: radius,
                angle_ndeg: 90_000_000_000,
            },
        );
        let destination = (EntityId(1), Some(EntityKind::Place));
        // The midpoint of two quarter-turn-separated surface colonies lies inside.
        assert!(
            space
                .emergence_below_surface(destination, [radius as i128 / 2, -radius as i128 / 2], 0)
                .unwrap()
        );
        assert!(
            !space
                .emergence_below_surface(destination, [0, radius as i128], 0)
                .unwrap()
        );
    }
}
