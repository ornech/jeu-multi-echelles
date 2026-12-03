//! The server on the starting world (`specs/noyau/serveur-sur-le-monde-de-depart.md`): SM-T01,
//! SM-T05 for the option of the server, SM-T07. The attribution of the characters (SM-T02 to
//! SM-T05) is checked by the scenarios of `comptes_du_monde_de_depart.feature`.

mod common;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use common::{Probe, open, position, world_rig_timed};
use kernel::{EntityId, Kernel, Payload};
use protocol::message::{ServerMessage, ViewContent};
use server::starting::{self, StartingWorld};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The starting world, loaded once.
fn world() -> &'static StartingWorld {
    static WORLD: OnceLock<StartingWorld> = OnceLock::new();
    WORLD.get_or_init(|| starting::load(&root()).expect("the starting world loads"))
}

/// The first account of the game file: test data, read from the file.
fn first_account() -> String {
    let game = std::fs::read_to_string(root().join("data/monde-depart/partie.toml"))
        .expect("the game file");
    let line = game
        .lines()
        .find_map(|l| l.trim().strip_prefix("compte = \""))
        .expect("an account");
    line.trim_end_matches('"').to_string()
}

fn controlled(kernel: &Kernel) -> EntityId {
    kernel
        .controlled_character(&first_account())
        .expect("the account controls a character")
}

/// SM-T01: the FactLog holds the definitions of the catalogue then one checkpoint, and the account of the game
/// file controls a character.
#[test]
fn sm_t01_the_server_starts_on_the_starting_world() {
    let kernel = &world().kernel;
    let facts = kernel.fact_log().facts();
    let (last, definitions) = facts.split_last().expect("facts");
    assert!(last.payload().as_checkpoint().is_some());
    // Before it, the catalogue only: no fact creates an object of the world.
    assert!(!definitions.is_empty());
    assert!(definitions.iter().all(|f| !f.payload().is_creation()));
    assert!(
        definitions
            .iter()
            .all(|f| f.payload().as_checkpoint().is_none())
    );
    controlled(kernel);
}

/// SM-T07: a client connected with that account obtains its position: the place of its
/// character, aboard its vessel.
#[test]
fn sm_t07_the_account_obtains_its_position() {
    let kernel = world().kernel.clone();
    let character = controlled(&kernel);
    let place = kernel.location_of(character).expect("a place");
    let probe = Probe {
        kernel: Arc::new(Mutex::new(kernel)),
        calls: Arc::default(),
        control: Arc::new(Mutex::new(None::<HashMap<String, u64>>)),
        pause: Duration::ZERO,
    };
    let rig = world_rig_timed(probe, world().time);
    let mut client = open(&rig.server, 1);
    let reply = position(&mut client, 1);
    match reply.send {
        Some(ServerMessage::View {
            content: ViewContent::Position {
                place: answered, ..
            },
            ..
        }) => assert_eq!(answered, place.0),
        other => panic!("{other:?}"),
    }
}

/// SM-T05, option of the server: the database is refused before any listening.
#[test]
fn sm_t05_the_server_refuses_the_database() {
    let work = Path::new(env!("CARGO_TARGET_TMPDIR")).join("starting");
    std::fs::create_dir_all(&work).expect("a directory");
    let output = Command::new(env!("CARGO_BIN_EXE_server"))
        .args(["run", "--pg-config"])
        .arg(work.join("absent.json"))
        .arg("--data")
        .arg(root())
        .arg("--enrolments")
        .arg(work.join("enrolments.json"))
        .arg("--cert-out")
        .arg(work.join("cert.der"))
        .output()
        .expect("the server starts");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert_eq!(stderr.trim(), "world.database_not_supported");
    assert!(
        !work.join("cert.der").exists(),
        "nothing written before the refusal"
    );
}
