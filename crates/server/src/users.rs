//! The users of the server: the seat each one takes in a new game, and the device it plays from.
//! The list is kept beside the run (`users.json`); a run keeps the seats it was opened with, so
//! a new user or another vessel waits for the next new game, a new device for the next start.

use std::path::Path;

use protocol::signing::{device_key, encode_device_key};
use serde::{Deserialize, Serialize};
use starting_world::{Sources, User};

use crate::persistence::Store;

const FILE: &str = "users.json";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seat {
    pub account: String,
    pub vessel: String,
    pub establishment: String,
    pub moored: bool,
    #[serde(default)]
    pub alone: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub public_key: Option<String>,
}

impl Seat {
    fn user(&self) -> User {
        User {
            account: self.account.clone(),
            vessel: self.vessel.clone(),
            establishment: self.establishment.clone(),
            moored: self.moored,
            alone: self.alone,
        }
    }
}

/// The seats as the starting world takes them.
pub fn seated(seats: &[Seat]) -> Vec<User> {
    seats.iter().map(Seat::user).collect()
}

/// The users of the next new game; none before any is added.
pub fn planned(root: &Path) -> Result<Vec<Seat>, String> {
    match std::fs::read(root.join(FILE)) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| "users.malformed".to_owned()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(_) => Err("users.io".to_owned()),
    }
}

/// The seats the run in the folder was opened with, or those of the first run to come.
pub fn of_current_run(root: &Path) -> Result<Vec<Seat>, String> {
    match Store::current(root)? {
        Some(run) => Ok(run.users),
        None => for_new_run(root),
    }
}

/// The planned seats as a run keeps them, without the devices.
pub fn for_new_run(root: &Path) -> Result<Vec<Seat>, String> {
    let mut seats = planned(root)?;
    for seat in &mut seats {
        seat.public_key = None;
    }
    Ok(seats)
}

fn write(root: &Path, seats: &[Seat]) -> Result<(), String> {
    std::fs::create_dir_all(root).map_err(|_| "users.io".to_owned())?;
    let bytes = serde_json::to_vec_pretty(seats).map_err(|_| "users.malformed".to_owned())?;
    crate::persistence::atomic_write(&root.join(FILE), &bytes).map_err(|_| "users.io".to_owned())
}

/// Adds the user `account`, or changes it: its vessel, with or without the rest of
/// its crew, and the public key of its device, empty
/// when it is not known yet.
pub fn set(
    root: &Path,
    sources: &Sources,
    account: &str,
    vessel: &str,
    alone: bool,
    key: &str,
) -> Result<(), String> {
    let account = account.trim();
    if account.is_empty() || account.chars().count() > 40 || account.chars().any(char::is_control) {
        return Err("users.account_malformed".to_owned());
    }
    let public_key = match key.trim() {
        "" => None,
        key => Some(encode_device_key(
            &device_key(key).map_err(|_| "users.key_malformed".to_owned())?,
        )),
    };
    let mut seats = planned(root)?;
    if public_key.is_some()
        && seats
            .iter()
            .any(|s| s.account != account && s.public_key == public_key)
    {
        return Err("users.key_taken".to_owned());
    }
    let known = seats.iter().position(|s| s.account == account);
    let user = match known {
        Some(index) if seats[index].vessel == vessel => User {
            alone,
            ..seats[index].user()
        },
        _ => starting_world::seat(sources, &seated(&seats), account, vessel, alone)
            .map_err(|e| e.reason.to_owned())?,
    };
    let seat = Seat {
        account: user.account,
        vessel: user.vessel,
        establishment: user.establishment,
        moored: user.moored,
        alone: user.alone,
        public_key,
    };
    match known {
        Some(index) => seats[index] = seat,
        None => seats.push(seat),
    }
    write(root, &seats)
}

/// Takes the user `account` off the list.
pub fn remove(root: &Path, account: &str) -> Result<(), String> {
    let mut seats = planned(root)?;
    let count = seats.len();
    seats.retain(|s| s.account != account);
    if seats.len() == count {
        return Err("users.unknown".to_owned());
    }
    write(root, &seats)
}

/// The devices of the users the run knows, in the form of the enrollment file.
pub fn enrolments(root: &Path, accounts: &[String]) -> Result<String, String> {
    let mut lines = String::new();
    for seat in planned(root)? {
        if let (Some(key), true) = (&seat.public_key, accounts.contains(&seat.account)) {
            lines.push_str(
                &serde_json::json!({ "account": seat.account, "public_key": key }).to_string(),
            );
            lines.push('\n');
        }
    }
    Ok(lines)
}
