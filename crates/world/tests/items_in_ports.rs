//! CO-T10 and CO-T11: limits, shop offers and items lying in the ports come from the catalogue
//! (`specs/noyau/capacites-des-objets.md`).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use kernel::ItemLocation;
use serde_json::Value;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn table(name: &str) -> Vec<Value> {
    let path = root().join(format!("data/catalogue/{name}.json"));
    serde_json::from_str(&std::fs::read_to_string(path).expect("the table")).expect("a JSON array")
}

fn number(value: &Value) -> u64 {
    value
        .as_u64()
        .or_else(|| value.as_str()?.parse().ok())
        .expect("a number")
}

#[test]
fn co_t10_the_limits_and_the_offers_are_those_of_the_catalogue() {
    let loaded = world::starting::load(&root()).expect("starting world");
    let items = loaded.kernel.personal_items();
    let limits = items.limits().expect("limits");
    let rows = table("convention_d_objets");
    assert_eq!(rows.len(), 1);
    assert_eq!(u64::from(limits.carried), number(&rows[0]["objets_portes"]));
    assert_eq!(
        u64::from(limits.locker),
        number(&rows[0]["objets_au_casier"])
    );
    let rows = table("offre_d_objet");
    assert!(!rows.is_empty());
    assert_eq!(items.offers().count(), rows.len());
    // Every shop named by an offer exists in at least one port.
    let mut functions = BTreeSet::new();
    for station in loaded.layouts.places() {
        let Some((_, text)) = loaded.kernel.place_layout(station) else {
            continue;
        };
        let layout: Value = serde_json::from_str(text).expect("a layout");
        for module in layout["modules"].as_array().expect("modules") {
            functions.extend(module["function"].as_str().map(str::to_owned));
            for place in module["places"].as_array().into_iter().flatten() {
                functions.extend(place.as_str().map(str::to_owned));
            }
        }
    }
    for row in &rows {
        let id = number(&row["id"]);
        let offer = items.offer(id).expect("the offer");
        assert_eq!(offer.price_credits, number(&row["prix"]));
        assert!(
            functions.contains(&offer.shop),
            "no {} anywhere",
            offer.shop
        );
    }
}

#[test]
fn co_t11_the_items_lying_in_the_ports_follow_the_catalogue() {
    let loaded = world::starting::load(&root()).expect("starting world");
    let rows = table("objet_trouvable");
    let mut found = BTreeSet::new();
    for instance in loaded.kernel.personal_items().instances() {
        let ItemLocation::StationFloor { station, module } = &instance.location else {
            continue;
        };
        assert_eq!(instance.quantity, 1);
        let (_, text) = loaded.kernel.place_layout(*station).expect("a layout");
        let layout: Value = serde_json::from_str(text).expect("a layout");
        let function = layout["modules"]
            .as_array()
            .expect("modules")
            .iter()
            .find(|entry| entry["id"].as_u64() == Some(u64::from(*module)))
            .expect("the room")["function"]
            .clone();
        let row = rows
            .iter()
            .find(|row| {
                number(&row["trouver_objet"]) == instance.item_type.0
                    && row["fonction_de_salle"] == function
            })
            .expect("a row for this item in this room");
        found.insert(number(&row["id"]));
        // Never a player's belongings.
        assert!(
            loaded
                .accounts
                .iter()
                .all(|account| loaded.kernel.controlled_character(account) != Some(instance.owner))
        );
    }
    let expected: BTreeSet<u64> = rows.iter().map(|row| number(&row["id"])).collect();
    assert_eq!(found, expected, "each findable item lies somewhere");
}
