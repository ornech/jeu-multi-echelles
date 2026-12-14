//! Frozen reference of what the kernel produces (EM-T01 and EM-T07,
//! `specs/noyau/etat-en-memoire.md`): the head of the FactLog and a transcript of every answer
//! and refusal for several worlds, and the state hashes of the market and the population.
//!
//! Every expected value below was produced by the kernel BEFORE the live state existed
//! (commit 50115d5) and is never recomputed to make a test pass. The worlds read
//! `regles/`, `schemas/facts/` and `tests/data/catalogue-test.json`: if one of them changes,
//! the references must be regenerated from a build of the kernel that predates the change
//! under test. Every name and value here is test data.
//!
//! Regenerated on 2026-12-03 for the worlds that declare a population, which must now define
//! the population convention (`population.convention.defined`) before their cohorts: the added
//! fact moves the head of their FactLog, the fact ids that follow it and the population state;
//! the transcripts of the two- and six-station worlds were unchanged.
//!
//! Regenerated on 2026-12-13 (JF's agreement) for the crew world: `vessel.class.defined` doors now
//! carry `cost_mm` (docs/decisions/2026-12-13-plan-de-pont-source-unique-client.md), which moves
//! its FactLog head and transcript.
//!
//! Regenerated on 2026-12-09 for the market world of EM-T07: its line lacks a good no other
//! station offers, so the delivery component now records `delivery.contract.publication.deferred`
//! after the market chain of each station (`specs/noyau/contrats-de-livraison-et-stations-provisoires.md`).
//! The added fact shifts the ids of the facts that follow it, which the market state holds as
//! causes: the market hash moves, the population hash is unchanged.

mod common;
mod market_support;
mod population_support;

use std::collections::BTreeMap;
use std::fmt::{Debug, Write};

use kernel::{
    BOOTSTRAP_REASON, Claim, ClaimValue, Emitter, EntityId, FactPayload, Hash, Intent, IntentBody,
    Kernel, Owner, TypeRef, philox4x64_10, state_hash,
};
use market_support::{
    Line, TICK_MS, declare, fields, inject, kernel_with, market, rules, set_production,
};
use population_support::{
    ORGANIZATION, authority, category, children, cohort, consumption, define_population_reasons,
    demography, departure, entered, good, left, moved, organization, place, population, record,
    record_demography_rule, record_departure_rule, weight,
};

/// Head of the FactLog and hash of the transcript.
type Reference = (String, String);

#[derive(Default)]
struct Transcript(String);

impl Transcript {
    fn note(&mut self, answer: impl Debug) {
        writeln!(self.0, "{answer:?}").expect("writing to a string");
    }

    fn reference(&self, kernel: &Kernel) -> Reference {
        (
            kernel.fact_log().head().to_hex(),
            Hash::of(self.0.as_bytes()).to_hex(),
        )
    }
}

fn expected(head: &str, transcript: &str) -> Reference {
    (head.into(), transcript.into())
}

/// Reproducible pseudo-random samples (no global generator).
fn between(seed: u64, i: u64, low: i64, high: i64) -> i64 {
    let drawn = philox4x64_10([i, 0, 0, 0], [seed, 7])[0];
    low + i64::try_from(drawn % u64::try_from(high - low + 1).unwrap()).unwrap()
}

// ---------------------------------------------------------------------------------------------
// Stations: market, cohorts, departures and demography
// ---------------------------------------------------------------------------------------------

const PERIOD: i64 = 2 * TICK_MS;
const SCALE: i64 = 100_000;

fn line(station: i64, good: i64, production: i64) -> Line {
    Line {
        station,
        good,
        initial_stock: 0,
        initial_price: 15_000,
        production,
        period_ms: PERIOD,
        first_deadline_ms: PERIOD,
        reference_demand: 900,
        reference_price: 15_000,
        demand_sensitivity: 0,
        coverage: 4,
        price_sensitivity: 100,
    }
}

/// `stations` stations of two goods and two categories, with departures and demography.
/// Cohort `100 * station + category` lives in `station`.
fn society(seed: u64, stations: i64) -> Kernel {
    let mut kernel = kernel_with(rules());
    define_population_reasons(&mut kernel);
    for station in 1..=stations {
        record(&mut kernel, 0, place(station as u64)).expect("accepted");
    }
    for code in [1, 2] {
        record(&mut kernel, 0, good(code)).expect("accepted");
    }
    for station in 1..=stations {
        for good in [1, 2] {
            let production = between(seed, (10 * station + good) as u64, 50, 400) * SCALE;
            declare(&mut kernel, 0, &line(station, good, production)).expect("accepted line");
        }
    }
    record(&mut kernel, 0, organization(9_000, ORGANIZATION)).expect("accepted");
    for station in 1..=stations {
        record(&mut kernel, 0, authority(station as u64, ORGANIZATION)).expect("accepted");
    }
    for code in [1, 2] {
        record(&mut kernel, 0, category(code, ORGANIZATION)).expect("accepted");
        for good in [1, 2] {
            let fact = consumption(code, good, 700 + 300 * code, PERIOD);
            record(&mut kernel, 0, fact).expect("accepted");
        }
    }
    record_departure_rule(&mut kernel);
    record_demography_rule(&mut kernel);
    for (code, leaving) in [(1, [2, 100, 200, 100, 300]), (2, [1, 50, 100, 200, 500])] {
        record(&mut kernel, 0, departure(code, leaving)).expect("accepted");
        for good in [1, 2] {
            record(&mut kernel, 0, weight(code, good, 1)).expect("accepted");
        }
        let living = if code == 1 {
            [1_000, 400, 1, 500, 100, 800, 500]
        } else {
            [800, 1_000, 2, 250, 300, 1_000, 1_000]
        };
        record(&mut kernel, 0, demography(code, living)).expect("accepted");
    }
    for station in 1..=stations {
        for code in [1, 2] {
            let id = (100 * station + code) as u64;
            let adults = between(seed, id, 0, 100) * SCALE;
            let fact = cohort(id, station as u64, code, adults);
            record(&mut kernel, 0, fact).expect("accepted");
            let young = between(seed, 1_000 + id, 0, 100) * SCALE;
            record(&mut kernel, 0, children(id, young)).expect("accepted");
        }
    }
    kernel
}

/// Forty ticks of deadlines, movements and production changes, refused ones included.
fn live(kernel: &mut Kernel, transcript: &mut Transcript, seed: u64, stations: i64) {
    for tick in 1..=40 {
        transcript.note(kernel.advance_to(tick));
        let draw = |i, low, high| between(seed, 1_000 * tick + i, low, high);
        let pick = |i| (100 * draw(i, 1, stations) + draw(i + 50, 1, 2)) as u64;
        let count = draw(1, -1, 30) * SCALE;
        let fact = match draw(2, 0, 3) {
            0 => moved(pick(3), pick(4), count),
            1 => entered(pick(3), count),
            2 => left(pick(3), count),
            // A cohort that exists already: refused.
            _ => cohort(pick(3), 1, 1, 1),
        };
        transcript.note(record(kernel, tick, fact));
        let station = draw(5, 1, stations + 1);
        let change = set_production(
            kernel,
            tick,
            station,
            draw(6, 1, 2),
            draw(7, -1, 400) * SCALE,
        );
        transcript.note(change);
    }
    // A tick before the last fact is refused.
    transcript.note(kernel.advance_to(3));
    transcript.note(kernel.advance_to(120));
}

fn station_reference(seed: u64, stations: i64) -> Reference {
    let mut kernel = society(seed, stations);
    let mut transcript = Transcript::default();
    live(&mut kernel, &mut transcript, seed, stations);
    transcript.reference(&kernel)
}

/// The same society loaded from its facts of tick 0, as a genesis, then lived.
fn genesis_facts(seed: u64, stations: i64) -> Vec<FactPayload> {
    society(seed, stations)
        .fact_log()
        .iter()
        .map(|fact| match fact.payload().clone() {
            // A genesis admits only the creation reasons that allow it.
            FactPayload::WorldCreationReasonDefined {
                creation_reason,
                designation,
                ..
            } => FactPayload::WorldCreationReasonDefined {
                creation_reason,
                designation,
                genesis_admitted: true,
                reason: BOOTSTRAP_REASON.into(),
            },
            payload => payload,
        })
        .collect()
}

/// State hashes of the market and of the population replayed from the log of a society.
fn state_references(seed: u64, stations: i64) -> Reference {
    let mut kernel = society(seed, stations);
    live(&mut kernel, &mut Transcript::default(), seed, stations);
    let hash = |hashed: Result<Hash, kernel::CanonicalError>| hashed.expect("canonical").to_hex();
    (
        hash(state_hash(&market(&kernel))),
        hash(state_hash(&population(&kernel))),
    )
}

#[test]
fn em_t07_market_and_population_forms() {
    assert_eq!(
        state_references(1, 2),
        expected(
            "36aadd381de3023faeb6479f3832633f69728aea8665b9160838f2f92926520a",
            "629421df376f97a02d2f8200882d93b7c41cdc0b710fe251c47dadd79760262d"
        )
    );
    assert_eq!(
        state_references(2, 6),
        expected(
            "2d062c9544e143bb91d4aedaa353fb0c45d42efcde594844330ca76ea9488a69",
            "824ccc7cff0943a96515e9f9b3e14e753ff4cc515b2d3794403710fc41197fc7"
        )
    );
}

#[test]
fn em_t01_two_stations() {
    assert_eq!(
        station_reference(1, 2),
        expected(
            "f3d384df84810417b8a1d3ecd3415d3487f4a5119aa22cb6a71340b099465f3c",
            "3a12f081867ed33067d770313b22baf3978fb1a937e59b060492061154aef619",
        )
    );
}

#[test]
fn em_t01_six_stations() {
    assert_eq!(
        station_reference(2, 6),
        expected(
            "68341b66a0ea4c31583cc37f22ce9425075c226105efce8de3ac014c0679b185",
            "87a981b84131a285ea90fc270a37c431ebe00a8d85f241336e2b99bfca88f37a",
        )
    );
}

#[test]
fn em_t01_genesis_and_its_refusals() {
    let mut transcript = Transcript::default();
    let mut kernel = Kernel::from_genesis("r1", genesis_facts(3, 3)).expect("genesis");
    live(&mut kernel, &mut transcript, 3, 3);
    // A genesis refused on a fact names it: each fact recorded twice, one at a time.
    let facts = genesis_facts(4, 2);
    for index in 0..facts.len() {
        let mut doubled = facts.clone();
        doubled.insert(index + 1, facts[index].clone());
        transcript.note(Kernel::from_genesis("r1", doubled).map(|k| k.fact_log().head()));
        let mut missing = facts.clone();
        missing.remove(index);
        transcript.note(Kernel::from_genesis("r1", missing).map(|k| k.fact_log().head()));
    }
    assert_eq!(
        transcript.reference(&kernel),
        expected(
            "51486cc5c70bf8011c19cf03ffacba23b9182542297101afd056baff13c7f805",
            "50338e37c9c36966ac9d4ac487a355951d4ef20cff986a5df05e0f5bd3c3be39",
        )
    );
}

// ---------------------------------------------------------------------------------------------
// Characters, vessels, robots, logbooks, intentions and queries
// ---------------------------------------------------------------------------------------------

const BASE: EntityId = EntityId(1);
/// Characters, each with a vessel, a logbook and, for the first two, a robot.
const CREWS: [u64; 3] = [10, 20, 30];

fn crew_facts(first: u64) -> Vec<FactPayload> {
    let reason = common::reason;
    let mut next = first * 100;
    let systems = common::systems(|| {
        next += 1;
        EntityId(next)
    });
    let [character, vessel, aboard, logbook] = [0, 1, 2, 3].map(|i| EntityId(first + i));
    let mut facts = vec![
        FactPayload::PlaceCreationCompleted {
            place: aboard,
            enclosing_place: None,
            name: None,
            reason: reason(),
            docks: None,
        },
        FactPayload::CharacterCreationCompleted {
            character,
            name: format!("Name {first}"),
            // The third character stays at the base, away from the original.
            place: if first == 30 { BASE } else { aboard },
            reason: reason(),
        },
        FactPayload::VesselRegistrationCompleted {
            vessel,
            owner: Owner::Character(character),
            vessel_class: common::vessel_class().0,
            place: aboard,
            moored_at: BASE,
            permanent_identity: format!("PI-{first}"),
            name: format!("Vessel {first}"),
            flag: "reference_flag".into(),
            systems,
            categories: common::vessel_class().1,
            modules: Vec::new(),
            reason: reason(),
            dock: None,
        },
        FactPayload::LogbookCreationCompleted {
            logbook,
            rights_holder: character,
            original_vessel: vessel,
            reason: reason(),
        },
    ];
    if first != 30 {
        facts.push(FactPayload::RobotCreationCompleted {
            robot: EntityId(first + 4),
            logbook,
            place: aboard,
            interface_port: EntityId(first + 5),
            interface_type: common::interface_type(),
            model_version: common::model_version().0,
            reason: reason(),
        });
    }
    facts.push(FactPayload::CharacterControlAssigned {
        character,
        account: format!("account-{first}"),
        reason: reason(),
    });
    facts
}

fn crew_intent(seed: u64, i: u64) -> Intent {
    let draw = |j, low, high| between(seed, 100 * i + j, low, high);
    let (category, claimed) = common::category_with_claim();
    let author = EntityId(CREWS[draw(1, 0, 2) as usize]);
    let vessel = EntityId(CREWS[draw(2, 0, 2) as usize] + 1);
    let mut params: BTreeMap<String, ClaimValue> = [
        ("vessel".to_string(), ClaimValue::Entity(vessel)),
        ("base".to_string(), ClaimValue::Text(format!("B{}", i % 3))),
    ]
    .into_iter()
    .collect();
    if draw(3, 0, 9) == 0 {
        params.remove("base");
    }
    // Identifiers repeat: some intentions are resubmissions.
    Intent {
        intent_id: format!("{}:i-{}", author.0, draw(4, 0, 30)),
        character: author,
        session_character: if draw(5, 0, 9) == 0 { BASE } else { author },
        body: IntentBody::LogbookEntryAdd {
            logbook: EntityId(
                CREWS[draw(6, 0, 2) as usize] + if draw(7, 0, 4) == 0 { 0 } else { 3 },
            ),
            category: if draw(8, 0, 9) == 0 {
                "unknown".into()
            } else {
                category
            },
            claim: Claim {
                claim_type: claimed.fact_type,
                params,
            },
        },
    }
}

fn ask(kernel: &Kernel, transcript: &mut Transcript) {
    for first in CREWS.into_iter().chain([99]) {
        let [character, vessel, _, logbook, robot] = [0, 1, 2, 3, 4].map(|i| EntityId(first + i));
        transcript.note(kernel.controlled_character(&format!("account-{first}")));
        transcript.note(kernel.location_of(character));
        transcript.note(kernel.location_of(robot));
        transcript.note(kernel.logbook_of_vessel(vessel));
        transcript.note(kernel.serving_robot(vessel));
        transcript.note(kernel.loyal_to(robot));
        transcript.note(kernel.moored_at(vessel));
        transcript.note(kernel.logbook_held_by(character));
        transcript.note(kernel.where_am_i(character));
        transcript.note(kernel.where_am_i(robot));
        transcript.note(kernel.read_logbook(character, None));
        for other in CREWS {
            transcript.note(kernel.read_logbook(character, Some(EntityId(other + 3))));
        }
        transcript.note(kernel.logbook_entries(logbook).collect::<Vec<_>>());
    }
}

fn mine_ids() -> (String, String, String) {
    let (mut mine, mut asteroid, mut parts) = (None, None, None);
    for fact in common::definitions() {
        match fact {
            FactPayload::MineModelDefined { mine_model, .. } => mine = mine.or(Some(mine_model)),
            FactPayload::AsteroidDefined { asteroid: id, .. } => asteroid = asteroid.or(Some(id)),
            FactPayload::PartsSourceDefined { parts_source, .. } => {
                parts = parts.or(Some(parts_source));
            }
            _ => {}
        }
    }
    (
        mine.expect("a mine model"),
        asteroid.expect("an asteroid"),
        parts.expect("a parts source"),
    )
}

#[test]
fn em_t01_intentions_queries_and_robot_reactions() {
    let mut transcript = Transcript::default();
    let mut kernel = common::kernel_with_catalog();
    let base = FactPayload::PlaceCreationCompleted {
        place: BASE,
        enclosing_place: None,
        name: Some("Base".into()),
        reason: common::reason(),
        docks: None,
    };
    transcript.note(record(&mut kernel, 1, base));
    for first in CREWS {
        for fact in crew_facts(first) {
            transcript.note(record(&mut kernel, 2, fact));
        }
    }
    // Every creation and definition recorded again: refused, each with its reason.
    let recorded: Vec<FactPayload> = kernel
        .fact_log()
        .iter()
        .map(|fact| fact.payload().clone())
        .collect();
    for fact in recorded {
        transcript.note(record(&mut kernel, 2, fact));
    }
    let (version, _) = common::model_version();
    for robot in [14, 24, 99] {
        let installed = FactPayload::RobotModelVersionInstalled {
            robot: EntityId(robot),
            model_version: version.clone(),
        };
        transcript.note(record(&mut kernel, 2, installed));
    }
    for i in 0..60 {
        let tick = 3 + i / 4;
        let intent = crew_intent(5, i);
        transcript.note(kernel.intent_status(&intent));
        transcript.note(
            kernel
                .submit_intent(tick, &intent)
                .map(|f| f.id().to_string()),
        );
        transcript.note(kernel.intent_status(&intent));
        if i % 7 == 0 {
            let leaving = FactPayload::VesselDepartureOccurred {
                vessel: EntityId(CREWS[(i / 7 % 3) as usize] + 1),
                base: "B1".into(),
            };
            transcript.note(record(&mut kernel, tick, leaving));
        }
    }
    // An entry written directly: the robot form by a character is refused.
    let wrong = FactPayload::LogbookEntryRecorded {
        logbook: EntityId(13),
        category: common::category_with_claim().0,
        author: EntityId(10),
        content: kernel::EntryContent::Robot {
            message_id: "test.message".into(),
            params: Default::default(),
        },
    };
    transcript.note(kernel.record_entry(100, wrong).map(|f| f.id().to_string()));
    ask(&kernel, &mut transcript);
    let (mine, asteroid, parts) = mine_ids();
    transcript.note(kernel.mine_spec(&mine, &asteroid, &parts));
    transcript.note(kernel.mine_spec("unknown", &asteroid, &parts));
    assert_eq!(
        transcript.reference(&kernel),
        expected(
            "466cbbc0853958789e02745d76c46253cbbb4584399addec2850e574726e05ba",
            "845a0385ef3a72a0cabdaa3eb7347879524cf13902e93aaffe979f9c322d5bc0",
        )
    );
}

// ---------------------------------------------------------------------------------------------
// Rules fed by source facts, with a table
// ---------------------------------------------------------------------------------------------

#[test]
fn em_t01_source_facts_rules_and_tables() {
    let schema = |name: &str, extra: &str| {
        rule_loader::load_fact_type(&format!(
            r#"{{"$id": "schemas/facts/{name}.v1.schema.json", "title": "{name}",
                "x-kinds": ["world"], "x-emitters": ["world-engine"],
                "type": "object", "additionalProperties": false, "required": ["k", "v"],
                "properties": {{"k": {{"type": "integer"}}, "v": {{"type": "integer"}}}}{extra}}}"#
        ))
    };
    let types = vec![
        schema(
            "test.source.set",
            r#", "x-variables": {"setting_table": {"value": "v", "keys": ["k"]}}"#,
        ),
        schema(
            "test.event.occurred",
            r#", "x-variables": {"event_key": {"value": "k"}, "event_amount": {"value": "v"}}"#,
        ),
        schema("test.result.computed", ""),
    ]
    .into_iter()
    .map(|definition| definition.expect("loadable schema"))
    .collect();
    let rule = rule_loader::load(
        r#"key = "alpha"
version = 1
entry_tick = 0
type = "consequence"
reads = ["setting_table", "event_key", "event_amount"]
writes = ["alpha_result"]
consumes = ["test.source.set@1", "test.event.occurred@1"]
trigger = "test.event.occurred@1"
[source]
key = "test"
status = "DÉCISION DE CONCEPTION"
[[steps]]
name = "alpha_result"
expr = "event_amount * lookup(setting_table, event_key)"
[[emissions]]
fact = "test.result.computed@1"
fields = { k = "event_key", v = "alpha_result" }
"#,
    )
    .expect("loadable rule");
    let mut transcript = Transcript::default();
    let mut kernel = Kernel::new("r1");
    transcript.note(kernel.record_rules(0, types, vec![rule]));
    for i in 0..60 {
        let tick = 1 + i / 5;
        let draw = |j, low, high| between(6, 100 * i + j, low, high);
        let name =
            ["test.source.set", "test.event.occurred", "test.undefined"][draw(1, 0, 2) as usize];
        let values = fields(&[("k", draw(2, 0, 5)), ("v", draw(3, -4, 9))]);
        let emitter = if draw(4, 0, 9) == 0 {
            Emitter::IntentValidator
        } else {
            Emitter::WorldEngine
        };
        let fact = TypeRef {
            name: name.into(),
            version: 1,
        };
        transcript.note(kernel.inject_source_fact(tick, emitter, fact, values));
    }
    transcript.note(inject(
        &mut kernel,
        100,
        "test.source.set",
        fields(&[("k", 1)]),
    ));
    assert_eq!(
        transcript.reference(&kernel),
        expected(
            "cf66a986fa97b28aa78c15edec6dced31d4570b867d2b6960bc21d38b8468d10",
            "0c7b98e98d31ffdc1ef1ee7899a37466bc677630b7932829cac2569dd44d5a25",
        )
    );
}
