//! Where the value of a message parameter of a robot protocol comes from.
//! The protocol itself is data of a robot model version, carried by
//! `robot.model_version.defined` (`docs/decisions/2026-11-22-consignation-reactive-du-robot.md`).

use serde::{Deserialize, Serialize};

/// Where the value of a message parameter comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParamSource {
    /// The `base` field of the fact payload.
    Base,
    /// The tick of the fact.
    Tick,
    /// The integer field of the fact payload named like the parameter, in decimal
    /// (specs/noyau/logbook-du-trajet.md, LT-3).
    Payload,
}
