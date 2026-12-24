//! The users of the server, the saves and the manager that keeps them (`server manage`).

use std::path::PathBuf;

use protocol::signing::{encode_device_key, invitation_key};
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
    let friend = json!({ "account": "friend", "vessel": vessels[0]["vessel"], "alone": true });
    ask(&mut manager, "/user", &friend).expect("user added");
    assert_eq!(users::of_current_run(&state), Ok(Vec::new()));
    assert_eq!(users::enrolments(&state, &[]).as_deref(), Ok(""));
    let enrolled = users::enrolments(&state, &["friend".to_owned()]).expect("enrolments");
    let line: Value = serde_json::from_str(enrolled.trim()).expect("one line");
    assert!(!line["public_key"].as_str().unwrap_or_default().is_empty());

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
    let mut told = |path: &str| {
        if !path.is_empty() {
            ask(&mut manager, path, &json!({ "account": "a" })).expect("done");
        }
        ask(&mut manager, "/state", &Value::Null).expect("state")["users"].clone()
    };
    let before = told("");
    assert_ne!(before[0]["invitation"], before[1]["invitation"]);
    assert_eq!(told(""), before, "an invitation lasts");
    let after = told("/user/invite");
    assert_ne!(after[0]["invitation"], before[0]["invitation"]);
    assert_eq!(after[1], before[1]);
    assert_eq!(told("/user/remove").as_array().map(Vec::len), Some(1));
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
    let told = ask(&mut manager(&folder), "/state", &Value::Null).expect("state");
    let invitation = told["users"][0]["invitation"].as_str().expect("invitation");
    let code = invitation.split('#').nth(1).expect("certificate#code");
    assert_eq!(code.len(), 22);
    let key = encode_device_key(&invitation_key(code).verifying_key());
    let enrolled = || users::enrolments(&state, &["former".to_owned()]).expect("enrolments");
    assert!(enrolled().contains(&key));
    // A new invitation closes the door to the former one.
    users::invite_again(&state, "former").expect("invited again");
    assert!(!enrolled().contains(&key));
    std::fs::remove_dir_all(&folder).expect("test folder removed");
}
