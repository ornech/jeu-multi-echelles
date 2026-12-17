//! Measure approximate walking routes from each port hall to its numbered berths.
//! Run: cargo run -p server --example port_distances [place-id]

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::path::Path;

use serde_json::Value;

fn metres(millimetres: u64) -> String {
    let tenths = millimetres / 100 + u64::from(millimetres % 100 >= 50);
    format!("{}.{:01}", tenths / 10, tenths % 10)
}

fn centre(module: &Value) -> (i64, i64) {
    let rect = module["rect"].as_array().expect("module rectangle");
    (
        rect[0].as_i64().unwrap() + rect[2].as_i64().unwrap() / 2,
        rect[1].as_i64().unwrap() + rect[3].as_i64().unwrap() / 2,
    )
}

fn route_lengths(layout: &Value) -> Result<Vec<(u64, u64)>, String> {
    let modules = layout["modules"].as_array().ok_or("port has no modules")?;
    if modules.is_empty() {
        return Err("port is empty".into());
    }
    let mut edges = vec![Vec::<(usize, u64, u64)>::new(); modules.len()];
    for (index, module) in modules.iter().enumerate() {
        let here = centre(module);
        for joint in module["joints"].as_array().ok_or("module has no joints")? {
            let peer = joint["peer"].as_u64().ok_or("joint has no peer")? as usize;
            if peer >= modules.len() {
                return Err("joint leaves port".into());
            }
            let there = centre(&modules[peer]);
            let point = joint["at"].as_array().ok_or("joint has no point")?;
            let point = (point[0].as_i64().unwrap(), point[1].as_i64().unwrap());
            let length = here.0.abs_diff(point.0)
                + here.1.abs_diff(point.1)
                + there.0.abs_diff(point.0)
                + there.1.abs_diff(point.1);
            edges[index].push((peer, length, 0));
        }
    }
    if let Some(lift) = layout["lift"].as_array() {
        let ring = lift[0].as_u64().ok_or("invalid lift")? as usize;
        let hub = lift[1].as_u64().ok_or("invalid lift")? as usize;
        if ring >= modules.len() || hub >= modules.len() {
            return Err("lift leaves port".into());
        }
        // The crossing has no measured walking distance; it is one lift transfer.
        edges[ring].push((hub, 0, 1));
        edges[hub].push((ring, 0, 1));
    }
    let mut best = vec![(u64::MAX, u64::MAX); modules.len()];
    best[0] = (0, 0);
    let mut queue = BinaryHeap::from([Reverse((0_u64, 0_u64, 0_usize))]);
    while let Some(Reverse((metres, transfers, at))) = queue.pop() {
        if (metres, transfers) != best[at] {
            continue;
        }
        for &(peer, length, change) in &edges[at] {
            let next = (metres + length, transfers + change);
            if next < best[peer] {
                best[peer] = next;
                queue.push(Reverse((next.0, next.1, peer)));
            }
        }
    }
    let mut berths = Vec::new();
    for (index, module) in modules.iter().enumerate() {
        if module["terminal"].as_bool() == Some(true) {
            if best[index].0 == u64::MAX {
                return Err(format!("dock {} is unreachable", berths.len() + 1));
            }
            berths.push(best[index]);
        }
    }
    if berths.len() != layout["docks"].as_u64().unwrap_or(0) as usize {
        return Err("berth count differs from dock count".into());
    }
    Ok(berths)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let world = server::starting::load(&root).map_err(std::io::Error::other)?;
    let detailed = std::env::args().nth(1);
    if detailed.is_none() {
        println!("port;quais;minimum_m;mediane_m;maximum_m;correspondances_max");
    }
    for place in world.layouts.places() {
        let text = world.layouts.layout(place)?.ok_or("missing place layout")?;
        let layout: Value = serde_json::from_str(&text)?;
        let mut lengths = route_lengths(&layout)?;
        if detailed.as_deref() == layout["id"].as_str() {
            let ships = world.kernel.docked_vessels_at(place);
            println!("quai;gabarit_m;marche_m;ascenseur;vaisseau");
            for (module, route) in layout["modules"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|module| module["terminal"].as_bool() == Some(true))
                .zip(&lengths)
            {
                let number = module["dock_number"].as_u64().unwrap() as usize;
                let capacity = &layout["dock_footprints"][number - 1];
                let name = ships
                    .iter()
                    .find(|ship| ship.dock as usize == number)
                    .map(|ship| ship.name.as_str())
                    .unwrap_or("");
                println!(
                    "{};{}x{};{};{};{}",
                    number,
                    capacity[0],
                    capacity[1],
                    metres(route.0),
                    route.1,
                    name
                );
            }
            return Ok(());
        }
        if detailed.is_some() {
            continue;
        }
        lengths.sort_unstable_by_key(|route| route.0);
        let first = lengths.first().ok_or("port without berths")?;
        let last = lengths.last().unwrap();
        let middle = lengths[lengths.len() / 2];
        let lifts = lengths.iter().map(|route| route.1).max().unwrap();
        println!(
            "{};{};{};{};{};{}",
            layout["name"].as_str().unwrap_or("?"),
            lengths.len(),
            metres(first.0),
            metres(middle.0),
            metres(last.0),
            lifts,
        );
    }
    if let Some(id) = detailed {
        return Err(format!("unknown port: {id}").into());
    }
    Ok(())
}
