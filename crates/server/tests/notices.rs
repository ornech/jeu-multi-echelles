//! QD-T10 (`specs/noyau/controles-des-donnees-du-monde.md`, section 3.4): the launch of the
//! server writes the unloaded data on its error output. Since 2026-12-03 the server runs the
//! starting world (`specs/noyau/serveur-sur-le-monde-de-depart.md`): the expected notices are
//! those of its data.

use std::path::Path;
use std::process::Command;

#[test]
fn the_launch_signals_the_unloaded_data() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let work = Path::new(env!("CARGO_TARGET_TMPDIR")).join("notices");
    std::fs::create_dir_all(&work).expect("a directory");
    let enrolments = work.join("enrolments.json");
    let _ = std::fs::remove_file(&enrolments);
    // Its own run folder: a run saved by an older starting world would refuse the launch.
    let state = work.join("state");
    let _ = std::fs::remove_dir_all(&state);
    // An address nothing can listen on: the launch stops after the loading.
    let output = Command::new(env!("CARGO_BIN_EXE_server"))
        .args(["run", "--listen", "not-an-address"])
        .arg("--data")
        .arg(&root)
        .arg("--state")
        .arg(&state)
        .arg("--enrolments")
        .arg(&enrolments)
        .arg("--cert-out")
        .arg(work.join("cert.der"))
        .output()
        .expect("the server starts");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "{stderr}");
    let expected = server::starting::load(&root)
        .expect("the starting world")
        .notices;
    assert!(!expected.is_empty());
    let written: Vec<&str> = stderr
        .lines()
        .filter_map(|line| line.strip_prefix("[world] "))
        // Each line carries the UTC time of day before the notice.
        .map(|line| line.split_once(' ').map_or(line, |(_, notice)| notice))
        .collect();
    assert_eq!(written, expected);
}
