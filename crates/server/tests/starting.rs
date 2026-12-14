//! The server on the starting world (`specs/noyau/serveur-sur-le-monde-de-depart.md`): SM-T01,
//! SM-T05 for the option of the server, SM-T07. The attribution of the characters (SM-T02 to
//! SM-T05) is checked by the scenarios of `comptes_du_monde_de_depart.feature`.

mod common;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use common::{
    ACCOUNT, CountingEntropy, ManualClock, Probe, enrolments_of, open, position, world_rig_timed,
};
use kernel::{EntityId, Kernel, Payload};
use protocol::message::{ServerMessage, ViewContent};
use server::connection::Server;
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

#[test]
fn the_fifty_establishments_have_port_generator_entries() {
    let loaded = world();
    assert_eq!(loaded.layouts.known_places(), 50);
    let first = loaded
        .layouts
        .layout(EntityId(1))
        .expect("the port can be assembled")
        .expect("the first place is an establishment");
    let port: serde_json::Value = serde_json::from_str(&first).unwrap();
    assert_eq!(port["id"], "kourou");
    assert!(!port["modules"].as_array().unwrap().is_empty());
    assert_eq!(port["dock_footprints"].as_array().unwrap().len(), 20);
    let active = loaded
        .kernel
        .place_layout(EntityId(1))
        .expect("the zero-state plan");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(active.1).unwrap(),
        port
    );
}

#[test]
fn a_moored_player_receives_the_recorded_port_plan() {
    let loaded = starting::load(&root()).expect("the starting world");
    let server = Server::with_restored_world_and_layouts(
        enrolments_of(&[(ACCOUNT, 1)]),
        Arc::new(ManualClock::default()),
        Box::new(CountingEntropy::default()),
        Box::new(loaded.kernel),
        loaded.time,
        None,
        0,
        Some(loaded.layouts),
    );
    let client = open(&server, 1);
    assert!(client.conn.port_key().is_some());
    let ServerMessage::PortLayout { dock, layout, .. } = client
        .conn
        .port_layout(1)
        .expect("the plan is generated")
        .expect("a moored vessel has a port")
    else {
        panic!("a port layout was expected");
    };
    assert!(dock > 0);
    assert_eq!(layout["id"], "kourou");
    let ServerMessage::PortLayout { layout: again, .. } = client
        .conn
        .port_layout(2)
        .expect("the plan is read")
        .expect("the plan remains available")
    else {
        panic!("a port layout was expected");
    };
    assert_eq!(again, layout);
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
