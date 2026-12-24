//! The game file `partie.toml` (`specs/noyau/serveur-sur-le-monde-de-depart.md`, sections 3
//! and 4): the root of the genesis, and for each account the establishment where it controls a
//! crew member. A game account may name the vessel explicitly when the starting position of an
//! existing player vessel must be changed without changing its crew.

use std::collections::BTreeSet;

use serde_json::json;
use toml::{Table, Value};

use crate::{LoadError, draw, refuse};

/// The draw type of the accounts.
const DRAW: &str = "compte";

/// Where the vessel of an account's character stands at its establishment.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Situation {
    /// Moored at one of its docks (`a_quai`).
    Moored,
    /// Holding near it, not moored (`en_attente`).
    Holding,
}

/// One account, the name of its establishment, the desired situation of its vessel there, and,
/// when given, the exact vessel and profession of the member it controls.
pub(crate) struct Account {
    pub account: String,
    pub establishment: String,
    pub situation: Situation,
    pub vessel: Option<String>,
    pub profession: Option<String>,
    /// The rest of the crew of the named vessel does not exist (`seul`).
    pub alone: bool,
}

/// The seat a user holds in a game: its account, the vessel it owns and commands, and where that
/// vessel starts.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct User {
    pub account: String,
    pub vessel: String,
    pub establishment: String,
    pub moored: bool,
    /// Without the rest of its crew, whose places are left to other players.
    pub alone: bool,
}

pub(crate) struct Game {
    pub root: u64,
    /// The types of the organizations whose vessels are offered to the users.
    pub offered: Vec<String>,
    pub accounts: Vec<Account>,
}

fn malformed<T>(detail: impl Into<String>) -> Result<T, LoadError> {
    refuse("genesis.game_file_malformed", detail)
}

/// Reads the game file; a refusal names the faulty field or account.
pub(crate) fn read(text: &str) -> Result<Game, LoadError> {
    let file: Table = match text.parse() {
        Ok(file) => file,
        Err(e) => return malformed(e.to_string()),
    };
    if let Some(key) = file
        .keys()
        .find(|k| !["racine", "vaisseaux_proposes", "compte"].contains(&k.as_str()))
    {
        return malformed(key.clone());
    }
    let root = match file.get("racine") {
        Some(Value::Integer(n)) if *n > 0 => u64::try_from(*n).or_else(|_| malformed("racine"))?,
        _ => return malformed("racine"),
    };
    let offered = match file.get("vaisseaux_proposes") {
        None => Vec::new(),
        Some(_) => crate::strings(&file, "vaisseaux_proposes").or_else(|e| malformed(e.detail))?,
    };
    let items = match file.get("compte") {
        None => Vec::new(),
        Some(Value::Array(items)) => items.clone(),
        Some(_) => return malformed("compte"),
    };
    let mut seen = BTreeSet::new();
    let mut accounts = Vec::new();
    for item in items {
        let Some(t) = item.as_table() else {
            return malformed("compte");
        };
        if let Some(key) = t.keys().find(|k| {
            ![
                "compte",
                "etablissement",
                "situation",
                "vaisseau",
                "metier",
                "seul",
            ]
            .contains(&k.as_str())
        }) {
            return malformed(key.clone());
        }
        let field = |key: &str| match t.get(key) {
            Some(Value::String(s)) => Ok(s.clone()),
            _ => malformed(key),
        };
        let account = field("compte")?;
        let establishment = field("etablissement")?;
        let situation = match field("situation")?.as_str() {
            "a_quai" => Situation::Moored,
            "en_attente" => Situation::Holding,
            _ => return malformed("situation"),
        };
        let vessel = match t.get("vaisseau") {
            None => None,
            Some(Value::String(s)) if !s.is_empty() => Some(s.clone()),
            Some(_) => return malformed("vaisseau"),
        };
        let profession = match t.get("metier") {
            None => None,
            Some(Value::String(s)) if !s.is_empty() => Some(s.clone()),
            Some(_) => return malformed("metier"),
        };
        let alone = match t.get("seul") {
            None => false,
            Some(Value::Boolean(alone)) => *alone,
            Some(_) => return malformed("seul"),
        };
        if account.is_empty() || !seen.insert(account.clone()) {
            return refuse("genesis.duplicate_account", account);
        }
        accounts.push(Account {
            account,
            establishment,
            situation,
            vessel,
            profession,
            alone,
        });
    }
    Ok(Game {
        root,
        offered,
        accounts,
    })
}

/// The game file `text` with the seats of `users`: a user takes the place of the account of the
/// same name, or comes after the others, with the profession of the first account of the file.
pub fn with_users(text: &str, users: &[User]) -> Result<String, LoadError> {
    let mut game = read(text)?;
    let profession = game.accounts.first().and_then(|a| a.profession.clone());
    for user in users {
        let seat = Account {
            account: user.account.clone(),
            establishment: user.establishment.clone(),
            situation: if user.moored {
                Situation::Moored
            } else {
                Situation::Holding
            },
            vessel: Some(user.vessel.clone()),
            profession: profession.clone(),
            alone: user.alone,
        };
        match game.accounts.iter_mut().find(|a| a.account == user.account) {
            Some(account) => *account = seat,
            None => game.accounts.push(seat),
        }
    }
    // The strings of JSON are basic strings of TOML.
    let mut merged = format!(
        "racine = {}\nvaisseaux_proposes = {}\n",
        game.root,
        json!(game.offered)
    );
    for a in &game.accounts {
        merged.push_str(&format!(
            "\n[[compte]]\ncompte = {}\netablissement = {}\nsituation = \"{}\"\n",
            json!(a.account),
            json!(a.establishment),
            match a.situation {
                Situation::Moored => "a_quai",
                Situation::Holding => "en_attente",
            }
        ));
        if a.alone {
            merged.push_str("seul = true\n");
        }
        for (key, value) in [("vaisseau", &a.vessel), ("metier", &a.profession)] {
            if let Some(value) = value {
                merged.push_str(&format!("{key} = {}\n", json!(value)));
            }
        }
    }
    Ok(merged)
}

/// For each account in the order of the file, the member it controls: one of
/// `candidates(place, situation, vessel)`, the members of the vessels in that situation at that
/// establishment in id order, optionally restricted to the named vessel, of the profession of
/// the account when it names one (`profession` gives that of a member), not yet taken, drawn
/// under `root` with the rank of the account.
/// `place` gives the establishment of a name.
pub(crate) fn assign(
    game: &Game,
    root: u64,
    place: impl Fn(&str) -> Option<usize>,
    candidates: impl Fn(usize, Situation, Option<&str>) -> Vec<usize>,
    profession: impl Fn(usize) -> String,
) -> Result<Vec<(usize, String)>, LoadError> {
    let mut taken = BTreeSet::new();
    let mut controlled = Vec::new();
    for (rank, a) in (0_u64..).zip(&game.accounts) {
        let Some(at) = place(&a.establishment) else {
            return refuse("genesis.unknown_place", a.establishment.clone());
        };
        let free: Vec<usize> = candidates(at, a.situation, a.vessel.as_deref())
            .into_iter()
            .filter(|m| !taken.contains(m))
            .filter(|m| a.profession.as_ref().is_none_or(|p| *p == profession(*m)))
            .collect();
        let count = u64::try_from(free.len()).unwrap_or(u64::MAX);
        if count == 0 {
            return refuse("genesis.no_character_available", a.establishment.clone());
        }
        let index = usize::try_from(draw(root, DRAW, rank, 0) % count).unwrap_or(0);
        taken.insert(free[index]);
        controlled.push((free[index], a.account.clone()));
    }
    Ok(controlled)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = r#"
racine = 7
[[compte]]
compte = "a"
etablissement = "E"
situation = "en_attente"
metier = "commandant"
"#;

    /// An account naming a profession controls a member of that profession, whatever the draw.
    #[test]
    fn an_account_with_a_profession_controls_a_member_of_it() {
        let game = read(FILE).expect("game file");
        let jobs = ["matelot", "mecanicien", "commandant", "matelot"];
        for root in 1..50 {
            let controlled = assign(
                &game,
                root,
                |_| Some(0),
                |_, _, _| (0..jobs.len()).collect(),
                |m| jobs[m].to_string(),
            )
            .expect("assigned");
            assert_eq!(controlled, vec![(2, "a".to_string())], "root {root}");
        }
    }

    /// No member of the profession at the establishment: the genesis is refused.
    #[test]
    fn no_member_of_the_profession_is_refused() {
        let game = read(FILE).expect("game file");
        let refused = assign(
            &game,
            1,
            |_| Some(0),
            |_, _, _| vec![0, 1],
            |_| "matelot".into(),
        );
        assert!(refused.is_err());
    }

    #[test]
    fn an_empty_profession_is_malformed() {
        assert!(read(&FILE.replace("\"commandant\"", "\"\"")).is_err());
    }
}
