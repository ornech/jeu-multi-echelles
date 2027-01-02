//! Technical guarantees of the prehistory launcher
//! (`specs/noyau/prehistoire-histoire-et-carte.md`, section 6, PH-T01 to PH-T06 and PH-T13), of
//! the vessels it writes (`specs/noyau/carte-tableau-de-bord.md`, TB-T01 and TB-T09) and of
//! their flights and call steps (`specs/noyau/carte-vaisseaux-en-mouvement.md`, VM-T02 and
//! VM-T03).
//! The fictional world is the reference world without its supply service and with a station of
//! its own, a shortage of sugar and a purchase, then a flight, a refuelling and an unloading;
//! its values are those of the tests.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use kernel::{Emitter, Kernel, Market, RegionState, TypeRef, VesselState};
use observer::{REGION, RunError, history};
use po_catalog::Catalog;
use serde_json::{Value, json};

/// A week of world time, in milliseconds, and the ticks of one week.
const WEEK_MS: u64 = 604_800_000;
const WEEK: u64 = 10_080;
const TICK_MS: u64 = 60_000;
/// The two stations of the reference world and the one the tests add.
const FIRST: i64 = 1;
const COLONY: i64 = 42;
const SECOND: i64 = 900;
const DATA_DIRECTORIES: [&str; 7] = [
    "data/catalogue",
    "schemas/fiches",
    "data/monde-reference",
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
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("prehistory_{name}"));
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

fn change_rows(root: &Path, file: &str, change: impl FnOnce(&mut Vec<Value>)) {
    let path = root.join("data/monde-reference").join(file);
    let text = std::fs::read_to_string(&path).expect("a data file");
    let mut rows: Vec<Value> = serde_json::from_str(&text).expect("JSON rows");
    change(&mut rows);
    std::fs::write(path, Value::Array(rows).to_string()).expect("a data file");
}

fn command(data: &Path, options: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_prehistory"))
        .arg("--from-files")
        .arg("--data")
        .arg(data)
        .args(options)
        .output()
        .expect("the launcher starts")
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

fn time(value: &Value) -> u64 {
    value["t_ms"].as_u64().expect("a time")
}

/// The reference world with a station that has a line and an account, no more sugar production
/// in the first one, and no supply service: only the injected facts move goods.
fn fictional_data(root: &Path) {
    copy_data(root);
    change_rows(root, "service_de_ravitaillement.json", |rows| rows.clear());
    change_rows(root, "service_de_depannage.json", |rows| rows.clear());
    change_rows(root, "lieu.json", |rows| {
        let mut place = rows[0].clone();
        place["id"] = json!(SECOND);
        place["nom"] = json!("Quai d'essai");
        place["etablissement"] = json!("B900");
        place["organisation_au_pouvoir"] = Value::Null;
        place["se_rattacher"] = json!("phobos");
        rows.push(place);
    });
    change_rows(root, "caisse.json", |rows| {
        let mut account = rows[0].clone();
        account["lieu"] = json!(SECOND);
        account["solde_initial"] = json!(2_000_000);
        rows.push(account);
    });
    change_rows(root, "ligne_de_marche.json", |rows| {
        rows[1]["production_par_periode"] = json!(0);
        let mut line = rows[0].clone();
        line["id"] = json!(901);
        line["tenir_marche"] = json!(SECOND);
        rows.push(line);
    });
}

/// Twenty weeks of the fictional world, with a purchase in the middle of the third one.
fn fictional_world(test: &str) -> (Kernel, u64) {
    let mut kernel = loaded_world(test);
    kernel.advance_to(20 * WEEK).expect("time advances");
    (kernel, 20 * WEEK_MS)
}

fn built(kernel: &Kernel, end_ms: u64) -> Value {
    let facts: Vec<&kernel::Fact> = kernel.fact_log().iter().collect();
    serde_json::from_slice(&history(&[], &facts, end_ms)).expect("JSON")
}

fn fields_of(fact: &kernel::Fact) -> Value {
    serde_json::to_value(fact.payload()).expect("a payload")
}

// PH-T01 (section 3.1).
#[test]
fn ph_t01_the_command_writes_a_history_of_the_requested_duration() {
    let root = workspace("t01");
    copy_data(&root);
    // Without options: 520 weeks, in the file of the map.
    assert!(command(&root, &[]).status.success());
    let long = read(&root.join("data/astronomy/map_history.json"));
    assert_eq!(int(&long, "version_format"), 3);
    assert_eq!(long["fin_ms"], json!(520 * WEEK_MS));
    assert_eq!(array(&long, "stations").len(), 2);
    for series in array(&long, "marches") {
        // A point at each deadline; goods bought and unloaded add their own.
        let times: BTreeSet<u64> = array(series, "points").iter().map(time).collect();
        assert!((0..=520).all(|week| times.contains(&(week * WEEK_MS))));
    }
    let out = root.join("short.json");
    let out_text = out.to_str().expect("a text path");
    assert!(
        command(&root, &["--weeks", "3", "--out", out_text])
            .status
            .success()
    );
    let short = read(&out);
    assert_eq!(short["fin_ms"], json!(3 * WEEK_MS));
    assert!(
        array(&short, "faits")
            .iter()
            .all(|f| time(f) <= 3 * WEEK_MS)
    );
}

// PH-T02 (PH-I1, PH-I2).
#[test]
fn ph_t02_two_runs_write_the_same_file_and_nothing_else() {
    let histories: Vec<Vec<u8>> = ["first", "second"]
        .into_iter()
        .map(|run| {
            let root = workspace(&format!("t02_{run}"));
            copy_data(&root);
            let out = root.join("history.json");
            std::fs::write(&out, "previous history").expect("a file to replace");
            let mut before = files(&root);
            let out_text = out.to_str().expect("a text path");
            assert!(
                command(&root, &["--weeks", "30", "--out", out_text])
                    .status
                    .success()
            );
            let mut after = files(&root);
            assert_ne!(before.remove(&out), after.get(&out).cloned());
            let written = after.remove(&out).expect("the history");
            assert_eq!(before, after);
            written
        })
        .collect();
    assert_eq!(histories[0], histories[1]);
}

/// The values recomputed from the recorded facts alone, without any component of the kernel.
#[derive(Default)]
struct Recount {
    /// (station, good) to stock, price and unmet demand.
    lines: BTreeMap<(i64, i64), (i64, i64, i64)>,
    /// Cohort to station, category, adults and children.
    cohorts: BTreeMap<i64, (i64, i64, i64, i64)>,
    balances: BTreeMap<i64, i64>,
    /// Flows facts, to find the line a price answers.
    flows: BTreeMap<String, (i64, i64)>,
    /// Residents gained, all causes of change summed.
    gained: i64,
}

impl Recount {
    fn apply(&mut self, fact: &kernel::Fact) {
        let f = fields_of(fact);
        let f = &f;
        match fact.fact_type() {
            "market.line.declared" => {
                let line = (int(f, "initial_stock"), int(f, "initial_price"), 0);
                self.lines.insert((int(f, "station"), int(f, "good")), line);
            }
            "market.flows.applied" => {
                let key = (int(f, "station"), int(f, "good"));
                let line = self.lines.get_mut(&key).expect("a line");
                line.0 = int(f, "opening_stock") + int(f, "produced") - int(f, "consumed");
                line.2 = int(f, "unmet");
                self.flows.insert(fact.id().to_owned(), key);
            }
            "market.price.assessed" => {
                let key = self.flows[fact.causation().expect("a cause")];
                self.lines.get_mut(&key).expect("a line").1 = int(f, "price");
            }
            "cohort.declared" => {
                let cohort = (
                    int(f, "station"),
                    int(f, "category"),
                    int(f, "headcount"),
                    0,
                );
                self.cohorts.insert(int(f, "cohort"), cohort);
            }
            "cohort.children.declared" => {
                self.cohorts.get_mut(&int(f, "cohort")).expect("a cohort").3 = int(f, "children");
            }
            "cohort.members.left" => {
                self.cohorts.get_mut(&int(f, "cohort")).expect("a cohort").2 -= int(f, "count");
                self.gained -= int(f, "count");
            }
            // QC-R4: a named inhabitant drawn from a cohort is no longer one of its members.
            "npc.individual.materialized" => {
                let cohort = self.cohorts.get_mut(&int(f, "cohort")).expect("a cohort");
                if cohort.2 > 0 {
                    cohort.2 -= 1;
                    self.gained -= 1;
                }
            }
            "cohort.children.left" => {
                self.cohorts.get_mut(&int(f, "cohort")).expect("a cohort").3 -= int(f, "count");
                self.gained -= int(f, "count");
            }
            "cohort.demography.applied" => {
                let cohort = self.cohorts.get_mut(&int(f, "cohort")).expect("a cohort");
                cohort.2 += int(f, "coming_of_age") - int(f, "adult_deaths");
                cohort.3 += int(f, "births") - int(f, "child_deaths") - int(f, "coming_of_age");
                self.gained += int(f, "births") - int(f, "child_deaths") - int(f, "adult_deaths");
            }
            "cohort.members.entered" | "cohort.members.moved" => {
                panic!("not expected in this world: {}", fact.fact_type())
            }
            "credit.account.opened" => {
                self.balances
                    .insert(int(f, "station"), int(f, "initial_balance"));
            }
            "cargo.container.purchased" => {
                let (quantity, price) = (int(f, "quantity"), int(f, "unit_price"));
                *self.balances.get_mut(&int(f, "buyer")).expect("a buyer") -= quantity * price;
                *self.balances.get_mut(&int(f, "seller")).expect("a seller") += quantity * price;
                let key = (int(f, "seller"), int(f, "good"));
                self.lines.get_mut(&key).expect("a line").0 -= quantity;
            }
            "cargo.container.unloaded" => {
                let key = (int(f, "station"), int(f, "good"));
                self.lines.get_mut(&key).expect("a line").0 += int(f, "quantity");
            }
            _ => {}
        }
    }

    fn residents(&self) -> BTreeMap<(i64, i64), (i64, i64)> {
        let mut totals: BTreeMap<(i64, i64), (i64, i64)> = BTreeMap::new();
        for &(station, category, adults, children) in self.cohorts.values() {
            let total = totals.entry((station, category)).or_default();
            total.0 += adults;
            total.1 += children;
        }
        totals
    }

    fn headcount(&self) -> i64 {
        self.cohorts.values().map(|c| c.2 + c.3).sum()
    }
}

/// The values of the last point of a series at `t_ms` or before.
fn at<const N: usize>(series: &Value, t_ms: u64, names: [&str; N]) -> [i64; N] {
    let point = array(series, "points")
        .iter()
        .rev()
        .find(|point| time(point) <= t_ms)
        .expect("a point at or before this instant");
    names.map(|name| int(point, name))
}

fn series<'a>(document: &'a Value, part: &str, keys: &[(&str, i64)]) -> &'a Value {
    array(document, part)
        .iter()
        .find(|s| keys.iter().all(|(name, value)| int(s, name) == *value))
        .unwrap_or_else(|| panic!("a series of {part} for {keys:?}"))
}

// PH-T03 (PH-I3).
#[test]
fn ph_t03_every_point_equals_the_value_recounted_from_the_fact_log() {
    let (mut kernel, end_ms) = fictional_world("t03");
    let document = built(&kernel, end_ms);
    let facts: Vec<&kernel::Fact> = kernel.fact_log().iter().collect();
    let mut recount = Recount::default();
    let mut declared = 0;
    // Instants at which each series must hold a point equal to the recount.
    let mut instants = BTreeSet::new();
    for instant in facts.chunk_by(|a, b| a.tick() == b.tick()) {
        for fact in instant {
            recount.apply(fact);
        }
        let t_ms = instant[0].tick() * TICK_MS;
        instants.insert(t_ms);
        if t_ms == 0 {
            declared = recount.headcount();
        }
        // Residents are only born, die or leave: none appears otherwise.
        assert_eq!(recount.headcount(), declared + recount.gained);
        for (&(station, good), &(stock, price, unmet)) in &recount.lines {
            let found = series(
                &document,
                "marches",
                &[("station", station), ("bien", good)],
            );
            assert_eq!(
                at(found, t_ms, ["stock", "prix", "non_servie"]),
                [stock, price, unmet]
            );
        }
        for ((station, category), (adults, children)) in recount.residents() {
            let keys = [("station", station), ("categorie", category)];
            let found = series(&document, "populations", &keys);
            assert_eq!(at(found, t_ms, ["adultes", "enfants"]), [adults, children]);
        }
        for (&station, &balance) in &recount.balances {
            let found = series(&document, "caisses", &[("station", station)]);
            assert_eq!(at(found, t_ms, ["solde"]), [balance]);
        }
    }
    // No point stands at an instant without a fact, and each series is in time order.
    for part in ["marches", "populations", "caisses"] {
        for found in array(&document, part) {
            let times: Vec<u64> = array(found, "points").iter().map(time).collect();
            assert!(times.windows(2).all(|pair| pair[0] < pair[1]), "{part}");
            assert!(times.iter().all(|t| instants.contains(t)), "{part}");
        }
    }
    // Each market line has a point at each of its deadlines.
    for found in array(&document, "marches") {
        let times: BTreeSet<u64> = array(found, "points").iter().map(time).collect();
        assert!((0..=20).all(|week| times.contains(&(week * WEEK_MS))));
    }
    // The world did change what the property is about.
    let shortage = series(&document, "marches", &[("station", FIRST), ("bien", 2)]);
    assert!(
        array(shortage, "points")
            .iter()
            .any(|p| int(p, "non_servie") > 0)
    );
    assert!(recount.gained < 0, "residents left");
    let purchase = (2 * WEEK + 5) * TICK_MS;
    for station in [FIRST, SECOND] {
        let found = series(&document, "caisses", &[("station", station)]);
        assert!(array(found, "points").iter().any(|p| time(p) == purchase));
    }
    let sold = series(&document, "marches", &[("station", FIRST), ("bien", 1)]);
    assert!(array(sold, "points").iter().any(|p| time(p) == purchase));
    // The recount agrees with the engine at the end.
    for (&station, &balance) in &recount.balances {
        let held = kernel.credit_balance(kernel::EntityId(station.unsigned_abs()));
        assert_eq!(held, Some(balance));
    }
    kernel.advance_to(20 * WEEK).expect("nothing is left to do");
}

// PH-T04 (section 3.2, PH-I3).
#[test]
fn ph_t04_every_fact_appears_once_in_order_with_its_station() {
    let (kernel, end_ms) = fictional_world("t04");
    let document = built(&kernel, end_ms);
    let written = array(&document, "faits");
    let facts: Vec<&kernel::Fact> = kernel.fact_log().iter().collect();
    assert_eq!(written.len(), facts.len());
    let cohorts: BTreeMap<i64, i64> = facts
        .iter()
        .filter(|fact| fact.fact_type() == "cohort.declared")
        .map(|fact| {
            (
                int(&fields_of(fact), "cohort"),
                int(&fields_of(fact), "station"),
            )
        })
        .collect();
    let mut seen: BTreeMap<&str, BTreeSet<Option<i64>>> = BTreeMap::new();
    let mut market_chain: BTreeMap<&str, i64> = BTreeMap::new();
    let mut population_chain: BTreeMap<&str, i64> = BTreeMap::new();
    for (entry, fact) in written.iter().zip(&facts) {
        assert_eq!(entry["type"], json!(fact.fact_type()));
        assert_eq!(time(entry), fact.tick() * TICK_MS);
        assert_eq!(entry["champs"], fields_of(fact), "{}", fact.id());
        let station = entry["station"].as_i64();
        let fields = fields_of(fact);
        seen.entry(fact.fact_type()).or_default().insert(station);
        // A market fact names its line, or answers a fact that does.
        if fact.fact_type().starts_with("market.") && fact.fact_type() != "market.good.defined" {
            let named = fields["station"].as_i64();
            let expected =
                named.unwrap_or_else(|| market_chain[fact.causation().expect("a cause")]);
            assert_eq!(station, Some(expected), "{}", fact.id());
            market_chain.insert(fact.id(), expected);
        }
        // A population fact names its cohort or its station, or answers a fact that does.
        if fact.fact_type().starts_with("cohort.") {
            let named = fields["cohort"].as_i64().map(|cohort| cohorts[&cohort]);
            let expected = named
                .or_else(|| fields["station"].as_i64())
                .unwrap_or_else(|| population_chain[fact.causation().expect("a cause")]);
            assert_eq!(station, Some(expected), "{}", fact.id());
            population_chain.insert(fact.id(), expected);
        }
    }
    // Every station, a purchase at the seller's, and facts that concern none.
    assert_eq!(
        seen["market.price.assessed"],
        BTreeSet::from([Some(FIRST), Some(COLONY), Some(SECOND)])
    );
    assert_eq!(
        seen["cargo.container.purchased"],
        BTreeSet::from([Some(FIRST)])
    );
    assert_eq!(seen["market.good.defined"], BTreeSet::from([None]));
    assert!(seen["place.creation.completed"].contains(&None));
    assert!(seen["place.creation.completed"].contains(&Some(SECOND)));
    assert_eq!(
        array(&document, "stations"),
        &vec![
            json!({"id": FIRST, "nom": "Relais des Quais"}),
            json!({"id": COLONY, "nom": "Les Serres d'Utopia"}),
            json!({"id": SECOND, "nom": "Quai d'essai"}),
        ]
    );
}

/// Runs the launcher on a case that must be refused: the message, and an output left as it was,
/// absent or not.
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

// PH-T05 (section 3.1).
#[test]
fn ph_t05_each_refusal_leaves_the_output_as_it_was() {
    let catalog = Catalog::french();
    // A duration no integer of world time can hold.
    let root = workspace("t05_duration");
    copy_data(&root);
    let expected = RunError::Duration.message(&catalog);
    assert_refused(&root, &["--weeks", &u64::MAX.to_string()], &expected);
    // The first duration beyond a signed count of milliseconds.
    let beyond = (i64::MAX.unsigned_abs() / WEEK_MS + 1).to_string();
    assert_refused(&root, &["--weeks", &beyond], &expected);

    // A world the loader refuses.
    let root = workspace("t05_world");
    copy_data(&root);
    change_rows(&root, "ligne_de_marche.json", |rows| {
        rows[0]["tenir_marche"] = json!(12_345);
    });
    let refusal = world::load(REGION, &world::Layout::under(&root)).expect_err("a refused world");
    let expected = RunError::World(refusal).message(&catalog);
    assert_refused(&root, &["--weeks", "1"], &expected);

    // A market refusal while time advances.
    let root = workspace("t05_advance");
    copy_data(&root);
    change_rows(&root, "ligne_de_marche.json", |rows| {
        rows[0]["stock_initial"] = json!(i64::MAX);
    });
    let mut kernel = world::load(REGION, &world::Layout::under(&root)).expect("the world loads");
    let reactions = kernel.advance_to(WEEK).expect("time advances");
    let expected = RunError::TimeAdvance {
        failures: reactions.errors.len(),
        refusals: reactions.refusals.len(),
    }
    .message(&catalog);
    assert_refused(&root, &["--weeks", "1"], &expected);

    // An output that cannot be written.
    let root = workspace("t05_output");
    copy_data(&root);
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
    assert!(!root.join("data/astronomy/map_history.json").exists());
}

/// Every text value of the data rows under a key that names something of the world.
fn identifiers() -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for directory in [
        "data/catalogue",
        "data/catalogue/modules",
        "data/catalogue/equipements",
        "data/catalogue/vaisseaux",
        "data/catalogue/prereglages",
        "data/monde-reference",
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
            // A table is an array of rows, a sheet a single object.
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
    found
}

// PH-T06 (PH-I4, PH-I5).
#[test]
fn ph_t06_the_launcher_names_nothing_of_the_world_and_writes_no_sentence() {
    let identifiers = identifiers();
    for known in ["textile", "Relais des Quais"] {
        assert!(identifiers.contains(known), "the guard must know {known}");
    }
    let sources = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for file in ["history.rs", "bin/prehistory.rs"] {
        let text = std::fs::read_to_string(sources.join(file)).expect("a source");
        let mut literals = 0;
        for line in text.lines() {
            let line = line.split("//").next().unwrap_or("");
            // The text of an assertion of the code is for its developer.
            if line.contains("expect(") || line.trim_start().starts_with('"') {
                continue;
            }
            for literal in line.split('"').skip(1).step_by(2) {
                literals += 1;
                assert!(!identifiers.contains(literal), "{file}: {literal}");
                assert!(!literal.contains(' '), "{file}: {literal}");
            }
        }
        assert!(literals > 0, "{file}");
    }
}

// PH-T13 (A12): the labels of the map for what the reference world records.
#[test]
fn ph_t13_every_category_type_and_designation_of_the_reference_world_has_its_label() {
    let mut kernel = world::load(REGION, &world::Layout::under(&repository())).expect("a world");
    kernel.advance_to(520 * WEEK).expect("time advances");
    let document = built(&kernel, 520 * WEEK_MS);
    let mut keys = BTreeSet::new();
    for fact in array(&document, "faits") {
        let kind = fact["type"].as_str().expect("a type");
        keys.insert(format!("fact.{kind}"));
        let (category, _) = kind.split_once('.').expect("a type of several words");
        keys.insert(format!("fact_category.{category}"));
    }
    for part in ["biens", "categories"] {
        for row in array(&document, part) {
            keys.insert(
                row["designation"]
                    .as_str()
                    .expect("a designation")
                    .to_owned(),
            );
        }
    }
    assert!(keys.len() > 60, "{} keys", keys.len());
    expect_labels(&keys);
}

// TB-T09 (A12): the labels of the map for the vessels of the reference world.
#[test]
fn tb_t09_every_vessel_identifier_of_the_reference_world_has_its_label() {
    let mut kernel = world::load(REGION, &world::Layout::under(&repository())).expect("a world");
    kernel.advance_to(WEEK).expect("time advances");
    let document = built(&kernel, WEEK_MS);
    let text = |value: &Value| value.as_str().expect("a text").to_owned();
    let mut keys = BTreeSet::new();
    for part in ["classes_vaisseau", "modules", "proprietes"] {
        for row in array(&document, part) {
            keys.insert(text(&row["designation"]));
            if part == "proprietes" {
                keys.insert(text(&row["unite"]));
            }
        }
    }
    for vessel in array(&document, "vaisseaux") {
        keys.insert(format!("flag.{}", text(&vessel["pavillon"])));
        for system in array(vessel, "systemes") {
            keys.insert(format!("system_category.{}", text(&system["categorie"])));
            for module in array(system, "modules") {
                keys.insert(format!("state.{}", text(&module["etat"])));
            }
        }
    }
    for kind in [
        "vessel_class.",
        "onboard_system.",
        "module.",
        "system_category.",
        "state.",
        "flag.",
    ] {
        assert!(
            keys.iter().any(|key| key.starts_with(kind)),
            "no {kind} key"
        );
    }
    expect_labels(&keys);
}

/// Every key has a text in the translation file of the map.
fn expect_labels(keys: &BTreeSet<String>) {
    let texts = std::fs::read_to_string(repository().join("tools/system_map/translations/fr.po"))
        .expect("the texts of the map");
    let labelled: BTreeSet<&str> = texts
        .split("\n\n")
        .filter_map(|entry| {
            let (id, text) = entry.trim().strip_prefix("msgid \"")?.split_once("\"\n")?;
            (text != "msgstr \"\"").then_some(id)
        })
        .collect();
    let missing: Vec<&String> = keys
        .iter()
        .filter(|k| !labelled.contains(k.as_str()))
        .collect();
    assert!(missing.is_empty(), "without a label: {missing:?}");
}

/// A source fact of the fictional world, injected by the world engine.
fn inject(kernel: &mut Kernel, tick: u64, name: &str, values: &[(&str, i64)]) {
    let fields = values
        .iter()
        .map(|&(name, value)| (name.to_owned(), value))
        .collect();
    let fact = TypeRef {
        name: name.to_owned(),
        version: 1,
    };
    kernel
        .inject_source_fact(tick, Emitter::WorldEngine, fact, fields)
        .unwrap_or_else(|refusal| panic!("{name} at {tick}: {refusal:?}"));
}

/// The vessel of the reference world.
const VESSEL: i64 = 5;
/// When the vessel leaves for the second station, and when it is there again at rest.
const DEPARTURE: u64 = 3 * WEEK - 60;
const AT_DOCK: u64 = 5 * WEEK + 7;

/// A fact to inject: its tick, its type and its fields.
type Step = (u64, &'static str, Vec<(&'static str, i64)>);

/// What is injected into the fictional world of twenty weeks to move the vessel: the departure,
/// then a refuelling and the unloading of what was bought, at the second station.
fn voyage() -> [Step; 3] {
    [
        (
            DEPARTURE,
            "vessel.destination.programmed",
            vec![
                ("vessel_id", VESSEL),
                ("destination", SECOND),
                ("acceleration", 1_000),
            ],
        ),
        (
            AT_DOCK,
            "vessel.refuel.completed",
            vec![("vessel_id", VESSEL), ("station", SECOND), ("quantity", 1)],
        ),
        (
            AT_DOCK + WEEK,
            "cargo.container.unloaded",
            vec![
                ("container", 38),
                ("station", SECOND),
                ("good", 1),
                ("quantity", 100),
            ],
        ),
    ]
}

/// Advances a kernel to `tick`, injecting on the way what of the voyage is not yet in it.
fn travel(kernel: &mut Kernel, done: &mut usize, tick: u64) {
    let steps = voyage();
    while let Some((at, name, values)) = steps.get(*done).filter(|step| step.0 <= tick) {
        inject(kernel, *at, name, values);
        *done += 1;
    }
    kernel.advance_to(tick).expect("time advances");
}

/// The fictional world of three weeks, with the vessel loaded by the purchase.
fn loaded_world(test: &str) -> Kernel {
    let root = workspace(&format!("fictional_{test}"));
    fictional_data(&root);
    let mut kernel = world::load(REGION, &world::Layout::under(&root)).expect("the world loads");
    kernel.advance_to(2 * WEEK + 5).expect("time advances");
    let mut market = Market::default();
    for fact in kernel.fact_log().iter() {
        market.apply(fact).expect("a recorded fact");
    }
    let price = market.line(FIRST, 1).expect("a line").price;
    let values = [
        ("container", 38),
        ("seller", FIRST),
        ("buyer", SECOND),
        ("good", 1),
        ("quantity", 100),
        ("unit_price", price),
    ];
    inject(
        &mut kernel,
        2 * WEEK + 5,
        "cargo.container.purchased",
        &values,
    );
    kernel
}

fn vessel_point_of(kernel: &Kernel, tick: u64) -> Value {
    let vessel = kernel::EntityId(VESSEL.unsigned_abs());
    let station = match kernel.vessel_state(vessel).expect("a vessel") {
        VesselState::Moored { station } => Some(station.0),
        _ => None,
    };
    let time = i64::try_from(tick * TICK_MS).expect("a time");
    let containers: Vec<Value> = (38..=41)
        .map(|id| {
            let container = kernel
                .cargo_container(kernel::EntityId(id))
                .expect("a container");
            let content = container.content();
            json!({
                "id": id,
                "bien": content.map(|c| c.good),
                "quantite": content.map_or(0, |c| c.quantity),
                "destinataire": content.map(|c| c.owner.0),
            })
        })
        .collect();
    json!({
        "station": station,
        // A course starting within the minute answers at its end.
        "carburant": kernel
            .fuel_on_board(vessel, time)
            .or_else(|_| {
                let end = time + i64::try_from(TICK_MS).expect("a time") - 1;
                kernel.fuel_on_board(vessel, end)
            })
            .expect("a tank"),
        "caissons": containers,
    })
}

// TB-T01 (specs/noyau/carte-tableau-de-bord.md, section 3.5, TB-I3).
#[test]
fn tb_t01_each_vessel_and_point_equal_what_the_kernel_gives() {
    let end = 8 * WEEK;
    let mut kernel = loaded_world("tb01");
    let mut done = 0;
    travel(&mut kernel, &mut done, end);
    assert_eq!(done, voyage().len());
    let document = built(&kernel, end * TICK_MS);

    let vessels = array(&document, "vaisseaux");
    assert_eq!(vessels.len(), 3);
    let found = &vessels[0];
    assert_eq!(int(found, "id"), VESSEL);
    let id = kernel::EntityId(VESSEL.unsigned_abs());
    // What the registration says.
    let registration = kernel
        .fact_log()
        .iter()
        .map(fields_of)
        .find(|f| f["vessel"] == json!(VESSEL) && f["permanent_identity"].is_string())
        .expect("a registration");
    for (written, recorded) in [
        ("nom", "name"),
        ("immatriculation", "permanent_identity"),
        ("classe", "vessel_class"),
        ("pavillon", "flag"),
    ] {
        assert_eq!(found[written], registration[recorded], "{written}");
    }
    let owner = &registration["owner"]["character"];
    let owner_name = kernel
        .fact_log()
        .iter()
        .map(fields_of)
        .find(|f| f["character"] == *owner && f["name"].is_string())
        .expect("the owner")["name"]
        .clone();
    assert_eq!(found["proprietaire"], owner_name);
    let systems = array(found, "systemes");
    let recorded = registration["systems"].as_array().expect("systems");
    assert_eq!(systems.len(), recorded.len());
    for (system, recorded) in systems.iter().zip(recorded) {
        assert_eq!(system["categorie"], recorded["category"]);
        let modules = array(system, "modules");
        let components = recorded["components"].as_array().expect("components");
        assert_eq!(modules.len(), components.len());
        for (module, component) in modules.iter().zip(components) {
            assert_eq!(module["id"], component["component"]);
            assert_eq!(module["modele"], component["onboard_system"]);
            assert_eq!(module["etat"], component["state"]);
        }
    }
    // What the kernel computes on the modules.
    let property = |name: &str| kernel.vessel_property(id, name).expect("a property");
    assert_eq!(int(found, "capacite_reservoir"), property("fuel_capacity"));
    assert_eq!(
        int(found, "capacite_caisson"),
        property("container_capacity")
    );
    let characteristics: BTreeMap<&str, i64> = array(found, "caracteristiques")
        .iter()
        .map(|c| {
            (
                c["propriete"].as_str().expect("a property"),
                int(c, "valeur"),
            )
        })
        .collect();
    let expected = ["fuel_flow"].map(|name| (name, property(name)));
    assert_eq!(characteristics, BTreeMap::from(expected));
    // Every station of a point is named.
    let stations: BTreeSet<i64> = array(&document, "stations")
        .iter()
        .map(|s| int(s, "id"))
        .collect();

    // A second kernel, advanced instant after instant, answers what each instant was.
    let points = array(found, "points");
    let instants: BTreeSet<u64> = kernel.fact_log().iter().map(|f| f.tick()).collect();
    let mut oracle = loaded_world("tb01_oracle");
    let mut done = 0;
    let mut checked = 0;
    for &tick in instants.iter().filter(|&&tick| tick >= 2 * WEEK + 5) {
        travel(&mut oracle, &mut done, tick);
        // A flight deadline within this minute bears its tick: it is part of that instant.
        let minute_end = i64::try_from((tick + 1) * TICK_MS).expect("a time") - 1;
        oracle
            .advance_interactive_to(minute_end)
            .expect("time advances");
        let t_ms = tick * TICK_MS;
        let point = points
            .iter()
            .rev()
            .find(|point| time(point) <= t_ms)
            .expect("a point");
        let mut held = point.clone();
        held.as_object_mut().expect("a point").remove("t_ms");
        assert_eq!(held, vessel_point_of(&oracle, tick), "at tick {tick}");
        checked += 1;
    }
    assert!(checked > 10, "{checked} instants");
    let times: Vec<u64> = points.iter().map(time).collect();
    assert_eq!(times[0], 0);
    assert!(times.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(times.iter().all(|t| instants.contains(&(t / TICK_MS))));
    // The world did change what the property is about: moorings, fuel and containers.
    let moorings: BTreeSet<Option<i64>> = points.iter().map(|p| p["station"].as_i64()).collect();
    assert_eq!(moorings, BTreeSet::from([None, Some(FIRST), Some(SECOND)]));
    assert!(moorings.iter().flatten().all(|id| stations.contains(id)));
    let fuel: BTreeSet<i64> = points.iter().map(|p| int(p, "carburant")).collect();
    assert!(fuel.len() > 3, "fuel burned and added: {fuel:?}");
    let loads: Vec<i64> = points
        .iter()
        .map(|p| int(&p["caissons"][0], "quantite"))
        .collect();
    assert_eq!(loads.first(), Some(&0));
    assert!(loads.contains(&100));
    assert_eq!(loads.last(), Some(&0));
}

fn reference_world() -> Kernel {
    world::load(REGION, &world::Layout::under(&repository())).expect("a world")
}

/// The flights of a history, by departure, with the vessel that flies each.
fn flights(document: &Value) -> Vec<(u64, &Value)> {
    let mut found: Vec<(u64, &Value)> = array(document, "vaisseaux")
        .iter()
        .flat_map(|vessel| {
            let id = int(vessel, "id").unsigned_abs();
            array(vessel, "vols").iter().map(move |flight| (id, flight))
        })
        .collect();
    found.sort_by_key(|(id, flight)| (int(flight, "depart_ms"), *id));
    found
}

/// A flight of a history ending at `end_ms` is what a kernel standing at its departure answers,
/// at each of its points.
fn check_flight(oracle: &mut Kernel, vessel: u64, flight: &Value, end_ms: u64) {
    let number = |name| int(flight, name);
    let departure = number("depart_ms");
    let tick = departure.unsigned_abs() / TICK_MS;
    oracle.advance_to(tick).expect("time advances");
    let id = kernel::EntityId(vessel);
    let at = |time| {
        oracle
            .flight_progress(id, time)
            .expect("a vessel")
            .expect("a flight")
    };
    let progress = at(departure);
    assert_eq!(
        *flight,
        json!({
            "depart_ms": progress.departure_ms,
            "bascule_ms": progress.switch_at_ms,
            "arrivee_ms": progress.arrival_ms,
            "fin_ms": progress.end_ms,
            "origine": progress.origin.0,
            "destination": progress.destination.0,
            "panne": progress.runs_dry,
            "point_depart": {
                "x_m": progress.departure_point.x_m,
                "y_m": progress.departure_point.y_m,
            },
            "point_arrivee": {
                "x_m": progress.arrival_point.x_m,
                "y_m": progress.arrival_point.y_m,
            },
            "points": flight["points"],
        })
    );
    // Sixteen equal intervals and the switch, up to the end of the history.
    let last = i64::try_from(end_ms).expect("a time");
    let length = progress.end_ms - progress.departure_ms;
    let mut times: BTreeSet<i64> = (0..=16)
        .map(|i| progress.departure_ms + length * i / 16)
        .collect();
    if progress.switch_at_ms <= progress.end_ms {
        times.insert(progress.switch_at_ms);
    }
    if progress.end_ms > last {
        times.retain(|&time| time <= last);
        times.insert(last);
    }
    let points = array(flight, "points");
    let written: Vec<i64> = points.iter().map(|point| int(point, "t_ms")).collect();
    assert_eq!(written, times.into_iter().collect::<Vec<i64>>());
    for point in points {
        let found = at(int(point, "t_ms"));
        assert_eq!(
            *point,
            json!({
                "t_ms": point["t_ms"],
                "x_m": found.position.x_m,
                "y_m": found.position.y_m,
                "vx_mm_s": found.velocity_mm_s.0,
                "vy_mm_s": found.velocity_mm_s.1,
            })
        );
    }
}

// VM-T02 (specs/noyau/carte-vaisseaux-en-mouvement.md, section 3.2, VM-I2).
#[test]
fn vm_t02_each_departure_gives_a_flight_whose_points_the_kernel_answers() {
    let end = 104 * WEEK;
    let mut kernel = reference_world();
    kernel.advance_to(end).expect("time advances");
    let document = built(&kernel, end * TICK_MS);
    let found = flights(&document);
    let mut oracle = reference_world();
    for &(vessel, flight) in &found {
        check_flight(&mut oracle, vessel, flight, end * TICK_MS);
    }
    // One flight for each departure: one for each end, and one for each vessel still flying.
    let ends = kernel
        .fact_log()
        .iter()
        .filter(|fact| fact.fact_type().starts_with("vessel.flight."))
        .count();
    let flying = array(&document, "vaisseaux")
        .iter()
        .filter(|vessel| {
            let id = kernel::EntityId(int(vessel, "id").unsigned_abs());
            matches!(kernel.vessel_state(id), Ok(VesselState::InFlight { .. }))
        })
        .count();
    assert_eq!(found.len(), ends + flying);
    assert!(found.len() > 20, "{} flights", found.len());
    // A history that ends during a flight.
    let (vessel, flight) = found[3];
    let cut = int(flight, "depart_ms").unsigned_abs() / TICK_MS + 3;
    assert!(int(flight, "fin_ms").unsigned_abs() > cut * TICK_MS);
    let mut kernel = reference_world();
    kernel.advance_to(cut).expect("time advances");
    let document = built(&kernel, cut * TICK_MS);
    let found = flights(&document);
    let &(id, last) = found.last().expect("a flight");
    assert_eq!((id, &last["depart_ms"]), (vessel, &flight["depart_ms"]));
    assert_eq!(
        array(last, "points").last().expect("a point")["t_ms"],
        json!(cut * TICK_MS)
    );
    check_flight(&mut reference_world(), id, last, cut * TICK_MS);
}

/// The fictional world where the vessel leaves with too little fuel, then is programmed again
/// while it drifts.
fn dry_world() -> (Kernel, u64) {
    let root = workspace("fictional_dry");
    fictional_data(&root);
    change_rows(&root, "plein_initial.json", |rows| {
        rows[0]["quantite"] = json!(50);
    });
    let mut kernel = world::load(REGION, &world::Layout::under(&root)).expect("the world loads");
    for (tick, destination) in [(WEEK, SECOND), (2 * WEEK, FIRST)] {
        kernel.advance_to(tick).expect("time advances");
        let values = [
            ("vessel_id", VESSEL),
            ("destination", destination),
            ("acceleration", 1_000),
        ];
        inject(&mut kernel, tick, "vessel.destination.programmed", &values);
    }
    kernel.advance_to(3 * WEEK).expect("time advances");
    (kernel, 3 * WEEK_MS)
}

/// Checks the vessel and the step of every fact against what the facts alone say, and returns
/// the kinds of the steps.
fn check_steps(kernel: &Kernel, end_ms: u64) -> BTreeSet<String> {
    let document = built(kernel, end_ms);
    let facts: Vec<&kernel::Fact> = kernel.fact_log().iter().collect();
    // The departures: the programmings that a flight end answers, and the last one of each
    // vessel still flying.
    let mut departures: BTreeSet<String> = facts
        .iter()
        .filter(|fact| fact.fact_type().starts_with("vessel.flight."))
        .map(|fact| fact.causation().expect("a cause").to_owned())
        .collect();
    let mut programmed = BTreeMap::new();
    for fact in &facts {
        if fact.fact_type() == "vessel.destination.programmed" {
            programmed.insert(int(&fields_of(fact), "vessel_id"), fact.id());
        }
    }
    for (vessel, id) in programmed {
        let state = kernel.vessel_state(kernel::EntityId(vessel.unsigned_abs()));
        if matches!(state, Ok(VesselState::InFlight { .. })) {
            departures.insert(id.to_owned());
        }
    }
    let mut components = BTreeMap::new();
    let mut holds = BTreeMap::new();
    let mut moorings = BTreeMap::new();
    let mut vessels: BTreeMap<&str, Option<i64>> = BTreeMap::new();
    let mut kinds = BTreeSet::new();
    let written = array(&document, "faits");
    assert_eq!(written.len(), facts.len());
    for (entry, fact) in written.iter().zip(&facts) {
        let f = fields_of(fact);
        if fact.fact_type() == "vessel.registration.completed" {
            let vessel = int(&f, "vessel");
            for system in f["systems"].as_array().expect("systems") {
                for component in array(system, "components") {
                    components.insert(int(component, "component"), vessel);
                }
            }
            for module in f["modules"].as_array().expect("modules") {
                components.insert(int(module, "installed_module"), vessel);
            }
            moorings.insert(vessel, f["moored_at"].as_i64());
        }
        if fact.fact_type() == "cargo.container.declared" {
            holds.insert(int(&f, "container"), int(&f, "hold_module"));
        }
        let named = ["vessel_id", "vessel", "original_vessel"]
            .into_iter()
            .find_map(|field| f[field].as_i64());
        let vessel = named
            .or_else(|| {
                let hold = holds.get(&f["container"].as_i64()?)?;
                components.get(hold).copied()
            })
            .or_else(|| vessels.get(fact.causation()?).copied().flatten());
        vessels.insert(fact.id(), vessel);
        assert_eq!(
            entry["vaisseau"],
            json!(vessel),
            "{} {}",
            fact.id(),
            fact.fact_type()
        );
        let at = |genre: &str, field: &str| json!({"genre": genre, "station": f[field]});
        let amount = |genre: &str| {
            let (station, quantity) = (&f["station"], &f["quantity"]);
            json!({"genre": genre, "station": station, "quantite": quantity})
        };
        let goods = |genre: &str, field: &str| {
            json!({
                "genre": genre,
                "station": f[field],
                "bien": f["good"],
                "quantite": f["quantity"],
            })
        };
        let expected = match fact.fact_type() {
            "vessel.destination.programmed" if departures.contains(fact.id()) => {
                let left = moorings[&int(&f, "vessel_id")];
                Some(json!({"genre": "depart", "station": left}))
            }
            "vessel.flight.arrived" => Some(at("arrivee", "station")),
            "vessel.docking.completed" => {
                moorings.insert(int(&f, "vessel_id"), f["station"].as_i64());
                Some(at("amarrage", "station"))
            }
            "cargo.container.unloaded" => Some(goods("dechargement", "station")),
            "cargo.container.purchased" => Some(goods("chargement", "seller")),
            "vessel.refuel.completed" => Some(amount("plein")),
            "vessel.flight.exhausted" => Some(json!({"genre": "panne", "station": null})),
            _ => None,
        };
        assert_eq!(entry.get("etape"), expected.as_ref(), "{}", fact.id());
        if let Some(step) = expected {
            assert!(vessel.is_some(), "a step without a vessel: {}", fact.id());
            kinds.insert(step["genre"].as_str().expect("a kind").to_owned());
        }
    }
    kinds
}

// VM-T03 (specs/noyau/carte-vaisseaux-en-mouvement.md, section 3.2).
#[test]
fn vm_t03_each_fact_has_its_vessel_and_the_steps_are_those_of_the_table() {
    let mut reference = reference_world();
    reference.advance_to(104 * WEEK).expect("time advances");
    let mut kinds = check_steps(&reference, 104 * WEEK_MS);

    let mut fictional = loaded_world("vm03");
    let mut done = 0;
    travel(&mut fictional, &mut done, 8 * WEEK);
    kinds.extend(check_steps(&fictional, 8 * WEEK_MS));

    let (dry, end_ms) = dry_world();
    let found = check_steps(&dry, end_ms);
    // One departure only: the programming of a drifting vessel starts no flight.
    assert_eq!(
        found,
        BTreeSet::from(["depart".to_owned(), "panne".to_owned()])
    );
    let document = built(&dry, end_ms);
    let found = flights(&document);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].1["panne"], json!(true));
    check_flight_of_dry_world(found[0].1);
    kinds.extend(["depart".to_owned(), "panne".to_owned()]);
    let all = [
        "amarrage",
        "arrivee",
        "chargement",
        "dechargement",
        "depart",
        "panne",
        "plein",
    ];
    assert_eq!(kinds, all.map(str::to_owned).into());
}

/// A dry flight stops at its last point, before the planned arrival.
fn check_flight_of_dry_world(flight: &Value) {
    let last = array(flight, "points").last().expect("a point");
    assert_eq!(last["t_ms"], flight["fin_ms"]);
    assert!(int(flight, "fin_ms") < int(flight, "arrivee_ms"));
}
