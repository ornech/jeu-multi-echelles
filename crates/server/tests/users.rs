//! The users of the server, the saves and the manager that keeps them (`server manage`).

use std::path::PathBuf;

use ed25519_dalek::SigningKey;
use protocol::signing::encode_device_key;
use serde_json::{Value, json};
use server::manager::{Manager, Places};
use server::persistence::Store;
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

/// A user added after the start of a game takes its seat at the next new game, and a save comes
/// back with the users it had.
#[test]
fn a_restored_save_brings_its_users_back() {
    let folder = folder("restore");
    let state = folder.join("world");
    let mut manager = manager(&folder);
    let first = starting::load(&root()).expect("starting world");
    drop(Store::open(&state, first.kernel, &first.zero_snapshot).expect("first run"));

    let vessels = ask(&mut manager, "/vessels", &Value::Null).expect("vessels");
    let key = encode_device_key(&SigningKey::from_bytes(&[7; 32]).verifying_key());
    let friend = json!({ "account": "friend", "vessel": vessels[0]["vessel"], "public_key": key, "alone": true });
    ask(&mut manager, "/user", &friend).expect("user added");
    assert_eq!(users::of_current_run(&state), Ok(Vec::new()));
    assert_eq!(users::enrolments(&state, &[]).as_deref(), Ok(""));
    let enrolled = users::enrolments(&state, &["friend".to_owned()]).expect("enrolments");
    assert!(enrolled.contains(&key));

    let copy = ask(&mut manager, "/copy", &json!({})).expect("copy")["run"].clone();
    ask(&mut manager, "/reset", &json!({})).expect("new game");
    let seats = users::of_current_run(&state).expect("users of the run");
    assert_eq!(seats.len(), 1);
    assert!(seats[0].alone && seats[0].public_key.is_none());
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

/// Two users have neither the same vessel nor the same device.
#[test]
fn users_share_neither_vessel_nor_device() {
    let folder = folder("shared");
    let mut manager = manager(&folder);
    let vessels = ask(&mut manager, "/vessels", &Value::Null).expect("vessels");
    let key = encode_device_key(&SigningKey::from_bytes(&[9; 32]).verifying_key());
    let user = |account: &str, vessel: usize, key: &str| json!({ "account": account, "vessel": vessels[vessel]["vessel"], "public_key": key });
    ask(&mut manager, "/user", &user("a", 0, &key)).expect("added");
    for (refused, reason) in [
        (user("b", 0, ""), "genesis.unknown_vessel"),
        (user("b", 1, &key), "users.key_taken"),
        (user("b", 1, "x"), "users.key_malformed"),
        (user(" ", 1, ""), "users.account_malformed"),
    ] {
        assert_eq!(ask(&mut manager, "/user", &refused), Err(reason.to_owned()));
    }
    ask(&mut manager, "/user/remove", &json!({ "account": "a" })).expect("removed");
    ask(&mut manager, "/user", &user("b", 0, &key)).expect("the vessel and the device are free");
    std::fs::remove_dir_all(&folder).expect("test folder removed");
}
