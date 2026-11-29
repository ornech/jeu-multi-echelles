//! No former name is left after the renaming to "vessel module" and "vessel class"
//! (`specs/noyau/fiches-de-catalogue.md`, sections 3.8 and 5).

use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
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

/// Dated records and the test above keep the former names.
const KEPT: [&str; 2] = ["reponses-jf-2026-11-22.md", "rename.rs"];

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
