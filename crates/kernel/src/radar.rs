//! The onboard radar (`specs/noyau/radar-de-bord.md`): the vessels in flight a character sees from
//! the viewing room of its vessel. An image is computed, never recorded. No room genre nor range
//! is written here: the radar convention gives them.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use serde::Serialize;

use crate::fact::{EntityId, Fact, FactPayload};
use crate::market::as_pairs;
use crate::space::OrbitalPoint;

/// What the radar shows a character (section 3.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RadarImage {
    /// The character is not in a room of the viewing genre.
    Unavailable,
    /// Its vessel is moored (RB5).
    Off,
    On {
        blips: Vec<Blip>,
    },
}

/// A vessel seen: where it is from the vessel of the character, its class and its registration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blip {
    pub dx_m: i64,
    pub dy_m: i64,
    /// Label key of its class.
    pub vessel_class: String,
    pub registration: String,
    /// The band known to attack with it, if any.
    pub band: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Convention {
    viewing_genre: String,
    range_m: u64,
}

/// The radar convention and the registration of each vessel.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Radar {
    convention: Option<Convention>,
    #[serde(serialize_with = "as_pairs")]
    registrations: BTreeMap<EntityId, String>,
}

/// A vessel the image may show: its position, its class key and its registration.
pub(crate) struct Seen<'a> {
    pub vessel: EntityId,
    pub at: OrbitalPoint,
    pub vessel_class: &'a str,
    pub band: &'a str,
    /// Its transponder is off: only its echo shows.
    pub(crate) mute: bool,
}

impl Radar {
    pub(crate) fn registration_of(&self, vessel: EntityId) -> Option<&str> {
        self.registrations.get(&vessel).map(String::as_str)
    }

    pub(crate) fn is_unused(&self) -> bool {
        self.convention.is_none() && self.registrations.is_empty()
    }

    pub(crate) fn follow(&mut self, fact: &Fact) {
        match fact.payload() {
            FactPayload::RadarConventionDefined {
                viewing_genre,
                range_m,
                ..
            } => {
                self.convention = Some(Convention {
                    viewing_genre: viewing_genre.clone(),
                    range_m: *range_m,
                });
            }
            FactPayload::VesselRegistrationCompleted {
                vessel,
                permanent_identity,
                ..
            } => {
                self.registrations
                    .insert(*vessel, permanent_identity.clone());
            }
            _ => {}
        }
    }

    /// The genre of the room the radar is seen from.
    pub(crate) fn viewing_genre(&self) -> Option<&str> {
        self.convention.as_ref().map(|c| c.viewing_genre.as_str())
    }

    /// Whether `at` is within range of a radar at `from`.
    pub(crate) fn reaches(&self, from: OrbitalPoint, at: OrbitalPoint) -> bool {
        let reach = self
            .convention
            .as_ref()
            .map_or(0, |convention| u128::from(convention.range_m).pow(2));
        squared_distance(from, at) <= reach
    }

    /// The image from a vessel at `from`: every other vessel of `others` within range, nearest
    /// first, then by registration. Distances are compared squared, on 128 bits.
    pub(crate) fn image<'a>(
        &self,
        own: EntityId,
        from: OrbitalPoint,
        others: impl Iterator<Item = Seen<'a>>,
    ) -> Vec<Blip> {
        let Some(convention) = self.convention.as_ref() else {
            return Vec::new();
        };
        let range = u128::from(convention.range_m);
        let reach = range * range;
        let mut seen: Vec<(u128, Blip)> = others
            .filter(|s| s.vessel != own)
            .filter_map(|s| {
                let dx = i128::from(s.at.x_m) - i128::from(from.x_m);
                let dy = i128::from(s.at.y_m) - i128::from(from.y_m);
                let squared = squared_distance(from, s.at);
                (squared <= reach).then(|| {
                    (
                        squared,
                        Blip {
                            dx_m: metres(dx),
                            dy_m: metres(dy),
                            vessel_class: if s.mute { "" } else { s.vessel_class }.into(),
                            registration: self
                                .registrations
                                .get(&s.vessel)
                                .filter(|_| !s.mute)
                                .cloned()
                                .unwrap_or_default(),
                            band: if s.mute { "" } else { s.band }.into(),
                        },
                    )
                })
            })
            .collect();
        seen.sort_by(|(a, x), (b, y)| a.cmp(b).then_with(|| x.registration.cmp(&y.registration)));
        seen.into_iter().map(|(_, blip)| blip).collect()
    }
}

/// A difference of two positions, held on 64 bits: beyond, it is clamped.
fn metres(d: i128) -> i64 {
    i64::try_from(d).unwrap_or(if d < 0 { i64::MIN } else { i64::MAX })
}

/// Each square is below 2^128; their sum saturates, and is then out of range.
fn squared_distance(from: OrbitalPoint, at: OrbitalPoint) -> u128 {
    let square = |a: i64, b: i64| (i128::from(a) - i128::from(b)).unsigned_abs().pow(2);
    square(at.x_m, from.x_m).saturating_add(square(at.y_m, from.y_m))
}
