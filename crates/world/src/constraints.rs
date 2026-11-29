//! The checks of specs/noyau/controles-des-donnees-du-monde.md, sections 3.1 to 3.5: the
//! constraints the table schemas declare in `x-constraints`, which the database applies too, then
//! those the database does not carry or does not locate. They are applied last, once the kernel
//! has accepted the facts: data refused for another cause keeps that cause.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use crate::error::{Cause, LoadError};
use crate::sources::{Sources, Table};

/// The tables of both scopes, by name.
pub(crate) fn tables(src: &Sources) -> BTreeMap<&str, &Table> {
    src.catalogue
        .iter()
        .chain(&src.world)
        .map(|(name, table)| (name.as_str(), table))
        .collect()
}

fn given<'a>(row: &'a Value, column: &str) -> Option<&'a Value> {
    row.get(column).filter(|v| !v.is_null())
}

fn strings(value: &Value) -> Option<Vec<&str>> {
    value.as_array()?.iter().map(Value::as_str).collect()
}

/// The values already met by one `unique` constraint.
type Seen = BTreeSet<String>;

/// The cause and the column of the violation of `constraint` by `row`, if any. `None` as the
/// outer value: the constraint itself is not understood.
fn violation<'a>(
    constraint: &'a Value,
    row: &Value,
    seen: &mut Seen,
) -> Option<Option<(Cause, &'a str)>> {
    let kind = constraint["kind"].as_str()?;
    let refused = |column| Some(Some((Cause::ConstraintViolation, column)));
    let verdict = |holds: bool, column| {
        if holds { Some(None) } else { refused(column) }
    };
    if kind == "sourced" {
        for column in ["statut", "source"] {
            if given(row, column).is_none() {
                return Some(Some((Cause::ValueWithoutStatusOrSource, column)));
            }
        }
        let known = constraint["values"].as_array()?;
        return verdict(known.contains(&row["statut"]), "statut");
    }
    if let Some(columns) = constraint.get("columns") {
        let columns = strings(columns)?;
        let first = *columns.first()?;
        let count = columns.iter().filter(|c| given(row, c).is_some()).count();
        let holds = match kind {
            "exactly_one" => count == 1,
            "at_most_one" => count <= 1,
            "all_or_none" => count == 0 || count == columns.len(),
            // An absent column never repeats a value.
            "unique" => {
                count < columns.len() || {
                    let key = columns.iter().map(|c| row[*c].to_string());
                    seen.insert(key.collect::<Vec<_>>().join("\u{1f}"))
                }
            }
            _ => return None,
        };
        // An incomplete group is named by its first absent column.
        let column = match kind {
            "all_or_none" => columns.iter().find(|c| given(row, c).is_none()),
            _ => None,
        };
        return verdict(holds, column.copied().unwrap_or(first));
    }
    let column = constraint["column"].as_str()?;
    let Some(value) = given(row, column) else {
        // An absent column breaks no bound and no list of values.
        return match kind {
            "required" => refused(column),
            _ => Some(None),
        };
    };
    let bound = || Some((value.as_u64()?, constraint["value"].as_u64()?));
    let other = || Some(given(row, constraint["other"].as_str()?));
    let holds = match kind {
        "required" => true,
        "greater_than" => bound().is_none_or(|(v, b)| v > b),
        "less_than" => bound().is_none_or(|(v, b)| v < b),
        "at_most" => bound().is_none_or(|(v, b)| v <= b),
        "not_above" => other()?.is_none_or(|o| value.as_u64() <= o.as_u64()),
        "differs" => other()?.is_none_or(|o| value != o),
        "only_with" => other()?.is_some(),
        "one_of" => constraint["values"].as_array()?.contains(value),
        "value_or_prefix" => {
            let prefix = constraint["prefix"].as_str()?;
            constraint["values"].as_array()?.contains(value)
                || value
                    .as_str()
                    .and_then(|v| v.strip_prefix(prefix))
                    .is_some_and(|rest| !rest.is_empty())
        }
        _ => return None,
    };
    verdict(holds, column)
}

/// The columns citing a sourced value, as (table, column, expected unit), from `x-cited-units`.
pub(crate) fn cited_units(src: &Sources) -> impl Iterator<Item = (&str, &str, &Value)> {
    src.schemas.iter().flat_map(|(table, schema)| {
        let units = schema["x-cited-units"].as_object().into_iter().flatten();
        units.map(move |(column, unit)| (table.as_str(), column.as_str(), unit))
    })
}

/// What the checks crossing tables need.
struct Crossed<'a> {
    /// The units expected of each cited value, by value identifier.
    units: BTreeMap<String, Vec<&'a Value>>,
    /// The vessel class of each planned system, by planned system identifier.
    planned: BTreeMap<String, &'a Value>,
    /// The type of each vessel, by vessel identifier.
    vessels: BTreeMap<String, &'a Value>,
}

impl<'a> Crossed<'a> {
    fn of(src: &'a Sources) -> Self {
        let tables = tables(src);
        let rows = |name: &str| tables.get(name).into_iter().flat_map(|t| &t.rows);
        let by_id = |name: &str, column: &str| {
            rows(name)
                .map(|row| (row["id"].to_string(), &row[column]))
                .collect()
        };
        let mut units: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
        for (table, column, unit) in cited_units(src) {
            for row in rows(table) {
                if let Some(value) = given(row, column) {
                    units.entry(value.to_string()).or_default().push(unit);
                }
            }
        }
        Crossed {
            units,
            planned: by_id("systeme_prevu", "prevoir_systeme"),
            vessels: by_id("vaisseau", "etre_de_classe"),
        }
    }

    /// The column of `row` that contradicts another table, if any.
    fn violation(&self, table: &str, row: &Value) -> Option<&'static str> {
        match table {
            // A value is compared as it is written: nothing is converted.
            "valeur_sourcee" => {
                let expected = self.units.get(&row["id"].to_string())?;
                let differs = expected.iter().any(|unit| **unit != row["unite"]);
                differs.then_some("unite")
            }
            "systeme" => {
                let planned = row["concretiser_systeme"].to_string();
                let vessel = row["comprendre_systeme"].to_string();
                let differs = self.planned.get(&planned)? != self.vessels.get(&vessel)?;
                differs.then_some("concretiser_systeme")
            }
            _ => None,
        }
    }
}

/// The first text of `row` holding the null character, which the database cannot store.
fn null_character(row: &Value) -> Option<&str> {
    let columns = row.as_object()?;
    let found = columns
        .iter()
        .find(|(_, value)| value.as_str().is_some_and(|text| text.contains('\0')))?;
    Some(found.0)
}

/// Checks every row of every table, by table name then row, and returns the first violation.
pub(crate) fn check(src: &Sources) -> Result<(), LoadError> {
    let crossed = Crossed::of(src);
    for (name, table) in tables(src) {
        let schema = &src.schemas[name];
        let constraints = schema["x-constraints"]
            .as_array()
            .map_or(&[][..], Vec::as_slice);
        let mut seen = vec![Seen::new(); constraints.len()];
        // A composite primary key is a unicity too; a single identifier is checked earlier.
        let key = strings(&schema["x-primary-key"]).filter(|columns| columns.len() > 1);
        let unique = key.map(|columns| json!({"kind": "unique", "columns": columns}));
        let mut keys = Seen::new();
        for (index, row) in table.rows.iter().enumerate() {
            let refused = |(cause, column): (Cause, &str)| {
                LoadError::at(cause, &table.file, Some(index + 1), Some(column))
            };
            for (constraint, seen) in constraints.iter().zip(&mut seen) {
                let outcome = violation(constraint, row, seen)
                    .ok_or_else(|| LoadError::new(Cause::SchemaInvalid))?;
                if let Some(found) = outcome {
                    return Err(refused(found));
                }
            }
            if let Some(unique) = &unique {
                let outcome = violation(unique, row, &mut keys)
                    .ok_or_else(|| LoadError::new(Cause::SchemaInvalid))?;
                if let Some((_, column)) = outcome {
                    return Err(refused((Cause::DuplicateIdentifier, column)));
                }
            }
            if let Some(column) = null_character(row).or_else(|| crossed.violation(name, row)) {
                return Err(refused((Cause::ConstraintViolation, column)));
            }
        }
    }
    Ok(())
}
