//! Constraints, statuses and unloaded data
//! (`specs/noyau/controles-des-donnees-du-monde.md`, section 5). The data tests alter `Sources`
//! in memory. QD-T01 is carried by the Python tests of the generators, QD-T03 and QD-T09 by the
//! database tests.

use std::collections::BTreeMap;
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
        "groupe_de_propulsion" => json!({"id": "g", "designation": "g"}),
        "moteur_de_propulsion" => json!({"id": "m", "designation": "m"}),
        "cran_de_groupe_propulsion" => json!({"groupe_de_propulsion": "g", "cle_de_cran": "c",
                                              "ordre": 0, "consigne_normalisee": 0}),
        "cran_de_propulsion" => json!({"moteur_de_propulsion": "m", "cle_de_cran": "c",
                                       "ordre": 0, "consigne_normalisee": 0}),
        "lieu_de_fret" => json!({"id": 9_001, "zone": 1, "statut": "CHOIX FICTIF",
                                 "source": "sample", "desservir_en_fret": 1}),
        "tarif_de_zone" => json!({"id": 9_001, "premiere_zone": 1, "seconde_zone": 1,
                                  "tarif": 1, "frais_de_trajet": 1, "charge_complete": 1,
                                  "part_equipage": 1,
                                  "statut": "CHOIX FICTIF", "source": "sample"}),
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
        // Tables the reference data leaves empty get one valid row first, after one row of each
        // empty table they refer to.
        if rows(&mut s, &table).is_empty() {
            let targets: Vec<String> = s.schemas[&table]["x-references"]
                .as_object()
                .into_iter()
                .flat_map(|references| references.values())
                .map(|target| target.as_str().expect("a table").to_string())
                .collect();
            for target in targets.iter().chain([&table]) {
                if rows(&mut s, target).is_empty() {
                    let row = sample_row(target);
                    rows(&mut s, target).push(row);
                }
            }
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

const SOURCED_TABLES: [&str; 9] = [
    "corps",
    "declarer_classe",
    "declarer_module",
    "declarer_systeme",
    "emporter_systeme",
    "ligne_de_marche",
    "categorie_de_population",
    "consommation_par_habitant",
    "cohorte",
];

/// QD-T05
#[test]
fn qd_t05_a_market_population_or_module_row_declares_its_status_and_source() {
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

/// The rooms of each vessel class, by identifier and genre, as the reference data gives them.
fn class_rooms(s: &Sources) -> BTreeMap<String, Vec<(String, String)>> {
    let mut rooms: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    // The captain's private cabin is no room of the crew's routine.
    let shared = s.catalogue["piece_de_pont"]
        .rows
        .iter()
        .filter(|row| row.get("cabine_privee") != Some(&json!(true)));
    for row in shared {
        let text = |c: &str| row[c].as_str().expect("a text").to_string();
        let id = text("id");
        let id = id
            .split_once('/')
            .map_or(id.clone(), |(_, name)| name.to_string());
        rooms
            .entry(text("composer_pont"))
            .or_default()
            .push((id, text("genre")));
    }
    rooms
}

/// RU-T10 (warning): each fallback of the routine the reference data signals names a class whose
/// plan lacks the room of a genre of the day plan or of a workplace, and each such lack is
/// signalled, with its stable code.
#[test]
fn the_routine_fallbacks_name_the_missing_rooms() {
    let s = sources();
    let signalled: Vec<(String, String)> = notices(&s)
        .into_iter()
        .filter_map(|n| match n {
            Notice::RoutineFallback { class, missing } => Some((class, missing)),
            _ => None,
        })
        .collect();
    let mut expected = std::collections::BTreeSet::new();
    let day = &s.catalogue["journee_type"].rows;
    let workplaces = &s.catalogue["lieu_de_travail"].rows;
    for (class, rooms) in class_rooms(&s) {
        for genre in day.iter().filter_map(|r| r["genre"].as_str()) {
            if rooms.iter().filter(|(_, g)| g == genre).count() == 0 {
                expected.insert((class.clone(), genre.to_string()));
            }
        }
        for row in workplaces {
            let room = row["piece"].as_str().expect("a room");
            if !rooms.iter().any(|(id, _)| id == room) {
                let profession = row["metier"].as_str().expect("a profession");
                expected.insert((class.clone(), profession.to_string()));
            }
        }
    }
    assert_eq!(signalled, expected.into_iter().collect::<Vec<_>>());
    if let Some((class, missing)) = signalled.first() {
        let notice = Notice::RoutineFallback {
            class: class.clone(),
            missing: missing.clone(),
        };
        assert_eq!(
            notice.to_string(),
            format!("world.routine_fallback {class} {missing}")
        );
    }
}

/// QD-T08 (QD-I5): the unloaded columns of the reference data, each once with its row count.
#[test]
fn qd_t08_the_reference_data_signals_its_unloaded_columns() {
    let columns: Vec<Notice> = notices(&sources())
        .into_iter()
        .filter(|n| matches!(n, Notice::Column { .. }))
        .collect();
    assert_eq!(
        columns,
        [
            column_notice("activite_avec_pause", "provisoire", 2),
            column_notice("activite_avec_pause", "remplace_par", 2),
            column_notice("bien", "provisoire", 22),
            column_notice("bien", "remplace_par", 22),
            column_notice("bien", "source", 22),
            column_notice("bien", "statut", 22),
            column_notice("caution_de_type", "provisoire", 2),
            column_notice("caution_de_type", "remplace_par", 2),
            column_notice("conteneur", "provisoire", 1),
            column_notice("conteneur", "remplace_par", 1),
            column_notice("convention_d_objets", "provisoire", 1),
            column_notice("convention_d_objets", "remplace_par", 1),
            column_notice("convention_d_ordre", "provisoire", 1),
            column_notice("convention_d_ordre", "remplace_par", 1),
            column_notice("convention_de_livraison", "provisoire", 1),
            column_notice("convention_de_livraison", "remplace_par", 1),
            column_notice("convention_de_presence", "provisoire", 1),
            column_notice("convention_de_presence", "remplace_par", 1),
            column_notice("convention_de_radar", "provisoire", 1),
            column_notice("convention_de_radar", "remplace_par", 1),
            column_notice("convention_de_routine", "provisoire", 1),
            column_notice("convention_de_routine", "remplace_par", 1),
            column_notice("corps", "provisoire", 21),
            column_notice("corps", "remplace_par", 21),
            column_notice("declarer_classe", "provisoire", 16),
            column_notice("declarer_classe", "remplace_par", 16),
            column_notice("declarer_module", "provisoire", 1),
            column_notice("declarer_module", "remplace_par", 1),
            column_notice("declarer_systeme", "provisoire", 20),
            column_notice("declarer_systeme", "remplace_par", 20),
            column_notice("evenement_a_signaler", "provisoire", 6),
            column_notice("evenement_a_signaler", "remplace_par", 6),
            column_notice("journee_type", "provisoire", 6),
            column_notice("journee_type", "remplace_par", 6),
            column_notice("lieu", "archetype", 3),
            column_notice("lieu", "etablissement", 1),
            column_notice("lieu", "quartier", 1),
            column_notice("lieu_de_travail", "provisoire", 16),
            column_notice("lieu_de_travail", "remplace_par", 16),
            column_notice("manutention", "provisoire", 1),
            column_notice("manutention", "remplace_par", 1),
            column_notice("metier_qui_commande", "provisoire", 1),
            column_notice("metier_qui_commande", "remplace_par", 1),
            column_notice("objet_trouvable", "provisoire", 6),
            column_notice("objet_trouvable", "remplace_par", 6),
            column_notice("offre_d_equipement", "provisoire", 10),
            column_notice("offre_d_equipement", "remplace_par", 10),
            column_notice("offre_d_objet", "provisoire", 14),
            column_notice("offre_d_objet", "remplace_par", 14),
            column_notice("offre_de_vaisseau", "provisoire", 3),
            column_notice("offre_de_vaisseau", "remplace_par", 3),
            column_notice("organisation", "regir_organisation", 2),
            column_notice("parole", "provisoire", 8),
            column_notice("parole", "remplace_par", 8),
            column_notice("pause", "provisoire", 1),
            column_notice("pause", "remplace_par", 1),
            column_notice("personnage", "etat", 2),
            column_notice("personnage", "statut", 2),
            column_notice("robot", "installer_version_tick_d_installation", 1),
            column_notice("type_affirmable", "designation", 2),
        ]
    );
    assert_eq!(
        column_notice("corps", "provisoire", 21).to_string(),
        "world.column_not_loaded corps provisoire 21"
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
            row["installer_systeme"] = installed["installer_systeme"].clone();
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
    // Only the removed column's notice goes: the other notices follow the data.
    assert_eq!(all.len(), notices(&sources()).len() - 1);
}

/// Asserts a refusal and its place: cause, file, 1-based line and column.
fn assert_refused_at(s: &Sources, cause: Cause, table: &str, line: usize, column: &str) {
    let error = refused(s);
    assert_eq!(error.cause, cause, "{table}.{column}");
    let at = error.location.expect("a location");
    assert!(at.file.ends_with(&format!("{table}.json")), "{}", at.file);
    assert_eq!(at.line, Some(line), "{table}.{column}");
    assert_eq!(at.column.as_deref(), Some(column), "{table}");
}

/// The columns citing a sourced value, with the expected unit (section 3.5).
const CITED_UNITS: [(&str, &str, &str); 8] = [
    ("asteroide", "contenir_reserve", "g"),
    ("modele_de_foreuse", "rendre", "g/h"),
    ("modele_de_foreuse", "durer_entre_pannes", "ms"),
    ("modele_de_foreuse", "durer_reparation", "ms"),
    ("modele_de_foreuse", "multiplier_fiabilite", "facteur"),
    ("modele_de_foreuse", "consommer_pieces", "lot"),
    ("source_de_pieces", "approvisionner", "lot"),
    ("modele_de_mine", "stocker_jours", "jour"),
];

/// QD-T11
#[test]
fn qd_t11_a_value_in_another_unit_is_refused() {
    for (table, column, unit) in CITED_UNITS {
        let mut s = sources();
        let cited = first(&mut s, table)[column].clone();
        let values = rows(&mut s, "valeur_sourcee");
        let position = values.iter().position(|v| v["id"] == cited);
        let position = position.expect("the cited value");
        assert_eq!(values[position]["unite"], json!(unit), "{table}.{column}");
        values[position]["unite"] = json!("t");
        assert_refused_at(
            &s,
            Cause::ConstraintViolation,
            "valeur_sourcee",
            position + 1,
            "unite",
        );
    }
}

/// QD-T12: the kernel refuses a system of a category its vessel class does not have
/// (`specs/noyau/classes-et-prereglages.md`, section 3.9).
#[test]
fn qd_t12_a_system_of_an_absent_category_is_refused() {
    let mut s = sources();
    load_sources("r1", &s).expect("the reference data loads");
    // The structure system of Aube concretises a category its class no longer has.
    let absent = json!("structure_armor");
    rows(&mut s, "classer").retain(|r| r["categorie_de_systeme"] != absent);
    let sorts: Vec<Value> = rows(&mut s, "sorte")
        .iter()
        .filter(|r| r["appartenir"] == absent)
        .map(|r| r["id"].clone())
        .collect();
    rows(&mut s, "offrir").retain(|r| !sorts.contains(&r["sorte"]));
    let error = refused(&s);
    assert!(
        matches!(
            error.cause,
            Cause::Genesis(kernel::GenesisError::Creation {
                cause: kernel::CreationError::RecipeMismatch,
                ..
            })
        ),
        "{error:?}"
    );
}

/// QD-T13 (QD-I2): the composite keys the kernel does not refuse itself.
#[test]
fn qd_t13_a_repeated_composite_key_is_refused_with_its_position() {
    let mut s = sources();
    let copy = rows(&mut s, "etre_affirmable")[0].clone();
    rows(&mut s, "etre_affirmable").push(copy);
    let line = rows(&mut s, "etre_affirmable").len();
    assert_refused_at(
        &s,
        Cause::DuplicateIdentifier,
        "etre_affirmable",
        line,
        "type_affirmable",
    );

    let mut s = sources();
    for _ in 0..2 {
        rows(&mut s, "relier").push(json!({"interface": 8, "interface_2": 8}));
    }
    assert_refused_at(&s, Cause::DuplicateIdentifier, "relier", 2, "interface");
}

/// QD-T14
#[test]
fn qd_t14_a_text_holding_the_null_character_is_refused() {
    let mut s = sources();
    first(&mut s, "lieu").insert("quartier".into(), json!("a\u{0}b"));
    assert_refused_at(&s, Cause::ConstraintViolation, "lieu", 1, "quartier");
}

/// QD-T15 and QD-T06: the time parameters declare their status and source, which change nothing.
#[test]
fn qd_t15_the_time_parameters_declare_their_status_and_source() {
    let layout = Layout::under(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let reference = world::read_time(&layout).expect("the reference parameters");
    let data = |status: &str, source: &str| json!({"k": 24, "duree_tick_region_ms": 60_000, "statut": status, "source": source});
    let altered = world::check_time(&layout, &data("PROJECTION", "another"), "temps.json");
    assert_eq!(altered.expect("accepted"), reference);
    for column in ["statut", "source"] {
        let mut missing = data("CHOIX FICTIF", "aucune");
        missing.as_object_mut().expect("an object").remove(column);
        let error = world::check_time(&layout, &missing, "temps.json").unwrap_err();
        assert_eq!(error.cause, Cause::ValueWithoutStatusOrSource, "{column}");
        let at = error.location.expect("a location");
        assert_eq!(at.column.as_deref(), Some(column));
    }
    let unknown = world::check_time(&layout, &data("INVENTÉ", "aucune"), "temps.json");
    assert_eq!(unknown.unwrap_err().cause, Cause::SchemaViolation);
}

/// RU-T10: a day plan without its watch, or whose fixed segments exceed a day, is refused with
/// `world.routine_invalid`.
#[test]
fn ru_t10_an_invalid_day_plan_is_refused() {
    let mut s = sources();
    for row in rows(&mut s, "journee_type") {
        row.as_object_mut().expect("a row").remove("part");
        if row.get("duree").is_none() {
            row["duree"] = json!(1);
        }
    }
    assert_eq!(refused(&s).cause, Cause::RoutineInvalid);
    assert_eq!(Cause::RoutineInvalid.id(), "world.routine_invalid");
    let mut s = sources();
    for row in rows(&mut s, "journee_type") {
        if row.get("duree").is_some() {
            row["duree"] = json!(1_440);
        }
    }
    assert_eq!(refused(&s).cause, Cause::RoutineInvalid);
}
