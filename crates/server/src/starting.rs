//! The world the server starts on (`specs/noyau/serveur-sur-le-monde-de-depart.md`): the starting
//! world, developed from `data/monde-depart/` with the root of its game file, imported as the
//! zero state, the accounts of the game file each controlling a character.

use std::path::Path;

use kernel::Kernel;

use crate::world_port::WorldTime;

/// The region the server serves.
const REGION: &str = "r1";

/// What the server needs to start: the kernel, the time of the world and the notices of the
/// data that was not loaded (`specs/noyau/controles-des-donnees-du-monde.md`, section 3.4).
pub struct StartingWorld {
    pub kernel: Kernel,
    pub time: WorldTime,
    pub notices: Vec<String>,
}

/// Loads the starting world under the repository root `data`. A refusal is the stable reason,
/// then its detail; nothing is loaded in part.
pub fn load(data: &Path) -> Result<StartingWorld, String> {
    let refused = |e: starting_world::LoadError| format!("{} {}", e.reason, e.detail);
    let files = starting_world::Sources::read(
        &data.join("data/monde-depart"),
        &data.join("data/catalogue"),
    )
    .map_err(refused)?;
    let root = starting_world::game_root(&files).map_err(refused)?;
    let rows = starting_world::load(&files, root).map_err(refused)?;
    let layout = world::Layout::under(data);
    let sources = world::read_sources(&layout)
        .map_err(|e| format!("{e:?}"))?
        .with_world_rows(rows);
    let (kernel, _) = world::load_zero_state(REGION, &sources).map_err(|e| format!("{e:?}"))?;
    // Provisional: the time parameters of the reference world, until a starting-world file
    // replaces them at the migration of the reference world (section 2, point 3).
    let time = WorldTime::from(world::read_time(&layout).map_err(|e| format!("{e:?}"))?);
    let notices = world::notices(&sources)
        .iter()
        .map(ToString::to_string)
        .collect();
    Ok(StartingWorld {
        kernel,
        time,
        notices,
    })
}
