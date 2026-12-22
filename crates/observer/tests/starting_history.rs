//! HDD-T01 to HDD-T08 (`specs/noyau/histoire-du-monde-de-depart.md`): the history of the
//! starting world, loaded as the server loads it and advanced without any player. No name of
//! the world is written here: everything comes from the zero state and the data files.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;

use kernel::FactPayload;
use observer::RunError;
use po_catalog::Catalog;
use serde_json::Value;

const WEEK_MS: u64 = 604_800_000;
/// What the loader of the starting world reads under the repository root.
const DATA_DIRECTORIES: [&str; 9] = [
    "data/catalogue",
    "data/lieux",
    "data/monde-depart",
    "data/monde-reference",
    "schemas/fiches",
    "schemas/tables",
    "schemas/parametres",
    "schemas/facts",
    "regles",
];

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

struct Workspace(PathBuf);

impl Deref for Workspace {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        // A failure to clean up must not hide the result of the test.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A fresh directory for one test.
fn workspace(name: &str) -> Workspace {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("starting_history_{name}"));
    if root.exists() {
        std::fs::remove_dir_all(&root).expect("the previous run is removed");
    }
    std::fs::create_dir_all(&root).expect("a test directory");
    Workspace(root)
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("a directory");
    for entry in std::fs::read_dir(from).expect("a readable directory") {
        let entry = entry.expect("an entry");
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).expect("a copy");
        }
    }
}

fn copy_data(to: &Path) {
    for directory in DATA_DIRECTORIES {
        copy(&repository().join(directory), &to.join(directory));
    }
}

/// Every file under `root`, with its bytes.
fn files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    for entry in std::fs::read_dir(root).expect("a readable directory") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            found.extend(files(&path));
        } else {
            let bytes = std::fs::read(&path).expect("a readable file");
            found.insert(path, bytes);
        }
    }
    found
}

fn command(data: &Path, options: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_starting_history"))
        .arg("--data")
        .arg(data)
        .args(options)
        .output()
        .expect("the command starts")
}

fn read(path: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(path).expect("a history")).expect("JSON")
}

fn array<'a>(document: &'a Value, name: &str) -> &'a Vec<Value> {
    document[name].as_array().expect(name)
}

fn int(value: &Value, name: &str) -> i64 {
    value[name]
        .as_i64()
        .unwrap_or_else(|| panic!("{name} in {value}"))
}

/// The history of the repository files over one week, written once, and the zero state of
/// the same world.
fn written() -> &'static (Value, Vec<FactPayload>) {
    static WRITTEN: OnceLock<(Value, Vec<FactPayload>)> = OnceLock::new();
    WRITTEN.get_or_init(|| {
        let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("starting_history.json");
        let output = command(
            &repository(),
            &["--weeks", "1", "--out", out.to_str().expect("a path")],
        );
        assert!(output.status.success(), "{output:?}");
        let objects = world::starting::load(&repository())
            .unwrap_or_else(|_| panic!("the starting world loads"))
            .objects;
        (read(&out), objects)
    })
}

/// The fields of the declared objects of the zero state of type `name`.
fn declared<'a>(objects: &'a [FactPayload], name: &str) -> Vec<&'a BTreeMap<String, i64>> {
    objects
        .iter()
        .filter_map(|object| match object {
            FactPayload::Declared(fact) if fact.fact.name == name => Some(&fact.fields),
            _ => None,
        })
        .collect()
}

/// The establishments of the starting world: id and name, from the rows of the genesis.
fn establishments() -> BTreeMap<i64, String> {
    let files = starting_world::Sources::read(
        &repository().join("data/monde-depart"),
        &repository().join("data/catalogue"),
    )
    .expect("the starting files");
    let root = starting_world::game_root(&files).expect("the root of the game");
    let rows = starting_world::load(&files, root).expect("the starting rows");
    rows["lieu"]
        .iter()
        .filter(|place| !place["etablissement"].is_null())
        .map(|place| {
            let name = place["nom"].as_str().expect("a name").to_string();
            (int(place, "id"), name)
        })
        .collect()
}

// HDD-T01 (section 2.1).
#[test]
fn hdd_t01_the_command_writes_a_week_of_the_starting_world() {
    let (history, _) = written();
    assert_eq!(history["fin_ms"].as_u64(), Some(WEEK_MS));
    let stations: BTreeMap<i64, String> = array(history, "stations")
        .iter()
        .map(|s| (int(s, "id"), s["nom"].as_str().expect("a name").to_string()))
        .collect();
    assert_eq!(stations, establishments());
}

// HDD-T02 (section 2.2, HDD-I3).
#[test]
fn hdd_t02_the_first_points_are_the_zero_state() {
    let (history, objects) = written();
    let first = |part: &str, keys: &[(&str, i64)]| -> Value {
        let series = array(history, part)
            .iter()
            .find(|s| keys.iter().all(|(name, value)| int(s, name) == *value))
            .unwrap_or_else(|| panic!("{part} {keys:?}"));
        let point = series["points"][0].clone();
        assert_eq!(int(&point, "t_ms"), 0, "{part} {keys:?}");
        point
    };
    let lines = declared(objects, "market.line.declared");
    assert!(!lines.is_empty());
    assert_eq!(array(history, "marches").len(), lines.len());
    for line in lines {
        let point = first(
            "marches",
            &[("station", line["station"]), ("bien", line["good"])],
        );
        assert_eq!(int(&point, "stock"), line["initial_stock"]);
        assert_eq!(int(&point, "prix"), line["initial_price"]);
    }
    let mut residents: BTreeMap<(i64, i64), i64> = BTreeMap::new();
    for object in objects {
        if let FactPayload::CohortDeclared {
            station,
            category,
            headcount,
            ..
        } = object
        {
            let station = i64::try_from(station.0).expect("an id");
            *residents.entry((station, *category)).or_default() += headcount;
        }
    }
    assert!(!residents.is_empty());
    assert_eq!(array(history, "populations").len(), residents.len());
    for ((station, category), headcount) in residents {
        let point = first(
            "populations",
            &[("station", station), ("categorie", category)],
        );
        assert_eq!(int(&point, "adultes"), headcount);
    }
    let accounts = declared(objects, "credit.account.opened");
    assert!(!accounts.is_empty());
    assert_eq!(array(history, "caisses").len(), accounts.len());
    for account in accounts {
        let point = first("caisses", &[("station", account["station"])]);
        assert_eq!(int(&point, "solde"), account["initial_balance"]);
    }
    // The objects are not listed as facts: at tick 0, only the definitions and the checkpoint.
    let kernel = world::starting::load(&repository())
        .unwrap_or_else(|_| panic!("the starting world loads"))
        .kernel;
    let at_zero = kernel.fact_log().iter().filter(|f| f.tick() == 0).count();
    let listed = array(history, "faits")
        .iter()
        .filter(|f| int(f, "t_ms") == 0)
        .count();
    assert_eq!(listed, at_zero);
}

// HDD-T03 (sections 1 and 2.2).
#[test]
fn hdd_t03_the_carrier_leaves_for_the_second_station_after_the_first_deadline() {
    let (history, objects) = written();
    let services = declared(objects, "supply.service.declared");
    assert!(!services.is_empty());
    let first_deadline = declared(objects, "market.line.declared")
        .iter()
        .map(|line| line["first_deadline_ms"])
        .min()
        .expect("a line");
    for service in services {
        let carrier = array(history, "vaisseaux")
            .iter()
            .find(|v| int(v, "id") == service["vessel_id"])
            .expect("the carrier in the history");
        let flight = array(carrier, "vols")
            .first()
            .unwrap_or_else(|| panic!("no flight of {carrier:?}"));
        assert_eq!(int(flight, "origine"), service["first_station"]);
        assert_eq!(int(flight, "destination"), service["second_station"]);
        assert!(int(flight, "depart_ms") > first_deadline, "{flight}");
    }
}

// HDD-T04 (HDD-I1, HDD-I2).
#[test]
fn hdd_t04_two_runs_write_the_same_file_and_nothing_else() {
    let root = workspace("t04");
    copy_data(&root);
    let before = files(&root);
    let out = root.join("history.json");
    let mut written = Vec::new();
    for _ in 0..2 {
        let output = command(
            &root,
            &["--weeks", "1", "--out", out.to_str().expect("a path")],
        );
        assert!(output.status.success(), "{output:?}");
        written.push(std::fs::read(&out).expect("a history"));
        let mut after = files(&root);
        after.remove(&out);
        assert_eq!(after, before, "only the history is written");
    }
    assert_eq!(written[0], written[1]);
}

// HDD-T05 (section 2.3).
#[test]
fn hdd_t05_the_documented_rows_root_is_the_root_of_the_game() {
    let files = starting_world::Sources::read(
        &repository().join("data/monde-depart"),
        &repository().join("data/catalogue"),
    )
    .expect("the starting files");
    let root = starting_world::game_root(&files).expect("the root of the game");
    let mut documented = 0;
    for spec in ["carte-monde-de-depart.md", "histoire-du-monde-de-depart.md"] {
        let text = std::fs::read_to_string(repository().join("specs/noyau").join(spec))
            .expect("a specification");
        for line in text.lines() {
            let Some((_, arguments)) = line.split_once("--bin rows -- ") else {
                continue;
            };
            let given = arguments.split_whitespace().nth(2).expect("a root");
            assert_eq!(given, root.to_string(), "{spec}: {line}");
            documented += 1;
        }
    }
    assert!(documented >= 2);
}

fn assert_refused(root: &Path, options: &[&str], expected: &str) {
    let out = root.join("history.json");
    let out_text = out.to_str().expect("a text path");
    for previous in [None, Some("previous history")] {
        if let Some(text) = previous {
            std::fs::write(&out, text).expect("a previous history");
        }
        let mut all = options.to_vec();
        all.extend(["--out", out_text]);
        let output = command(root, &all);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "accepted: {options:?}");
        assert_eq!(stderr.trim_end(), expected.trim_end(), "{options:?}");
        assert_eq!(std::fs::read_to_string(&out).ok().as_deref(), previous);
    }
    std::fs::remove_file(out).expect("removed");
}

// HDD-T06 (section 2.1).
#[test]
fn hdd_t06_each_refusal_leaves_the_output_as_it_was() {
    let catalog = Catalog::french();
    let root = workspace("t06");
    copy_data(&root);

    // A duration no integer of world time can hold.
    let expected = RunError::Duration.message(&catalog);
    assert_refused(&root, &["--weeks", &u64::MAX.to_string()], &expected);

    // An output that cannot be written.
    let blocker = root.join("blocker");
    std::fs::write(&blocker, "a file, not a directory").expect("a file");
    let out = blocker.join("history.json");
    let output = command(
        &root,
        &["--weeks", "1", "--out", out.to_str().expect("a path")],
    );
    assert!(!output.status.success());
    let expected = RunError::HistoryUnwritable(out).message(&catalog);
    assert_eq!(
        String::from_utf8_lossy(&output.stderr).lines().last(),
        Some(expected.as_str())
    );

    // A starting world the genesis refuses: a game file without its root.
    let game = root.join("data/monde-depart/partie.toml");
    let text = std::fs::read_to_string(&game).expect("the game file");
    let kept: Vec<&str> = text
        .lines()
        .filter(|line| !line.trim_start().starts_with("racine"))
        .collect();
    assert!(kept.len() < text.lines().count(), "missing fixture: racine");
    std::fs::write(&game, kept.join("\n")).expect("the game file");
    let refusal = match world::starting::load(&root) {
        Err(world::starting::StartingError::Genesis(error)) => RunError::Genesis(error),
        Err(world::starting::StartingError::World(error)) => RunError::World(error),
        Err(other) => panic!("another refusal: {other:?}"),
        Ok(_) => panic!("a refused starting world"),
    };
    assert_refused(&root, &["--weeks", "1"], &refusal.message(&catalog));
    assert!(!root.join("data/astronomy").exists());
}

/// Every name and identifier of the data of the starting world and of the catalogue.
fn identifiers() -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for directory in [
        "data/catalogue",
        "data/catalogue/modules",
        "data/catalogue/equipements",
        "data/catalogue/vaisseaux",
        "data/catalogue/prereglages",
    ] {
        for entry in std::fs::read_dir(repository().join(directory)).expect("data") {
            let path = entry.expect("an entry").path();
            if path.extension().is_none_or(|e| e != "json") {
                continue;
            }
            // Their identifiers are fact types and fact fields of the engine, not names of the world.
            if path.file_stem().is_some_and(|stem| {
                stem == "evenement_a_signaler" || stem == "parametre_de_message"
            }) {
                continue;
            }
            let text = std::fs::read_to_string(&path).expect("a data file");
            let rows = match serde_json::from_str(&text).expect("JSON") {
                Value::Array(rows) => rows,
                sheet => vec![sheet],
            };
            for row in rows {
                for key in ["id", "nom", "designation"] {
                    found.extend(row[key].as_str().map(str::to_owned));
                }
            }
        }
    }
    for entry in std::fs::read_dir(repository().join("data/monde-depart")).expect("data") {
        let path = entry.expect("an entry").path();
        if path.extension().is_none_or(|e| e != "toml") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("a data file");
        for line in text.lines() {
            let Some((key, value)) = line.split_once(" = \"") else {
                continue;
            };
            if ["id", "nom", "premier", "second", "etablissement"].contains(&key.trim()) {
                found.insert(value.trim_end_matches('"').to_string());
            }
        }
    }
    found
}

// HDD-T08 (HDD-I4).
#[test]
fn hdd_t08_the_command_names_nothing_of_the_world_and_writes_no_sentence() {
    let identifiers = identifiers();
    // The guard knows the establishments and the vessel classes.
    let classes = std::fs::read_dir(repository().join("data/catalogue/vaisseaux"))
        .expect("the classes")
        .filter_map(|entry| {
            let path = entry.expect("an entry").path();
            Some(path.file_stem()?.to_str()?.to_string())
        });
    for known in establishments().into_values().chain(classes) {
        assert!(identifiers.contains(&known), "the guard must know {known}");
    }
    let sources = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for file in ["history.rs", "bin/starting_history.rs"] {
        let text = std::fs::read_to_string(sources.join(file)).expect("a source");
        for line in text.lines() {
            let line = line.split("//").next().unwrap_or("");
            // The text of an assertion of the code is for its developer.
            if line.contains("expect(") || line.trim_start().starts_with('"') {
                continue;
            }
            for literal in line.split('"').skip(1).step_by(2) {
                assert!(!identifiers.contains(literal), "{file}: {literal}");
                assert!(!literal.contains(' '), "{file}: {literal}");
            }
        }
    }
}
