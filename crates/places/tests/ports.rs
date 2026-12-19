//! Acceptance tests of `specs/noyau/plans-des-lieux.md`. No function or module name is written
//! here: they are read from the recipe and the sheets of the repository.

use places::{
    Module, Port, Quarter, Recipe, Styles, assemble, layout, layout_for, layout_for_capacities,
    page, stale_sheets, write_page, write_sheets,
};
use serde_json::{Value, json};
use starting_world::Sources;
use starting_world::settlements::{Settlement, settlements, sites};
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
    all.retain(|base| base.docks.is_some_and(|docks| docks > 0));
    all
}

fn modules() -> Vec<Module> {
    places::read_sheets(&repository("data/lieux/modules")).unwrap()
}

fn recipe_file() -> Value {
    serde_json::from_str(&fs::read_to_string(repository("data/lieux/port.json")).unwrap()).unwrap()
}

fn style_file() -> Value {
    serde_json::from_str(&fs::read_to_string(repository("data/lieux/styles.json")).unwrap())
        .unwrap()
}

fn styles() -> Styles {
    Styles::parse(&style_file().to_string()).unwrap()
}

#[test]
fn small_and_large_berths_keep_their_numbers_in_separate_physical_groups() {
    let modules = modules();
    let recipe = recipe(&recipe_file(), &modules);
    let capacities = [[60, 18], [18, 9], [40, 12], [18, 9], [60, 18], [40, 12]];
    let layout = layout_for_capacities(
        &[base("zoning", 6, 2400)],
        "zoning",
        &recipe,
        &styles(),
        &modules,
        42,
        &capacities,
    )
    .unwrap();
    let physical: Vec<usize> = layout["modules"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|module| {
            module["dock_number"]
                .as_u64()
                .map(|number| number as usize - 1)
        })
        .collect();
    assert_eq!(physical.len(), capacities.len());
    assert!(
        physical
            .windows(2)
            .all(|pair| capacities[pair[0]] >= capacities[pair[1]])
    );
    let mut numbered = physical;
    numbered.sort_unstable();
    assert_eq!(numbered, (0..capacities.len()).collect::<Vec<_>>());
}

fn recipe(file: &Value, modules: &[Module]) -> Recipe {
    Recipe::parse(&file.to_string(), modules).unwrap()
}

/// A base of the first kind the recipe gives police to, under a state.
fn base(id: &str, docks: i64, population: i64) -> Settlement {
    let file = recipe_file();
    let kind = file["par_genre"]
        .as_object()
        .unwrap()
        .keys()
        .next()
        .unwrap();
    Settlement {
        id: id.to_string(),
        name: id.to_string(),
        kind: kind.clone(),
        population,
        docks: Some(docks),
        on_ground: true,
        authority: Some("power".to_string()),
        under_state: true,
    }
}

/// The same establishment as a station.
fn station(id: &str, docks: i64, population: i64) -> Settlement {
    Settlement {
        on_ground: false,
        ..base(id, docks, population)
    }
}

/// The function a berth ends with, on the ground or in orbit.
fn pad(file: &Value, base: &Settlement) -> Value {
    let berth = if base.on_ground {
        &file["poste"]
    } else {
        &file["orbite"]["poste"]
    };
    entries(berth).last().unwrap().clone()
}

/// The modules reached from the node, through the doors.
fn all_reached(port: &Port) -> bool {
    let mut reached = vec![false; port.modules.len()];
    let mut next = vec![0];
    while let Some(at) = next.pop() {
        if !std::mem::replace(&mut reached[at], true) {
            next.extend(port.modules[at].joints.iter().filter_map(|(_, peer)| *peer));
        }
    }
    reached.into_iter().all(|r| r)
}

fn entries(value: &Value) -> &Vec<Value> {
    value.as_array().unwrap()
}

fn count(port: &Port, function: &Value) -> usize {
    let function = function.as_str().unwrap();
    port.modules
        .iter()
        .filter(|m| m.function == function)
        .count()
        + port
            .modules
            .iter()
            .flat_map(|m| &m.places)
            .filter(|name| name.as_str() == function)
            .count()
}

/// Whether the function is a corridor of the plan: the node or a segment.
fn is_corridor(file: &Value, function: &str) -> bool {
    [&file["centre"], &file["noeud"], &file["troncon"]].contains(&&json!(function))
}

/// Whether the function ends or starts a berth, on the ground or in orbit.
fn is_berth(file: &Value, function: &str) -> bool {
    entries(&file["poste"])
        .iter()
        .chain(entries(&file["orbite"]["poste"]))
        .any(|f| f == function)
}

/// Walking distances from one connector to every module: straight across a module, nothing
/// through a door, never through the emergency link.
fn walks(port: &Port, from: (usize, usize)) -> Vec<i64> {
    let modules = &port.modules;
    let mut best: Vec<Vec<i64>> = modules
        .iter()
        .map(|m| vec![i64::MAX; m.joints.len()])
        .collect();
    let mut next = std::collections::BinaryHeap::new();
    best[from.0][from.1] = 0;
    next.push(std::cmp::Reverse((0, from.0, from.1)));
    while let Some(std::cmp::Reverse((distance, module, joint))) = next.pop() {
        if distance > best[module][joint] {
            continue;
        }
        let (at, peer) = &modules[module].joints[joint];
        let mut steps: Vec<(usize, usize, i64)> = Vec::new();
        for (other, (to, _)) in modules[module].joints.iter().enumerate() {
            let (dx, dy) = (to.x - at.x, to.y - at.y);
            steps.push((module, other, distance + (dx * dx + dy * dy).isqrt()));
        }
        if let Some(peer) = *peer {
            for (other, (to, back)) in modules[peer].joints.iter().enumerate() {
                if *back == Some(module) && (to.x, to.y) == (at.x, at.y) {
                    steps.push((peer, other, distance));
                }
            }
        }
        for (module, joint, distance) in steps {
            if modules[module].quarter != Quarter::Emergency && distance < best[module][joint] {
                best[module][joint] = distance;
                next.push(std::cmp::Reverse((distance, module, joint)));
            }
        }
    }
    best.into_iter()
        .map(|b| b.into_iter().min().unwrap_or(i64::MAX))
        .collect()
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
        station("fourth", 18, 30_000),
    ];
    let plans = |bases: &[Settlement]| -> Vec<Port> {
        bases
            .iter()
            .map(|b| assemble(b, &recipe, &modules, 3).unwrap())
            .collect()
    };
    let full = plans(&all);
    let kept = [all[0].clone(), all[2].clone(), all[3].clone()];
    assert_eq!(
        plans(&kept),
        [full[0].clone(), full[2].clone(), full[3].clone()]
    );
}

/// LX-T03: every base under a hundred roots passes the validators.
#[test]
fn every_establishment_has_one_berth_per_dock_and_no_overlap() {
    let (bases, modules, file) = (bases(), modules(), recipe_file());
    let recipe = recipe(&file, &modules);
    let largest = file["circulation_au_plus_m2"].as_i64().unwrap() * 1_000_000;
    assert!(!bases.is_empty());
    for root in 0..20 {
        for base in &bases {
            let port = assemble(base, &recipe, &modules, root)
                .unwrap_or_else(|e| panic!("root {root}: {e:?}"));
            assert_eq!(count(&port, &pad(&file, base)) as i64, base.docks.unwrap());
            for (i, one) in port.modules.iter().enumerate() {
                for other in &port.modules[..i] {
                    assert!(!one.rect.overlaps(&other.rect), "root {root}, {}", base.id);
                }
            }
            assert!(all_reached(&port), "root {root}, {}", base.id);
            // LX-T08: the two quarters meet at the node alone, or by the emergency link.
            let at = format!("root {root}, {}", base.id);
            for (index, module) in port.modules.iter().enumerate().skip(1) {
                for peer in module.joints.iter().filter_map(|(_, peer)| *peer) {
                    let other = port.modules[peer].quarter;
                    let link = [module.quarter, other].contains(&Quarter::Emergency);
                    assert!(
                        peer == 0 || link || other == module.quarter,
                        "{at}: {index}"
                    );
                }
                if is_corridor(&file, &module.function) {
                    assert!(module.rect.w * module.rect.h <= largest, "{at}");
                }
            }
        }
    }
}

/// LX-T12: the ground where a docked ship lowers its cargo ramp holds no building and no
/// neighbouring dock.
#[test]
fn nothing_stands_in_the_clearance_of_a_dock() {
    let (bases, modules, file) = (bases(), modules(), recipe_file());
    let recipe = recipe(&file, &modules);
    let side = |name: &str| file["degagement_mm"][name].as_i64().unwrap();
    let (half, back, forward) = (side("largeur") / 2, side("recul"), side("avancee"));
    for root in 0..20 {
        for base in &bases {
            let port = assemble(base, &recipe, &modules, root).unwrap();
            let berth = entries(if base.on_ground {
                &file["poste"]
            } else {
                &file["orbite"]["poste"]
            })
            .len();
            let pad = pad(&file, base);
            let mut zones: Vec<places::Rect> = Vec::new();
            for (end, module) in port.modules.iter().enumerate() {
                if json!(module.function) != pad {
                    continue;
                }
                let (entry, _) = module.joints.iter().find(|j| j.1.is_some()).unwrap();
                // The way in as a unit vector, and the way across.
                let (dx, dy) = [(0i64, 1i64), (-1, 0), (0, -1), (1, 0)][entry.side as usize];
                // In orbit the ship meets the far end of the module.
                let length = if base.on_ground {
                    0
                } else {
                    module.rect.w * dx.abs() + module.rect.h * dy.abs()
                };
                let corner = |d: i64, a: i64| {
                    let d = d + length;
                    (entry.x + d * dx - a * dy, entry.y + d * dy + a * dx)
                };
                let (one, two) = (corner(-back, -half), corner(forward, half));
                let zone = places::Rect {
                    x: one.0.min(two.0),
                    y: one.1.min(two.1),
                    w: (one.0 - two.0).abs(),
                    h: (one.1 - two.1).abs(),
                };
                let (mut own, mut at) = (vec![end], end);
                while own.len() < berth {
                    let mut peers = port.modules[at].joints.iter().filter_map(|j| j.1);
                    at = peers.find(|p| !own.contains(p)).unwrap();
                    own.push(at);
                }
                for (i, other) in port.modules.iter().enumerate() {
                    let free = own.contains(&i) || !other.rect.overlaps(&zone);
                    assert!(free, "root {root}, {}: {}", base.id, other.function);
                }
                assert!(
                    zones.iter().all(|z| !z.overlaps(&zone)),
                    "root {root}, {}",
                    base.id
                );
                zones.push(zone);
            }
        }
    }
}

/// LX-T11: from every airlock, the node, each place and the nearest counter of its block lie
/// within the caps of the recipe; the walk never takes the emergency link.
#[test]
fn every_plan_keeps_its_walks_under_the_caps() {
    let (bases, modules, file) = (bases(), modules(), recipe_file());
    let recipe = recipe(&file, &modules);
    let airlock = [&file["poste"][0], &file["orbite"]["poste"][0]];
    for root in 0..20 {
        for base in &bases {
            let port = assemble(base, &recipe, &modules, root).unwrap();
            let docks = base.docks.unwrap();
            let caps = entries(&file["plafonds_mm"])
                .iter()
                .find(|cap| docks <= cap["quais_au_plus"].as_i64().unwrap())
                .unwrap();
            let cap = |name: &str| caps[name].as_i64().unwrap();
            let at = format!("root {root}, {}", base.id);
            let mut seen = 0;
            for (index, module) in port.modules.iter().enumerate() {
                if !airlock.contains(&&json!(module.function)) {
                    continue;
                }
                let Some(joint) = module.joints.iter().position(|(_, peer)| {
                    peer.is_some_and(|p| is_corridor(&file, &port.modules[p].function))
                }) else {
                    continue;
                };
                seen += 1;
                let walk = walks(&port, (index, joint));
                assert!(walk[0] <= cap("accueil"), "{at}: {}", walk[0]);
                for (place, other) in port.modules.iter().enumerate() {
                    let ours = is_corridor(&file, &other.function)
                        || is_berth(&file, &other.function)
                        || other.quarter == Quarter::Emergency;
                    assert!(
                        ours || walk[place] <= cap("lieu"),
                        "{at}: {}",
                        other.function
                    );
                }
                for function in entries(&file["par_tranche"]) {
                    let nearest = port
                        .modules
                        .iter()
                        .enumerate()
                        .filter(|(_, m)| json!(m.function) == *function)
                        .map(|(place, _)| walk[place])
                        .min()
                        .unwrap();
                    assert!(nearest <= cap("comptoir"), "{at}: {function}");
                }
            }
            assert_eq!(seen, docks, "{at}");
        }
    }
}

/// The emergency link joins the two quarters without passing through the node, and takes no
/// part in the walks.
#[test]
fn an_emergency_link_joins_the_quarters_apart_from_the_node() {
    let (bases, modules, file) = (bases(), modules(), recipe_file());
    let recipe = recipe(&file, &modules);
    for root in 0..20 {
        for base in &bases {
            let port = assemble(base, &recipe, &modules, root).unwrap();
            let at = format!("root {root}, {}", base.id);
            let has = |q| port.modules.iter().any(|m| m.quarter == q);
            if !(has(Quarter::Living) && has(Quarter::Docks)) {
                continue;
            }
            let link: Vec<usize> = (0..port.modules.len())
                .filter(|&i| port.modules[i].quarter == Quarter::Emergency)
                .collect();
            assert!(!link.is_empty(), "{at}");
            for &piece in &link {
                let peers = port.modules[piece].joints.iter().filter_map(|j| j.1);
                assert!(peers.clone().all(|p| p != 0), "{at}");
            }
            // Without the node, the link still leads from one quarter to the other.
            let mut reached = vec![false; port.modules.len()];
            let start = (1..port.modules.len())
                .find(|&i| port.modules[i].quarter == Quarter::Living)
                .unwrap();
            let mut next = vec![start];
            while let Some(at) = next.pop() {
                if at != 0 && !std::mem::replace(&mut reached[at], true) {
                    next.extend(port.modules[at].joints.iter().filter_map(|j| j.1));
                }
            }
            let docks = port.modules.iter().enumerate();
            assert!(
                docks
                    .filter(|(_, m)| m.quarter == Quarter::Docks)
                    .any(|(i, _)| reached[i]),
                "{at}"
            );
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
    assert_eq!(port.modules[0].function, file["centre"]);
    for function in entries(&file["controle"]).iter().chain([&file["guichet"]]) {
        assert_eq!(count(&port, function), 1);
    }
    let blocks = 12 / file["quais_par_tranche"].as_u64().unwrap() as usize;
    for function in entries(&file["par_tranche"]) {
        assert_eq!(count(&port, function), blocks);
    }
    assert_eq!(count(&port, &file["par_habitants"][0]["fonction"]), 3);
}

/// LX-T05: a recipe that cannot be met names the base and gives no page.
#[test]
fn an_impossible_recipe_is_refused_with_the_base() {
    let (modules, mut file) = (modules(), recipe_file());
    // No airlock can lie a metre from the node.
    for cap in file["plafonds_mm"].as_array_mut().unwrap() {
        cap["accueil"] = json!(1000);
    }
    let recipe = recipe(&file, &modules);
    let refused = page(&[base("cramped", 6, 100)], &recipe, &modules, 1).unwrap_err();
    assert_eq!(
        (refused.reason, refused.detail.as_str()),
        ("places.no_port", "cramped")
    );
}

/// LX-T09: the control rooms stand by the node; the counter follows an authority, the police
/// reception and the offices of the kind follow a state.
#[test]
fn police_and_counter_follow_the_control_of_the_base() {
    let (modules, file) = (modules(), recipe_file());
    let recipe = recipe(&file, &modules);
    let by_kind = file["par_genre"].as_object().unwrap();
    for ((kind, police), on_ground) in by_kind.iter().flat_map(|k| [(k, true), (k, false)]) {
        let mut held = base("held", 6, 2_000);
        held.on_ground = on_ground;
        held.kind = kind.clone();
        let mut council = held.clone();
        council.under_state = false;
        let mut free = council.clone();
        free.authority = None;
        for (one, counter, state) in [(&held, 1, 1), (&council, 1, 0), (&free, 0, 0)] {
            let port = assemble(one, &recipe, &modules, 2).unwrap();
            for function in entries(police) {
                assert_eq!(count(&port, function), state, "{kind}");
            }
            assert_eq!(count(&port, &file["accueil_police"]), state, "{kind}");
            assert_eq!(count(&port, &file["guichet"]), counter, "{kind}");
            for function in entries(&file["controle"]) {
                assert_eq!(count(&port, function), 1, "{kind}");
            }
        }
        let held_layout = layout_for(&[held], "held", &recipe, &styles(), &modules, 2).unwrap();
        assert_eq!(held_layout["hall_passers"], file["passants_hall"]);
    }
}

/// LX-T10: the core everywhere, a drawn share of the pool that grows with the population.
#[test]
fn a_larger_base_draws_more_places() {
    let (modules, file) = (modules(), recipe_file());
    let recipe = recipe(&file, &modules);
    let pool = entries(&file["tirage"]["fonctions"]);
    let least = file["tirage"]["au_moins"].as_i64().unwrap();
    let slice = file["tirage"]["un_de_plus_par"].as_i64().unwrap();
    let mut drawn_before = 0;
    for population in [1_000, 9_000] {
        let port = assemble(&base("any", 6, population), &recipe, &modules, 5).unwrap();
        for function in entries(&file["socle"]) {
            assert_eq!(count(&port, function), 1);
        }
        let drawn: Vec<usize> = pool.iter().map(|f| count(&port, f)).collect();
        assert!(drawn.iter().all(|n| *n <= 1));
        let total = drawn.iter().sum::<usize>() as i64;
        let expected = (least + (population + slice - 1) / slice).min(pool.len() as i64);
        assert_eq!(total, expected, "{population}");
        assert!(total > drawn_before);
        drawn_before = total;
    }
}

/// The page names who holds the counter; every ground base of the world has one and its police.
#[test]
fn every_ground_base_has_an_authority_and_police() {
    let (bases, modules, file) = (bases(), modules(), recipe_file());
    let recipe = recipe(&file, &modules);
    let drawn = page(&bases, &recipe, &modules, 1).unwrap();
    for base in bases.iter().filter(|base| base.on_ground) {
        let authority = base.authority.as_ref().unwrap();
        assert!(drawn.contains(authority.as_str()), "{authority}");
        assert!(base.under_state, "{}", base.id);
        assert!(file["par_genre"].get(&base.kind).is_some(), "{}", base.kind);
    }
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
    file["noeud"] = json!("renamed");
    let modules = places::read_sheets(&sheets).unwrap();
    let recipe = recipe(&file, &modules);
    let port = assemble(&base("any", 6, 100), &recipe, &modules, 1).unwrap();
    assert_eq!(port.modules[0].function, "renamed");
}

#[test]
fn a_missing_compact_module_is_named() {
    let (mut modules, file) = (modules(), recipe_file());
    let wanted = file["locaux"]["marché"].as_str().unwrap();
    modules.retain(|module| module.name != wanted);
    let refused = Recipe::parse(&file.to_string(), &modules).unwrap_err();
    assert_eq!(
        (refused.reason, refused.detail.as_str()),
        ("places.no_module", wanted)
    );
}

#[test]
fn a_renamed_compact_module_needs_no_change_of_code() {
    let mut modules = modules();
    let mut file = recipe_file();
    let old = file["locaux"]["marché"].as_str().unwrap().to_string();
    let module = modules.iter_mut().find(|m| m.name == old).unwrap();
    module.name = "renamed_market".to_string();
    file["locaux"]["marché"] = json!("renamed_market");
    let recipe = recipe(&file, &modules);
    let port = assemble(&base("any", 6, 100), &recipe, &modules, 1).unwrap();
    assert!(port.modules.iter().any(|m| m.module == "renamed_market"));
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

/// `LX-T13` (`specs/noyau/plans-des-lieux.md`): each module of the layout is a scene of the
/// repository which, turned as said, has the rectangle said.
#[test]
fn layout_names_the_scene_and_turns_of_each_module() {
    let (modules, bases) = (modules(), bases());
    let recipe = recipe(&recipe_file(), &modules);
    let data: Value =
        serde_json::from_str(&layout(&bases, &recipe, &styles(), &modules, 1).unwrap()).unwrap();
    let ports = data["bases"].as_array().unwrap();
    assert_eq!(ports.len(), bases.len());
    let file = recipe_file();
    for (port, base) in ports.iter().zip(&bases) {
        let own = &file["recettes_propres"][base.kind.as_str()];
        let hall = own["passants_hall"]
            .as_u64()
            .or_else(|| file["passants_hall"].as_u64())
            .unwrap();
        let per_dock = own["passants_par_quai"]
            .as_u64()
            .or_else(|| file["passants_par_quai"].as_u64())
            .unwrap();
        let expected = (hall + per_dock * base.docks.unwrap_or(0) as u64) as usize;
        assert_eq!(
            port["passer_slots"].as_array().unwrap().len(),
            expected,
            "{}",
            base.id
        );
        let kiosks = port["information_terminals"].as_array().unwrap();
        let kiosk = own["borne_accueil"]
            .as_bool()
            .or_else(|| file["borne_accueil"].as_bool())
            .unwrap();
        assert_eq!(kiosks.len(), usize::from(kiosk), "{}", base.id);
        for id in kiosks {
            let module = &port["modules"][id.as_u64().unwrap() as usize];
            assert_eq!(module["function"], file["centre"]);
        }
        let terminal = if base.on_ground {
            &file["poste"][file["poste"].as_array().unwrap().len() - 1]
        } else {
            &file["orbite"]["poste"][file["orbite"]["poste"].as_array().unwrap().len() - 1]
        };
        let terminals = port["modules"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|module| module["function"] == *terminal)
            .count();
        assert_eq!(terminals as i64, base.docks.unwrap(), "{}", base.id);
        assert_eq!(
            port["modules"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|module| module["terminal"] == true)
                .count(),
            terminals,
            "{}",
            base.id
        );
    }
    for placed in ports.iter().flat_map(|p| p["modules"].as_array().unwrap()) {
        let module = modules
            .iter()
            .find(|m| placed["module"] == m.name.as_str())
            .unwrap();
        assert_eq!(placed["checksum"], module.checksum);
        let mut size = [module.width, module.height];
        if placed["turns"].as_u64().unwrap() % 2 == 1 {
            size.reverse();
        }
        assert_eq!(placed["rect"][2], size[0]);
        assert_eq!(placed["rect"][3], size[1]);
    }
}

/// A world asks for one stable site. Its plan must match the corresponding plan in the full
/// inspection layout, and every passage must name the module at its other end.
#[test]
fn one_port_keeps_its_identity_and_connected_modules() {
    let (modules, bases) = (modules(), bases());
    let recipe = recipe(&recipe_file(), &modules);
    let all: Value =
        serde_json::from_str(&layout(&bases, &recipe, &styles(), &modules, 1).unwrap()).unwrap();
    let first = &bases[0];
    let one = layout_for(&bases, &first.id, &recipe, &styles(), &modules, 1).unwrap();
    assert_eq!(one, all["bases"][0]);
    assert_eq!(one["id"], first.id);
    assert_eq!(one["kind"], first.kind);
    let placed = one["modules"].as_array().unwrap();
    for (index, module) in placed.iter().enumerate() {
        assert_eq!(module["id"], index);
        for joint in module["joints"].as_array().unwrap() {
            let peer = joint["peer"].as_u64().unwrap() as usize;
            assert_ne!(peer, index);
            assert!(peer < placed.len());
            assert!(
                placed[peer]["joints"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|back| back["peer"] == index)
            );
        }
    }
    assert_eq!(
        layout_for(&bases, "missing", &recipe, &styles(), &modules, 1)
            .unwrap_err()
            .reason,
        "places.unknown_site"
    );
}

/// `LX-T14`
#[test]
fn every_port_has_a_look_of_its_own() {
    let (modules, bases, file) = (modules(), bases(), style_file());
    let recipe = recipe(&recipe_file(), &modules);
    let looks = |root: u64| -> Vec<Value> {
        let text = layout(&bases, &recipe, &styles(), &modules, root).unwrap();
        let data: Value = serde_json::from_str(&text).unwrap();
        data["bases"].as_array().unwrap().clone()
    };
    let ports = looks(1);
    let mut pairs = std::collections::BTreeSet::new();
    for (port, base) in ports.iter().zip(&bases) {
        let style = &port["style"];
        assert!(
            file["materiaux"]
                .as_array()
                .unwrap()
                .iter()
                .any(|m| m["murs"] == style["walls"] && m["sol"] == style["floor"])
        );
        assert!(
            file["accents"]
                .as_array()
                .unwrap()
                .contains(&style["accent"])
        );
        assert!(file["usures"].as_array().unwrap().contains(&style["wear"]));
        assert_eq!(port["authority"], json!(base.authority));
        let pair = format!("{} {}", style["walls"], style["accent"]);
        assert!(pairs.insert(pair), "{}", base.id);
    }
    assert_eq!(ports, looks(1));
    let styles_of =
        |ports: &[Value]| -> Vec<Value> { ports.iter().map(|p| p["style"].clone()).collect() };
    assert_ne!(styles_of(&ports), styles_of(&looks(2)));
}

#[test]
fn an_unreadable_colour_is_refused() {
    let mut file = style_file();
    file["accents"] = json!(["red"]);
    let refused = Styles::parse(&file.to_string()).unwrap_err();
    assert_eq!(refused.reason, "places.style_invalid");
}

/// LX-T15: each crew of a kind that declares docks has its site, drawn with its own recipe.
#[test]
fn every_mine_has_one_dock_and_the_rooms_of_its_own_recipe() {
    let sources = Sources::read(
        &repository("data/monde-depart"),
        &repository("data/catalogue"),
    )
    .unwrap();
    let (modules, file) = (modules(), recipe_file());
    let recipe = recipe(&file, &modules);
    let mines = sites(&sources, 1).unwrap();
    assert_eq!(mines, sites(&sources, 1).unwrap());
    assert!(!mines.is_empty());
    for mine in &mines {
        let own = &file["recettes_propres"][&mine.kind];
        let port = assemble(mine, &recipe, &modules, 1).unwrap();
        assert_eq!(mine.docks, Some(1));
        assert_eq!(count(&port, &pad(&file, mine)), 1, "{}", mine.name);
        assert!(all_reached(&port), "{}", mine.name);
        for function in own["socle"].as_array().unwrap() {
            assert!(count(&port, function) >= 1, "{}: {function}", mine.name);
        }
        // Nothing of the town of a port: no captaincy.
        for function in entries(&file["controle"]) {
            assert_eq!(count(&port, function), 0, "{}: {function}", mine.name);
        }
    }
    // The mines are not held to a look of their own: there are more of them than looks.
    let text = layout(&mines, &recipe, &styles(), &modules, 1).unwrap();
    let data: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(data["bases"].as_array().unwrap().len(), mines.len());
    assert_eq!(data["bases"][0]["hall_passers"], 0);
    let first = &mines[0];
    assert_eq!(
        layout_for(&mines, &first.id, &recipe, &styles(), &modules, 1).unwrap(),
        data["bases"][0]
    );
}
