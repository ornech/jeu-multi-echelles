//! The establishments of the starting world as the port plans read them
//! (`specs/noyau/plans-des-lieux.md`, section 3).

use crate::{
    Levels, LoadError, Position, Sources, number, parse, read_families, read_places,
    read_settlement, read_states, strings, tables, text,
};
use std::collections::BTreeMap;

/// One establishment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settlement {
    pub id: String,
    pub name: String,
    pub kind: String,
    /// The zone of its establishment; None for a site of its own.
    pub zone: Option<String>,
    pub population: i64,
    /// None: the establishment has no dock.
    pub docks: Option<i64>,
    /// Whether it stands on the surface of its body.
    pub on_ground: bool,
    /// Its latitude on the ground, positive to the north, in nanodegrees. The kernel keeps none, its
    /// world being a plane: the client turns the globe to it.
    pub latitude_ndeg: Option<i64>,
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
                latitude_ndeg: match place.position {
                    Position::Ground { latitude_ndeg, .. } => Some(latitude_ndeg),
                    _ => None,
                },
                authority: state
                    .map(|s| s.name.clone())
                    .or_else(|| council.map(|c| c.name.clone())),
                under_state: state.is_some(),
                id: place.id,
                name: place.name,
                kind: place.kind,
                zone: Some(place.zone),
                population: place.population,
                docks: place.docks,
            }
        })
        .collect())
}

/// The crews of the settlement file whose kind declares docks: each one stands on a site of its
/// own, a port with no town around it. Their names are those of the world of `root`.
pub fn sites(src: &Sources, root: u64) -> Result<Vec<Settlement>, LoadError> {
    let places = read_places(src)?;
    let attitudes = parse(&src.attitudes, "attitudes")?;
    let levels = Levels(strings(&attitudes, "niveaux")?);
    let (families, _, _) = read_families(src, &levels)?;
    let mut docks = BTreeMap::new();
    for kind in tables(&parse(&src.settlement, "peuplement")?, "type")? {
        if kind.contains_key("docks") {
            docks.insert(text(kind, "id")?.to_string(), number(kind, "docks")?);
        }
    }
    let crews = read_settlement(src, root, &places, &families)?.orgs;
    Ok(crews
        .into_iter()
        .filter_map(|crew| {
            let docks = *docks.get(&crew.kind)?;
            Some(Settlement {
                id: crew.id,
                name: crew.name,
                kind: crew.kind,
                zone: None,
                population: crew.members,
                docks: Some(docks),
                on_ground: true,
                latitude_ndeg: None,
                authority: None,
                under_state: false,
            })
        })
        .collect())
}
