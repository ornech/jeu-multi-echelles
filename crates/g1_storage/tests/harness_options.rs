//! PROVISIONAL(g1-storage): the acceptance harness is launched with the libtest options of the commands
//! documented for the bench (`cargo test ... -- --ignored`): it must accept them and print the exact
//! number of M12 scenarios it leaves out. No database: the child process has no home configuration.
use std::path::PathBuf;
use std::process::Command;

/// The acceptance executable built beside this test (harness = false, so it is a plain program). Cargo puts
/// each test target in its own `<build>/g1_storage/<hash>/out/` or in `deps/`: both layouts are searched.
fn acceptance() -> PathBuf {
    let own = std::env::current_exe().expect("test path");
    let dir = own.parent().expect("test directory");
    let mut places = vec![dir.to_path_buf()];
    if let Some(crate_dir) = dir.parent().and_then(|p| p.parent()) {
        for entry in std::fs::read_dir(crate_dir).into_iter().flatten().flatten() {
            places.push(entry.path().join("out"));
        }
    }
    let mut found: Vec<PathBuf> = places
        .iter()
        .flat_map(|place| std::fs::read_dir(place).into_iter().flatten().flatten())
        .map(|e| e.path())
        .filter(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            name.starts_with("acceptance-") && !name.contains('.')
        })
        .collect();
    found.sort_by_key(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok());
    found
        .pop()
        .expect("the acceptance executable is built: run `cargo test -p g1_storage` without --test")
}

fn launch(args: &[&str]) -> (bool, String) {
    let scratch = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("no-home");
    std::fs::create_dir_all(&scratch).expect("scratch home");
    let output = Command::new(acceptance())
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env_clear()
        .env("HOME", &scratch)
        .output()
        .expect("the harness starts");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    (output.status.success(), text)
}

#[test]
fn the_harness_accepts_the_ignored_option_and_the_other_libtest_ones() {
    let (ok, text) = launch(&[
        "--ignored",
        "--include-ignored",
        "--nocapture",
        "--test-threads",
        "1",
    ]);
    assert!(ok, "{text}");
    assert!(!text.contains("unexpected argument"), "{text}");
}

#[test]
fn the_default_run_counts_the_whole_rule_it_leaves_out_to_the_tag_filter() {
    let (ok, text) = launch(&["--ignored"]);
    assert!(ok, "{text}");
    let line = text
        .lines()
        .find(|l| l.starts_with("M12 non lancés"))
        .unwrap_or_else(|| panic!("no M12 line in {text}"));
    assert!(
        line.ends_with("(écartés par le filtre d'étiquettes)") && !line.contains(" 0 "),
        "{line}"
    );
}

#[test]
fn the_wip_run_without_the_configuration_counts_the_scenarios_needing_it() {
    let (ok, text) = launch(&["--ignored", "--tags", "@wip"]);
    assert!(ok, "{text}");
    let line = text
        .lines()
        .find(|l| l.starts_with("M12 non lancés"))
        .unwrap_or_else(|| panic!("no M12 line in {text}"));
    assert!(
        line.ends_with("(exige PostgreSQL ; fichier de configuration absent)")
            && !line.contains(" 0 "),
        "{line}"
    );
}
