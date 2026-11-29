//! Helpers: a private working directory and a copy of the repository data.
// Each test file uses its own part of this module.
#![allow(dead_code)]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

const DATA_DIRECTORIES: [&str; 13] = [
    "data/catalogue",
    "data/catalogue/equipements",
    "data/catalogue/modules",
    "data/catalogue/prereglages",
    "data/catalogue/vaisseaux",
    "schemas/fiches",
    "data/monde-reference",
    "data/monde-reference/parametres",
    "schemas/tables",
    "schemas/parametres",
    "schemas/sql",
    "schemas/facts",
    "regles",
];

pub fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// An empty directory of this test.
pub fn workspace(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("a directory");
    root
}

/// A copy of the data and of the schemas, free to alter.
pub fn copy_of_repository(name: &str) -> PathBuf {
    let root = workspace(name);
    for directory in DATA_DIRECTORIES {
        let target = root.join(directory);
        std::fs::create_dir_all(&target).expect("a directory");
        for entry in std::fs::read_dir(repository().join(directory)).expect("a directory") {
            let path = entry.expect("an entry").path();
            if path.is_file() {
                let name = path.file_name().expect("a name");
                std::fs::copy(&path, target.join(name)).expect("a copy");
            }
        }
    }
    root
}

/// A configuration file with the given text and access mode.
pub fn config_file(directory: &Path, text: &str, mode: u32) -> PathBuf {
    let path = directory.join("world.json");
    std::fs::write(&path, text).expect("a file");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).expect("a mode");
    path
}
