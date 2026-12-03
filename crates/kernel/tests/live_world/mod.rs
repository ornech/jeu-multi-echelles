//! A world with every part of the live state, and calls drawn at random on it, shared by the
//! guarantees of the live state and of the fact deletion. Every name and value here is test
//! data.

#![allow(dead_code)]

use std::collections::BTreeMap;

use kernel::{
    Claim, ClaimValue, Emitter, EntityId, EntryContent, FactPayload, FactTypeDefinition, Intent,
    IntentBody, Kernel, Owner, TypeRef, philox4x64_10,
};

use crate::common;
use crate::market_support::{Line, TICK_MS, declare, fields, kernel_with, rules, set_production};
use crate::population_support::{
    ORGANIZATION, authority, category, children, cohort, consumption, define_population_reasons,
    demography, departure, entered, good, left, moved, organization, place, record,
    record_demography_rule, record_departure_rule, weight,
};

/// A line whose first deadline is at tick 2, with a period of `period` ticks.
pub fn line(station: i64, good: i64, period: i64) -> Line {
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

// ---------------------------------------------------------------------------------------------
// A world with every part of the live state
// ---------------------------------------------------------------------------------------------

/// Ticks in a week of the world.
pub const WEEK: i64 = 10_080;
pub const BASE: EntityId = EntityId(1);
/// Characters, each with a vessel and a logbook and, for the first two, a robot.
pub const CREWS: [u64; 3] = [10, 20, 30];
pub const COHORTS: [u64; 4] = [101, 102, 201, 202];

pub fn crew_facts(first: u64) -> Vec<FactPayload> {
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

pub fn station_line(station: i64, good: i64, period: i64) -> Line {
    Line {
        initial_stock: 0,
        production: 20_000_000,
        first_deadline_ms: period * TICK_MS,
        ..line(station, good, period)
    }
}

/// Two stations of two goods and two categories, with departures and demography, the test
/// catalogue and three crews; the lines have a period of `period` ticks.
pub fn world(period: i64) -> Kernel {
    world_keeping(period, &[])
}

/// [`world`] with the retention definitions given, recorded after the rules.
pub fn world_keeping(period: i64, retention: &[FactPayload]) -> Kernel {
    let mut kernel = kernel_with(rules());
    define_population_reasons(&mut kernel);
    common::record_catalog(&mut kernel, 0);
    let base = FactPayload::PlaceCreationCompleted {
        place: BASE,
        enclosing_place: None,
        name: Some("Base".into()),
        reason: "test".into(),
        docks: None,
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
    for fact in retention {
        record(&mut kernel, 0, fact.clone()).expect("accepted");
    }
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

pub fn now(kernel: &Kernel) -> u64 {
    kernel
        .fact_log()
        .facts()
        .last()
        .map_or(0, |fact| fact.tick())
}

/// An intention of one of the characters; some draws make it refused.
pub fn intent(id: u64, author: u64, logbook: u64) -> Intent {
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

pub fn leaving(vessel: u64) -> FactPayload {
    FactPayload::VesselDepartureOccurred {
        vessel: EntityId(vessel),
        base: "B1".into(),
    }
}

pub fn robot_entry(robot: u64, logbook: u64) -> FactPayload {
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

pub fn test_type(name: &str, extra: &str) -> FactTypeDefinition {
    rule_loader::load_fact_type(&format!(
        r#"{{"$id": "schemas/facts/{name}.v1.schema.json", "title": "{name}",
            "x-kinds": ["world"], "x-emitters": ["world-engine"],
            "type": "object", "additionalProperties": false, "required": ["k", "v"],
            "properties": {{"k": {{"type": "integer"}}, "v": {{"type": "integer"}}}}{extra}}}"#
    ))
    .expect("loadable schema")
}

/// Reproducible pseudo-random samples (no global generator).
pub struct Draws {
    pub seed: u64,
    pub count: u64,
}

impl Draws {
    pub fn between(&mut self, low: u64, high: u64) -> u64 {
        self.count += 1;
        low + philox4x64_10([self.count, 0, 0, 0], [self.seed, 11])[0] % (high - low + 1)
    }

    pub fn pick<T: Copy>(&mut self, among: &[T]) -> T {
        among[self.between(0, among.len() as u64 - 1) as usize]
    }
}

/// The number of ways of calling `step` draws from.
pub const WAYS: u64 = 12;

/// One call drawn among every way of writing, accepted or refused: the way drawn, whether it
/// was accepted, and the answer.
pub fn step(kernel: &mut Kernel, draws: &mut Draws) -> (u64, bool, String) {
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
pub fn found_station(kernel: &mut Kernel, tick: u64, station: u64) {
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
