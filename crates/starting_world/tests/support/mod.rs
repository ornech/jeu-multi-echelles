use std::fs;
use std::path::Path;

use starting_world::Sources;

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
    }
}

pub fn replace_once(text: &str, from: &str, to: &str) -> String {
    assert!(text.contains(from), "missing fixture: {from}");
    text.replacen(from, to, 1)
}
