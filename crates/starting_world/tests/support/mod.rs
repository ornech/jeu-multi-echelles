//! Shared by several test binaries: each uses only part of it.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;
use starting_world::{Catalogue, Sources};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The text of every file of a catalogue directory, in name order.
fn texts(directory: &str) -> Vec<String> {
    let mut files: Vec<PathBuf> = fs::read_dir(repo().join("data/catalogue").join(directory))
        .expect("a catalogue directory")
        .map(|entry| entry.expect("a catalogue file").path())
        .collect();
    files.sort();
    files
        .iter()
        .map(|path| fs::read_to_string(path).expect("a catalogue file"))
        .collect()
}

pub fn sources() -> Sources {
    let data = repo().join("data/monde-depart");
    let read = |name| fs::read_to_string(data.join(name)).expect("starting-world data");
    Sources {
        places: read("lieux.toml"),
        states: read("etats.toml"),
        families: read("familles.toml"),
        settlement: read("peuplement.toml"),
        attitudes: read("attitudes.toml"),
        names: read("noms-pnj.toml"),
        catalogue: Catalogue {
            classes: texts("vaisseaux"),
            presets: texts("prereglages"),
            equipment: texts("equipements"),
            modules: texts("modules"),
            sorts: fs::read_to_string(repo().join("data/catalogue/sortes.json"))
                .expect("the sorts"),
            flight: fs::read_to_string(repo().join("data/catalogue/convention_de_vol.json"))
                .expect("the flight convention"),
        },
    }
}

/// A column of the one flight convention of the catalogue.
pub fn convention(column: &str) -> String {
    let text = fs::read_to_string(repo().join("data/catalogue/convention_de_vol.json"))
        .expect("the flight convention");
    let rows: Vec<Value> = serde_json::from_str(&text).expect("JSON rows");
    rows[0][column].as_str().expect("a text").to_string()
}

/// The JSON files of a catalogue directory, as the tests read them.
pub fn catalogue(directory: &str) -> Vec<Value> {
    texts(directory)
        .iter()
        .map(|text| serde_json::from_str(text).expect("a catalogue JSON file"))
        .collect()
}

/// A starting-world data file, as the tests read it.
pub fn data(name: &str) -> toml::Table {
    fs::read_to_string(repo().join("data/monde-depart").join(name))
        .expect("starting-world data")
        .parse()
        .expect("a TOML file")
}

pub fn replace_once(text: &str, from: &str, to: &str) -> String {
    assert!(text.contains(from), "missing fixture: {from}");
    text.replacen(from, to, 1)
}
