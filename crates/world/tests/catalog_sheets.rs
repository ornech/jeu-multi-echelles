//! Catalogue sheets (`specs/noyau/fiches-de-catalogue.md`, section 5): one file per module, per
//! onboard system, per vessel class and per preset. Each test alters a private copy of the
//! catalogue.

use std::path::{Path, PathBuf};

use kernel::{DefinitionError, FactPayload};
use serde_json::{Value, json};
use world::{Cause, Layout, LoadError, Sources, load, load_sources, read_sources};

const SHEET_TABLES: [&str; 14] = [
    "module",
    "systeme_embarque",
    "declarer_module",
    "declarer_systeme",
    "classe_de_vaisseau",
    "classer",
    "offrir",
    "declarer_classe",
    "piece_de_pont",
    "percer",
    "porte_exterieure",
    "prereglage",
    "emporter_systeme",
    "emporter_module",
];

const HOLD: &str = "modules/hold.json";
const THRUSTER: &str = "equipements/thruster.json";
const FREIGHTER: &str = "vaisseaux/light_freighter.json";
const PRESET: &str = "prereglages/light_freighter.standard.json";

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
    let error = match load("r1", &layout) {
        Err(error) => error,
        Ok(_) => panic!("{name}: the data is accepted"),
    };
    assert_eq!(error.cause, cause, "{name}: {error:?}");
    let at = error.location.expect("a location");
    assert!(at.file.ends_with(file), "{name}: {} vs {file}", at.file);
    assert_eq!(at.line, None, "{name}: {}", at.file);
    assert_eq!(at.column.as_deref(), Some(field), "{name}: {}", at.file);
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

fn declared<'a>(
    sources: &'a Sources,
    table: &str,
    column: &str,
    id: &str,
    property: &str,
) -> &'a Value {
    row(sources, table, &[(column, id), ("propriete", property)])
}

// FC-T02 (FC-I2, section 3.4): a value carries the mentions of its sheet.
#[test]
fn fc_t02_a_value_inherits_the_mentions_of_its_sheet() {
    let layout = copy_of_catalogue("inherited", false);
    let head = sheet(&layout, HOLD);
    let sources = read_sources(&layout).expect("sheets");
    let capacity = declared(
        &sources,
        "declarer_module",
        "module",
        "hold",
        "container_capacity",
    );
    for mention in ["statut", "source", "provisoire", "remplace_par"] {
        assert_eq!(capacity[mention], head[mention], "{mention}");
    }
    let mass = declared(&sources, "declarer_module", "module", "hold", "mass");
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
        hold["proprietes"]["container_capacity"] =
            json!({"valeur": 4, "statut": "PROJECTION", "source": "another"});
    });
    alter(&layout, PRESET, |preset| {
        preset["systemes"][1]["statut"] = json!("CHOIX FICTIF");
        preset["systemes"][1]["source"] = json!("a choice");
    });
    let sources = read_sources(&layout).expect("sheets");
    let head = sheet(&layout, HOLD);
    let capacity = declared(
        &sources,
        "declarer_module",
        "module",
        "hold",
        "container_capacity",
    );
    assert_eq!(capacity["statut"], "PROJECTION");
    assert_eq!(capacity["source"], "another");
    assert_eq!(capacity["provisoire"], head["provisoire"]);
    assert_eq!(capacity["remplace_par"], head["remplace_par"]);
    let carried = |system: &str| {
        row(
            &sources,
            "emporter_systeme",
            &[("systeme_embarque", system)],
        )
        .clone()
    };
    assert_eq!(carried("thruster")["statut"], "CHOIX FICTIF");
    assert_eq!(carried("thruster")["source"], "a choice");
    assert_eq!(
        carried("fusion_reactor")["statut"],
        sheet(&layout, PRESET)["statut"]
    );
    load_sources("r1", &sources).expect("the sheets load");
}

// FC-T03 (FC-I2): a sheet without status or source is refused.
#[test]
fn fc_t03_a_sheet_without_status_or_source_is_refused() {
    for (index, file) in [HOLD, THRUSTER, FREIGHTER, PRESET].into_iter().enumerate() {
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
        |class| {
            class["provisoire"] = json!("something");
            remove(class, "remplace_par");
        },
        violation(),
        "remplace_par",
    );
    refused_change(
        "preset_pair",
        PRESET,
        |preset| preset["provisoire"] = json!("something"),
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
        PRESET,
        |preset| preset["systemes"][1]["source"] = json!("another"),
        violation(),
        "systemes/1/statut",
    );
}

// FC-T05 (section 3.6): the file name is the identifier of the sheet.
#[test]
fn fc_t05_a_file_name_other_than_the_identifier_is_refused() {
    assert_eq!(Cause::SheetNameMismatch.id(), "world.sheet_name_mismatch");
    for (index, file) in [HOLD, FREIGHTER, PRESET].into_iter().enumerate() {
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
        PRESET,
        |preset| preset["systemes"][0]["colour"] = json!("red"),
        violation(),
        "systemes/0/colour",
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
        PRESET,
        |preset| preset["systemes"][0]["quantite"] = json!(1.5),
        violation(),
        "systemes/0/quantite",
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

// FC-T06 (section 3.3): a slot of an unknown sort, and a preset citing an unknown system.
#[test]
fn fc_t06_a_slot_of_an_unknown_sort_is_refused() {
    refused_change(
        "unknown_sort",
        FREIGHTER,
        |class| {
            let slots = class["emplacements"].as_object_mut().expect("slots");
            slots.insert("warp_core".to_string(), json!(1));
        },
        Cause::DanglingReference,
        "emplacements/warp_core",
    );
    refused_change(
        "unknown_system",
        PRESET,
        |preset| preset["systemes"][0]["systeme"] = json!("warp_core"),
        Cause::DanglingReference,
        "systemes/0/systeme",
    );
}

// FC-T06 (CV3): one line per system, one line per module.
#[test]
fn fc_t06_a_system_or_a_module_cited_twice_is_refused() {
    refused_change(
        "system_twice",
        PRESET,
        |preset| preset["systemes"][1]["systeme"] = json!("fusion_reactor"),
        Cause::DuplicateIdentifier,
        "systemes/1/systeme",
    );
    refused_change(
        "module_twice",
        PRESET,
        |preset| preset["modules"][1] = json!("hold"),
        Cause::DuplicateIdentifier,
        "modules/1",
    );
}

// Section 3.6: the other checks keep their code, and name the sheet.
#[test]
fn the_other_refusals_name_the_sheet_and_the_field() {
    refused_change(
        "unknown_module",
        PRESET,
        |preset| preset["modules"][1] = json!("warp_drive"),
        Cause::DanglingReference,
        "modules/1",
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
        PRESET,
        |preset| {
            preset["systemes"][1]["statut"] = json!("GUESS");
            preset["systemes"][1]["source"] = json!("none");
        },
        Cause::ConstraintViolation,
        "systemes/1/statut",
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
    let ids: Vec<&str> = rows(&sources, "module")
        .iter()
        .map(|row| row["id"].as_str().expect("an identifier"))
        .collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    assert_eq!(ids, sorted);
    let values: Vec<(&str, &str)> = rows(&sources, "declarer_module")
        .iter()
        .map(|row| {
            let text = |column: &str| row[column].as_str().expect("a text");
            (text("module"), text("propriete"))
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
    for directory in ["modules", "equipements", "vaisseaux", "prereglages"] {
        std::fs::remove_dir_all(layout.catalogue.join(directory)).expect("removed");
    }
    let sources = read_sources(&layout).expect("an empty catalogue");
    for table in SHEET_TABLES {
        assert!(rows(&sources, table).is_empty(), "{table}");
    }
    assert_eq!(refusal(&layout).cause, Cause::DanglingReference);
}

// Section 6: a class without preset, a module no preset carries, a file that is not a sheet.
#[test]
fn an_unused_class_an_unused_module_and_another_file_are_accepted() {
    let layout = copy_of_catalogue("accepted", false);
    let mut unused = sheet(&layout, HOLD);
    unused["id"] = json!("spare_hold");
    write(&layout, "modules/spare_hold.json", &unused);
    let mut spare = sheet(&layout, FREIGHTER);
    spare["id"] = json!("spare_class");
    write(&layout, "vaisseaux/spare_class.json", &spare);
    std::fs::write(layout.catalogue.join("modules/notes.md"), "notes").expect("written");
    load("r1", &layout).expect("accepted");
}

/// A fresh copy altered by one change is refused with `cause`, and the refusal names `file`.
fn refused_cause(name: &str, file: &str, change: impl FnOnce(&mut Value), cause: Cause) {
    let layout = copy_of_catalogue(name, false);
    alter(&layout, file, change);
    let error = refusal(&layout);
    assert_eq!(error.cause, cause, "{name}: {error:?}");
    let at = error.location.expect("a location");
    assert!(at.file.ends_with(file), "{name}: {}", at.file);
}

/// A fresh copy altered by one change is refused by the kernel with `cause`.
fn refused_definition(
    name: &str,
    file: &str,
    change: impl FnOnce(&mut Value),
    cause: DefinitionError,
) {
    let layout = copy_of_catalogue(name, false);
    alter(&layout, file, change);
    let error = refusal(&layout);
    match &error.cause {
        Cause::Genesis(kernel::GenesisError::Definition { cause: found, .. }) => {
            assert_eq!(*found, cause, "{name}");
        }
        other => panic!("{name}: {other:?}"),
    }
}

/// Removes a plan piece and the door that served it, keeping the rest of the plan consistent.
fn drop_room(class: &mut Value, piece: usize, door: usize) {
    class["plan"]["pieces"]
        .as_array_mut()
        .expect("pieces")
        .remove(piece);
    class["plan"]["portes"]
        .as_array_mut()
        .expect("doors")
        .remove(door);
}

// CP-T03 (CP-I2, section 3.9): a preset beyond the slots, a preset of an absent category, and
// an offered sort of an absent category are refused, each with its code.
#[test]
fn cp_t03_a_preset_or_a_slot_outside_its_class_is_refused() {
    refused_definition(
        "preset_beyond_slots",
        PRESET,
        |preset| preset["systemes"][1]["quantite"] = json!(5),
        DefinitionError::PresetSlotsExceeded,
    );
    refused_definition(
        "preset_absent_category",
        FREIGHTER,
        |class| {
            class["categories"]["security"] = json!(false);
            class["emplacements"]
                .as_object_mut()
                .expect("slots")
                .remove("airlock_control");
            drop_room(class, 13, 12);
        },
        DefinitionError::PresetCategoryAbsent,
    );
    refused_definition(
        "slot_absent_category",
        FREIGHTER,
        |class| {
            class["categories"]["security"] = json!(false);
            drop_room(class, 13, 12);
        },
        DefinitionError::CategoryAbsent,
    );
}

// CP-T04 (section 3.4): a class sheet missing a field or a category, or with a number out of
// bounds, is refused.
#[test]
fn cp_t04_a_class_sheet_outside_its_form_is_refused() {
    refused_change(
        "class_no_description",
        FREIGHTER,
        |class| remove(class, "description"),
        Cause::SchemaViolation,
        "description",
    );
    refused_change(
        "class_no_mass",
        FREIGHTER,
        |class| remove(class, "masse_a_vide_kg"),
        Cause::SchemaViolation,
        "masse_a_vide_kg",
    );
    refused_change(
        "class_no_category",
        FREIGHTER,
        |class| {
            class["categories"]
                .as_object_mut()
                .expect("categories")
                .remove("security");
        },
        Cause::SchemaViolation,
        "categories",
    );
    refused_cause(
        "class_zero_height",
        FREIGHTER,
        |class| class["dimensions_m"]["hauteur"] = json!(0),
        Cause::ConstraintViolation,
    );
    refused_cause(
        "class_crew_inverted",
        FREIGHTER,
        |class| class["informations"]["equipage"]["minimum"] = json!(5),
        Cause::ConstraintViolation,
    );
}

/// CP-T13 (section 3.4): a class plan is refused when it lacks exactly one bridge, has not as
/// many bays as module places, holds a piece out of the frame or overlapping another, leaves a
/// piece without a door, misses the room of a category, or names an absent piece in a door.
#[test]
fn cp_t13_a_class_plan_outside_its_rules_is_refused() {
    refused_change(
        "plan_two_bridges",
        FREIGHTER,
        |class| {
            let pieces = class["plan"]["pieces"].as_array_mut().expect("pieces");
            let mut bridge = pieces[0].clone();
            bridge["id"] = json!("bridge_2");
            bridge["rect"] = json!([0, 6, 2, 2]);
            pieces.push(bridge);
        },
        Cause::PlanInvalid,
        "plan/pieces",
    );
    refused_change(
        "plan_no_bridge",
        FREIGHTER,
        |class| {
            class["plan"]["pieces"]
                .as_array_mut()
                .expect("pieces")
                .remove(0);
            class["plan"]["portes"]
                .as_array_mut()
                .expect("doors")
                .remove(0);
        },
        Cause::PlanInvalid,
        "plan/pieces",
    );
    refused_change(
        "plan_missing_bay",
        FREIGHTER,
        |class| {
            class["plan"]["pieces"]
                .as_array_mut()
                .expect("pieces")
                .remove(17);
            class["plan"]["portes"]
                .as_array_mut()
                .expect("doors")
                .remove(16);
        },
        Cause::PlanInvalid,
        "plan/pieces",
    );
    refused_change(
        "plan_piece_out_of_frame",
        FREIGHTER,
        |class| class["plan"]["pieces"][17]["rect"] = json!([54, 10, 7, 8]),
        Cause::PlanInvalid,
        "plan/pieces/17/rect",
    );
    refused_change(
        "plan_pieces_overlap",
        FREIGHTER,
        |class| class["plan"]["pieces"][1]["rect"] = json!([2, 6, 10, 6]),
        Cause::PlanInvalid,
        "plan/pieces/1/rect",
    );
    refused_change(
        "plan_piece_without_door",
        FREIGHTER,
        |class| {
            class["plan"]["portes"]
                .as_array_mut()
                .expect("doors")
                .remove(2);
        },
        Cause::PlanInvalid,
        "plan/portes",
    );
    refused_change(
        "plan_category_without_room",
        FREIGHTER,
        |class| {
            class["plan"]["pieces"]
                .as_array_mut()
                .expect("pieces")
                .remove(13);
            class["plan"]["portes"]
                .as_array_mut()
                .expect("doors")
                .remove(12);
        },
        Cause::PlanInvalid,
        "plan/pieces",
    );
    refused_change(
        "plan_door_on_absent_piece",
        FREIGHTER,
        |class| class["plan"]["portes"][0]["entre"] = json!(["bridge", "nowhere"]),
        Cause::PlanInvalid,
        "plan/portes/0/entre",
    );
    refused_change(
        "plan_door_twice_the_same_piece",
        FREIGHTER,
        |class| class["plan"]["portes"][0]["entre"] = json!(["bridge", "bridge"]),
        Cause::PlanInvalid,
        "plan/portes/0/entre",
    );
}

/// CP-T14 (sections 3.6 and 3.8): the class fact carries the plan of the sheet, frame
/// included, and no other dimension.
#[test]
fn cp_t14_the_class_fact_carries_the_plan_of_the_sheet() {
    let kernel = load("r1", &repository()).expect("the reference world loads");
    let plan = kernel
        .fact_log()
        .facts()
        .iter()
        .find_map(|fact| match fact.payload() {
            FactPayload::VesselClassDefined {
                vessel_class, plan, ..
            } if vessel_class == "light_freighter" => Some(plan),
            _ => None,
        })
        .expect("the class fact of the freighter");
    let fiche = sheet(&repository(), FREIGHTER);
    let dimensions = &fiche["dimensions_m"];
    assert_eq!(
        plan.hull,
        [
            dimensions["longueur"].as_u64().expect("length"),
            dimensions["largeur"].as_u64().expect("width")
        ]
    );
    let rect = |value: &Value| -> [u64; 4] {
        let array = value.as_array().expect("rect");
        [0, 1, 2, 3].map(|i| array[i].as_u64().expect("coordinate"))
    };
    let mut pieces: Vec<(String, String, [u64; 4], Option<String>)> = fiche["plan"]["pieces"]
        .as_array()
        .expect("pieces")
        .iter()
        .map(|piece| {
            (
                piece["id"].as_str().expect("id").to_string(),
                piece["genre"].as_str().expect("genre").to_string(),
                rect(&piece["rect"]),
                piece["categorie"].as_str().map(str::to_string),
            )
        })
        .collect();
    pieces.sort();
    let found: Vec<(String, String, [u64; 4], Option<String>)> = plan
        .pieces
        .iter()
        .map(|piece| {
            (
                piece.piece.clone(),
                piece.kind.clone(),
                piece.rect,
                piece.category.clone(),
            )
        })
        .collect();
    assert_eq!(found, pieces);
    let mut doors: Vec<([String; 2], [u64; 4])> = fiche["plan"]["portes"]
        .as_array()
        .expect("doors")
        .iter()
        .map(|door| {
            let ends = door["entre"].as_array().expect("between");
            (
                [
                    ends[0].as_str().expect("first").to_string(),
                    ends[1].as_str().expect("second").to_string(),
                ],
                rect(&door["rect"]),
            )
        })
        .collect();
    doors.sort();
    let found: Vec<([String; 2], [u64; 4])> = plan
        .doors
        .iter()
        .map(|door| (door.between.clone(), door.rect))
        .collect();
    assert_eq!(found, doors);
}

/// PE-T01 (`specs/noyau/porte-exterieure.md`, 2.3): an exterior door naming an absent piece, out
/// of the frame, off the edges of its piece, or giving onto another piece is refused.
#[test]
fn pe_t01_an_exterior_door_outside_its_rules_is_refused() {
    let cases = [
        (
            "exit_absent_piece",
            json!({"piece": "nowhere", "rect": [55, 1, 2, 1]}),
            "piece",
        ),
        (
            "exit_out_of_frame",
            json!({"piece": "bay_4", "rect": [55, 18, 2, 1]}),
            "rect",
        ),
        (
            "exit_off_the_edges",
            json!({"piece": "bay_3", "rect": [55, 4, 2, 1]}),
            "rect",
        ),
        (
            "exit_onto_a_piece",
            json!({"piece": "bay_3", "rect": [53, 2, 1, 2]}),
            "rect",
        ),
    ];
    for (name, door, field) in cases {
        refused_change(
            name,
            FREIGHTER,
            |class| class["plan"]["portes_exterieures"] = json!([door]),
            Cause::PlanInvalid,
            &format!("plan/portes_exterieures/0/{field}"),
        );
    }
}

/// PE-T02 (`specs/noyau/porte-exterieure.md`, 2.1 and 2.2): the class fact of the Polo carries
/// the cargo door of its sheet; the fact of a class without one has no such field.
#[test]
fn pe_t02_the_class_fact_carries_the_exterior_doors() {
    let kernel = load("r1", &repository()).expect("the reference world loads");
    let plan_of = |class: &str| {
        kernel
            .fact_log()
            .facts()
            .iter()
            .find_map(|fact| match fact.payload() {
                FactPayload::VesselClassDefined {
                    vessel_class, plan, ..
                } if vessel_class == class => Some(plan.clone()),
                _ => None,
            })
            .expect("the class fact")
    };
    let fiche = sheet(&repository(), "vaisseaux/polo.json");
    let written: Vec<(String, Vec<u64>)> = fiche["plan"]["portes_exterieures"]
        .as_array()
        .expect("exterior doors")
        .iter()
        .map(|door| {
            let rect = door["rect"].as_array().expect("rect");
            (
                door["piece"].as_str().expect("piece").to_string(),
                rect.iter()
                    .map(|v| v.as_u64().expect("coordinate"))
                    .collect(),
            )
        })
        .collect();
    let found: Vec<(String, Vec<u64>)> = plan_of("polo")
        .exterior_doors
        .iter()
        .map(|door| (door.piece.clone(), door.rect.to_vec()))
        .collect();
    assert!(!found.is_empty());
    assert_eq!(found, written);
    let freighter = serde_json::to_value(plan_of("light_freighter")).expect("JSON");
    assert!(freighter.get("exterior_doors").is_none());
}
