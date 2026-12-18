//! CO-T06: the starting loadout comes from the catalogue
//! (`specs/noyau/capacites-des-objets.md`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use kernel::{ItemLocation, ItemTypeId};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn co_t06_each_player_carries_the_loadout_of_the_catalogue() {
    let text = std::fs::read_to_string(root().join("data/catalogue/dotation_de_depart.json"))
        .expect("the loadout");
    let rows: Vec<serde_json::Value> = serde_json::from_str(&text).expect("a JSON array");
    let mut expected: BTreeMap<ItemTypeId, u64> = BTreeMap::new();
    for row in &rows {
        let item_type = row["doter"]
            .as_str()
            .expect("doter")
            .parse()
            .expect("an id");
        *expected.entry(ItemTypeId(item_type)).or_default() +=
            row["quantite"].as_u64().unwrap_or(1);
    }
    assert!(!expected.is_empty());

    let loaded = world::starting::load(&root()).expect("starting world");
    for account in &loaded.accounts {
        let character = loaded.kernel.controlled_character(account).expect("player");
        let mut carried: BTreeMap<ItemTypeId, u64> = BTreeMap::new();
        for instance in loaded.kernel.personal_items().instances() {
            if instance.location == ItemLocation::Carried(character) {
                assert_eq!(instance.owner, character);
                *carried.entry(instance.item_type).or_default() += instance.quantity;
            }
        }
        assert_eq!(carried, expected);
    }
}
