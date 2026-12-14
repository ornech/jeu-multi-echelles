//! The deck graph of a vessel class, generated from its client scene
//! (`specs/noyau/graphe-de-pont.md`, section 4). The scene is the single source of the geometry;
//! only the graph (rooms, doors, crossing costs) goes into the class sheet, as its `graphe`
//! section. Nothing here runs when the game starts: the `plans` command calls it.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

/// Pixels per metre in the client scenes (`client/deck/interior.gd`, `PX`).
const PX: i64 = 96;

/// The header every generated section carries (PG2).
pub const HEADER: &str = "généré depuis la scène, ne pas éditer à la main";

/// Why a scene gives no graph (PG3). Nothing is written in that case.
#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Two nodes of the scene carry the same room identifier.
    DuplicateRoom(String),
    /// A room or a door is not aligned on the metre grid.
    NotAligned(String),
    /// A door names a room the scene does not hold.
    UnknownRoom { door: String, room: String },
    /// A door between two rooms that do not both touch it.
    NotAdjacent { door: String, room: String },
    /// A room no door serves.
    RoomWithoutDoor(String),
    /// A door that names neither two rooms nor an exterior room.
    EmptyDoor(String),
}

/// A room of the graph.
#[derive(Debug, PartialEq, Eq)]
pub struct Room {
    pub id: String,
    pub genre: String,
    pub category: Option<String>,
}

/// The graph a scene gives.
#[derive(Debug, PartialEq, Eq)]
pub struct DeckGraph {
    /// A checksum of the scene text, to tell a stale graph from a current one.
    pub scene: String,
    pub rooms: Vec<Room>,
    /// Interior doors in the order of the scene: the two rooms and the crossing cost, in
    /// millimetres.
    pub doors: Vec<(String, String, u64)>,
    /// Rooms with an exterior door.
    pub exits: Vec<String>,
}

type Rect = [i64; 4];

struct Node {
    name: String,
    script: String,
    props: BTreeMap<String, String>,
}

fn quoted(text: &str) -> Vec<String> {
    text.split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect()
}

fn attribute(line: &str, key: &str) -> Option<String> {
    let start = line.find(&format!("{key}=\""))? + key.len() + 2;
    let end = line[start..].find('"')?;
    Some(line[start..start + end].to_string())
}

/// The top-level nodes of the scene with their script and properties.
fn nodes(text: &str) -> Vec<Node> {
    let mut scripts: BTreeMap<String, String> = BTreeMap::new();
    let mut nodes: Vec<Node> = Vec::new();
    let mut current: Option<Node> = None;
    for line in text.lines() {
        if line.starts_with("[ext_resource") {
            if let (Some(id), Some(path)) = (attribute(line, "id"), attribute(line, "path")) {
                scripts.insert(id, path);
            }
        } else if line.starts_with('[') {
            nodes.extend(current.take());
            if line.starts_with("[node") && attribute(line, "parent").as_deref() == Some(".") {
                current = Some(Node {
                    name: attribute(line, "name").unwrap_or_default(),
                    script: String::new(),
                    props: BTreeMap::new(),
                });
            }
        } else if let (Some(node), Some((key, value))) = (current.as_mut(), line.split_once(" = "))
        {
            if key == "script" {
                let id = quoted(value).into_iter().next().unwrap_or_default();
                node.script = scripts.get(&id).cloned().unwrap_or_default();
            } else {
                node.props.insert(key.to_string(), value.to_string());
            }
        }
    }
    nodes.extend(current);
    nodes
}

/// A pixel offset as a whole number of metres; `None` when it is not on the grid.
fn metres(node: &Node, key: &str) -> Option<i64> {
    let value: f64 = node.props.get(key)?.parse().ok()?;
    let pixels = value as i64;
    (value.fract() == 0.0 && pixels % PX == 0).then_some(pixels / PX)
}

fn rect(node: &Node) -> Option<Rect> {
    let (left, top) = (metres(node, "offset_left")?, metres(node, "offset_top")?);
    let (right, bottom) = (
        metres(node, "offset_right")?,
        metres(node, "offset_bottom")?,
    );
    Some([left, top, right - left, bottom - top])
}

/// Whether two rectangles overlap or share a stretch of edge (a shared corner is not enough).
fn touch(a: &Rect, b: &Rect) -> bool {
    let along = |i: usize| (a[i] + a[i + 2]).min(b[i] + b[i + 2]) - a[i].max(b[i]);
    let (dx, dy) = (along(0), along(1));
    dx >= 0 && dy >= 0 && (dx > 0 || dy > 0)
}

/// The centre of a rectangle, in millimetres.
fn centre(r: &Rect) -> (i64, i64) {
    (r[0] * 1000 + r[2] * 500, r[1] * 1000 + r[3] * 500)
}

fn manhattan(a: (i64, i64), b: (i64, i64)) -> u64 {
    a.0.abs_diff(b.0) + a.1.abs_diff(b.1)
}

/// FNV-1a over the scene text, in hexadecimal: a checksum, not a secret.
fn checksum(text: &str) -> String {
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    });
    format!("{hash:016x}")
}

/// Reads the graph out of a scene (PG1, PG3, PG4).
pub fn graph_of(scene: &str) -> Result<DeckGraph, Refusal> {
    let mut rooms: Vec<Room> = Vec::new();
    let mut rects: BTreeMap<String, Rect> = BTreeMap::new();
    let mut doors = Vec::new();
    for node in nodes(scene) {
        if node.script.ends_with("interior_piece.gd") {
            let aligned = rect(&node).ok_or_else(|| Refusal::NotAligned(node.name.clone()))?;
            if rects.insert(node.name.clone(), aligned).is_some() {
                return Err(Refusal::DuplicateRoom(node.name));
            }
            let text = |key: &str| {
                node.props
                    .get(key)
                    .and_then(|value| quoted(value).into_iter().next())
            };
            rooms.push(Room {
                id: node.name.clone(),
                genre: text("genre").unwrap_or_default(),
                category: text("categorie"),
            });
        } else if node.script.ends_with("interior_door.gd") {
            doors.push(node);
        }
    }
    let mut interior = Vec::new();
    let mut exits = Vec::new();
    let mut served: BTreeSet<String> = BTreeSet::new();
    for door in &doors {
        let at = rect(door).ok_or_else(|| Refusal::NotAligned(door.name.clone()))?;
        let room = |id: &str| {
            rects.get(id).ok_or_else(|| Refusal::UnknownRoom {
                door: door.name.clone(),
                room: id.to_string(),
            })
        };
        if let Some(between) = door.props.get("between") {
            let ends = quoted(between);
            let [first, second] = ends.as_slice() else {
                return Err(Refusal::EmptyDoor(door.name.clone()));
            };
            for id in [first, second] {
                if !touch(room(id)?, &at) {
                    return Err(Refusal::NotAdjacent {
                        door: door.name.clone(),
                        room: id.clone(),
                    });
                }
            }
            let cost = manhattan(centre(room(first)?), centre(&at))
                + manhattan(centre(&at), centre(room(second)?));
            served.insert(first.clone());
            served.insert(second.clone());
            interior.push((first.clone(), second.clone(), cost));
        } else if let Some(exterior) = door.props.get("exterior") {
            let id = quoted(exterior).into_iter().next().unwrap_or_default();
            if !touch(room(&id)?, &at) {
                return Err(Refusal::NotAdjacent {
                    door: door.name.clone(),
                    room: id,
                });
            }
            exits.push(id);
        } else {
            return Err(Refusal::EmptyDoor(door.name.clone()));
        }
    }
    if let Some(room) = rooms.iter().find(|room| !served.contains(&room.id)) {
        return Err(Refusal::RoomWithoutDoor(room.id.clone()));
    }
    Ok(DeckGraph {
        scene: checksum(scene),
        rooms,
        doors: interior,
        exits,
    })
}

impl DeckGraph {
    /// The `graphe` section of a class sheet.
    pub fn section(&self) -> Value {
        let rooms: Vec<Value> = self
            .rooms
            .iter()
            .map(|room| {
                let mut entry = json!({ "id": room.id, "genre": room.genre });
                if let Some(category) = &room.category {
                    entry["categorie"] = json!(category);
                }
                entry
            })
            .collect();
        let doors: Vec<Value> = self
            .doors
            .iter()
            .map(|(first, second, cost)| json!({ "entre": [first, second], "cout_mm": cost }))
            .collect();
        let exits: Vec<Value> = self
            .exits
            .iter()
            .map(|piece| json!({ "piece": piece }))
            .collect();
        json!({
            "genere": HEADER,
            "scene": self.scene,
            "pieces": rooms,
            "portes": doors,
            "portes_exterieures": exits,
        })
    }
}

/// The sheet text with its `graphe` section set to `section`: the section is the last key of
/// the sheet and is replaced whole, the rest of the text is kept as written.
pub fn splice(sheet: &str, section: &Value) -> Option<String> {
    let body = serde_json::to_string_pretty(section)
        .ok()?
        .replace('\n', "\n  ");
    let end = sheet.trim_end().strip_suffix('}')?.trim_end();
    let kept = match end.find(",\n  \"graphe\":") {
        Some(at) => &end[..at],
        None => end,
    };
    Some(format!("{kept},\n  \"graphe\": {body}\n}}\n"))
}

/// What the command does with the sheets it generated.
#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    /// A sheet or a scene could not be read.
    Unreadable(String),
    /// The scene of a class gives no graph.
    Refused { class: String, cause: Refusal },
}

/// The sheets of the classes that have a scene, with the text they should hold: the sheet
/// `<root>/data/catalogue/vaisseaux/<class>.json` of each scene `<root>/client/interieurs/<class>.tscn`.
/// Nothing is written here; a refused scene gives no sheet at all (PG3).
pub fn generated_sheets(
    root: &std::path::Path,
) -> Result<Vec<(std::path::PathBuf, String)>, Failure> {
    let read = |path: &std::path::Path| {
        std::fs::read_to_string(path)
            .map_err(|error| Failure::Unreadable(format!("{}: {error}", path.display())))
    };
    let scenes = root.join("client/interieurs");
    let sheets = root.join("data/catalogue/vaisseaux");
    let mut classes: Vec<String> = std::fs::read_dir(&scenes)
        .map_err(|error| Failure::Unreadable(format!("{}: {error}", scenes.display())))?
        .filter_map(|entry| {
            let name = entry.ok()?.file_name().into_string().ok()?;
            name.strip_suffix(".tscn").map(str::to_string)
        })
        .collect();
    classes.sort();
    let mut out = Vec::new();
    for class in classes {
        let sheet = sheets.join(format!("{class}.json"));
        if !sheet.exists() {
            continue;
        }
        let graph = graph_of(&read(&scenes.join(format!("{class}.tscn")))?).map_err(|cause| {
            Failure::Refused {
                class: class.clone(),
                cause,
            }
        })?;
        let text = splice(&read(&sheet)?, &graph.section())
            .ok_or_else(|| Failure::Unreadable(sheet.display().to_string()))?;
        out.push((sheet, text));
    }
    Ok(out)
}
