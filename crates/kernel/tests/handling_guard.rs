//! HM-T11: the kernel names no exoskeleton model; the model comes from the catalogue.

use std::fs;
use std::path::{Path, PathBuf};

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("readable source directory") {
        let path = entry.expect("directory entry").path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn hm_t11_no_exoskeleton_model_name_in_kernel_sources() {
    let model = {
        let catalog =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/catalogue/manutention.json");
        let text = fs::read_to_string(catalog).expect("handling catalogue");
        let value: serde_json::Value = serde_json::from_str(&text).expect("valid JSON");
        value
            .as_array()
            .and_then(|entries| entries.first())
            .and_then(|entry| entry.get("exosquelette"))
            .and_then(|v| v.as_str())
            .map(str::to_owned)
            .expect("the handling catalogue names the exoskeleton model")
    };
    let mut files = Vec::new();
    rust_files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    let quoted = format!("\"{model}\"");
    for file in files {
        let text = fs::read_to_string(&file).expect("readable source");
        assert!(
            !text.contains(&quoted),
            "{} hardcodes the model {quoted}",
            file.display()
        );
    }
}
