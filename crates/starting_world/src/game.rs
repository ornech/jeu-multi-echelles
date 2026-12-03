//! The game file `partie.toml` (`specs/noyau/serveur-sur-le-monde-de-depart.md`, sections 3
//! and 4): the root of the genesis, and for each account the establishment where it receives a
//! crew member of a moored vessel, drawn by a counter-based draw.

use std::collections::BTreeSet;

use toml::{Table, Value};

use crate::{LoadError, draw, refuse};

/// The draw type of the accounts.
const DRAW: &str = "compte";

/// One account and the name of its establishment.
pub(crate) struct Account {
    pub account: String,
    pub establishment: String,
}

pub(crate) struct Game {
    pub root: u64,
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
        .find(|k| !["racine", "compte"].contains(&k.as_str()))
    {
        return malformed(key.clone());
    }
    let root = match file.get("racine") {
        Some(Value::Integer(n)) if *n > 0 => u64::try_from(*n).or_else(|_| malformed("racine"))?,
        _ => return malformed("racine"),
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
        if let Some(key) = t
            .keys()
            .find(|k| !["compte", "etablissement"].contains(&k.as_str()))
        {
            return malformed(key.clone());
        }
        let field = |key: &str| match t.get(key) {
            Some(Value::String(s)) => Ok(s.clone()),
            _ => malformed(key),
        };
        let account = field("compte")?;
        let establishment = field("etablissement")?;
        if account.is_empty() || !seen.insert(account.clone()) {
            return refuse("genesis.duplicate_account", account);
        }
        accounts.push(Account {
            account,
            establishment,
        });
    }
    Ok(Game { root, accounts })
}

/// For each account in the order of the file, the member it controls: one of `candidates(place)`,
/// the members of the vessels moored at that establishment in id order, not yet taken, drawn
/// under `root` with the rank of the account. `place` gives the establishment of a name.
pub(crate) fn assign(
    game: &Game,
    root: u64,
    place: impl Fn(&str) -> Option<usize>,
    candidates: impl Fn(usize) -> Vec<usize>,
) -> Result<Vec<(usize, String)>, LoadError> {
    let mut taken = BTreeSet::new();
    let mut controlled = Vec::new();
    for (rank, a) in (0_u64..).zip(&game.accounts) {
        let Some(at) = place(&a.establishment) else {
            return refuse("genesis.unknown_place", a.establishment.clone());
        };
        let free: Vec<usize> = candidates(at)
            .into_iter()
            .filter(|m| !taken.contains(m))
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
