//! Fuel and flights of the vessels (specs/noyau/vol-et-carburant.md). Fuel is held by the
//! conservation ledger. A flight is computed from the fact that starts it; the engine writes how
//! it ends. Integers only; no value of the world.

use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde::Serialize;

use crate::cargo::{Cargo, CargoError};
use crate::catalog::Catalog;
use crate::creation::{DockError, Entities, EntityKind};
use crate::credit::Credit;
use crate::fact::{EntityId, Fact, FactPayload};
use crate::ledger::{Ledger, LedgerDirection, LedgerRegistry};
use crate::market::{ComponentFact, as_pairs};
use crate::route::{FINAL_MS, Manner};
use crate::rule::{DeclaredFact, TypeRef};
use crate::space::{
    Obstacle, OrbitalPoint, Ring, STATION_KEEP_OFF_M, Space, SpaceError, TripEnd, orbital_motion,
};
use crate::time::TickDuration;
use crate::trajectory::{FlightLeg, Motion, Trajectory, whole};

mod circling;
mod ground;
mod manual;
mod mission;

pub(crate) use circling::CIRCLING_PROGRAMMED;
use circling::Circling;
pub(crate) use ground::GROUND_AVOIDED;
use ground::Ground;
use manual::Manual;
pub use manual::ManualThrust;
pub(crate) use manual::{BRAKING_ALARM, BRAKING_MISSED, THRUST_CHANGED};
pub(crate) use mission::{Answer, Approach, Order, Pair};

const TANK_FILLED: &str = "vessel.tank.filled";
pub(crate) const REFUEL_COMPLETED: &str = "vessel.refuel.completed";
pub(crate) const DESTINATION_PROGRAMMED: &str = "vessel.destination.programmed";
pub(crate) const FLIGHT_ARRIVED: &str = "vessel.flight.arrived";
pub(crate) const FLIGHT_EXHAUSTED: &str = "vessel.flight.exhausted";
pub(crate) const DOCKING_COMPLETED: &str = "vessel.docking.completed";
pub(crate) const ENGINE_CUT: &str = "vessel.engine.cut";
pub(crate) const RENDEZVOUS_PROGRAMMED: &str = "vessel.rendezvous.programmed";
pub(crate) const RENDEZVOUS_COMPLETED: &str = "vessel.rendezvous.completed";
pub(crate) const RESUMPTION_PROGRAMMED: &str = "vessel.resumption.programmed";
pub(crate) const FUEL_TRANSFERRED: &str = "vessel.fuel.transferred";
pub(crate) const TOW_PROGRAMMED: &str = "vessel.tow.programmed";
pub(crate) const HOLDING_STARTED: &str = "vessel.holding.started";
pub(crate) const JUMP_STARTED: &str = "vessel.jump.started";
pub(crate) const JUMP_EMERGED: &str = "vessel.jump.emerged";
/// Speed of a jump at overdrive 1, in meters per second: 24 astronomical units per day.
/// CHOIX FICTIF provisoire (specs/noyau/saut-et-emergence.md, section 4).
const JUMP_SPEED_M_S: i64 = 41_554_964;
/// Overdrives a jump order may choose, in percent (specs/noyau/saut-et-emergence.md, rule 4).
/// DÉCISION DE CONCEPTION provisoire.
const JUMP_OVERDRIVES_PCT: [i64; 3] = [100, 150, 200];
/// The overdrive of a jump fact that names none.
pub(crate) const DEFAULT_OVERDRIVE_PCT: i64 = 100;
pub(crate) const CLEARANCE_PROGRAMMED: &str = "vessel.clearance.programmed";
pub(crate) const CLEARANCE_COMPLETED: &str = "vessel.clearance.completed";
/// A jump that starts once the vessel has braked down to `JUMP_BRAKED_SPEED_MM_S`.
pub(crate) const JUMP_PROGRAMMED: &str = "vessel.jump.programmed";
/// Distance a vessel must keep from the place it leaves to jump, in metres: 5 000 km.
/// CHOIX FICTIF provisoire (specs/noyau/saut-et-emergence.md, section 4).
pub(crate) const CLEARANCE_M: i64 = 100_000;
/// The point a clearance aims at lies this far beyond `CLEARANCE_M`, so that the rounding of
/// the flight never leaves the vessel short of it.
const CLEARANCE_MARGIN_M: i64 = 1_000;
/// Radius of the control zone of an establishment, in metres: 200 000 km. A jump emerges at
/// its limit (specs/noyau/saut-et-emergence.md, rule 5). CHOIX FICTIF provisoire.
const CONTROL_RADIUS_M: i64 = 200_000_000;
/// Time a vessel takes from its emergence to an orbit, or to the last way to a berth: 30 min,
/// 75 s of real time at k = 24. CHOIX FICTIF provisoire (JF, 2026-12-20): chosen for the view,
/// not for the speed.
const APPROACH_MS: i64 = 1_800_000;
/// How many thrusts are tried for an approach to last that long.
const APPROACH_TRIES: u32 = 16;
/// Shortest time a clearance takes: 30 min, 75 s of real time at k = 24. Its acceleration is
/// lowered to last that long. CHOIX FICTIF provisoire (JF, 2026-12-20): chosen for the view.
const CLEARANCE_MS: i64 = 1_800_000;
/// Highest speed relative to the place left at which a vessel enters a jump: 10 km/s.
/// CHOIX FICTIF provisoire.
const JUMP_ENTRY_SPEED_MM_S: i64 = 10_000_000;
/// The speed a vessel brakes down to before its jump: under the limit by more than the rounding.
const JUMP_BRAKED_SPEED_MM_S: i64 = 9_900_000;
/// Capacity of the jump reserve, in metres of jump: 8 astronomical units.
/// CHOIX FICTIF provisoire.
const JUMP_RESERVE_M: i64 = 8 * 149_597_870_700;
/// How long the way of a vessel left adrift near the one it joined must meet no body: an hour.
const CLEAR_DRIFT_MS: i64 = 3_600_000;
/// Time the reactor takes to fill an empty jump reserve: one hour of game time.
/// CHOIX FICTIF provisoire.
const JUMP_CHARGE_MS: i64 = 3_600_000;
/// The lowest altitude of an orbit around a small body, in metres: 200 km.
/// CHOIX FICTIF provisoire (specs/noyau/mise-en-orbite.md, section 4).
const LOWEST_ORBIT_M: i64 = 200_000;
const NM_PER_M: i128 = 1_000_000_000;
const VERSION: u32 = 1;
/// The docking names its dock (specs/noyau/attente-et-docks.md); version 1, without one,
/// stays readable.
const DOCKING_VERSION: u32 = 2;
/// Why a vessel holds (`vessel.holding.started`, field `reason`).
const NO_FREE_DOCK: i64 = 1;
const CLASS_NOT_DOCKABLE: i64 = 2;
/// The station takes no vessel whose transponder is off (specs/noyau/interception.md).
const TRANSPONDER_OFF: i64 = 3;
/// The navy of the State of the station is after the vessel (the same specification).
const NAVY_CHECK: i64 = 4;

/// The unit of the tanks, the reasons that move fuel and the properties read on a vessel, as
/// the catalogue names them (`flight.convention.defined`): the component names none (FL-I7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct FlightConvention {
    unit: String,
    initial_reason: String,
    refuel_reason: String,
    burn_reason: String,
    fuel_flow: String,
    tank_capacity: String,
    container_capacity: String,
    /// The property that caps the acceleration of a vessel, when the catalogue names one.
    #[serde(skip_serializing_if = "Option::is_none")]
    acceleration_cap: Option<String>,
}

pub(crate) const TICK_MS: i64 = TickDuration::REGION_DEFAULT_MS as i64;

/// Why a definition, a query or a flight fact was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlightError {
    LimitExists,
    BadLimit,
    /// The catalogue already defines the convention of the flight.
    ConventionExists,
    UnknownVessel,
    UnitUndefined,
    UnknownReason,
    TankExists,
    BadQuantity,
    NotMoored,
    NotMooredHere,
    NotFlying,
    TargetNotAdrift,
    NotAdrift,
    NotAlongside,
    /// A vessel is flying toward this one.
    Awaited,
    EmptyTank,
    LimitUndefined,
    BadAcceleration,
    AccelerationTooHigh,
    BadTime,
    /// A refusal of the trip estimate or of a place.
    Space(SpaceError),
    /// A refusal of a vessel property.
    Property(CargoError),
    Overflow,
    /// The type definition of the fact lacks a field the component needs.
    MissingField,
    /// A docking refused (specs/noyau/attente-et-docks.md).
    Dock(DockError),
    /// A jump from too near the place left (specs/noyau/saut-et-emergence.md, rule 1).
    TooClose,
    UnsafeEmergence,
    /// A jump faster than the entry speed allows.
    TooFast,
    /// A jump longer than the jump reserve holds.
    ReserveTooLow,
    /// A jump whose braking needs more fuel than the tank holds.
    FuelTooLow,
    /// A jump overdrive outside the levels allowed.
    UnknownOverdrive,
    /// An orbit asked for where there is none, missing where one is needed, or outside the
    /// altitudes allowed (specs/noyau/mise-en-orbite.md, section 3.2).
    BadOrbit,
    /// A thrust commanded outside 0..=10 000 (specs/noyau/pilotage-auto-manuel.md, 3.6).
    BadSetpoint,
    /// The thrust of a tug, of a clearance or of a braking before a jump is not commanded.
    InManoeuvre,
    /// The engine cannot take back a vessel that no longer has room to stop.
    NoFeasiblePlan,
}

impl FlightError {
    /// Refusal code of section 3.9, and of the refusals of the rendezvous and of the
    /// resumption.
    pub fn code(self) -> &'static str {
        match self {
            Self::LimitExists => "flight_limit_exists",
            Self::BadLimit => "flight_bad_limit",
            Self::ConventionExists => "flight_convention_exists",
            Self::UnknownVessel => "flight_unknown_vessel",
            Self::UnitUndefined => "flight_unit_undefined",
            Self::UnknownReason => "unknown_reason",
            Self::TankExists => "flight_tank_exists",
            Self::BadQuantity => "flight_bad_quantity",
            Self::NotMoored => "flight_not_moored",
            Self::NotMooredHere => "flight_not_moored_here",
            Self::NotFlying => "flight_not_flying",
            Self::TargetNotAdrift => "flight_target_not_adrift",
            Self::NotAdrift => "flight_not_adrift",
            Self::NotAlongside => "flight_not_alongside",
            Self::Awaited => "flight_awaited",
            Self::EmptyTank => "flight_empty_tank",
            Self::LimitUndefined => "flight_limit_undefined",
            Self::BadAcceleration => "flight_bad_acceleration",
            Self::AccelerationTooHigh => "flight_acceleration_too_high",
            Self::BadTime => "flight_bad_time",
            Self::Space(error) => error.code(),
            Self::Property(error) => error.code(),
            Self::Overflow => "depassement",
            Self::MissingField => "champs_non_conformes",
            Self::Dock(error) => error.code(),
            Self::TooClose => "flight_too_close",
            Self::UnsafeEmergence => "flight_unsafe_emergence",
            Self::TooFast => "flight_too_fast",
            Self::ReserveTooLow => "flight_reserve_too_low",
            Self::FuelTooLow => "flight_fuel_too_low",
            Self::UnknownOverdrive => "flight_unknown_overdrive",
            Self::BadOrbit => "flight_bad_orbit",
            Self::BadSetpoint => "flight_bad_setpoint",
            Self::InManoeuvre => "flight_in_manoeuvre",
            Self::NoFeasiblePlan => "flight_no_feasible_plan",
        }
    }
}

impl From<SpaceError> for FlightError {
    fn from(error: SpaceError) -> Self {
        Self::Space(error)
    }
}

impl From<CargoError> for FlightError {
    fn from(error: CargoError) -> Self {
        Self::Property(error)
    }
}

/// Where a vessel stands (section 3.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VesselState {
    Moored {
        station: EntityId,
    },
    InFlight {
        origin: EntityId,
        destination: EntityId,
    },
    Approaching {
        station: EntityId,
    },
    /// Near an establishment, without a dock (specs/noyau/attente-et-docks.md).
    Holding {
        station: EntityId,
    },
    /// In a jump, until it emerges near its destination (specs/noyau/saut-et-emergence.md).
    Jumping {
        destination: EntityId,
    },
    /// Around a body without establishment, or on its way to its orbit
    /// (specs/noyau/mise-en-orbite.md).
    Orbiting {
        place: EntityId,
    },
    Adrift,
    /// With the drifting vessel it has joined.
    Alongside {
        target: EntityId,
    },
    /// Around the vessel it has joined, under thrust (specs/noyau/rendez-vous.md, 3.4 ter).
    Circling {
        target: EntityId,
    },
    /// Taken along by a vessel in flight.
    Towed {
        tug: EntityId,
    },
}

/// How a vessel in flight is getting on
/// (specs/noyau/carte-vaisseaux-en-mouvement.md, section 3.1). Times are world times.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlightProgress {
    pub origin: EntityId,
    pub destination: EntityId,
    pub departure_ms: i64,
    /// Requested acceleration of a programmed trip; absent for a post-jump approach.
    pub acceleration_mm_s2: Option<i64>,
    /// When the vessel turns over to brake for good.
    pub switch_at_ms: i64,
    /// Planned arrival.
    pub arrival_ms: i64,
    /// When the vessel arrives, or runs dry.
    pub end_ms: i64,
    pub runs_dry: bool,
    pub departure_point: OrbitalPoint,
    /// Where the vessel is to arrive, in the common plane.
    pub arrival_point: OrbitalPoint,
    /// Where the vessel is at the time asked about, or at the end when that is past.
    pub position: OrbitalPoint,
    /// (x, y) in mm/s, at the same time.
    pub velocity_mm_s: (i64, i64),
    /// The whole way, up to the planned arrival, one stretch of even thrust after the other.
    pub legs: Vec<FlightLeg>,
    /// Fuel at the departure, fuel left at the end.
    pub departure_fuel: i64,
    pub end_fuel: i64,
    /// A clearance before a jump: `destination` is the station of the jump.
    pub clearance: bool,
    /// A clearance that brakes a vessel already launched: the jump starts at its end.
    pub braking: bool,
    /// The approach after a jump: the vessel has just emerged where the flight starts.
    pub emerged: bool,
    /// A tug keeps the vessel off the ground and brings it to its destination.
    pub assisted: bool,
    /// The thrust of a vessel flown by hand: `end_ms` is then no arrival.
    pub manual: Option<ManualThrust>,
}

/// The engines and tank of a vessel at a time, in the units of the convention of the flight
/// (specs/noyau/mfd-pilote.md, section 3.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Propulsion {
    pub fuel: i64,
    pub tank_capacity: i64,
    pub fuel_flow: i64,
}

/// A flight under way: what its departure fixed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Trip {
    /// The programming fact, cause of the end of the flight.
    cause: String,
    origin: EntityId,
    /// A station, or the vessel a rendezvous joins.
    destination: EntityId,
    /// The drift of that vessel, for a rendezvous.
    #[serde(skip_serializing_if = "Option::is_none")]
    target: Option<Drift>,
    /// A rendezvous with a vessel that is not adrift: it ends adrift close to it, not linked.
    #[serde(skip_serializing_if = "core::ops::Not::not")]
    pursuit: bool,
    /// A pursuit of a vessel at a station, or about to reach one: it ends beside that station.
    #[serde(skip_serializing_if = "core::ops::Not::not")]
    beside: bool,
    /// The vessel this flight takes along.
    #[serde(skip_serializing_if = "Option::is_none")]
    towed: Option<EntityId>,
    /// Flown by a tug that keeps the vessel off the ground of a body: its own engines are cold.
    #[serde(skip_serializing_if = "core::ops::Not::not")]
    assisted: bool,
    /// A clearance before a jump: `destination` is the station of the jump, `target` the
    /// point the vessel stops at.
    #[serde(skip_serializing_if = "core::ops::Not::not")]
    clearance: bool,
    /// A braking before a jump: its overdrive, in percent. The engine writes the jump at the end.
    #[serde(skip_serializing_if = "Option::is_none")]
    jump_overdrive_pct: Option<i64>,
    /// The orbit that jump leads to.
    #[serde(skip_serializing_if = "Option::is_none")]
    jump_orbit: Option<OrbitOrder>,
    /// The thrust its pilot commands: `destination` is where the plan left led.
    #[serde(skip_serializing_if = "Option::is_none")]
    manual: Option<Manual>,
    departure_ms: i64,
    /// The whole trip, were the tank large enough.
    trajectory: Trajectory,
    acceleration_mm_s2: i64,
    /// Fuel flow at the highest acceleration, in g/s, and that acceleration.
    fuel_flow_g_s: i64,
    limit_mm_s2: i64,
    fuel: i64,
    /// When the vessel arrives, or runs dry.
    end_ms: i64,
    runs_dry: bool,
}

/// The orbit a jump leads to (specs/noyau/mise-en-orbite.md, section 3.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct OrbitOrder {
    /// Above the mean radius of the body.
    pub altitude_m: i64,
    pub retrograde: bool,
}

impl OrbitOrder {
    /// The fields a jump fact carries for it.
    pub(crate) fn fields(self) -> [(&'static str, i64); 2] {
        [
            ("altitude_m", self.altitude_m),
            ("retrograde", i64::from(self.retrograde)),
        ]
    }
}

/// Where a jump leads, at which overdrive, and to which orbit.
#[derive(Clone, Copy, Debug)]
pub(crate) struct JumpOrder {
    pub(crate) destination: EntityId,
    pub(crate) overdrive_pct: i64,
    pub(crate) orbit: Option<OrbitOrder>,
}

/// The orbit a jump fact names.
pub(crate) fn orbit_of(fact: &DeclaredFact) -> Option<OrbitOrder> {
    Some(OrbitOrder {
        altitude_m: field(fact, "altitude_m").ok()?,
        retrograde: field(fact, "retrograde").is_ok_and(|value| value != 0),
    })
}

/// The mean radius and the gravitational parameter of the body orbited at `place`: a place
/// without dock at the centre of a body whose parameter is known.
fn orbited(place: EntityId, around: &Around) -> Option<(i64, i64)> {
    around.space.orbited(place).filter(|_| {
        around
            .entities
            .docks_of(place)
            .is_none_or(|docks| docks == 0)
    })
}

/// The lowest and the highest altitude of an orbit around a body, in metres
/// (specs/noyau/mise-en-orbite.md, section 4). CHOIX FICTIF provisoire.
fn orbit_altitudes(radius_m: i64) -> (i64, i64) {
    let lowest = (radius_m / 2).max(LOWEST_ORBIT_M);
    (lowest, (radius_m + radius_m / 2).max(lowest))
}

/// The orbit of a vessel around a place: the approach of its circle after a jump, then the
/// circle.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Orbit {
    place: EntityId,
    #[serde(skip_serializing_if = "Option::is_none")]
    approach: Option<Inbound>,
    ring: Ring,
}

impl Orbit {
    /// The insertion after a jump at `start_ms`: from the limit of the control zone on the side of
    /// `from`, on the tangent to the circle in the sense of the orbit
    /// (specs/noyau/mise-en-orbite.md, section 3.3).
    fn after_jump(
        from: EntityId,
        place: EntityId,
        order: OrbitOrder,
        start_ms: i64,
        around: &Around,
    ) -> Result<Self, FlightError> {
        let (body_radius_m, gm) = orbited(place, around).ok_or(FlightError::BadOrbit)?;
        let radius_m = body_radius_m + order.altitude_m;
        let radius = i128::from(radius_m);
        // The side the vessel comes from; any when it left the very same spot.
        let side = emergence(from, place, start_ms, around)?.unwrap_or([1, 0]);
        let away = (side[0].pow(2) + side[1].pow(2)).isqrt().max(1);
        let reach = away.max(radius + radius / 4);
        let side = side.map(|axis| axis * reach / away);
        let along = (reach.pow(2) - radius.pow(2)).isqrt() * if order.retrograde { -1 } else { 1 };
        let touch = [
            radius * side[0] - along * side[1],
            radius * side[1] + along * side[0],
        ]
        .map(|axis| i64::try_from(axis * radius / reach.pow(2)).map_err(|_| FlightError::Overflow));
        let motion = orbital_motion(gm, radius_m)?;
        // It passes the tangent point when the approach should end; the entry is where it ends.
        let ring = Ring {
            start_ms: start_ms
                .checked_add(APPROACH_MS)
                .ok_or(FlightError::Overflow)?,
            x_m: touch[0]?,
            y_m: touch[1]?,
            radius_m,
            mean_motion_ndeg_per_day: if order.retrograde { -motion } else { motion },
        };
        let centre = (place, around.entities.known().get(&place).copied());
        let circle = |time_ms| {
            Ok(around
                .space
                .motion_of(centre, time_ms)?
                .plus(&ring.motion(time_ms)?))
        };
        let to = TripEnd::Moving {
            near: centre,
            motion: &circle,
            manner: Manner::Sharp,
        };
        let approach = Inbound::after_jump((from, place), side, start_ms, to, around)?;
        Ok(Self {
            place,
            ring: ring.entered_at(approach.end_ms())?,
            approach: Some(approach),
        })
    }

    /// The approach under way at `time_ms`, if any.
    fn approaching(&self, time_ms: i64) -> Option<&Inbound> {
        self.approach
            .as_ref()
            .filter(|approach| time_ms < approach.end_ms())
    }

    /// Where the vessel is and how fast, in the frame of its place.
    fn motion(&self, time_ms: i64, around: &Around) -> Result<Motion, SpaceError> {
        let place = (
            self.place,
            around.entities.known().get(&self.place).copied(),
        );
        let centre = around.space.motion_of(place, time_ms)?;
        if let Some(approach) = self.approaching(time_ms) {
            return approach.left_at(time_ms, centre);
        }
        Ok(centre.plus(&self.ring.motion(time_ms)?))
    }

    /// The straight line the vessel takes when it leaves its orbit at `time_ms`.
    fn left_at(&self, time_ms: i64, around: &Around) -> Result<Drift, FlightError> {
        Drift::along(self.place, time_ms, &self.motion(time_ms, around)?)
    }
}

/// Where a vessel emerges from a jump, told from `station`: at the limit of its control zone on
/// the side of `from`, half way when the jump started within it. `None` when the two places coincide.
fn emergence(
    from: EntityId,
    station: EntityId,
    time_ms: i64,
    around: &Around,
) -> Result<Option<[i128; 2]>, FlightError> {
    let place = |id: EntityId| (id, around.entities.known().get(&id).copied());
    let (dx, dy) = around.space.offset(place(station), place(from), time_ms)?;
    let (dx, dy) = (i128::from(dx), i128::from(dy));
    let length = (dx.pow(2) + dy.pow(2)).isqrt();
    if length == 0 {
        return Ok(None);
    }
    let reach = i128::from(CONTROL_RADIUS_M).min(length / 2);
    Ok(Some([dx, dy].map(|axis| reach * axis / length)))
}

/// The approach after an emergence (specs/noyau/saut-et-emergence.md, rule 6): the vessel leaves
/// the point it emerges at as still as the place, and flies to it as any other trip does. The
/// thrust is the one that makes it last `APPROACH_MS`, the last way to a berth apart, whatever the
/// engines: provisional.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Inbound {
    /// The place the jump left.
    from: EntityId,
    start_ms: i64,
    trajectory: Trajectory,
}

impl Inbound {
    fn after_jump(
        (from, station): (EntityId, EntityId),
        side_m: [i128; 2],
        start_ms: i64,
        to: TripEnd<'_>,
        around: &Around,
    ) -> Result<Self, FlightError> {
        let near = (station, around.entities.known().get(&station).copied());
        let emerging = |time_ms| {
            let mut motion = around.space.motion_of(near, time_ms)?;
            for (axis, away) in side_m.iter().enumerate() {
                motion.position_nm[axis] += away * NM_PER_M;
            }
            Ok(motion)
        };
        let from_side = TripEnd::Moving {
            near,
            motion: &emerging,
            manner: Manner::Sharp,
        };
        // The thrust of the straight way between two places at rest, then more: the time goes with
        // its square root.
        let away = (side_m[0].pow(2) + side_m[1].pow(2)).isqrt();
        let longest = i128::from(APPROACH_MS);
        let last_way_ms = match to {
            TripEnd::Place(_) => FINAL_MS,
            _ => 0,
        };
        let mut thrust = 4_000_000_000 * away / longest.pow(2) + 1;
        for _ in 0..APPROACH_TRIES {
            let acceleration = i64::try_from(thrust).map_err(|_| FlightError::Overflow)?;
            let trajectory = around.space.trip(from_side, to, start_ms, acceleration)?;
            let lasted_ms = trajectory.duration_ms - last_way_ms;
            if lasted_ms <= APPROACH_MS {
                return Ok(Self {
                    from,
                    start_ms,
                    trajectory,
                });
            }
            let lasted = i128::from(lasted_ms);
            thrust = thrust * lasted.pow(2) / longest.pow(2) * 101 / 100 + 1;
        }
        Err(FlightError::Space(SpaceError::NotConverged))
    }

    /// The approach of a station; `None` when the jump left the very same spot.
    fn to_station(
        from: EntityId,
        station: EntityId,
        start_ms: i64,
        around: &Around,
    ) -> Option<Self> {
        let side = emergence(from, station, start_ms, around).ok()??;
        let kind = around.entities.known().get(&station).copied();
        let to = TripEnd::Place((station, kind));
        Self::after_jump((from, station), side, start_ms, to, around).ok()
    }

    fn end_ms(&self) -> i64 {
        self.start_ms + self.trajectory.duration_ms
    }

    /// The motion a vessel leaves its approach with, near `place`: the pace of an approach is not
    /// that of its engines, it is left as still as the place.
    fn left_at(&self, time_ms: i64, place: Motion) -> Result<Motion, SpaceError> {
        Ok(Motion {
            position_nm: self.trajectory.motion(time_ms - self.start_ms)?.position_nm,
            ..place
        })
    }

    fn at(&self, time_ms: i64) -> Result<(OrbitalPoint, (i64, i64)), FlightError> {
        Ok(self.trajectory.at(time_ms - self.start_ms)?)
    }
}

/// A vessel without thrust, on a straight line at the speed it had.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
struct Drift {
    /// When its thrust stopped.
    start_ms: i64,
    /// The station its flight left, whose central body it drifts around.
    from: EntityId,
    x_m: i64,
    y_m: i64,
    velocity_x_mm_s: i64,
    velocity_y_mm_s: i64,
}

/// What a vessel that is not moored is doing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
enum Course {
    /// Boxed: a trip is much larger than the other courses.
    Flying(Box<Trip>),
    /// Arrived, until the engine docks it: in the same tick after a flight, at the end of
    /// its approach after a jump. The arrival fact is the cause.
    Approaching {
        station: EntityId,
        cause: String,
        tick: u64,
        #[serde(skip_serializing_if = "Option::is_none")]
        approach: Option<Inbound>,
    },
    /// Near an establishment, without a dock. The cause is the fact that freed a dock for
    /// it, once the engine is to dock it.
    Holding {
        station: EntityId,
        #[serde(skip_serializing_if = "Option::is_none")]
        cause: Option<String>,
    },
    /// In a jump: the fact that started it is the cause of the emergence. `from` is the place
    /// the vessel left, the side it emerges on.
    Jumping {
        destination: EntityId,
        cause: String,
        from: EntityId,
        /// Exact emergence of a new jump; old facts continue at their recorded tick.
        #[serde(skip_serializing_if = "Option::is_none")]
        emerges_ms: Option<i64>,
        /// The orbit it takes when it emerges.
        #[serde(skip_serializing_if = "Option::is_none")]
        orbit: Option<OrbitOrder>,
    },
    /// Around a body without establishment.
    Orbiting(Orbit),
    Adrift(Drift),
    /// Beside a station, held there by its engines without asking for a dock: it has joined a
    /// vessel that waits or arrives there.
    Beside {
        station: EntityId,
    },
    /// With a vessel it has joined, along the drift of that vessel.
    Alongside {
        target: EntityId,
        drift: Drift,
    },
    /// Around the vessel it has joined, under thrust.
    Circling(Box<Circling>),
    /// Along with the flight of a tug.
    Towed {
        tug: EntityId,
    },
}

/// What the checks of a flight fact read outside the component.
pub(crate) struct Around<'a> {
    pub(crate) entities: &'a Entities,
    pub(crate) catalog: &'a Catalog,
    pub(crate) cargo: &'a Cargo,
    pub(crate) space: &'a Space,
    pub(crate) dock_sizes: &'a DockSizes,
    /// Which stations keep a mute vessel out.
    pub(crate) interceptions: &'a crate::interception::Interceptions,
}

/// The tanks and flights of a region.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Flight {
    max_acceleration_mm_s2: Option<i64>,
    /// How long before a braking point the pilot who flies by hand is warned.
    braking_notice_ms: i64,
    /// `None` until the convention of the flight is defined.
    convention: Option<FlightConvention>,
    /// `None` until the convention, hence the unit of the tanks, is defined.
    ledger: Option<Ledger>,
    /// Vessels whose tank was filled at the start.
    filled: BTreeSet<EntityId>,
    #[serde(serialize_with = "as_pairs")]
    destinations: BTreeMap<EntityId, EntityId>,
    /// Vessels that left their berth.
    #[serde(serialize_with = "as_pairs")]
    courses: BTreeMap<EntityId, Course>,
    /// When each vessel entered its current state; 0 for one that never moved.
    #[serde(serialize_with = "as_pairs")]
    since: BTreeMap<EntityId, i64>,
    /// The jump reserve of each vessel that jumped: when its last jump started, and what
    /// was left of it then, in metres. A vessel absent has a full reserve.
    #[serde(
        serialize_with = "as_pairs",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    jump_reserves: BTreeMap<EntityId, (i64, i64)>,
    /// Index: the tick at which the engine writes the next fact of a vessel.
    #[serde(skip)]
    due: BTreeSet<(u64, EntityId)>,
    /// Whether the world defines the fact of an avoided ground: an older world has no such watch.
    #[serde(skip_serializing_if = "core::ops::Not::not")]
    watches_ground: bool,
    /// Index: the vessels nobody steers, and when the engine keeps each off the ground.
    #[serde(skip)]
    grounds: BTreeMap<EntityId, Ground>,
}

/// Where a vessel is moored: the station, and its dock when numbered.
pub(crate) type Berth = (EntityId, Option<u32>);

/// Whether the class of a vessel can occupy a dock; a vessel of unknown class can.
fn dockable(vessel: EntityId, around: &Around) -> bool {
    around
        .cargo
        .class_of(vessel)
        .and_then(|class| around.catalog.vessel_class(class))
        .is_none_or(|class| class.dockable)
}

fn vessel_hull(vessel: EntityId, around: &Around) -> Option<[u64; 2]> {
    around
        .cargo
        .class_of(vessel)
        .and_then(|class| around.catalog.vessel_class(class))
        .map(|class| class.plan.hull)
}

/// The hull each dock of a station takes, by dock number from 1, read once from its plan.
/// `None` for a plan which cannot be read: no vessel docks there.
pub(crate) type DockSizes = BTreeMap<EntityId, Option<Vec<[u64; 2]>>>;

/// Keeps the dock sizes a plan declares, if it declares any.
pub(crate) fn read_dock_sizes(
    sizes: &mut DockSizes,
    place: EntityId,
    layout: Option<&serde_json::Value>,
) {
    let Some(layout) = layout else {
        sizes.insert(place, None);
        return;
    };
    if let Some(docks) = layout["dock_footprints"].as_array() {
        let docks = docks
            .iter()
            .map(|size| Some([size[0].as_u64()?, size[1].as_u64()?]))
            .collect();
        sizes.insert(place, docks);
    }
}

fn size_fits(hull: [u64; 2], capacity: [u64; 2]) -> bool {
    hull[0] <= capacity[0] && hull[1] <= capacity[1]
}

fn best_compatible_dock(
    hull: [u64; 2],
    capacities: &[[u64; 2]],
    free: impl Iterator<Item = u32>,
) -> Option<u32> {
    free.filter(|dock| {
        capacities
            .get((*dock - 1) as usize)
            .is_some_and(|capacity| size_fits(hull, *capacity))
    })
    .min_by_key(|dock| {
        let size = capacities[(*dock - 1) as usize];
        (size[0].saturating_mul(size[1]), *dock)
    })
}

fn footprint_fits(vessel: EntityId, station: EntityId, dock: u32, around: &Around) -> bool {
    let Some(hull) = vessel_hull(vessel, around) else {
        return true;
    };
    match around.dock_sizes.get(&station) {
        None => true,
        Some(Some(capacities)) => capacities
            .get((dock - 1) as usize)
            .is_some_and(|capacity| size_fits(hull, *capacity)),
        Some(None) => false,
    }
}

/// The free dock of `station` a vessel of this hull is delivered at, the one `leaving` holds
/// counted as free.
pub(crate) fn delivery_dock(
    hull: [u64; 2],
    station: EntityId,
    leaving: Option<EntityId>,
    around: &Around,
) -> Option<u32> {
    let left = leaving
        .filter(|vessel| around.entities.moored_at(*vessel) == Some(station))
        .and_then(|vessel| around.entities.dock_of(vessel));
    let Some(count) = around.entities.docks_of(station) else {
        return left.or_else(|| around.entities.free_dock(station));
    };
    let mut free = (1..=count).filter(|dock| {
        left == Some(*dock)
            || around
                .entities
                .check_dock(station, Some(*dock), true)
                .is_ok()
    });
    match around.dock_sizes.get(&station) {
        Some(None) => None,
        None => free.next(),
        Some(Some(capacities)) => best_compatible_dock(hull, capacities, free),
    }
}

fn free_compatible_dock(vessel: EntityId, station: EntityId, around: &Around) -> Option<u32> {
    let Some(count) = around.entities.docks_of(station) else {
        return around
            .entities
            .free_dock(station)
            .filter(|dock| footprint_fits(vessel, station, *dock, around));
    };
    let free = (1..=count).filter(|dock| {
        around
            .entities
            .check_dock(station, Some(*dock), true)
            .is_ok()
    });
    match around.dock_sizes.get(&station) {
        Some(None) => None,
        None => free.min(),
        Some(Some(capacities)) => best_compatible_dock(
            vessel_hull(vessel, around).unwrap_or([0, 0]),
            capacities,
            free,
        ),
    }
}

#[cfg(test)]
mod dock_capacity_tests {
    use super::best_compatible_dock;

    #[test]
    fn a_large_vessel_skips_small_free_docks_and_uses_the_tightest_fit() {
        let capacities = [[18, 9], [180, 54], [120, 36], [120, 36]];
        assert_eq!(
            best_compatible_dock([120, 36], &capacities, [1, 2, 3, 4].into_iter()),
            Some(3)
        );
        assert_eq!(
            best_compatible_dock([120, 36], &capacities, [1].into_iter()),
            None
        );
    }
}

fn field(fact: &DeclaredFact, name: &str) -> Result<i64, FlightError> {
    fact.fields
        .get(name)
        .copied()
        .ok_or(FlightError::MissingField)
}

/// The entity an integer field names; none for a negative number.
fn entity(value: i64) -> Option<EntityId> {
    u64::try_from(value).ok().map(EntityId)
}

fn integer(id: EntityId) -> i64 {
    // An identifier read from a fact field fits.
    i64::try_from(id.0).unwrap_or(i64::MAX)
}

fn declared<'a>(name: &str, fields: impl IntoIterator<Item = (&'a str, i64)>) -> DeclaredFact {
    DeclaredFact {
        fact: TypeRef {
            name: name.into(),
            version: VERSION,
        },
        fields: fields
            .into_iter()
            .map(|(name, value)| (String::from(name), value))
            .collect(),
    }
}

impl Flight {
    /// The filling of a tank at the start of the world, to submit as a source fact.
    pub fn tank_filling(vessel: i64, quantity: i64) -> FactPayload {
        let fields = [("vessel_id", vessel), ("quantity", quantity)];
        FactPayload::Declared(declared(TANK_FILLED, fields))
    }

    /// A vessel of the zero state of a world that holds near `station` from the start, for no
    /// free dock or for a class that cannot dock (`specs/noyau/genese-du-monde-de-depart.md`,
    /// section 3; `docs/decisions/2026-12-03-attente-et-docks.md`).
    pub fn holding(vessel: i64, station: i64, dockable: bool) -> FactPayload {
        let reason = if dockable {
            NO_FREE_DOCK
        } else {
            CLASS_NOT_DOCKABLE
        };
        let fields = [
            ("vessel_id", vessel),
            ("station", station),
            ("reason", reason),
        ];
        FactPayload::Declared(declared(HOLDING_STARTED, fields))
    }

    /// Whether `payload` is an object of a zero state the flight component takes: a tank
    /// filled at the start, or a vessel holding near a station.
    pub fn is_zero_state_object(payload: &FactPayload) -> bool {
        match payload {
            FactPayload::Declared(fact) => {
                Self::is_tank_filling(&fact.fact) || Self::holding_of(payload).is_some()
            }
            _ => false,
        }
    }

    /// The vessel and the station of a holding, if `payload` is one.
    pub(crate) fn holding_of(payload: &FactPayload) -> Option<(EntityId, Option<EntityId>)> {
        let FactPayload::Declared(fact) = payload else {
            return None;
        };
        if fact.fact.name != HOLDING_STARTED || fact.fact.version != VERSION {
            return None;
        }
        let vessel = fact.fields.get("vessel_id").copied().and_then(entity)?;
        Some((vessel, fact.fields.get("station").copied().and_then(entity)))
    }

    /// The fact types of the component, which a world with flights must define.
    pub fn fact_types() -> [TypeRef; 23] {
        [
            TANK_FILLED,
            REFUEL_COMPLETED,
            DESTINATION_PROGRAMMED,
            FLIGHT_ARRIVED,
            FLIGHT_EXHAUSTED,
            DOCKING_COMPLETED,
            ENGINE_CUT,
            RENDEZVOUS_PROGRAMMED,
            RENDEZVOUS_COMPLETED,
            RESUMPTION_PROGRAMMED,
            FUEL_TRANSFERRED,
            TOW_PROGRAMMED,
            HOLDING_STARTED,
            JUMP_STARTED,
            JUMP_EMERGED,
            CLEARANCE_PROGRAMMED,
            CLEARANCE_COMPLETED,
            JUMP_PROGRAMMED,
            CIRCLING_PROGRAMMED,
            THRUST_CHANGED,
            BRAKING_ALARM,
            BRAKING_MISSED,
            GROUND_AVOIDED,
        ]
        .map(|name| TypeRef {
            name: name.into(),
            version: if name == DOCKING_COMPLETED {
                DOCKING_VERSION
            } else {
                VERSION
            },
        })
    }

    pub(crate) fn is_flight_name(name: &str) -> bool {
        Self::fact_types().iter().any(|t| t.name == name)
    }

    pub(crate) fn is_flight_type(fact: &TypeRef) -> bool {
        Self::fact_types().iter().any(|t| t.name == fact.name)
    }

    /// A fact only the component writes: it cannot be injected.
    pub(crate) fn is_component_type(fact: &TypeRef) -> bool {
        [
            FLIGHT_ARRIVED,
            FLIGHT_EXHAUSTED,
            DOCKING_COMPLETED,
            RENDEZVOUS_COMPLETED,
            HOLDING_STARTED,
            JUMP_EMERGED,
            CLEARANCE_COMPLETED,
            BRAKING_ALARM,
            BRAKING_MISSED,
            GROUND_AVOIDED,
        ]
        .contains(&fact.name.as_str())
    }

    /// The docking the engine writes now, which names its dock.
    pub(crate) fn is_current_docking(fact: &TypeRef) -> bool {
        fact.name == DOCKING_COMPLETED && fact.version == DOCKING_VERSION
    }

    /// The only flight fact a genesis admits.
    pub(crate) fn is_tank_filling(fact: &TypeRef) -> bool {
        fact.name == TANK_FILLED && fact.version == VERSION
    }

    /// A world without flight limit nor fuel unit holds nothing to hash: its snapshot does
    /// not change (FL-I8).
    pub(crate) fn is_unused(&self) -> bool {
        self.max_acceleration_mm_s2.is_none() && self.convention.is_none()
    }

    /// Whether a flight convention not yet recorded is accepted: its unit and its reasons, with
    /// their direction, are defined. A property it names and the catalogue lacks is refused
    /// where a vessel is read.
    pub(crate) fn check_convention(
        &self,
        payload: &FactPayload,
        catalog: &Catalog,
        credit: &Credit,
    ) -> Result<(), FlightError> {
        let FactPayload::FlightConventionDefined {
            unit,
            initial_reason,
            refuel_reason,
            burn_reason,
            ..
        } = payload
        else {
            return Ok(());
        };
        if self.convention.is_some() {
            return Err(FlightError::ConventionExists);
        }
        if !credit.has_unit(unit) {
            return Err(FlightError::UnitUndefined);
        }
        let reasons = [
            (initial_reason, LedgerDirection::Creation),
            (refuel_reason, LedgerDirection::Creation),
            (burn_reason, LedgerDirection::Destruction),
        ];
        if reasons
            .iter()
            .any(|(reason, direction)| catalog.ledger_direction(reason) != Some(*direction))
        {
            return Err(FlightError::UnknownReason);
        }
        Ok(())
    }

    /// The identifiers the component reads, once the convention is defined.
    fn names(&self) -> Result<&FlightConvention, FlightError> {
        self.convention.as_ref().ok_or(FlightError::UnitUndefined)
    }

    /// The property that bounds the tanks, once the convention is defined.
    pub(crate) fn tank_capacity_property(&self) -> Option<&str> {
        self.convention.as_ref().map(|c| c.tank_capacity.as_str())
    }

    /// Whether a flight limit not yet recorded is accepted.
    pub(crate) fn check_definition(&self, payload: &FactPayload) -> Result<(), FlightError> {
        let FactPayload::FlightLimitDefined {
            max_acceleration,
            braking_notice_ms,
            ..
        } = payload
        else {
            return Ok(());
        };
        if self.max_acceleration_mm_s2.is_some() {
            return Err(FlightError::LimitExists);
        }
        if *max_acceleration <= 0 || *braking_notice_ms < 0 {
            return Err(FlightError::BadLimit);
        }
        Ok(())
    }

    /// Whether a source fact of the flight, recorded at `tick`, is accepted; `ordered` when a
    /// character gave the order.
    pub(crate) fn check(
        &self,
        fact: &DeclaredFact,
        around: &Around,
        tick: u64,
        ordered: bool,
    ) -> Result<(), FlightError> {
        if Self::is_current_docking(&fact.fact) {
            return self.check_docking(fact, around);
        }
        if fact.fact.version != VERSION {
            return Ok(());
        }
        match fact.fact.name.as_str() {
            TANK_FILLED => self.check_filling(fact, around),
            REFUEL_COMPLETED => self.check_refuel(fact, around),
            DESTINATION_PROGRAMMED => self.plan(fact, around, tick, "").map(drop),
            ENGINE_CUT => self.cut(fact, around, tick, ordered).map(drop),
            RENDEZVOUS_PROGRAMMED => self.plan_rendezvous(fact, around, tick, "").map(drop),
            RESUMPTION_PROGRAMMED => self.plan_resumption(fact, around, tick, "").map(drop),
            FUEL_TRANSFERRED => self.check_transfer(fact, around).map(drop),
            CIRCLING_PROGRAMMED => self.plan_circling(fact, around, tick, "").map(drop),
            TOW_PROGRAMMED => self.plan_tow(fact, around, tick, "").map(drop),
            CLEARANCE_PROGRAMMED => self.plan_clearance(fact, around, tick, "").map(drop),
            JUMP_PROGRAMMED => self.plan_braking(fact, around, tick, "").map(drop),
            THRUST_CHANGED => self.plan_thrust(fact, around, tick, "").map(drop),
            JUMP_STARTED => {
                let vessel = Self::vessel(field(fact, "vessel_id")?, around)?;
                let destination = entity(field(fact, "destination")?)
                    .ok_or(FlightError::Space(SpaceError::UnknownPlace))?;
                let order = JumpOrder {
                    destination,
                    overdrive_pct: field(fact, "overdrive_pct").unwrap_or(DEFAULT_OVERDRIVE_PCT),
                    orbit: orbit_of(fact),
                };
                let at_ms = field(fact, "event_ms").unwrap_or(time_of(tick)?);
                let (emerges_at, _) = self.plan_jump_at_ms(vessel, order, around, at_ms)?;
                if u64::try_from(field(fact, "emerges_at")?) != Ok(emerges_at) {
                    return Err(FlightError::Overflow);
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// The tick a vessel emerges at, when it jumps at `tick` as `order` says, and the length of the jump in metres (specs/noyau/saut-et-emergence.md,
    /// rules 1, 3 and 4). A vessel in flight cuts its thrust to jump.
    pub(crate) fn plan_jump(
        &self,
        vessel: EntityId,
        order: JumpOrder,
        around: &Around,
        tick: u64,
    ) -> Result<(u64, i64), FlightError> {
        self.plan_jump_at_ms(vessel, order, around, time_of(tick)?)
    }

    fn plan_jump_at_ms(
        &self,
        vessel: EntityId,
        order: JumpOrder,
        around: &Around,
        time_ms: i64,
    ) -> Result<(u64, i64), FlightError> {
        let (_, drift) = self.launched_at_ms(vessel, around, time_ms)?;
        self.jump_from(vessel, drift, order, around, time_ms)
    }

    /// The fuel a vessel out of any berth has burned in its flight at `tick`, and the drift it
    /// jumps or brakes from. A tug keeps what it tows: it does neither.
    fn launched(
        &self,
        vessel: EntityId,
        around: &Around,
        tick: u64,
    ) -> Result<(i64, Drift), FlightError> {
        self.launched_at_ms(vessel, around, time_of(tick)?)
    }

    fn launched_at_ms(
        &self,
        vessel: EntityId,
        around: &Around,
        time_ms: i64,
    ) -> Result<(i64, Drift), FlightError> {
        match self.courses.get(&vessel) {
            Some(Course::Adrift(drift)) => Ok((0, *drift)),
            Some(Course::Orbiting(orbit)) => Ok((0, orbit.left_at(time_ms, around)?)),
            Some(Course::Beside { .. }) => self.if_cut_at_ms(vessel, time_ms, around),
            Some(Course::Flying(trip)) if trip.towed.is_none() => match trip.target {
                Some(end) if trip.clearance && time_ms >= trip.end_ms => {
                    Ok((trip.burned(trip.end_ms)?, end))
                }
                _ => self.if_cut_at_ms(vessel, time_ms, around),
            },
            Some(Course::Circling(_)) => self.if_cut_at_ms(vessel, time_ms, around),
            Some(Course::Holding { .. }) => Err(FlightError::TooClose),
            None if around.entities.moored_at(vessel).is_some() => Err(FlightError::TooClose),
            _ => Err(FlightError::NotAdrift),
        }
    }

    /// Why `vessel` cannot jump at `tick`, whatever its destination: too near the place it left, or
    /// too fast (rules 1 and 2).
    pub(crate) fn jump_hold(
        &self,
        vessel: EntityId,
        around: &Around,
        tick: u64,
    ) -> Result<(), FlightError> {
        let (_, drift) = self.launched(vessel, around, tick)?;
        self.clear_and_slow(vessel, drift, around, time_of(tick)?)
    }

    /// What stands between `vessel` and `destination` at `tick` (rule 1).
    pub(crate) fn obstacle(
        &self,
        vessel: EntityId,
        destination: EntityId,
        around: &Around,
        tick: u64,
    ) -> Result<Option<Obstacle>, FlightError> {
        let time_ms = time_of(tick)?;
        let place = |id: EntityId| (id, around.entities.known().get(&id).copied());
        let (frame, position_nm) = match self.origin(vessel, around) {
            Some(station) => {
                let motion = around.space.motion_of(place(station), time_ms)?;
                (station, motion.position_nm)
            }
            None => {
                let drift = self.leaving(vessel, around, tick)?;
                (drift.from, drift.motion(time_ms)?.position_nm)
            }
        };
        let own_m = position_nm.map(|nm| nm / NM_PER_M);
        Ok(around
            .space
            .obstacle((place(frame), own_m), place(destination), time_ms)?)
    }

    /// The drift of a vessel out of any berth: the one it follows, or would without its thrust.
    fn leaving(&self, vessel: EntityId, around: &Around, tick: u64) -> Result<Drift, FlightError> {
        match self.drifting(vessel, around, time_of(tick)?)? {
            Some(drift) => Ok(drift),
            None => self.launched(vessel, around, tick).map(|(_, drift)| drift),
        }
    }

    /// The length of the jump of `vessel` to `destination` at `tick`, in metres (rule 3).
    pub(crate) fn jump_length(
        &self,
        vessel: EntityId,
        destination: EntityId,
        around: &Around,
        tick: u64,
    ) -> Result<i64, FlightError> {
        let from = self.leaving(vessel, around, tick)?.from;
        if from == destination {
            return Err(FlightError::NotMoored);
        }
        let place = |id: EntityId| (id, around.entities.known().get(&id).copied());
        Ok(around
            .space
            .distance(place(from), place(destination), time_of(tick)?)?)
    }

    /// Whether `vessel` on `drift` is far enough from the place it left, and slow enough relative
    /// to it.
    fn clear_and_slow(
        &self,
        vessel: EntityId,
        drift: Drift,
        around: &Around,
        time_ms: i64,
    ) -> Result<(), FlightError> {
        // The frame of departure: the place as it moved when the vessel left it, carried on
        // in a straight line (rule 1).
        let left = (
            drift.from,
            around.entities.known().get(&drift.from).copied(),
        );
        let frame = around.space.motion_of(left, drift.start_ms)?;
        let own = drift.motion(time_ms)?;
        let elapsed = i128::from(time_ms - drift.start_ms);
        let (mut distance2, mut speed2) = (0i128, 0i128);
        for axis in 0..2 {
            // µm/s times ms is a nanometre.
            let station_nm =
                frame.position_nm[axis] + i128::from(frame.velocity_um_s[axis]) * elapsed;
            let metres = (own.position_nm[axis] - station_nm) / 1_000_000_000;
            let mm_s = i128::from(own.velocity_um_s[axis] - frame.velocity_um_s[axis]) / 1_000;
            distance2 += metres * metres;
            speed2 += mm_s * mm_s;
        }
        if distance2 < i128::from(STATION_KEEP_OFF_M).pow(2) {
            return Err(FlightError::TooClose);
        }
        // The speed of an orbit is that of the body it goes around: nothing to brake.
        let orbiting = matches!(self.courses.get(&vessel), Some(Course::Orbiting(_)));
        if !orbiting && speed2 > i128::from(JUMP_ENTRY_SPEED_MM_S).pow(2) {
            return Err(FlightError::TooFast);
        }
        Ok(())
    }

    /// The jump of `vessel` from `drift` at `time_ms`: far enough from the place it left, slow
    /// enough relative to it, with reserve enough for its length times its overdrive. The
    /// duration is the distance at the speed of a jump times the overdrive.
    fn jump_from(
        &self,
        vessel: EntityId,
        drift: Drift,
        JumpOrder {
            destination,
            overdrive_pct,
            orbit,
        }: JumpOrder,
        around: &Around,
        time_ms: i64,
    ) -> Result<(u64, i64), FlightError> {
        if !JUMP_OVERDRIVES_PCT.contains(&overdrive_pct) {
            return Err(FlightError::UnknownOverdrive);
        }
        match (orbited(destination, around), orbit) {
            (None, None) => {}
            (Some((radius_m, _)), Some(orbit)) => {
                let (lowest, highest) = orbit_altitudes(radius_m);
                if !(lowest..=highest).contains(&orbit.altitude_m) {
                    return Err(FlightError::BadOrbit);
                }
            }
            _ => return Err(FlightError::BadOrbit),
        }
        let origin = drift.from;
        if origin == destination {
            return Err(FlightError::NotMoored);
        }
        let place = |id: EntityId| (id, around.entities.known().get(&id).copied());
        self.clear_and_slow(vessel, drift, around, time_ms)?;
        let distance_m = around
            .space
            .distance(place(origin), place(destination), time_ms)?;
        if i128::from(self.jump_reserve(vessel, time_ms)) < jump_cost(distance_m, overdrive_pct) {
            return Err(FlightError::ReserveTooLow);
        }
        let duration_ms = jump_duration_ms(distance_m, overdrive_pct);
        let emergence_ms = i128::from(time_ms)
            .checked_add(duration_ms)
            .and_then(|ms| i64::try_from(ms).ok())
            .ok_or(FlightError::Overflow)?;
        let emerges_at = u64::try_from(
            (i128::from(emergence_ms) + i128::from(TICK_MS) - 1) / i128::from(TICK_MS),
        )
        .map_err(|_| FlightError::Overflow)?;
        if let Some(side) = emergence(origin, destination, emergence_ms, around)?
            && around
                .space
                .emergence_below_surface(place(destination), side, emergence_ms)?
        {
            return Err(FlightError::UnsafeEmergence);
        }
        Ok((emerges_at, distance_m))
    }

    /// Whether a docking respects the docks (AD-T03, AD-T06): one that the engine did not
    /// write is judged like the engine's, before it is refused for its emitter.
    fn check_docking(&self, fact: &DeclaredFact, around: &Around) -> Result<(), FlightError> {
        let vessel = Self::vessel(field(fact, "vessel_id")?, around)?;
        let station = entity(field(fact, "station")?)
            .filter(|id| around.entities.known().get(id) == Some(&EntityKind::Place))
            .ok_or(FlightError::Space(SpaceError::UnknownPlace))?;
        let dock = u32::try_from(field(fact, "dock")?).map_err(|_| DockError::UnknownDock);
        around
            .entities
            .check_dock(
                station,
                Some(dock.map_err(FlightError::Dock)?),
                dockable(vessel, around),
            )
            .map_err(FlightError::Dock)?;
        if !footprint_fits(vessel, station, dock.map_err(FlightError::Dock)?, around) {
            return Err(FlightError::Dock(DockError::FootprintTooLarge));
        }
        Ok(())
    }

    /// The station a vessel leaves: its berth, or the establishment it holds near (AD-T04).
    pub(crate) fn origin(&self, vessel: EntityId, around: &Around) -> Option<EntityId> {
        match self.courses.get(&vessel) {
            None => around.entities.moored_at(vessel),
            Some(Course::Holding { station, .. }) => Some(*station),
            Some(_) => None,
        }
    }

    /// Where a flight under way arrives, and at which tick. A clearance only leads to a jump, and
    /// a vessel flown by hand arrives nowhere until the engine takes it back.
    pub(crate) fn arrival(&self, vessel: EntityId) -> Option<(EntityId, u64)> {
        match self.courses.get(&vessel) {
            Some(Course::Flying(trip))
                if !trip.clearance && trip.target.is_none() && trip.manual.is_none() =>
            {
                Some((
                    trip.destination,
                    u64::try_from(trip.end_ms.div_euclid(TICK_MS)).ok()?,
                ))
            }
            _ => None,
        }
    }

    /// How many free docks of `station` take the hull of `vessel`.
    pub(crate) fn free_compatible_docks(
        &self,
        vessel: EntityId,
        station: EntityId,
        around: &Around,
    ) -> usize {
        let Some(count) = around.entities.docks_of(station) else {
            return usize::from(free_compatible_dock(vessel, station, around).is_some());
        };
        (1..=count)
            .filter(|dock| {
                around
                    .entities
                    .check_dock(station, Some(*dock), true)
                    .is_ok()
                    && footprint_fits(vessel, station, *dock, around)
            })
            .count()
    }

    /// Whether `station` has a dock, free or not, that can ever take `vessel`.
    pub(crate) fn has_dock_for(
        &self,
        vessel: EntityId,
        station: EntityId,
        around: &Around,
    ) -> bool {
        dockable(vessel, around)
            && around.entities.docks_of(station).is_none_or(|count| {
                (1..=count).any(|dock| footprint_fits(vessel, station, dock, around))
            })
    }

    /// A dock frees at `station`: the dockable vessel holding there longest, the smallest
    /// identifier first, is to dock at the same tick (AD-T05). A vessel parked there since the
    /// zero state never came to dock: it asks for none.
    fn call_holder(
        &mut self,
        station: EntityId,
        freed_dock: Option<u32>,
        cause: &str,
        tick: u64,
        around: &Around,
    ) {
        let longest = self
            .courses
            .iter()
            .filter(|(vessel, course)| {
                matches!(course, Course::Holding { station: near, cause: None } if *near == station)
                    && dockable(**vessel, around)
                    && !around.interceptions.turns_away(**vessel, station)
                    && (freed_dock
                        .is_some_and(|dock| footprint_fits(**vessel, station, dock, around))
                        || free_compatible_dock(**vessel, station, around).is_some())
            })
            .filter_map(|(vessel, _)| Some((*self.since.get(vessel)?, *vessel)))
            .filter(|(since_ms, _)| *since_ms > 0)
            .min();
        if let Some((_, vessel)) = longest {
            self.courses.insert(
                vessel,
                Course::Holding {
                    station,
                    cause: Some(cause.to_string()),
                },
            );
            self.due.insert((tick, vessel));
        }
    }

    /// What may have kept a holding vessel out has changed: it asks for a dock again, if one is
    /// free.
    fn ask_again(&mut self, vessel: EntityId, cause: &str, tick: u64, around: &Around) {
        if let Some(Course::Holding {
            station,
            cause: waiting @ None,
        }) = self.courses.get_mut(&vessel)
            && dockable(vessel, around)
            && free_compatible_dock(vessel, *station, around).is_some()
        {
            *waiting = Some(cause.to_string());
            self.due.insert((tick, vessel));
        }
    }

    fn vessel(value: i64, around: &Around) -> Result<EntityId, FlightError> {
        entity(value)
            .filter(|id| around.entities.known().get(id) == Some(&EntityKind::Vessel))
            .ok_or(FlightError::UnknownVessel)
    }

    /// The vessel, the unit and the reason of a fact that puts fuel in a tank.
    fn filled_vessel(
        &self,
        fact: &DeclaredFact,
        around: &Around,
        reason: &str,
    ) -> Result<EntityId, FlightError> {
        let vessel = Self::vessel(field(fact, "vessel_id")?, around)?;
        if self.ledger.is_none() {
            return Err(FlightError::UnitUndefined);
        }
        if around.catalog.ledger_direction(reason) != Some(LedgerDirection::Creation) {
            return Err(FlightError::UnknownReason);
        }
        Ok(vessel)
    }

    fn check_filling(&self, fact: &DeclaredFact, around: &Around) -> Result<(), FlightError> {
        let vessel = self.filled_vessel(fact, around, &self.names()?.initial_reason)?;
        if self.filled.contains(&vessel) {
            return Err(FlightError::TankExists);
        }
        let quantity = field(fact, "quantity")?;
        self.check_room(vessel, quantity, 0, around)
    }

    fn check_refuel(&self, fact: &DeclaredFact, around: &Around) -> Result<(), FlightError> {
        let vessel = self.filled_vessel(fact, around, &self.names()?.refuel_reason)?;
        let berth = around.entities.moored_at(vessel);
        if berth.is_none() || berth != entity(field(fact, "station")?) {
            return Err(FlightError::NotMooredHere);
        }
        let quantity = field(fact, "quantity")?;
        self.check_room(vessel, quantity, 1, around)
    }

    /// Whether a tank can receive `quantity`, at least `least`.
    fn check_room(
        &self,
        vessel: EntityId,
        quantity: i64,
        least: i64,
        around: &Around,
    ) -> Result<(), FlightError> {
        let names = self.names()?;
        let capacity = around.cargo.vessel_property(vessel, &names.tank_capacity)?;
        if quantity < least || quantity > capacity - self.tank(vessel) {
            return Err(FlightError::BadQuantity);
        }
        // The sum of all tanks stays an integer a tank can hold.
        let total = self
            .ledger
            .as_ref()
            .and_then(|ledger| ledger.total(&names.unit).ok())
            .unwrap_or(0)
            .checked_add(u128::from(quantity.unsigned_abs()));
        match total {
            Some(total) if total <= u128::from(i64::MAX.unsigned_abs()) => Ok(()),
            _ => Err(FlightError::Overflow),
        }
    }

    /// The limit of the flight (section 3.4).
    fn flight_limit(&self) -> Result<i64, FlightError> {
        self.max_acceleration_mm_s2
            .ok_or(FlightError::LimitUndefined)
    }

    /// The highest acceleration `vessel` can be programmed at, its acceleration cap: the lowest
    /// of the flight limit and of the value its parts declare; the limit when none declares one
    /// (specs/noyau/propulsion-longue-portee.md, PL-I1).
    pub(crate) fn acceleration_cap(
        &self,
        vessel: EntityId,
        cargo: &Cargo,
    ) -> Result<i64, FlightError> {
        let limit = self.flight_limit()?;
        let Some(property) = self.names()?.acceleration_cap.as_deref() else {
            return Ok(limit);
        };
        match cargo.vessel_property(vessel, property) {
            Ok(cap) => Ok(cap.min(limit)),
            Err(CargoError::PropertyAbsent) => Ok(limit),
            Err(error) => Err(error.into()),
        }
    }

    /// What the tank of a vessel can still receive.
    pub(crate) fn room(&self, vessel: EntityId, around: &Around) -> Result<i64, FlightError> {
        let capacity = around
            .cargo
            .vessel_property(vessel, &self.names()?.tank_capacity)?;
        Ok(capacity - self.tank(vessel))
    }

    /// The fact that fills the tank of `vessel` at the station it is moored at, when the tank
    /// has room and the world lets it be filled there.
    pub(crate) fn refuelling(
        &self,
        vessel: EntityId,
        station: EntityId,
        around: &Around,
    ) -> Option<DeclaredFact> {
        let quantity = self.room(vessel, around).ok()?;
        let fact = DeclaredFact {
            fact: TypeRef {
                name: REFUEL_COMPLETED.into(),
                version: VERSION,
            },
            fields: [
                ("vessel_id".into(), vessel.0 as i64),
                ("station".into(), station.0 as i64),
                ("quantity".into(), quantity),
            ]
            .into_iter()
            .collect(),
        };
        self.check_refuel(&fact, around).ok().map(|()| fact)
    }

    /// The fuel `vessel` leaves `origin` with: a full tank, unless it holds there and cannot
    /// refuel.
    fn departure_tank(&self, vessel: EntityId, origin: EntityId, around: &Around) -> Option<i64> {
        let holds = matches!(
            self.courses.get(&vessel),
            Some(Course::Holding { station, .. }) if *station == origin
        );
        if holds {
            return Some(self.tank(vessel));
        }
        around
            .cargo
            .vessel_property(vessel, &self.names().ok()?.tank_capacity)
            .ok()
    }

    /// How a vessel of the world goes from a station to another: it flies when its tank lasts,
    /// otherwise it clears the station and jumps, under the rules of the players
    /// (specs/noyau/saut-et-emergence.md, rule 8). `None` when it can do neither.
    pub(crate) fn passage(
        &self,
        vessel: EntityId,
        leg: [EntityId; 2],
        tick: u64,
        around: &Around,
        legs: &mut Legs,
    ) -> Option<Passage> {
        self.lasting_flight(vessel, leg, tick, around, legs)
            .map(|(acceleration, duration_ms)| Passage {
                acceleration,
                duration_ms,
                jumps: false,
            })
            .or_else(|| self.jump_passage(vessel, leg, tick, around))
    }

    /// The clearance, the jump at overdrive 1 and the approach between two stations.
    fn jump_passage(
        &self,
        vessel: EntityId,
        [origin, destination]: [EntityId; 2],
        tick: u64,
        around: &Around,
    ) -> Option<Passage> {
        let place = |id: EntityId| (id, around.entities.known().get(&id).copied());
        let departure_ms = time_of(tick).ok()?;
        let reach = i128::from(CLEARANCE_M + CLEARANCE_MARGIN_M);
        let cap = self.acceleration_cap(vessel, around.cargo).ok()?;
        let acceleration = clearance_acceleration(reach, cap);
        // Accelerating then braking over `reach` takes 2 * sqrt(reach / a), rounded up.
        let clearance_ms =
            i64::try_from((4_000_000_000 * reach / i128::from(acceleration)).isqrt() + 1).ok()?;
        let burn = self.burn(vessel, acceleration, around).ok()?;
        if burn.exceeds(clearance_ms, self.departure_tank(vessel, origin, around)?) {
            return None;
        }
        let length_m = around
            .space
            .distance(place(origin), place(destination), departure_ms)
            .ok()?;
        let reserve = self.jump_reserve(vessel, departure_ms.checked_add(clearance_ms)?);
        if i128::from(reserve) < jump_cost(length_m, DEFAULT_OVERDRIVE_PCT) {
            return None;
        }
        let jump_ms = i64::try_from(jump_duration_ms(length_m, DEFAULT_OVERDRIVE_PCT)).ok()?;
        Some(Passage {
            acceleration,
            duration_ms: clearance_ms
                .checked_add(jump_ms)?
                .checked_add(APPROACH_MS)?,
            jumps: true,
        })
    }

    /// The acceleration at which `vessel` flies between two stations, on a full tank unless it
    /// leaves from where it holds and cannot refuel, its cap
    /// halved until the tank lasts up to the arrival, and the duration of that flight in
    /// milliseconds. `None` when no acceleration lasts.
    pub(crate) fn lasting_flight(
        &self,
        vessel: EntityId,
        [origin, destination]: [EntityId; 2],
        tick: u64,
        around: &Around,
        legs: &mut Legs,
    ) -> Option<(i64, i64)> {
        let place = |id: EntityId| (id, around.entities.known().get(&id).copied());
        let tank = self.departure_tank(vessel, origin, around)?;
        let departure_ms = time_of(tick).ok()?;
        let mut acceleration = self.acceleration_cap(vessel, around.cargo).ok()?;
        while acceleration > 0 {
            let burn = self.burn(vessel, acceleration, around).ok()?;
            let (duration_ms, thrust_ms) = (*legs
                .entry((origin, destination, acceleration))
                .or_insert_with(|| {
                    let (from, to) = (
                        TripEnd::Place(place(origin)),
                        TripEnd::Place(place(destination)),
                    );
                    let trip = around
                        .space
                        .trip(from, to, departure_ms, acceleration)
                        .ok()?;
                    let duration_ms = trip.duration_ms;
                    Some((duration_ms, trip.thrust_ms(duration_ms, acceleration)))
                }))?;
            if !burn.exceeds(thrust_ms, tank) {
                return Some((acceleration, duration_ms));
            }
            acceleration /= 2;
        }
        None
    }

    /// What a programming fact does: the flight it starts, none for a vessel without fuel,
    /// which only keeps its destination.
    fn plan(
        &self,
        fact: &DeclaredFact,
        around: &Around,
        tick: u64,
        cause: &str,
    ) -> Result<Option<Trip>, FlightError> {
        let vessel = Self::vessel(field(fact, "vessel_id")?, around)?;
        if around.catalog.ledger_direction(&self.names()?.burn_reason)
            != Some(LedgerDirection::Destruction)
        {
            return Err(FlightError::UnknownReason);
        }
        let berth = match self.courses.get(&vessel) {
            Some(Course::Adrift(_) | Course::Beside { .. }) => None,
            _ => Some(self.origin(vessel, around).ok_or(FlightError::NotMoored)?),
        };
        let acceleration = field(fact, "acceleration")?;
        let burn = self.burn(vessel, acceleration, around)?;
        let destination = entity(field(fact, "destination")?)
            .ok_or(FlightError::Space(SpaceError::UnknownPlace))?;
        let place = |id: EntityId| (id, around.entities.known().get(&id).copied());
        let departure_ms = time_of(tick)?;
        let Some(origin) = berth else {
            // Adrift: no origin, so no trip to estimate.
            around.space.position(place(destination), departure_ms)?;
            return Ok(None);
        };
        let fuel = self.tank(vessel);
        let leg = Leg {
            vessel_to: destination,
            burn,
            fuel,
            tick,
            cause,
        };
        let to = TripEnd::Place(place(destination));
        let trip = Self::trip_to((origin, None), (to, None), &leg, around)?;
        // Without fuel, the trip is only checked.
        Ok((fuel > 0).then_some(trip))
    }

    /// The consumption of a flight of `vessel` at an acceleration it can be programmed at
    /// (section 3.4): its fuel flow is proportional to the acceleration chosen (section 3.5).
    fn burn(
        &self,
        vessel: EntityId,
        acceleration: i64,
        around: &Around,
    ) -> Result<Burn, FlightError> {
        let limit = self.acceleration_cap(vessel, around.cargo)?;
        if acceleration <= 0 {
            return Err(FlightError::BadAcceleration);
        }
        if acceleration > limit {
            return Err(FlightError::AccelerationTooHigh);
        }
        Ok(Burn {
            acceleration_mm_s2: acceleration,
            limit_mm_s2: limit,
            fuel_flow_g_s: around
                .cargo
                .vessel_property(vessel, &self.names()?.fuel_flow)?,
        })
    }

    /// The flight that joins a vessel wherever it goes (specs/noyau/rendez-vous.md, section
    /// 3.4 bis), from a berth, a drift or a flight already under way. The course of the target is
    /// taken as it is now: one that changes it afterwards is missed.
    fn plan_pursuit(
        &self,
        (vessel, target): (EntityId, EntityId),
        acceleration: i64,
        around: &Around,
        tick: u64,
        cause: &str,
    ) -> Result<Trip, FlightError> {
        let own = self.drifting(vessel, around, time_of(tick)?)?;
        let (burned, own) = match (self.origin(vessel, around), own) {
            (Some(origin), _) => (0, Err(origin)),
            (None, Some(drift)) => (0, Ok(drift)),
            (None, None) => {
                let (burned, drift) = match self.courses.get(&vessel) {
                    Some(Course::Approaching {
                        approach: Some(approach),
                        station,
                        ..
                    }) => {
                        let start_ms = time_of(tick)?;
                        let there = around.entities.known().get(station).copied();
                        let there = around.space.motion_of((*station, there), start_ms)?;
                        let motion = approach.left_at(start_ms, there)?;
                        (0, Drift::along(*station, start_ms, &motion)?)
                    }
                    _ => self.launched(vessel, around, tick)?,
                };
                (burned, Ok(drift))
            }
        };
        if own.is_ok() && self.awaited(vessel) {
            return Err(FlightError::Awaited);
        }
        let origin = own.map_or_else(|origin| origin, |drift| drift.from);
        let fuel = self.tank(vessel) - burned;
        if fuel <= 0 {
            return Err(FlightError::EmptyTank);
        }
        let place = |id: EntityId| (id, around.entities.known().get(&id).copied());
        // Where the target goes under thrust, then what it does once there: it stays near a
        // station, drifts, or goes around a body.
        let mut orbit = None;
        let (trip, after) = match self.courses.get(&target) {
            Some(Course::Adrift(drift) | Course::Alongside { drift, .. }) => (None, Err(*drift)),
            // Its circle is small: the flight aims at the centre.
            Some(Course::Circling(circling)) => (None, Err(circling.centre)),
            Some(
                Course::Approaching { station, .. }
                | Course::Holding { station, .. }
                | Course::Beside { station },
            ) => (None, Ok(*station)),
            Some(Course::Orbiting(own)) => {
                orbit = Some(own);
                (None, Ok(own.place))
            }
            Some(Course::Flying(_) | Course::Towed { .. }) => {
                let trip = self.flown(target).ok_or(FlightError::TargetNotAdrift)?;
                let after = match trip.target {
                    _ if trip.runs_dry => Err(trip.drift_at(trip.end_ms)?),
                    Some(drift) => Err(drift),
                    None => Ok(trip.destination),
                };
                (Some(trip), after)
            }
            Some(Course::Jumping { .. }) | None => return Err(FlightError::TargetNotAdrift),
        };
        let near = trip.map_or_else(
            || after.unwrap_or_else(|drift| drift.from),
            |trip| trip.origin,
        );
        let motion = |time_ms| match (trip.filter(|trip| time_ms < trip.end_ms), after) {
            (Some(trip), _) => trip
                .drift_at(time_ms)
                .map_err(|_| SpaceError::Overflow)?
                .motion(time_ms),
            (None, Err(drift)) => drift.motion(time_ms),
            (None, Ok(station)) => match orbit {
                Some(orbit) => orbit.motion(time_ms, around),
                None => around.space.motion_of(place(station), time_ms),
            },
        };
        let departure_ms = time_of(tick)?;
        let leg = Leg {
            vessel_to: target,
            burn: self.burn(vessel, acceleration, around)?,
            fuel,
            tick,
            cause,
        };
        let fly = |to: TripEnd<'_>| {
            let planned = Self::trip_to((origin, own.ok()), (to, None), &leg, around)?;
            if planned.runs_dry {
                return Err(FlightError::FuelTooLow);
            }
            let arrival_ms = departure_ms
                .checked_add(planned.trajectory.duration_ms)
                .ok_or(FlightError::Overflow)?;
            Ok((planned, arrival_ms))
        };
        let on_its_way = || {
            fly(TripEnd::Moving {
                near: place(near),
                motion: &motion,
                manner: Manner::Gentle(None),
            })
        };
        // A target at a station, or that gets there first, is met beside it: the station may
        // stand on the ground. So is one whose way would throw the vessel against a body.
        let (mut planned, arrival_ms) = match after {
            Ok(station) if orbit.is_none() => {
                let met = match trip {
                    Some(trip) => {
                        let (planned, arrival_ms) = on_its_way()?;
                        let safe = arrival_ms < trip.end_ms
                            && trip.drift_at(arrival_ms)?.is_clear(around)?;
                        safe.then_some((planned, arrival_ms))
                    }
                    None => None,
                };
                if let Some(met) = met {
                    met
                } else {
                    let (mut planned, arrival_ms) = fly(TripEnd::Beside(place(station)))?;
                    planned.target = Some(Drift::beside(station, arrival_ms, around)?);
                    planned.pursuit = true;
                    planned.beside = true;
                    return Ok(planned);
                }
            }
            _ => on_its_way()?,
        };
        let flown = trip.filter(|trip| arrival_ms < trip.end_ms);
        let (drift, pursuit) = match (flown, after) {
            (Some(trip), _) => (trip.drift_at(arrival_ms)?, true),
            (None, Err(drift)) => {
                let adrift = matches!(self.courses.get(&target), Some(Course::Adrift(_)));
                (drift, !adrift)
            }
            (None, Ok(station)) => (
                Drift::along(station, arrival_ms, &motion(arrival_ms)?)?,
                true,
            ),
        };
        planned.target = Some(drift);
        planned.pursuit = pursuit;
        Ok(planned)
    }

    /// The flight a rendezvous fact starts (specs/noyau/rendez-vous.md, section 3.4).
    fn plan_rendezvous(
        &self,
        fact: &DeclaredFact,
        around: &Around,
        tick: u64,
        cause: &str,
    ) -> Result<Trip, FlightError> {
        let vessel = Self::vessel(field(fact, "vessel_id")?, around)?;
        if around.catalog.ledger_direction(&self.names()?.burn_reason)
            != Some(LedgerDirection::Destruction)
        {
            return Err(FlightError::UnknownReason);
        }
        let target = Self::vessel(field(fact, "target")?, around)?;
        if field(fact, "pursuit").is_ok() {
            if target == vessel || self.alongside(vessel, target).is_ok() {
                return Err(FlightError::NotMoored);
            }
            let acceleration = field(fact, "acceleration")?;
            return self.plan_pursuit((vessel, target), acceleration, around, tick, cause);
        }
        // From a berth, or from the drift the vessel already follows.
        let own = self
            .drifting(vessel, around, time_of(tick)?)?
            .filter(|_| target != vessel && self.alongside(vessel, target).is_err());
        let origin = match own {
            Some(own) => own.from,
            None => self.origin(vessel, around).ok_or(FlightError::NotMoored)?,
        };
        if own.is_some() && self.awaited(vessel) {
            return Err(FlightError::Awaited);
        }
        let Some(Course::Adrift(drift)) = self.courses.get(&target) else {
            return Err(FlightError::TargetNotAdrift);
        };
        let acceleration = field(fact, "acceleration")?;
        let burn = self.burn(vessel, acceleration, around)?;
        let fuel = self.tank(vessel);
        if fuel == 0 {
            return Err(FlightError::EmptyTank);
        }
        let leg = Leg {
            vessel_to: target,
            burn,
            fuel,
            tick,
            cause,
        };
        Self::interception_trip((origin, own), *drift, Manner::Gentle(None), &leg, around)
    }

    /// The flight a clearance fact starts (specs/noyau/saut-et-emergence.md, rule 1 bis): to a
    /// point the chosen distance away, at least `CLEARANCE_M`, towards the destination, or, for a
    /// negative distance, aside of what hides it. The vessel stops there at the velocity the
    /// station it leaves had, or at its own when it drifted. `None` for one that only sets its
    /// course: nothing holds it.
    fn plan_clearance(
        &self,
        fact: &DeclaredFact,
        around: &Around,
        tick: u64,
        cause: &str,
    ) -> Result<Option<Trip>, FlightError> {
        let vessel = Self::vessel(field(fact, "vessel_id")?, around)?;
        if around.catalog.ledger_direction(&self.names()?.burn_reason)
            != Some(LedgerDirection::Destruction)
        {
            return Err(FlightError::UnknownReason);
        }
        let start_ms = time_of(tick)?;
        let own = self.drifting(vessel, around, start_ms)?;
        let origin = own
            .map(|own| own.from)
            .or_else(|| self.origin(vessel, around))
            .ok_or(FlightError::NotMoored)?;
        let destination = entity(field(fact, "destination")?)
            .ok_or(FlightError::Space(SpaceError::UnknownPlace))?;
        if destination == origin {
            return Err(FlightError::NotMoored);
        }
        let burn = self.burn(vessel, field(fact, "acceleration")?, around)?;
        let place = |id: EntityId| (id, around.entities.known().get(&id).copied());
        let (dx, dy) = around
            .space
            .offset(place(origin), place(destination), start_ms)?;
        let distance = field(fact, "distance")?;
        if distance == 0 && own.is_some() {
            return Ok(None);
        }
        let fuel = self.tank(vessel);
        if fuel == 0 {
            return Err(FlightError::EmptyTank);
        }
        if own.is_some() && self.awaited(vessel) {
            return Err(FlightError::Awaited);
        }
        let motion = match own {
            Some(own) => own.motion(start_ms)?,
            None => around.space.motion_of(place(origin), start_ms)?,
        };
        let length = (i128::from(dx).pow(2) + i128::from(dy).pow(2)).isqrt();
        if length == 0 {
            return Err(FlightError::NotMoored);
        }
        if distance.abs() < CLEARANCE_M {
            return Err(FlightError::TooClose);
        }
        // Aside, the vessel goes across its line, not along it: a body may stand right ahead.
        let (reach, dx, dy) = if distance < 0 {
            let left = self
                .obstacle(vessel, destination, around, tick)?
                .is_none_or(|obstacle| obstacle.left);
            let reach = i128::from(if left { -distance } else { distance });
            (reach, -i128::from(dy), i128::from(dx))
        } else {
            (i128::from(distance), i128::from(dx), i128::from(dy))
        };
        let reach = reach + reach.signum() * i128::from(CLEARANCE_MARGIN_M);
        let chosen = burn.acceleration_mm_s2;
        let burn = Burn {
            acceleration_mm_s2: clearance_acceleration(reach.abs(), burn.acceleration_mm_s2),
            ..burn
        };
        // The drift at the end counts from when the vessel left: the frame the jump is judged in.
        let left_ms = own.map_or(start_ms, |own| own.start_ms);
        let velocity = motion.velocity_um_s.map(|speed| speed / 1_000);
        let point = |axis: usize, delta: i128| {
            // mm/s times ms is a micrometre.
            let drifted = i128::from(velocity[axis]) * i128::from(start_ms - left_ms) / 1_000_000;
            let position = motion.position_nm[axis] / NM_PER_M - drifted;
            i64::try_from(position + reach * delta / length).map_err(|_| FlightError::Overflow)
        };
        let drift = Drift {
            start_ms: left_ms,
            from: origin,
            x_m: point(0, dx)?,
            y_m: point(1, dy)?,
            velocity_x_mm_s: velocity[0],
            velocity_y_mm_s: velocity[1],
        };
        let leg = Leg {
            vessel_to: destination,
            burn,
            fuel,
            tick,
            cause,
        };
        let fly =
            |leg: &Leg| Self::interception_trip((origin, own), drift, Manner::Sharp, leg, around);
        let mut trip = fly(&leg)?;
        // A way that goes round a body is longer than the reach: the thrust makes up for it.
        let real = quickened(&trip, chosen);
        if real > trip.acceleration_mm_s2 {
            let quicker = fly(&Leg {
                burn: Burn {
                    acceleration_mm_s2: real,
                    ..leg.burn
                },
                ..leg
            })?;
            if !quicker.runs_dry {
                trip = quicker;
            }
        }
        trip.clearance = true;
        Ok(Some(trip))
    }

    /// The braking a jump too fast starts with (specs/noyau/saut-et-emergence.md, rule 2):
    /// straight against the speed relative to the place left, down to `JUMP_BRAKED_SPEED_MM_S`.
    /// Refused at once when the jump could not start at its end.
    fn plan_braking(
        &self,
        fact: &DeclaredFact,
        around: &Around,
        tick: u64,
        cause: &str,
    ) -> Result<Trip, FlightError> {
        let vessel = Self::vessel(field(fact, "vessel_id")?, around)?;
        if around.catalog.ledger_direction(&self.names()?.burn_reason)
            != Some(LedgerDirection::Destruction)
        {
            return Err(FlightError::UnknownReason);
        }
        let destination = entity(field(fact, "destination")?)
            .ok_or(FlightError::Space(SpaceError::UnknownPlace))?;
        let order = JumpOrder {
            destination,
            overdrive_pct: field(fact, "overdrive_pct")?,
            orbit: orbit_of(fact),
        };
        let (burned, own) = self.launched(vessel, around, tick)?;
        if self.awaited(vessel) {
            return Err(FlightError::Awaited);
        }
        let burn = self.burn(vessel, field(fact, "acceleration")?, around)?;
        let fuel = self.tank(vessel) - burned;
        if fuel <= 0 {
            return Err(FlightError::FuelTooLow);
        }
        let start_ms = time_of(tick)?;
        // The frame the jump is judged in: that of `own`, kept by the drift at the end.
        let frame = around.space.motion_of(
            (own.from, around.entities.known().get(&own.from).copied()),
            own.start_ms,
        )?;
        let speeds = [own.velocity_x_mm_s, own.velocity_y_mm_s].map(i128::from);
        let place = frame.velocity_um_s.map(|speed| i128::from(speed) / 1_000);
        let relative = [speeds[0] - place[0], speeds[1] - place[1]];
        let speed = (relative[0].pow(2) + relative[1].pow(2)).isqrt();
        let left = i128::from(JUMP_BRAKED_SPEED_MM_S);
        if speed <= left {
            // Nothing to brake.
            return Err(FlightError::NotFlying);
        }
        let braking_ms = (speed - left) * 1_000 / i128::from(burn.acceleration_mm_s2);
        let drifted_ms = i128::from(start_ms - own.start_ms);
        let now = own.motion(start_ms)?;
        let end = |axis: usize| {
            let velocity = place[axis] + relative[axis] * left / speed;
            // mm/s times ms is a micrometre.
            let back = (speeds[axis] - velocity) * braking_ms / 2 - velocity * drifted_ms;
            let position = now.position_nm[axis] / 1_000_000_000 + back / 1_000_000;
            i64::try_from(position)
                .ok()
                .zip(i64::try_from(velocity).ok())
                .ok_or(FlightError::Overflow)
        };
        let ((x_m, velocity_x_mm_s), (y_m, velocity_y_mm_s)) = (end(0)?, end(1)?);
        let drift = Drift {
            start_ms: own.start_ms,
            from: own.from,
            x_m,
            y_m,
            velocity_x_mm_s,
            velocity_y_mm_s,
        };
        let leg = Leg {
            vessel_to: destination,
            burn,
            fuel,
            tick,
            cause,
        };
        let mut trip =
            Self::interception_trip((own.from, Some(own)), drift, Manner::Sharp, &leg, around)?;
        if trip.runs_dry {
            return Err(FlightError::FuelTooLow);
        }
        trip.clearance = true;
        trip.jump_overdrive_pct = Some(order.overdrive_pct);
        trip.jump_orbit = order.orbit;
        self.jump_from(vessel, drift, order, around, trip.end_ms)?;
        Ok(trip)
    }

    /// What is left of the jump reserve of `vessel` at `time_ms`: full for a vessel that
    /// never jumped, refilled linearly since its last jump (specs/noyau/saut-et-emergence.md,
    /// rule 3).
    pub fn jump_reserve(&self, vessel: EntityId, time_ms: i64) -> i64 {
        let Some(&(since_ms, left_m)) = self.jump_reserves.get(&vessel) else {
            return JUMP_RESERVE_M;
        };
        let elapsed = i128::from(time_ms.saturating_sub(since_ms).max(0));
        let refilled = elapsed * i128::from(JUMP_RESERVE_M) / i128::from(JUMP_CHARGE_MS);
        let reserve = (i128::from(left_m) + refilled).min(i128::from(JUMP_RESERVE_M));
        i64::try_from(reserve).unwrap_or(JUMP_RESERVE_M)
    }

    /// When the jump under way of `vessel` started and when it emerges, in world milliseconds,
    /// and its destination; `None` outside a jump (specs/noyau/saut-et-emergence.md).
    pub fn jump_window(&self, vessel: EntityId) -> Option<(i64, i64, EntityId)> {
        let Some(&Course::Jumping { destination, .. }) = self.courses.get(&vessel) else {
            return None;
        };
        let started = self.since.get(&vessel).copied()?;
        let tick = self.due.iter().find(|&&(_, due)| due == vessel)?.0;
        let exact = match self.courses.get(&vessel) {
            Some(Course::Jumping { emerges_ms, .. }) => *emerges_ms,
            _ => None,
        };
        Some((started, exact.or_else(|| time_of(tick).ok())?, destination))
    }

    /// The capacity of a jump reserve, in metres of jump.
    pub fn jump_reserve_capacity() -> i64 {
        JUMP_RESERVE_M
    }

    /// The overdrives a jump order may choose, in percent.
    pub fn jump_overdrives() -> &'static [i64] {
        &JUMP_OVERDRIVES_PCT
    }

    /// The flight that ends on a drift, that of the vessel `leg.vessel_to` or one the vessel is to
    /// keep.
    fn interception_trip(
        from: (EntityId, Option<Drift>),
        drift: Drift,
        manner: Manner<'_>,
        leg: &Leg,
        around: &Around,
    ) -> Result<Trip, FlightError> {
        let to = TripEnd::Moving {
            near: (
                drift.from,
                around.entities.known().get(&drift.from).copied(),
            ),
            motion: &|time_ms| drift.motion(time_ms),
            manner,
        };
        Self::trip_to(from, (to, Some(drift)), leg, around)
    }

    /// The flight from a place, or from the drift `own` around it, to an end and the drift it
    /// leaves the vessel on.
    fn trip_to(
        (origin, own): (EntityId, Option<Drift>),
        (to, target): (TripEnd<'_>, Option<Drift>),
        leg: &Leg,
        around: &Around,
    ) -> Result<Trip, FlightError> {
        let departure_ms = time_of(leg.tick)?;
        let place = (origin, around.entities.known().get(&origin).copied());
        let fly = |from: TripEnd<'_>| {
            let acceleration = leg.burn.acceleration_mm_s2;
            let trajectory = around.space.trip(from, to, departure_ms, acceleration)?;
            Trip::new(origin, target, trajectory, departure_ms, leg)
        };
        let Some(own) = own else {
            return fly(TripEnd::Place(place));
        };
        let from = |manner| {
            fly(TripEnd::Moving {
                near: place,
                motion: &|time_ms| own.motion(time_ms),
                manner,
            })
        };
        // The curve burns more: without the fuel for it, the shortest flight.
        match from(Manner::Turning) {
            Ok(found) if !found.runs_dry => Ok(found),
            _ => from(Manner::Sharp),
        }
    }

    /// The drift a vessel leaves from: its own, or that of the vessel it is alongside.
    /// From an orbit it goes straight on, at `time_ms`.
    fn drifting(
        &self,
        vessel: EntityId,
        around: &Around,
        time_ms: i64,
    ) -> Result<Option<Drift>, FlightError> {
        Ok(match self.courses.get(&vessel) {
            Some(Course::Adrift(drift) | Course::Alongside { drift, .. }) => Some(*drift),
            Some(Course::Orbiting(orbit)) => Some(orbit.left_at(time_ms, around)?),
            Some(Course::Beside { station }) => Some(Drift::beside(*station, time_ms, around)?),
            _ => None,
        })
    }

    /// The place whose central body frames the motion of a vessel adrift or in orbit.
    pub(crate) fn drifts_from(&self, vessel: EntityId) -> Option<EntityId> {
        match self.courses.get(&vessel)? {
            Course::Adrift(drift) | Course::Alongside { drift, .. } => Some(drift.from),
            Course::Orbiting(orbit) => Some(orbit.place),
            Course::Beside { station } => Some(*station),
            Course::Circling(circling) => Some(circling.centre.from),
            _ => None,
        }
    }

    /// The velocity of a vessel adrift, in orbit or on its circle at `time_ms`, in millimetres a second.
    pub(crate) fn drift_velocity(
        &self,
        vessel: EntityId,
        time_ms: i64,
        around: &Around,
    ) -> Option<(i64, i64)> {
        let drift = match self.courses.get(&vessel) {
            Some(Course::Circling(circling)) => circling.drift_at(time_ms).map(Some),
            _ => self.drifting(vessel, around, time_ms),
        };
        drift
            .ok()?
            .map(|drift| (drift.velocity_x_mm_s, drift.velocity_y_mm_s))
    }

    /// The circle a vessel in orbit travels, even before it reaches it.
    pub(crate) fn orbit(&self, vessel: EntityId) -> Option<(EntityId, Ring)> {
        match self.courses.get(&vessel)? {
            Course::Orbiting(orbit) => Some((orbit.place, orbit.ring)),
            _ => None,
        }
    }

    /// The lowest and the highest altitude of an orbit at `place`; `None` where there is none.
    pub(crate) fn orbit_altitudes(place: EntityId, around: &Around) -> Option<(i64, i64)> {
        orbited(place, around).map(|(radius_m, _)| orbit_altitudes(radius_m))
    }

    /// Whether a vessel is flying to join this one.
    fn awaited(&self, vessel: EntityId) -> bool {
        self.courses.values().any(|course| {
            matches!(course, Course::Flying(trip)
                if trip.target.is_some()
                    && !trip.pursuit
                    && !trip.clearance
                    && trip.destination == vessel)
        })
    }

    /// The flight a resumption fact starts
    /// (specs/noyau/reprise-et-remorquage.md, section 3.3).
    fn plan_resumption(
        &self,
        fact: &DeclaredFact,
        around: &Around,
        tick: u64,
        cause: &str,
    ) -> Result<Trip, FlightError> {
        let vessel = Self::vessel(field(fact, "vessel_id")?, around)?;
        let drift = self
            .drifting(vessel, around, time_of(tick)?)?
            .ok_or(FlightError::NotAdrift)?;
        if self.awaited(vessel) {
            return Err(FlightError::Awaited);
        }
        let burn = self.burn(vessel, field(fact, "acceleration")?, around)?;
        self.leave(fact, drift, burn, around, tick, cause)
    }

    /// The flight of a tug a tow fact starts, with the vessel it takes along (section 3.5).
    fn plan_tow(
        &self,
        fact: &DeclaredFact,
        around: &Around,
        tick: u64,
        cause: &str,
    ) -> Result<Trip, FlightError> {
        let tug = Self::vessel(field(fact, "vessel_id")?, around)?;
        let towed = Self::vessel(field(fact, "towed")?, around)?;
        let drift = self.alongside(tug, towed)?;
        if self.awaited(towed) {
            return Err(FlightError::Awaited);
        }
        let burn = self.burn(tug, field(fact, "acceleration")?, around)?;
        let mut trip = self.leave(fact, drift, burn, around, tick, cause)?;
        trip.towed = Some(towed);
        Ok(trip)
    }

    /// The flight of the vessel of a fact, which leaves a drift for the station it names.
    fn leave(
        &self,
        fact: &DeclaredFact,
        drift: Drift,
        burn: Burn,
        around: &Around,
        tick: u64,
        cause: &str,
    ) -> Result<Trip, FlightError> {
        let vessel = Self::vessel(field(fact, "vessel_id")?, around)?;
        if around.catalog.ledger_direction(&self.names()?.burn_reason)
            != Some(LedgerDirection::Destruction)
        {
            return Err(FlightError::UnknownReason);
        }
        let fuel = self.tank(vessel);
        if fuel == 0 {
            return Err(FlightError::EmptyTank);
        }
        let destination = entity(field(fact, "destination")?)
            .ok_or(FlightError::Space(SpaceError::UnknownPlace))?;
        let leg = Leg {
            vessel_to: destination,
            burn,
            fuel,
            tick,
            cause,
        };
        Self::trip_home(drift, &leg, around)
    }

    /// The flight from a drift to the place `leg.vessel_to`.
    fn trip_home(drift: Drift, leg: &Leg, around: &Around) -> Result<Trip, FlightError> {
        let kind = around.entities.known().get(&leg.vessel_to).copied();
        let to = TripEnd::Place((leg.vessel_to, kind));
        Self::trip_to((drift.from, Some(drift)), (to, None), leg, around)
    }

    /// The drift a vessel alongside `target` shares with it.
    fn alongside(&self, vessel: EntityId, target: EntityId) -> Result<Drift, FlightError> {
        match self.courses.get(&vessel) {
            Some(Course::Alongside {
                target: joined,
                drift,
            }) if *joined == target => Ok(*drift),
            _ => Err(FlightError::NotAlongside),
        }
    }

    /// The vessels and the quantity of a transfer fact (section 3.4).
    fn check_transfer(
        &self,
        fact: &DeclaredFact,
        around: &Around,
    ) -> Result<(EntityId, EntityId, i64), FlightError> {
        let giver = Self::vessel(field(fact, "vessel_id")?, around)?;
        let receiver = Self::vessel(field(fact, "receiver")?, around)?;
        self.alongside(giver, receiver)?;
        let quantity = field(fact, "quantity")?;
        if quantity < 1 || quantity > self.tank(giver) || quantity > self.room(receiver, around)? {
            return Err(FlightError::BadQuantity);
        }
        Ok((giver, receiver, quantity))
    }

    /// What cutting the thrust of a vessel in flight does: the fuel its flight has burned,
    /// and its drift from there (specs/noyau/rendez-vous.md, section 3.3). `ordered` by the
    /// pilot of a vessel already adrift with a destination, it burns nothing and drifts on: only
    /// the destination is forgotten.
    fn cut(
        &self,
        fact: &DeclaredFact,
        around: &Around,
        tick: u64,
        ordered: bool,
    ) -> Result<(EntityId, i64, Drift), FlightError> {
        let vessel = Self::vessel(field(fact, "vessel_id")?, around)?;
        if ordered
            && let Some(Course::Adrift(drift)) = self.courses.get(&vessel)
            && self.destinations.contains_key(&vessel)
        {
            return Ok((vessel, 0, *drift));
        }
        let (burned, drift) = self.if_cut(vessel, tick, around)?;
        Ok((vessel, burned, drift))
    }

    /// The fuel a vessel in flight has burned at `tick`, and the drift it would take there.
    fn if_cut(
        &self,
        vessel: EntityId,
        tick: u64,
        around: &Around,
    ) -> Result<(i64, Drift), FlightError> {
        self.if_cut_at_ms(vessel, time_of(tick)?, around)
    }

    fn if_cut_at_ms(
        &self,
        vessel: EntityId,
        time_ms: i64,
        around: &Around,
    ) -> Result<(i64, Drift), FlightError> {
        match self.courses.get(&vessel) {
            Some(Course::Flying(trip)) => Ok((trip.burned(time_ms)?, trip.drift_at(time_ms)?)),
            Some(Course::Circling(circling)) => {
                Ok((circling.burned(time_ms), circling.drift_at(time_ms)?))
            }
            Some(Course::Beside { station }) => Ok((0, Drift::beside(*station, time_ms, around)?)),
            _ => Err(FlightError::NotFlying),
        }
    }

    /// A flight starts: the vessel leaves, and the engine will write how it ends at the first
    /// tick that reaches it, after that of the departure.
    fn start(&mut self, vessel: EntityId, trip: Trip, tick: u64) -> Option<()> {
        self.due.insert((self.due_of(&trip, tick)?, vessel));
        self.since.insert(vessel, trip.departure_ms);
        self.courses.insert(vessel, Course::Flying(Box::new(trip)));
        Some(())
    }

    /// Takes into account a recorded fact. Returns the berth it changes: the vessel and where
    /// it is now moored, with its dock, `None` when it leaves.
    pub(crate) fn follow(
        &mut self,
        fact: &Fact,
        around: &Around,
    ) -> Option<(EntityId, Option<Berth>)> {
        match fact.payload() {
            FactPayload::FactTypeDefined(definition) if definition.name == GROUND_AVOIDED => {
                self.watches_ground = true;
            }
            FactPayload::FlightLimitDefined {
                max_acceleration,
                braking_notice_ms,
                ..
            } => {
                self.max_acceleration_mm_s2 = Some(*max_acceleration);
                self.braking_notice_ms = *braking_notice_ms;
            }
            FactPayload::FlightConventionDefined {
                unit,
                initial_reason,
                refuel_reason,
                burn_reason,
                fuel_flow_property,
                tank_capacity_property,
                container_capacity_property,
                acceleration_cap_property,
                ..
            } => {
                let registry = [initial_reason, refuel_reason, burn_reason]
                    .into_iter()
                    .fold(LedgerRegistry::new(), |registry, reason| {
                        registry.with_reason(reason)
                    });
                // A granularity of 1 is never refused.
                self.ledger = registry.with_unit(unit, 1).ok().map(Ledger::new);
                self.convention = Some(FlightConvention {
                    unit: unit.clone(),
                    initial_reason: initial_reason.clone(),
                    refuel_reason: refuel_reason.clone(),
                    burn_reason: burn_reason.clone(),
                    fuel_flow: fuel_flow_property.clone(),
                    tank_capacity: tank_capacity_property.clone(),
                    container_capacity: container_capacity_property.clone(),
                    acceleration_cap: acceleration_cap_property.clone(),
                });
            }
            FactPayload::Declared(declared)
                if declared.fact.version == VERSION || Self::is_current_docking(&declared.fact) =>
            {
                let vessel = field(declared, "vessel_id").ok().and_then(entity);
                if let Some(vessel) = vessel
                    && crate::interception::may_let_in(declared)
                {
                    self.ask_again(vessel, fact.id(), fact.tick(), around);
                    return None;
                }
                let freed = vessel
                    .filter(|vessel| !self.courses.contains_key(vessel))
                    .and_then(|vessel| {
                        around
                            .entities
                            .moored_at(vessel)
                            .map(|station| (station, around.entities.dock_of(vessel)))
                    });
                let berth = self.follow_flight(fact, declared, around);
                self.watch_grounds(fact.id(), fact.tick(), around);
                // A vessel that leaves its dock frees it.
                if let (Some((station, dock)), Some((_, None))) = (freed, berth) {
                    self.call_holder(station, dock, fact.id(), fact.tick(), around);
                }
                return berth;
            }
            _ => {}
        }
        None
    }

    /// Takes into account a recorded flight fact, which was accepted or written by the
    /// component: it names what it needs, and the ledger cannot refuse it.
    fn follow_flight(
        &mut self,
        fact: &Fact,
        declared: &DeclaredFact,
        around: &Around,
    ) -> Option<(EntityId, Option<Berth>)> {
        if !Self::is_flight_type(&declared.fact) {
            return None;
        }
        let read = |name| field(declared, name).ok();
        let vessel = read("vessel_id").and_then(entity)?;
        let tick = fact.tick();
        match declared.fact.name.as_str() {
            TANK_FILLED => {
                self.filled.insert(vessel);
                self.create(vessel, read("quantity")?, |c| &c.initial_reason);
            }
            REFUEL_COMPLETED => self.create(vessel, read("quantity")?, |c| &c.refuel_reason),
            DESTINATION_PROGRAMMED => {
                let trip = self.plan(declared, around, tick, fact.id()).ok()?;
                let destination = read("destination").and_then(entity)?;
                self.destinations.insert(vessel, destination);
                self.start(vessel, trip?, tick)?;
                return Some((vessel, None));
            }
            JUMP_STARTED => {
                let destination = read("destination").and_then(entity)?;
                let emerges_at = u64::try_from(read("emerges_at")?).ok()?;
                let overdrive = read("overdrive_pct").unwrap_or(DEFAULT_OVERDRIVE_PCT);
                let time_ms = read("event_ms").or_else(|| time_of(tick).ok())?;
                let mut from = destination;
                let mut emerges_ms = None;
                if let Ok((burned, drift)) = self.launched_at_ms(vessel, around, time_ms) {
                    self.destroy(vessel, burned);
                    from = drift.from;
                    // The jump spends its length times its overdrive from the reserve (rule 3).
                    let place = |id: EntityId| (id, around.entities.known().get(&id).copied());
                    let length = around
                        .space
                        .distance(place(drift.from), place(destination), time_ms)
                        .ok()?;
                    emerges_ms = i64::try_from(jump_duration_ms(length, overdrive))
                        .ok()
                        .and_then(|duration| time_ms.checked_add(duration));
                    let cost = i64::try_from(jump_cost(length, overdrive)).ok()?;
                    let left = self.jump_reserve(vessel, time_ms).saturating_sub(cost);
                    self.jump_reserves.insert(vessel, (time_ms, left));
                }
                self.due.retain(|&(_, due)| due != vessel);
                self.due.insert((emerges_at, vessel));
                self.destinations.insert(vessel, destination);
                self.since.insert(vessel, time_ms);
                let jumping = Course::Jumping {
                    destination,
                    cause: String::from(fact.id()),
                    from,
                    emerges_ms,
                    orbit: orbit_of(declared),
                };
                self.courses.insert(vessel, jumping);
                return Some((vessel, None));
            }
            JUMP_EMERGED => {
                // Provisional: the vessel flies from the limit of the control zone to the
                // station, then docks or holds, until the CONTACT sequence replaces it.
                let station = read("station").and_then(entity)?;
                let event_ms = read("event_ms").or_else(|| time_of(tick).ok())?;
                self.since.insert(vessel, event_ms);
                let (from, orbit) = match self.courses.get(&vessel) {
                    Some(&Course::Jumping { from, orbit, .. }) => (from, orbit),
                    _ => (station, None),
                };
                if let Some(orbit) = orbit.and_then(|order| {
                    Orbit::after_jump(from, station, order, event_ms, around).ok()
                }) {
                    self.due.retain(|&(_, due)| due != vessel);
                    self.destinations.remove(&vessel);
                    self.courses.insert(vessel, Course::Orbiting(orbit));
                    return None;
                }
                let approach = Inbound::to_station(from, station, event_ms, around);
                if let Some(due) = approach
                    .as_ref()
                    .and_then(|approach| u64::try_from(approach.end_ms()).ok())
                {
                    self.due.retain(|&(_, due)| due != vessel);
                    // It docks at the first tick after its end.
                    self.due
                        .insert((due.div_ceil(TICK_MS.unsigned_abs()), vessel));
                }
                let approaching = Course::Approaching {
                    station,
                    cause: fact.id().to_string(),
                    tick,
                    approach,
                };
                self.courses.insert(vessel, approaching);
            }
            RENDEZVOUS_PROGRAMMED => {
                let trip = self
                    .plan_rendezvous(declared, around, tick, fact.id())
                    .ok()?;
                // One that leaves a flight has burned what it flew.
                if matches!(
                    self.courses.get(&vessel),
                    Some(Course::Flying(_) | Course::Circling(_))
                ) {
                    let (burned, _) = self.launched(vessel, around, tick).ok()?;
                    self.destroy(vessel, burned);
                }
                self.due.retain(|&(_, due)| due != vessel);
                self.destinations.remove(&vessel);
                self.cast_off(&[vessel], trip.departure_ms);
                self.start(vessel, trip, tick)?;
                return Some((vessel, None));
            }
            CLEARANCE_PROGRAMMED => {
                let trip = self
                    .plan_clearance(declared, around, tick, fact.id())
                    .ok()?;
                self.destinations
                    .insert(vessel, entity(read("destination")?)?);
                let trip = trip?;
                let berthed = self.origin(vessel, around).is_some();
                self.cast_off(&[vessel], trip.departure_ms);
                self.start(vessel, trip, tick)?;
                return berthed.then_some((vessel, None));
            }
            THRUST_CHANGED => self.change_thrust(vessel, declared, fact.id(), around, tick)?,
            BRAKING_ALARM => self.follow_braking(vessel, false, around, tick)?,
            BRAKING_MISSED => self.follow_braking(vessel, true, around, tick)?,
            GROUND_AVOIDED => self.follow_avoidance(vessel, declared, fact.id(), around, tick)?,
            JUMP_PROGRAMMED => {
                let trip = self.plan_braking(declared, around, tick, fact.id()).ok()?;
                let (burned, _) = self.launched(vessel, around, tick).ok()?;
                self.destroy(vessel, burned);
                self.due.retain(|&(_, due)| due != vessel);
                self.cast_off(&[vessel], trip.departure_ms);
                self.destinations.insert(vessel, trip.destination);
                self.start(vessel, trip, tick)?;
            }
            CLEARANCE_COMPLETED => {
                self.destroy(vessel, read("burned")?);
                let Some(Course::Flying(trip)) = self.courses.get(&vessel) else {
                    return None;
                };
                let drift = trip.target?;
                self.due.retain(|&(_, due)| due != vessel);
                self.adrift(vessel, drift);
                self.since.insert(vessel, read("arrived_at")?);
            }
            RENDEZVOUS_COMPLETED => {
                self.destroy(vessel, read("burned")?);
                let Some(Course::Flying(trip)) = self.courses.get(&vessel) else {
                    return None;
                };
                let drift = trip.target?;
                let joined = if trip.beside {
                    Course::Beside {
                        station: drift.from,
                    }
                } else if trip.pursuit {
                    // A target still on its orbit is followed on it.
                    match self.courses.get(&trip.destination) {
                        Some(Course::Orbiting(orbit))
                            if orbit.approaching(drift.start_ms).is_none()
                                && Some(drift) == orbit.left_at(drift.start_ms, around).ok() =>
                        {
                            Course::Orbiting(Orbit {
                                approach: None,
                                ..orbit.clone()
                            })
                        }
                        _ => Course::Adrift(drift),
                    }
                } else {
                    Course::Alongside {
                        target: trip.destination,
                        drift,
                    }
                };
                self.courses.insert(vessel, joined);
                self.due.retain(|&(_, due)| due != vessel);
                self.since.insert(vessel, read("arrived_at")?);
            }
            ENGINE_CUT => {
                let ordered = fact.produced_by().is_some();
                let (_, burned, drift) = self.cut(declared, around, tick, ordered).ok()?;
                self.destroy(vessel, burned);
                self.stop(vessel, drift);
                // A navigation reset by the pilot forgets the destination; any other cut keeps it.
                if ordered {
                    self.destinations.remove(&vessel);
                }
            }
            RESUMPTION_PROGRAMMED => {
                let trip = self
                    .plan_resumption(declared, around, tick, fact.id())
                    .ok()?;
                self.cast_off(&[vessel], trip.departure_ms);
                self.destinations.insert(vessel, trip.destination);
                self.start(vessel, trip, tick)?;
            }
            FUEL_TRANSFERRED => {
                let (_, receiver, quantity) = self.check_transfer(declared, around).ok()?;
                let unit = &self.convention.as_ref()?.unit;
                self.ledger
                    .as_mut()?
                    .transfer(unit, vessel, receiver, quantity.unsigned_abs())
                    .expect("only accepted facts are recorded");
            }
            CIRCLING_PROGRAMMED => {
                let circling = self.plan_circling(declared, around, tick, fact.id()).ok()?;
                self.start_circling(vessel, circling, tick)?;
            }
            TOW_PROGRAMMED => {
                let trip = self.plan_tow(declared, around, tick, fact.id()).ok()?;
                let towed = trip.towed?;
                self.cast_off(&[vessel, towed], trip.departure_ms);
                self.destinations.remove(&towed);
                self.destinations.insert(vessel, trip.destination);
                self.since.insert(towed, trip.departure_ms);
                self.courses.insert(towed, Course::Towed { tug: vessel });
                self.start(vessel, trip, tick)?;
            }
            FLIGHT_ARRIVED => {
                self.destroy(vessel, read("burned")?);
                let Some(Course::Flying(trip)) = self.courses.get(&vessel) else {
                    return None;
                };
                let (station, towed) = (trip.destination, trip.towed);
                let arrived_at = read("arrived_at")?;
                // A towed vessel arrives with its tug, and docks in the same tick.
                for arriving in [Some(vessel), towed].into_iter().flatten() {
                    let approach = Course::Approaching {
                        station,
                        cause: fact.id().to_string(),
                        tick,
                        approach: None,
                    };
                    self.courses.insert(arriving, approach);
                    self.destinations.remove(&arriving);
                    self.since.insert(arriving, arrived_at);
                }
                if let Some(towed) = towed {
                    self.due.insert((tick, towed));
                }
            }
            FLIGHT_EXHAUSTED => {
                self.destroy(vessel, read("burned")?);
                let from = match self.courses.get(&vessel)? {
                    Course::Flying(trip) => trip.origin,
                    Course::Circling(circling) => circling.centre.from,
                    _ => return None,
                };
                let drift = Drift {
                    start_ms: read("dry_at")?,
                    from,
                    x_m: read("x")?,
                    y_m: read("y")?,
                    velocity_x_mm_s: read("velocity_x")?,
                    velocity_y_mm_s: read("velocity_y")?,
                };
                self.stop(vessel, drift);
            }
            DOCKING_COMPLETED => {
                let station = read("station").and_then(entity)?;
                let dock = read("dock").and_then(|dock| u32::try_from(dock).ok());
                self.due.retain(|&(_, due)| due != vessel);
                let docked_ms = read("event_ms").or_else(|| time_of(tick).ok())?;
                self.since.insert(vessel, docked_ms);
                self.courses.remove(&vessel);
                return Some((vessel, Some((station, dock))));
            }
            HOLDING_STARTED => {
                let station = read("station").and_then(entity)?;
                self.due.retain(|&(_, due)| due != vessel);
                let held_ms = read("event_ms").or_else(|| time_of(tick).ok())?;
                self.since.insert(vessel, held_ms);
                let holding = Course::Holding {
                    station,
                    cause: None,
                };
                self.courses.insert(vessel, holding);
            }
            _ => {}
        }
        None
    }

    /// The thrust of a flight stops: the vessel drifts, and so does what it was towing.
    fn stop(&mut self, vessel: EntityId, drift: Drift) {
        if let Some(Course::Flying(trip)) = self.courses.get(&vessel)
            && let Some(towed) = trip.towed
        {
            self.adrift(towed, drift);
        }
        self.adrift(vessel, drift);
    }

    /// Vessels leave at `time_ms`: any other vessel alongside one of them is left drifting.
    fn cast_off(&mut self, leaving: &[EntityId], time_ms: i64) {
        let left: Vec<(EntityId, Drift)> = self
            .courses
            .iter()
            .filter_map(|(vessel, course)| match course {
                Course::Alongside { target, drift }
                    if leaving.contains(target) && !leaving.contains(vessel) =>
                {
                    Some((*vessel, *drift))
                }
                _ => None,
            })
            .collect();
        for (vessel, drift) in left {
            self.adrift(vessel, drift);
            self.since.insert(vessel, time_ms);
        }
    }

    fn adrift(&mut self, vessel: EntityId, drift: Drift) {
        self.due.retain(|&(_, due)| due != vessel);
        self.since.insert(vessel, drift.start_ms);
        self.courses.insert(vessel, Course::Adrift(drift));
    }

    fn create(
        &mut self,
        vessel: EntityId,
        quantity: i64,
        reason: fn(&FlightConvention) -> &String,
    ) {
        let quantity = quantity.unsigned_abs();
        if let (Some(ledger), Some(names)) = (self.ledger.as_mut(), self.convention.as_ref())
            && quantity > 0
        {
            ledger
                .create(&names.unit, vessel, quantity, reason(names))
                .expect("only accepted facts are recorded");
        }
    }

    fn destroy(&mut self, vessel: EntityId, quantity: i64) {
        let quantity = quantity.unsigned_abs();
        if let (Some(ledger), Some(names)) = (self.ledger.as_mut(), self.convention.as_ref())
            && quantity > 0
        {
            ledger
                .destroy(&names.unit, vessel, quantity, &names.burn_reason)
                .expect("a flight burns no more than its tank");
        }
    }

    /// What the tank holds according to the recorded facts.
    fn tank(&self, vessel: EntityId) -> i64 {
        let held = match (self.ledger.as_ref(), self.convention.as_ref()) {
            (Some(ledger), Some(names)) => ledger.balance(&names.unit, vessel),
            _ => 0,
        };
        // No tank exceeds the sum of the fillings, which fits.
        i64::try_from(held).unwrap_or(i64::MAX)
    }

    /// The next fact the engine owes a vessel at `tick` or before: how its flight ends, or
    /// its docking. By tick, then by vessel.
    pub(crate) fn next_due(&self, tick: u64, around: &Around) -> Option<ComponentFact> {
        let first = self.due.first().copied().filter(|&(at, _)| at <= tick);
        // What a flight planned comes before what nobody steers.
        let sooner = first.map_or(tick, |(at, _)| at.saturating_sub(1));
        if let Some(avoided) = self.next_avoidance(sooner, around) {
            return Some(avoided);
        }
        let (at, vessel) = first?;
        let owed = self.owed(at, vessel, around);
        Some(owed.expect("a programmed flight was computed up to its end"))
    }

    /// Next physical transition whose calculated millisecond deadline has passed. The fact
    /// retains the region tick for FactLog ordering and carries the exact instant in its payload.
    /// Old jumps without an exact instant keep their historical tick deadline.
    pub(crate) fn next_precise_due(
        &self,
        through_ms: i64,
        around: &Around,
    ) -> Option<ComponentFact> {
        let flight_due = self
            .due
            .iter()
            .filter_map(|&(due_tick, vessel)| {
                let at_ms = match self.courses.get(&vessel)? {
                    Course::Flying(trip) if let Some(manual) = trip.manual.as_ref() => {
                        manual.precise_deadline_ms(trip.departure_ms, self.braking_notice_ms)?
                    }
                    Course::Flying(trip) => trip.end_ms,
                    Course::Circling(circle) => circle.end_ms,
                    Course::Approaching {
                        approach: Some(approach),
                        ..
                    } => approach.end_ms(),
                    Course::Approaching { approach: None, .. } => *self.since.get(&vessel)?,
                    Course::Jumping {
                        emerges_ms: Some(at),
                        ..
                    } => *at,
                    _ => return None,
                };
                (at_ms <= through_ms).then_some((at_ms, due_tick, vessel))
            })
            .min();
        let ground_due = self
            .grounds
            .iter()
            .filter_map(|(&vessel, ground)| {
                let at = ground.deadline_tick()?;
                let at_ms = ground.deadline_ms()?;
                (at_ms <= through_ms).then_some((at_ms, at, vessel))
            })
            .min();
        let (at_ms, due_tick, vessel, ground) = match (flight_due, ground_due) {
            (Some((at, tick, vessel)), Some((ground_at, _, ground_vessel)))
                if (at, vessel) <= (ground_at, ground_vessel) =>
            {
                (at, tick, vessel, false)
            }
            (Some((at, tick, vessel)), _) => (at, tick, vessel, false),
            (None, Some((at, tick, vessel))) => (at, tick, vessel, true),
            (None, None) => return None,
        };
        let mut owed = if ground {
            self.next_avoidance(due_tick, around)?
        } else {
            self.owed(due_tick, vessel, around).ok()?
        };
        // The first tick that reaches the instant: nothing reacts to an event before it.
        owed.tick = u64::try_from(at_ms)
            .ok()?
            .div_ceil(u64::try_from(TICK_MS).ok()?);
        owed.fact.fields.insert("event_ms".into(), at_ms);
        Some(owed)
    }

    pub(crate) fn next_precise_deadline_ms(&self) -> Option<i64> {
        self.due
            .iter()
            .filter_map(|&(_, vessel)| match self.courses.get(&vessel)? {
                Course::Flying(trip) if let Some(manual) = trip.manual.as_ref() => {
                    manual.precise_deadline_ms(trip.departure_ms, self.braking_notice_ms)
                }
                Course::Flying(trip) => Some(trip.end_ms),
                Course::Circling(circle) => Some(circle.end_ms),
                Course::Approaching {
                    approach: Some(approach),
                    ..
                } => Some(approach.end_ms()),
                Course::Approaching { approach: None, .. } => self.since.get(&vessel).copied(),
                Course::Jumping { emerges_ms, .. } => *emerges_ms,
                _ => None,
            })
            .chain(self.grounds.values().filter_map(Ground::deadline_ms))
            .min()
    }

    /// Local recovery of flights reconstructed with an already elapsed deadline.
    /// Keeps the computed flight and lets its pending completion be recorded next tick.
    pub(crate) fn reschedule_overdue(&mut self, reached: u64) -> Vec<(u64, u64, u64, u64)> {
        let next = reached.saturating_add(1);
        let old: Vec<_> = self
            .due
            .iter()
            .copied()
            .filter(|(at, _)| *at <= reached)
            .collect();
        let mut repaired = Vec::new();
        for (at, vessel) in old {
            if let Some(Course::Flying(trip)) = self.courses.get(&vessel) {
                repaired.push((vessel.0, at, next, trip.destination.0));
                self.due.remove(&(at, vessel));
                self.due.insert((next, vessel));
            }
        }
        repaired
    }

    fn owed(
        &self,
        tick: u64,
        vessel: EntityId,
        around: &Around,
    ) -> Result<ComponentFact, FlightError> {
        let id = integer(vessel);
        if let Some(Course::Flying(trip)) = self.courses.get(&vessel)
            && let Some((name, fields)) = self.owed_by_hand(vessel, trip, around, tick)
        {
            return Ok(ComponentFact {
                tick,
                cause: trip.cause.clone(),
                fact: declared(name, fields),
            });
        }
        let mut version = VERSION;
        let (name, cause, fields) = match self.courses.get(&vessel) {
            Some(Course::Flying(trip)) if trip.runs_dry => {
                let (point, velocity) = trip.at(trip.end_ms)?;
                let fields = alloc::vec![
                    ("vessel_id", id),
                    ("dry_at", trip.end_ms),
                    ("burned", trip.fuel),
                    ("x", point.x_m),
                    ("y", point.y_m),
                    ("velocity_x", velocity.0),
                    ("velocity_y", velocity.1),
                ];
                (FLIGHT_EXHAUSTED, &trip.cause, fields)
            }
            Some(Course::Circling(circling)) => {
                let end = circling.drift_at(circling.end_ms)?;
                let fields = alloc::vec![
                    ("vessel_id", id),
                    ("dry_at", circling.end_ms),
                    ("burned", circling.fuel),
                    ("x", end.x_m),
                    ("y", end.y_m),
                    ("velocity_x", end.velocity_x_mm_s),
                    ("velocity_y", end.velocity_y_mm_s),
                ];
                (FLIGHT_EXHAUSTED, &circling.cause, fields)
            }
            Some(Course::Flying(trip))
                if let Some((overdrive_pct, emerges_at)) =
                    self.jump_after(vessel, trip, around, tick) =>
            {
                let mut fields = alloc::vec![
                    ("vessel_id", id),
                    ("destination", integer(trip.destination)),
                    ("emerges_at", emerges_at),
                    ("overdrive_pct", overdrive_pct),
                ];
                fields.extend(trip.jump_orbit.into_iter().flat_map(OrbitOrder::fields));
                (JUMP_STARTED, &trip.cause, fields)
            }
            Some(Course::Flying(trip)) if trip.clearance => {
                let fields = alloc::vec![
                    ("vessel_id", id),
                    ("arrived_at", trip.end_ms),
                    ("burned", trip.burned(trip.end_ms)?),
                ];
                (CLEARANCE_COMPLETED, &trip.cause, fields)
            }
            Some(Course::Flying(trip)) if trip.target.is_some() => {
                let fields = alloc::vec![
                    ("vessel_id", id),
                    ("target", integer(trip.destination)),
                    ("arrived_at", trip.end_ms),
                    ("burned", trip.burned(trip.end_ms)?),
                ];
                (RENDEZVOUS_COMPLETED, &trip.cause, fields)
            }
            Some(Course::Flying(trip)) => {
                let fields = alloc::vec![
                    ("vessel_id", id),
                    ("station", integer(trip.destination)),
                    ("arrived_at", trip.end_ms),
                    ("burned", trip.burned(trip.end_ms)?),
                ];
                (FLIGHT_ARRIVED, &trip.cause, fields)
            }
            // At the smallest free dock, or near the station (AD-T01 to AD-T03).
            Some(
                Course::Approaching { station, cause, .. }
                | Course::Holding {
                    station,
                    cause: Some(cause),
                },
            ) => {
                let mut fields = alloc::vec![("vessel_id", id), ("station", integer(*station))];
                let free = free_compatible_dock(vessel, *station, around);
                let turned_away = around.interceptions.turns_away(vessel, *station);
                match free.filter(|_| dockable(vessel, around) && !turned_away) {
                    Some(dock) => {
                        version = DOCKING_VERSION;
                        fields.push(("dock", i64::from(dock)));
                        (DOCKING_COMPLETED, cause, fields)
                    }
                    None => {
                        let reason = if !dockable(vessel, around) {
                            CLASS_NOT_DOCKABLE
                        } else if around.interceptions.is_silent(vessel) && turned_away {
                            TRANSPONDER_OFF
                        } else if turned_away {
                            NAVY_CHECK
                        } else {
                            NO_FREE_DOCK
                        };
                        fields.push(("reason", reason));
                        (HOLDING_STARTED, cause, fields)
                    }
                }
            }
            Some(Course::Jumping {
                destination, cause, ..
            }) => {
                let fields = alloc::vec![("vessel_id", id), ("station", integer(*destination))];
                (JUMP_EMERGED, cause, fields)
            }
            // Only a flight, a circle and an approach are due.
            _ => return Err(FlightError::NotMoored),
        };
        let mut fact = declared(name, fields);
        fact.fact.version = version;
        Ok(ComponentFact {
            tick,
            cause: cause.clone(),
            fact,
        })
    }

    /// The overdrive and the emergence of the jump that ends the braking `trip` of `vessel` at
    /// `tick`; none for any other flight, or when the propulsion was damaged meanwhile: the
    /// vessel is then left drifting.
    fn jump_after(
        &self,
        vessel: EntityId,
        trip: &Trip,
        around: &Around,
        tick: u64,
    ) -> Option<(i64, i64)> {
        let overdrive_pct = trip.jump_overdrive_pct?;
        if matches!(around.interceptions.damage(vessel, tick), Some((damage, _)) if damage.propulsion)
        {
            return None;
        }
        let order = JumpOrder {
            destination: trip.destination,
            overdrive_pct,
            orbit: trip.jump_orbit,
        };
        let (emerges_at, _) = self
            .plan_jump_at_ms(vessel, order, around, trip.end_ms)
            .ok()?;
        Some((overdrive_pct, i64::try_from(emerges_at).ok()?))
    }

    pub(crate) fn state(
        &self,
        vessel: EntityId,
        around: &Around,
    ) -> Result<VesselState, FlightError> {
        let vessel = Self::vessel(integer(vessel), around)?;
        Ok(match self.courses.get(&vessel) {
            Some(Course::Flying(trip)) => VesselState::InFlight {
                origin: trip.origin,
                destination: trip.destination,
            },
            Some(Course::Approaching { station, .. }) => {
                VesselState::Approaching { station: *station }
            }
            Some(Course::Holding { station, .. }) => VesselState::Holding { station: *station },
            Some(Course::Jumping { destination, .. }) => VesselState::Jumping {
                destination: *destination,
            },
            Some(Course::Orbiting(orbit)) => VesselState::Orbiting { place: orbit.place },
            Some(Course::Adrift(_) | Course::Beside { .. }) => VesselState::Adrift,
            Some(Course::Alongside { target, .. }) => VesselState::Alongside { target: *target },
            Some(Course::Circling(circling)) => VesselState::Circling {
                target: circling.target,
            },
            Some(Course::Towed { tug }) => VesselState::Towed { tug: *tug },
            None => VesselState::Moored {
                station: around
                    .entities
                    .moored_at(vessel)
                    .ok_or(FlightError::NotMoored)?,
            },
        })
    }

    pub(crate) fn destination(
        &self,
        vessel: EntityId,
        around: &Around,
    ) -> Result<Option<EntityId>, FlightError> {
        let vessel = Self::vessel(integer(vessel), around)?;
        Ok(self.destinations.get(&vessel).copied())
    }

    /// A vessel at a time it can be asked about: not before it entered its current state.
    fn asked(
        &self,
        vessel: EntityId,
        time_ms: i64,
        around: &Around,
    ) -> Result<EntityId, FlightError> {
        let vessel = Self::vessel(integer(vessel), around)?;
        if time_ms < self.since.get(&vessel).copied().unwrap_or(0) {
            return Err(FlightError::BadTime);
        }
        Ok(vessel)
    }

    /// Fuel on board at `time_ms`.
    pub(crate) fn fuel(
        &self,
        vessel: EntityId,
        time_ms: i64,
        around: &Around,
    ) -> Result<i64, FlightError> {
        let vessel = self.asked(vessel, time_ms, around)?;
        Ok(match self.courses.get(&vessel) {
            Some(Course::Flying(trip)) => {
                self.tank(vessel) - trip.burned(time_ms.min(trip.end_ms))?
            }
            Some(Course::Circling(circling)) => self.tank(vessel) - circling.burned(time_ms),
            _ => self.tank(vessel),
        })
    }

    /// The progress of the flight of a vessel at `time_ms`; `None` when it flies none.
    pub(crate) fn progress(
        &self,
        vessel: EntityId,
        time_ms: i64,
        around: &Around,
    ) -> Result<Option<FlightProgress>, FlightError> {
        let vessel = self.asked(vessel, time_ms, around)?;
        let Some(trip) = self.flown(vessel) else {
            return Ok(None);
        };
        let (position, velocity_mm_s) = trip.at(time_ms.min(trip.end_ms))?;
        let trajectory = &trip.trajectory;
        let arrival_ms = trip.departure_ms + trajectory.duration_ms;
        Ok(Some(FlightProgress {
            origin: trip.origin,
            destination: trip.destination,
            departure_ms: trip.departure_ms,
            acceleration_mm_s2: Some(trip.acceleration_mm_s2),
            switch_at_ms: trip.departure_ms + trajectory.braking_ms()?,
            arrival_ms,
            end_ms: trip.end_ms,
            runs_dry: trip.runs_dry,
            departure_point: trip.at(trip.departure_ms)?.0,
            arrival_point: trip.at(arrival_ms)?.0,
            position,
            velocity_mm_s,
            legs: trajectory.legs(trip.departure_ms)?,
            departure_fuel: trip.fuel,
            end_fuel: trip.fuel - trip.burned(trip.end_ms)?,
            clearance: trip.clearance,
            braking: trip.jump_overdrive_pct.is_some(),
            emerged: false,
            assisted: trip.assisted,
            manual: Self::thrust_shown(trip, time_ms, around)?,
        }))
    }

    /// The approach under way of a vessel after a jump, as a flight that burns nothing from the
    /// limit of the control zone; `None` outside one.
    pub(crate) fn approach(
        &self,
        vessel: EntityId,
        time_ms: i64,
        around: &Around,
    ) -> Result<Option<FlightProgress>, FlightError> {
        let vessel = self.asked(vessel, time_ms, around)?;
        let (station, approach) = match self.courses.get(&vessel) {
            Some(Course::Approaching {
                station,
                approach: Some(approach),
                ..
            })
            | Some(Course::Orbiting(Orbit {
                place: station,
                approach: Some(approach),
                ..
            })) => (station, approach),
            _ => return Ok(None),
        };
        let (start_ms, end_ms) = (approach.start_ms, approach.end_ms());
        if time_ms >= end_ms {
            return Ok(None);
        }
        let (position, velocity_mm_s) = approach.at(time_ms)?;
        let fuel = self.fuel(vessel, time_ms, around)?;
        Ok(Some(FlightProgress {
            origin: approach.from,
            destination: *station,
            departure_ms: start_ms,
            acceleration_mm_s2: None,
            switch_at_ms: start_ms + approach.trajectory.braking_ms()?,
            arrival_ms: end_ms,
            end_ms,
            runs_dry: false,
            departure_point: approach.at(start_ms)?.0,
            arrival_point: approach.at(end_ms)?.0,
            position,
            velocity_mm_s,
            legs: approach.trajectory.legs(start_ms)?,
            departure_fuel: fuel,
            end_fuel: fuel,
            clearance: false,
            braking: false,
            emerged: true,
            assisted: false,
            manual: None,
        }))
    }

    /// The engines and tank of a vessel at `time_ms`.
    pub(crate) fn propulsion(
        &self,
        vessel: EntityId,
        time_ms: i64,
        around: &Around,
    ) -> Result<Propulsion, FlightError> {
        let names = self.names()?;
        let cargo = around.cargo;
        Ok(Propulsion {
            fuel: self.fuel(vessel, time_ms, around)?,
            tank_capacity: cargo.vessel_property(vessel, &names.tank_capacity)?,
            fuel_flow: cargo.vessel_property(vessel, &names.fuel_flow)?,
        })
    }

    /// The flight that moves a vessel: its own, or that of its tug.
    fn flown(&self, vessel: EntityId) -> Option<&Trip> {
        match self.courses.get(&vessel)? {
            Course::Flying(trip) => Some(trip),
            Course::Towed { tug } => self.flown(*tug),
            _ => None,
        }
    }

    /// Where a vessel stands at `time_ms`, in the common plane.
    /// The vessels not moored: those with a course.
    pub(crate) fn underway(&self) -> impl Iterator<Item = EntityId> + '_ {
        self.courses.keys().copied()
    }

    /// The place a vessel that has stopped is near: the station it holds at, or the one its last
    /// flight left.
    pub(crate) fn near(&self, vessel: EntityId) -> Option<EntityId> {
        match self.courses.get(&vessel)? {
            Course::Holding { station, .. } => Some(*station),
            Course::Adrift(drift) | Course::Alongside { drift, .. } => Some(drift.from),
            Course::Orbiting(orbit) => Some(orbit.place),
            Course::Beside { station } => Some(*station),
            Course::Circling(circling) => Some(circling.centre.from),
            _ => None,
        }
    }

    /// Whether `vessel` has a course: not moored.
    pub(crate) fn is_underway(&self, vessel: EntityId) -> bool {
        self.courses.contains_key(&vessel)
    }

    pub(crate) fn position(
        &self,
        vessel: EntityId,
        time_ms: i64,
        around: &Around,
    ) -> Result<OrbitalPoint, FlightError> {
        let vessel = self.asked(vessel, time_ms, around)?;
        if let Some(trip) = self.flown(vessel) {
            return Ok(trip.at(time_ms.min(trip.end_ms))?.0);
        }
        let station = match self.courses.get(&vessel) {
            Some(Course::Adrift(drift) | Course::Alongside { drift, .. }) => {
                return drift.at(time_ms);
            }
            Some(Course::Approaching {
                approach: Some(approach),
                ..
            }) if time_ms < approach.end_ms() => return Ok(approach.at(time_ms)?.0),
            Some(Course::Circling(circling)) => return circling.at(time_ms),
            Some(Course::Beside { station }) => {
                return Drift::beside(*station, time_ms, around)?.at(time_ms);
            }
            Some(Course::Orbiting(orbit)) => {
                let at = orbit.motion(time_ms, around)?.position_nm;
                return Ok(OrbitalPoint {
                    x_m: whole(at[0], NM_PER_M)?,
                    y_m: whole(at[1], NM_PER_M)?,
                });
            }
            Some(Course::Approaching { station, .. } | Course::Holding { station, .. }) => *station,
            // In a jump, a vessel is nowhere to be seen.
            Some(Course::Jumping { .. }) => return Err(FlightError::NotMoored),
            // A vessel in flight or towed was answered above.
            Some(Course::Flying(_) | Course::Towed { .. }) | None => around
                .entities
                .moored_at(vessel)
                .ok_or(FlightError::NotMoored)?,
        };
        let place = (station, around.entities.known().get(&station).copied());
        Ok(around.space.position(place, time_ms)?)
    }
}

/// The consumption of a flight under constant acceleration: the fuel flow of the vessel at the
/// highest acceleration, in proportion to the acceleration chosen.
struct Burn {
    acceleration_mm_s2: i64,
    limit_mm_s2: i64,
    fuel_flow_g_s: i64,
}

impl Burn {
    /// Grams-millimetres per second squared-milliseconds burned over `flown_ms`: a kilogram
    /// is this over `divisor`.
    fn product(&self, flown_ms: i64) -> u128 {
        u128::from(self.fuel_flow_g_s.unsigned_abs())
            * u128::from(self.acceleration_mm_s2.unsigned_abs())
            * u128::from(flown_ms.unsigned_abs())
    }

    /// The product of one kilogram: limit * 10^6 (g/s over ms).
    fn divisor(&self) -> u128 {
        u128::from(self.limit_mm_s2.unsigned_abs()) * 1_000_000
    }

    /// Whole kilograms burned over `flown_ms`, rounded up.
    fn kilograms(&self, flown_ms: i64) -> u128 {
        self.product(flown_ms).div_ceil(self.divisor())
    }

    fn exceeds(&self, flown_ms: i64, fuel: i64) -> bool {
        self.product(flown_ms) > u128::from(fuel.unsigned_abs()) * self.divisor()
    }

    /// The first millisecond at which a positive `fuel` is burned, within a flight that burns
    /// more than it.
    fn dry_after(&self, fuel: i64) -> i64 {
        let rate = u128::from(self.fuel_flow_g_s.unsigned_abs())
            * u128::from(self.acceleration_mm_s2.unsigned_abs());
        let wanted = u128::from(fuel.unsigned_abs()) * self.divisor();
        i64::try_from(wanted.div_ceil(rate.max(1))).unwrap_or(i64::MAX)
    }
}

/// How a vessel of the world goes from a station to another: at which acceleration it flies, or
/// clears the station before it jumps.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Passage {
    pub acceleration: i64,
    pub duration_ms: i64,
    pub jumps: bool,
}

/// The legs already computed for one departure tick, by origin, destination and acceleration: how
/// long each lasts, and thrusts at that acceleration. Many vessels of one class compare the same
/// ones.
pub(crate) type Legs = BTreeMap<(EntityId, EntityId, i64), Option<(i64, i64)>>;

/// The world time of a tick.
fn time_of(tick: u64) -> Result<i64, FlightError> {
    i64::try_from(tick)
        .ok()
        .and_then(|tick| tick.checked_mul(TICK_MS))
        .ok_or(FlightError::Overflow)
}

/// What a flight is planned from: where it goes, the consumption, the fuel and when it starts.
struct Leg<'a> {
    /// A station, or the vessel a rendezvous joins.
    vessel_to: EntityId,
    burn: Burn,
    fuel: i64,
    tick: u64,
    /// The programming fact; empty for a flight only examined.
    cause: &'a str,
}

impl Trip {
    /// The flight along a trajectory, up to its end.
    fn new(
        origin: EntityId,
        target: Option<Drift>,
        trajectory: Trajectory,
        departure_ms: i64,
        leg: &Leg,
    ) -> Result<Self, FlightError> {
        let trip = Trip {
            cause: leg.cause.to_string(),
            origin,
            destination: leg.vessel_to,
            target,
            pursuit: false,
            beside: false,
            towed: None,
            assisted: false,
            clearance: false,
            jump_overdrive_pct: None,
            jump_orbit: None,
            manual: None,
            departure_ms,
            trajectory,
            acceleration_mm_s2: leg.burn.acceleration_mm_s2,
            fuel_flow_g_s: leg.burn.fuel_flow_g_s,
            limit_mm_s2: leg.burn.limit_mm_s2,
            fuel: leg.fuel,
            end_ms: departure_ms,
            runs_dry: false,
        };
        trip.ended(&leg.burn)
    }

    /// The drift the vessel would take if its thrust stopped at `time_ms`.
    fn drift_at(&self, time_ms: i64) -> Result<Drift, FlightError> {
        let (point, velocity) = self.at(time_ms)?;
        Ok(Drift {
            start_ms: time_ms,
            from: self.origin,
            x_m: point.x_m,
            y_m: point.y_m,
            velocity_x_mm_s: velocity.0,
            velocity_y_mm_s: velocity.1,
        })
    }

    /// The tick at which the engine writes the end of a flight that started at `tick`.
    fn reached_after(&self, tick: u64) -> Option<u64> {
        let reached = u64::try_from((self.end_ms - 1).div_euclid(TICK_MS) + 1).ok()?;
        Some(reached.max(tick.saturating_add(1)))
    }

    /// The trip with its end: the arrival, or the moment the tank runs dry. What the engine
    /// will write at the end is computed now: a result out of an integer refuses the
    /// programming, never the deadline.
    fn ended(mut self, burn: &Burn) -> Result<Self, FlightError> {
        let duration_ms = self.trajectory.duration_ms;
        let thrust = self
            .trajectory
            .thrust_ms(duration_ms, burn.acceleration_mm_s2);
        self.runs_dry = burn.exceeds(thrust, self.fuel);
        let flown_ms = if self.runs_dry {
            self.trajectory
                .burned_after(burn.dry_after(self.fuel), burn.acceleration_mm_s2)
        } else {
            duration_ms
        };
        self.end_ms = self
            .departure_ms
            .checked_add(flown_ms)
            .ok_or(FlightError::Overflow)?;
        if self.runs_dry {
            self.at(self.end_ms)?;
        }
        self.burned(self.end_ms)?;
        Ok(self)
    }

    /// Whole kilograms burned at a time of the flight, rounded up, within the tank.
    fn burned(&self, time_ms: i64) -> Result<i64, FlightError> {
        if self.runs_dry && time_ms >= self.end_ms {
            return Ok(self.fuel);
        }
        Ok(i64::try_from(self.kilograms(time_ms - self.departure_ms))
            .map_err(|_| FlightError::Overflow)?
            .min(self.fuel))
    }

    /// Whole kilograms the first `flown_ms` of the trajectory burn, rounded up, whatever the tank.
    fn kilograms(&self, flown_ms: i64) -> u128 {
        let thrust_ms = self.trajectory.thrust_ms(flown_ms, self.acceleration_mm_s2);
        self.burn().kilograms(thrust_ms)
    }

    /// The consumption this flight was fixed with.
    fn burn(&self) -> Burn {
        Burn {
            acceleration_mm_s2: self.acceleration_mm_s2,
            limit_mm_s2: self.limit_mm_s2,
            fuel_flow_g_s: self.fuel_flow_g_s,
        }
    }

    /// Position, and velocity as (x, y) in mm/s, at a time of the flight.
    fn at(&self, time_ms: i64) -> Result<(OrbitalPoint, (i64, i64)), FlightError> {
        Ok(self.trajectory.at(time_ms - self.departure_ms)?)
    }
}

impl Drift {
    /// The line a vessel beside a station leaves it on at `time_ms`.
    fn beside(station: EntityId, time_ms: i64, around: &Around) -> Result<Self, FlightError> {
        let place = (station, around.entities.known().get(&station).copied());
        Self::along(
            station,
            time_ms,
            &around.space.motion_beside(place, time_ms)?,
        )
    }

    /// Whether it meets no body for `CLEAR_DRIFT_MS`.
    fn is_clear(&self, around: &Around) -> Result<bool, FlightError> {
        let near = (self.from, around.entities.known().get(&self.from).copied());
        let line = Trajectory::under(self.motion(self.start_ms)?, [0, 0], CLEAR_DRIFT_MS);
        Ok(around.space.is_clear(near, &line, self.start_ms)?)
    }

    /// The straight line from a position at a velocity, at `time_ms`.
    fn along(from: EntityId, time_ms: i64, motion: &Motion) -> Result<Self, FlightError> {
        Ok(Self {
            start_ms: time_ms,
            from,
            x_m: whole(motion.position_nm[0], NM_PER_M)?,
            y_m: whole(motion.position_nm[1], NM_PER_M)?,
            velocity_x_mm_s: motion.velocity_um_s[0] / 1_000,
            velocity_y_mm_s: motion.velocity_um_s[1] / 1_000,
        })
    }

    /// Where it will be and how fast, as a trajectory aims at it.
    fn motion(&self, time_ms: i64) -> Result<Motion, SpaceError> {
        let elapsed = i128::from(time_ms - self.start_ms);
        let (mut position_nm, mut velocity_um_s) = ([0i128; 2], [0i64; 2]);
        let from = [self.x_m, self.y_m];
        let velocity = [self.velocity_x_mm_s, self.velocity_y_mm_s];
        for axis in 0..2 {
            // mm/s times ms is a micrometre: a thousand nanometres.
            position_nm[axis] = i128::from(velocity[axis])
                .checked_mul(elapsed)
                .and_then(|um| um.checked_mul(1_000))
                .and_then(|nm| nm.checked_add(i128::from(from[axis]) * 1_000_000_000))
                .ok_or(SpaceError::Overflow)?;
            velocity_um_s[axis] = velocity[axis]
                .checked_mul(1_000)
                .ok_or(SpaceError::Overflow)?;
        }
        Ok(Motion {
            position_nm,
            velocity_um_s,
        })
    }

    fn at(&self, time_ms: i64) -> Result<OrbitalPoint, FlightError> {
        let [x_m, y_m] = self.motion(time_ms)?.position_nm;
        Ok(OrbitalPoint {
            x_m: whole(x_m, NM_PER_M)?,
            y_m: whole(y_m, NM_PER_M)?,
        })
    }
}

/// What a jump of `length_m` at `overdrive_pct` spends from the reserve, in metres
/// (specs/noyau/saut-et-emergence.md, rules 3 and 4): rounded up.
fn jump_cost(length_m: i64, overdrive_pct: i64) -> i128 {
    (i128::from(length_m) * i128::from(overdrive_pct) + 99) / 100
}

/// The acceleration of a clearance over `reach_m` metres, in mm/s²: at most `chosen`, lowered
/// so that the clearance lasts at least `CLEARANCE_MS`; accelerating then braking takes
/// 2 * sqrt(reach / a).
fn clearance_acceleration(reach_m: i128, chosen: i64) -> i64 {
    let gentle = 4_000_000_000 * reach_m / i128::from(CLEARANCE_MS).pow(2);
    chosen.min(i64::try_from(gentle).unwrap_or(i64::MAX)).max(1)
}

/// The acceleration that brings a clearance longer than `CLEARANCE_MS` back to it, at most
/// `chosen`: a way takes a time that goes as the inverse of the square root of the thrust.
fn quickened(trip: &Trip, chosen: i64) -> i64 {
    let longer = i128::from(trip.trajectory.duration_ms.max(CLEARANCE_MS)).pow(2);
    let wanted = i128::from(trip.acceleration_mm_s2) * longer / i128::from(CLEARANCE_MS).pow(2);
    chosen.min(i64::try_from(wanted).unwrap_or(i64::MAX))
}

/// How long a jump of `length_m` at `overdrive_pct` lasts, in milliseconds, rounded up
/// (specs/noyau/saut-et-emergence.md, rule 4).
fn jump_duration_ms(length_m: i64, overdrive_pct: i64) -> i128 {
    // metres × 1000 × 100 ÷ (m/s × percent) is a millisecond.
    let speed = i128::from(JUMP_SPEED_M_S) * i128::from(overdrive_pct);
    (i128::from(length_m) * 100_000 + speed - 1) / speed
}

#[cfg(test)]
mod jump_overdrive_tests {
    use super::{jump_cost, jump_duration_ms};

    const AU_M: i64 = 149_597_870_700;

    /// SE-10: Earth to Ceres, 2.8 astronomical units, lasts 7 real minutes (2.8 game hours)
    /// at overdrive 1 and half as long at overdrive 2, spending twice the reserve.
    #[test]
    fn se_t08_the_overdrive_halves_the_transit() {
        let length = 28 * AU_M / 10;
        let slow = jump_duration_ms(length, 100);
        let fast = jump_duration_ms(length, 200);
        assert!((slow - 2 * 3_600_000 - 48 * 60_000).abs() < 1_000, "{slow}");
        assert!((slow - 2 * fast).abs() <= 1);
        assert_eq!(jump_cost(length, 200), 2 * i128::from(length));
        assert_eq!(jump_cost(length, 150), i128::from(length) * 3 / 2);
    }
}
