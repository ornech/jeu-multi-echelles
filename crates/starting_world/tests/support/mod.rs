use std::fs;
use std::path::Path;

use serde_json::Value;
use starting_world::{Sources, VesselClass};

pub fn sources() -> Sources {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/monde-depart");
    let read = |name| fs::read_to_string(data.join(name)).expect("starting-world data");
    Sources {
        places: read("lieux.toml"),
        states: read("etats.toml"),
        families: read("familles.toml"),
        settlement: read("peuplement.toml"),
        attitudes: read("attitudes.toml"),
        names: read("noms-pnj.toml"),
        classes: classes(),
    }
}

/// The classes of the catalogue that have a standard preset, as the caller of `load` builds them.
pub fn classes() -> Vec<VesselClass> {
    let catalogue = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/catalogue");
    let json = |path: &Path| -> Value {
        serde_json::from_str(&fs::read_to_string(path).expect("catalogue file"))
            .expect("catalogue JSON")
    };
    let mut files: Vec<_> = fs::read_dir(catalogue.join("vaisseaux"))
        .expect("vessel classes")
        .map(|entry| entry.expect("vessel class").path())
        .collect();
    files.sort();
    files
        .iter()
        .filter_map(|path| {
            let class = json(path);
            let id = class["id"].as_str().expect("class id").to_string();
            let preset = format!("{id}.standard");
            let preset_path = catalogue.join("prereglages").join(format!("{preset}.json"));
            if !preset_path.exists() {
                return None;
            }
            let fuel_kg = json(&preset_path)["systemes"]
                .as_array()
                .expect("preset systems")
                .iter()
                .map(|s| {
                    let system = s["systeme"].as_str().expect("system id");
                    let equipment =
                        json(&catalogue.join("equipements").join(format!("{system}.json")));
                    equipment["proprietes"]["fuel_capacity"]
                        .as_i64()
                        .unwrap_or(0)
                        * s["quantite"].as_i64().expect("quantity")
                })
                .sum();
            Some(VesselClass {
                id,
                empty_mass_kg: class["masse_a_vide_kg"].as_i64().expect("empty mass"),
                crew_min: class["informations"]["equipage"]["minimum"]
                    .as_i64()
                    .expect("crew"),
                crew_max: class["informations"]["equipage"]["maximum"]
                    .as_i64()
                    .expect("crew"),
                dockable: class["amarrable"].as_bool().unwrap_or(false),
                preset,
                fuel_kg,
            })
        })
        .collect()
}

pub fn replace_once(text: &str, from: &str, to: &str) -> String {
    assert!(text.contains(from), "missing fixture: {from}");
    text.replacen(from, to, 1)
}
