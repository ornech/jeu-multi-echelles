//! Tests of the loader: W1-W11 of `specs/noyau/monde-de-reference.md` and the
//! loader-related C7, C9, C10 of `specs/noyau/catalogue-du-monde.md`. The data
//! tests alter `Sources` in memory: no temporary file.

use std::path::Path;

use kernel::{Claim, ClaimParams, ClaimValue, EntityId, FactPayload, Intent, IntentBody, Kernel};
use serde_json::{Value, json};

use crate::{
    Cause, Layout, LoadError, Sources, build_facts, load, load_sources, read_sources, validate,
};

fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

fn sources() -> Sources {
    read_sources(&Layout::under(root())).expect("the reference data is readable")
}

fn world_row<'a>(s: &'a mut Sources, table: &str, id: u64) -> &'a mut Value {
    s.world
        .get_mut(table)
        .unwrap()
        .rows
        .iter_mut()
        .find(|r| r["id"].as_u64() == Some(id))
        .unwrap()
}

fn catalogue_row<'a>(s: &'a mut Sources, table: &str, id: &str) -> &'a mut Value {
    s.catalogue
        .get_mut(table)
        .unwrap()
        .rows
        .iter_mut()
        .find(|r| r["id"].as_str() == Some(id))
        .unwrap()
}

fn refused(s: &Sources) -> LoadError {
    match load_sources("r1", s) {
        Err(e) => e,
        Ok(_) => panic!("the data must be refused"),
    }
}

fn assert_at(e: &LoadError, cause: Cause, file_end: &str, line: usize, column: &str) {
    assert_eq!(e.cause, cause);
    let l = e.location.as_ref().expect("a location");
    assert!(l.file.ends_with(file_end), "file {} vs {file_end}", l.file);
    assert_eq!(l.line, Some(line));
    assert_eq!(l.column.as_deref(), Some(column));
}

fn kinds(facts: &[FactPayload]) -> Vec<&str> {
    facts.iter().map(FactPayload::fact_type).collect()
}

fn creation_types(facts: &[FactPayload]) -> Vec<&str> {
    kinds(facts)
        .into_iter()
        .filter(|k| k.ends_with(".creation.completed") || k.ends_with(".registration.completed"))
        .collect()
}

// W1: the reference world loads, its creation facts in order, state rebuilt.
#[test]
fn w1_the_reference_world_loads_in_order() {
    let facts = build_facts(&sources()).unwrap();
    assert_eq!(
        creation_types(&facts),
        [
            "place.creation.completed",
            "place.creation.completed",
            "place.creation.completed",
            "place.creation.completed",
            "place.creation.completed",
            "place.creation.completed",
            "place.creation.completed",
            "character.creation.completed",
            "character.creation.completed",
            "vessel.registration.completed",
            "vessel.registration.completed",
            "vessel.registration.completed",
            "logbook.creation.completed",
            "robot.creation.completed",
        ]
    );
    let defs: Vec<_> = kinds(&facts)
        .into_iter()
        .take_while(|k| k.ends_with(".defined"))
        .collect();
    assert_eq!(defs[0], "world.creation_reason.defined");
    let k = load("r1", &Layout::under(root())).unwrap();
    let (b1, aube_place, alma, gabriel) = (EntityId(1), EntityId(2), EntityId(3), EntityId(4));
    assert_eq!(k.location_of(alma), Some(aube_place));
    assert_eq!(k.location_of(gabriel), Some(b1));
    assert_eq!(k.moored_at(EntityId(5)), Some(b1));
    assert_eq!(k.logbook_of_vessel(EntityId(5)), Some(EntityId(6)));
    assert_eq!(k.serving_robot(EntityId(5)), Some(EntityId(7)));
}

// W2 / C7: same files, same facts, same log.
#[test]
fn w2_c7_loading_twice_gives_the_same_facts_and_log() {
    let a = build_facts(&sources()).unwrap();
    let b = build_facts(&sources()).unwrap();
    assert_eq!(a, b);
    let k1 = load("r1", &Layout::under(root())).unwrap();
    let k2 = load("r1", &Layout::under(root())).unwrap();
    let ids = |k: &Kernel| {
        k.fact_log()
            .iter()
            .map(|f| (f.id().to_string(), f.tick()))
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&k1), ids(&k2));
}

// W3: a broken foreign key.
#[test]
fn w3_a_broken_foreign_key_is_refused_with_its_location() {
    let mut s = sources();
    world_row(&mut s, "personnage", 3)["se_trouver_personnage"] = json!(999);
    let e = refused(&s);
    assert_at(
        &e,
        Cause::DanglingReference,
        "personnage.json",
        1,
        "se_trouver_personnage",
    );
}

// W4: a mandatory link removed.
#[test]
fn w4_a_missing_mandatory_link_is_refused() {
    let mut s = sources();
    world_row(&mut s, "journal", 6)
        .as_object_mut()
        .unwrap()
        .remove("placer_original");
    let e = refused(&s);
    assert_at(
        &e,
        Cause::MissingMandatoryLink,
        "journal.json",
        1,
        "placer_original",
    );
}

// W5: a vessel citing a place that does not exist.
#[test]
fn w5_a_vessel_citing_a_missing_place_is_refused() {
    let mut s = sources();
    world_row(&mut s, "vaisseau", 5)["constituer_lieu"] = json!(9_999);
    let e = refused(&s);
    assert_at(
        &e,
        Cause::DanglingReference,
        "vaisseau.json",
        1,
        "constituer_lieu",
    );
}

// W6: a place enclosed by a place created after it (ascending ids).
#[test]
fn w6_a_reference_to_a_higher_rank_is_refused() {
    let mut s = sources();
    world_row(&mut s, "lieu", 1)["contenir_lieu"] = json!(2);
    let e = refused(&s);
    assert_at(&e, Cause::HigherRank, "lieu.json", 1, "contenir_lieu");
}

// W7: a reference to a row of another table.
#[test]
fn w7_a_reference_to_the_wrong_table_is_refused() {
    let mut s = sources();
    world_row(&mut s, "personnage", 3)["se_trouver_personnage"] = json!(4);
    let e = refused(&s);
    assert_at(
        &e,
        Cause::WrongTable,
        "personnage.json",
        1,
        "se_trouver_personnage",
    );
}

// W8: an unknown column and a schema violation.
#[test]
fn w8_unknown_column_and_schema_violation_are_refused() {
    let mut s = sources();
    world_row(&mut s, "lieu", 1)["inconnue"] = json!(1);
    assert_at(
        &refused(&s),
        Cause::UnknownColumn,
        "lieu.json",
        1,
        "inconnue",
    );
    let mut s = sources();
    world_row(&mut s, "personnage", 3)["nom"] = json!(12);
    assert_at(
        &refused(&s),
        Cause::SchemaViolation,
        "personnage.json",
        1,
        "nom",
    );
}

// W9: a duplicate identifier across world tables.
#[test]
fn w9_a_duplicate_identifier_is_refused() {
    let mut s = sources();
    world_row(&mut s, "personnage", 4)["id"] = json!(3);
    let e = refused(&s);
    assert_eq!(e.cause, Cause::DuplicateIdentifier);
}

// W10: the kernel does not depend on the loader.
#[test]
fn w10_the_kernel_does_not_depend_on_world() {
    let toml = std::fs::read_to_string(root().join("crates/kernel/Cargo.toml")).unwrap();
    let declared = toml
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .any(|l| l.trim_start().starts_with("world"));
    assert!(!declared, "the kernel must not depend on world");
}

// W11: the table schemas are those generated from the MLD.
#[test]
fn w11_every_data_file_has_its_schema() {
    let s = sources();
    for name in s.catalogue.keys().chain(s.world.keys()) {
        assert!(s.schemas.contains_key(name), "no schema for {name}");
    }
}

// C9: a robot without installed version.
#[test]
fn c9_a_robot_without_version_is_refused() {
    let mut s = sources();
    world_row(&mut s, "robot", 7)
        .as_object_mut()
        .unwrap()
        .remove("installer_version");
    let e = refused(&s);
    assert_at(
        &e,
        Cause::MissingMandatoryLink,
        "robot.json",
        1,
        "installer_version",
    );
}

// C10: an offered sort whose category the class does not have is refused by the kernel
// (specs/noyau/classes-et-prereglages.md, section 3.9).
#[test]
fn c10_a_slot_of_an_absent_category_is_refused() {
    let mut s = sources();
    // A category the class does not have, and a sort of it the class offers: no system cites it.
    s.catalogue
        .get_mut("categorie_de_systeme")
        .unwrap()
        .rows
        .push(json!({"id": "extra", "designation": "system_category.extra"}));
    s.catalogue
        .get_mut("sorte")
        .unwrap()
        .rows
        .push(json!({"id": "extra_sort", "designation": "sort.extra_sort",
                     "appartenir": "extra"}));
    s.catalogue.get_mut("offrir").unwrap().rows.push(json!({
        "classe_de_vaisseau": "light_freighter", "sorte": "extra_sort", "emplacements": 1,
    }));
    let e = refused(&s);
    assert!(matches!(
        e.cause,
        Cause::Genesis(kernel::GenesisError::Definition {
            cause: kernel::DefinitionError::CategoryAbsent,
            ..
        })
    ));
}

// A vessel both moored and in flight, or owned twice, is refused (MCD-7/8).
#[test]
fn a_vessel_without_exactly_one_owner_is_refused() {
    let mut s = sources();
    world_row(&mut s, "vaisseau", 5)["posseder_par_personnage"] = Value::Null;
    let e = refused(&s);
    assert!(matches!(
        e.cause,
        Cause::OwnerNotExactlyOne | Cause::MissingMandatoryLink
    ));
}

// End to end: Alma is in Aube, R1 serves her logbook, her intent is accepted.
#[test]
fn end_to_end_alma_adds_a_logbook_entry() {
    let mut k = load("r1", &Layout::under(root())).unwrap();
    let (alma, aube, logbook, robot) = (EntityId(3), EntityId(5), EntityId(6), EntityId(7));
    assert_eq!(k.location_of(alma), Some(EntityId(2)));
    assert_eq!(k.serving_robot(aube), Some(robot));
    assert_eq!(k.logbook_of_vessel(aube), Some(logbook));
    let params: ClaimParams = [
        ("vessel", ClaimValue::Entity(aube)),
        ("base", ClaimValue::Text("B1".to_string())),
    ]
    .into_iter()
    .map(|(n, v)| (n.to_string(), v))
    .collect();
    let intent = Intent {
        intent_id: "i-1".to_string(),
        character: alma,
        session_character: alma,
        body: IntentBody::LogbookEntryAdd {
            logbook,
            category: "navigation".to_string(),
            claim: Claim {
                claim_type: "vessel.departure.occurred".to_string(),
                params,
            },
        },
    };
    assert!(k.submit_intent(10, &intent).is_ok());
    assert_eq!(k.logbook_entries(logbook).count(), 1);
}

// The catalogue declares `vessel.arrival.occurred` with its two parameters, claimable in
// the navigation category (skeleton demo: Alma claims the departure, then the arrival).
#[test]
fn the_arrival_type_exists_with_its_two_parameters() {
    let s = sources();
    let ty = &s.catalogue["type_affirmable"];
    assert!(ty.rows.iter().any(|r| r["id"] == "vessel.arrival.occurred"));
    let mut params: Vec<(String, String)> = s.catalogue["parametre_affirmable"]
        .rows
        .iter()
        .filter(|r| r["decrire_parametre"] == "vessel.arrival.occurred")
        .map(|r| {
            (
                r["nom"].as_str().unwrap().to_string(),
                r["nature"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    params.sort();
    assert_eq!(
        params,
        vec![
            ("base".to_string(), "text".to_string()),
            ("vessel".to_string(), "entity:vessel".to_string())
        ]
    );
}

// End to end: Alma claims the arrival in her logbook, after the departure.
#[test]
fn end_to_end_alma_claims_the_arrival() {
    let mut k = load("r1", &Layout::under(root())).unwrap();
    let (alma, aube, logbook) = (EntityId(3), EntityId(5), EntityId(6));
    let claim = |ty: &str| Claim {
        claim_type: ty.to_string(),
        params: [
            ("vessel", ClaimValue::Entity(aube)),
            ("base", ClaimValue::Text("B1".to_string())),
        ]
        .into_iter()
        .map(|(n, v)| (n.to_string(), v))
        .collect(),
    };
    for (i, ty) in ["vessel.departure.occurred", "vessel.arrival.occurred"]
        .into_iter()
        .enumerate()
    {
        let intent = Intent {
            intent_id: format!("i-{i}"),
            character: alma,
            session_character: alma,
            body: IntentBody::LogbookEntryAdd {
                logbook,
                category: "navigation".to_string(),
                claim: claim(ty),
            },
        };
        assert!(k.submit_intent(10 + i as u64, &intent).is_ok(), "{ty}");
    }
    assert_eq!(k.logbook_entries(logbook).count(), 2);
}

// A named place carries its proper noun in its creation fact; a vessel's place carries none.
#[test]
fn the_named_place_carries_its_name_and_the_vessel_place_none() {
    let facts = build_facts(&sources()).unwrap();
    let names: Vec<(u64, Option<String>)> = facts
        .iter()
        .filter_map(|f| match f {
            FactPayload::PlaceCreationCompleted { place, name, .. } => {
                Some((place.0, name.clone()))
            }
            _ => None,
        })
        .collect();
    let named = |name: &str| Some(name.to_string());
    assert_eq!(
        names,
        vec![
            (1, named("Relais des Quais")),
            (2, None),
            (42, named("Les Serres d'Utopia")),
            (43, None),
            (80, None),
            (800_000_000_000, named("Comptoir 1")),
            (800_000_000_001, named("Comptoir 42")),
        ]
    );
}

// Alma aboard the Aube reads the name "Aube", taken from the vessel (one source).
#[test]
fn the_view_of_a_vessel_place_names_the_vessel() {
    let k = load("r1", &Layout::under(root())).unwrap();
    let view = k.where_am_i(EntityId(3)).unwrap();
    assert_eq!((view.place, view.name.as_str()), (EntityId(2), "Aube"));
}

// A place constituted by a vessel with a name of its own is refused (one source of the name).
#[test]
fn a_vessel_place_with_its_own_name_is_refused() {
    let mut s = sources();
    world_row(&mut s, "lieu", 2)["nom"] = json!("Autre");
    assert_eq!(refused(&s).cause, Cause::PlaceNamedTwice);
}

// Every place has a name, except the place a vessel constitutes (it takes the vessel's).
#[test]
fn a_place_without_a_name_is_refused_with_its_place_in_the_data() {
    for case in ["absent", "null"] {
        let mut s = sources();
        let row = world_row(&mut s, "lieu", 1);
        if case == "absent" {
            row.as_object_mut().unwrap().remove("nom");
        } else {
            row["nom"] = Value::Null;
        }
        let e = refused(&s);
        // A null name is already a violation of the table schema (`nom` is a string).
        let expected = if case == "absent" {
            Cause::PlaceWithoutName
        } else {
            Cause::SchemaViolation
        };
        assert_eq!(e.cause, expected, "{case}");
        let loc = e.location.unwrap();
        assert!(loc.file.ends_with("lieu.json"), "{case}");
        assert_eq!(
            (loc.line, loc.column.as_deref()),
            (Some(1), Some("nom")),
            "{case}"
        );
    }
}

// The vessel place stays accepted without a name: the reference data loads.
#[test]
fn the_vessel_place_needs_no_name_of_its_own() {
    assert!(load_sources("r1", &sources()).is_ok());
}

// W12: the genesis reason of every creation fact is one the catalogue admits.
#[test]
fn w12_creation_facts_carry_a_reason_admitted_at_genesis() {
    let s = sources();
    let admitted: Vec<String> = s.catalogue["motif_de_creation"]
        .rows
        .iter()
        .filter(|r| r["admis_en_genese"].as_u64() == Some(1))
        .map(|r| r["id"].as_str().unwrap().to_string())
        .collect();
    let facts = build_facts(&s).unwrap();
    let mut seen = 0;
    for f in &facts {
        if let Some(reason) = f.creation_reason() {
            assert!(admitted.iter().any(|a| a == reason), "reason {reason}");
            seen += 1;
        }
    }
    assert!(seen > 0);
}

// W13: with no reason admitted at genesis, the data is refused.
#[test]
fn w13_no_reason_admitted_at_genesis_is_refused() {
    let mut s = sources();
    for r in &mut s.catalogue.get_mut("motif_de_creation").unwrap().rows {
        r["admis_en_genese"] = json!(0);
    }
    assert_eq!(refused(&s).cause, Cause::NoCreationReason);
}

// W14: `fresh_start` is never used at genesis, even when listed first.
#[test]
fn w14_a_reason_not_admitted_is_never_used() {
    let mut s = sources();
    s.catalogue
        .get_mut("motif_de_creation")
        .unwrap()
        .rows
        .reverse();
    let facts = build_facts(&s).unwrap();
    assert!(
        facts
            .iter()
            .filter_map(FactPayload::creation_reason)
            .all(|r| r != "fresh_start")
    );
}

// W15: the column only takes 0 or 1.
#[test]
fn w15_a_bad_value_of_the_genesis_column_is_refused() {
    let mut s = sources();
    catalogue_row(&mut s, "motif_de_creation", "fresh_start")["admis_en_genese"] = json!(2);
    assert!(load_sources("r1", &s).is_err());
}

// W16: the kernel itself refuses a genesis creation fact with a reason not
// admitted (a fact built by hand, bypassing the loader).
#[test]
fn w16_the_kernel_refuses_a_creation_with_fresh_start() {
    let mut facts = build_facts(&sources()).unwrap();
    for f in &mut facts {
        if let FactPayload::CharacterCreationCompleted { reason, .. } = f {
            *reason = "fresh_start".to_string();
        }
    }
    let e = Kernel::from_genesis("r1", facts).err().unwrap();
    assert!(matches!(e, kernel::GenesisError::ReasonNotAdmitted { .. }));
}

// W17 (purity): an invalid datum in the last table (robot): the data is
// refused by validation, nothing reaches the kernel (no `Genesis` cause), and
// no kernel is returned.
#[test]
fn w17_nothing_is_submitted_when_the_data_is_refused() {
    let mut s = sources();
    world_row(&mut s, "robot", 7)["installer_version"] = json!("no_such_version");
    assert!(validate(&s).is_err());
    let e = refused(&s);
    assert!(!matches!(e.cause, Cause::Genesis(_)), "{:?}", e.cause);
}

#[test]
fn the_account_column_becomes_a_control_fact_after_the_characters() {
    let s = sources();
    let facts = build_facts(&s).expect("facts");
    let k = kinds(&facts);
    let control: Vec<usize> = (0..k.len())
        .filter(|i| k[*i] == "character.control.assigned")
        .collect();
    assert_eq!(control.len(), 1, "only Alma carries an account");
    let last_character = k.iter().rposition(|t| *t == "character.creation.completed");
    assert!(control[0] > last_character.expect("characters"));
    let kernel = load("r1", &Layout::under(root())).expect("world");
    assert_eq!(
        kernel.controlled_character("compte-test"),
        Some(EntityId(3))
    );
    assert_eq!(kernel.controlled_character("inconnu"), None);
}

// ---- world time parameters ----

fn time_layout(name: &str, data: &str) -> Layout {
    let dir = std::env::temp_dir().join(format!("world-temps-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("temps.json"), data).unwrap();
    let mut layout = Layout::under(root());
    layout.parameters = dir;
    layout
}

#[test]
fn the_reference_world_gives_real_time_and_a_one_minute_region_tick() {
    let t = crate::read_time(&Layout::under(root())).unwrap();
    assert_eq!((t.k, t.region_tick_ms), (1, 60_000));
}

#[test]
fn another_value_in_the_data_gives_another_time() {
    let layout = time_layout(
        "autre",
        r#"{"k": 48, "duree_tick_region_ms": 1000, "statut": "CHOIX FICTIF", "source": "aucune"}"#,
    );
    let t = crate::read_time(&layout).unwrap();
    assert_eq!((t.k, t.region_tick_ms), (48, 1000));
}

#[test]
fn time_data_outside_the_schema_is_refused_with_its_place() {
    for (name, data, column) in [
        (
            "zero",
            r#"{"k": 0, "duree_tick_region_ms": 1000}"#,
            Some("k"),
        ),
        (
            "float",
            r#"{"k": 24, "duree_tick_region_ms": 1.5}"#,
            Some("duree_tick_region_ms"),
        ),
        ("missing", r#"{"k": 24}"#, None),
        (
            "extra",
            r#"{"k": 24, "duree_tick_region_ms": 1000, "x": 1}"#,
            None,
        ),
    ] {
        let e = crate::read_time(&time_layout(name, data)).unwrap_err();
        assert_eq!(e.cause, Cause::SchemaViolation, "{name}");
        let loc = e.location.unwrap();
        assert!(loc.file.ends_with("temps.json"), "{name}");
        assert_eq!(loc.column.as_deref(), column, "{name}");
    }
}

// A character has a name: the loader refuses one without, and the fact carries it.
#[test]
fn a_character_without_a_name_is_refused_with_its_place_in_the_data() {
    for case in ["absent", "null"] {
        let mut s = sources();
        let row = world_row(&mut s, "personnage", 3);
        if case == "absent" {
            row.as_object_mut().unwrap().remove("nom");
        } else {
            row["nom"] = Value::Null;
        }
        let e = refused(&s);
        let expected = if case == "absent" {
            Cause::CharacterWithoutName
        } else {
            Cause::SchemaViolation
        };
        assert_eq!(e.cause, expected, "{case}");
        let loc = e.location.unwrap();
        assert!(loc.file.ends_with("personnage.json"), "{case}");
        assert_eq!(
            (loc.line, loc.column.as_deref()),
            (Some(1), Some("nom")),
            "{case}"
        );
    }
}

#[test]
fn the_creation_fact_of_a_character_carries_its_name() {
    let facts = build_facts(&sources()).unwrap();
    let names: Vec<&str> = facts
        .iter()
        .filter_map(|f| match f {
            FactPayload::CharacterCreationCompleted { name, .. } => Some(name.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(names, ["Alma", "Gabriel"]);
}

// A value of the world is never anonymous: status and source are required.
#[test]
fn a_sourced_value_without_status_or_source_is_refused() {
    for column in ["statut", "source"] {
        let mut s = sources();
        catalogue_row(&mut s, "valeur_sourcee", "val-rendement-foreuse")
            .as_object_mut()
            .unwrap()
            .remove(column);
        let e = build_facts(&s).unwrap_err();
        assert_eq!(e.cause, Cause::ValueWithoutStatusOrSource, "{column}");
        let loc = e.location.unwrap();
        assert!(loc.file.ends_with("valeur_sourcee.json"), "{column}");
        assert_eq!(loc.column.as_deref(), Some(column));
    }
}

// QC-R1: the quest templates of the catalogue reach the kernel with their parcel and reply or
// their items asked for, the hunt, their rewards, durations and text keys.
#[test]
fn the_quest_templates_become_definition_facts() {
    let facts = build_facts(&sources()).unwrap();
    let templates: Vec<Value> = facts
        .iter()
        .filter(|f| matches!(f, FactPayload::QuestTemplateDefined { .. }))
        .map(|f| serde_json::to_value(f).unwrap())
        .collect();
    assert_eq!(templates.len(), 5);
    let texts = |key: &str, steps: &[&str]| {
        let texts = steps
            .iter()
            .map(|s| (s.to_string(), json!(format!("{key}.{s}"))));
        Value::Object(texts.collect())
    };
    let steps = [
        "offered",
        "accepted",
        "delivered",
        "refused",
        "expired",
        "failed",
        "answered",
    ];
    assert_eq!(
        templates[0],
        json!({
            "template": 1, "parcel_type": 3, "rewards": [4, 5, 6, 8, 11, 12, 13, 14],
            "period_ticks": 60, "max_offers": 3, "validity_ticks": 7200, "delay_ticks": 28_800,
            "texts": texts("quest.personal_parcel", &steps[..6]),
        })
    );
    assert_eq!(templates[1]["parcel_type"], Value::Null);
    assert_eq!(templates[1]["wanted"], json!([8, 11, 14, 16, 17]));
    assert_eq!(templates[1]["sums"], json!([150, 200, 250, 300]));
    assert_eq!(
        templates[1]["texts"],
        texts("quest.requested_item", &steps[..6])
    );
    assert_eq!(templates[2]["reply_type"], 3);
    assert_eq!(
        templates[2]["texts"],
        texts("quest.parcel_and_reply", &steps)
    );
    assert_eq!(templates[3]["hunt"], true);
    assert_eq!(templates[3]["parcel_type"], Value::Null);
    assert_eq!(templates[3]["sums"], json!([500, 600, 700, 800]));
    assert_eq!(
        templates[3]["texts"],
        texts("quest.pirate_hunt", &steps[..6])
    );
    assert_eq!(templates[4]["smuggling"], true);
    assert_eq!(templates[4]["sums"], Value::Null);
    assert_eq!(templates[4]["texts"], texts("quest.smuggling", &steps[..6]));
    Kernel::from_genesis("r1", facts).expect("the kernel admits the templates");
}

// The mine definitions of the catalogue reach the kernel and give a spec.
#[test]
fn the_mine_catalogue_becomes_definition_facts_the_kernel_reads_back() {
    let s = sources();
    let facts = build_facts(&s).unwrap();
    let kinds = kinds(&facts);
    for t in [
        "asteroid.defined",
        "drill.model.defined",
        "mine.model.defined",
        "parts_source.defined",
    ] {
        assert_eq!(kinds.iter().filter(|k| **k == t).count(), 1, "{t}");
    }
    let kernel = Kernel::from_genesis("r1", facts).unwrap();
    let spec = kernel
        .mine_spec("mine-reference", "asteroide-s-reel", "pieces-provisoires")
        .expect("the mine of the catalogue");
    assert_eq!(spec.mtbf_ms(), 8_131_680_000); // 2 258.8 h
    assert_eq!(spec.repair_ms, 7_200_000); // 2 h
    assert_eq!(spec.stock_capacity_g(), 162_000_000);
}

// Guard: the values shared by the kernel test fixture and the real catalogue
// are identical (the kernel cannot depend on this crate, so it keeps a copy).
// Identifiers, designations and the reason differ on purpose and are ignored;
// the drill model of a mine is a reference, not a value.
#[test]
fn the_kernel_fixture_and_the_real_catalogue_agree_on_the_mine_values() {
    const IGNORED: [&str; 7] = [
        "asteroid",
        "drill_model",
        "mine_model",
        "parts_source",
        "designation",
        "reason",
        "fact_type",
    ];
    let fixture: Value = serde_json::from_str(
        &std::fs::read_to_string(root().join("crates/kernel/tests/data/catalogue-test.json"))
            .unwrap(),
    )
    .unwrap();
    let real = build_facts(&sources()).unwrap();
    let values = |payload: &Value| -> Value {
        let mut map = payload.as_object().unwrap().clone();
        for key in IGNORED {
            map.remove(key);
        }
        Value::Object(map)
    };
    for fact_type in [
        "asteroid.defined",
        "drill.model.defined",
        "mine.model.defined",
        "parts_source.defined",
    ] {
        let from_fixture: Vec<Value> = fixture["facts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|f| f["type"] == fact_type)
            .map(|f| values(&f["payload"]))
            .collect();
        let from_catalogue: Vec<Value> = real
            .iter()
            .filter(|p| p.fact_type() == fact_type)
            .map(|p| values(&serde_json::to_value(p).unwrap()))
            .collect();
        assert_eq!(from_fixture.len(), 1, "{fact_type}: one in the fixture");
        assert_eq!(from_fixture, from_catalogue, "{fact_type}");
    }
}

// R4 of `specs/noyau/comptoir-et-terminal-commercial.md`: an offer is posted at a counter; a
// station place that is not a counter is refused at load, with the place of the row.
#[test]
fn r4_an_offer_outside_a_counter_is_refused() {
    let mut s = sources();
    let station = world_row(&mut s, "lieu", 800_000_000_000)["contenir_lieu"].clone();
    world_row(&mut s, "contrat_de_livraison", 900_000_000_000)["comptoir_offre"] = station;
    let e = refused(&s);
    assert_at(
        &e,
        Cause::FactMalformed,
        "contrat_de_livraison.json",
        1,
        "comptoir_offre",
    );
}

#[test]
fn the_inhabitant_names_become_a_definition_fact_beside_quest_templates() {
    let src = sources().with_inhabitant_names(vec!["Ada".into()], vec!["Okafor".into()]);
    let facts = build_facts(&src).unwrap();
    assert!(facts.iter().any(|f| matches!(
        f,
        FactPayload::InhabitantNamesDefined { given_names, family_names }
            if given_names == &["Ada"] && family_names == &["Okafor"]
    )));
}
