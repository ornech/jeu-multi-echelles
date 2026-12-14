//! The starting world as the server runs it (`specs/noyau/serveur-sur-le-monde-de-depart.md`)
//! and as its history is computed (`specs/noyau/histoire-du-monde-de-depart.md`): developed
//! from `data/monde-depart/` with the root of its game file, imported as the zero state.

use std::num::NonZeroU32;
use std::path::Path;

use kernel::{FactPayload, Kernel, KernelSnapshot};

use crate::{
    Layout, LoadError, Sources, build_zero_state, read_sources,
    sources::{check_parameter, read_json},
};

/// The region of the starting world.
const REGION: &str = "r1";

/// The starting world loaded: its kernel, the objects of its zero state in their import order,
/// and the sources it was loaded from.
pub struct StartingWorld {
    pub kernel: Kernel,
    pub zero_snapshot: KernelSnapshot,
    pub objects: Vec<FactPayload>,
    pub sources: Sources,
    pub layouts: crate::place_layouts::PlaceLayouts,
    /// The accounts of the game file, in its order.
    pub accounts: Vec<String>,
}

/// Why the starting world was not loaded.
#[derive(Debug)]
pub enum StartingError {
    /// The genesis refused the files of the starting world.
    Genesis(starting_world::LoadError),
    /// The loader or the kernel refused the world.
    World(LoadError),
    Layout(String),
}

/// Loads the starting world under the repository root `data`. Nothing is loaded in part.
pub fn load(data: &Path) -> Result<StartingWorld, StartingError> {
    let files = starting_world::Sources::read(
        &data.join("data/monde-depart"),
        &data.join("data/catalogue"),
    )
    .map_err(StartingError::Genesis)?;
    let root = starting_world::game_root(&files).map_err(StartingError::Genesis)?;
    let accounts = starting_world::game_accounts(&files).map_err(StartingError::Genesis)?;
    let mut rows = starting_world::load(&files, root).map_err(StartingError::Genesis)?;
    let contracts = read_json(&data.join("data/monde-depart/contrat_de_livraison.json"))
        .map_err(StartingError::World)?;
    let health_file = data.join("data/monde-depart/sante.json");
    let health = read_json(&health_file).map_err(StartingError::World)?;
    check_parameter(
        &Layout::under(data),
        "sante.schema.json",
        &health,
        &health_file.display().to_string(),
    )
    .map_err(StartingError::World)?;
    let crew_max_hp = health["points_de_vie_equipier"]
        .as_u64()
        .and_then(|value| u32::try_from(value).ok())
        .and_then(NonZeroU32::new)
        .ok_or_else(|| StartingError::World(LoadError::new(crate::Cause::FactMalformed)))?;
    let contracts = contracts
        .as_array()
        .cloned()
        .ok_or_else(|| StartingError::World(LoadError::new(crate::Cause::NotAnArray)))?;
    rows.insert("contrat_de_livraison", contracts);
    let sources = read_sources(&Layout::under(data))
        .map_err(StartingError::World)?
        .with_world_rows(rows)
        .with_crew_max_hp(crew_max_hp);
    crate::validate(&sources).map_err(StartingError::World)?;
    let layouts =
        crate::place_layouts::PlaceLayouts::load(data, &sources).map_err(StartingError::Layout)?;
    let mut placed = Vec::new();
    for place in layouts.places() {
        let json = layouts
            .layout(place)
            .map_err(StartingError::Layout)?
            .ok_or_else(|| StartingError::Layout("places.initial_layout_missing".into()))?;
        placed.push((place, places::GENERATOR_VERSION.to_owned(), json));
    }
    let (definitions, objects) = build_zero_state(&sources).map_err(StartingError::World)?;
    let mut kernel = Kernel::from_genesis(REGION, definitions)
        .map_err(|error| StartingError::World(LoadError::new(crate::Cause::Genesis(error))))?;
    let zero_snapshot = kernel
        .import_zero_state_with_layouts(objects.clone(), sources.crew_max_hp, placed)
        .map_err(|error| StartingError::World(LoadError::new(crate::Cause::ZeroState(error))))?;
    crate::constraints::check(&sources)
        .map_err(|error| StartingError::World(sources.locate(error)))?;
    // The import succeeded: the same sources give the same objects.
    Ok(StartingWorld {
        kernel,
        zero_snapshot,
        objects,
        sources,
        layouts,
        accounts,
    })
}
