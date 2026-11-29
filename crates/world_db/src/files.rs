//! The files an import covers, their text and their fingerprints.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};
use world::{Cause, Layout, LoadError};

use crate::error::DbError;

/// The table definition, relative to the data root.
pub const DEFINITION: &str = "schemas/sql/monde.sql";

fn unreadable(path: &Path) -> DbError {
    DbError::Load(LoadError::at(
        Cause::Unreadable,
        &path.display().to_string(),
        None,
        None,
    ))
}

/// The JSON files of a directory, sorted; a missing directory holds none.
fn json_files(directory: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    files.sort();
    files
}

/// Text of every parameter file, by file stem.
pub fn parameters(layout: &Layout) -> Result<BTreeMap<String, String>, DbError> {
    json_files(&layout.parameters)
        .into_iter()
        .map(|path| {
            let name = path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            let text = std::fs::read_to_string(&path).map_err(|_| unreadable(&path))?;
            Ok((name, text))
        })
        .collect()
}

/// SHA-256 of every imported file and of the table definition, by path relative to `root`.
pub fn fingerprints(root: &Path) -> Result<BTreeMap<String, String>, DbError> {
    let layout = Layout::under(root);
    let [modules, equipements, classes, presets] = world::sheet_directories(&layout);
    [
        &layout.catalogue,
        &modules,
        &equipements,
        &classes,
        &presets,
        &layout.world,
        &layout.parameters,
    ]
    .into_iter()
    .flat_map(|directory| json_files(directory))
    .chain([root.join(DEFINITION)])
    .map(|path| {
        let bytes = std::fs::read(&path).map_err(|_| unreadable(&path))?;
        let relative = path.strip_prefix(root).unwrap_or(&path);
        let digest = Sha256::digest(&bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        Ok((relative.display().to_string(), digest))
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // WD-T05 (section 3.2): the table definition is fingerprinted with the data files.
    #[test]
    fn the_table_definition_is_fingerprinted() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let files = fingerprints(&root).expect("fingerprints");
        assert!(files.contains_key("schemas/sql/monde.sql"));
    }

    // FC-T09 (FC-I5): a sheet added, removed or changed changes the compared fingerprints.
    #[test]
    fn fc_t09_the_sheets_are_fingerprinted() {
        let root = std::env::temp_dir().join(format!("sheet_fingerprints_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let definition = root.join(DEFINITION);
        std::fs::create_dir_all(definition.parent().expect("a parent")).expect("a directory");
        std::fs::write(definition, "").expect("written");
        for directory in world::sheet_directories(&Layout::under(&root)) {
            std::fs::create_dir_all(&directory).expect("a directory");
            let before = fingerprints(&root).expect("fingerprints");
            let sheet = directory.join("sample.json");
            std::fs::write(&sheet, "{}").expect("written");
            let added = fingerprints(&root).expect("fingerprints");
            assert_eq!(added.len(), before.len() + 1);
            std::fs::write(&sheet, "[]").expect("written");
            let changed = fingerprints(&root).expect("fingerprints");
            assert_ne!(changed, added);
            std::fs::remove_file(&sheet).expect("removed");
            assert_eq!(fingerprints(&root).expect("fingerprints"), before);
        }
        std::fs::remove_dir_all(&root).expect("removed");
    }
}
