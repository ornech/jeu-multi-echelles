//! Catalogue sheets (`specs/noyau/fiches-de-catalogue.md`, section 5): one file per vessel
//! module and per vessel class. Each test alters a private copy of the catalogue.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use world::{
    Cause, Layout, LoadError, Sources, Table, build_facts, load, load_sources, read_sources,
};

const SHEET_TABLES: [&str; 5] = [
    "modele_d_equipement",
    "declarer",
    "type_de_vaisseau",
    "systeme_prevu",
    "emporter",
];

const HOLD: &str = "modules/hold.json";
const THRUSTER: &str = "modules/thruster.json";
const FREIGHTER: &str = "classes-de-vaisseau/light_freighter.json";

fn repository() -> Layout {
    Layout::under(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
}

/// The files under `directory`, as paths relative to it, in name order.
fn files(directory: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![PathBuf::new()];
    while let Some(relative) = pending.pop() {
        for entry in std::fs::read_dir(directory.join(&relative)).expect("a directory") {
            let entry = entry.expect("an entry");
            let child = relative.join(entry.file_name());
            if entry.path().is_dir() {
                pending.push(child);
            } else {
                found.push(child);
            }
        }
    }
    found.sort();
    found
}

/// The repository, with a copy of its catalogue free to alter, written in the order of `files`.
fn copy_of_catalogue(name: &str, reversed: bool) -> Layout {
    let mut layout = repository();
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("sheets_{name}"));
    let _ = std::fs::remove_dir_all(&root);
    let mut sources = files(&layout.catalogue);
    if reversed {
        sources.reverse();
    }
    for file in sources {
        let target = root.join(&file);
        std::fs::create_dir_all(target.parent().expect("a parent")).expect("a directory");
        std::fs::copy(layout.catalogue.join(&file), target).expect("a copy");
    }
    layout.catalogue = root;
    layout
}

fn sheet(layout: &Layout, file: &str) -> Value {
    let text = std::fs::read_to_string(layout.catalogue.join(file)).expect("a sheet");
    serde_json::from_str(&text).expect("JSON")
}

fn write(layout: &Layout, file: &str, value: &Value) {
    let path = layout.catalogue.join(file);
    std::fs::create_dir_all(path.parent().expect("a parent")).expect("a directory");
    std::fs::write(path, value.to_string()).expect("written");
}

fn alter(layout: &Layout, file: &str, change: impl FnOnce(&mut Value)) {
    let mut value = sheet(layout, file);
    change(&mut value);
    write(layout, file, &value);
}

fn remove(value: &mut Value, key: &str) {
    value.as_object_mut().expect("an object").remove(key);
}

fn refusal(layout: &Layout) -> LoadError {
    match load("r1", layout) {
        Err(error) => error,
        Ok(_) => panic!("the data must be refused"),
    }
}

/// The refusal names the sheet and the field, never a row of a table.
fn assert_refused(layout: &Layout, cause: Cause, file: &str, field: &str) {
    let error = refusal(layout);
    assert_eq!(error.cause, cause, "{error:?}");
    let at = error.location.expect("a location");
    assert!(at.file.ends_with(file), "{} vs {file}", at.file);
    assert_eq!(at.line, None, "{}", at.file);
    assert_eq!(at.column.as_deref(), Some(field), "{}", at.file);
}

/// A fresh copy altered by one change is refused with `cause` at `field`.
fn refused_change(
    name: &str,
    file: &str,
    change: impl FnOnce(&mut Value),
    cause: Cause,
    field: &str,
) {
    let layout = copy_of_catalogue(name, false);
    alter(&layout, file, change);
    assert_refused(&layout, cause, file, field);
}

fn rows<'a>(sources: &'a Sources, table: &str) -> &'a [Value] {
    sources
        .catalogue
        .get(table)
        .map_or(&[][..], |t| t.rows.as_slice())
}

fn row<'a>(sources: &'a Sources, table: &str, matching: &[(&str, &str)]) -> &'a Value {
    rows(sources, table)
        .iter()
        .find(|row| {
            matching
                .iter()
                .all(|(column, value)| row[*column] == *value)
        })
        .expect("the row")
}

fn declared<'a>(sources: &'a Sources, module: &str, property: &str) -> &'a Value {
    row(
        sources,
        "declarer",
        &[("modele_d_equipement", module), ("propriete", property)],
    )
}

/// The facts of the sources, as sorted texts: neither order nor identifier counts.
fn facts(sources: &Sources) -> Vec<String> {
    let mut texts: Vec<String> = build_facts(sources)
        .expect("facts")
        .iter()
        .map(|fact| format!("{fact:?}"))
        .collect();
    texts.sort();
    texts
}

// FC-T01 (FC-I3): the sheets give the facts the five tables gave before them.
#[test]
fn fc_t01_the_sheets_give_the_facts_of_the_former_tables() {
    let from_sheets = read_sources(&repository()).expect("sheets");
    let mut from_tables = from_sheets.clone();
    from_tables.origins.clear();
    let old = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/old_catalogue_tables");
    for table in SHEET_TABLES {
        let path = old.join(format!("{table}.json"));
        let text = std::fs::read_to_string(&path).expect("a former table");
        let rows: Vec<Value> = serde_json::from_str(&text).expect("JSON rows");
        let file = path.display().to_string();
        from_tables
            .catalogue
            .insert(table.to_string(), Table { file, rows });
    }
    load_sources("r1", &from_tables).expect("the former tables load");
    load_sources("r1", &from_sheets).expect("the sheets load");
    let before = facts(&from_tables);
    assert!(before.iter().any(|fact| fact.contains("light_freighter")));
    assert_eq!(before, facts(&from_sheets));
}

// FC-T02 (FC-I2, section 3.4): a value carries the mentions of its sheet.
#[test]
fn fc_t02_a_value_inherits_the_mentions_of_its_sheet() {
    let layout = copy_of_catalogue("inherited", false);
    let head = sheet(&layout, HOLD);
    let sources = read_sources(&layout).expect("sheets");
    let slots = declared(&sources, "hold", "container_slots");
    for mention in ["statut", "source", "provisoire", "remplace_par"] {
        assert_eq!(slots[mention], head[mention], "{mention}");
    }
    let mass = declared(&sources, "hold", "mass");
    let written = &head["proprietes"]["mass"];
    assert_eq!(mass["valeur"], written["valeur"]);
    assert_eq!(mass["provisoire"], written["provisoire"]);
    assert_eq!(mass["remplace_par"], written["remplace_par"]);
    assert_eq!(mass["statut"], head["statut"]);
    assert_eq!(mass["source"], head["source"]);
}

// FC-T02: a correction replaces the pair it writes, and that one only.
#[test]
fn fc_t02_a_correction_replaces_the_written_pair_only() {
    let layout = copy_of_catalogue("corrected", false);
    alter(&layout, HOLD, |hold| {
        hold["proprietes"]["container_slots"] =
            json!({"valeur": 4, "statut": "PROJECTION", "source": "another"});
    });
    alter(&layout, FREIGHTER, |class| {
        class["modules"][1]["statut"] = json!("CHOIX FICTIF");
        class["modules"][1]["source"] = json!("a choice");
    });
    let sources = read_sources(&layout).expect("sheets");
    let head = sheet(&layout, HOLD);
    let slots = declared(&sources, "hold", "container_slots");
    assert_eq!(slots["statut"], "PROJECTION");
    assert_eq!(slots["source"], "another");
    assert_eq!(slots["provisoire"], head["provisoire"]);
    assert_eq!(slots["remplace_par"], head["remplace_par"]);
    let carried =
        |module: &str| row(&sources, "emporter", &[("modele_d_equipement", module)]).clone();
    assert_eq!(carried("thruster")["statut"], "CHOIX FICTIF");
    assert_eq!(carried("thruster")["source"], "a choice");
    assert_eq!(
        carried("hold")["statut"],
        sheet(&layout, FREIGHTER)["statut"]
    );
    load_sources("r1", &sources).expect("the sheets load");
}

// FC-T03 (FC-I2): a sheet without status or source is refused.
#[test]
fn fc_t03_a_sheet_without_status_or_source_is_refused() {
    for (index, file) in [HOLD, FREIGHTER].into_iter().enumerate() {
        for mention in ["statut", "source"] {
            refused_change(
                &format!("unsourced_{index}_{mention}"),
                file,
                |value| remove(value, mention),
                Cause::ValueWithoutStatusOrSource,
                mention,
            );
        }
    }
}

// FC-T04 (section 3.4): half a pair is refused, at the head as in a correction.
#[test]
fn fc_t04_an_incomplete_pair_is_refused() {
    let violation = || Cause::SchemaViolation;
    refused_change(
        "head_pair",
        HOLD,
        |hold| remove(hold, "remplace_par"),
        violation(),
        "remplace_par",
    );
    refused_change(
        "class_pair",
        FREIGHTER,
        |class| class["provisoire"] = json!("something"),
        violation(),
        "remplace_par",
    );
    refused_change(
        "value_pair",
        HOLD,
        |hold| hold["proprietes"]["mass"]["statut"] = json!("PROJECTION"),
        violation(),
        "proprietes/mass/source",
    );
    refused_change(
        "line_pair",
        FREIGHTER,
        |class| class["modules"][1]["source"] = json!("another"),
        violation(),
        "modules/1/statut",
    );
}

// FC-T05 (section 3.6): the file name is the identifier of the sheet.
#[test]
fn fc_t05_a_file_name_other_than_the_identifier_is_refused() {
    assert_eq!(Cause::SheetNameMismatch.id(), "world.sheet_name_mismatch");
    for (index, file) in [HOLD, FREIGHTER].into_iter().enumerate() {
        refused_change(
            &format!("renamed_{index}"),
            file,
            |value| value["id"] = json!("other"),
            Cause::SheetNameMismatch,
            "id",
        );
    }
}

// FC-T05: unknown, missing and badly typed fields.
#[test]
fn fc_t05_a_sheet_that_breaks_its_schema_is_refused() {
    let violation = || Cause::SchemaViolation;
    refused_change(
        "unknown_field",
        HOLD,
        |hold| hold["colour"] = json!("red"),
        violation(),
        "colour",
    );
    refused_change(
        "unknown_line_field",
        FREIGHTER,
        |class| class["modules"][0]["colour"] = json!("red"),
        violation(),
        "modules/0/colour",
    );
    refused_change(
        "missing_field",
        HOLD,
        |hold| remove(hold, "designation"),
        violation(),
        "designation",
    );
    refused_change(
        "decimal_value",
        THRUSTER,
        |thruster| thruster["proprietes"]["mass"] = json!(4000.5),
        violation(),
        "proprietes/mass",
    );
    refused_change(
        "decimal_corrected_value",
        HOLD,
        |hold| hold["proprietes"]["mass"]["valeur"] = json!(3500.5),
        violation(),
        "proprietes/mass/valeur",
    );
    refused_change(
        "decimal_quantity",
        FREIGHTER,
        |class| class["modules"][0]["quantite"] = json!(1.5),
        violation(),
        "modules/0/quantite",
    );
}

// FC-T05: a sheet that is not JSON keeps the reading code.
#[test]
fn fc_t05_a_sheet_that_is_not_json_is_refused() {
    let layout = copy_of_catalogue("not_json", false);
    std::fs::write(layout.catalogue.join(HOLD), "{").expect("written");
    let error = refusal(&layout);
    assert_eq!(error.cause, Cause::NotJson);
    assert!(error.location.expect("a location").file.ends_with(HOLD));
}

// FC-T06 (section 3.3): a module goes in the system of its category.
#[test]
fn fc_t06_a_module_outside_the_systems_of_its_class_is_refused() {
    refused_change(
        "outside",
        FREIGHTER,
        |class| {
            let systems = class["systemes"].as_array_mut().expect("systems");
            systems.retain(|category| category != "cargo");
        },
        Cause::CategoryMismatch,
        "modules/9/module",
    );
}

// FC-T06 (CV3): at most one system per category, and one line per module.
#[test]
fn fc_t06_a_system_or_a_module_cited_twice_is_refused() {
    refused_change(
        "system_twice",
        FREIGHTER,
        |class| class["systemes"][1] = json!("propulsion"),
        Cause::DuplicateIdentifier,
        "systemes/1",
    );
    refused_change(
        "module_twice",
        FREIGHTER,
        |class| class["modules"][1]["module"] = json!("fusion_reactor"),
        Cause::DuplicateIdentifier,
        "modules/1/module",
    );
}

// Section 3.6: the other checks keep their code, and name the sheet.
#[test]
fn the_other_refusals_name_the_sheet_and_the_field() {
    refused_change(
        "unknown_module",
        FREIGHTER,
        |class| class["modules"][1]["module"] = json!("warp_drive"),
        Cause::DanglingReference,
        "modules/1/module",
    );
    refused_change(
        "unknown_property",
        HOLD,
        |hold| hold["proprietes"]["colour"] = json!(1),
        Cause::DanglingReference,
        "proprietes/colour",
    );
    refused_change(
        "unknown_line_status",
        FREIGHTER,
        |class| {
            class["modules"][1]["statut"] = json!("GUESS");
            class["modules"][1]["source"] = json!("none");
        },
        Cause::ConstraintViolation,
        "modules/1/statut",
    );
    refused_change(
        "unknown_status",
        HOLD,
        |hold| {
            hold["proprietes"]["mass"]["statut"] = json!("GUESS");
            hold["proprietes"]["mass"]["source"] = json!("none");
        },
        Cause::ConstraintViolation,
        "proprietes/mass/statut",
    );
    refused_change(
        "no_mass",
        HOLD,
        |hold| remove(&mut hold["proprietes"], "mass"),
        Cause::RequiredPropertyMissing,
        "id",
    );
}

// FC-T07 (FC-I1): a sheet is the only place of a definition.
#[test]
fn fc_t07_a_former_table_file_is_refused() {
    for table in SHEET_TABLES {
        let layout = copy_of_catalogue(&format!("former_{table}"), false);
        let file = format!("{table}.json");
        write(&layout, &file, &json!([]));
        let error = refusal(&layout);
        assert_eq!(error.cause, Cause::UnknownTable, "{table}");
        assert!(error.location.expect("a location").file.ends_with(&file));
    }
}

// FC-T08 (FC-I4, section 3.5): the order never comes from the file system.
#[test]
fn fc_t08_the_creation_order_of_the_files_does_not_change_the_facts() {
    let forward = copy_of_catalogue("forward", false);
    let backward = copy_of_catalogue("backward", true);
    let first = load("r1", &forward).expect("loaded");
    let second = load("r1", &backward).expect("loaded");
    assert_eq!(first.fact_log(), second.fact_log());
    assert_eq!(first.fact_log().head(), second.fact_log().head());
}

// FC-T08: sheets by ascending identifier, properties by ascending identifier.
#[test]
fn fc_t08_sheets_and_properties_come_in_ascending_order() {
    let layout = copy_of_catalogue("ordered", false);
    // A hyphen sorts before the dot of the extension: the order is that of the identifiers.
    let mut variant = sheet(&layout, HOLD);
    variant["id"] = json!("hold-b");
    write(&layout, "modules/hold-b.json", &variant);
    let sources = read_sources(&layout).expect("sheets");
    let ids: Vec<&str> = rows(&sources, "modele_d_equipement")
        .iter()
        .map(|row| row["id"].as_str().expect("an identifier"))
        .collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    assert_eq!(ids, sorted);
    let values: Vec<(&str, &str)> = rows(&sources, "declarer")
        .iter()
        .map(|row| {
            let text = |column: &str| row[column].as_str().expect("a text");
            (text("modele_d_equipement"), text("propriete"))
        })
        .collect();
    let mut sorted = values.clone();
    sorted.sort_unstable();
    assert_eq!(values, sorted);
}

// Section 6: no sheet, no module and no class; the world that cites one is refused.
#[test]
fn absent_sheet_directories_are_an_empty_catalogue() {
    let layout = copy_of_catalogue("empty", false);
    for directory in ["modules", "classes-de-vaisseau"] {
        std::fs::remove_dir_all(layout.catalogue.join(directory)).expect("removed");
    }
    let sources = read_sources(&layout).expect("an empty catalogue");
    for table in SHEET_TABLES {
        assert!(rows(&sources, table).is_empty(), "{table}");
    }
    assert_eq!(refusal(&layout).cause, Cause::DanglingReference);
}

// Section 6: a class without module, a module no class carries, a file that is not a sheet.
#[test]
fn an_empty_class_an_unused_module_and_another_file_are_accepted() {
    let layout = copy_of_catalogue("accepted", false);
    let mut unused = sheet(&layout, HOLD);
    unused["id"] = json!("spare_hold");
    write(&layout, "modules/spare_hold.json", &unused);
    let mut empty = sheet(&layout, FREIGHTER);
    empty["id"] = json!("empty_hull");
    empty["modules"] = json!([]);
    write(&layout, "classes-de-vaisseau/empty_hull.json", &empty);
    std::fs::write(layout.catalogue.join("modules/notes.md"), "notes").expect("written");
    load("r1", &layout).expect("accepted");
}
