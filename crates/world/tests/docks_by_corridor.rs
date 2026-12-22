//! The docks of the starting world's ports (`specs/noyau/ports-compacts.md`, « Couloirs de quais »): each
//! corridor serves one size group, on both sides, with numbers that follow each other, so that
//! one sign at its entrance announces "docks from … to …".

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::Value;

const GALLERY: &str = "galerie";
const GALLERY_LENGTH_M: u64 = 12;

/// The gallery modules that lead into each other, by the first of them.
fn corridors(modules: &[Value]) -> BTreeMap<usize, BTreeSet<usize>> {
    let gallery = |id: usize| modules[id]["function"] == GALLERY;
    let mut of = BTreeMap::new();
    for start in (0..modules.len()).filter(|id| gallery(*id)) {
        let mut reached = BTreeSet::from([start]);
        let mut pending = vec![start];
        while let Some(id) = pending.pop() {
            for peer in peers(&modules[id]).filter(|peer| gallery(*peer)) {
                if reached.insert(peer) {
                    pending.push(peer);
                }
            }
        }
        of.insert(*reached.first().unwrap(), reached);
    }
    of
}

fn peers(module: &Value) -> impl Iterator<Item = usize> + '_ {
    let joints = module["joints"].as_array().unwrap();
    joints
        .iter()
        .map(|joint| joint["peer"].as_u64().unwrap() as usize)
}

/// The dock a door of a gallery leads to, through the airlock and the sleeve.
fn dock_behind(modules: &[Value], gallery: usize, first: usize) -> Option<u64> {
    let (mut from, mut at) = (gallery, first);
    loop {
        if let Some(number) = modules[at]["dock_number"].as_u64() {
            return Some(number);
        }
        if modules[at]["role"] != modules[first]["role"] {
            return None;
        }
        let next = peers(&modules[at]).find(|peer| *peer != from)?;
        (from, at) = (at, next);
    }
}

#[test]
fn each_corridor_has_one_size_of_docks_on_both_sides_with_numbers_that_follow() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let world = world::starting::load(&data).expect("the starting world loads");
    let large = {
        let files = starting_world::Sources::read(
            &data.join("data/monde-depart"),
            &data.join("data/catalogue"),
        )
        .unwrap();
        starting_world::large_hull_from(&files).unwrap() as u64
    };
    for place in world.layouts.places() {
        let text = world.layouts.layout(place).unwrap().unwrap();
        let layout: Value = serde_json::from_str(&text).unwrap();
        let modules = layout["modules"].as_array().unwrap();
        let name = layout["name"].as_str().unwrap();
        let mut seen = 0;
        for galleries in corridors(modules).values() {
            let mut docks = BTreeSet::new();
            let mut sides = BTreeSet::new();
            let mut stands: BTreeMap<u64, u64> = BTreeMap::new();
            for gallery in galleries {
                for joint in modules[*gallery]["joints"].as_array().unwrap() {
                    let peer = joint["peer"].as_u64().unwrap() as usize;
                    if galleries.contains(&peer) {
                        continue;
                    }
                    if let Some(dock) = dock_behind(modules, *gallery, peer) {
                        docks.insert(dock);
                        let side = joint["side"].as_u64().unwrap();
                        sides.insert(side);
                        let width = layout["dock_footprints"][dock as usize - 1][1]
                            .as_u64()
                            .unwrap();
                        *stands.entry(side).or_default() += (width + 3).div_ceil(GALLERY_LENGTH_M);
                    }
                }
            }
            let sizes: Vec<u64> = docks
                .iter()
                .map(|dock| {
                    layout["dock_footprints"][*dock as usize - 1][0]
                        .as_u64()
                        .unwrap()
                })
                .collect();
            println!(
                "{name}: {} galleries, docks {docks:?}, lengths {sizes:?}",
                galleries.len()
            );
            seen += docks.len();
            let (Some(first), Some(last)) = (docks.first(), docks.last()) else {
                panic!("{name}: a corridor without dock");
            };
            assert_eq!(
                (last - first + 1) as usize,
                docks.len(),
                "{name}: {docks:?}"
            );
            // No walk along nothing: the corridor is as long as the stands of its fuller side.
            let needed = *stands.values().max().unwrap() as usize;
            assert!(
                galleries.len() <= needed + 2,
                "{name}: {} galleries for {needed}",
                galleries.len()
            );
            assert_eq!(sides.len(), docks.len().min(2), "{name}: {docks:?}");
            let big = sizes.iter().filter(|size| **size >= large).count();
            assert!(big == 0 || big == sizes.len(), "{name}: {sizes:?}");
        }
        assert_eq!(Some(seen as u64), layout["docks"].as_u64(), "{name}");
    }
}
