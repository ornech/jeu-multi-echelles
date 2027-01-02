//! The pilot's image (`specs/noyau/vue-pilote.md`, section 3.3): where the vessel of a character
//! seated at the viewing room stands, how fast it goes and the flight it flies. An image is
//! computed, never recorded; it carries no entity identifier.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use crate::space::OrbitalPoint;

/// What the pilot view shows a character.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PilotView {
    /// The character is not in a room of the viewing genre (same condition as the radar).
    Unavailable,
    On(Box<PilotImage>),
}

/// The vessel of the character at the time asked about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PilotImage {
    /// Label key of the central body around which the vessel stands; `None` when no
    /// establishment nor flight places it.
    pub frame: Option<String>,
    /// Where the vessel stands around that central body, in the common plane.
    pub position: OrbitalPoint,
    /// (x, y) in mm/s; zero out of a flight.
    pub velocity_mm_s: (i64, i64),
    pub flight: Option<PilotFlight>,
    /// When a vessel nobody steers is braked off the ground, once announced
    /// (specs/noyau/pilotage-auto-manuel.md, section 4.5).
    pub ground_ms: Option<i64>,
    /// `None` when the class of the vessel lacks a property of the convention of the flight
    /// (specs/noyau/mfd-pilote.md, section 3.1).
    pub vessel: Option<PilotVessel>,
    /// The establishment left and the one reached, seen from the vessel.
    pub establishments: Vec<PilotEstablishment>,
}

/// What shows of an establishment from outside (specs/noyau/vue-pilote.md, section 3.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PilotEstablishment {
    pub name: String,
    pub inhabitants: i64,
    pub docks: u32,
    /// Label key of each good in store and its quantity, by ascending identifier of the good.
    pub stocks: Vec<(String, i64)>,
}

/// The destination of a vessel under way, reached by its engines or by a jump
/// (specs/noyau/saut-et-emergence.md, rule 1 bis).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PilotDestination {
    pub name: String,
    /// Length of the jump there, in metres.
    pub length_m: i64,
    /// What stands on the line there: label key of a body, or name of a station.
    pub obstacle: Option<String>,
}

/// The vessel of the character: what PROP and DATA show. Masses, thrust and speeds in the
/// units of the convention of the flight (kg, N, m/s).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PilotVessel {
    /// Proper noun (world data, not translated) and label key of the class.
    pub name: String,
    pub class: String,
    pub fuel: i64,
    pub tank_capacity: i64,
    pub fuel_flow: i64,
    /// By ascending identifier.
    pub containers: Vec<PilotContainer>,
    /// Label key of each module model aboard, and how many.
    pub modules: Vec<(String, u32)>,
    /// Name of the station where the vessel is moored or holding (ordre-de-depart.md, 3.3).
    pub berth: Option<String>,
    /// Whether the vessel waits near `berth` instead of being moored there.
    pub holding: bool,
    /// The highest acceleration a departure order may ask, mm/s².
    pub max_acceleration: Option<i64>,
    /// Jump reserve at the time of the view and its capacity, in metres
    /// (specs/noyau/saut-et-emergence.md, rule 3).
    pub jump_reserve: i64,
    pub jump_reserve_capacity: i64,
    /// Why a jump would be refused, whatever its destination; `None` when nothing holds it back.
    pub jump_hold: Option<&'static str>,
    /// Where the vessel under way is bound for; none at a berth.
    pub destination: Option<PilotDestination>,
    /// The circle it travels around a body, even before it reaches it.
    pub orbit: Option<PilotOrbit>,
    /// The circle it travels around a vessel under thrust, from its first lap.
    pub circle: Option<PilotCircle>,
    /// The jump under way (specs/noyau/mfd-nav.md, section 3.5).
    pub jump: Option<PilotJump>,
    /// Propulsion engines installed aboard, by definition identifier.
    pub propulsion: Vec<PropulsionEngineView>,
    /// The vessels of the other players around the same central body, nearest first.
    pub links: Vec<crate::kernel::VesselLink>,
    /// The tanker the vessel may ask for in flight, or the one that comes.
    pub refuel: Option<crate::kernel::RefuelView>,
}

/// The circle a vessel travels around a body (specs/noyau/mise-en-orbite.md, section 3.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PilotOrbit {
    /// Label key of the body.
    pub body: String,
    pub altitude_m: i64,
    /// When the vessel is on the circle, and where from the centre of the body.
    pub start_ms: i64,
    pub x_m: i64,
    pub y_m: i64,
    /// Negative for a retrograde orbit.
    pub mean_motion_ndeg_per_day: i64,
}

/// The circle a vessel holds around the one it joined, under the thrust of its engines
/// (specs/noyau/rendez-vous.md, section 3.4 ter).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PilotCircle {
    /// The vessel it goes around; empty when it has none.
    pub registration: String,
    pub name: String,
    pub start_ms: i64,
    /// Where the centre is at `start_ms`, and its constant velocity as (x, y) in mm/s.
    pub centre: crate::space::OrbitalPoint,
    pub centre_velocity_mm_s: (i64, i64),
    /// The circle starts along the x axis; the first lap widens up to it.
    pub radius_m: i64,
    pub mean_motion_ndeg_per_day: i64,
    pub lap_ms: i64,
    pub acceleration_mm_s2: i64,
    /// When the tank runs dry.
    pub dry_ms: i64,
}

/// A jump under way: when it started and when the vessel emerges, world milliseconds, and the
/// name of its destination.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PilotJump {
    pub started_ms: i64,
    pub emerges_ms: i64,
    pub to: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PropulsionEngineView {
    pub engine: String,
    pub designation: String,
    pub levels: Vec<PropulsionLevelView>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PropulsionLevelView {
    pub key: String,
    pub order: u32,
    pub setpoint: i64,
}
/// A container of the hold: what it carries, what it can, and for whom.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PilotContainer {
    /// Entity identifier used by cargo intents.
    pub id: u64,
    pub quantity: i64,
    pub capacity: i64,
    /// Class code of the content, absent while empty.
    pub good: Option<i64>,
    /// Name of the establishment the content goes to; `None` while empty.
    pub recipient: Option<String>,
}

/// The flight under way: names of the establishments, world times and arrival point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PilotFlight {
    pub from: String,
    pub to: String,
    pub departure_ms: i64,
    /// When the vessel turns over to brake for good.
    pub switch_at_ms: i64,
    pub arrival_ms: i64,
    pub runs_dry: bool,
    pub arrival: OrbitalPoint,
    /// Label keys of the bodies of the departure and of the arrival.
    pub from_body: Option<String>,
    pub to_body: Option<String>,
    /// The arrival, or the time the vessel runs dry.
    pub end_ms: i64,
    pub departure: OrbitalPoint,
    /// The whole way, one stretch of even thrust after the other: with it the client retraces
    /// the flight.
    pub legs: Vec<crate::trajectory::FlightLeg>,
    pub departure_fuel: i64,
    /// Fuel left at `end_ms`.
    pub end_fuel: i64,
    /// A clearance before a jump: `to` is the station of the jump, `arrival` the drift point
    /// (specs/noyau/mfd-nav.md, section 3.5).
    pub clearance: bool,
    /// The thrust commanded by hand; the times of the plan mean nothing then.
    pub manual: Option<crate::flight::ManualThrust>,
    /// A clearance that brakes a vessel already launched: the jump starts at its end.
    pub braking: bool,
    /// The approach after a jump: the vessel has just emerged where the flight starts.
    pub emerged: bool,
    /// A tug keeps the vessel off the ground and brings it to its destination.
    pub assisted: bool,
    /// Local diagnostic profile used to construct this projection.
    pub ground_profile_id: String,
    pub ground_clearance_percent: i128,
    pub braking_distance_m: i128,
    pub final_distance_m: i128,
    pub held_thrust_tenths: i128,
    /// Full local diagnostic configuration observed when the flight is first projected.
    pub ground_profile_snapshot: GroundProfileSnapshot,
}

/// Route parameters for diagnostic capture. They do not form part of the world facts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroundProfileSnapshot {
    pub id: String,
    pub ground_clearance_percent: i128,
    pub rise_duration_ms: i64,
    pub departure_climb_ratio: i128,
    pub arrival_descent_ratio: i128,
    pub held_thrust_tenths: i128,
    pub fold_share: i64,
    pub longest_fold_ms: i64,
    pub braking_distance_nm: i128,
    pub final_distance_nm: i128,
    pub final_entry_speed_um_s: i128,
    pub final_step_count: i128,
}
