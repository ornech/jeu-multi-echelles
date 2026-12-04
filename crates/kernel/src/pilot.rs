//! The pilot's image (`specs/noyau/vue-pilote.md`, section 3.3): where the vessel of a character
//! seated at the viewing room stands, how fast it goes and the flight it flies. An image is
//! computed, never recorded; it carries no entity identifier.

use alloc::string::String;

use crate::space::OrbitalPoint;

/// What the pilot view shows a character.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PilotView {
    /// The character is not in a room of the viewing genre (same condition as the radar).
    Unavailable,
    On(PilotImage),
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
}

/// The flight under way: names of the establishments, world times and arrival point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PilotFlight {
    pub from: String,
    pub to: String,
    pub departure_ms: i64,
    pub switch_at_ms: i64,
    pub arrival_ms: i64,
    pub runs_dry: bool,
    pub arrival: OrbitalPoint,
}
