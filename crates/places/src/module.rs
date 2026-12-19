//! A place module: its Godot scene, the only source of its geometry, and the sheet generated
//! from it (section 3.1). Lengths are integers in millimetres.

use crate::{Error, fingerprint, refuse};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

/// Pixels per metre of the scenes (`client/deck/interior_piece.gd`).
const PIXELS_PER_METRE: i64 = 96;
const MM_PER_METRE: i64 = 1000;

/// A side of a module, clockwise on screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    North,
    East,
    South,
    West,
}

impl Side {
    const ALL: [Side; 4] = [Side::North, Side::East, Side::South, Side::West];
    /// The words of the sheets.
    const WORDS: [&'static str; 4] = ["nord", "est", "sud", "ouest"];

    /// The side after `quarters` clockwise quarter turns.
    pub fn turned(self, quarters: u64) -> Side {
        Side::ALL[(self as usize + (quarters % 4) as usize) % 4]
    }

    pub fn opposite(self) -> Side {
        self.turned(2)
    }
}

/// An axis-aligned rectangle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i64,
    pub y: i64,
    pub w: i64,
    pub h: i64,
}

impl Rect {
    /// Whether the two interiors share any surface; touching edges do not.
    pub fn overlaps(&self, other: &Rect) -> bool {
        self.x < other.x + other.w
            && other.x < self.x + self.w
            && self.y < other.y + other.h
            && other.y < self.y + self.h
    }
}

/// A point of a side of a module where another one connects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Connector {
    pub x: i64,
    pub y: i64,
    pub side: Side,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Module {
    /// The file name of the scene, without its extension.
    pub name: String,
    pub function: String,
    pub width: i64,
    pub height: i64,
    pub connectors: Vec<Connector>,
    /// The checksum of the scene the module was read from.
    pub checksum: String,
}

impl Module {
    /// The module after `quarters` clockwise quarter turns, its corner back at the origin.
    pub(crate) fn turned(&self, quarters: u64) -> Module {
        let mut module = self.clone();
        for _ in 0..quarters % 4 {
            let height = module.height;
            for c in &mut module.connectors {
                (c.x, c.y, c.side) = (height - c.y, c.x, c.side.turned(1));
            }
            (module.width, module.height) = (module.height, module.width);
        }
        module
    }
}

/// One node of a scene: its header line and its properties.
struct Node<'a> {
    header: &'a str,
    props: BTreeMap<&'a str, &'a str>,
}

/// The value of `key="..."` in a header.
fn attribute<'a>(header: &'a str, key: &str) -> Option<&'a str> {
    let start = header.find(&format!(" {key}=\""))? + key.len() + 3;
    let rest = &header[start..];
    Some(&rest[..rest.find('"')?])
}

fn nodes(text: &str) -> Vec<Node<'_>> {
    let mut found: Vec<Node> = Vec::new();
    let mut in_node = false;
    for line in text.lines() {
        if line.starts_with('[') {
            in_node = line.starts_with("[node ");
            if in_node {
                found.push(Node {
                    header: line,
                    props: BTreeMap::new(),
                });
            }
        } else if let (true, Some(node), Some((key, value))) =
            (in_node, found.last_mut(), line.split_once(" = "))
        {
            node.props.insert(key, value);
        }
    }
    found
}

/// Millimetres of a pixel coordinate of a scene, which must lie on the metre grid.
fn millimetres(node: &Node, key: &str) -> Result<i64, Error> {
    // Godot leaves out a property that keeps its default.
    let text = node.props.get(key).copied().unwrap_or("0");
    let pixels: Option<i64> = text.strip_suffix(".0").unwrap_or(text).parse().ok();
    match pixels {
        Some(pixels) if pixels % PIXELS_PER_METRE == 0 => {
            Ok(pixels / PIXELS_PER_METRE * MM_PER_METRE)
        }
        _ => refuse("places.off_grid", node.header),
    }
}

fn rect(node: &Node) -> Result<Rect, Error> {
    let (x, y) = (
        millimetres(node, "offset_left")?,
        millimetres(node, "offset_top")?,
    );
    let (w, h) = (
        millimetres(node, "offset_right")? - x,
        millimetres(node, "offset_bottom")? - y,
    );
    Ok(Rect { x, y, w, h })
}

/// Whether a door can open on this side: across its thin dimension, or either way when square.
fn touched_across(door: Rect, side: Side) -> bool {
    match side {
        Side::North | Side::South => door.h <= door.w,
        Side::East | Side::West => door.w <= door.h,
    }
}

/// Reads the scene of a module. Its pieces must be joined by inner doors, and each exterior door
/// must lie on exactly one side of the module.
pub fn read_scene(name: &str, text: &str) -> Result<Module, Error> {
    let scripts: BTreeMap<&str, &str> = text
        .lines()
        .filter(|line| line.starts_with("[ext_resource "))
        .filter_map(|line| Some((attribute(line, "id")?, attribute(line, "path")?)))
        .collect();
    let script = |node: &Node| {
        let value = node.props.get("script").copied().unwrap_or_default();
        let id = value
            .strip_prefix("ExtResource(\"")
            .and_then(|rest| rest.strip_suffix("\")"));
        id.and_then(|id| scripts.get(id))
            .copied()
            .unwrap_or_default()
    };
    let (mut function, mut pieces, mut inner, mut outer) =
        (None, Vec::new(), Vec::new(), Vec::new());
    for node in nodes(text) {
        match attribute(node.header, "parent") {
            None => {
                function = node
                    .props
                    .get("module_function")
                    .map(|value| value.trim_matches('"').to_string());
            }
            Some(".") if script(&node).ends_with("/interior_piece.gd") => {
                pieces.push((
                    attribute(node.header, "name").unwrap_or_default(),
                    rect(&node)?,
                ));
            }
            Some(".") if script(&node).ends_with("/interior_door.gd") => {
                if let Some(between) = node.props.get("between") {
                    let ends: Vec<String> = between
                        .split('"')
                        .skip(1)
                        .step_by(2)
                        .map(str::to_string)
                        .collect();
                    inner.push(ends);
                } else {
                    outer.push(rect(&node)?);
                }
            }
            _ => {}
        }
    }
    let Some(function) = function.filter(|function| !function.is_empty()) else {
        return refuse("places.no_function", name);
    };
    let (Some(left), Some(top), Some(right), Some(bottom)) = (
        pieces.iter().map(|(_, r)| r.x).min(),
        pieces.iter().map(|(_, r)| r.y).min(),
        pieces.iter().map(|(_, r)| r.x + r.w).max(),
        pieces.iter().map(|(_, r)| r.y + r.h).max(),
    ) else {
        return refuse("places.no_piece", name);
    };
    let mut joined = BTreeSet::from([pieces[0].0]);
    while let Some(next) = pieces.iter().map(|(piece, _)| *piece).find(|piece| {
        !joined.contains(piece)
            && inner.iter().any(|ends| {
                ends.iter().any(|end| end == piece)
                    && ends.iter().any(|end| joined.contains(end.as_str()))
            })
    }) {
        joined.insert(next);
    }
    if joined.len() != pieces.len() {
        return refuse("places.piece_unreachable", name);
    }
    let mut connectors = Vec::new();
    for door in outer {
        let touched: Vec<Side> = [
            (door.y == top, Side::North),
            (door.x + door.w == right, Side::East),
            (door.y + door.h == bottom, Side::South),
            (door.x == left, Side::West),
        ]
        .into_iter()
        .filter_map(|(touches, side)| touches.then_some(side))
        // A door as wide as a narrow piece touches its sides too: it opens across its depth.
        .filter(|side| touched_across(door, *side))
        .collect();
        let [side] = touched[..] else {
            return refuse("places.door_side", name);
        };
        let (x, y) = match side {
            Side::North => (door.x + door.w / 2, top),
            Side::South => (door.x + door.w / 2, bottom),
            Side::West => (left, door.y + door.h / 2),
            Side::East => (right, door.y + door.h / 2),
        };
        connectors.push(Connector {
            x: x - left,
            y: y - top,
            side,
        });
    }
    if connectors.is_empty() {
        return refuse("places.no_connector", name);
    }
    connectors.sort_by_key(|c| (c.side, c.x, c.y));
    Ok(Module {
        name: name.to_string(),
        function,
        width: right - left,
        height: bottom - top,
        connectors,
        checksum: format!("{:016x}", fingerprint(text)),
    })
}

/// The text of the sheet of a module.
pub fn sheet_text(module: &Module) -> String {
    let connectors: Vec<Value> = module
        .connectors
        .iter()
        .map(|c| json!({"x_mm": c.x, "y_mm": c.y, "cote": Side::WORDS[c.side as usize]}))
        .collect();
    let sheet = json!({
        "genere_depuis": format!("{}.tscn", module.name),
        "controle": module.checksum,
        "fonction": module.function,
        "largeur_mm": module.width,
        "hauteur_mm": module.height,
        "raccords": connectors,
    });
    format!("{sheet:#}\n")
}

fn parse_sheet(name: &str, text: &str) -> Result<Module, Error> {
    let invalid = || Error {
        reason: "places.sheet_invalid",
        detail: name.to_string(),
    };
    let sheet: Value = serde_json::from_str(text).map_err(|_| invalid())?;
    let word = |value: &Value| value.as_str().map(str::to_string).ok_or_else(invalid);
    let number = |value: &Value| value.as_i64().ok_or_else(invalid);
    let connectors = sheet["raccords"]
        .as_array()
        .ok_or_else(invalid)?
        .iter()
        .map(|c| {
            let side = Side::WORDS
                .iter()
                .position(|w| Some(*w) == c["cote"].as_str());
            Ok(Connector {
                x: number(&c["x_mm"])?,
                y: number(&c["y_mm"])?,
                side: Side::ALL[side.ok_or_else(invalid)?],
            })
        })
        .collect::<Result<_, Error>>()?;
    Ok(Module {
        name: name.to_string(),
        function: word(&sheet["fonction"])?,
        width: number(&sheet["largeur_mm"])?,
        height: number(&sheet["hauteur_mm"])?,
        connectors,
        checksum: word(&sheet["controle"])?,
    })
}

/// The files of a directory with an extension, by name: (file stem, path).
fn listed(directory: &Path, extension: &str) -> Result<Vec<(String, PathBuf)>, Error> {
    let unreadable = || Error {
        reason: "places.unreadable",
        detail: directory.display().to_string(),
    };
    let mut files = Vec::new();
    for entry in fs::read_dir(directory).map_err(|_| unreadable())? {
        let path = entry.map_err(|_| unreadable())?.path();
        if path.extension().is_some_and(|e| e == extension) {
            let stem = path.file_stem().and_then(|s| s.to_str());
            files.push((stem.ok_or_else(unreadable)?.to_string(), path));
        }
    }
    files.sort();
    Ok(files)
}

fn text_of(path: &Path) -> Result<String, Error> {
    fs::read_to_string(path).or_else(|_| refuse("places.unreadable", path.display().to_string()))
}

/// The modules as their sheets state them.
pub fn read_sheets(sheets: &Path) -> Result<Vec<Module>, Error> {
    listed(sheets, "json")?
        .iter()
        .map(|(name, path)| parse_sheet(name, &text_of(path)?))
        .collect()
}

/// Writes the sheet of every scene of `scenes` into `sheets`; returns how many.
pub fn write_sheets(scenes: &Path, sheets: &Path) -> Result<usize, Error> {
    let found = listed(scenes, "tscn")?;
    for (name, path) in &found {
        let module = read_scene(name, &text_of(path)?)?;
        let target = sheets.join(format!("{name}.json"));
        fs::write(&target, sheet_text(&module))
            .or_else(|_| refuse("places.unwritable", target.display().to_string()))?;
    }
    Ok(found.len())
}

/// The modules whose sheet no longer matches their scene, or which lack one of the two.
pub fn stale_sheets(scenes: &Path, sheets: &Path) -> Result<Vec<String>, Error> {
    let mut expected = BTreeMap::new();
    for (name, path) in listed(scenes, "tscn")? {
        expected.insert(
            name.clone(),
            sheet_text(&read_scene(&name, &text_of(&path)?)?),
        );
    }
    let mut stale = Vec::new();
    for (name, path) in listed(sheets, "json")? {
        if expected.remove(&name) != Some(text_of(&path)?) {
            stale.push(name);
        }
    }
    stale.extend(expected.into_keys());
    Ok(stale)
}
