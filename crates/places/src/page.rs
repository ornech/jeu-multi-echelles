//! The page of the port plans (section 3.4): the data of the drawing, poured into a template.

use crate::assemble::Quarter;
use crate::{Error, Module, Port, Recipe, Style, Styles, assemble, refuse};
use serde_json::{Value, json};
use starting_world::settlements::Settlement;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// The first bytes of a page, by which the tool knows what it may overwrite.
const MARK: &str = "<!-- places:page -->\n";
const TEMPLATE: &str = include_str!("page.html");
const SLOT: &str = "/*DATA*/null";

/// The page of the ports of the establishments with docks among `bases`.
pub fn page(
    bases: &[Settlement],
    recipe: &Recipe,
    modules: &[Module],
    root: u64,
) -> Result<String, Error> {
    let (mut drawn, mut without_dock) = (Vec::new(), Vec::new());
    let mut shapes: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for base in bases {
        if base.docks.is_none_or(|docks| docks <= 0) {
            without_dock.push(base.name.as_str());
            continue;
        }
        let port = assemble(base, recipe, modules, root)?;
        // Kinds with a recipe of their own are too many to be told apart by their shape.
        if !recipe.has_own(&base.kind) {
            shapes.entry(port.shape()).or_default().push(&base.name);
        }
        let placed: Vec<Value> = port
            .modules
            .iter()
            .map(|m| {
                let r = m.rect;
                let doors: Vec<Value> = m
                    .joints
                    .iter()
                    .filter(|(_, peer)| peer.is_some())
                    .map(|(c, _)| json!([c.x, c.y]))
                    .collect();
                json!({"function": m.function, "rect": [r.x, r.y, r.w, r.h], "doors": doors})
            })
            .collect();
        drawn.push(json!({
            "id": base.id,
            "name": base.name,
            "docks": base.docks,
            "authority": base.authority,
            "population": base.population,
            "modules": placed,
        }));
    }
    let roles: BTreeMap<&str, &str> = modules
        .iter()
        .map(|m| (m.function.as_str(), recipe.role(&m.function)))
        .collect();
    let identical: Vec<&Vec<&str>> = shapes.values().filter(|names| names.len() > 1).collect();
    let data = json!({
        "root": root,
        "roles": roles,
        "shapes": shapes.len(),
        "compared": shapes.values().map(Vec::len).sum::<usize>(),
        "identical": identical,
        "without_dock": without_dock,
        "bases": drawn,
    });
    // No "<" in the data: it cannot close the script element that holds it.
    let data = data.to_string().replace('<', "\\u003c");
    Ok(format!("{MARK}{}", TEMPLATE.replace(SLOT, &data)))
}

/// The first bytes of a layout, by which the tool knows what it may overwrite.
const LAYOUT_MARK: &str = "{\"places\":\"layout\",";

/// The same ports as data (`specs/noyau/plans-des-lieux.md`, section 3.6): which module stands
/// where, turned how, and which of its doors are joined.
pub fn layout(
    bases: &[Settlement],
    recipe: &Recipe,
    styles: &Styles,
    modules: &[Module],
    root: u64,
) -> Result<String, Error> {
    let mut ports = Vec::new();
    let drawable = |base: &&Settlement| base.docks.is_some_and(|docks| docks > 0);
    let drawn: Vec<&Settlement> = bases.iter().filter(drawable).collect();
    let looks = styles.assign(&drawn, root, |base| !recipe.has_own(&base.kind))?;
    for (base, look) in drawn.into_iter().zip(looks) {
        let port = assemble(base, recipe, modules, root)?;
        ports.push(layout_entry(base, &port, recipe, &look, modules));
    }
    let ports = Value::Array(ports);
    Ok(format!(
        "{LAYOUT_MARK}\"root\":{root},\"bases\":{ports}}}\n"
    ))
}

/// Builds only the port of `id`. The whole set is used to assign distinct looks, but no other
/// geometry is assembled. This is the entry point for a world's first need of that port.
pub fn layout_for(
    bases: &[Settlement],
    id: &str,
    recipe: &Recipe,
    styles: &Styles,
    modules: &[Module],
    root: u64,
) -> Result<Value, Error> {
    layout_for_capacities(bases, id, recipe, styles, modules, root, &[])
}

/// A port whose numbered docks have the recorded physical capacities.
pub fn layout_for_capacities(
    bases: &[Settlement],
    id: &str,
    recipe: &Recipe,
    styles: &Styles,
    modules: &[Module],
    root: u64,
    capacities: &[[u64; 2]],
) -> Result<Value, Error> {
    let drawn: Vec<&Settlement> = bases
        .iter()
        .filter(|base| base.docks.is_some_and(|docks| docks > 0))
        .collect();
    let mut matched = drawn.iter().enumerate().filter(|(_, base)| base.id == id);
    let Some((index, base)) = matched.next() else {
        return refuse("places.unknown_site", id);
    };
    if matched.next().is_some() {
        return refuse("places.duplicate_site", id);
    }
    let looks = styles.assign(&drawn, root, |base| !recipe.has_own(&base.kind))?;
    let port = crate::assemble::assemble_with_capacities(base, recipe, modules, root, capacities)?;
    let mut entry = layout_entry(base, &port, recipe, &looks[index], modules);
    if !capacities.is_empty() {
        entry["dock_footprints"] = serde_json::json!(capacities);
    }
    Ok(entry)
}

fn layout_entry(
    base: &Settlement,
    port: &Port,
    recipe: &Recipe,
    look: &Style,
    modules: &[Module],
) -> Value {
    let placed: Vec<Value> = port
        .modules
        .iter()
        .enumerate()
        .map(|(index, module)| {
            let terminal = if base.on_ground {
                recipe.berth.last()
            } else {
                recipe.orbit_berth.last()
            };
            let rect = module.rect;
            let checksum = modules
                .iter()
                .find(|sheet| sheet.name == module.module)
                .map(|sheet| sheet.checksum.as_str())
                .expect("an assembled module has a sheet");
            let joints: Vec<Value> = module
                .joints
                .iter()
                .filter_map(|(connector, peer)| {
                    peer.map(|peer| {
                        json!({"at": [connector.x, connector.y],
                            "side": connector.side as u8, "peer": peer})
                    })
                })
                .collect();
            json!({
                "id": index,
                "module": module.module,
                "dock_number": module.dock_number,
                "checksum": checksum,
                "turns": module.turns,
                "function": module.function,
                "role": recipe.role(&module.function),
                "terminal": terminal == Some(&module.function),
                "rect": [rect.x, rect.y, rect.w, rect.h],
                "doors": joints.iter().map(|joint| joint["at"].clone()).collect::<Vec<_>>(),
                "joints": joints,
                "places": module.places,
                "quarter": format!("{:?}", module.quarter).to_lowercase(),
            })
        })
        .collect();
    let active_recipe = recipe.of(&base.kind);
    let information_terminals: Vec<usize> = if active_recipe.reception_terminal {
        vec![0]
    } else {
        Vec::new()
    };
    let corridors = |quarter: Quarter| -> Vec<usize> {
        port.modules
            .iter()
            .enumerate()
            .skip(1)
            .filter(|(_, module)| module.quarter == quarter)
            .filter(|(_, module)| active_recipe.is_circulation(&module.function))
            .map(|(index, _)| index)
            .collect()
    };
    // The passers of the node stroll the node and the streets of the living quarter; those
    // brought by the ships walk the corridors of the docks quarter.
    let mut streets = vec![0];
    streets.extend(corridors(Quarter::Living));
    let docks = corridors(Quarter::Docks);
    let mut passer_slots = Vec::new();
    for slot in 0..active_recipe.hall_passers {
        passer_slots.push(json!({"slot": slot, "module": streets[slot as usize % streets.len()]}));
    }
    let extras = base.docks.unwrap_or(0).max(0) as u64 * active_recipe.passers_per_dock;
    for offset in 0..extras {
        let module = docks
            .get(offset as usize % docks.len().max(1))
            .copied()
            .unwrap_or(0);
        passer_slots.push(json!({"slot": active_recipe.hall_passers + offset, "module": module}));
    }
    let mut entry = json!({
        "id": base.id,
        "kind": base.kind,
        "on_ground": base.on_ground,
        "name": base.name,
        "docks": base.docks,
        "population": base.population,
        "authority": base.authority,
        "information_terminals": information_terminals,
        "hall_passers": recipe.of(&base.kind).hall_passers,
        "passer_slots": passer_slots,
        "passer_corpse_real_ms": recipe.of(&base.kind).passer_corpse_real_ms,
        "knockout_real_ms": recipe.of(&base.kind).knockout_real_ms,
        "knockout_punches": recipe.of(&base.kind).knockout_punches,
        "decor_punches": recipe.of(&base.kind).decor_punches,
        "police_arrival_real_ms": recipe.of(&base.kind).police_arrival_real_ms,
        "police_warning_interval_real_ms": recipe.of(&base.kind).police_warning_interval_real_ms,
        "police_warning_count": recipe.of(&base.kind).police_warning_count,
        "police_bail_credits": recipe.of(&base.kind).police_bail_credits,
        "maintenance_hp": recipe.of(&base.kind).maintenance_hp,
        "maintenance_resume_real_ms": recipe.of(&base.kind).maintenance_resume_real_ms,
        "repair_max_real_ms": recipe.of(&base.kind).repair_max_real_ms,
        "repair_min_real_ms": recipe.of(&base.kind).repair_min_real_ms,
        "style": {
            "walls": look.walls,
            "floor": look.floor,
            "accent": look.accent,
            "wear": look.wear,
        },
        "modules": placed,
    });
    entry["public_hall"] = json!(0);
    // Where an arrested character is first taken: the police reception by the node.
    entry["police_post"] = json!(
        port.modules
            .iter()
            .position(|module| module.function == active_recipe.police_reception)
    );
    entry
}

/// Writes a layout, never over a file the tool did not write.
pub fn write_layout(path: &Path, layout: &str) -> Result<(), Error> {
    replace(path, layout, LAYOUT_MARK)
}

/// Writes the page, never over a file the tool did not write (`LX-I6`).
pub fn write_page(path: &Path, page: &str) -> Result<(), Error> {
    replace(path, page, MARK)
}

fn replace(path: &Path, content: &str, mark: &str) -> Result<(), Error> {
    let name = path.display().to_string();
    if path.exists() && !fs::read_to_string(path).is_ok_and(|old| old.starts_with(mark)) {
        return refuse("places.output_not_ours", name);
    }
    fs::write(path, content).or_else(|_| refuse("places.unwritable", name))
}
