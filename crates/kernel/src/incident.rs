//! Local response to an observed injury. The place supplies surveillance and the
//! organization supplies its response. This assessment does not invent an observation.

use alloc::string::String;
use serde::{Deserialize, Serialize};

/// Data for one place, resolved from its controlling organization and local equipment.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct IncidentContext {
    pub place: String,
    pub controlling_organization: String,
    pub camera_active: bool,
    pub camera_alarm: bool,
    pub response: LocalResponse,
    pub informed_public: Option<String>,
}

/// A response available to the organization. Names are actor identifiers in data.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LocalResponse {
    None,
    Dispatch { actor: String },
    Personal { actor: String },
}

/// Evidence available to local actors, independent of the injury's true author.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IncidentObservation {
    pub camera_saw_injury: bool,
    pub witness_saw_injury: bool,
    pub attacker_identified: bool,
}

/// Potential actions, not a global crime or reputation score.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IncidentResponse {
    pub alarm: bool,
    pub mobilized_actor: Option<String>,
    pub informed_public: Option<String>,
}

/// Assess an injury using only what local actors could observe. An inactive camera
/// cannot supply evidence, and no response or reputation change follows an unseen event.
pub fn assess_injury(place: &IncidentContext, seen: IncidentObservation) -> IncidentResponse {
    let camera = place.camera_active && seen.camera_saw_injury;
    let observed = camera || seen.witness_saw_injury;
    let identified = observed && seen.attacker_identified;
    let mobilized_actor = if observed {
        match &place.response {
            LocalResponse::None => None,
            LocalResponse::Dispatch { actor } | LocalResponse::Personal { actor } => {
                Some(actor.clone())
            }
        }
    } else {
        None
    };
    IncidentResponse {
        alarm: camera && place.camera_alarm,
        mobilized_actor,
        informed_public: if identified {
            place.informed_public.clone()
        } else {
            None
        },
    }
}
