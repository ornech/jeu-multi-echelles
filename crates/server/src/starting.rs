//! The world the server starts on (`specs/noyau/serveur-sur-le-monde-de-depart.md`): the starting
//! world, developed from `data/monde-depart/` with the root of its game file, imported as the
//! zero state, the accounts of the game file each controlling a character.

use std::path::Path;

use kernel::{FactPayload, Kernel, KernelSnapshot};
use world::starting::StartingError;

use crate::place_layouts::PlaceLayouts;
use crate::users::{Seat, seated};
use crate::world_port::WorldTime;

/// What the server needs to start: the kernel, the time of the world and the notices of the
/// data that was not loaded (`specs/noyau/controles-des-donnees-du-monde.md`, section 3.4).
pub struct StartingWorld {
    pub kernel: Kernel,
    pub zero_snapshot: KernelSnapshot,
    pub time: WorldTime,
    pub notices: Vec<String>,
    /// The accounts of the game file, in its order.
    pub accounts: Vec<String>,
    pub layouts: PlaceLayouts,
    /// What the client shows of each catalogue object.
    pub items: world::item_looks::ItemLooks,
}

/// Loads the starting world under the repository root `data`, as `world::starting::load` does
/// for the history too. A refusal is the stable reason, then its detail; nothing is loaded in
/// part.
pub fn load(data: &Path) -> Result<StartingWorld, String> {
    load_files(data, &sources(data)?)
}

/// As [`load`], with the seats of `users` in the game.
pub fn load_with(data: &Path, users: &[Seat]) -> Result<StartingWorld, String> {
    load_files(data, &sources_with(data, users)?)
}

/// The genesis files, with the seats of `users` in the game.
fn sources_with(data: &Path, users: &[Seat]) -> Result<starting_world::Sources, String> {
    let mut files = sources(data)?;
    files.game = starting_world::with_users(&files.game, &seated(users))
        .map_err(|e| format!("{} {}", e.reason, e.detail))?;
    Ok(files)
}

/// The objects of the zero state that has a seat for `user`: what it brings into a world
/// already under way.
pub fn objects_with(data: &Path, user: &Seat) -> Result<Vec<FactPayload>, String> {
    let files = sources_with(data, std::slice::from_ref(user))?;
    world::starting::load_files(data, &files)
        .map(|loaded| loaded.objects)
        .map_err(told)
}

/// The stable reason of a refused world, then its detail.
fn told(error: StartingError) -> String {
    match error {
        StartingError::Genesis(e) => format!("{} {}", e.reason, e.detail),
        StartingError::World(e) => format!("{e:?}"),
        StartingError::Layout(e) => e,
    }
}

/// The genesis files under the repository root `data`.
pub fn sources(data: &Path) -> Result<starting_world::Sources, String> {
    starting_world::Sources::read(
        &data.join("data/monde-depart"),
        &data.join("data/catalogue"),
    )
    .map_err(|e| format!("{} {}", e.reason, e.detail))
}

/// Loads the starting world from the genesis `files` already read, the other files under the
/// repository root `data`.
pub fn load_files(data: &Path, files: &starting_world::Sources) -> Result<StartingWorld, String> {
    let loaded = world::starting::load_files(data, files).map_err(told)?;
    // Provisional: the time parameters of the reference world, until a starting-world file
    // replaces them at the migration of the reference world (section 2, point 3).
    let layout = world::Layout::under(data);
    let time = WorldTime::from(world::read_time(&layout).map_err(|e| format!("{e:?}"))?);
    let notices = world::notices(&loaded.sources)
        .iter()
        .map(ToString::to_string)
        .collect();
    Ok(StartingWorld {
        kernel: loaded.kernel,
        zero_snapshot: loaded.zero_snapshot,
        time,
        notices,
        accounts: loaded.accounts,
        items: world::item_looks::ItemLooks::load(&loaded.sources),
        layouts: loaded.layouts,
    })
}
