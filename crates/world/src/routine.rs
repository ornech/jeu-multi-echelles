//! The fact of the routine of the crew (specs/noyau/routine-de-l-equipage.md, section 3.1):
//! day plan, workplace of each profession and routine convention, each row with its status. No
//! activity, genre nor profession is named here: the data says which ones.

use std::collections::{BTreeMap, BTreeSet};

use kernel::FactPayload;
use serde_json::{Value, json};

use crate::error::{Cause, LoadError};
use crate::facts::{Row, each, piece_name, same, typed};
use crate::sources::Sources;

/// The minutes of a day.
const DAY_MINUTES: u64 = 1_440;

/// The value of the column `part` that marks the watch, and the one that marks the rest.
const WATCH: &str = "veille";
const REST: &str = "reste";

fn optional_text(row: &Row, column: &str) -> Result<Option<String>, LoadError> {
    match &row.row[column] {
        Value::Null => Ok(None),
        _ => row.text(column).map(Some),
    }
}

/// The routine of the crew and the conventions of the orders, when the data gives the routine
/// convention; refused if the day plan has not exactly one watch and one rest, if its fixed
/// segments exceed a day, or if the order convention is missing.
pub(crate) fn definition(src: &Sources, reason: &str) -> Result<Vec<FactPayload>, LoadError> {
    let Some(convention) = each(&src.catalogue, "convention_de_routine").next() else {
        return Ok(Vec::new());
    };
    let mut rows: Vec<Row> = each(&src.catalogue, "journee_type").collect();
    rows.sort_by_key(|row| row.row["ordre"].as_u64());
    let mut segments = Vec::new();
    let (mut watches, mut rests, mut fixed) = (0, 0, 0);
    for row in &rows {
        let part = optional_text(row, "part")?;
        let mut segment = json!({ "activity": row.text("activite")? });
        match part.as_deref() {
            Some(WATCH) => {
                watches += 1;
                segment["part"] = json!("watch");
            }
            Some(REST) => {
                rests += 1;
                segment["part"] = json!("rest");
            }
            _ => {
                let minutes = row.number("duree")?;
                fixed += minutes;
                segment["minutes"] = json!(minutes);
            }
        }
        if let Some(genre) = optional_text(row, "genre")? {
            segment["genre"] = json!(genre);
        }
        segments.push(segment);
    }
    if watches != 1 || rests != 1 || fixed > DAY_MINUTES {
        return Err(LoadError::new(Cause::RoutineInvalid));
    }
    let mut workplaces: BTreeMap<String, Vec<(u64, String)>> = BTreeMap::new();
    for row in each(&src.catalogue, "lieu_de_travail") {
        workplaces
            .entry(row.text("metier")?)
            .or_default()
            .push((row.number("rang")?, row.text("piece")?));
    }
    let workplaces: Vec<Value> = workplaces
        .into_iter()
        .map(|(profession, mut rooms)| {
            rooms.sort();
            let rooms: Vec<String> = rooms.into_iter().map(|(_, room)| room).collect();
            json!({ "profession": profession, "rooms": rooms })
        })
        .collect();
    // The orders share the fact of the routine (specs/noyau/ordres-a-l-equipage.md, 3.1).
    let Some(orders) = each(&src.catalogue, "convention_d_ordre").next() else {
        return Err(LoadError::new(Cause::RoutineInvalid));
    };
    let ids = |table| {
        each(&src.catalogue, table)
            .map(|row| row.text("id"))
            .collect::<Result<Vec<_>, _>>()
    };
    let breaks = each(&src.catalogue, "pause")
        .map(|row| {
            Ok(json!({
                "activity": row.text("activite")?,
                "genre": row.text("genre")?,
                "minutes": row.number("duree")?,
            }))
        })
        .collect::<Result<Vec<Value>, LoadError>>()?;
    Ok(vec![typed(
        "crew.routine.defined",
        json!({
            "segments": segments,
            "workplaces": workplaces,
            "watch_cap_minutes": convention.number("plafond_de_veille")?,
            "fallback_genre": convention.text("genre_de_repli")?,
            "relief_wait_minutes": convention.number("attente_maximale_de_releve")?,
            "ship_time_offset_minutes": convention.number("decalage_d_heure_de_bord")?,
            "ordered_work_minutes": orders.number("duree_travail_ordonne")?,
            "pause_minutes": orders.number("duree_pause")?,
            "pause_genre": orders.text("genre_de_pause")?,
            "commanding_professions": ids("metier_qui_commande")?,
            "no_order_activities": ids("activite_sans_ordre")?,
            "breaks": breaks,
            "break_every_minutes": convention.number("pause_toutes_les")?,
            "break_activities": ids("activite_avec_pause")?,
            "reason": reason,
        }),
    )?])
}

/// The speech of the crew (specs/noyau/paroles-de-l-equipage.md, section 3.1), when the data
/// gives speech keys: each key with its number of variants, and the lists of its conventions.
pub(crate) fn speech(src: &Sources, reason: &str) -> Result<Vec<FactPayload>, LoadError> {
    let c = &src.catalogue;
    if each(c, "parole").next().is_none() {
        return Ok(Vec::new());
    }
    let keys = each(c, "parole")
        .map(|row| Ok(json!({ "key": row.text("id")?, "variants": row.number("variantes")? })))
        .collect::<Result<Vec<Value>, LoadError>>()?;
    let ids = |table| {
        each(c, table)
            .map(|row| row.text("id"))
            .collect::<Result<Vec<_>, _>>()
    };
    Ok(vec![typed(
        "crew.speech.defined",
        json!({
            "keys": keys,
            "reportable_facts": ids("evenement_a_signaler")?,
            "mute_activities": ids("activite_muette")?,
            "no_greeting_activities": ids("activite_sans_salutation")?,
            "reason": reason,
        }),
    )?])
}

/// The places of the routine some class lacks, as (class, genre or profession), each once: the
/// routine puts them in the room of the fallback genre (section 3.4). Signalled, never refused.
pub(crate) fn fallbacks(src: &Sources) -> Vec<(String, String)> {
    let c = &src.catalogue;
    if each(c, "convention_de_routine").next().is_none() {
        return Vec::new();
    }
    let genres: BTreeSet<String> = each(c, "journee_type")
        .filter_map(|row| row.row["genre"].as_str().map(str::to_string))
        .collect();
    let mut missing = BTreeSet::new();
    for class in each(c, "classe_de_vaisseau") {
        let Ok(class) = class.text("id") else {
            continue;
        };
        let pieces: Vec<(String, String)> = each(c, "piece_de_pont")
            .filter(|p| same(p.row, "composer_pont", &class))
            .filter(|p| p.row["cabine_privee"].as_bool() != Some(true))
            .filter_map(|p| Some((piece_name(&p.text("id").ok()?), p.text("genre").ok()?)))
            .collect();
        for genre in &genres {
            if pieces.iter().filter(|(_, g)| g == genre).count() == 0 {
                missing.insert((class.clone(), genre.clone()));
            }
        }
        for row in each(c, "lieu_de_travail") {
            let (Ok(profession), Ok(room)) = (row.text("metier"), row.text("piece")) else {
                continue;
            };
            if !pieces.iter().any(|(id, _)| *id == room) {
                missing.insert((class.clone(), profession));
            }
        }
    }
    missing.into_iter().collect()
}
