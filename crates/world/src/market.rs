//! The facts of the starting market (specs/noyau/marche-au-lancement.md, sections 3.2 and
//! 3.3). No rule, good or reason is named here: the data says which ones.

use std::collections::{BTreeMap, BTreeSet};

use kernel::{
    Cargo, Credit, CustomsPolicy, DeliveryContracts, Distress, FactPayload, Flight, Industry,
    Interceptions, Market, Population, Quests, Relations, Rescue, RuleDefinition, Supply,
};
use serde_json::json;

use crate::cargo;
use crate::credit;
use crate::distress;
use crate::error::{Cause, LoadError};
use crate::facts::{self, Row, by_id, each, same, typed};
use crate::flight;
use crate::population;
use crate::rescue;
use crate::sources::{Sources, TextFile};
use crate::supply;

pub(crate) fn ledger_reasons(src: &Sources, reason: &str) -> Result<Vec<FactPayload>, LoadError> {
    each(&src.catalogue, "motif_comptable")
        .map(|r| {
            typed(
                "ledger.reason.defined",
                json!({"ledger_reason": r.text("id")?, "designation": r.text("designation")?,
                       "direction": r.text("sens")?, "reason": reason}),
            )
        })
        .collect()
}

pub(crate) fn goods(src: &Sources, reason: &str) -> Result<Vec<FactPayload>, LoadError> {
    each(&src.catalogue, "bien")
        .map(|r| {
            typed(
                "market.good.defined",
                json!({"good": r.number("code")?, "designation": r.text("designation")?,
                       "unit": r.text("unite")?,
                       "freight_tariff": r.number("tarif_fret")?, "reason": reason}),
            )
        })
        .collect()
}

fn refused(file: &TextFile, error: rule_loader::LoadError) -> LoadError {
    LoadError::at(Cause::RuleRefused(error), &file.file, None, None)
}

/// The rule an active row designates, read from its file.
fn active_rule(src: &Sources, row: &Row) -> Result<RuleDefinition, LoadError> {
    let key = row.text("id")?;
    let version = row.number("version")?;
    let unavailable = |column| {
        LoadError::at(
            Cause::RuleUnavailable,
            row.file,
            Some(row.line),
            Some(column),
        )
    };
    let file = src
        .definitions
        .rules
        .get(&key)
        .ok_or_else(|| unavailable("id"))?;
    let rule = rule_loader::load(&file.text).map_err(|e| refused(file, e))?;
    if rule.key != key {
        return Err(unavailable("id"));
    }
    if rule.version != version {
        return Err(unavailable("version"));
    }
    Ok(rule)
}

/// The fact types the active rules, the market component, with departure or demography data the
/// population component, with containers the cargo component, with accounts the credit
/// component, with a flight limit or a filled tank the flight component and with services the
/// supply component use, then the rules in table order.
pub(crate) fn rules(src: &Sources) -> Result<Vec<FactPayload>, LoadError> {
    let rules = each(&src.catalogue, "regle_active")
        .map(|row| active_rule(src, &row))
        .collect::<Result<Vec<_>, _>>()?;
    let departures = population::has_departures(src)
        .then(Population::fact_types)
        .into_iter()
        .flatten();
    let demography = population::has_demography(src)
        .then(Population::demography_fact_types)
        .into_iter()
        .flatten();
    let types: BTreeSet<(String, u32)> = rules
        .iter()
        .flat_map(|rule| {
            let emitted = rule.emissions.iter().map(|e| &e.fact);
            rule.consumes.iter().chain(emitted).cloned()
        })
        .chain(Market::fact_types())
        .chain(Industry::fact_types())
        .chain(departures)
        .chain(demography)
        .chain(Relations::fact_types())
        .chain(
            cargo::has_containers(src)
                .then(Cargo::fact_types)
                .into_iter()
                .flatten(),
        )
        .chain(
            credit::has_accounts(src)
                .then(Credit::fact_types)
                .into_iter()
                .flatten(),
        )
        .chain(
            flight::has_flights(src)
                .then(Flight::fact_types)
                .into_iter()
                .flatten(),
        )
        .chain(
            distress::has_natures(src)
                .then(Distress::fact_types)
                .into_iter()
                .flatten(),
        )
        .chain(
            supply::has_services(src)
                .then(Supply::fact_types)
                .into_iter()
                .flatten(),
        )
        .chain(
            rescue::has_services(src)
                .then(Rescue::fact_types)
                .into_iter()
                .flatten(),
        )
        .chain(DeliveryContracts::fact_types())
        .chain(
            facts::has_quest_templates(src)
                .then(Quests::fact_types)
                .into_iter()
                .flatten(),
        )
        .chain(
            src.interception
                .is_some()
                .then(Interceptions::fact_types)
                .into_iter()
                .flatten(),
        )
        .chain(
            src.customs
                .is_some()
                .then(CustomsPolicy::fact_types)
                .into_iter()
                .flatten(),
        )
        .map(|t| (t.name, t.version))
        .collect();
    let mut facts = Vec::new();
    for (name, version) in types {
        let stem = format!("{name}.v{version}");
        let definitions = &src.definitions;
        let file = definitions.fact_schemas.get(&stem).ok_or_else(|| {
            let path = definitions
                .fact_schema_directory
                .join(format!("{stem}.schema.json"));
            LoadError::at(Cause::Unreadable, &path.display().to_string(), None, None)
        })?;
        let definition = rule_loader::load_fact_type(&file.text).map_err(|e| refused(file, e))?;
        facts.push(FactPayload::FactTypeDefined(Box::new(definition)));
    }
    facts.extend(
        rules
            .into_iter()
            .map(|rule| FactPayload::RuleDefined(Box::new(rule))),
    );
    Ok(facts)
}

/// Field of the declaration fact, column of the line that gives it.
const LINE_COLUMNS: [(&str, &str); 10] = [
    ("initial_stock", "stock_initial"),
    ("initial_price", "prix_initial"),
    ("production", "production_par_periode"),
    ("period_ms", "duree_de_periode"),
    ("first_deadline_ms", "premiere_echeance"),
    ("reference_demand", "consommation_de_reference"),
    ("reference_price", "prix_de_reference"),
    ("demand_sensitivity", "sensibilite_de_la_consommation"),
    ("coverage", "couverture"),
    ("price_sensitivity", "sensibilite_du_prix"),
];

/// The declarations of the starting lines, by ascending identifier.
pub(crate) fn lines(src: &Sources) -> Result<Vec<FactPayload>, LoadError> {
    by_id(&src.world, "ligne_de_marche")
        .iter()
        .map(|row| line(src, row))
        .collect()
}

fn line(src: &Sources, row: &Row) -> Result<FactPayload, LoadError> {
    let integer = |column: &str| {
        let value = row
            .row
            .get(column)
            .filter(|v| !v.is_null())
            .ok_or_else(|| {
                LoadError::at(
                    Cause::MarketIncompleteLine,
                    row.file,
                    Some(row.line),
                    Some(column),
                )
            })?;
        value.as_i64().ok_or_else(|| row.bad(column))
    };
    let mut fields = BTreeMap::new();
    for (field, column) in LINE_COLUMNS {
        fields.insert(field.to_string(), integer(column)?);
    }
    fields.insert("station".to_string(), integer("tenir_marche")?);
    let good = row.text("porter_sur_bien")?;
    let code = each(&src.catalogue, "bien")
        .find(|g| same(g.row, "id", &good))
        .ok_or_else(|| row.bad("porter_sur_bien"))?
        .number("code")?;
    let code = i64::try_from(code).map_err(|_| row.bad("porter_sur_bien"))?;
    fields.insert("good".to_string(), code);
    Ok(Market::declaration(fields))
}
