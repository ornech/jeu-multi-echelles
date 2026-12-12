//! GE-T10 (`specs/noyau/genese-du-monde-de-depart.md`): in the single starting world the played
//! character holds a Logbook, so reading it is no longer refused.

use std::path::Path;

use kernel::EntityId;
use world::starting;

#[test]
fn ge_t10_the_played_character_holds_a_logbook() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let files = starting_world::Sources::read(
        &root.join("data/monde-depart"),
        &root.join("data/catalogue"),
    )
    .expect("the starting-world files");
    let rows = starting_world::load(&files, starting_world::game_root(&files).expect("a root"))
        .expect("the rows");
    let played: Vec<EntityId> = rows["personnage"]
        .iter()
        .filter(|p| p["controler"].as_str().is_some())
        .map(|p| EntityId(p["id"].as_u64().expect("an id")))
        .collect();
    assert_eq!(played.len(), 1);
    let world = starting::load(&root).expect("the starting world");
    assert!(world.kernel.logbook_held_by(played[0]).is_some());
    let other = EntityId(
        rows["personnage"]
            .iter()
            .find(|p| p["controler"].is_null())
            .unwrap()["id"]
            .as_u64()
            .unwrap(),
    );
    assert!(world.kernel.logbook_held_by(other).is_none());
}
