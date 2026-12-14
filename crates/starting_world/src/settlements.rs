//! The establishments of the starting world as the port plans read them
//! (`specs/noyau/plans-des-lieux.md`, section 3).

use crate::{LoadError, Position, Sources, read_places};

/// One establishment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settlement {
    pub id: String,
    pub name: String,
    pub population: i64,
    /// None: the establishment has no dock.
    pub docks: Option<i64>,
    /// Whether it stands on the surface of its body.
    pub on_ground: bool,
}

/// The establishments of the sources, in the order of their file.
pub fn settlements(src: &Sources) -> Result<Vec<Settlement>, LoadError> {
    Ok(read_places(src)?
        .establishments
        .into_iter()
        .map(|place| Settlement {
            on_ground: matches!(place.position, Position::Ground { .. }),
            id: place.id,
            name: place.name,
            population: place.population,
            docks: place.docks,
        })
        .collect())
}
