//! A player who starts with a carrier of two containers, and the empty containers to put aboard.

use std::collections::BTreeSet;
use std::path::Path;

/// The containers the scenarios put aboard: numbers the starting world does not reach.
const CONTAINERS: [u64; 2] = [9_000_000_001, 9_000_000_002];

/// The vessel of the player in `partie.toml`, and a Polo that holds the two containers.
const STARTER: &str = "PE0014-01";
const CARRIER: &str = "EI0850-01";

/// The files of the starting world, the player at the command of the larger carrier.
pub fn carrier_files(root: &Path) -> starting_world::Sources {
    let mut files = starting_world::Sources::read(
        &root.join("data/monde-depart"),
        &root.join("data/catalogue"),
    )
    .expect("the starting-world files");
    assert!(files.game.contains(STARTER), "the vessel of the player");
    files.game = files.game.replace(STARTER, CARRIER);
    files
}

/// Puts two empty containers in the hold of `vessel`: the vessel of the player starts without any.
pub fn empty_containers(sources: &mut world::Sources, vessel: u64) {
    let holds: BTreeSet<u64> = sources.world["caisson"]
        .rows
        .iter()
        .filter_map(|row| row["ranger"].as_u64())
        .collect();
    let modules = &sources.world["module_installe"].rows;
    let model = |row: &serde_json::Value| row["installer_module"].clone();
    let hold_models: Vec<_> = modules
        .iter()
        .filter(|row| row["id"].as_u64().is_some_and(|id| holds.contains(&id)))
        .map(model)
        .collect();
    let hold = modules
        .iter()
        .find(|row| {
            row["equiper_vaisseau"].as_u64() == Some(vessel) && hold_models.contains(&model(row))
        })
        .and_then(|row| row["id"].as_u64())
        .expect("a hold");
    let rows = &mut sources.world.get_mut("caisson").expect("containers").rows;
    for id in CONTAINERS {
        rows.push(serde_json::json!({ "id": id, "ranger": hold }));
    }
}
