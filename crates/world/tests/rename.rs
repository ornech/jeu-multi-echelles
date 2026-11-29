//! The renaming to "vessel module" and "vessel class"
//! (`specs/noyau/fiches-de-catalogue.md`, sections 3.8 and 5).

use std::path::{Path, PathBuf};

use serde_json::Value;
use world::{Layout, build_facts, read_sources};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A fact recorded before the renaming, with the table of section 3.8 applied.
fn renamed(value: Value) -> Value {
    match value {
        Value::Object(fields) => fields
            .into_iter()
            .map(|(key, value)| {
                let key = match key.as_str() {
                    "equipment_model" => "vessel_module".to_string(),
                    "vessel_type" => "vessel_class".to_string(),
                    "equipment" => "modules".to_string(),
                    _ => key,
                };
                (key, renamed(value))
            })
            .collect(),
        Value::Array(items) => items.into_iter().map(renamed).collect(),
        Value::String(text) => Value::String(
            [
                ("equipment.", "vessel_module."),
                ("vessel_type.", "vessel_class."),
            ]
            .iter()
            .find_map(|(old, new)| Some(format!("{new}{}", text.strip_prefix(old)?)))
            .unwrap_or(text),
        ),
        other => other,
    }
}

fn sorted(facts: impl Iterator<Item = Value>) -> Vec<String> {
    let mut texts: Vec<String> = facts.map(|fact| fact.to_string()).collect();
    texts.sort();
    texts
}

// FC-T11 (FC-I3, section 3.8): the facts are the ones from before, under their new names.
#[test]
fn fc_t11_the_facts_are_the_former_ones_under_their_new_names() {
    let sources = read_sources(&Layout::under(&root())).expect("sources");
    let now = build_facts(&sources).expect("facts");
    let now = sorted(
        now.iter()
            .map(|fact| serde_json::to_value(fact).expect("JSON")),
    );
    let before = include_str!("data/facts_before_rename.jsonl");
    assert!(before.contains("equipment_model"));
    let before = sorted(
        before
            .lines()
            .map(|line| renamed(serde_json::from_str(line).expect("JSON"))),
    );
    assert_eq!(before, now);
}

/// The names section 3.8 replaces.
const FORMER_NAMES: [&str; 17] = [
    "modele_d_equipement",
    "installer_modele",
    "MODÈLE_D_ÉQUIPEMENT",
    "INSTALLER_MODÈLE",
    "equipment.model",
    "equipment.property",
    "equipment_model",
    "EquipmentModel",
    "PlannedEquipment",
    "modèle d'équipement",
    "modèles d'équipement",
    "type_de_vaisseau",
    "etre_de_type",
    "TYPE_DE_VAISSEAU",
    "vessel.type.defined",
    "vessel.type.defined",
    "VesselType",
];

/// Dated records and the data of the test above keep the former names.
const KEPT: [&str; 3] = [
    "reponses-jf-2026-11-22.md",
    "facts_before_rename.jsonl",
    "rename.rs",
];

// FC-T12 (section 3.8): no former name is left in the code, the data, the schemas, the data
// model or the scenarios.
#[test]
fn fc_t12_no_former_name_is_left() {
    let mut pending: Vec<PathBuf> = [
        "crates",
        "data",
        "schemas",
        "specs/noyau/mcd",
        "specs/noyau/mld",
        "tools/system_map/scripts",
        "tools/system_map/tests",
        "tools/system_map/translations",
    ]
    .iter()
    .map(|directory| root().join(directory))
    .collect();
    let mut read = 0;
    while let Some(path) = pending.pop() {
        if path.is_dir() {
            if path.file_name().is_some_and(|name| name != "target") {
                let entries = std::fs::read_dir(&path).expect("a directory");
                pending.extend(entries.map(|entry| entry.expect("an entry").path()));
            }
            continue;
        }
        if KEPT.iter().any(|name| path.ends_with(name)) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        read += 1;
        for name in FORMER_NAMES {
            assert!(!text.contains(name), "{}: {name}", path.display());
        }
    }
    assert!(read > 300, "{read} files");
}
