//! The facts of the starting population (specs/noyau/cohortes.md, section 3.3). No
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

/// The organizations, then the categories, then what their residents consume.
pub(crate) fn definitions(src: &Sources, reason: &str) -> Result<Vec<FactPayload>, LoadError> {
    let mut facts = Vec::new();
    for r in by_id(&src.world, "organisation") {
        facts.push(typed(
            "organization.declared",
            json!({"organization": r.id("id")?, "name": r.text("nom")?,
                   "organization_type": r.text("type")?}),
        )?);
    }
    for r in by_name(&src.world, "categorie_de_population") {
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
    for r in consumptions {
        let category = code_of(
            &src.world,
            "categorie_de_population",
            &r,
            "categorie_de_population",
        )?;
        let good = code_of(&src.catalogue, "bien", &r, "bien")?;
        facts.push(typed(
            "population.consumption.defined",
            json!({"category": category, "good": good,
                   "per_thousand": r.number("quantite_pour_mille_habitants")?,
                   "period_ms": r.number("duree_de_periode")?, "reason": reason}),
        )?);
    }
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
