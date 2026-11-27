//! The constraints the table schemas declare in `x-constraints`
//! (specs/noyau/controles-des-donnees-du-monde.md, sections 3.1 to 3.3). The database applies the
//! same list. They are applied last, once the kernel has accepted the facts: data refused for
//! another cause keeps that cause.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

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

/// Checks every row of every table, by table name then row, and returns the first violation.
pub(crate) fn check(src: &Sources) -> Result<(), LoadError> {
    for (name, table) in tables(src) {
        let constraints = src.schemas[name]["x-constraints"]
            .as_array()
            .map_or(&[][..], Vec::as_slice);
        let mut seen = vec![Seen::new(); constraints.len()];
        for (index, row) in table.rows.iter().enumerate() {
            for (constraint, seen) in constraints.iter().zip(&mut seen) {
                let outcome = violation(constraint, row, seen)
                    .ok_or_else(|| LoadError::new(Cause::SchemaInvalid))?;
                if let Some((cause, column)) = outcome {
                    return Err(LoadError::at(
                        cause,
                        &table.file,
                        Some(index + 1),
                        Some(column),
                    ));
                }
            }
        }
    }
    Ok(())
}
