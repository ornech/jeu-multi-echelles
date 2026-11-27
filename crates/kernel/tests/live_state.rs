//! Technical guarantees of the live state (`specs/noyau/etat-en-memoire.md`): EM-T03 to
//! EM-T06 and EM-T08 to EM-T10. EM-T01 and EM-T07 are in `live_state_reference.rs`; EM-T02 is
//! the rest of the test suite, unchanged. Every name and value here is test data.

mod common;
mod market_support;
mod population_support;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use kernel::{
    Claim, ClaimValue, Emitter, EntityId, EntryContent, FactPayload, FactTypeDefinition, Intent,
    IntentBody, Kernel, Owner, PopulationError, SubmitError, TypeRef, philox4x64_10,
};
use market_support::{Line, TICK_MS, declare, fields, inject, kernel_with, rules, set_production};
use population_support::{
    ORGANIZATION, authority, category, children, cohort, consumption, define_population_reasons,
    demography, departure, entered, good, left, moved, organization, place, record,
    record_demography_rule, record_departure_rule, weight,
};

/// A line whose first deadline is at tick 2, with a period of `period` ticks.
fn line(station: i64, good: i64, period: i64) -> Line {
    Line {
        station,
        good,
        initial_stock: 0,
        initial_price: 15_000,
        production: 100,
        period_ms: period * TICK_MS,
        first_deadline_ms: 2 * TICK_MS,
        reference_demand: 900,
        reference_price: 15_000,
        demand_sensitivity: 0,
        coverage: 4,
        price_sensitivity: 100,
    }
}

/// Stations 1 and 2 under one authority, goods 1 and 2, categories 1 and 2, and the lines
/// given as station, good and period in ticks.
fn two_stations(lines: &[(i64, i64, i64)]) -> Kernel {
    let mut kernel = kernel_with(rules());
    define_population_reasons(&mut kernel);
    let places = [place(1), place(2), good(1), good(2)];
    for fact in places {
        record(&mut kernel, 0, fact).expect("accepted");
    }
    for &(station, good, period) in lines {
        declare(&mut kernel, 0, &line(station, good, period)).expect("accepted line");
    }
    let society = [
        organization(9_000, ORGANIZATION),
        authority(1, ORGANIZATION),
        authority(2, ORGANIZATION),
        category(1, ORGANIZATION),
        category(2, ORGANIZATION),
    ];
    for fact in society {
        record(&mut kernel, 0, fact).expect("accepted");
    }
    kernel
}

/// The refusal code of a population fact, which leaves the log as it was.
fn refused(kernel: &mut Kernel, tick: u64, fact: kernel::FactPayload) -> &'static str {
    kernel.advance_to(tick).expect("a later tick");
    let before = kernel.fact_log().len();
    let refusal = record(kernel, tick, fact);
    assert_eq!(kernel.fact_log().len(), before);
    match refusal {
        Err(SubmitError::Population(error)) => PopulationError::code(error),
        other => panic!("expected a population refusal, got {other:?}"),
    }
}

#[test]
fn em_t08_deadlines_moved_apart_refuse_the_next_population_fact() {
    // Station 1 consumes two goods at periods of 2 and 4 ticks: same first deadline only.
    let mut kernel = two_stations(&[(1, 1, 2), (1, 2, 4), (2, 1, 2)]);
    let society = [
        consumption(1, 1, 1_000, 2 * TICK_MS),
        consumption(1, 2, 1_000, 4 * TICK_MS),
        consumption(2, 1, 1_000, 2 * TICK_MS),
        cohort(101, 1, 1, 100),
        cohort(202, 2, 2, 100),
        entered(202, 1),
    ];
    for fact in society {
        record(&mut kernel, 0, fact).expect("accepted while the deadlines coincide");
    }
    // Tick 2: the lines of station 1 move to ticks 4 and 6. The next population fact is
    // refused, even though it concerns station 2, and so are those after it.
    for _ in 0..2 {
        assert_eq!(
            refused(&mut kernel, 2, entered(202, 1)),
            "cohort_deadline_mismatch"
        );
    }
    // Tick 4: both lines of station 1 are due at tick 6 again.
    kernel.advance_to(4).expect("a later tick");
    record(&mut kernel, 4, entered(202, 1)).expect("the deadlines coincide again");
    assert_eq!(
        refused(&mut kernel, 6, entered(101, 1)),
        "cohort_deadline_mismatch"
    );
}

#[test]
fn em_t08_a_definition_is_judged_on_every_station_it_reaches() {
    let mut kernel = two_stations(&[(1, 1, 2), (1, 2, 2), (2, 2, 2)]);
    // Station 1 consumes with departure data; category 2 has none and lives in both stations.
    let society = [
        consumption(1, 1, 1_000, 2 * TICK_MS),
        departure(1, [1, 100, 200, 100, 300]),
        cohort(101, 1, 1, 100),
        cohort(102, 1, 2, 100),
        cohort(202, 2, 2, 4_000_000_000_000_000),
    ];
    for fact in society {
        record(&mut kernel, 0, fact).expect("accepted");
    }
    // The demand of station 2 is judged before the departure data of station 1.
    assert_eq!(
        refused(&mut kernel, 0, consumption(2, 2, 10_000_000, 2 * TICK_MS)),
        "depassement"
    );
    assert_eq!(
        refused(&mut kernel, 0, consumption(2, 2, 1_000, 2 * TICK_MS)),
        "population_missing_departure"
    );
    // Once category 2 has departure data, the same consumption is accepted, and a headcount
    // that would overflow the demand of station 2 is refused.
    record(&mut kernel, 0, departure(2, [2, 100, 200, 100, 300])).expect("accepted");
    record(&mut kernel, 0, consumption(2, 2, 2_000, 2 * TICK_MS)).expect("accepted");
    assert_eq!(
        refused(&mut kernel, 0, entered(202, 9_000_000_000_000_000_000)),
        "depassement"
    );
    record(&mut kernel, 0, entered(102, 1)).expect("accepted");
}

// ---------------------------------------------------------------------------------------------
// A world with every part of the live state
// ---------------------------------------------------------------------------------------------

/// Ticks in a week of the world.
const WEEK: i64 = 10_080;
const BASE: EntityId = EntityId(1);
/// Characters, each with a vessel and a logbook and, for the first two, a robot.
const CREWS: [u64; 3] = [10, 20, 30];
const COHORTS: [u64; 4] = [101, 102, 201, 202];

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
        },
        FactPayload::CharacterCreationCompleted {
            character,
            name: format!("Name {first}"),
            place: if first == 30 { BASE } else { aboard },
            reason: reason(),
        },
        FactPayload::VesselRegistrationCompleted {
            vessel,
            owner: Owner::Character(character),
            vessel_type: common::vessel_type().0,
            place: aboard,
            moored_at: BASE,
            permanent_identity: format!("PI-{first}"),
            name: format!("Vessel {first}"),
            flag: "reference_flag".into(),
            systems,
            reason: reason(),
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

fn station_line(station: i64, good: i64, period: i64) -> Line {
    Line {
        initial_stock: 0,
        production: 20_000_000,
        first_deadline_ms: period * TICK_MS,
        ..line(station, good, period)
    }
}

/// Two stations of two goods and two categories, with departures and demography, the test
/// catalogue and three crews; the lines have a period of `period` ticks.
fn world(period: i64) -> Kernel {
    let mut kernel = kernel_with(rules());
    define_population_reasons(&mut kernel);
    common::record_catalog(&mut kernel, 0);
    let base = FactPayload::PlaceCreationCompleted {
        place: BASE,
        enclosing_place: None,
        name: Some("Base".into()),
        reason: "test".into(),
    };
    for fact in [base, place(2), good(1), good(2)] {
        record(&mut kernel, 0, fact).expect("accepted");
    }
    for station in [1, 2] {
        for good in [1, 2] {
            declare(&mut kernel, 0, &station_line(station, good, period)).expect("accepted");
        }
    }
    record_departure_rule(&mut kernel);
    record_demography_rule(&mut kernel);
    let mut society = vec![
        organization(9_000, ORGANIZATION),
        authority(1, ORGANIZATION),
        authority(2, ORGANIZATION),
    ];
    for (code, leaving) in [(1, [2, 100, 200, 100, 300]), (2, [1, 50, 100, 200, 500])] {
        society.push(category(code, ORGANIZATION));
        for good in [1, 2] {
            let each = 700 + 300 * code;
            society.push(consumption(code, good, each, period * TICK_MS));
            society.push(weight(code, good, 1));
        }
        society.push(departure(code, leaving));
        society.push(demography(code, [1_000, 400, 1, 500, 100, 800, 500]));
    }
    for id in COHORTS {
        society.push(cohort(id, id / 100, (id % 100) as i64, 6_000_000));
        society.push(children(id, 2_000_000));
    }
    society.extend(CREWS.into_iter().flat_map(crew_facts));
    for fact in society {
        record(&mut kernel, 0, fact).expect("accepted");
    }
    kernel
}

fn now(kernel: &Kernel) -> u64 {
    kernel
        .fact_log()
        .facts()
        .last()
        .map_or(0, |fact| fact.tick())
}

/// An intention of one of the characters; some draws make it refused.
fn intent(id: u64, author: u64, logbook: u64) -> Intent {
    let (category, claimed) = common::category_with_claim();
    let params: BTreeMap<String, ClaimValue> = [
        ("vessel".to_string(), ClaimValue::Entity(EntityId(11))),
        ("base".to_string(), ClaimValue::Text("B1".into())),
    ]
    .into_iter()
    .collect();
    Intent {
        intent_id: format!("{author}:i-{id}"),
        character: EntityId(author),
        session_character: EntityId(author),
        body: IntentBody::LogbookEntryAdd {
            logbook: EntityId(logbook),
            category,
            claim: Claim {
                claim_type: claimed.fact_type,
                params,
            },
        },
    }
}

fn leaving(vessel: u64) -> FactPayload {
    FactPayload::VesselDepartureOccurred {
        vessel: EntityId(vessel),
        base: "B1".into(),
    }
}

fn robot_entry(robot: u64, logbook: u64) -> FactPayload {
    FactPayload::LogbookEntryRecorded {
        logbook: EntityId(logbook),
        category: common::category_with_claim().0,
        author: EntityId(robot),
        content: EntryContent::Robot {
            message_id: "test.message".into(),
            params: Default::default(),
        },
    }
}

fn test_type(name: &str, extra: &str) -> FactTypeDefinition {
    rule_loader::load_fact_type(&format!(
        r#"{{"$id": "schemas/facts/{name}.v1.schema.json", "title": "{name}",
            "x-kinds": ["world"], "x-emitters": ["world-engine"],
            "type": "object", "additionalProperties": false, "required": ["k", "v"],
            "properties": {{"k": {{"type": "integer"}}, "v": {{"type": "integer"}}}}{extra}}}"#
    ))
    .expect("loadable schema")
}

/// Reproducible pseudo-random samples (no global generator).
struct Draws {
    seed: u64,
    count: u64,
}

impl Draws {
    fn between(&mut self, low: u64, high: u64) -> u64 {
        self.count += 1;
        low + philox4x64_10([self.count, 0, 0, 0], [self.seed, 11])[0] % (high - low + 1)
    }

    fn pick<T: Copy>(&mut self, among: &[T]) -> T {
        among[self.between(0, among.len() as u64 - 1) as usize]
    }
}

/// The number of ways of calling `step` draws from.
const WAYS: u64 = 12;

/// One call drawn among every way of writing, accepted or refused: the way drawn, whether it
/// was accepted, and the answer.
fn step(kernel: &mut Kernel, draws: &mut Draws) -> (u64, bool, String) {
    // Sometimes a tick before the last fact, which every entry point refuses.
    let tick = (now(kernel) + draws.between(0, 4)).saturating_sub(1);
    let way = draws.between(0, WAYS - 1);
    fn answer<T: std::fmt::Debug, E: std::fmt::Debug>(result: Result<T, E>) -> (bool, String) {
        (result.is_ok(), format!("{result:?}"))
    }
    let (accepted, text) = match way {
        0 => answer(kernel.advance_to(tick)),
        1 => {
            let count = 100_000 * draws.between(0, 20) as i64;
            let fact = match draws.between(0, 3) {
                0 => moved(draws.pick(&COHORTS), draws.pick(&COHORTS), count),
                1 => entered(draws.pick(&COHORTS), count),
                2 => left(draws.pick(&COHORTS), count),
                _ => cohort(draws.pick(&COHORTS), 1, 1, 1),
            };
            answer(record(kernel, tick, fact))
        }
        2 => {
            let station = draws.between(1, 3) as i64;
            let good = draws.between(1, 2) as i64;
            let production = draws.between(0, 400) as i64 * 100_000 - 100_000;
            answer(set_production(kernel, tick, station, good, production))
        }
        3 => {
            let mut declared = station_line(draws.between(1, 5) as i64, 1, 2);
            declared.first_deadline_ms = (tick as i64 + 2) * TICK_MS;
            answer(declare(kernel, tick, &declared))
        }
        4 => {
            let author = draws.pick(&CREWS);
            let logbook = draws.pick(&CREWS) + 3;
            let asked = intent(draws.between(0, 40), author, logbook);
            answer(
                kernel
                    .submit_intent(tick, &asked)
                    .map(|f| f.id().to_string()),
            )
        }
        5 => {
            let vessel = draws.pick(&[11, 21, 31, 99]);
            answer(record(kernel, tick, leaving(vessel)))
        }
        6 => {
            let entry = robot_entry(draws.pick(&[14, 24, 10]), draws.pick(&[13, 23, 99]));
            answer(kernel.record_entry(tick, entry).map(|f| f.id().to_string()))
        }
        7 => answer(record(kernel, tick, good(draws.between(1, 20) as i64))),
        8 => {
            let fact = if draws.between(0, 1) == 0 {
                place(draws.between(40, 60))
            } else {
                crew_facts(10).pop().expect("a control assignment")
            };
            answer(record(kernel, tick, fact))
        }
        9 => {
            let name = format!("test.kind{}.set", draws.between(0, 12));
            answer(kernel.record_rules(tick, vec![test_type(&name, "")], Vec::new()))
        }
        10 => {
            let fact = TypeRef {
                name: "market.production.set".into(),
                version: 1,
            };
            let values = fields(&[("station", 1), ("good", 1), ("production", 5)]);
            let emitter = draws.pick(&[Emitter::WorldEngine, Emitter::IntentValidator]);
            let injected = answer(kernel.inject_source_fact(tick, emitter, fact, values));
            let declared = kernel::Market::declaration(fields(&[("station", 1)]));
            let direct = answer::<(), _>(record(kernel, tick, declared));
            (injected.0, format!("{} {}", injected.1, direct.1))
        }
        _ => {
            let installed = FactPayload::RobotModelVersionInstalled {
                robot: EntityId(draws.pick(&[14, 24, 99])),
                model_version: common::model_version().0,
            };
            answer(record(kernel, tick, installed))
        }
    };
    (way, accepted, text)
}

/// A new station, its lines, its authority and a cohort, in the middle of a world.
fn found_station(kernel: &mut Kernel, tick: u64, station: u64) {
    record(kernel, tick, place(station)).expect("accepted");
    for good in [1, 2] {
        let mut declared = station_line(station as i64, good, 2);
        declared.first_deadline_ms = (tick as i64 + 2) * TICK_MS;
        declare(kernel, tick, &declared).expect("accepted");
    }
    record(kernel, tick, authority(station, ORGANIZATION)).expect("accepted");
    let id = 100 * station + 1;
    // Refused if the lines of the station cannot satisfy the other stations' checks.
    let declared = record(kernel, tick, cohort(id, station, 1, 3_000_000));
    assert!(declared.is_ok(), "{declared:?}");
}

#[test]
fn em_t03_the_live_state_equals_a_replay_after_every_call() {
    // EM-T03: every entry point, accepted and refused writes.
    let mut accepted = BTreeSet::new();
    let mut refused = BTreeSet::new();
    for seed in 0..4 {
        let mut kernel = world(2);
        let mut draws = Draws { seed, count: 0 };
        for i in 0..150 {
            let (way, ok, text) = step(&mut kernel, &mut draws);
            assert_eq!(kernel.check_live_state(), Ok(()), "{seed}/{i}: {text}");
            if ok {
                accepted.insert(way);
            } else {
                refused.insert(way);
            }
        }
        // A copy has its own state: writing in it leaves the original as it was.
        let original = kernel.fact_log().head();
        let mut copy = kernel.clone();
        copy.advance_to(now(&kernel) + 4).expect("a later tick");
        assert_eq!(copy.check_live_state(), Ok(()));
        assert_eq!(kernel.check_live_state(), Ok(()));
        assert_eq!(kernel.fact_log().head(), original);
    }
    assert_eq!(accepted, (0..WAYS).collect());
    // An advance, a new line, a definition and the rest are all refused at some draw.
    assert_eq!(refused, (0..WAYS).collect());
    // A world loaded at once holds the same state.
    let facts: Vec<FactPayload> = world(2)
        .fact_log()
        .iter()
        .map(|fact| match fact.payload().clone() {
            FactPayload::WorldCreationReasonDefined {
                creation_reason,
                designation,
                reason,
                ..
            } => FactPayload::WorldCreationReasonDefined {
                creation_reason,
                designation,
                genesis_admitted: true,
                reason,
            },
            payload => payload,
        })
        .collect();
    let loaded = Kernel::from_genesis("r1", facts).expect("genesis");
    assert_eq!(loaded.check_live_state(), Ok(()));
}

#[test]
fn em_t06_each_index_equals_what_it_rebuilds_to() {
    // EM-T06: deadlines, movements and new stations.
    for seed in 0..4 {
        let mut kernel = world(2);
        let mut draws = Draws { seed, count: 0 };
        let mut station = 70;
        for i in 0..80 {
            match draws.between(0, 4) {
                0 => {
                    station += 1;
                    let tick = now(&kernel) + 1;
                    kernel.advance_to(tick).expect("a later tick");
                    found_station(&mut kernel, tick, station);
                }
                1 => {
                    let tick = now(&kernel) + draws.between(1, 6);
                    kernel.advance_to(tick).expect("a later tick");
                }
                _ => {
                    step(&mut kernel, &mut draws);
                }
            }
            assert_eq!(kernel.check_live_state(), Ok(()), "{seed}/{i}");
        }
    }
}

// ---------------------------------------------------------------------------------------------
// A failure in the middle of a series of writes
// ---------------------------------------------------------------------------------------------

/// Makes `call` fail after each number of writes in turn, and checks the state it leaves and
/// what the next call does. Returns the number of failures observed.
fn fail_in_the_middle(base: &Kernel, call: impl Fn(&mut Kernel) -> Option<String>) -> usize {
    for allowed in 0.. {
        let mut failed = base.clone();
        failed.fail_writes_after(Some(allowed));
        if call(&mut failed).is_none() {
            return allowed;
        }
        assert_eq!(failed.check_live_state(), Ok(()), "after {allowed} writes");
        failed.fail_writes_after(None);
        let mut rebuilt = failed.clone();
        rebuilt.rebuild_live_state();
        let next = now(base) + 8;
        assert_eq!(failed.advance_to(next), rebuilt.advance_to(next));
        assert_eq!(failed.fact_log().head(), rebuilt.fact_log().head());
        assert_eq!(failed.check_live_state(), Ok(()), "after {allowed} writes");
    }
    unreachable!("a call writes a bounded number of times")
}

/// The failure of a call, if it failed on the log.
fn failure<T, E: std::fmt::Debug>(result: Result<T, E>) -> Option<String> {
    result.err().map(|error| format!("{error:?}"))
}

#[test]
fn em_t04_a_failed_write_leaves_the_state_of_the_facts_recorded() {
    // EM-T04.
    let mut base = world(2);
    base.advance_to(3).expect("a later tick");
    // Deadlines, rules, departures, births and deaths.
    let advance = fail_in_the_middle(&base, |k| failure(k.advance_to(8)));
    assert!(advance > 40, "{advance} writes");
    // Deadlines, then the intention.
    let asked = intent(1, 10, 13);
    let submitted = fail_in_the_middle(&base, |k| {
        failure(k.submit_intent(4, &asked).map(|f| f.id().to_string()))
    });
    assert!(submitted > 1);
    // The fact of the world, then the entry of the robot.
    let reacted = fail_in_the_middle(&base, |k| failure(record(k, 3, leaving(11))));
    assert_eq!(reacted, 2);
    // A batch of types, then a source fact.
    let batch = fail_in_the_middle(&base, |k| {
        failure(k.record_rules(3, vec![test_type("test.extra.set", "")], Vec::new()))
    });
    assert_eq!(batch, 1);
    let source = fail_in_the_middle(&base, |k| failure(set_production(k, 3, 1, 1, 9)));
    assert_eq!(source, 1);
}

// ---------------------------------------------------------------------------------------------
// Facts read back
// ---------------------------------------------------------------------------------------------

/// A world that lived `weeks` weeks, with deadlines every week and the same three entries.
fn aged(weeks: i64) -> Kernel {
    let mut kernel = world(WEEK);
    for i in 0..3 {
        let asked = intent(i, 10, 13);
        kernel.submit_intent(1, &asked).expect("accepted");
    }
    let tick = (weeks * WEEK) as u64 + 1;
    kernel.advance_to(tick).expect("a later tick");
    kernel
}

/// Each operation of section 3.2: the facts it read back and the facts it returned.
fn operations(mut kernel: Kernel) -> Vec<(&'static str, usize, usize)> {
    let mut seen = Vec::new();
    let mut run = |name, operation: &dyn Fn(&mut Kernel) -> usize| {
        let before = kernel.reread_facts();
        let returned = operation(&mut kernel);
        seen.push((name, kernel.reread_facts() - before, returned));
    };
    let later = |k: &Kernel| now(k) + WEEK as u64;
    run("advance", &|k| {
        let before = k.fact_log().len();
        k.advance_to(later(k)).expect("a later tick");
        assert!(k.fact_log().len() > before);
        0
    });
    run("intention", &|k| {
        k.submit_intent(now(k), &intent(90, 10, 13))
            .expect("accepted");
        1
    });
    run("refused intention", &|k| {
        let refused = k.submit_intent(now(k), &intent(91, 10, 23));
        assert!(refused.is_err());
        0
    });
    run("intention status", &|k| {
        assert!(matches!(
            k.intent_status(&intent(0, 10, 13)),
            kernel::IntentStatus::Same(_)
        ));
        1
    });
    run("unknown intention", &|k| {
        assert!(matches!(
            k.intent_status(&intent(99, 10, 13)),
            kernel::IntentStatus::Unknown
        ));
        0
    });
    run("controlled character and links", &|k| {
        assert!(k.controlled_character("account-10").is_some());
        assert!(k.location_of(EntityId(10)).is_some());
        assert!(k.logbook_of_vessel(EntityId(11)).is_some());
        assert!(k.serving_robot(EntityId(11)).is_some());
        assert!(k.loyal_to(EntityId(14)).is_some());
        assert!(k.moored_at(EntityId(11)).is_some());
        assert!(k.logbook_held_by(EntityId(10)).is_some());
        0
    });
    run("position", &|k| {
        k.where_am_i(EntityId(30)).expect("a position");
        0
    });
    run("logbook reading", &|k| {
        let view = k.read_logbook(EntityId(10), None).expect("a logbook");
        assert!(view.entries.len() >= 4);
        view.entries.len()
    });
    run("refused reading", &|k| {
        assert!(k.read_logbook(EntityId(20), Some(EntityId(13))).is_err());
        0
    });
    run("logbook entries", &|k| {
        k.logbook_entries(EntityId(13)).collect::<Vec<_>>().len()
    });
    run("mine specification", &|k| {
        let ids: Vec<String> = common::definitions()
            .into_iter()
            .filter_map(|fact| match fact {
                FactPayload::MineModelDefined { mine_model, .. } => Some(mine_model),
                FactPayload::AsteroidDefined { asteroid, .. } => Some(asteroid),
                FactPayload::PartsSourceDefined { parts_source, .. } => Some(parts_source),
                _ => None,
            })
            .collect();
        // In the order of the catalogue file: asteroid, mine model, parts source.
        assert!(k.mine_spec(&ids[1], &ids[0], &ids[2]).is_some());
        0
    });
    run("fact of the world and robot reaction", &|k| {
        let before = k.fact_log().len();
        record(k, now(k), leaving(11)).expect("accepted");
        assert_eq!(k.fact_log().len(), before + 2);
        1
    });
    run("entry", &|k| {
        k.record_entry(now(k), robot_entry(14, 13))
            .expect("accepted");
        0
    });
    run("definition", &|k| {
        record(k, now(k), good(50)).expect("accepted");
        1
    });
    run("creation", &|k| {
        record(k, now(k), place(80)).expect("accepted");
        1
    });
    run("population", &|k| {
        record(k, now(k), entered(101, 1)).expect("accepted");
        1
    });
    run("source fact", &|k| {
        set_production(k, now(k), 1, 1, 9).expect("accepted");
        0
    });
    run("fact types and rules", &|k| {
        k.record_rules(now(k), vec![test_type("test.extra.set", "")], Vec::new())
            .expect("admitted");
        0
    });
    seen
}

#[test]
fn em_t05_no_operation_reads_back_more_than_it_returns() {
    // EM-T05: the same counts after one week and after fifty-two.
    let [young, old] = [1, 52].map(aged);
    assert!(old.fact_log().len() > young.fact_log().len() + 1_000);
    assert_eq!(old.reread_facts(), young.reread_facts(), "age read back");
    let young = operations(young);
    for &(name, read, returned) in &young {
        // A fact just recorded is handed over without being read back.
        assert!(
            read == 0 || read == returned,
            "{name}: {read} for {returned}"
        );
    }
    assert_eq!(operations(old), young);
}

#[test]
fn em_t05_no_source_of_the_kernel_reads_the_log_back() {
    // EM-T05: the count means something only if the log has no other reader in the kernel.
    // `live.rs` holds the log; the others are the log itself, its chain and its replay.
    let holders = ["live.rs", "fact_log.rs", "snapshot.rs", "journal.rs"];
    let mut sources = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    let mut checked = 0;
    while let Some(path) = sources.pop() {
        if path.is_dir() {
            let entries = std::fs::read_dir(&path).expect("a source directory");
            sources.extend(entries.map(|entry| entry.expect("an entry").path()));
            continue;
        }
        let name = path.file_name().and_then(|n| n.to_str()).expect("a name");
        if holders.contains(&name) {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("a source");
        let code = text.split("#[cfg(test)]").next().expect("a first part");
        for reading in ["log.iter()", ".fact_log()", ".facts()"] {
            assert!(!code.contains(reading), "{name} reads the log: {reading}");
        }
        let accessors = code.matches("as_fact_log()").count();
        assert_eq!(accessors, usize::from(name == "kernel.rs"), "{name}");
        checked += 1;
    }
    assert!(checked > 20);
}

// ---------------------------------------------------------------------------------------------
// Tables of the rules, reproducibility
// ---------------------------------------------------------------------------------------------

#[test]
fn em_t09_a_rule_reads_the_tables_as_they_were_before_its_trigger() {
    // EM-T09: one fact type feeds a table and triggers the rule that reads it.
    let level = test_type(
        "test.level.set",
        r#", "x-variables": {"level_table": {"value": "v", "keys": ["k"]},
            "level_key": {"value": "k"}, "level_amount": {"value": "v"}}"#,
    );
    let rule = rule_loader::load(
        r#"key = "level"
version = 1
entry_tick = 0
type = "consequence"
reads = ["level_table", "level_key", "level_amount"]
writes = ["level_result"]
consumes = ["test.level.set@1"]
trigger = "test.level.set@1"
[source]
key = "test"
status = "DÉCISION DE CONCEPTION"
[[steps]]
name = "level_result"
expr = "lookup(level_table, level_key) + level_amount + level_amount"
[[emissions]]
fact = "test.result.computed@1"
fields = { k = "level_key", v = "level_result" }
"#,
    )
    .expect("loadable rule");
    let mut kernel = Kernel::new("r1");
    let types = vec![level, test_type("test.result.computed", "")];
    kernel.record_rules(0, types, vec![rule]).expect("admitted");
    let mut set = |tick, v| {
        let values = fields(&[("k", 1), ("v", v)]);
        let injection = inject(&mut kernel, tick, "test.level.set", values).expect("accepted");
        (
            injection.errors.len(),
            market_support::facts_of(&kernel, "test.result.computed")
                .map(|fields| fields["v"])
                .collect::<Vec<_>>(),
        )
    };
    // No earlier value: the rule fails, and the fact still enters the table.
    assert_eq!(set(1, 5), (1, vec![]));
    assert_eq!(set(2, 7), (0, vec![19]));
    assert_eq!(set(2, 9), (0, vec![19, 25]));
}

#[test]
fn em_t10_the_same_seed_and_calls_give_the_same_log() {
    // EM-T10.
    let run = |seed| {
        let mut kernel = world(2);
        let mut draws = Draws { seed, count: 0 };
        let answers: Vec<String> = (0..200).map(|_| step(&mut kernel, &mut draws).2).collect();
        (kernel.fact_log().head(), answers)
    };
    assert_eq!(run(21), run(21));
    assert_ne!(run(21).0, run(22).0);
}
