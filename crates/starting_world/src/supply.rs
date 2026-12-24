//! The supply of the starting world (`ravitaillement.toml`,
//! `specs/noyau/ravitaillement-du-monde-de-depart.md`): the supply services, with the market
//! lines and the accounts of their establishments, taken from the reference world.

use toml::{Table, Value};

use crate::{LoadError, refuse};

/// One supply service: two establishments, the class of its carrier, its values.
pub(crate) struct Service {
    pub first: String,
    pub second: String,
    pub class: String,
    pub acceleration: i64,
    pub duration: i64,
    pub status: String,
    pub source: String,
}

/// Where a vessel waits for the calls of the others, its class and the values of its service.
pub(crate) struct Tanker {
    pub place: String,
    /// The classes it may be drawn among.
    pub classes: Vec<String>,
    pub acceleration: i64,
    pub fuel_price: i64,
    pub margin: i64,
    pub duration: i64,
    pub status: String,
    pub source: String,
}

/// The account of an establishment.
pub(crate) struct Account {
    pub place: String,
    pub balance: i64,
    pub status: String,
    pub source: String,
}

pub(crate) struct Supply {
    pub services: Vec<Service>,
    pub tankers: Vec<Tanker>,
    /// The establishment of each market line, and the other columns of the line as written.
    pub markets: Vec<(String, Table)>,
    pub accounts: Vec<Account>,
}

fn malformed<T>(detail: impl Into<String>) -> Result<T, LoadError> {
    refuse("genesis.supply_file_malformed", detail)
}

/// Refuses a key of `t` outside `allowed`.
fn only(t: &Table, allowed: &[&str], what: &str) -> Result<(), LoadError> {
    match t.keys().find(|k| !allowed.contains(&k.as_str())) {
        Some(key) => malformed(format!("{what}: {key}")),
        None => Ok(()),
    }
}

fn text(t: &Table, key: &str, what: &str) -> Result<String, LoadError> {
    match t.get(key) {
        Some(Value::String(s)) => Ok(s.clone()),
        _ => malformed(format!("{what}: {key}")),
    }
}

fn texts(t: &Table, key: &str, what: &str) -> Result<Vec<String>, LoadError> {
    let items = t.get(key).and_then(Value::as_array);
    items
        .and_then(|items| {
            let texts = items.iter().map(|item| item.as_str().map(str::to_owned));
            texts.collect::<Option<Vec<_>>>()
        })
        .map_or_else(|| malformed(format!("{what}: {key}")), Ok)
}

fn number(t: &Table, key: &str, what: &str) -> Result<i64, LoadError> {
    match t.get(key) {
        Some(Value::Integer(n)) => Ok(*n),
        _ => malformed(format!("{what}: {key}")),
    }
}

fn items<'a>(file: &'a Table, key: &str) -> Result<Vec<&'a Table>, LoadError> {
    match file.get(key) {
        None => Ok(Vec::new()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|i| i.as_table().map_or_else(|| malformed(key), Ok))
            .collect(),
        Some(_) => malformed(key),
    }
}

/// Reads the supply file. The columns of a market line other than its establishment are kept
/// as written: the schema of `ligne_de_marche` checks them with the other tables.
pub(crate) fn read(text_of_file: &str) -> Result<Supply, LoadError> {
    let file: Table = match text_of_file.parse() {
        Ok(file) => file,
        Err(e) => return malformed(e.to_string()),
    };
    only(
        &file,
        &[
            "provisoire",
            "remplace_par",
            "service",
            "depannage",
            "marche",
            "caisse",
        ],
        "ravitaillement",
    )?;
    let mut services = Vec::new();
    for t in items(&file, "service")? {
        let what = "service";
        only(
            t,
            &[
                "premier",
                "second",
                "classe",
                "acceleration",
                "duree_par_caisson",
                "statut",
                "source",
            ],
            what,
        )?;
        services.push(Service {
            first: text(t, "premier", what)?,
            second: text(t, "second", what)?,
            class: text(t, "classe", what)?,
            acceleration: number(t, "acceleration", what)?,
            duration: number(t, "duree_par_caisson", what)?,
            status: text(t, "statut", what)?,
            source: text(t, "source", what)?,
        });
    }
    let mut tankers = Vec::new();
    for t in items(&file, "depannage")? {
        let what = "depannage";
        only(
            t,
            &[
                "etablissement",
                "classes",
                "acceleration",
                "prix_du_carburant",
                "marge_de_carburant",
                "duree_du_plein",
                "statut",
                "source",
            ],
            what,
        )?;
        tankers.push(Tanker {
            place: text(t, "etablissement", what)?,
            classes: texts(t, "classes", what)?,
            acceleration: number(t, "acceleration", what)?,
            fuel_price: number(t, "prix_du_carburant", what)?,
            margin: number(t, "marge_de_carburant", what)?,
            duration: number(t, "duree_du_plein", what)?,
            status: text(t, "statut", what)?,
            source: text(t, "source", what)?,
        });
    }
    let mut markets = Vec::new();
    for t in items(&file, "marche")? {
        let place = text(t, "etablissement", "marche")?;
        let mut columns = t.clone();
        columns.remove("etablissement");
        markets.push((place, columns));
    }
    let mut accounts = Vec::new();
    for t in items(&file, "caisse")? {
        let what = "caisse";
        only(
            t,
            &["etablissement", "solde_initial", "statut", "source"],
            what,
        )?;
        accounts.push(Account {
            place: text(t, "etablissement", what)?,
            balance: number(t, "solde_initial", what)?,
            status: text(t, "statut", what)?,
            source: text(t, "source", what)?,
        });
    }
    Ok(Supply {
        services,
        tankers,
        markets,
        accounts,
    })
}
