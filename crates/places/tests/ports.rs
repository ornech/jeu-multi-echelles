//! Acceptance tests of `specs/noyau/plans-des-lieux.md`. No function or module name is written
//! here: they are read from the recipe and the sheets of the repository.

use places::{
    Module, Port, Recipe, Styles, assemble, layout, layout_for, layout_for_capacities, page,
    stale_sheets, write_page, write_sheets,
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
    let recipe = recipe(&recipe_file(), &modules).with_large_docks_from(120);
    let capacities = [[120, 36], [18, 9], [60, 18], [18, 9], [120, 36], [60, 18]];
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
            .all(|pair| (capacities[pair[0]][0] >= 120, pair[0])
                < (capacities[pair[1]][0] >= 120, pair[1]))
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
        zone: None,
        population,
        docks: Some(docks),
        on_ground: true,
        latitude_ndeg: None,
        authority: Some("power".to_string()),
        under_state: true,
    }
}

/// The same establishment as a station.
fn station(id: &str, docks: i64, population: i64) -> Settlement {
    Settlement {
        on_ground: false,
        latitude_ndeg: None,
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

/// The modules reached from the centre, through the doors and the lift.
fn all_reached(port: &Port) -> bool {
    let mut reached = vec![false; port.modules.len()];
    let mut next = vec![0];
    while let Some(at) = next.pop() {
        if !std::mem::replace(&mut reached[at], true) {
            next.extend(port.modules[at].joints.iter().filter_map(|(_, peer)| *peer));
            next.extend(port.ring.iter().filter(|r| r.lift == at).map(|r| r.hub));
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
        + port
            .hall_places
            .iter()
            .filter(|name| name.as_str() == function)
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
        station("fourth", 24, 30_000),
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
    let ways = [
        &file["centre"],
        &file["allee"],
        &file["implantation_compacte"]["place"],
    ];
    let gallery = &file["galerie"];
    assert!(!bases.is_empty());
    for root in 0..100 {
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
            // LX-T08: every place opens on the centre or on a concourse.
            for module in &port.modules {
                let function = json!(module.function);
                if ways.contains(&&function)
                    || function == *gallery
                    || function == file["orbite"]["moyeu"]
                    || entries(&file["poste"]).contains(&function)
                {
                    continue;
                }
                let way = module
                    .joints
                    .iter()
                    .filter_map(|(_, peer)| *peer)
                    .any(|peer| ways.contains(&&json!(port.modules[peer].function)));
                assert!(way, "root {root}, {}: {}", base.id, module.function);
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

/// LX-T11: the ring closes on itself, holds no dock, and touches the hub by the lift alone.
#[test]
fn a_ring_closes_and_meets_its_hub_by_the_lift_alone() {
    let (bases, modules, file) = (bases(), modules(), recipe_file());
    let recipe = recipe(&file, &modules);
    let orbit = &file["orbite"];
    let of_hub = [&orbit["moyeu"], &file["galerie"]];
    let stations: Vec<_> = bases.iter().filter(|base| !base.on_ground).collect();
    assert!(!stations.is_empty());
    for root in 0..100 {
        for base in &stations {
            let port = assemble(base, &recipe, &modules, root)
                .unwrap_or_else(|e| panic!("root {root}: {e:?}"));
            let ring = port.ring.as_ref().unwrap();
            let at = format!("root {root}, {}", base.id);
            assert_eq!(count(&port, &orbit["liaison"]), 1, "{at}");
            assert_eq!(count(&port, &orbit["moyeu"]), 1, "{at}");
            assert!(ring.lift < ring.hub, "{at}");
            assert_eq!(json!(port.modules[ring.lift].function), orbit["liaison"]);
            assert_eq!(json!(port.modules[ring.hub].function), orbit["moyeu"]);
            // The door of each end, with the module on the other end.
            let mut ends = Vec::new();
            for (index, module) in port.modules.iter().enumerate() {
                let in_ring = index < ring.hub;
                let function = json!(module.function);
                let berth = entries(&orbit["poste"]).contains(&function);
                if in_ring {
                    assert!(!berth, "{at}: {}", module.function);
                    assert!(module.rect.x >= ring.from, "{at}");
                    assert!(module.rect.x + module.rect.w <= ring.to, "{at}");
                } else {
                    assert!(berth || of_hub.contains(&&function), "{at}: {function}");
                }
                for (door, peer) in &module.joints {
                    let Some(peer) = *peer else { continue };
                    assert_eq!(peer < ring.hub, in_ring, "{at}");
                    if in_ring && (door.x == ring.from || door.x == ring.to) {
                        ends.push((door.x, door.y, index, peer));
                    }
                }
            }
            ends.sort();
            let [west, east] = ends[..] else {
                panic!("{at}: {ends:?}");
            };
            assert_eq!((west.0, east.0), (ring.from, ring.to), "{at}");
            assert_eq!((west.1, west.2, west.3), (east.1, east.3, east.2), "{at}");
        }
    }
    let ground = assemble(&base("ground", 6, 100), &recipe, &modules, 1).unwrap();
    assert!(ground.ring.is_none());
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
    // A gallery with a single door cannot carry anything further.
    file["galerie"] = file["socle"][0].clone();
    let recipe = recipe(&file, &modules);
    let refused = page(&[base("cramped", 6, 100)], &recipe, &modules, 1).unwrap_err();
    assert_eq!(
        (refused.reason, refused.detail.as_str()),
        ("places.no_port", "cramped")
    );
}

/// A shipyard stands in the large ports only, whoever controls them.
#[test]
fn only_the_large_ports_have_a_shipyard() {
    let (modules, file) = (modules(), recipe_file());
    let recipe = recipe(&file, &modules);
    let large = file["grands_ports"].as_object().unwrap();
    let yards: Vec<_> = large.values().flat_map(entries).collect();
    for kind in file["par_genre"].as_object().unwrap().keys() {
        for (on_ground, under_state) in [(true, true), (true, false), (false, true), (false, false)]
        {
            let mut port = base("port", 6, 2_000);
            port.kind = kind.clone();
            port.on_ground = on_ground;
            port.under_state = under_state;
            let port = assemble(&port, &recipe, &modules, 2).unwrap();
            for yard in &yards {
                let expected = usize::from(large.contains_key(kind));
                assert_eq!(count(&port, yard), expected, "{kind}");
            }
        }
    }
}

/// LX-T09: police offices stay peripheral; public counters move inside the hall.
#[test]
fn police_and_counter_follow_the_control_of_the_base() {
    let (modules, file) = (modules(), recipe_file());
    let recipe = recipe(&file, &modules);
    let by_kind = file["par_genre"].as_object().unwrap();
    for ((kind, police), on_ground) in by_kind.iter().flat_map(|k| [(k, true), (k, false)]) {
        let mut held = base("held", 6, 2_000);
        held.on_ground = on_ground;
        held.kind = kind.clone();
        let port = assemble(&held, &recipe, &modules, 2).unwrap();
        for function in entries(police) {
            assert_eq!(count(&port, function), 1, "{kind}");
        }
        assert_eq!(count(&port, &file["guichet"]), 0);
        assert_eq!(count(&port, &file["accueil_hall"][0]), 0);
        let held_layout =
            layout_for(&[held.clone()], "held", &recipe, &styles(), &modules, 2).unwrap();
        assert_eq!(
            held_layout["hall_services"],
            json!(["capitainerie", "guichet", "police"])
        );
        assert_eq!(held_layout["hall_passers"], file["passants_hall"]);

        let mut council = held.clone();
        council.under_state = false;
        let port = assemble(&council, &recipe, &modules, 2).unwrap();
        for function in entries(police) {
            assert_eq!(count(&port, function), 0, "{kind}");
        }
        assert_eq!(count(&port, &file["guichet"]), 0);
        let council_layout =
            layout_for(&[council.clone()], "held", &recipe, &styles(), &modules, 2).unwrap();
        assert_eq!(
            council_layout["hall_services"],
            json!(["capitainerie", "guichet"])
        );

        let mut free = council.clone();
        free.authority = None;
        let port = assemble(&free, &recipe, &modules, 2).unwrap();
        assert_eq!(count(&port, &file["guichet"]), 0);
        let free_layout = layout_for(&[free], "held", &recipe, &styles(), &modules, 2).unwrap();
        assert_eq!(free_layout["hall_services"], json!(["capitainerie"]));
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
    let (mut modules, mut file) = (modules(), recipe_file());
    file.as_object_mut()
        .unwrap()
        .remove("implantation_compacte");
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
    file.as_object_mut()
        .unwrap()
        .remove("implantation_compacte");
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

#[test]
fn a_missing_compact_module_is_named() {
    let (mut modules, file) = (modules(), recipe_file());
    let wanted = file["implantation_compacte"]["halls"][0]["module"]
        .as_str()
        .unwrap();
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
    let halls = file["implantation_compacte"]["halls"]
        .as_array_mut()
        .unwrap();
    for (index, hall) in halls.iter_mut().enumerate() {
        let old = hall["module"].as_str().unwrap();
        let module = modules
            .iter_mut()
            .find(|module| module.name == old)
            .unwrap();
        module.name = format!("renamed_hall_{index}");
        hall["module"] = json!(module.name);
    }
    let recipe = recipe(&file, &modules);
    let port = assemble(&base("any", 6, 100), &recipe, &modules, 1).unwrap();
    assert!(port.modules[0].module.starts_with("renamed_hall_"));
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
        let expected_kiosks = if base.kind == "equipe_miniere" {
            0
        } else {
            base.docks.unwrap_or(0).div_euclid(5) as usize
                + usize::from(base.docks.unwrap_or(0) % 5 != 0)
        };
        assert_eq!(kiosks.len(), expected_kiosks, "{}", base.id);
        for id in kiosks {
            let module = &port["modules"][id.as_u64().unwrap() as usize];
            assert_eq!(module["function"], "galerie");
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
        if !base.on_ground {
            assert_eq!(port["gravity_milli_g"], 1000, "{}", base.id);
        }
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
            // The ring seam joins its two ends at different drawing coordinates.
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
        for function in file["par_port"].as_array().unwrap() {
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
