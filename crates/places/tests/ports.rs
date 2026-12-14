//! Acceptance tests of `specs/noyau/plans-des-lieux.md`. No function or module name is written
//! here: they are read from the recipe and the sheets of the repository.

use places::{Module, Port, Recipe, assemble, page, stale_sheets, write_page, write_sheets};
use serde_json::{Value, json};
use starting_world::Sources;
use starting_world::settlements::{Settlement, settlements};
use std::fs;
use std::path::{Path, PathBuf};

fn repository(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

fn bases() -> Vec<Settlement> {
    let sources = Sources::read(
        &repository("data/monde-depart"),
        &repository("data/catalogue"),
    )
    .unwrap();
    let mut all = settlements(&sources).unwrap();
    all.retain(|base| base.on_ground);
    all
}

fn modules() -> Vec<Module> {
    places::read_sheets(&repository("data/lieux/modules")).unwrap()
}

fn recipe_file() -> Value {
    serde_json::from_str(&fs::read_to_string(repository("data/lieux/port.json")).unwrap()).unwrap()
}

fn recipe(file: &Value, modules: &[Module]) -> Recipe {
    Recipe::parse(&file.to_string(), modules).unwrap()
}

fn base(id: &str, docks: i64, population: i64) -> Settlement {
    Settlement {
        id: id.to_string(),
        name: id.to_string(),
        population,
        docks: Some(docks),
        on_ground: true,
    }
}

fn count(port: &Port, function: &Value) -> usize {
    let function = function.as_str().unwrap();
    port.modules
        .iter()
        .filter(|m| m.function == function)
        .count()
}

/// A fresh directory for one test.
fn scratch(name: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!("places-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    directory
}

/// Copies of the scenes and sheets of the repository.
fn copies(name: &str) -> (PathBuf, PathBuf) {
    let root = scratch(name);
    let (scenes, sheets) = (root.join("scenes"), root.join("sheets"));
    for (from, to, extension) in [
        ("client/lieux", &scenes, "tscn"),
        ("data/lieux/modules", &sheets, "json"),
    ] {
        fs::create_dir_all(to).unwrap();
        for entry in fs::read_dir(repository(from)).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|e| e == extension) {
                fs::copy(&path, to.join(path.file_name().unwrap())).unwrap();
            }
        }
    }
    (scenes, sheets)
}

/// LX-T01: same data and root, same page.
#[test]
fn the_page_is_a_function_of_data_and_root() {
    let (bases, modules) = (bases(), modules());
    let recipe = recipe(&recipe_file(), &modules);
    let first = page(&bases, &recipe, &modules, 7).unwrap();
    assert_eq!(first, page(&bases, &recipe, &modules, 7).unwrap());
    assert_ne!(first, page(&bases, &recipe, &modules, 8).unwrap());
}

/// LX-T02: removing an establishment leaves the other plans as they were.
#[test]
fn another_establishment_does_not_change_a_plan() {
    let modules = modules();
    let recipe = recipe(&recipe_file(), &modules);
    let all = [
        base("first", 6, 5_000),
        base("second", 12, 25_000),
        base("third", 6, 900),
    ];
    let plans = |bases: &[Settlement]| -> Vec<Port> {
        bases
            .iter()
            .map(|b| assemble(b, &recipe, &modules, 3).unwrap())
            .collect()
    };
    let full = plans(&all);
    let kept = [all[0].clone(), all[2].clone()];
    assert_eq!(plans(&kept), [full[0].clone(), full[2].clone()]);
}

/// LX-T03: every base under a hundred roots passes the validators.
#[test]
fn every_base_has_one_pad_per_dock_and_no_overlap() {
    let (bases, modules, file) = (bases(), modules(), recipe_file());
    let recipe = recipe(&file, &modules);
    let pad = file["poste"].as_array().unwrap().last().unwrap();
    assert!(!bases.is_empty());
    for root in 0..100 {
        for base in &bases {
            let port = assemble(base, &recipe, &modules, root)
                .unwrap_or_else(|e| panic!("root {root}: {e:?}"));
            assert_eq!(count(&port, pad) as i64, base.docks.unwrap());
            for (i, one) in port.modules.iter().enumerate() {
                for other in &port.modules[..i] {
                    assert!(!one.rect.overlaps(&other.rect), "root {root}, {}", base.id);
                }
            }
            let mut reached = vec![false; port.modules.len()];
            let mut next = vec![0];
            while let Some(at) = next.pop() {
                if !std::mem::replace(&mut reached[at], true) {
                    next.extend(port.modules[at].joints.iter().filter_map(|(_, peer)| *peer));
                }
            }
            assert!(reached.into_iter().all(|r| r), "root {root}, {}", base.id);
        }
    }
}

/// LX-T04: what the recipe gives a base of 12 docks and 25 000 inhabitants.
#[test]
fn a_large_base_gets_what_the_recipe_says() {
    let (modules, file) = (modules(), recipe_file());
    let recipe = recipe(&file, &modules);
    let port = assemble(&base("large", 12, 25_000), &recipe, &modules, 1).unwrap();
    for function in file["poste"].as_array().unwrap() {
        assert_eq!(count(&port, function), 12);
    }
    assert_eq!(count(&port, &file["centre"]), 1);
    for function in file["par_port"].as_array().unwrap() {
        assert_eq!(count(&port, function), 1);
    }
    for function in file["par_aile"].as_array().unwrap() {
        assert_eq!(count(&port, function), 2);
    }
    assert_eq!(count(&port, &file["par_habitants"][0]["fonction"]), 3);
}

/// LX-T05: a recipe that cannot be met names the base and gives no page.
#[test]
fn an_impossible_recipe_is_refused_with_the_base() {
    let (modules, mut file) = (modules(), recipe_file());
    let one = file["par_port"][0].clone();
    file["par_port"] = json!(vec![one; 20]);
    let recipe = recipe(&file, &modules);
    let refused = page(&[base("cramped", 6, 100)], &recipe, &modules, 1).unwrap_err();
    assert_eq!(
        (refused.reason, refused.detail.as_str()),
        ("places.no_port", "cramped")
    );
}

/// A function of the recipe without module is named at load.
#[test]
fn a_missing_module_is_named() {
    let (mut modules, file) = (modules(), recipe_file());
    let wanted = file["centre"].as_str().unwrap();
    modules.retain(|m| m.function != wanted);
    let refused = Recipe::parse(&file.to_string(), &modules).unwrap_err();
    assert_eq!(
        (refused.reason, refused.detail.as_str()),
        ("places.no_module", wanted)
    );
}

/// LX-T06: renaming a module and its function is a change of data only.
#[test]
fn a_renamed_module_needs_no_change_of_code() {
    let (scenes, sheets) = copies("rename");
    let mut file = recipe_file();
    let old = file["centre"].as_str().unwrap().to_string();
    let module = modules().into_iter().find(|m| m.function == old).unwrap();
    let text = fs::read_to_string(scenes.join(format!("{}.tscn", module.name))).unwrap();
    let text = text.replace(
        &format!("module_function = \"{old}\""),
        "module_function = \"renamed\"",
    );
    fs::remove_file(scenes.join(format!("{}.tscn", module.name))).unwrap();
    fs::remove_file(sheets.join(format!("{}.json", module.name))).unwrap();
    fs::write(scenes.join("renamed.tscn"), text).unwrap();
    write_sheets(&scenes, &sheets).unwrap();
    file["centre"] = json!("renamed");
    let modules = places::read_sheets(&sheets).unwrap();
    let recipe = recipe(&file, &modules);
    let port = assemble(&base("any", 6, 100), &recipe, &modules, 1).unwrap();
    assert_eq!(count(&port, &file["centre"]), 1);
}

/// LX-T07: the committed sheets are those of the scenes; a changed scene is seen.
#[test]
fn a_sheet_that_does_not_match_its_scene_fails() {
    let stale = stale_sheets(
        &repository("client/lieux"),
        &repository("data/lieux/modules"),
    );
    assert_eq!(
        stale.unwrap(),
        Vec::<String>::new(),
        "run: cargo run -p places -- sheets"
    );
    let (scenes, sheets) = copies("stale");
    let changed = modules().remove(0).name;
    let path = scenes.join(format!("{changed}.tscn"));
    let text = fs::read_to_string(&path).unwrap() + "\n";
    fs::write(&path, text).unwrap();
    assert_eq!(stale_sheets(&scenes, &sheets).unwrap(), vec![changed]);
}

/// LX-I6: a file the tool did not write is left alone.
#[test]
fn a_foreign_file_is_not_overwritten() {
    let directory = scratch("output");
    let target = directory.join("page.html");
    fs::write(&target, "kept").unwrap();
    let refused = write_page(&target, "<!-- places:page -->\n").unwrap_err();
    assert_eq!(refused.reason, "places.output_not_ours");
    assert_eq!(fs::read_to_string(&target).unwrap(), "kept");

    let modules = modules();
    let recipe = recipe(&recipe_file(), &modules);
    let own = directory.join("ports.html");
    let written = page(&bases(), &recipe, &modules, 1).unwrap();
    write_page(&own, &written).unwrap();
    write_page(&own, &written).unwrap();
}

/// A scene off the metre grid, or with a piece no inner door reaches, is refused.
#[test]
fn a_broken_scene_is_refused() {
    let (scenes, _) = copies("broken");
    let name = modules().remove(0).name;
    let text = fs::read_to_string(scenes.join(format!("{name}.tscn"))).unwrap();
    let off = text.replacen("offset_right = ", "offset_right = 1", 1);
    assert_eq!(
        places::read_scene(&name, &off).unwrap_err().reason,
        "places.off_grid"
    );
    let piece = text
        .split("\n\n")
        .find(|block| block.contains("genre = "))
        .unwrap()
        .replacen("name=\"", "name=\"other_", 1);
    let apart = format!("{text}\n{piece}\n");
    assert_eq!(
        places::read_scene(&name, &apart).unwrap_err().reason,
        "places.piece_unreachable"
    );
}
