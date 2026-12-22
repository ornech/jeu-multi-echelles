//! The kernel reads no system clock and no global generator (TL-I3, JI-I4; `.claude/rules/noyau.md`).
//! The kernel is `no_std`: the standard library, hence every system clock, is out of reach of its
//! simulation code. The guards below check that this stays true.

use std::path::{Path, PathBuf};

const BANNED: [&str; 8] = [
    "SystemTime",
    "Instant",
    "std::time",
    "std::env",
    "std::fs",
    "thread_rng",
    "rand::",
    "getrandom",
];

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("directory is readable") {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Source text of a file up to its first `#[cfg(test)]`, comments removed.
fn code_of(text: &str) -> String {
    let end = text.find("#[cfg(test)]").unwrap_or(text.len());
    text[..end]
        .lines()
        .map(|l| l.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}

fn offending(files: &[(String, String)]) -> Vec<String> {
    let mut hits = Vec::new();
    for (name, text) in files {
        let code = code_of(text);
        for banned in BANNED {
            if code.contains(banned) {
                hits.push(format!("{name}: {banned}"));
            }
        }
    }
    hits
}

fn kernel_sources() -> Vec<(String, String)> {
    let mut paths = Vec::new();
    rust_files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut paths,
    );
    paths
        .into_iter()
        .map(|p| {
            let text = std::fs::read_to_string(&p).unwrap();
            (p.to_string_lossy().into_owned(), text)
        })
        .collect()
}

// TL-T02 and JI-T07 (partial: the kernel has no clock to falsify and no file to read in another
// order, so the metamorphic test is replaced by a guard: no clock, no file access, no global
// generator in the simulation code, and the crate is `no_std`).
#[test]
fn tl_t02_ji_t07_the_kernel_source_reads_no_clock_and_no_global_generator() {
    let files = kernel_sources();
    assert!(files.len() > 10, "the kernel sources were not found");
    assert_eq!(offending(&files), Vec::<String>::new());
    let lib = files
        .iter()
        .find(|(name, _)| name.ends_with("lib.rs"))
        .expect("lib.rs exists");
    assert!(lib.1.contains("#![no_std]"));
}

// TL-T02 and JI-T07 (partial): the direct dependencies of the kernel offer neither clock nor generator.
#[test]
fn tl_t02_ji_t07_the_kernel_depends_on_no_clock_or_generator_crate() {
    let manifest = include_str!("../Cargo.toml");
    let declarations: Vec<&str> = manifest
        .lines()
        .skip_while(|l| l.trim() != "[dependencies]")
        .skip(1)
        .take_while(|l| !l.trim_start().starts_with('['))
        .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .collect();
    let dependencies: Vec<&str> = declarations
        .iter()
        .map(|l| l.split('=').next().unwrap().trim())
        .collect();
    assert_eq!(dependencies, ["serde", "sha2", "serde_json"]);
    for declaration in &declarations {
        assert!(
            declaration.contains("default-features = false"),
            "{declaration}"
        );
    }
    // JSON decoding of stored place layouts uses allocation only. In particular,
    // the std, preserve_order and arbitrary_precision features are not enabled.
    assert!(declarations[2].contains(r#"features = ["alloc"]"#));
}

// TL-T02 and JI-T07 (partial): the guard sees a clock when there is one.
#[test]
fn tl_t02_ji_t07_the_guard_detects_a_clock() {
    let planted = [(
        "planted.rs".to_string(),
        "fn now() -> u64 { std::time::SystemTime::now(); 0 }".to_string(),
    )];
    assert_eq!(
        offending(&planted),
        ["planted.rs: SystemTime", "planted.rs: std::time"]
    );
    let in_tests = [(
        "tests_only.rs".to_string(),
        "fn a() {}\n#[cfg(test)]\nmod t { use std::time::Instant; }".to_string(),
    )];
    assert!(offending(&in_tests).is_empty());
}
