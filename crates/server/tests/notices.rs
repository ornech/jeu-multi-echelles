//! QD-T10 (`specs/noyau/controles-des-donnees-du-monde.md`, section 3.4): the launch of the
//! server writes the unloaded data on its error output.

use std::path::Path;
use std::process::Command;

#[test]
fn the_launch_signals_the_unloaded_data() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let work = Path::new(env!("CARGO_TARGET_TMPDIR")).join("notices");
    std::fs::create_dir_all(&work).expect("a directory");
    let enrolments = work.join("enrolments.json");
    let _ = std::fs::remove_file(&enrolments);
    // An address nothing can listen on: the launch stops after the loading.
    let output = Command::new(env!("CARGO_BIN_EXE_server"))
        .args(["run", "--from-files", "--listen", "not-an-address"])
        .arg("--data")
        .arg(root)
        .arg("--enrolments")
        .arg(&enrolments)
        .arg("--cert-out")
        .arg(work.join("cert.der"))
        .output()
        .expect("the server starts");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "{stderr}");
    assert!(
        stderr
            .lines()
            .any(|line| line == "[world] world.column_not_loaded lieu quartier 1"),
        "{stderr}"
    );
}
