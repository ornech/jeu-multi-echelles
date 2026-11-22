//! Acceptance tests: runs every `.feature` file under `tests/features/`.
//! Step definitions contain no game logic; they only call the public API
//! of the kernel (see docs/decisions/2026-11-22-workflow-gherkin.md).

use std::collections::BTreeMap;

use cucumber::{World as _, given, then, when};
use kernel::{EntityId, FactPayload, Kernel};

/// State shared by the steps of ONE scenario (a fresh one per scenario).
#[derive(Debug, cucumber::World)]
struct KernelWorld {
    kernel: Kernel,
    /// Test-side mapping from the names used in the scenarios to entity ids.
    ids: BTreeMap<String, EntityId>,
    next_id: u64,
    tick: u64,
    /// Identifier of the last world fact recorded (the cause to look for).
    cause_id: Option<String>,
}

impl Default for KernelWorld {
    fn default() -> Self {
        KernelWorld {
            kernel: Kernel::new("r1"),
            ids: BTreeMap::new(),
            next_id: 1,
            tick: 100,
            cause_id: None,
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

#[given(expr = "le vaisseau {string} avec son capitaine {string} et son robot {string}")]
fn vessel_with_captain_and_robot(
    world: &mut KernelWorld,
    vessel: String,
    captain: String,
    robot: String,
) {
    let vessel = world.id_of(&vessel);
    world.id_of(&captain);
    let robot = world.id_of(&robot);
    world.kernel.assign_robot(vessel, robot);
}

/// A fact of the world, recorded by the world engine (never by an actor).
/// The robot of the vessel then reacts by its protocol.
#[when(expr = "le fait {string} est enregistré pour {string}")]
fn world_fact_is_recorded(world: &mut KernelWorld, fact_type: String, vessel: String) {
    assert_eq!(
        fact_type, "vessel.departure.occurred",
        "unsupported fact type"
    );
    let vessel = world.known_id(&vessel);
    let payload = FactPayload::VesselDepartureOccurred {
        vessel,
        base: "B1".to_string(),
    };
    let fact = world
        .kernel
        .record_world_fact(world.tick, payload)
        .expect("the world fact must be recorded");
    world.cause_id = Some(fact.id().to_string());
}

#[then(
    expr = "le fait {string} est émis avec l'auteur {string}, le message {string}, ses paramètres et la causalité vers le fait de décollage"
)]
fn entry_emitted_by_the_robot(
    world: &mut KernelWorld,
    fact_type: String,
    author: String,
    message: String,
) {
    let author = world.known_id(&author);
    let cause = world.cause_id.clone().expect("no departure recorded");
    let entry = world
        .kernel
        .fact_log()
        .iter()
        .find(|f| f.causation() == Some(cause.as_str()))
        .expect("no fact caused by the departure");
    assert_conforms_to_schema(entry);
    assert_eq!(entry.fact_type(), fact_type);
    assert_eq!(entry.executor(), Some(author));
    let FactPayload::LogbookEntryRecorded {
        author: actual,
        message_id,
        params,
        ..
    } = entry.payload()
    else {
        panic!("not a logbook entry");
    };
    assert_eq!(*actual, author);
    assert_eq!(*message_id, message);
    // The parameters come from the departure fact: its base and its tick.
    assert_eq!(params.get("base").map(String::as_str), Some("B1"));
    assert_eq!(params.get("tick"), Some(&world.tick.to_string()));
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
