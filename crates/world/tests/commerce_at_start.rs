//! Technical tests CT-T01 to CT-T04 of `specs/noyau/comptoir-et-terminal-commercial.md`, on the
//! single starting world (`data/monde-depart`): its offer, its counters and its carrier.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use kernel::{BasketLine, EntityId, Fact, Intent, IntentBody, IntentRejection, Kernel};
use serde_json::Value;
use world::starting;

const OFFER: EntityId = EntityId(900_000_000_000);
const ORIGIN: EntityId = EntityId(1);
const START: u64 = 10;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

struct Base {
    kernel: Kernel,
    vessel: EntityId,
    container: EntityId,
}

/// The starting world at `START`, its controlled character at the counter of the origin.
fn base() -> &'static Base {
    static BASE: OnceLock<Base> = OnceLock::new();
    BASE.get_or_init(|| {
        let root = repository();
        let character = base_character();
        let mut kernel = starting::load(&root).expect("the starting world").kernel;
        kernel.advance_to(START).expect("advanced");
        let view = kernel.vessel_view(character).expect("the vessel");
        let (vessel, container) = (view.vessel, view.containers[0].id);
        let counter = kernel.station_counter(ORIGIN).expect("a counter");
        let mut base = Base {
            kernel,
            vessel,
            container,
        };
        submit(
            &mut base.kernel,
            "enter",
            IntentBody::CounterEnter { counter },
        )
        .expect("entered the counter");
        base
    })
}

fn submit(kernel: &mut Kernel, id: &str, body: IntentBody) -> Result<(), IntentRejection> {
    let character = base_character();
    let intent = Intent {
        intent_id: id.to_string(),
        character,
        session_character: character,
        body,
    };
    kernel.submit_intent(START, &intent).map(|_| ())
}

/// The controlled character, read without the base when the base is being built.
fn base_character() -> EntityId {
    static CHARACTER: OnceLock<EntityId> = OnceLock::new();
    *CHARACTER.get_or_init(|| {
        let root = repository();
        let files = starting_world::Sources::read(
            &root.join("data/monde-depart"),
            &root.join("data/catalogue"),
        )
        .expect("the starting-world files");
        let rows = starting_world::load(&files, starting_world::game_root(&files).expect("a root"))
            .expect("the rows");
        rows["personnage"]
            .iter()
            .find_map(|p| p["controler"].as_str().map(|_| p["id"].as_u64().unwrap()))
            .map(EntityId)
            .expect("the controlled character")
    })
}

fn basket(quantity: i64) -> IntentBody {
    let base = base();
    IntentBody::BasketSubmit {
        vessel: base.vessel,
        lines: vec![BasketLine {
            contract: OFFER,
            container: Some(base.container),
            quantity: Some(quantity),
        }],
    }
}

fn ids(kernel: &Kernel) -> Vec<String> {
    kernel
        .fact_log()
        .iter()
        .map(|f| f.id().to_string())
        .collect()
}

// CT-T01: the same basket on the same state gives the same facts, the same identifiers and the
// same head of the FactLog.
#[test]
fn ct_t01_the_basket_validation_is_reproducible() {
    let run = || {
        let mut kernel = base().kernel.clone();
        let result = submit(&mut kernel, "basket", basket(1_000));
        (
            format!("{result:?}"),
            ids(&kernel),
            kernel.fact_log().head(),
        )
    };
    let (first, second) = (run(), run());
    assert!(
        first.0.starts_with("Ok"),
        "the basket is accepted: {}",
        first.0
    );
    assert_eq!(first, second);
}

// CT-T02: a refused basket changes no remainder and records no fact.
#[test]
fn ct_t02_a_refused_basket_keeps_every_remainder() {
    let mut kernel = base().kernel.clone();
    let remainder = kernel.delivery_remainder(OFFER);
    let facts = kernel.fact_log().len();
    let refusal = submit(&mut kernel, "too-much", basket(remainder + 1)).expect_err("refused");
    assert_eq!(refusal.reason(), "delivery_basket_revised");
    assert_eq!(kernel.delivery_remainder(OFFER), remainder);
    assert_eq!(kernel.fact_log().len(), facts);
}

// CT-T03: opening the terminal on the same state records readings with the same identifiers.
#[test]
fn ct_t03_the_reading_fact_ids_are_deterministic() {
    let run = || {
        let mut kernel = base().kernel.clone();
        let before = kernel.fact_log().len();
        submit(&mut kernel, "terminal", IntentBody::TerminalOpen).expect("opened");
        kernel
            .fact_log()
            .iter()
            .skip(before)
            .filter(|f| f.fact_type() == "market.price.observed")
            .map(Fact::id)
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    let first = run();
    assert!(!first.is_empty(), "the terminal records readings");
    assert_eq!(first, run());
}

// CT-T04: the reading fact declares its emitters and its kinds.
#[test]
fn ct_t04_the_reading_schema_declares_emitters_and_kinds() {
    let path = repository().join("schemas/facts/market.price.observed.v1.schema.json");
    let schema: Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("the schema")).expect("json");
    assert_eq!(
        schema["x-emitters"],
        serde_json::json!(["intent-validator"])
    );
    assert_eq!(schema["x-kinds"], serde_json::json!(["world"]));
}
