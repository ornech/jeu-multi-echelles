//! The facts of the starting population (specs/noyau/cohortes.md, section 3.3, and
//! specs/regles/depart-pour-privation.md). No
//! organization, category or good is named here: the data says which ones. Each group follows
//! its ascending identifiers.

use kernel::FactPayload;
use serde_json::json;

use crate::error::LoadError;
use crate::facts::{Row, by_id, each, same, typed};
use crate::sources::{Sources, Table};

use std::collections::BTreeMap;

/// Rows of a table whose identifiers are texts, by ascending identifier.
fn by_name<'a>(tables: &'a BTreeMap<String, Table>, name: &'a str) -> Vec<Row<'a>> {
    let mut rows: Vec<Row> = each(tables, name).collect();
    rows.sort_by_key(|r| r.row["id"].as_str());
    rows
}

/// The class code of the row of `table` that the column `column` of `row` designates.
fn code_of(
    tables: &BTreeMap<String, Table>,
    table: &str,
    row: &Row,
    column: &str,
) -> Result<u64, LoadError> {
    let id = row.text(column)?;
    each(tables, table)
        .find(|r| same(r.row, "id", &id))
        .ok_or_else(|| row.bad(column))?
        .number("code")
}

/// Field of the departure fact, column of the category that gives it. A category gives them
/// all or none.
const DEPARTURE_COLUMNS: [(&str, &str); 5] = [
    ("rank", "rang_de_service"),
    ("unrest_threshold", "seuil_de_troubles"),
    ("departure_threshold", "seuil_de_depart"),
    ("departure_rate", "rythme_de_depart"),
    ("contagion", "poids_de_contagion"),
];
const DEPARTURE_REASON_COLUMN: &str = "motif_de_depart";
const WEIGHT_COLUMN: &str = "poids_de_privation";

fn given(row: &Row, column: &str) -> bool {
    !row.row[column].is_null()
}

fn leaves(row: &Row) -> bool {
    DEPARTURE_COLUMNS
        .iter()
        .map(|(_, column)| *column)
        .chain([DEPARTURE_REASON_COLUMN])
        .any(|column| given(row, column))
}

/// Whether some category of the data gives departure data.
pub(crate) fn has_departures(src: &Sources) -> bool {
    each(&src.world, "categorie_de_population").any(|row| leaves(&row))
}

fn departure(row: &Row, reason: &str) -> Result<FactPayload, LoadError> {
    let mut fields = serde_json::Map::new();
    for (field, column) in DEPARTURE_COLUMNS {
        fields.insert(field.into(), row.number(column)?.into());
    }
    fields.insert("category".into(), row.number("code")?.into());
    fields.insert(
        "departure_reason".into(),
        row.text(DEPARTURE_REASON_COLUMN)?.into(),
    );
    fields.insert("reason".into(), reason.into());
    typed("population.departure.defined", fields.into())
}

/// The organizations, then the categories, what their residents consume, when they leave and
/// what each good weighs for them.
pub(crate) fn definitions(src: &Sources, reason: &str) -> Result<Vec<FactPayload>, LoadError> {
    let mut facts = Vec::new();
    for r in by_id(&src.world, "organisation") {
        facts.push(typed(
            "organization.declared",
            json!({"organization": r.id("id")?, "name": r.text("nom")?,
                   "organization_type": r.text("type")?}),
        )?);
    }
    let categories = by_name(&src.world, "categorie_de_population");
    for r in &categories {
        facts.push(typed(
            "population.category.defined",
            json!({"category": r.number("code")?, "designation": r.text("designation")?,
                   "organization": r.text("organisation")?, "reason": reason}),
        )?);
    }
    let mut consumptions: Vec<Row> = each(&src.world, "consommation_par_habitant").collect();
    consumptions.sort_by_key(|r| {
        (
            r.row["categorie_de_population"].as_str(),
            r.row["bien"].as_str(),
        )
    });
    let mut weights = Vec::new();
    for r in consumptions {
        let category = code_of(
            &src.world,
            "categorie_de_population",
            &r,
            "categorie_de_population",
        )?;
        let good = code_of(&src.catalogue, "bien", &r, "bien")?;
        if given(&r, WEIGHT_COLUMN) {
            weights.push(typed(
                "population.weight.defined",
                json!({"category": category, "good": good,
                       "weight": r.number(WEIGHT_COLUMN)?, "reason": reason}),
            )?);
        }
        facts.push(typed(
            "population.consumption.defined",
            json!({"category": category, "good": good,
                   "per_thousand": r.number("quantite_pour_mille_habitants")?,
                   "period_ms": r.number("duree_de_periode")?, "reason": reason}),
        )?);
    }
    for r in categories.iter().filter(|r| leaves(r)) {
        facts.push(departure(r, reason)?);
    }
    facts.append(&mut weights);
    Ok(facts)
}

/// The organizations in power at the places, then the cohorts.
pub(crate) fn residents(src: &Sources) -> Result<Vec<FactPayload>, LoadError> {
    let mut facts = Vec::new();
    for r in by_id(&src.world, "lieu") {
        if r.row["organisation_au_pouvoir"].is_null() {
            continue;
        }
        facts.push(typed(
            "place.authority.declared",
            json!({"place": r.id("id")?, "organization": r.text("organisation_au_pouvoir")?}),
        )?);
    }
    for r in by_id(&src.world, "cohorte") {
        let category = code_of(&src.world, "categorie_de_population", &r, "relever_de")?;
        facts.push(typed(
            "cohort.declared",
            json!({"cohort": r.id("id")?, "station": r.id("habiter")?, "category": category,
                   "headcount": r.number("effectif")?}),
        )?);
    }
    Ok(facts)
}
