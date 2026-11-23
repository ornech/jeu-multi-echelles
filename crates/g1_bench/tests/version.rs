//! BG-T13a..d (specs/noyau/banc-g1.md, BG-I6): the report records the repository state,
//! read once before the first measure. Runs the real binary inside throwaway directories.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

/// A throwaway directory, removed on drop.
struct Scratch(PathBuf);

impl Scratch {
    fn new(label: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("g1-version-{label}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().to_string()
}

/// A repository with one commit and a clean tree.
fn clean_repo(label: &str) -> Scratch {
    let repo = Scratch::new(label);
    git(&repo.0, &["init", "-q"]);
    std::fs::write(repo.0.join("README.md"), "base\n").unwrap();
    git(&repo.0, &["add", "-A"]);
    git(&repo.0, &["commit", "-q", "-m", "base"]);
    repo
}

/// The reduced profile p1-petit under `names`, written in `dir` (the measure is not
/// under test, only the report envelope).
fn profiles(dir: &Path, names: &[&str]) -> Vec<String> {
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/g1-bench/reduit/p1-petit.json");
    let text = std::fs::read_to_string(source).unwrap();
    names
        .iter()
        .map(|name| {
            let variant = text.replace("\"name\": \"p1-petit\"", &format!("\"name\": \"{name}\""));
            let path = dir.join(format!("{name}.json"));
            std::fs::write(&path, variant).unwrap();
            path.to_string_lossy().into_owned()
        })
        .collect()
}

struct Batch {
    reports: Vec<Value>,
    summary: String,
}

/// Runs the binary with `cwd` as working directory; the batch must succeed.
fn run_bench(cwd: &Path, out_dir: &Path, profile_files: &[String]) -> Batch {
    let status = Command::new(env!("CARGO_BIN_EXE_g1_bench"))
        .arg(out_dir)
        .args(profile_files)
        .current_dir(cwd)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .unwrap();
    assert!(
        status.status.success(),
        "bench failed: {}",
        String::from_utf8_lossy(&status.stderr)
    );
    let reports = profile_files
        .iter()
        .map(|file| {
            let name = Path::new(file)
                .file_stem()
                .unwrap()
                .to_string_lossy()
                .into_owned();
            let text = std::fs::read_to_string(out_dir.join(format!("{name}.json"))).unwrap();
            serde_json::from_str(&text).unwrap()
        })
        .collect();
    let summary = std::fs::read_to_string(out_dir.join("resume.md")).unwrap();
    Batch { reports, summary }
}

const MENTION: &str = "NON REPRODUCTIBLE";

#[test]
fn clean_repository_gives_a_reproducible_report() {
    // BG-T13a
    let repo = clean_repo("a");
    let outside = Scratch::new("a-out");
    let files = profiles(&outside.0, &["p1-petit"]);
    let batch = run_bench(&repo.0, &outside.0.join("out"), &files);
    let version = &batch.reports[0]["version"];
    assert_eq!(
        version["commit"],
        Value::String(git(&repo.0, &["rev-parse", "HEAD"]))
    );
    assert_eq!(version["modified"], Value::Bool(false));
    assert_eq!(version["reproducible"], Value::Bool(true));
    assert!(!batch.summary.contains(MENTION), "{}", batch.summary);
}

#[test]
fn modified_repository_is_flagged_not_reproducible() {
    // BG-T13b
    let repo = clean_repo("b");
    std::fs::write(repo.0.join("stray.txt"), "untracked\n").unwrap();
    let outside = Scratch::new("b-out");
    let files = profiles(&outside.0, &["p1-petit"]);
    let batch = run_bench(&repo.0, &outside.0.join("out"), &files);
    let version = &batch.reports[0]["version"];
    assert_eq!(version["modified"], Value::Bool(true));
    assert_eq!(version["reproducible"], Value::Bool(false));
    assert!(batch.summary.contains(MENTION), "{}", batch.summary);
}

#[test]
fn outside_any_repository_the_bench_measures_and_flags() {
    // BG-T13c
    let nowhere = Scratch::new("c");
    let files = profiles(&nowhere.0, &["p1-petit"]);
    let batch = run_bench(&nowhere.0, &nowhere.0.join("out"), &files);
    let version = &batch.reports[0]["version"];
    assert!(version["commit"].is_null(), "{version}");
    assert!(version["modified"].is_null(), "{version}");
    assert_eq!(version["reproducible"], Value::Bool(false));
    assert!(batch.summary.contains(MENTION), "{}", batch.summary);
}

#[test]
fn files_written_by_the_bench_do_not_dirty_later_reports() {
    // BG-T13d
    let repo = clean_repo("d");
    let outside = Scratch::new("d-out");
    let files = profiles(&outside.0, &["p1-petit", "p1-petit-bis"]);
    let batch = run_bench(&repo.0, &repo.0.join("out"), &files);
    for report in &batch.reports {
        assert_eq!(
            report["version"]["modified"],
            Value::Bool(false),
            "{}",
            report["version"]
        );
    }
    for report in &batch.reports {
        assert_eq!(report["version"]["reproducible"], Value::Bool(true));
    }
    assert!(!batch.summary.contains(MENTION), "{}", batch.summary);
}
