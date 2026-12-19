//! The object catalogue: one table, a `portable` flag and a list of functions per object.

use std::path::Path;

use kernel::{FactPayload, ItemCapability, ItemTypeId};
use serde_json::{Value, json};
use world::item_looks::ItemLooks;
use world::{Cause, Layout, Sources, build_facts, read_sources};

fn sources() -> Sources {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    read_sources(&Layout::under(&root)).expect("the files are readable")
}

fn objects(s: &mut Sources) -> &mut Vec<Value> {
    &mut s
        .catalogue
        .get_mut("objet")
        .expect("the object catalogue")
        .rows
}

fn object<'a>(s: &'a mut Sources, id: &str) -> &'a mut Value {
    objects(s)
        .iter_mut()
        .find(|r| r["id"] == id)
        .unwrap_or_else(|| panic!("object {id}"))
}

/// The column the loader points at when it refuses the data.
fn refused_column(s: &Sources) -> String {
    let error = build_facts(s).expect_err("refused");
    assert!(matches!(error.cause, Cause::FactMalformed), "{error:?}");
    error.location.and_then(|l| l.column).expect("a column")
}

#[test]
fn each_function_of_an_object_gives_its_capability() {
    let mut s = sources();
    objects(&mut s).push(json!({
        "id": "900", "designation": "item.test", "portable": true,
        "fonctions": [{"tirer": {"degat": 3}}, {"ouvrir": {"service": "machines"}}, {"porter": {}}, {"reparer": {}}],
        "statut": "CHOIX FICTIF", "source": "aucune"
    }));
    let facts = build_facts(&s).expect("loaded");
    let mine: Vec<&FactPayload> = facts
        .iter()
        .filter(|f| match f {
            FactPayload::PersonalItemCapabilityDefined { item_type, .. } => {
                *item_type == ItemTypeId(900)
            }
            _ => false,
        })
        .collect();
    assert!(mine.iter().any(|f| matches!(
        f,
        FactPayload::PersonalItemCapabilityDefined {
            capability: ItemCapability::Shoot { damage: 3 },
            ..
        }
    )));
    assert!(mine.iter().any(|f| matches!(f,
        FactPayload::PersonalItemCapabilityDefined { capability: ItemCapability::Open { services }, .. }
            if services == &["machines".to_string()])));
    assert!(mine.iter().any(|f| matches!(
        f,
        FactPayload::PersonalItemCapabilityDefined {
            capability: ItemCapability::Repair,
            ..
        }
    )));
    assert!(facts.iter().any(|f| matches!(
        f,
        FactPayload::PersonalItemTypeDefined {
            item_type: ItemTypeId(900),
            equipable: true
        }
    )));
}

#[test]
fn a_client_function_is_loaded_and_handed_to_the_client_only() {
    for name in world::CLIENT_FUNCTIONS {
        let mut s = sources();
        objects(&mut s).push(json!({
            "id": "901", "designation": "item.test", "portable": true,
            "fonctions": [{name: {}}, {"porter": {}}],
            "statut": "CHOIX FICTIF", "source": "aucune"
        }));
        let facts = build_facts(&s).expect("loaded");
        assert!(!facts.iter().any(|f| matches!(f,
            FactPayload::PersonalItemCapabilityDefined { item_type, .. } if *item_type == ItemTypeId(901))));
        assert_eq!(
            ItemLooks::load(&s).of(901).functions,
            vec![name.to_string()]
        );
    }
}

#[test]
fn a_function_nobody_knows_is_refused() {
    let mut s = sources();
    object(&mut s, "4")["fonctions"] = json!([{"voler": {}}]);
    assert_eq!(refused_column(&s), "fonctions");
}

#[test]
fn a_reward_must_be_portable() {
    let mut s = sources();
    object(&mut s, "4")["portable"] = json!(false);
    assert_eq!(refused_column(&s), "recompenses");
}

#[test]
fn a_parcel_must_be_portable() {
    let mut s = sources();
    object(&mut s, "3")["portable"] = json!(false);
    assert_eq!(refused_column(&s), "transporter_colis");
}

#[test]
fn the_starting_loadout_must_be_portable() {
    let mut s = sources();
    object(&mut s, "1")["portable"] = json!(false);
    assert_eq!(refused_column(&s), "doter");
}
