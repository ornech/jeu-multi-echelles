//! Constraints, statuses and unloaded data
//! (`specs/noyau/controles-des-donnees-du-monde.md`, section 5). The data tests alter `Sources`
//! in memory. QD-T01 is carried by the Python tests of the generators, QD-T03 and QD-T09 by the
//! database tests.

use std::path::Path;

use serde_json::{Map, Value, json};
use world::{
    Cause, Layout, LoadError, Notice, Sources, Table, load_sources, notices, read_sources,
};

fn sources() -> Sources {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    read_sources(&Layout::under(&root)).expect("the files are readable")
}

fn rows<'a>(s: &'a mut Sources, table: &str) -> &'a mut Vec<Value> {
    let catalogue = s.schemas[table]["x-scope"] == "catalogue";
    let tables = if catalogue {
        &mut s.catalogue
    } else {
        &mut s.world
    };
    let table = tables.entry(table.to_string()).or_insert_with(|| Table {
        file: format!("{table}.json"),
        rows: Vec::new(),
    });
    &mut table.rows
}

fn first<'a>(s: &'a mut Sources, table: &str) -> &'a mut Map<String, Value> {
    rows(s, table)[0].as_object_mut().expect("a row")
}

fn refused(s: &Sources) -> LoadError {
    match load_sources("r1", s) {
        Err(e) => e,
        Ok(_) => panic!("the data must be refused"),
    }
}

/// A value that breaks no schema, to fill a column.
fn some_value(s: &Sources, table: &str, column: &str) -> Value {
    let property = &s.schemas[table]["properties"][column];
    let typed = property["anyOf"].get(0).unwrap_or(property);
    if typed["type"] == "integer" {
        json!(1)
    } else {
        json!("x")
    }
}

/// Alters the first row of `table` so that it breaks `constraint`.
fn break_constraint(s: &mut Sources, table: &str, constraint: &Value) {
    let kind = constraint["kind"].as_str().expect("a kind");
    let columns: Vec<String> = constraint["columns"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|c| c.as_str().expect("a column").to_string())
        .collect();
    let column = constraint["column"].as_str().unwrap_or_default();
    let other = constraint["other"].as_str().unwrap_or_default();
    let filled: Vec<Value> = columns.iter().map(|c| some_value(s, table, c)).collect();
    if kind == "unique" {
        let mut copy = rows(s, table)[0].clone();
        copy["id"] = match &copy["id"] {
            Value::String(id) => json!(format!("{id}-copy")),
            _ => json!(9_000),
        };
        rows(s, table).push(copy);
        return;
    }
    let row = first(s, table);
    match kind {
        "required" => {
            row.remove(column);
        }
        "sourced" => {
            row.insert("statut".into(), json!("x"));
        }
        "exactly_one" | "at_most_one" => {
            for (c, v) in columns.iter().zip(filled) {
                row.insert(c.clone(), v);
            }
        }
        "all_or_none" => {
            row.remove(&columns[0]);
        }
        "greater_than" | "less_than" => {
            row.insert(column.into(), constraint["value"].clone());
        }
        "at_most" => {
            let above = constraint["value"].as_u64().expect("a bound") + 1;
            row.insert(column.into(), json!(above));
        }
        "not_above" => {
            row.insert(column.into(), json!(2));
            row.insert(other.into(), json!(1));
        }
        "differs" => {
            let same = row[other].clone();
            row.insert(column.into(), same);
        }
        "only_with" => {
            row.remove(other);
            row.insert(column.into(), json!("x"));
        }
        "one_of" => {
            let numbers = constraint["values"][0].is_number();
            row.insert(column.into(), if numbers { json!(7) } else { json!("x") });
        }
        "value_or_prefix" => {
            row.insert(column.into(), constraint["prefix"].clone());
        }
        other => panic!("{other}"),
    }
}

/// A row that satisfies the constraints, for the tables the reference data leaves empty.
fn sample_row(table: &str) -> Value {
    match table {
        "entree" => json!({"id": 9_001, "contenir_entree": 6, "ecrire_robot": 7}),
        other => panic!("no sample row for {other}"),
    }
}

/// Every constraint of every table schema, with its table.
fn constraints(s: &Sources) -> Vec<(String, Value)> {
    s.schemas
        .iter()
        .flat_map(|(table, schema)| {
            let list = schema["x-constraints"].as_array().expect("a list");
            list.iter().map(move |c| (table.clone(), c.clone()))
        })
        .collect()
}

/// QD-T02: whatever the cause, no violation is accepted.
#[test]
fn qd_t02_each_violated_constraint_is_refused() {
    let all = constraints(&sources());
    assert!(all.len() > 60, "{}", all.len());
    let mut new_refusals = 0;
    for (table, constraint) in all {
        let mut s = sources();
        // Tables the reference data leaves empty get one valid row first.
        if rows(&mut s, &table).is_empty() {
            let row = sample_row(&table);
            rows(&mut s, &table).push(row);
            load_sources("r1", &s).expect("the sample row is valid");
        }
        break_constraint(&mut s, &table, &constraint);
        let error = refused(&s);
        new_refusals += usize::from(error.cause == Cause::ConstraintViolation);
    }
    assert!(new_refusals > 0);
}

/// The cases accepted before this component are refused with their code and place.
#[test]
fn a_case_accepted_before_is_refused_with_its_place() {
    for (table, column, value, named) in [
        (
            "composant",
            "deposer_composant",
            json!(1),
            "deposer_composant",
        ),
        ("valeur_sourcee", "unite", Value::Null, "unite"),
    ] {
        let mut s = sources();
        match value {
            Value::Null => first(&mut s, table).remove(column),
            value => first(&mut s, table).insert(column.into(), value),
        };
        let error = refused(&s);
        assert_eq!(error.cause, Cause::ConstraintViolation, "{table}");
        assert_eq!(error.cause.id(), "world.constraint_violation");
        let at = error.location.expect("a location");
        assert!(at.file.ends_with(&format!("{table}.json")), "{}", at.file);
        assert_eq!(at.line, Some(1));
        assert_eq!(at.column.as_deref(), Some(named));
    }
}

/// QD-T04 (QD-I3)
#[test]
fn qd_t04_an_incomplete_market_line_keeps_its_code() {
    let mut s = sources();
    first(&mut s, "ligne_de_marche").remove("stock_initial");
    assert_eq!(refused(&s).cause, Cause::MarketIncompleteLine);
}

const SOURCED_TABLES: [&str; 4] = [
    "ligne_de_marche",
    "categorie_de_population",
    "consommation_par_habitant",
    "cohorte",
];

/// QD-T05
#[test]
fn qd_t05_a_market_or_population_row_declares_its_status_and_source() {
    for table in SOURCED_TABLES {
        for column in ["statut", "source"] {
            let mut s = sources();
            first(&mut s, table).remove(column);
            let error = refused(&s);
            assert_eq!(error.cause, Cause::ValueWithoutStatusOrSource, "{table}");
            let at = error.location.expect("a location");
            assert_eq!(at.column.as_deref(), Some(column), "{table}");
        }
        let mut s = sources();
        first(&mut s, table).insert("statut".into(), json!("INVENTÉ"));
        let error = refused(&s);
        assert_eq!(error.cause, Cause::ConstraintViolation, "{table}");
        assert_eq!(
            error.location.expect("a location").column.as_deref(),
            Some("statut")
        );
    }
}

/// QD-T06 (QD-I4): no status or source reaches a fact.
#[test]
fn qd_t06_statuses_and_sources_change_no_fact() {
    let reference = load_sources("r1", &sources()).expect("loaded");
    let mut s = sources();
    for table in SOURCED_TABLES {
        for row in rows(&mut s, table) {
            row["statut"] = json!("PROJECTION");
            row["source"] = json!("another");
        }
    }
    let altered = load_sources("r1", &s).expect("loaded");
    assert_eq!(reference.fact_log(), altered.fact_log());
}

fn row_notice(table: &str, position: usize) -> Notice {
    Notice::Row {
        table: table.into(),
        position,
    }
}

fn column_notice(table: &str, column: &str, rows: usize) -> Notice {
    Notice::Column {
        table: table.into(),
        column: column.into(),
        rows,
    }
}

/// QD-T08 (QD-I5): the unloaded columns of the reference data, each once with its row count.
#[test]
fn qd_t08_the_reference_data_signals_its_unloaded_columns() {
    assert_eq!(
        notices(&sources()),
        [
            column_notice("lieu", "archetype", 1),
            column_notice("lieu", "etablissement", 1),
            column_notice("lieu", "quartier", 1),
            column_notice("organisation", "regir_organisation", 1),
            column_notice("personnage", "etat", 2),
            column_notice("personnage", "statut", 2),
            column_notice("robot", "installer_version_tick_d_installation", 1),
            column_notice("type_affirmable", "designation", 2),
            column_notice("valeur_sourcee", "unite", 8),
        ]
    );
    assert_eq!(
        notices(&sources())[0].to_string(),
        "world.column_not_loaded lieu archetype 1"
    );
}

/// QD-T07 (QD-I5): each kind of unloaded row is signalled, and the loading succeeds.
#[test]
fn qd_t07_each_unloaded_row_is_signalled_and_the_world_loads() {
    let added = [
        (
            "entree",
            json!({"id": 9_012, "contenir_entree": 6, "ecrire_robot": 7}),
        ),
        ("alarme", json!({"id": 9_010})),
        ("annotation", json!({"id": 9_011})),
        ("equipage", json!({"id": 9_013})),
        ("memoire", json!({"id": 9_014})),
        ("piece", json!({"id": 9_015})),
        ("relier", json!({"interface": 8, "interface_2": 8})),
        ("segment_trajectoire", json!({"id": 9_016})),
        ("statuts", json!({"id": 9_017, "chef": "x"})),
        ("interface", json!({"id": 9_018})),
        // A deposited copy of an installed component.
        ("composant", json!({"id": 9_019, "deposer_composant": 1})),
        (
            "valeur_sourcee",
            json!({"id": "orphan", "valeur": 1, "unite": "g", "statut": "CHOIX FICTIF",
                   "source": "aucune"}),
        ),
    ];
    let mut s = sources();
    for (table, mut row) in added {
        if table == "composant" {
            let installed = rows(&mut s, table)[0].clone();
            row["installer_modele"] = installed["installer_modele"].clone();
            row["etat"] = installed["etat"].clone();
        }
        complete(&s, table, &mut row);
        let position = rows(&mut s, table).len();
        rows(&mut s, table).push(row);
        load_sources("r1", &s).unwrap_or_else(|e| panic!("{table}: {e:?}"));
        let all = notices(&s);
        assert!(
            all.contains(&row_notice(table, position)),
            "{table}: {all:?}"
        );
    }
    assert_eq!(
        row_notice("relier", 0).to_string(),
        "world.row_not_loaded relier 0"
    );
}

/// Fills the mandatory columns a new row lacks, with a row the reference data already has.
fn complete(s: &Sources, table: &str, row: &mut Value) {
    let required = s.schemas[table]["required"].as_array().expect("a list");
    for column in required {
        let column = column.as_str().expect("a column");
        if row.get(column).is_some() {
            continue;
        }
        let target = s.schemas[table]["x-references"][column]
            .as_str()
            .unwrap_or_else(|| panic!("{table}.{column}: give a value"));
        let of_target = s.world.get(target).or_else(|| s.catalogue.get(target));
        let of_target = of_target.unwrap_or_else(|| panic!("{table}.{column}: no {target}"));
        row[column] = of_target.rows[0]["id"].clone();
    }
}

/// Section 6: an absent column or an empty table is not signalled.
#[test]
fn an_empty_column_is_not_signalled() {
    let mut s = sources();
    for row in rows(&mut s, "lieu") {
        row.as_object_mut().expect("a row").remove("quartier");
    }
    rows(&mut s, "alarme");
    let all = notices(&s);
    assert!(!all.contains(&column_notice("lieu", "quartier", 1)));
    assert_eq!(all.len(), 8);
}
