//! Acceptance tests: runs every `.feature` file under `tests/features/`.
//! Step definitions contain no game logic; they only call the public API
//! of the kernel (see docs/decisions/2026-11-22-workflow-gherkin.md).

use std::collections::BTreeMap;

use cucumber::{World as _, given, then, when};
use kernel::SubmitError;
use kernel::{EntityId, EntryContent, FactPayload, Intent, Kernel, MessageParams};

/// State shared by the steps of ONE scenario (a fresh one per scenario).
#[derive(Debug, cucumber::World)]
struct KernelWorld {
    kernel: Kernel,
    /// Test-side mapping from the names used in the scenarios to entity ids.
    ids: BTreeMap<String, EntityId>,
    next_id: u64,
    tick: u64,
    /// Number of entries of the logbook under test before the action.
    entries_before: usize,
    last_fact_id: Option<String>,
    last_error: Option<SubmitError>,
}

impl Default for KernelWorld {
    fn default() -> Self {
        KernelWorld {
            kernel: Kernel::new("r1"),
            ids: BTreeMap::new(),
            next_id: 1,
            tick: 100,
            entries_before: 0,
            last_fact_id: None,
            last_error: None,
        }
    }
}

impl KernelWorld {
    fn id_of(&mut self, name: &str) -> EntityId {
        if let Some(id) = self.ids.get(name) {
            return *id;
        }
        let id = EntityId(self.next_id);
        self.next_id += 1;
        self.ids.insert(name.to_string(), id);
        id
    }

    fn known_id(&self, name: &str) -> EntityId {
        *self
            .ids
            .get(name)
            .unwrap_or_else(|| panic!("unknown name {name}"))
    }

    fn submit_robot_entry(&mut self, robot: &str, vessel: &str, content: EntryContent) {
        let (robot, vessel) = (self.known_id(robot), self.known_id(vessel));
        self.entries_before = self.kernel.logbook_entries(vessel).count();
        let intent = Intent::RecordRobotEntry {
            robot,
            vessel,
            content,
        };
        match self.kernel.submit(self.tick, intent) {
            Ok(fact) => self.last_fact_id = Some(fact.id().to_string()),
            Err(error) => self.last_error = Some(error),
        }
    }

    /// The fact emitted by the action, after checking that its payload
    /// conforms to its schema in `schemas/facts/` (when one exists).
    fn last_fact(&self) -> &kernel::Fact {
        let id = self.last_fact_id.as_deref().expect("no fact was emitted");
        let fact = self
            .kernel
            .fact_log()
            .iter()
            .find(|f| f.id() == id)
            .expect("fact not in the log");
        assert_conforms_to_schema(fact);
        fact
    }
}

/// Validates the serialized payload of `fact` against
/// `schemas/facts/<type>.v<version>.schema.json` (JSON Schema 2020-12).
/// No schema file for this fact type: nothing to check.
fn assert_conforms_to_schema(fact: &kernel::Fact) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../../schemas/facts/{}.v{}.schema.json",
        fact.fact_type(),
        fact.payload().type_version()
    ));
    let Ok(text) = std::fs::read_to_string(&path) else {
        return;
    };
    let schema: serde_json::Value = serde_json::from_str(&text).expect("schema is not JSON");
    let validator = jsonschema::draft202012::new(&schema).expect("invalid schema");
    let instance = serde_json::to_value(fact.payload()).expect("payload not serializable");
    let errors: Vec<String> = validator
        .iter_errors(&instance)
        .map(|error| format!("{error} (at {})", error.instance_path()))
        .collect();
    assert!(
        errors.is_empty(),
        "fact {} does not conform to {}: {errors:?}\npayload: {instance}",
        fact.id(),
        path.display()
    );
}

/// "base=B1;tick=100" -> {base: B1, tick: 100}
fn parse_params(text: &str) -> MessageParams {
    text.split(';')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (key, value) = pair.split_once('=').expect("parameter must be key=value");
            (key.to_string(), value.to_string())
        })
        .collect()
}

#[given(expr = "le vaisseau {string} avec son capitaine {string} et son robot {string}")]
fn vessel_with_captain_and_robot(
    world: &mut KernelWorld,
    vessel: String,
    captain: String,
    robot: String,
) {
    world.id_of(&vessel);
    world.id_of(&captain);
    world.id_of(&robot);
}

/// A fact of the world, recorded by the world engine (never by an actor).
#[given(expr = "le décollage de {string} depuis {string} au tick {int} est enregistré")]
fn departure_is_recorded(world: &mut KernelWorld, vessel: String, base: String, tick: u64) {
    let vessel = world.id_of(&vessel);
    let payload = FactPayload::VesselDepartureOccurred { vessel, base };
    world
        .kernel
        .record_world_fact(tick, payload)
        .expect("the world fact must be recorded");
}

#[when(expr = "le robot {string} consigne le message {string} avec les paramètres {string}")]
fn robot_records_message(world: &mut KernelWorld, robot: String, message: String, params: String) {
    let content = EntryContent::Message {
        id: message,
        params: parse_params(&params),
    };
    world.submit_robot_entry(&robot, "Aube", content);
}

#[when(expr = "le robot {string} consigne le texte libre {string}")]
fn robot_records_free_text(world: &mut KernelWorld, robot: String, text: String) {
    world.submit_robot_entry(&robot, "Aube", EntryContent::FreeText(text));
}

#[then(expr = "le fait {string} est émis dans le journal de {string}")]
fn fact_emitted_in_logbook(world: &mut KernelWorld, fact_type: String, vessel: String) {
    assert!(
        world.last_error.is_none(),
        "intention rejected: {:?}",
        world.last_error
    );
    let vessel = world.known_id(&vessel);
    let fact = world.last_fact();
    assert_eq!(fact.fact_type(), fact_type);
    let FactPayload::LogbookEntryRecorded { logbook, .. } = fact.payload() else {
        panic!("not a logbook entry: {}", fact.fact_type());
    };
    assert_eq!(*logbook, vessel);
    assert_eq!(
        world.kernel.logbook_entries(vessel).count(),
        world.entries_before + 1
    );
}

#[then(expr = "l'entrée a pour auteur {string}")]
fn entry_has_author(world: &mut KernelWorld, author: String) {
    let FactPayload::LogbookEntryRecorded { author: actual, .. } = world.last_fact().payload()
    else {
        panic!("not a logbook entry");
    };
    let expected = world.known_id(&author);
    assert_eq!(*actual, expected);
}

#[then(expr = "l'intention est rejetée avec le motif {string}")]
fn intent_rejected(world: &mut KernelWorld, reason: String) {
    match world.last_error {
        Some(SubmitError::Rejected(actual)) => assert_eq!(actual.as_code(), reason),
        ref other => panic!("expected a rejection, got {other:?}"),
    }
}

#[then(expr = "le journal de {string} ne contient aucune nouvelle entrée")]
fn logbook_has_no_new_entry(world: &mut KernelWorld, vessel: String) {
    let vessel = world.known_id(&vessel);
    assert_eq!(
        world.kernel.logbook_entries(vessel).count(),
        world.entries_before
    );
}

/// Without `--tags`, the `@wip` rules are excluded so that `cargo test` is green;
/// `-- --tags '@wip'` measures the progress (docs/decisions/2026-11-22-workflow-gherkin.md, section 1).
#[tokio::main]
async fn main() {
    let mut cli = cucumber::cli::Opts::<_, _, _, cucumber::cli::Empty>::parsed();
    if cli.tags_filter.is_none() && cli.re_filter.is_none() {
        cli.tags_filter = Some("not @wip".parse().expect("valid tag expression"));
    }
    KernelWorld::cucumber()
        .fail_on_skipped()
        .with_cli(cli)
        .run_and_exit("tests/features")
        .await;
}
