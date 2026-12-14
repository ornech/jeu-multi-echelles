//! The starting world as the server runs it (`specs/noyau/serveur-sur-le-monde-de-depart.md`)
//! and as its history is computed (`specs/noyau/histoire-du-monde-de-depart.md`): developed
//! from `data/monde-depart/` with the root of its game file, imported as the zero state.

use std::path::Path;

use kernel::{FactPayload, Kernel, KernelSnapshot};

use crate::{
    Layout, LoadError, Sources, build_zero_state, load_zero_state, read_sources, sources::read_json,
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
    let contracts = contracts
        .as_array()
        .cloned()
        .ok_or_else(|| StartingError::World(LoadError::new(crate::Cause::NotAnArray)))?;
    rows.insert("contrat_de_livraison", contracts);
    let sources = read_sources(&Layout::under(data))
        .map_err(StartingError::World)?
        .with_world_rows(rows);
    let (kernel, zero_snapshot) =
        load_zero_state(REGION, &sources).map_err(StartingError::World)?;
    // The import succeeded: the same sources give the same objects.
    let (_, objects) = build_zero_state(&sources).map_err(StartingError::World)?;
    Ok(StartingWorld {
        kernel,
        zero_snapshot,
        objects,
        sources,
        accounts,
    })
}
