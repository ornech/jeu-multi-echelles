//! Acceptance tests of the genesis: runs `genese_du_monde.feature`,
//! `comptes_du_monde_de_depart.feature` and `ravitaillement_du_monde_de_depart.feature`, kept
//! with the other
//! scenarios in `crates/kernel/tests/features/`. The kernel alone cannot develop the starting
//! world, so its scenarios run here, against `starting_world` and `world`; the kernel harness
//! leaves this file out. Step definitions contain no game logic: they change the starting
//! files, call the public functions of the genesis and read the rows and the kernel
//! (docs/decisions/2026-11-22-workflow-gherkin.md).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use cucumber::tag::Ext as _;
use cucumber::{World as _, given, then, when};
use kernel::{
    EntityId, FactPayload, Kernel, KernelSnapshot, Payload, SubmitError, TickDuration, VesselState,
    ZeroStateError,
};
use serde_json::Value;

mod commerce_steps;
mod container_steps;
mod contract_steps;
#[path = "common/empties.rs"]
mod empties;
mod handling_steps;
use world::{Layout, LoadError, Sources, audit_zero_state, build_zero_state, load_zero_state};

/// The directory of the features, relative to this crate, and the ones this harness runs.
const FEATURES: &str = "../kernel/tests/features";
const RUN_HERE: [&str; 9] = [
    "reception-et-paiement.feature",
    "boucle-du-contrat.feature",
    "manutention-et-chargement.feature",
    "conteneurs.feature",
    "comptoir_et_terminal_commercial.feature",
    "contractualisation.feature",
    "genese_du_monde.feature",
    "comptes_du_monde_de_depart.feature",
    "ravitaillement_du_monde_de_depart.feature",
];

/// The integer root of the draws of `starting_world` for each root named by the scenarios:
/// the root of the genesis tests (`specs/noyau/carte-monde-de-depart.md`, section 2.1).
fn starting_root(name: &str) -> u64 {
    match name {
        "r1" => 42,
        other => panic!("no starting root for {other}"),
    }
}

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn starting_files() -> starting_world::Sources {
    starting_world::Sources::read(
        &repo().join("data/monde-depart"),
        &repo().join("data/catalogue"),
    )
    .expect("the starting-world files")
}

fn data(name: &str) -> toml::Table {
    fs::read_to_string(repo().join("data/monde-depart").join(name))
        .expect("starting-world data")
        .parse()
        .expect("a TOML file")
}

fn catalogue(directory: &str) -> Vec<Value> {
    let mut files: Vec<PathBuf> = fs::read_dir(repo().join("data/catalogue").join(directory))
        .expect("a catalogue directory")
        .map(|entry| entry.expect("a catalogue file").path())
        .collect();
    files.sort();
    files
        .iter()
        .map(|p| serde_json::from_str(&fs::read_to_string(p).expect("a file")).expect("JSON"))
        .collect()
}

fn replace_once(text: &str, from: &str, to: &str) -> String {
    assert!(text.contains(from), "missing fixture: {from}");
    text.replacen(from, to, 1)
}

/// `text` with the value of its first `key = <integer>` replaced by `value`.
fn set_number(text: &str, key: &str, value: i64) -> String {
    let start = text.find(&format!("{key} = ")).expect("the key") + key.len() + 3;
    let end = start
        + text[start..]
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(text.len() - start);
    format!("{}{value}{}", &text[..start], &text[end..])
}

/// A word of the scenarios as an identifier of the files: accents removed, lower case,
/// spaces as underscores ("tir reçu" → "tir_recu", "neutralité" → "neutralite").
fn identifier(words: &str) -> String {
    words
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'â' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            ' ' | '\'' => '_',
            other => other,
        })
        .collect()
}

fn tables<'a>(t: &'a toml::Table, key: &str) -> Vec<&'a toml::Table> {
    t[key]
        .as_array()
        .expect("an array of tables")
        .iter()
        .map(|i| i.as_table().expect("a table"))
        .collect()
}

fn text<'a>(t: &'a toml::Table, key: &str) -> &'a str {
    t[key].as_str().expect("a string")
}

fn int(v: &Value) -> i64 {
    v.as_i64().expect("an integer")
}

/// A starting world created from the files: its rows, their sources, the kernel and the
/// snapshot of its zero state.
#[derive(Clone, Debug)]
struct Created {
    rows: starting_world::Rows,
    sources: Sources,
    kernel: Kernel,
    snapshot: KernelSnapshot,
}

fn create(files: &starting_world::Sources, region: &str) -> Result<Created, String> {
    let rows =
        starting_world::load(files, starting_root(region)).map_err(|e| e.reason.to_string())?;
    let sources = world::read_sources(&Layout::under(&repo()))
        .expect("the files are readable")
        .with_world_rows(rows.clone());
    let (kernel, snapshot) = load_zero_state(region, &sources).map_err(|e| reason(&e))?;
    Ok(Created {
        rows,
        sources,
        kernel,
        snapshot,
    })
}

/// The character each account controls, from the `controler` column of the characters.
fn controllers(rows: &starting_world::Rows) -> BTreeMap<String, i64> {
    rows["personnage"]
        .iter()
        .filter_map(|p| Some((p["controler"].as_str()?.to_string(), int(&p["id"]))))
        .collect()
}

/// The carrier of the one supply service of the rows.
fn carrier_of(rows: &starting_world::Rows) -> i64 {
    match rows["service_de_ravitaillement"].as_slice() {
        [service] => int(&service["vaisseau"]),
        other => panic!("one supply service expected, {} found", other.len()),
    }
}

/// The vessel class sheets of the catalogue.
fn vessel_classes() -> Vec<Value> {
    catalogue("vaisseaux")
}

/// Whether the preset of `class` installs a module that holds containers.
fn has_hold(class: &Value) -> bool {
    let property = catalogue_rows("convention_de_cargaison.json")[0]["capacite_de_caisson"]
        .as_str()
        .expect("a property")
        .to_string();
    let modules: BTreeMap<String, Value> = catalogue("modules")
        .into_iter()
        .map(|m| (m["id"].as_str().expect("an id").to_string(), m))
        .collect();
    catalogue("prereglages")
        .iter()
        .filter(|p| p["classe"] == class["id"])
        .flat_map(|p| p["modules"].as_array().cloned().unwrap_or_default())
        .any(|m| {
            m.as_str()
                .and_then(|m| modules.get(m))
                .is_some_and(|m| !m["proprietes"][&property].is_null())
        })
}

fn slots(class: &Value) -> i64 {
    int(&class["soute"]["caissons"])
}

/// Replaces the value of `key` in the first supply service.
fn set_supply_text(world: &mut GenesisWorld, key: &str, value: &str) {
    let supply = &world.files.supply;
    let start = supply.find(&format!("\n{key} = \"")).expect("the key") + key.len() + 5;
    let end = start + supply[start..].find('"').expect("a value");
    world.files.supply = format!("{}{value}{}", &supply[..start], &supply[end..]);
    world.changed = true;
}

fn reason(error: &LoadError) -> String {
    error.cause.id().to_string()
}

/// The world of the unchanged files, created once for the scenarios that only read it.
fn unchanged(region: &str) -> Created {
    static WORLD: OnceLock<Created> = OnceLock::new();
    assert_eq!(region, "r1", "one root is cached");
    WORLD
        .get_or_init(|| create(&starting_files(), "r1").expect("the starting world"))
        .clone()
}

#[derive(Debug, cucumber::World)]
struct GenesisWorld {
    files: starting_world::Sources,
    changed: bool,
    region: String,
    /// The kernel before any genesis, then the one the genesis returned.
    kernel: Kernel,
    created: Option<Created>,
    refusal: Option<String>,
    fingerprints: Vec<String>,
    /// For each world created by "deux fois", the character each account controls.
    controlled: Vec<BTreeMap<String, i64>>,
    /// For each world created by "deux fois", the carrier of the supply service.
    carriers: Vec<i64>,
    /// The sum of the balances of the accounts before the world advanced.
    balances_before: Option<i64>,
    audit: Option<Result<(), String>>,
    vessel: Option<(EntityId, EntityId, i64)>,
    facts_before: usize,
    commerce: commerce_steps::Commerce,
    contract: contract_steps::Contract,
    container: container_steps::Container,
    handling: handling_steps::Handling,
}

impl Default for GenesisWorld {
    fn default() -> Self {
        GenesisWorld {
            files: starting_files(),
            changed: false,
            region: "r1".to_string(),
            kernel: Kernel::new("r1"),
            created: None,
            refusal: None,
            fingerprints: Vec::new(),
            controlled: Vec::new(),
            carriers: Vec::new(),
            balances_before: None,
            audit: None,
            vessel: None,
            facts_before: 0,
            commerce: commerce_steps::Commerce::default(),
            contract: contract_steps::Contract::default(),
            container: container_steps::Container::default(),
            handling: handling_steps::Handling::default(),
        }
    }
}

impl GenesisWorld {
    fn created(&self) -> &Created {
        self.created.as_ref().expect("a created world")
    }

    fn rows(&self, table: &str) -> &[Value] {
        self.created()
            .rows
            .get(table)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    fn run_genesis(&mut self) {
        let result = if self.changed {
            create(&self.files, &self.region)
        } else {
            Ok(unchanged(&self.region))
        };
        match result {
            Ok(created) => {
                self.kernel = created.kernel.clone();
                self.created = Some(created);
            }
            Err(reason) => self.refusal = Some(reason),
        }
    }

    /// The organization row named after a state of `etats.toml` ("Tharsis" → "tharsis").
    fn state_organization(&self, short: &str) -> i64 {
        let states = data("etats.toml");
        let state = tables(&states, "etat")
            .into_iter()
            .find(|s| text(s, "id") == identifier(short))
            .unwrap_or_else(|| panic!("no state {short}"));
        self.organization_named(text(state, "nom"))
    }

    /// The id of the establishment named `name`, or whose name ends with it ("Kourou").
    fn place_named(&self, name: &str) -> i64 {
        self.rows("lieu")
            .iter()
            .filter(|l| !l["etablissement"].is_null())
            .find(|l| {
                l["nom"]
                    .as_str()
                    .is_some_and(|n| n == name || n.ends_with(name))
            })
            .map(|l| int(&l["id"]))
            .unwrap_or_else(|| panic!("no establishment {name}"))
    }

    /// The vessel row of the carrier of the one supply service.
    fn carrier(&self) -> &Value {
        let id = carrier_of(&self.created().rows);
        self.rows("vaisseau")
            .iter()
            .find(|v| int(&v["id"]) == id)
            .expect("the carrier row")
    }

    /// The accounts of the establishments, read from the kernel.
    /// The balances of the stations and of the organizations: the carriers of the world are
    /// paid by the first into the second.
    fn balances(&self) -> i64 {
        let stations = self.rows("caisse").iter().map(|c| &c["lieu"]);
        let organizations = self
            .rows("caisse_d_organisation")
            .iter()
            .map(|c| &c["organisation"]);
        stations
            .chain(organizations)
            .map(|holder| {
                let holder = EntityId(holder.as_u64().expect("an id"));
                self.kernel.credit_balance(holder).expect("an account")
            })
            .sum()
    }

    fn organization_named(&self, name: &str) -> i64 {
        self.rows("organisation")
            .iter()
            .find(|o| o["nom"] == name)
            .map(|o| int(&o["id"]))
            .unwrap_or_else(|| panic!("no organization {name}"))
    }
}

// ---------------------------------------------------------------- Given

/// Appends an account to the game file, in the situation `situation` of that file.
fn add_account(world: &mut GenesisWorld, account: &str, place: &str, situation: &str) {
    world.files.game.push_str(&format!(
        "\n[[compte]]\ncompte = \"{account}\"\netablissement = \"{place}\"\nsituation = \"{situation}\"\n"
    ));
    world.changed = true;
}

#[given(regex = r#"^un compte "(.+)" à quai à la (.+)$"#)]
fn account_at(world: &mut GenesisWorld, account: String, place: String) {
    add_account(world, &account, &place, "a_quai");
}

#[given(regex = r#"^un compte "(.+)" en attente près de la (.+)$"#)]
fn account_holding_at(world: &mut GenesisWorld, account: String, place: String) {
    add_account(world, &account, &place, "en_attente");
}

#[given(regex = r#"^un compte "(.+)" dans une situation inconnue à la (.+)$"#)]
fn account_in_unknown_situation(world: &mut GenesisWorld, account: String, place: String) {
    add_account(world, &account, &place, "ailleurs");
}

#[given(regex = r#"^un compte "(.+)" à un établissement où aucun vaisseau n'est à quai$"#)]
fn account_without_moored_vessel(world: &mut GenesisWorld, account: String) {
    let rows = unchanged(&world.region).rows;
    let moored: BTreeSet<i64> = rows["vaisseau"]
        .iter()
        .filter_map(|v| v["amarrer"].as_i64())
        .collect();
    let place = rows["lieu"]
        .iter()
        .find(|l| !l["etablissement"].is_null() && !moored.contains(&int(&l["id"])))
        .map(|l| l["nom"].as_str().expect("a name").to_string())
        .expect("an establishment without a moored vessel");
    account_at(world, account, place);
}

#[given("un fichier de la partie sans racine")]
fn game_without_root(world: &mut GenesisWorld) {
    let kept: Vec<&str> = world
        .files
        .game
        .lines()
        .filter(|line| !line.trim_start().starts_with("racine"))
        .collect();
    assert!(
        kept.len() < world.files.game.lines().count(),
        "missing fixture: racine"
    );
    world.files.game = kept.join("\n");
    world.changed = true;
}

#[given(expr = "un service de ravitaillement dont le premier établissement est {string}")]
fn supply_first_place(world: &mut GenesisWorld, place: String) {
    set_supply_text(world, "premier", &place);
}

#[given(expr = "un service de ravitaillement de classe {string}")]
fn supply_class(world: &mut GenesisWorld, class: String) {
    set_supply_text(world, "classe", &class);
}

#[given(
    "un service de ravitaillement d'une classe dont aucun vaisseau n'est à quai au premier établissement"
)]
fn supply_class_not_moored(world: &mut GenesisWorld) {
    let created = unchanged(&world.region);
    let first = data("ravitaillement.toml")["service"][0]["premier"]
        .as_str()
        .expect("a first establishment")
        .to_string();
    let place = created.rows["lieu"]
        .iter()
        .find(|l| l["nom"] == first.as_str())
        .map(|l| int(&l["id"]))
        .expect("the first establishment");
    let moored: BTreeSet<&str> = created.rows["vaisseau"]
        .iter()
        .filter(|v| v["amarrer"].as_i64() == Some(place))
        .filter_map(|v| v["etre_de_classe"].as_str())
        .collect();
    let class = vessel_classes()
        .into_iter()
        .find(|c| slots(c) > 0 && has_hold(c) && !moored.contains(c["id"].as_str().expect("an id")))
        .expect("a class with a hold and no vessel moored at the first establishment");
    set_supply_text(world, "classe", class["id"].as_str().expect("an id"));
}

#[given("un service de ravitaillement d'une classe sans place de caissons")]
fn supply_class_without_slots(world: &mut GenesisWorld) {
    let class = vessel_classes()
        .into_iter()
        .find(|c| slots(c) == 0)
        .expect("a class without container slots");
    set_supply_text(world, "classe", class["id"].as_str().expect("an id"));
}

#[given("un fichier de ravitaillement sans accélération")]
fn supply_without_acceleration(world: &mut GenesisWorld) {
    let kept: Vec<&str> = world
        .files
        .supply
        .lines()
        .filter(|line| !line.trim_start().starts_with("acceleration"))
        .collect();
    assert!(
        kept.len() < world.files.supply.lines().count(),
        "missing fixture: acceleration"
    );
    world.files.supply = kept.join("\n");
    world.changed = true;
}

#[given(expr = "les fichiers de départ et la racine de hasard {string}")]
fn files_and_root(world: &mut GenesisWorld, root: String) {
    world.kernel = Kernel::new(&root);
    world.region = root;
}

#[given(expr = "un monde de départ créé avec la racine de hasard {string}")]
fn created_with_root(world: &mut GenesisWorld, root: String) {
    files_and_root(world, root);
    world.run_genesis();
    assert!(world.refusal.is_none(), "{:?}", world.refusal);
}

#[given("un fichier de départ modifié depuis")]
fn changed_file(world: &mut GenesisWorld) {
    // An establishment no account names: the change must reach the zero state, not the game file.
    let places = &world.files.places;
    let at = places
        .match_indices("\nnom = \"")
        .map(|(i, m)| i + m.len())
        .find(|start| {
            let name = &places[*start..start + places[*start..].find('"').expect("a name")];
            let quoted = format!("\"{name}\"");
            !world.files.game.contains(&quoted) && !world.files.supply.contains(&quoted)
        })
        .expect("an establishment no account names");
    world.files.places = format!("{}Nouvelle {}", &places[..at], &places[at..]);
    world.changed = true;
}

#[given(expr = "des fichiers de départ dont les établissements totalisent {int} habitants")]
fn population_total(world: &mut GenesisWorld, total: i64) {
    world.files.places = set_number(&world.files.places, "total", total);
    world.changed = true;
}

#[given("un type d'organisation sans établissement de siège")]
fn type_without_seat(world: &mut GenesisWorld) {
    world.files.settlement = replace_once(
        &world.files.settlement,
        "sieges = {",
        "sieges = { zone_inconnue = 0,",
    );
    world.changed = true;
}

#[given("une station rattachée à un État qui n'existe pas")]
fn station_of_unknown_state(world: &mut GenesisWorld) {
    world.files.places = replace_once(&world.files.places, "\netat = \"", "\netat = \"inconnu-");
    world.changed = true;
}

#[given("deux vaisseaux de départ portant la même immatriculation")]
fn duplicate_registration(world: &mut GenesisWorld) {
    // Two navies with the same prefix number their first vessels alike.
    let states = data("etats.toml");
    let prefixes: Vec<&str> = tables(&states, "etat")
        .into_iter()
        .filter_map(|s| {
            s.get("marine_immatriculation")
                .and_then(toml::Value::as_str)
        })
        .collect();
    let from = format!("marine_immatriculation = \"{}\"", prefixes[1]);
    let to = format!("marine_immatriculation = \"{}\"", prefixes[0]);
    world.files.states = replace_once(&world.files.states, &from, &to);
    world.changed = true;
}

#[given(
    expr = "un établissement de {int} docks auquel la répartition de départ affecte {int} vaisseaux à quai"
)]
fn dock_overflow(world: &mut GenesisWorld, docks: i64, moored: i64) {
    // Every port gets the same number of docks, so that the occupied docks share out evenly.
    let places = data("lieux.toml");
    let mut text = world.files.places.clone();
    let mut ports = 0;
    for e in tables(&places, "etablissement") {
        if let Some(n) = e.get("docks").and_then(toml::Value::as_integer) {
            let block = format!("id = \"{}\"", text_id(e));
            let at = text.find(&block).expect("the establishment");
            let shift = text[at..].find("docks = ").expect("its docks");
            let line_end = at + shift + text[at + shift..].find('\n').unwrap_or(0);
            text.replace_range(at + shift..line_end, &format!("docks = {docks}"));
            assert!(n > 0);
            ports += 1;
        }
    }
    world.files.places = set_number(&text, "docks_occupes", moored * ports);
    world.changed = true;
}

fn text_id(t: &toml::Table) -> &str {
    text(t, "id")
}

#[given(
    expr = "une organisation de {int} membres qui possède un vaisseau dont aucune classe compatible n'a un équipage minimal de {int} ou moins"
)]
fn crew_too_small(world: &mut GenesisWorld, members: i64, minimum: i64) {
    assert_eq!(members, minimum);
    // The first type with vessels: its classes are those whose minimal crew exceeds `members`.
    let settlement = data("peuplement.toml");
    let kind = tables(&settlement, "type")
        .into_iter()
        .find(|t| t.get("vaisseaux_total").and_then(toml::Value::as_integer) > Some(0))
        .expect("a type with vessels");
    let too_large: Vec<String> = catalogue("vaisseaux")
        .into_iter()
        .filter(|c| int(&c["informations"]["equipage"]["minimum"]) > members)
        .map(|c| format!("\"{}\"", c["id"].as_str().expect("an id")))
        .collect();
    let block_at = world
        .files
        .settlement
        .find(&format!("id = \"{}\"", text(kind, "id")))
        .expect("the type");
    let (head, block) = world.files.settlement.split_at(block_at);
    let classes = format!(
        "classes = [{}]",
        kind["classes"]
            .as_array()
            .expect("classes")
            .iter()
            .map(|c| format!("\"{}\"", c.as_str().expect("a class")))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let block = replace_once(
        block,
        &classes,
        &format!("classes = [{}]", too_large.join(", ")),
    );
    let block = set_number(&block, "membres", members);
    // Its members in one trade of its profile.
    let start = block.find("metiers = {").expect("the trades");
    let end = start + block[start..].find('}').expect("the trades") + 1;
    let trade = kind["metiers"]
        .as_table()
        .expect("trades")
        .keys()
        .next()
        .expect("a trade");
    let block = format!(
        "{}metiers = {{ {trade} = {members} }}{}",
        &block[..start],
        &block[end..]
    );
    world.files.settlement = format!("{head}{block}");
    world.changed = true;
}

#[given("un équipage indépendant sans vaisseau")]
fn independent_crew_without_vessel(world: &mut GenesisWorld) {
    let settlement = data("peuplement.toml");
    let kind = tables(&settlement, "type")
        .into_iter()
        .find(|t| t.get("vaisseaux_total") == t.get("nombre") && t.get("nombre").is_some())
        .expect("a type of independent crews, one vessel each");
    let count = kind["nombre"].as_integer().expect("a count");
    let at = world
        .files
        .settlement
        .find(&format!("id = \"{}\"", text(kind, "id")))
        .expect("the type");
    let (head, block) = world.files.settlement.split_at(at);
    let block = set_number(block, "vaisseaux_total", count - 1);
    world.files.settlement = format!("{head}{block}");
    world.changed = true;
}

#[given("une liste de noms de personnages contenant un chiffre")]
fn names_with_digit(world: &mut GenesisWorld) {
    world.files.names = replace_once(&world.files.names, "prenoms = [", "prenoms = [\"Nom1\", ");
    world.changed = true;
}

/// Sets the attitude of one state towards another, adding it when the files have none.
fn set_attitude(world: &mut GenesisWorld, level: &str, from: &str, to: &str) {
    let (level, from, to) = (identifier(level), identifier(from), identifier(to));
    let pair = format!("de = \"{from}\"\nenvers = \"{to}\"\nniveau = \"");
    if let Some(at) = world.files.attitudes.find(&pair) {
        let start = at + pair.len();
        let end = start + world.files.attitudes[start..].find('"').expect("a level");
        world.files.attitudes.replace_range(start..end, &level);
    } else {
        world
            .files
            .attitudes
            .push_str(&format!("\n[[attitude]]\n{pair}{level}\"\n"));
    }
    world.changed = true;
}

#[given(regex = r"^une (\S+) de (\S+) envers (\S+) et une (\S+) de (\S+) envers (\S+)$")]
fn two_attitudes(
    world: &mut GenesisWorld,
    first: String,
    a: String,
    b: String,
    second: String,
    c: String,
    d: String,
) {
    set_attitude(world, &first, &a, &b);
    set_attitude(world, &second, &c, &d);
}

#[given(regex = r"^une attitude de (\S+) envers (\S+)$")]
fn attitude_towards(world: &mut GenesisWorld, from: String, to: String) {
    let levels = data("attitudes.toml");
    let level = levels["niveaux"].as_array().expect("levels")[0]
        .as_str()
        .expect("a level")
        .to_string();
    set_attitude(world, &level, &from, &to);
}

/// A rule of engagement written for one organization, under its name.
fn nominative_rule(
    world: &mut GenesisWorld,
    who: &str,
    posture: &str,
    condition: &str,
    target: Option<&str>,
) {
    let target = target.map_or(String::new(), |t| {
        format!("cible = \"{}\"\n", identifier(t))
    });
    world.files.families.push_str(&format!(
        "\n[[regle_nominative]]\norganisation = \"{who}\"\n{target}condition = \"{}\"\nposture = \"{}\"\nseuil = 100\n",
        identifier(condition),
        identifier(posture),
    ));
    world.changed = true;
}

#[given(regex = r"^une règle de la (.+) : riposter à un tir reçu, quelle que soit l'attitude$")]
fn rule_return_fire(world: &mut GenesisWorld, who: String) {
    nominative_rule(world, &who, "riposter", "tir reçu", None);
}

#[given(regex = r"^une règle de la (.+) : ouvrir le feu face à toute organisation en (\S+)$")]
fn rule_open_fire(world: &mut GenesisWorld, who: String, level: String) {
    nominative_rule(world, &who, "ouvrir le feu", "approche", Some(&level));
}

#[given("un vaisseau à quai de l'état zéro, à destination d'un autre établissement")]
fn moored_vessel_with_destination(world: &mut GenesisWorld) {
    let vessel = world
        .rows("vaisseau")
        .iter()
        .find(|v| v["amarrer"].is_u64())
        .expect("a moored vessel")
        .clone();
    let id = EntityId(vessel["id"].as_u64().expect("an id"));
    let station = int(&vessel["amarrer"]);
    // A destination the flight accepts: another establishment around the same centre.
    let destination = world
        .rows("lieu")
        .iter()
        .filter(|p| p["se_rattacher"].is_string())
        .map(|p| int(&p["id"]))
        .filter(|p| *p != station)
        .find(|d| {
            let mut trial = world.kernel.clone();
            program(&mut trial, id, *d, 1).is_ok()
        })
        .expect("a reachable establishment");
    world.vessel = Some((
        id,
        EntityId(u64::try_from(station).expect("an id")),
        destination,
    ));
}

fn program(
    kernel: &mut Kernel,
    vessel: EntityId,
    destination: i64,
    acceleration: i64,
) -> Result<kernel::Injection, SubmitError> {
    let mut fields = BTreeMap::new();
    fields.insert(
        "vessel_id".to_string(),
        i64::try_from(vessel.0).expect("an id"),
    );
    fields.insert("destination".to_string(), destination);
    fields.insert("acceleration".to_string(), acceleration);
    kernel.inject_source_fact(
        1,
        kernel::Emitter::WorldEngine,
        kernel::TypeRef {
            name: "vessel.destination.programmed".to_string(),
            version: 1,
        },
        fields,
    )
}

// ---------------------------------------------------------------- When

#[when("le monde de départ est créé")]
fn genesis(world: &mut GenesisWorld) {
    world.run_genesis();
}

#[when("le monde de départ est créé deux fois")]
fn genesis_twice(world: &mut GenesisWorld) {
    for _ in 0..2 {
        let created = create(&world.files, &world.region).expect("the starting world");
        world.fingerprints.push(checkpoint_hash(&created.kernel));
        world.controlled.push(controllers(&created.rows));
        world.carriers.push(carrier_of(&created.rows));
    }
}

#[when(regex = r"^le monde avance de (\d+) heures$")]
fn world_advances(world: &mut GenesisWorld, hours: u64) {
    world.balances_before = Some(world.balances());
    let tick = hours * 3_600_000 / TickDuration::REGION_DEFAULT_MS;
    world.kernel.advance_to(tick).expect("the world advances");
}

#[when("l'état zéro est vérifié avec les mêmes fichiers et la même racine")]
fn audit(world: &mut GenesisWorld) {
    let recorded = world.created().snapshot.state_hash().to_hex();
    let result = starting_world::load(&world.files, starting_root(&world.region))
        .map_err(|e| e.reason.to_string())
        .and_then(|rows| {
            let sources = world.created().sources.clone().with_world_rows(rows);
            audit_zero_state(&world.region, &sources, &recorded).map_err(|e| reason(&e))
        });
    world.audit = Some(result);
}

#[when("un état zéro est de nouveau importé")]
fn import_again(world: &mut GenesisWorld) {
    let (_, objects) = build_zero_state(&world.created().sources).expect("the objects");
    world.facts_before = world.kernel.fact_log().len();
    world.refusal = match world.kernel.import_zero_state(objects) {
        Ok(_) => None,
        Err(e) => Some(e.code().map_or_else(|| format!("{e:?}"), str::to_string)),
    };
    assert!(matches!(
        world.kernel.clone().import_zero_state(Vec::new()),
        Err(ZeroStateError::AlreadyInitialized)
    ));
}

#[when(regex = r"^sa destination est programmée à (\d+) mm/s²$")]
fn destination_programmed(world: &mut GenesisWorld, acceleration: i64) {
    let (vessel, _, destination) = world.vessel.expect("a vessel");
    // The engine processes scheduled world events before evaluating a command.
    // Establish the baseline after those events, at the command's own tick.
    world.kernel.advance_to(1).expect("the world advances");
    world.facts_before = world.kernel.fact_log().len();
    world.refusal = match program(&mut world.kernel, vessel, destination, acceleration) {
        Ok(_) => None,
        Err(SubmitError::Flight(refusal)) => Some(refusal.code().to_string()),
        Err(other) => panic!("{other:?}"),
    };
}

// ---------------------------------------------------------------- Then

#[then(regex = r"^un service de ravitaillement relie la (.+) et la (.+)$")]
fn service_links(world: &mut GenesisWorld, first: String, second: String) {
    let (first, second) = (world.place_named(&first), world.place_named(&second));
    let services = world.rows("service_de_ravitaillement");
    assert!(
        services
            .iter()
            .any(|s| int(&s["premier_lieu"]) == first && int(&s["second_lieu"]) == second),
        "{services:?}"
    );
}

#[then(
    regex = r#"^son cargo est un vaisseau de classe "(.+)" à quai à la (.+), au réservoir plein$"#
)]
fn carrier_moored(world: &mut GenesisWorld, class: String, place: String) {
    let carrier = world.carrier().clone();
    assert_eq!(carrier["etre_de_classe"], class.as_str());
    let id = EntityId(carrier["id"].as_u64().expect("an id"));
    let place = EntityId(world.place_named(&place).try_into().expect("an id"));
    assert_eq!(
        world.kernel.vessel_state(id),
        Ok(VesselState::Moored { station: place })
    );
    let preset = carrier["appliquer_prereglage"].as_str().expect("a preset");
    assert_eq!(
        world.kernel.fuel_on_board(id, 0),
        Ok(full_tanks_by_preset()[preset])
    );
}

/// The containers of the carrier, from the rows: those stored in one of its modules.
fn carrier_containers(world: &GenesisWorld) -> Vec<(EntityId, EntityId)> {
    let vessel = int(&world.carrier()["id"]);
    let modules: BTreeSet<i64> = world
        .rows("module_installe")
        .iter()
        .filter(|m| int(&m["equiper_vaisseau"]) == vessel)
        .map(|m| int(&m["id"]))
        .collect();
    world
        .rows("caisson")
        .iter()
        .filter(|c| modules.contains(&int(&c["ranger"])))
        .map(|c| {
            let id = |v: &Value| EntityId(v.as_u64().expect("an id"));
            (id(&c["id"]), id(&c["ranger"]))
        })
        .collect()
}

#[then(regex = r"^ce cargo a (\d+) caissons vides$")]
fn carrier_containers_empty(world: &mut GenesisWorld, count: usize) {
    let containers = carrier_containers(world);
    assert_eq!(containers.len(), count);
    for (container, hold) in containers {
        let held = world
            .kernel
            .cargo_container(container)
            .expect("a container");
        assert_eq!(held.hold(), Some(hold));
        assert_eq!(held.content(), None);
    }
}

#[then("aucun membre d'équipage de ce cargo n'est contrôlé par un compte")]
fn carrier_not_controlled(world: &mut GenesisWorld) {
    let vessel = int(&world.carrier()["id"]);
    let crew = world
        .rows("equipage")
        .iter()
        .find(|c| int(&c["exploiter"]) == vessel)
        .map(|c| int(&c["id"]))
        .expect("the crew of the carrier");
    let members: Vec<&Value> = world
        .rows("personnage")
        .iter()
        .filter(|p| int(&p["appartenir_equipage"]) == crew)
        .collect();
    assert!(!members.is_empty());
    assert!(members.iter().all(|p| p["controler"].is_null()));
}

#[then(regex = r"^la (.+) et la (.+) ont chacune au moins (\d+) lignes de marché et une caisse$")]
fn markets_and_accounts(world: &mut GenesisWorld, first: String, second: String, lines: usize) {
    for name in [first, second] {
        let place = world.place_named(&name);
        let held = world
            .rows("ligne_de_marche")
            .iter()
            .filter(|l| int(&l["tenir_marche"]) == place)
            .count();
        assert!(held >= lines, "{name}: {held}");
        let accounts = world
            .rows("caisse")
            .iter()
            .filter(|c| int(&c["lieu"]) == place)
            .count();
        assert_eq!(accounts, 1, "{name}");
        let id = EntityId(place.try_into().expect("an id"));
        assert!(world.kernel.credit_balance(id).is_some(), "{name}");
    }
}

#[then(regex = r"^la première échéance de ces lignes est à (\d+) ms$")]
fn first_deadline(world: &mut GenesisWorld, ms: i64) {
    let lines = world.rows("ligne_de_marche");
    assert!(!lines.is_empty());
    for line in lines {
        assert_eq!(int(&line["premiere_echeance"]), ms, "{line}");
    }
}

#[then("le cargo est le même dans les deux mondes")]
fn same_carrier(world: &mut GenesisWorld) {
    assert_eq!(world.carriers.len(), 2);
    assert_eq!(world.carriers[0], world.carriers[1]);
}

#[then(
    regex = r"^le cargo a chargé à (\S+) des caissons de biens consommés à (\S+) payés par sa caisse$"
)]
fn carrier_loaded(world: &mut GenesisWorld, seller: String, buyer: String) {
    let seller = world.place_named(&seller);
    let buyer = world.place_named(&buyer);
    let lines = world.rows("ligne_de_marche");
    let consumed: BTreeSet<&str> = lines
        .iter()
        .filter(|l| int(&l["tenir_marche"]) == buyer && int(&l["consommation_de_reference"]) > 0)
        .filter_map(|l| l["porter_sur_bien"].as_str())
        .collect();
    let consumed: BTreeSet<i64> = catalogue_rows("bien.json")
        .iter()
        .filter(|g| g["id"].as_str().is_some_and(|id| consumed.contains(id)))
        .map(|g| int(&g["code"]))
        .collect();
    let containers: BTreeSet<i64> = carrier_containers(world)
        .into_iter()
        .map(|(c, _)| i64::try_from(c.0).expect("an id"))
        .collect();
    let purchases: Vec<_> = world
        .kernel
        .fact_log()
        .facts()
        .iter()
        .filter_map(|f| match f.payload() {
            FactPayload::Declared(d) if d.fact.name == "cargo.container.purchased" => {
                Some(d.fields.clone())
            }
            _ => None,
        })
        .collect();
    assert!(!purchases.is_empty(), "no purchase");
    for fields in &purchases {
        assert!(containers.contains(&fields["container"]), "{fields:?}");
        assert_eq!(fields["seller"], seller, "{fields:?}");
        assert_eq!(fields["buyer"], buyer, "{fields:?}");
        assert!(consumed.contains(&fields["good"]), "{fields:?}");
    }
}

#[then(regex = r"^le cargo est en vol vers la (.+)$")]
fn carrier_in_flight(world: &mut GenesisWorld, place: String) {
    let id = EntityId(world.carrier()["id"].as_u64().expect("an id"));
    let destination = EntityId(world.place_named(&place).try_into().expect("an id"));
    match world.kernel.vessel_state(id) {
        Ok(VesselState::InFlight { destination: d, .. }) => assert_eq!(d, destination),
        other => panic!("{other:?}"),
    }
}

#[then("la somme des soldes des caisses est inchangée")]
fn balances_unchanged(world: &mut GenesisWorld) {
    assert_eq!(Some(world.balances()), world.balances_before);
}

fn checkpoint_hash(kernel: &Kernel) -> String {
    let facts = kernel.fact_log().facts();
    let checkpoint = facts
        .iter()
        .filter_map(|f| f.payload().as_checkpoint().map(|c| (f.tick(), c)))
        .find(|(tick, _)| *tick == 0)
        .expect("a checkpoint at tick 0");
    format!("{:?}", checkpoint.1.state_hash)
}

#[then("les deux points de contrôle du tick 0 portent la même empreinte")]
fn same_fingerprint(world: &mut GenesisWorld) {
    assert_eq!(world.fingerprints.len(), 2);
    assert_eq!(world.fingerprints[0], world.fingerprints[1]);
}

#[then("la vérification est acceptée")]
fn audit_accepted(world: &mut GenesisWorld) {
    assert_eq!(world.audit, Some(Ok(())));
}

#[then(expr = "la vérification est refusée avec le motif {string}")]
fn audit_refused(world: &mut GenesisWorld, reason: String) {
    assert_eq!(world.audit, Some(Err(reason)));
}

#[then(expr = "la genèse est refusée avec le motif {string}")]
fn genesis_refused(world: &mut GenesisWorld, reason: String) {
    assert_eq!(world.refusal.as_deref(), Some(reason.as_str()));
    assert!(world.created.is_none());
}

#[then(expr = "l'import est refusé avec le motif {string}")]
fn import_refused(world: &mut GenesisWorld, reason: String) {
    assert_eq!(world.refusal.as_deref(), Some(reason.as_str()));
    assert_eq!(world.kernel.fact_log().len(), world.facts_before);
}

#[then(
    expr = "le FactLog contient les faits de définition du catalogue puis un seul {string} au tick 0"
)]
fn definitions_then_checkpoint(world: &mut GenesisWorld, checkpoint: String) {
    let facts = world.kernel.fact_log().facts();
    let (last, before) = facts.split_last().expect("facts");
    assert_eq!(last.fact_type(), checkpoint);
    assert_eq!(last.tick(), 0);
    // The facts before it are those the catalogue defines, in their order.
    let (definitions, _) = build_zero_state(&world.created().sources).expect("the definitions");
    let expected: Vec<&str> = definitions.iter().map(|d| d.fact_type()).collect();
    let found: Vec<&str> = before.iter().map(|f| f.fact_type()).collect();
    assert!(!expected.is_empty());
    assert_eq!(found, expected);
}

#[then("le FactLog ne contient aucun fait de création")]
fn no_creation(world: &mut GenesisWorld) {
    assert!(
        world
            .kernel
            .fact_log()
            .facts()
            .iter()
            .all(|f| !f.payload().is_creation())
    );
}

#[then(expr = "l'état zéro contient {int} États, {int} marines et {int} organisations engendrées")]
fn organizations(world: &mut GenesisWorld, states: usize, navies: usize, generated: usize) {
    let files = data("etats.toml");
    let (state, navy) = (text(&files, "type_etat"), text(&files, "type_marine"));
    let count = |kind: &str| {
        world
            .rows("organisation")
            .iter()
            .filter(|o| o["type"] == kind)
            .count()
    };
    assert_eq!(count(state), states);
    assert_eq!(count(navy), navies);
    // The councils are named in the files, like the states: they are not generated.
    let councils = tables(&files, "conseil").len();
    assert_eq!(
        world.rows("organisation").len() - states - navies - councils,
        generated
    );
}

/// Places of the establishments, with their names.
fn establishment_ids(world: &GenesisWorld) -> Vec<(EntityId, String)> {
    world
        .rows("lieu")
        .iter()
        .filter(|p| p.get("etablissement").is_some())
        .map(|p| {
            (
                EntityId(p["id"].as_u64().expect("an id")),
                p["nom"].as_str().expect("a name").to_string(),
            )
        })
        .collect()
}

#[then(expr = "les personnages et les effectifs agrégés totalisent {int} habitants")]
fn everyone_counted(world: &mut GenesisWorld, total: i64) {
    let aggregated: i64 = establishment_ids(world)
        .iter()
        .map(|(id, _)| world.kernel.residents_of(*id))
        .sum();
    let characters = i64::try_from(world.rows("personnage").len()).expect("a count");
    assert_eq!(aggregated + characters, total);
}

#[then("aucun habitant n'est à la fois personnage et compté dans un effectif agrégé")]
fn counted_once(world: &mut GenesisWorld) {
    for member in world.rows("personnage") {
        let id = EntityId(member["id"].as_u64().expect("an id"));
        let place = world.kernel.location_of(id).expect("a place");
        assert_eq!(world.kernel.residents_of(place), 0, "{member}");
    }
}

#[then(regex = r"^(?:la |le |l')(.+) compte (\d+) habitants$")]
fn inhabitants(world: &mut GenesisWorld, name: String, count: i64) {
    let (id, _) = establishment_ids(world)
        .into_iter()
        .find(|(_, n)| n == &name)
        .unwrap_or_else(|| panic!("no establishment {name}"));
    assert_eq!(world.kernel.residents_of(id), count);
}

#[then(expr = "l'état zéro contient {int} établissements et {int} docks")]
fn establishments(world: &mut GenesisWorld, count: usize, docks: i64) {
    let rows: Vec<&Value> = world
        .rows("lieu")
        .iter()
        .filter(|p| p.get("etablissement").is_some())
        .collect();
    assert_eq!(rows.len(), count);
    let total: i64 = rows
        .iter()
        .filter_map(|p| p.get("nombre_de_docks").and_then(Value::as_i64))
        .sum();
    assert_eq!(total, docks);
}

#[then(expr = "aucun établissement ne s'appelle {string}")]
fn no_establishment_named(world: &mut GenesisWorld, name: String) {
    assert!(world.rows("lieu").iter().all(|p| p["nom"] != name.as_str()));
}

/// Class rows of the catalogue, by id.
fn classes() -> BTreeMap<String, Value> {
    catalogue("vaisseaux")
        .into_iter()
        .map(|c| (c["id"].as_str().expect("an id").to_string(), c))
        .collect()
}

#[then("chaque vaisseau a une classe et un préréglage du catalogue")]
fn class_and_preset(world: &mut GenesisWorld) {
    let classes = classes();
    let presets: BTreeSet<(String, String)> = catalogue("prereglages")
        .into_iter()
        .map(|p| {
            (
                p["classe"].as_str().expect("a class").to_string(),
                p["id"].as_str().expect("an id").to_string(),
            )
        })
        .collect();
    for v in world.rows("vaisseau") {
        let class = v["etre_de_classe"].as_str().expect("a class");
        assert!(classes.contains_key(class), "{v}");
        let preset = v["appliquer_prereglage"].as_str().expect("a preset");
        assert!(
            presets.contains(&(class.to_string(), preset.to_string())),
            "{v}"
        );
    }
}

#[then("chaque vaisseau a une immatriculation qu'aucun autre ne porte")]
fn unique_registrations(world: &mut GenesisWorld) {
    let mut seen = BTreeSet::new();
    for v in world.rows("vaisseau") {
        let registration = v["identite_permanente"].as_str().expect("a registration");
        assert!(!registration.is_empty());
        assert!(seen.insert(registration.to_string()), "{registration}");
    }
}

#[then(expr = "{int} vaisseaux sont à quai, au plus un par dock")]
fn moored(world: &mut GenesisWorld, count: usize) {
    let mut docks = BTreeSet::new();
    for v in world.rows("vaisseau") {
        let id = EntityId(v["id"].as_u64().expect("an id"));
        if let Some(station) = world.kernel.moored_at(id) {
            let dock = world.kernel.dock_of(id).expect("a dock");
            assert!(docks.insert((station, dock)), "{v}");
        }
    }
    assert_eq!(docks.len(), count);
}

#[then("les autres vaisseaux sont en attente près de l'établissement de leur propriétaire")]
fn holding_near_owner(world: &mut GenesisWorld) {
    let owners: BTreeMap<i64, &Value> = world
        .rows("organisation")
        .iter()
        .map(|o| (int(&o["id"]), o))
        .collect();
    let places = data("lieux.toml");
    let neighbours: BTreeMap<&str, &str> = tables(&places, "etablissement")
        .into_iter()
        .filter_map(|e| {
            e.get("voisin")
                .and_then(toml::Value::as_str)
                .map(|n| (text(e, "id"), n))
        })
        .collect();
    let establishment: BTreeMap<i64, &str> = world
        .rows("lieu")
        .iter()
        .filter_map(|p| p["etablissement"].as_str().map(|e| (int(&p["id"]), e)))
        .collect();
    let by_establishment: BTreeMap<&str, i64> =
        establishment.iter().map(|(id, e)| (*e, *id)).collect();
    for v in world.rows("vaisseau") {
        let id = EntityId(v["id"].as_u64().expect("an id"));
        if world.kernel.moored_at(id).is_some() {
            continue;
        }
        let owner = owners[&int(&v["posseder_par_organisation"])];
        let port = owner
            .get("sieger")
            .or_else(|| owner.get("attacher_au_port"))
            .map(int)
            .expect("a seat or a home port");
        let mut near = vec![port];
        if let Some(n) = neighbours.get(establishment[&port]) {
            near.push(by_establishment[n]);
        }
        match world.kernel.vessel_state(id) {
            Ok(VesselState::Holding { station }) => {
                assert!(
                    near.contains(&i64::try_from(station.0).expect("an id")),
                    "{v}"
                );
            }
            other => panic!("{v}: {other:?}"),
        }
    }
}

#[then("aucun vaisseau de classe non amarrable n'est à quai")]
fn undockable_not_moored(world: &mut GenesisWorld) {
    let classes = classes();
    for v in world.rows("vaisseau") {
        let class = &classes[v["etre_de_classe"].as_str().expect("a class")];
        if class["amarrable"] == false {
            assert!(
                world
                    .kernel
                    .moored_at(EntityId(v["id"].as_u64().expect("an id")))
                    .is_none()
            );
        }
    }
}

/// The full tank of each preset, from the catalogue.
fn full_tanks_by_preset() -> BTreeMap<String, i64> {
    let convention = catalogue_rows("convention_de_vol.json");
    let capacity = convention[0]["capacite_du_reservoir"]
        .as_str()
        .expect("a property");
    let equipment: BTreeMap<String, Value> = catalogue("equipements")
        .into_iter()
        .map(|e| (e["id"].as_str().expect("an id").to_string(), e))
        .collect();
    catalogue("prereglages")
        .into_iter()
        .map(|p| {
            let total: i64 = p["systemes"]
                .as_array()
                .expect("systems")
                .iter()
                .map(|s| {
                    equipment[s["systeme"].as_str().expect("a system")]["proprietes"][capacity]
                        .as_i64()
                        .unwrap_or(0)
                        * int(&s["quantite"])
                })
                .sum();
            (p["id"].as_str().expect("an id").to_string(), total)
        })
        .collect()
}

#[then("chaque vaisseau a son réservoir plein")]
fn full_tanks(world: &mut GenesisWorld) {
    let full = full_tanks_by_preset();
    for v in world.rows("vaisseau") {
        let preset = v["appliquer_prereglage"].as_str().expect("a preset");
        let id = EntityId(v["id"].as_u64().expect("an id"));
        assert!(full[preset] > 0, "{v}");
        assert_eq!(world.kernel.fuel_on_board(id, 0), Ok(full[preset]), "{v}");
    }
}

fn catalogue_rows(file: &str) -> Vec<Value> {
    serde_json::from_str(
        &fs::read_to_string(repo().join("data/catalogue").join(file)).expect("a catalogue file"),
    )
    .expect("JSON rows")
}

/// Members and trades of each organization, from the files: by type, and for the navies.
fn profiles(world: &GenesisWorld) -> BTreeMap<i64, (i64, BTreeSet<String>)> {
    let settlement = data("peuplement.toml");
    let states = data("etats.toml");
    let trades = |t: &toml::Table, key: &str| -> BTreeSet<String> {
        t[key].as_table().expect("trades").keys().cloned().collect()
    };
    let by_type: BTreeMap<&str, (i64, BTreeSet<String>)> = tables(&settlement, "type")
        .into_iter()
        .map(|t| {
            (
                text(t, "id"),
                (
                    t["membres"].as_integer().expect("members"),
                    trades(t, "metiers"),
                ),
            )
        })
        .collect();
    let navy_trades = trades(&states, "marine_metiers");
    let navies: BTreeMap<&str, _> = tables(&states, "etat")
        .into_iter()
        .filter_map(|s| {
            s.get("marine").and_then(toml::Value::as_str).map(|m| {
                let trades = match s.contains_key("marine_metiers") {
                    true => trades(s, "marine_metiers"),
                    false => navy_trades.clone(),
                };
                let members = s["marine_membres"].as_integer().expect("members");
                (m, (members, trades))
            })
        })
        .collect();
    world
        .rows("organisation")
        .iter()
        .filter_map(|o| {
            let name = o["nom"].as_str().expect("a name");
            let kind = o["type"].as_str().expect("a type");
            let profile = match navies.get(name) {
                Some(navy) => Some(navy.clone()),
                None => by_type.get(kind).cloned(),
            };
            profile.map(|p| (int(&o["id"]), p))
        })
        .collect()
}

#[then(
    "chaque vaisseau a une classe dont l'équipage minimal ne dépasse pas l'effectif de son organisation"
)]
fn class_fits_organization(world: &mut GenesisWorld) {
    let classes = classes();
    let profiles = profiles(world);
    for v in world.rows("vaisseau") {
        let minimum = int(
            &classes[v["etre_de_classe"].as_str().expect("a class")]["informations"]["equipage"]["minimum"],
        );
        // The vessel of a played character is manned by the organization its crew serves.
        let organization = v["posseder_par_organisation"].as_i64().unwrap_or_else(|| {
            let crew = world.rows("equipage").iter();
            let mut crew = crew.filter(|crew| crew["exploiter"] == v["id"]);
            int(&crew.next().expect("a crew")["preter_allegeance_equipage"])
        });
        let (members, _) = &profiles[&organization];
        assert!(minimum <= *members, "{v}");
    }
}

/// The class ids named by the scenario ("Copernic" → "copernic").
fn class_ids(names: &[&str]) -> Vec<String> {
    let classes = classes();
    names
        .iter()
        .map(|n| {
            let id = identifier(n);
            assert!(classes.contains_key(&id), "no class {n}");
            id
        })
        .collect()
}

/// The state each organization answers to: a state itself, or the state of its navy.
fn state_of(world: &GenesisWorld) -> BTreeMap<i64, i64> {
    let states = data("etats.toml");
    let mut found = BTreeMap::new();
    for s in tables(&states, "etat") {
        let state = world.organization_named(text(s, "nom"));
        found.insert(state, state);
        if let Some(navy) = s.get("marine").and_then(toml::Value::as_str) {
            found.insert(world.organization_named(navy), state);
        }
    }
    found
}

#[then(
    regex = r"^aucun État n'a plus de (\d+) vaisseaux des classes (\S+) et (\S+), marine comprise$"
)]
fn capped(world: &mut GenesisWorld, cap: usize, first: String, second: String) {
    let capped = class_ids(&[&first, &second]);
    let state_of = state_of(world);
    let mut count: BTreeMap<i64, usize> = BTreeMap::new();
    for v in world.rows("vaisseau") {
        if capped.iter().any(|c| v["etre_de_classe"] == c.as_str())
            && let Some(state) = state_of.get(&int(&v["posseder_par_organisation"]))
        {
            *count.entry(*state).or_insert(0) += 1;
        }
    }
    assert!(count.values().all(|n| *n <= cap), "{count:?}");
}

#[then(regex = r"^seuls des États et leurs marines possèdent un (\S+)$")]
fn reserved(world: &mut GenesisWorld, class: String) {
    let class = &class_ids(&[&class])[0];
    let state_of = state_of(world);
    let owners: Vec<i64> = world
        .rows("vaisseau")
        .iter()
        .filter(|v| v["etre_de_classe"] == class.as_str())
        .map(|v| int(&v["posseder_par_organisation"]))
        .collect();
    assert!(!owners.is_empty());
    assert!(owners.iter().all(|o| state_of.contains_key(o)));
}

#[then(expr = "les équipages totalisent {int} personnages")]
fn crew_total(world: &mut GenesisWorld, total: usize) {
    assert_eq!(world.rows("personnage").len(), total);
}

/// Members of each crew row.
fn crew_sizes(world: &GenesisWorld) -> BTreeMap<i64, i64> {
    let mut sizes = BTreeMap::new();
    for member in world.rows("personnage") {
        *sizes
            .entry(int(&member["appartenir_equipage"]))
            .or_insert(0) += 1;
    }
    sizes
}

#[then("chaque vaisseau a un équipage entre le minimum et le maximum de sa classe")]
fn crews_within_class(world: &mut GenesisWorld) {
    let classes = classes();
    let sizes = crew_sizes(world);
    let crew_of: BTreeMap<i64, i64> = world
        .rows("equipage")
        .iter()
        .map(|c| (int(&c["exploiter"]), int(&c["id"])))
        .collect();
    for v in world.rows("vaisseau") {
        let crew =
            classes[v["etre_de_classe"].as_str().expect("a class")]["informations"]["equipage"]
                .clone();
        let n = sizes[&crew_of[&int(&v["id"])]];
        assert!(
            int(&crew["minimum"]) <= n && n <= int(&crew["maximum"]),
            "{v}: {n}"
        );
    }
}

#[then(regex = r"^chaque (.+) a (\d+) membres$")]
fn crews_of_type(world: &mut GenesisWorld, kind: String, members: i64) {
    let kind = identifier(&kind);
    let sizes = crew_sizes(world);
    let of_kind: BTreeSet<i64> = world
        .rows("organisation")
        .iter()
        .filter(|o| o["type"] == kind.as_str())
        .map(|o| int(&o["id"]))
        .collect();
    let crews: Vec<i64> = world
        .rows("equipage")
        .iter()
        .filter(|c| of_kind.contains(&int(&c["preter_allegeance_equipage"])))
        .map(|c| int(&c["id"]))
        .collect();
    assert_eq!(crews.len(), of_kind.len());
    assert!(crews.iter().all(|c| sizes[c] == members));
}

#[then("chaque membre d'équipage a un métier du profil de son organisation et un nom sans chiffre")]
fn trades_and_names(world: &mut GenesisWorld) {
    let profiles = profiles(world);
    let allegiance: BTreeMap<i64, i64> = world
        .rows("equipage")
        .iter()
        .map(|c| (int(&c["id"]), int(&c["preter_allegeance_equipage"])))
        .collect();
    for member in world.rows("personnage") {
        let organization = allegiance[&int(&member["appartenir_equipage"])];
        let trade = member["metier"].as_str().expect("a trade");
        assert!(profiles[&organization].1.contains(trade), "{member}");
        let name = member["nom"].as_str().expect("a name");
        assert!(
            !name.is_empty() && !name.chars().any(char::is_numeric),
            "{member}"
        );
    }
}

#[then("chaque membre d'équipage se trouve dans le lieu de son vaisseau")]
fn members_aboard(world: &mut GenesisWorld) {
    let vessel_of: BTreeMap<i64, i64> = world
        .rows("equipage")
        .iter()
        .map(|c| (int(&c["id"]), int(&c["exploiter"])))
        .collect();
    let place_of: BTreeMap<i64, i64> = world
        .rows("vaisseau")
        .iter()
        .map(|v| (int(&v["id"]), int(&v["constituer_lieu"])))
        .collect();
    for member in world.rows("personnage") {
        let place = place_of[&vessel_of[&int(&member["appartenir_equipage"])]];
        let id = EntityId(member["id"].as_u64().expect("an id"));
        assert_eq!(int(&member["se_trouver_personnage"]), place);
        assert_eq!(
            world.kernel.location_of(id),
            Some(EntityId(u64::try_from(place).expect("an id")))
        );
    }
}

#[then(regex = r#"^l'attitude de (\S+) envers (\S+) est "([^"]*)"$"#)]
fn attitude_is(world: &mut GenesisWorld, from: String, to: String, level: String) {
    let (from, to) = (
        world.state_organization(&from),
        world.state_organization(&to),
    );
    let found = world
        .rows("etre_envers")
        .iter()
        .find(|a| int(&a["de"]) == from && int(&a["envers"]) == to)
        .expect("an attitude");
    assert_eq!(found["niveau"], identifier(&level).as_str());
}

#[then(expr = "aucune attitude n'est {string}")]
fn no_attitude(world: &mut GenesisWorld, level: String) {
    let level = identifier(&level);
    assert!(
        world
            .rows("etre_envers")
            .iter()
            .all(|a| a["niveau"] != level.as_str())
    );
}

#[then("la règle d'engagement est posée")]
fn rule_set(world: &mut GenesisWorld) {
    assert!(world.refusal.is_none(), "{:?}", world.refusal);
    let rules = world.files.families.parse::<toml::Table>().expect("TOML");
    let added = tables(&rules, "regle_nominative")
        .pop()
        .expect("the rule")
        .clone();
    let who = world.organization_named(text(&added, "organisation"));
    assert!(world.rows("regle_d_engagement").iter().any(|r| {
        int(&r["porter_regle_d_engagement"]) == who
            && r["posture"] == text(&added, "posture")
            && r["condition"] == text(&added, "condition")
            && r.get("attitude_visee").is_none()
    }));
}

#[then("le noyau ne contient aucun objet du monde")]
fn kernel_without_objects(world: &mut GenesisWorld) {
    assert!(world.created.is_none());
    assert!(
        world
            .kernel
            .fact_log()
            .facts()
            .iter()
            .all(|f| f.payload().is_definition())
    );
}

/// The character `account` controls in the created world, checked in the rows and in the kernel.
fn controlled_by(world: &GenesisWorld, account: &str) -> i64 {
    let character = *controllers(&world.created().rows)
        .get(account)
        .unwrap_or_else(|| panic!("no character for {account}"));
    assert_eq!(
        world.kernel.controlled_character(account),
        Some(EntityId(u64::try_from(character).expect("an id")))
    );
    character
}

#[then(
    regex = r#"^le compte "(.+)" contrôle un membre d'équipage d'un vaisseau à quai à la (.+)$"#
)]
fn controls_moored_member(world: &mut GenesisWorld, account: String, place: String) {
    controls_member(world, &account, &place, "amarrer");
}

#[then(
    regex = r#"^le compte "(.+)" contrôle un membre d'équipage d'un vaisseau en attente près de la (.+)$"#
)]
fn controls_holding_member(world: &mut GenesisWorld, account: String, place: String) {
    controls_member(world, &account, &place, "attendre");
}

/// The member controlled by `account` belongs to a vessel whose column `column` (`amarrer` or
/// `attendre`) names `place`.
fn controls_member(world: &mut GenesisWorld, account: &str, place: &str, column: &str) {
    let character = controlled_by(world, account);
    let find = |table: &str, key: &str, value: i64| -> Value {
        world
            .rows(table)
            .iter()
            .find(|r| r[key].as_i64() == Some(value))
            .unwrap_or_else(|| panic!("no {table} with {key} = {value}"))
            .clone()
    };
    let member = find("personnage", "id", character);
    let crew = find("equipage", "id", int(&member["appartenir_equipage"]));
    let vessel = find("vaisseau", "id", int(&crew["exploiter"]));
    let station = find("lieu", "id", int(&vessel[column]));
    assert_eq!(station["nom"], place);
}

#[then(regex = r#"^le compte "(.+)" contrôle le même personnage dans les deux mondes$"#)]
fn same_character(world: &mut GenesisWorld, account: String) {
    assert_eq!(world.controlled.len(), 2);
    let first = world.controlled[0].get(&account).expect("a character");
    assert_eq!(world.controlled[1].get(&account), Some(first));
}

#[then(regex = r#"^les comptes "(.+)" et "(.+)" contrôlent deux personnages distincts$"#)]
fn distinct_characters(world: &mut GenesisWorld, first: String, second: String) {
    assert_ne!(controlled_by(world, &first), controlled_by(world, &second));
}

#[then("le FactLog est vide")]
fn empty_log(world: &mut GenesisWorld) {
    assert!(world.kernel.fact_log().is_empty());
}

#[then("ce vaisseau est en vol vers cet établissement")]
fn in_flight(world: &mut GenesisWorld) {
    let (vessel, station, destination) = world.vessel.expect("a vessel");
    assert_eq!(world.refusal, None);
    assert_eq!(
        world.kernel.vessel_state(vessel),
        Ok(VesselState::InFlight {
            origin: station,
            destination: EntityId(u64::try_from(destination).expect("an id")),
        })
    );
}

#[then("le fait de départ est dans le FactLog après le point de contrôle du tick 0")]
fn departure_after_checkpoint(world: &mut GenesisWorld) {
    let facts = world.kernel.fact_log().facts();
    let checkpoint = facts
        .iter()
        .position(|f| f.payload().as_checkpoint().is_some())
        .expect("the checkpoint");
    assert!(checkpoint < world.facts_before);
    assert!(facts[checkpoint + 1..].iter().all(|f| f.tick() > 0));
    assert!(facts[world.facts_before..].iter().any(|f| matches!(
        f.payload(),
        FactPayload::Declared(declared) if declared.fact.name == "vessel.destination.programmed"
    )));
}

#[then(expr = "la programmation est refusée avec le motif {string}")]
fn programming_refused(world: &mut GenesisWorld, reason: String) {
    assert_eq!(world.refusal.as_deref(), Some(reason.as_str()));
    assert_eq!(world.kernel.fact_log().len(), world.facts_before);
}

#[then("ce vaisseau est toujours à quai")]
fn still_moored(world: &mut GenesisWorld) {
    let (vessel, station, _) = world.vessel.expect("a vessel");
    assert_eq!(world.kernel.moored_at(vessel), Some(station));
}

/// Without `--tags`, the `@wip` rules are excluded so that `cargo test` is green;
/// `-- --tags '@wip'` measures the progress (docs/decisions/2026-11-22-workflow-gherkin.md).
fn main() {
    // Cucumber's debug futures carry the combined scenario state by value.
    // Run the acceptance harness on its own stack, independent of the shell limit.
    std::thread::Builder::new()
        .name("world-acceptance".into())
        .stack_size(32 * 1024 * 1024)
        .spawn(run_acceptance)
        .expect("start world acceptance harness")
        .join()
        .expect("world acceptance harness completed");
}

#[tokio::main]
async fn run_acceptance() {
    let mut cli = cucumber::cli::Opts::<_, _, _, cucumber::cli::Empty>::parsed();
    // The tag filter is applied here, with the files of the other harnesses left out: a filter
    // given to cucumber would replace the one below.
    let tags = cli.tags_filter.take().or_else(|| {
        cli.re_filter
            .is_none()
            .then(|| "not @wip".parse().expect("valid tag expression"))
    });
    GenesisWorld::cucumber()
        .fail_on_skipped()
        .with_cli(cli)
        .filter_run_and_exit(FEATURES, move |feature, rule, scenario| {
            let here = feature
                .path
                .as_ref()
                .and_then(|p| p.file_name())
                .is_some_and(|name| RUN_HERE.iter().any(|file| name == *file));
            here && tags.as_ref().is_none_or(|tags| {
                tags.eval(
                    feature
                        .tags
                        .iter()
                        .chain(rule.iter().flat_map(|r| &r.tags))
                        .chain(scenario.tags.iter()),
                )
            })
        })
        .await;
}
