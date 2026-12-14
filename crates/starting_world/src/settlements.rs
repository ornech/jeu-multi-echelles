//! The establishments of the starting world as the port plans read them
//! (`specs/noyau/plans-des-lieux.md`, section 3).

use crate::{LoadError, Position, Sources, read_places, read_states};

/// One establishment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settlement {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub population: i64,
    /// None: the establishment has no dock.
    pub docks: Option<i64>,
    /// Whether it stands on the surface of its body.
    pub on_ground: bool,
    /// The name of the organisation controlling the place: its state, or its council.
    pub authority: Option<String>,
    pub under_state: bool,
}

/// The establishments of the sources, in the order of their file.
pub fn settlements(src: &Sources) -> Result<Vec<Settlement>, LoadError> {
    let places = read_places(src)?;
    let states = read_states(src, &places)?;
    Ok(places
        .establishments
        .into_iter()
        .map(|place| {
            let state = place
                .state
                .as_ref()
                .and_then(|id| states.states.iter().find(|s| &s.id == id));
            let council = place
                .council
                .as_ref()
                .and_then(|id| states.councils.iter().find(|c| &c.id == id));
            Settlement {
                on_ground: matches!(place.position, Position::Ground { .. }),
                authority: state
                    .map(|s| s.name.clone())
                    .or_else(|| council.map(|c| c.name.clone())),
                under_state: state.is_some(),
                id: place.id,
                name: place.name,
                kind: place.kind,
                population: place.population,
                docks: place.docks,
            }
        })
        .collect())
}
