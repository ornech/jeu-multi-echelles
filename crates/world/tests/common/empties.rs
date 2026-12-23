//! Empty containers for the vessel of the player, which starts without any.

use std::collections::BTreeSet;

/// The containers the scenarios put aboard: numbers the starting world does not reach.
const CONTAINERS: [u64; 2] = [9_000_000_001, 9_000_000_002];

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
