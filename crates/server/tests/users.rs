//! The users of the server, the saves and the manager that keeps them (`server manage`).

mod common;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use protocol::signing::{encode_device_key, invitation_key};
use serde_json::{Value, json};
use server::advance::period_ms;
use server::connection::Server;
use server::logging::Logs;
use server::manager::{Manager, Places};
use server::persistence::Store;
use server::world_port::WorldTime;
use server::{starting, users};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn folder(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "users-{name}-{}-{:?}",
        std::process::id(),
        std::time::SystemTime::now()
    ));
    std::fs::create_dir_all(&folder).expect("test folder");
    folder
}

fn manager(folder: &std::path::Path) -> Manager {
    Manager::new(Places {
        data: root(),
        state: folder.join("world"),
        folder: folder.to_owned(),
        port: 0,
    })
}

fn ask(manager: &mut Manager, path: &str, body: &Value) -> Result<Value, String> {
    let method = if body.is_null() { "GET" } else { "POST" };
    manager.answer(method, path, body)
}

/// A game opens with the users of its time, and a save comes back with those it had.
#[test]
fn a_restored_save_brings_its_users_back() {
    let folder = folder("restore");
    let state = folder.join("world");
    let mut manager = manager(&folder);
    let first = starting::load(&root()).expect("starting world");
    drop(Store::open(&state, first.kernel, &first.zero_snapshot).expect("first run"));

    let vessels = ask(&mut manager, "/vessels", &Value::Null).expect("vessels");
    let friend = json!({ "account": "friend", "vessel": vessels[0]["vessel"], "alone": true });
    ask(&mut manager, "/user", &friend).expect("user added");
    assert_eq!(users::of_current_run(&state), Ok(Vec::new()));
    let invitation = json!({ "account": "friend" });
    ask(&mut manager, "/user/invitation", &invitation).expect("given at once");

    let copy = ask(&mut manager, "/copy", &json!({})).expect("copy")["run"].clone();
    ask(&mut manager, "/reset", &json!({})).expect("new game");
    let seats = users::of_current_run(&state).expect("users of the run");
    assert_eq!(seats.len(), 1);
    assert!(seats[0].alone && seats[0].invitation.is_none());
    let world = starting::load_with(&root(), &seats).expect("world with the user");
    let (store, kernel, _) =
        Store::open_with(&state, world.kernel, &world.zero_snapshot, &seats).expect("resumed");
    assert!(kernel.controlled_character("friend").is_some());
    // Nothing is replaced under a server that runs.
    for (path, body) in [("/reset", json!({})), ("/restore", json!({ "run": copy }))] {
        assert_eq!(
            ask(&mut manager, path, &body),
            Err("world.persistence_in_use".to_owned())
        );
    }
    drop(store);

    ask(&mut manager, "/restore", &json!({ "run": copy })).expect("restored");
    assert_eq!(users::of_current_run(&state), Ok(Vec::new()));
    let told = ask(&mut manager, "/saves", &Value::Null).expect("saves");
    assert_eq!(told["current"]["fits"], true);
    // The first run, its copy, and the run of the friend.
    let saves = told["saves"].as_array().expect("saves");
    assert_eq!(saves.len(), 3);
    assert!(saves.iter().all(|save| save["fits"] == true));
    std::fs::remove_dir_all(&folder).expect("test folder removed");
}

/// SM-T11: a user added while the server runs enters its world, and the game resumed has them.
#[tokio::test(flavor = "multi_thread")]
async fn a_user_added_while_the_server_runs_enters_the_game() {
    let folder = folder("arrival");
    let state = folder.join("world");
    let mut manager = manager(&folder);
    let start = starting::load(&root()).expect("starting world");
    let (store, kernel, reached) =
        Store::open(&state, start.kernel, &start.zero_snapshot).expect("first run");
    let time = WorldTime {
        k: 1000,
        region_tick_ms: 60_000,
    };
    let clock = Arc::new(common::ManualClock::default());
    let server = Server::with_restored_world(
        common::enrolments_of(&[]),
        clock.clone(),
        Box::new(common::CountingEntropy::default()),
        Box::new(kernel),
        time,
        Some(store),
        reached,
    );
    clock.advance(2 * period_ms(time));
    server.advance_step().expect("the world advances");
    let vessels = ask(&mut manager, "/vessels", &Value::Null).expect("vessels");
    let friend = json!({ "account": "friend", "vessel": vessels[0]["vessel"] });
    ask(&mut manager, "/user", &friend).expect("user added");
    let arrivals = tokio::spawn(server::arrivals::run(
        Arc::clone(&server),
        root(),
        state.clone(),
        Logs::default(),
    ));
    let mut told = Value::Null;
    for _ in 0..600 {
        tokio::time::sleep(Duration::from_millis(100)).await;
        told = ask(&mut manager, "/saves", &Value::Null).expect("saves");
        if told["current"]["arrivals"] == json!(["friend"]) {
            break;
        }
    }
    assert_eq!(told["current"]["arrivals"], json!(["friend"]));
    assert_eq!(told["current"]["fits"], true);
    arrivals.abort();
    assert!(arrivals.await.is_err());
    drop(server);

    let start = starting::load(&root()).expect("starting world");
    let (store, resumed, _) =
        Store::open(&state, start.kernel, &start.zero_snapshot).expect("resumed");
    assert!(resumed.controlled_character("friend").is_some());
    drop(store);
    std::fs::remove_dir_all(&folder).expect("test folder removed");
}

/// The players of the list are called by the name they connect under, to themselves and to others.
#[test]
fn a_user_is_called_by_its_connection_name() {
    let probe = common::Probe::load();
    let server = Server::with_world(
        common::enrolments_of(&[]),
        Arc::new(common::ManualClock::default()),
        Box::new(common::CountingEntropy::default()),
        Box::new(probe.clone()),
        common::world_time(),
    );
    let seat: users::Seat = serde_json::from_value(json!({
        "account": common::ACCOUNT, "vessel": "", "establishment": "", "moored": true,
    }))
    .expect("a seat");
    let called = || {
        let kernel = probe.kernel.lock().unwrap();
        let character = kernel
            .controlled_character(common::ACCOUNT)
            .expect("played");
        kernel.character_name(character).expect("named").to_owned()
    };
    assert_ne!(called(), common::ACCOUNT);
    server.recognise(&[seat]);
    assert_eq!(called(), common::ACCOUNT);
}

/// A save is deleted on demand, also while the server runs, and a game the present data no longer
/// lets anyone resume does not become a save when a new one replaces it.
#[test]
fn saves_nobody_can_restore_do_not_pile_up() {
    let folder = folder("saves");
    let state = folder.join("world");
    let mut manager = manager(&folder);
    let first = starting::load(&root()).expect("starting world");
    let (store, _, _) = Store::open(&state, first.kernel, &first.zero_snapshot).expect("first run");
    let runs = |manager: &mut Manager| -> Vec<u64> {
        let told = ask(manager, "/saves", &Value::Null).expect("saves");
        let saves = told["saves"].as_array().expect("saves");
        assert!(saves.iter().all(|save| save["bytes"].as_u64() > Some(0)));
        saves.iter().filter_map(|s| s["run"].as_u64()).collect()
    };
    for _ in 0..3 {
        ask(&mut manager, "/copy", &json!({})).expect("copy");
    }
    assert_eq!(runs(&mut manager), [4, 3, 2]);
    ask(&mut manager, "/save/remove", &json!({ "runs": [4, 2] })).expect("deleted");
    assert_eq!(runs(&mut manager), [3]);
    assert!(state.join("current.json").exists());
    for (body, reason) in [
        (json!({ "runs": [4] }), "world.persistence_save_unknown"),
        (
            json!({ "runs": ["../current"] }),
            "manager.request_malformed",
        ),
        (json!({}), "manager.request_malformed"),
    ] {
        assert_eq!(
            ask(&mut manager, "/save/remove", &body),
            Err(reason.to_owned())
        );
    }
    drop(store);

    // A game that can still be resumed is kept, whatever the page asks.
    ask(&mut manager, "/reset", &json!({ "discard": true })).expect("new game");
    assert_eq!(runs(&mut manager), [3, 1]);
    let outdate = || {
        let current = state.join("current.json");
        let mut run: Value =
            serde_json::from_slice(&std::fs::read(&current).expect("read")).expect("run");
        run["zero_hash"] = json!("0".repeat(64));
        std::fs::write(&current, run.to_string()).expect("written");
    };
    outdate();
    ask(&mut manager, "/reset", &json!({ "discard": true })).expect("new game");
    assert_eq!(runs(&mut manager), [3, 1]);
    // Without that word, it is kept.
    outdate();
    ask(&mut manager, "/reset", &json!({})).expect("new game");
    assert_eq!(runs(&mut manager).len(), 3);
    std::fs::remove_dir_all(&folder).expect("test folder removed");
}

/// Two users have neither the same vessel nor the same invitation.
#[test]
fn users_share_neither_vessel_nor_invitation() {
    let folder = folder("shared");
    let mut manager = manager(&folder);
    let vessels = ask(&mut manager, "/vessels", &Value::Null).expect("vessels");
    let user = |account: &str, vessel: usize| json!({ "account": account, "vessel": vessels[vessel]["vessel"] });
    ask(&mut manager, "/user", &user("a", 0)).expect("added");
    for (refused, reason) in [
        (user("b", 0), "genesis.unknown_vessel"),
        (user(" ", 1), "users.account_malformed"),
    ] {
        assert_eq!(ask(&mut manager, "/user", &refused), Err(reason.to_owned()));
    }
    ask(&mut manager, "/user", &user("b", 1)).expect("added");
    let given = |manager: &mut Manager| {
        ["a", "b"].map(|account| {
            ask(manager, "/user/invitation", &json!({ "account": account })).expect("invitation")
        })
    };
    let before = given(&mut manager);
    assert_ne!(before[0], before[1]);
    assert_eq!(given(&mut manager), before, "an invitation lasts");
    let a = json!({ "account": "a" });
    ask(&mut manager, "/user/invite", &a).expect("invited again");
    let after = given(&mut manager);
    assert_ne!(after[0], before[0]);
    assert_eq!(after[1], before[1]);
    ask(&mut manager, "/user/remove", &a).expect("removed");
    assert_eq!(
        ask(&mut manager, "/user/invitation", &a),
        Err("users.unknown".to_owned())
    );
    ask(&mut manager, "/user", &user("c", 0)).expect("the vessel is free");
    std::fs::remove_dir_all(&folder).expect("test folder removed");
}

/// A user kept before the invitations existed receives one without anything to do.
#[test]
fn a_former_user_receives_an_invitation() {
    let folder = folder("former");
    let state = folder.join("world");
    std::fs::create_dir_all(&state).expect("state folder");
    let former = json!([{ "account": "former", "vessel": "V", "establishment": "E", "moored": true, "public_key": "x" }]);
    std::fs::write(state.join("users.json"), former.to_string()).expect("written");
    let former = json!({ "account": "former" });
    let told = ask(&mut manager(&folder), "/user/invitation", &former).expect("told");
    let invitation = told["invitation"].as_str().expect("invitation");
    let code = invitation.split('#').nth(1).expect("certificate#code");
    assert_eq!(code.len(), 22);
    let key = encode_device_key(&invitation_key(code).verifying_key());
    let opened = || users::invited_keys(&users::planned(&state).expect("users"));
    assert_eq!(opened().get(&key).map(String::as_str), Some("former"));
    // A new invitation closes the door to the former one.
    users::invite_again(&state, "former").expect("invited again");
    assert!(!opened().contains_key(&key));
    std::fs::remove_dir_all(&folder).expect("test folder removed");
}
