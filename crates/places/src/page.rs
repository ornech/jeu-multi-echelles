//! The page of the port plans (section 3.4): the data of the drawing, poured into a template.

use crate::{Error, Module, Recipe, Styles, assemble, refuse};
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
        let mut entry = json!({
            "name": base.name,
            "docks": base.docks,
            "authority": base.authority,
            "population": base.population,
            "skeleton": port.skeleton.key(),
            "modules": placed,
        });
        if let Some(ring) = &port.ring {
            entry["ring"] = json!([ring.from, ring.to]);
            entry["hub"] = json!(ring.hub);
        }
        drawn.push(entry);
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
                json!({
                    "module": m.module,
                    "turns": m.turns,
                    "function": m.function,
                    "role": recipe.role(&m.function),
                    "rect": [r.x, r.y, r.w, r.h],
                    "doors": doors,
                })
            })
            .collect();
        let mut entry = json!({
            "name": base.name,
            "docks": base.docks,
            "population": base.population,
            "authority": base.authority,
            "style": {
                "walls": look.walls,
                "floor": look.floor,
                "accent": look.accent,
                "wear": look.wear,
            },
            "modules": placed,
        });
        if let Some(ring) = &port.ring {
            // The ends of the ring, then the lift and the hub room it leads to.
            entry["ring"] = json!([ring.from, ring.to]);
            entry["lift"] = json!([ring.lift, ring.hub]);
        }
        ports.push(entry);
    }
    let ports = Value::Array(ports);
    Ok(format!(
        "{LAYOUT_MARK}\"root\":{root},\"bases\":{ports}}}\n"
    ))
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
