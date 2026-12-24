//! The vessels a user of the server may be given, and the seat it takes with one of them.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::{LoadError, Rows, Sources, User, crew_places, game, load, refuse, with_users};

/// A vessel offered to the users: its name, its class, where it starts, and its crew.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct OfferedVessel {
    pub vessel: String,
    pub class: String,
    pub establishment: String,
    pub moored: bool,
    pub crew: i64,
    pub places: i64,
}

fn text(row: &Value, key: &str) -> String {
    row[key].as_str().unwrap_or_default().to_owned()
}

fn table<'a>(rows: &'a Rows, name: &str) -> impl Iterator<Item = &'a Value> {
    rows.get(name).into_iter().flatten()
}

/// The vessels of the organizations of the offered types that carry a member able to hold the
/// seat, in the order of the starting world. Those that already belong to a user are not in it.
pub fn offered_vessels(src: &Sources) -> Result<Vec<OfferedVessel>, LoadError> {
    let game = game::read(&src.game)?;
    let profession = game.accounts.first().and_then(|a| a.profession.as_deref());
    let rows = load(src, game.root)?;
    let places = crew_places(src)?;
    let owners: BTreeSet<i64> = table(&rows, "organisation")
        .filter(|o| game.offered.contains(&text(o, "type")))
        .filter_map(|o| o["id"].as_i64())
        .collect();
    let names: BTreeMap<i64, String> = table(&rows, "lieu")
        .filter_map(|l| Some((l["id"].as_i64()?, text(l, "nom"))))
        .collect();
    // The members of each crew, and whether one of them has the profession.
    let mut crews: BTreeMap<i64, (i64, bool)> = BTreeMap::new();
    for member in table(&rows, "personnage") {
        if let Some(crew) = member["appartenir_equipage"].as_i64() {
            let (count, able) = crews.entry(crew).or_default();
            *count += 1;
            *able |= profession.is_none_or(|p| text(member, "metier") == p);
        }
    }
    let crew_of: BTreeMap<i64, i64> = table(&rows, "equipage")
        .filter_map(|e| Some((e["exploiter"].as_i64()?, e["id"].as_i64()?)))
        .collect();
    Ok(table(&rows, "vaisseau")
        .filter(|v| {
            v["posseder_par_organisation"]
                .as_i64()
                .is_some_and(|o| owners.contains(&o))
        })
        .filter_map(|v| {
            let (crew, able) = *crews.get(crew_of.get(&v["id"].as_i64()?)?)?;
            let at = v["amarrer"].as_i64().or_else(|| v["attendre"].as_i64())?;
            let class = text(v, "etre_de_classe");
            able.then(|| OfferedVessel {
                vessel: text(v, "nom"),
                establishment: names.get(&at).cloned().unwrap_or_default(),
                moored: v["amarrer"].is_i64(),
                crew,
                places: places.get(&class).copied().unwrap_or(crew),
                class,
            })
        })
        .collect())
}

/// The seat of `account` with `vessel`, among the seats already taken: moored where the vessel
/// starts when a dock is free for it, otherwise holding near it. The refusal is that of the
/// starting world it would give.
pub fn seat(
    src: &Sources,
    taken: &[User],
    account: &str,
    vessel: &str,
    alone: bool,
) -> Result<User, LoadError> {
    let others: Vec<User> = taken
        .iter()
        .filter(|u| u.account != account)
        .cloned()
        .collect();
    let mut src = src.clone();
    let game_file = src.game.clone();
    src.game = with_users(&game_file, &others)?;
    let Some(offer) = offered_vessels(&src)?
        .into_iter()
        .find(|v| v.vessel == vessel)
    else {
        return refuse("genesis.unknown_vessel", vessel);
    };
    let mut refusal = None;
    for moored in [true, false] {
        let user = User {
            account: account.to_owned(),
            vessel: vessel.to_owned(),
            establishment: offer.establishment.clone(),
            moored,
            alone,
        };
        let mut users = others.clone();
        users.push(user.clone());
        src.game = with_users(&game_file, &users)?;
        match load(&src, game::read(&src.game)?.root) {
            Ok(_) => return Ok(user),
            Err(e) => refusal = refusal.or(Some(e)),
        }
    }
    Err(refusal.unwrap_or(LoadError {
        reason: "genesis.unknown_vessel",
        detail: vessel.to_owned(),
    }))
}
