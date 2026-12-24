//! The users of the server: the seat each one takes in a new game, and the invitation that lets
//! its player in.
//! The list is kept beside the run (`users.json`); a run keeps the seats it was opened with, so
//! a new user or another vessel waits for the next new game, a new invitation for the next start.

use std::path::Path;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use protocol::signing::{encode_device_key, invitation_key};
use serde::{Deserialize, Serialize};
use starting_world::{Sources, User};

use crate::entropy::{Entropy, SystemEntropy};
use crate::persistence::Store;

const FILE: &str = "users.json";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seat {
    pub account: String,
    pub vessel: String,
    pub establishment: String,
    pub moored: bool,
    #[serde(default)]
    pub alone: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invitation: Option<String>,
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

/// The planned seats, each with its invitation code: one that lacks it receives it.
pub fn invited(root: &Path) -> Result<Vec<Seat>, String> {
    let mut seats = planned(root)?;
    if seats.iter().any(|seat| seat.invitation.is_none()) {
        for seat in &mut seats {
            seat.invitation.get_or_insert_with(new_code);
        }
        write(root, &seats)?;
    }
    Ok(seats)
}

fn new_code() -> String {
    let mut code = [0_u8; 16];
    SystemEntropy.fill(&mut code);
    URL_SAFE_NO_PAD.encode(code)
}

/// The seats the run in the folder was opened with, or those of the first run to come.
pub fn of_current_run(root: &Path) -> Result<Vec<Seat>, String> {
    match Store::current(root)? {
        Some(run) => Ok(run.users),
        None => for_new_run(root),
    }
}

/// The planned seats as a run keeps them, without the invitations.
pub fn for_new_run(root: &Path) -> Result<Vec<Seat>, String> {
    let mut seats = planned(root)?;
    for seat in &mut seats {
        seat.invitation = None;
    }
    Ok(seats)
}

fn write(root: &Path, seats: &[Seat]) -> Result<(), String> {
    std::fs::create_dir_all(root).map_err(|_| "users.io".to_owned())?;
    let bytes = serde_json::to_vec_pretty(seats).map_err(|_| "users.malformed".to_owned())?;
    crate::persistence::atomic_write(&root.join(FILE), &bytes).map_err(|_| "users.io".to_owned())
}

/// Adds the user `account`, or changes it: its vessel, with or without the rest of its crew.
pub fn set(
    root: &Path,
    sources: &Sources,
    account: &str,
    vessel: &str,
    alone: bool,
) -> Result<(), String> {
    let account = account.trim();
    if account.is_empty() || account.chars().count() > 40 || account.chars().any(char::is_control) {
        return Err("users.account_malformed".to_owned());
    }
    let mut seats = invited(root)?;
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
        invitation: Some(known.map_or_else(new_code, |index| {
            seats[index].invitation.clone().unwrap_or_else(new_code)
        })),
    };
    match known {
        Some(index) => seats[index] = seat,
        None => seats.push(seat),
    }
    write(root, &seats)
}

/// Gives the user `account` another invitation: from the next start, the former one opens
/// nothing.
pub fn invite_again(root: &Path, account: &str) -> Result<(), String> {
    let mut seats = planned(root)?;
    let seat = seats
        .iter_mut()
        .find(|seat| seat.account == account)
        .ok_or("users.unknown")?;
    seat.invitation = Some(new_code());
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

/// The keys the invitations give the users the run knows, in the form of the enrollment file.
pub fn enrolments(root: &Path, accounts: &[String]) -> Result<String, String> {
    let mut lines = String::new();
    for seat in invited(root)? {
        if let (Some(code), true) = (&seat.invitation, accounts.contains(&seat.account)) {
            let key = encode_device_key(&invitation_key(code).verifying_key());
            lines.push_str(
                &serde_json::json!({ "account": seat.account, "public_key": key }).to_string(),
            );
            lines.push('\n');
        }
    }
    Ok(lines)
}
