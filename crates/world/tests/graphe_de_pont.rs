//! PG-T04 to PG-T07 (`specs/noyau/graphe-de-pont.md`, section 5): the deck graph of a class
//! comes from its client scene by an explicit command, the same way twice; an incoherent
//! scene is refused and writes nothing; the catalogue graph is the one the scene gives; the
//! costs of the Polo are those of the rectangles of its former plan (transitory test).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use kernel::FactPayload;
use serde_json::Value;
use world::graph::{self, Failure, Refusal};
use world::{Layout, build_facts, read_sources};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn polo_scene() -> String {
    fs::read_to_string(root().join("client/interieurs/polo.tscn")).expect("the Polo scene")
}

fn polo_sheet() -> Value {
    let text = fs::read_to_string(root().join("data/catalogue/vaisseaux/polo.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

fn pair(a: &str, b: &str) -> (String, String) {
    if a <= b {
        (a.into(), b.into())
    } else {
        (b.into(), a.into())
    }
}

/// A scene of two rooms and one door, `gap` pixels apart.
fn scene(gap: i64) -> String {
    let second = 96 * 2 + gap;
    format!(
        "[gd_scene format=3]\n\n\
         [ext_resource type=\"Script\" path=\"res://deck/interior_piece.gd\" id=\"1\"]\n\
         [ext_resource type=\"Script\" path=\"res://deck/interior_door.gd\" id=\"2\"]\n\n\
         [node name=\"A\" type=\"Node2D\"]\n\n\
         [node name=\"a\" type=\"Control\" parent=\".\"]\n\
         offset_left = 0.0\noffset_top = 0.0\noffset_right = 192.0\noffset_bottom = 96.0\n\
         script = ExtResource(\"1\")\ngenre = \"corridor\"\n\n\
         [node name=\"b\" type=\"Control\" parent=\".\"]\n\
         offset_left = {second}.0\noffset_top = 0.0\noffset_right = {}.0\noffset_bottom = 96.0\n\
         script = ExtResource(\"1\")\ngenre = \"bridge\"\n\n\
         [node name=\"d\" type=\"Control\" parent=\".\"]\n\
         offset_left = 192.0\noffset_top = 0.0\noffset_right = 288.0\noffset_bottom = 96.0\n\
         script = ExtResource(\"2\")\nbetween = PackedStringArray(\"a\", \"b\")\n",
        second + 192
    )
}

/// PG-T04: two generations from the same scene give the same graph, byte for byte.
#[test]
fn pg_t04_two_generations_are_identical() {
    let first = graph::graph_of(&polo_scene()).unwrap().section();
    let second = graph::graph_of(&polo_scene()).unwrap().section();
    assert_eq!(first, second);
    assert_eq!(first["genere"], graph::HEADER);
}

/// PG-T05: a door between rooms that do not touch is refused, and no file is written.
#[test]
fn pg_t05_a_door_between_rooms_apart_is_refused() {
    assert!(graph::graph_of(&scene(0)).is_ok());
    assert!(matches!(
        graph::graph_of(&scene(96 * 3)),
        Err(Refusal::NotAdjacent { .. })
    ));

    let dir = std::env::temp_dir().join(format!("graphe-t05-{}", std::process::id()));
    fs::create_dir_all(dir.join("client/interieurs")).unwrap();
    fs::create_dir_all(dir.join("data/catalogue/vaisseaux")).unwrap();
    fs::write(dir.join("client/interieurs/x.tscn"), scene(96 * 3)).unwrap();
    let sheet = "{\n  \"designation\": \"X\"\n}\n";
    fs::write(dir.join("data/catalogue/vaisseaux/x.json"), sheet).unwrap();
    assert!(matches!(
        graph::generated_sheets(&dir),
        Err(Failure::Refused { .. })
    ));
    assert_eq!(
        fs::read_to_string(dir.join("data/catalogue/vaisseaux/x.json")).unwrap(),
        sheet
    );
    fs::remove_dir_all(&dir).unwrap();
}

/// PG-T06: the graph of each class sheet is the one its scene gives now.
#[test]
fn pg_t06_the_catalogue_graph_is_the_scene_graph() {
    for (path, expected) in graph::generated_sheets(&root()).expect("the scenes are coherent") {
        let current = fs::read_to_string(&path).unwrap();
        assert_eq!(
            current,
            expected,
            "{}: run `cargo run -p world --bin plans -- . --graphe`",
            path.display()
        );
    }
}

/// PG-T07 (transitory): the door costs of the Polo scene equal those the rectangles of its
/// former plan give.
#[test]
fn pg_t07_polo_costs_equal_the_former_plan() {
    let sources = read_sources(&Layout::under(&root())).unwrap();
    let former: BTreeMap<(String, String), u64> = build_facts(&sources)
        .unwrap()
        .into_iter()
        .find_map(|fact| match fact {
            FactPayload::VesselClassDefined {
                vessel_class, plan, ..
            } if vessel_class == "polo" => Some(plan.doors),
            _ => None,
        })
        .expect("the Polo sheet")
        .into_iter()
        .map(|door| (pair(&door.between[0], &door.between[1]), door.cost_mm))
        .collect();
    let sheet = polo_sheet();
    let from_scene: BTreeMap<(String, String), u64> = sheet["graphe"]["portes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|door| {
            (
                pair(
                    door["entre"][0].as_str().unwrap(),
                    door["entre"][1].as_str().unwrap(),
                ),
                door["cout_mm"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(from_scene, former);
}
