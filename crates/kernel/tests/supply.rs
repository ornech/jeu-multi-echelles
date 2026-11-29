//! Technical guarantees of `specs/noyau/service-de-ravitaillement.md`, section 6, RS-T01 to
//! RS-T06 and RS-T08 to RS-T11, and of the two rules it serves
//! (`specs/regles/depart-de-ravitaillement.md`, `specs/regles/quantite-d-un-caisson.md`).
//! RS-T07 is carried by the frozen reference hashes (`live_state_reference.rs`,
//! `canonical_reference.rs`), which this component leaves unchanged. Stations, goods and values
//! are those of the tests.

mod common;
mod market_support;
mod population_support;
mod supply_support;

use std::collections::BTreeMap;

use kernel::{
    AdmissionCause, FactPayload, Inputs, Kernel, Market, RegionState, SubmitError, TypeRef,
    evaluate, philox4x64_10,
};
use market_support::{Line, TICK_MS, fields, rule_file, set_production};
use supply_support::*;

const PREFIXES: [&str; 3] = ["supply.", "cargo.", "vessel."];

fn carrier() -> i64 {
    i64::try_from(CARRIER).unwrap()
}

fn values(pairs: &[(&str, i64)]) -> BTreeMap<String, i64> {
    fields(pairs)
}

fn call(station: i64, other: i64, here: i64, there: i64) -> BTreeMap<String, i64> {
    values(&[
        ("vessel_id", carrier()),
        ("station", station),
        ("other_station", other),
        ("loadable_here", here),
        ("loadable_there", there),
    ])
}

fn answer(load: i64, relocate: i64) -> BTreeMap<String, i64> {
    values(&[("load", load), ("relocate", relocate)])
}

/// Stocks after the deadline of tick 1: B lacks 16 000 of good 1 and 7 000 of good 2, which A
/// holds beyond its reserve by 99 600 and 5 000; A lacks 3 500 of good 3, B holds 2 600 beyond
/// its reserve.
fn by_hand() -> Vec<Line> {
    vec![
        line(A, 1, 100_100, 100, 0),
        line(B, 1, 9_000, 5_000, 0),
        line(B, 2, 3_000, 2_000, 0),
        priced(line(A, 2, 5_500, 100, 0), 20_000),
        line(A, 3, 1_500, 1_000, 0),
        priced(line(B, 3, 3_100, 100, 0), 5_000),
        // Counted in another unit than the containers: it does not travel.
        line(A, OTHER_UNIT_GOOD, 50_100, 100, 0),
        line(B, OTHER_UNIT_GOOD, 5_000, 5_000, 0),
    ]
}

/// The first call of a world with `lines` and the balance `funds` at B, and its answer.
fn first_call(lines: Vec<Line>, funds: i64) -> (BTreeMap<String, i64>, BTreeMap<String, i64>) {
    let setup = Setup {
        lines,
        balances: [1_000_000_000_000, funds],
        ..Setup::default()
    };
    let mut kernel = world(&setup);
    kernel.advance_to(1).expect("advanced");
    let due = facts(&kernel, "supply.call.due");
    let assessed = facts(&kernel, "supply.call.assessed");
    assert_eq!((due.len(), assessed.len()), (1, 1), "{due:?}");
    (due[0].1.clone(), assessed[0].1.clone())
}

/// RS-T01 (section 3.3).
#[test]
fn rs_t01_shortage_surplus_and_loadable_quantity_are_those_computed_by_hand() {
    let (due, assessed) = first_call(by_hand(), 1_000_000_000_000);
    assert_eq!(due, call(A, B, 21_000, 2_600));
    assert_eq!(assessed, answer(1, 0));
    // The balance of B pays 5 000 of good 2, which lacks most in proportion, then only 5 000
    // of good 1.
    let (due, assessed) = first_call(by_hand(), 150_000_000);
    assert_eq!(due, call(A, B, 10_000, 2_600));
    assert_eq!(assessed, answer(1, 0));
    // An empty account: nothing to load here, too little over there.
    let (due, assessed) = first_call(by_hand(), 0);
    assert_eq!(due, call(A, B, 0, 2_600));
    assert_eq!(assessed, answer(0, 0));
}

/// RS-T01: the reference consumption is the one of the inhabitants when the station has them.
#[test]
fn rs_t01_the_normal_reserve_follows_the_inhabitants() {
    use population_support::{
        ORGANIZATION, authority, category, cohort, consumption, define_population_reasons,
        organization,
    };
    let setup = Setup {
        lines: vec![line(A, 1, 100_100, 100, 0), line(B, 1, 9_000, 5_000, 0)],
        ..Setup::default()
    };
    let mut kernel = world(&setup);
    market_support::define_reasons(&mut kernel, &[]);
    define_population_reasons(&mut kernel);
    let station = u64::try_from(B).unwrap();
    accept(
        &mut kernel,
        vec![
            organization(35, ORGANIZATION),
            authority(station, ORGANIZATION),
            category(1, ORGANIZATION),
            consumption(1, 1, 1_000, LONG_PERIOD_MS),
            cohort(101, station, 1, 3_000),
        ],
    );
    kernel.advance_to(1).expect("advanced");
    // 3 000 demanded, so a reserve of 12 000 and 6 000 left: not the 5 000 of the line.
    assert_eq!(facts(&kernel, "supply.call.due")[0].1, call(A, B, 6_000, 0));
}

/// B lacks 25 000 of good 1 after the deadline of tick 1; A holds plenty.
fn shipping() -> Setup {
    Setup {
        fuel: 10_000,
        lines: vec![line(A, 1, 100_100, 100, 0), line(B, 1, 25_000, 10_000, 0)],
        ..Setup::default()
    }
}

/// The due fact of a container; `affordable` falls as B pays.
fn container_due(
    container: i64,
    shortage: i64,
    surplus: i64,
    affordable: i64,
) -> BTreeMap<String, i64> {
    values(&[
        ("vessel_id", carrier()),
        ("seller", A),
        ("buyer", B),
        ("container", container),
        ("good", 1),
        ("shortage", shortage),
        ("surplus", surplus),
        ("capacity", CAPACITY),
        ("affordable", affordable),
    ])
}

fn quantity(quantity: i64) -> BTreeMap<String, i64> {
    values(&[("quantity", quantity)])
}

fn bought(container: i64, quantity: i64) -> BTreeMap<String, i64> {
    values(&[
        ("container", container),
        ("seller", A),
        ("buyer", B),
        ("good", 1),
        ("quantity", quantity),
        ("unit_price", 10_000),
    ])
}

fn unloaded(container: i64, quantity: i64) -> BTreeMap<String, i64> {
    values(&[
        ("container", container),
        ("station", B),
        ("good", 1),
        ("quantity", quantity),
    ])
}

/// A fact of the cycle: its tick, its type and, when the test fixes them, its fields.
type Expected = (u64, &'static str, Option<BTreeMap<String, i64>>);

/// RS-T02 (sections 3.4 to 3.7).
#[test]
fn rs_t02_a_full_cycle_gives_the_expected_facts_at_the_expected_ticks() {
    let mut kernel = world(&shipping());
    kernel.advance_to(LONG_PERIOD).expect("advanced");
    assert_eq!(kernel.check_live_state(), Ok(()));
    let found: Vec<Entry> = entries(&kernel, &PREFIXES)
        .into_iter()
        .filter(|entry| entry.0 > 0)
        .collect();
    let mut expected: Vec<Expected> = vec![
        (1, "supply.call.due", Some(call(A, B, 25_000, 0))),
        (1, "supply.call.assessed", Some(answer(1, 0))),
    ];
    for (tick, container, [shortage, surplus, affordable], taken) in [
        (16, 9_001, [25_000, 99_600, 100_000_000], 10_000),
        (31, 9_002, [15_000, 89_600, 99_990_000], 10_000),
        (46, 9_003, [5_000, 79_600, 99_980_000], 5_000),
    ] {
        let due = container_due(container, shortage, surplus, affordable);
        expected.push((tick, "supply.container.due", Some(due)));
        expected.push((tick, "supply.container.assessed", Some(quantity(taken))));
        let purchase = bought(container, taken);
        expected.push((tick, "cargo.container.purchased", Some(purchase)));
    }
    let refuel = values(&[
        ("vessel_id", carrier()),
        ("station", A),
        ("quantity", 14_000),
    ]);
    let departure = values(&[
        ("vessel_id", carrier()),
        ("destination", B),
        ("acceleration", LIMIT),
    ]);
    expected.extend([
        (46, "vessel.refuel.completed", Some(refuel)),
        (46, "vessel.destination.programmed", Some(departure)),
        // 3 100 440 ms of flight from 2 760 000 ms end during tick 98.
        (98, "vessel.flight.arrived", None),
        (98, "vessel.docking.completed", None),
        (
            113,
            "cargo.container.unloaded",
            Some(unloaded(9_001, 10_000)),
        ),
        (
            128,
            "cargo.container.unloaded",
            Some(unloaded(9_002, 10_000)),
        ),
        (
            143,
            "cargo.container.unloaded",
            Some(unloaded(9_003, 5_000)),
        ),
        (143, "supply.call.due", Some(call(B, A, 0, 0))),
        (143, "supply.call.assessed", Some(answer(0, 0))),
    ]);
    let shape: Vec<(u64, &str)> = found.iter().map(|e| (e.0, e.1.as_str())).collect();
    let wanted: Vec<(u64, &str)> = expected.iter().map(|e| (e.0, e.1)).collect();
    assert_eq!(shape, wanted);
    for (entry, (_, _, fields)) in found.iter().zip(&expected) {
        if let Some(fields) = fields {
            assert_eq!(&entry.2, fields, "tick {}, {}", entry.0, entry.1);
        }
    }
    // Each fact the service writes is caused by what triggered it.
    let log: Vec<_> = kernel.fact_log().iter().cloned().collect();
    let named = |id: &str| {
        let cause = log.iter().find(|fact| fact.id() == id).expect("a cause");
        declared(cause).expect("declared").0.to_string()
    };
    for fact in log.iter().filter(|fact| fact.tick() > 0) {
        let Some((name, _)) = declared(fact) else {
            continue;
        };
        let cause = fact.causation().map(named);
        let expected = match name {
            "cargo.container.purchased" | "vessel.refuel.completed" => {
                Some("supply.container.assessed")
            }
            "vessel.destination.programmed" => Some("supply.container.assessed"),
            "cargo.container.unloaded" => Some("vessel.docking.completed"),
            _ => continue,
        };
        assert_eq!(cause.as_deref(), expected, "{name}");
    }
}

/// Section 8: goods displayed at zero are affordable without limit; the rule still computes.
#[test]
fn free_goods_are_bought_up_to_the_other_limits() {
    let mut setup = shipping();
    // A line without any deadline before the end: its price stays at zero.
    setup.lines[0] = Line {
        first_deadline_ms: LONG_PERIOD_MS,
        initial_price: 0,
        ..setup.lines[0]
    };
    setup.balances = [0, 0];
    let mut kernel = world(&setup);
    let reactions = kernel.advance_to(46).expect("advanced");
    assert!(reactions.errors.is_empty(), "{reactions:?}");
    assert_eq!(facts(&kernel, "cargo.container.purchased").len(), 3);
}

/// Section 3.6: the acceleration of the service, or what the mass at departure allows.
#[test]
fn a_heavy_carrier_leaves_at_the_acceleration_its_mass_allows() {
    let setup = Setup {
        thrust: 800_000,
        ..shipping()
    };
    let mut kernel = world(&setup);
    kernel.advance_to(46).expect("advanced");
    // 800 000 N over 60 000 + 25 000 + 24 000 kg.
    let departure = facts(&kernel, "vessel.destination.programmed");
    assert_eq!(departure.len(), 1);
    assert_eq!(departure[0].1["acceleration"], 7_339);
}

/// RS-S2, section 8: nothing to take here, enough over there; empty, the carrier goes, and
/// decides again on docking.
#[test]
fn an_empty_carrier_goes_where_the_goods_are_and_loads_there() {
    let setup = Setup {
        lines: vec![line(B, 1, 100_100, 100, 0), line(A, 1, 25_000, 10_000, 0)],
        ..Setup::default()
    };
    let mut kernel = world(&setup);
    kernel.advance_to(1).expect("advanced");
    assert_eq!(
        facts(&kernel, "supply.call.due")[0].1,
        call(A, B, 0, 25_000)
    );
    assert_eq!(facts(&kernel, "supply.call.assessed")[0].1, answer(0, 1));
    // A full tank: nothing to refuel.
    assert!(facts(&kernel, "vessel.refuel.completed").is_empty());
    assert_eq!(facts(&kernel, "vessel.destination.programmed").len(), 1);
    // 3 100 440 ms of flight from 60 000 ms end during tick 53.
    kernel.advance_to(53).expect("advanced");
    let due = facts(&kernel, "supply.call.due");
    assert_eq!(due.len(), 2);
    assert_eq!((due[1].0, &due[1].1), (53, &call(B, A, 25_000, 0)));
    kernel.advance_to(68).expect("advanced");
    let purchases = facts(&kernel, "cargo.container.purchased");
    assert_eq!(purchases.len(), 1);
    assert_eq!(purchases[0].1["buyer"], A);
}

/// Section 8: a scenario that moves the carrier during a loading abandons it.
#[test]
fn a_moved_carrier_abandons_its_loading() {
    let mut kernel = world(&shipping());
    let away = [
        ("vessel_id", carrier()),
        ("destination", C),
        ("acceleration", LIMIT),
    ];
    send(&mut kernel, 5, "vessel.destination.programmed", &away).expect("moved");
    kernel.advance_to(500).expect("advanced");
    assert_eq!(berth(&kernel), Some(C));
    assert!(facts(&kernel, "supply.container.due").is_empty());
    assert_eq!(facts(&kernel, "supply.call.due").len(), 1);
    assert_eq!(kernel.check_live_state(), Ok(()));
}

/// Section 8: a scenario that empties a container during an unloading abandons it.
#[test]
fn a_container_emptied_by_a_scenario_abandons_the_unloading() {
    let mut kernel = world(&shipping());
    let values = [
        ("container", 9_002),
        ("station", B),
        ("good", 1),
        ("quantity", 10_000),
    ];
    send(&mut kernel, 100, "cargo.container.unloaded", &values).expect("emptied");
    kernel.advance_to(500).expect("advanced");
    assert_eq!(facts(&kernel, "cargo.container.unloaded").len(), 1);
    assert_eq!(carried(&kernel), 15_000);
    assert_eq!(kernel.check_live_state(), Ok(()));
}

/// RS-I8: without a service, the same world receives no fact of the service.
#[test]
fn a_world_without_service_receives_no_new_fact() {
    let mut kernel = bare_world(&shipping());
    kernel.advance_to(2 * LONG_PERIOD).expect("advanced");
    assert!(entries(&kernel, &["supply."]).is_empty());
    assert!(facts(&kernel, "cargo.container.purchased").is_empty());
}

/// Two stations that each export one good to the other, with random productions, demands,
/// stocks, balances, periods and handling times.
fn random_setup(seed: u64) -> Setup {
    let draw = |i, low, high| between(seed, i, low, high);
    let period = draw(0, 20, 300) * TICK_MS;
    let mut lines = Vec::new();
    for (i, station) in (0..).zip([A, B]) {
        for good in [1, 2] {
            let base = 100 * i + 10 * u64::try_from(good).unwrap();
            let exports = (station == A) == (good == 1);
            let demand = draw(base, 0, 6_000);
            let production = if exports {
                draw(base + 1, 0, 20_000)
            } else {
                draw(base + 1, 0, 1_000)
            };
            let price = draw(base + 2, 1_000, 50_000);
            let drawn = Line {
                period_ms: period,
                initial_price: price,
                reference_price: price,
                demand_sensitivity: draw(base + 3, 0, 500),
                price_sensitivity: draw(base + 4, 0, 500),
                ..line(station, good, draw(base + 5, 0, 60_000), demand, production)
            };
            lines.push(drawn);
        }
    }
    let funds = |i| match draw(i, 0, 3) {
        0 => draw(i + 1, 0, 100_000_000),
        _ => draw(i + 1, 0, 100_000_000_000),
    };
    Setup {
        handling_ms: draw(1, 1, 30 * TICK_MS),
        balances: [funds(400), funds(402)],
        lines,
        ..Setup::default()
    }
}

/// A random world run to `last`, with random cuts: a production stopped or set again, the
/// carrier sent elsewhere when it is idle, then sent back.
fn random_run(seed: u64, last: u64) -> (Kernel, Setup) {
    let setup = random_setup(seed);
    let mut kernel = world(&setup);
    let draw = |i, low, high| between(seed, 10_000 + i, low, high);
    let mut tick = 0;
    let mut turn = 0u64;
    while tick < last {
        turn += 1;
        tick += u64::try_from(draw(10 * turn, 30, 250)).unwrap();
        let reactions = kernel.advance_to(tick).expect("advanced");
        assert!(reactions.errors.is_empty(), "seed {seed}: {reactions:?}");
        assert!(reactions.refusals.is_empty(), "seed {seed}: {reactions:?}");
        let index = usize::try_from(draw(10 * turn + 1, 0, 3)).unwrap();
        let cut = &setup.lines[index];
        match draw(10 * turn + 2, 0, 7) {
            0 => {
                set_production(&mut kernel, tick, cut.station, cut.good, 0).expect("stopped");
            }
            1 => {
                set_production(&mut kernel, tick, cut.station, cut.good, cut.production)
                    .expect("set again");
            }
            2 if berth(&kernel).is_some() && carried(&kernel) == 0 => {
                let to = if berth(&kernel) == Some(C) { A } else { C };
                let away = [
                    ("vessel_id", carrier()),
                    ("destination", to),
                    ("acceleration", 5_000),
                ];
                // Refused when the vessel burns its last fuel elsewhere: part of the draw.
                let _ = send(&mut kernel, tick, "vessel.destination.programmed", &away);
            }
            3 if berth(&kernel) == Some(C) => {
                let values = [
                    ("vessel_id", carrier()),
                    ("station", C),
                    ("quantity", 1_000),
                ];
                let _ = send(&mut kernel, tick, "vessel.refuel.completed", &values);
                let back = [
                    ("vessel_id", carrier()),
                    ("destination", B),
                    ("acceleration", 5_000),
                ];
                let _ = send(&mut kernel, tick, "vessel.destination.programmed", &back);
            }
            _ => {}
        }
    }
    (kernel, setup)
}

/// RS-T03 (RS-I1) and RS-T04 (RS-I2 to RS-I4): the balances and each good keep their sum, and
/// every purchase respects the surplus of the seller, the shortage of the buyer and its
/// balance. RS-T05 (RS-I5, RS-I6): a call answers a trigger of its tick, one per tick at most,
/// and each departure carries goods or goes after enough of them.
#[test]
fn rs_t03_to_t05_random_worlds_conserve_and_respect_the_bounds() {
    let (mut purchases, mut unloadings, mut relocations, mut loadings) = (0, 0, 0, 0);
    for seed in 0..40 {
        let (kernel, setup) = random_run(seed, 4_000);
        assert_eq!(kernel.check_live_state(), Ok(()), "seed {seed}");
        let mut market = Market::default();
        let mut balances = BTreeMap::from([(A, setup.balances[0]), (B, setup.balances[1])]);
        let total: i64 = balances.values().sum();
        // Contents as (good, quantity, owner), by container.
        let mut contents: BTreeMap<i64, (i64, i64, i64)> = BTreeMap::new();
        let mut books: BTreeMap<i64, i64> = BTreeMap::new();
        for line in &setup.lines {
            *books.entry(line.good).or_default() += line.initial_stock;
        }
        let log: Vec<_> = kernel.fact_log().iter().cloned().collect();
        let mut called = None;
        let mut declared_lines = 0;
        // What the last answered call found over there, and whether it said to go empty.
        let mut there = 0;
        let mut going_empty = false;
        for (position, fact) in log.iter().enumerate() {
            let at = format!("seed {seed}, fact {}", fact.id());
            let Some((name, f)) = declared(fact) else {
                continue;
            };
            let cause = || {
                let id = fact.causation().expect("caused");
                log.iter().find(|other| other.id() == id).expect("a cause")
            };
            match name {
                "cargo.container.purchased" => {
                    let (buyer, seller) = (f["buyer"], f["seller"]);
                    let reserve = |station| {
                        let line = market.line(station, f["good"]).expect("a line");
                        (line.reference_demand * line.coverage, line.stock)
                    };
                    let held: i64 = contents
                        .values()
                        .filter(|c| (c.0, c.2) == (f["good"], buyer))
                        .map(|c| c.1)
                        .sum();
                    let (wanted, stock) = reserve(seller);
                    assert!(
                        f["quantity"] <= stock - wanted,
                        "{at}: the seller's reserve"
                    );
                    let (wanted, stock) = reserve(buyer);
                    assert!(f["quantity"] <= wanted - stock - held, "{at}: the shortage");
                    let amount = f["quantity"] * f["unit_price"];
                    assert!(amount <= balances[&buyer], "{at}: the balance");
                    *balances.get_mut(&buyer).unwrap() -= amount;
                    *balances.get_mut(&seller).unwrap() += amount;
                    let content = (f["good"], f["quantity"], buyer);
                    assert!(contents.insert(f["container"], content).is_none(), "{at}");
                    purchases += 1;
                }
                "cargo.container.unloaded" => {
                    assert!(contents.remove(&f["container"]).is_some(), "{at}");
                    unloadings += 1;
                }
                "supply.container.assessed" if f["quantity"] > 0 => {
                    let next = &log[position + 1];
                    let (name, purchase) = declared(next).expect("a purchase");
                    assert_eq!(name, "cargo.container.purchased", "{at}");
                    assert_eq!(purchase["quantity"], f["quantity"], "{at}");
                    assert_eq!(next.causation(), Some(fact.id()), "{at}");
                }
                "supply.call.due" => {
                    assert_ne!(called.replace(fact.tick()), Some(fact.tick()), "{at}");
                    let trigger = cause();
                    assert_eq!(trigger.tick(), fact.tick(), "{at}");
                    let kind = declared(trigger).expect("declared").0;
                    let triggers = [
                        "market.period.due",
                        "vessel.docking.completed",
                        "cargo.container.unloaded",
                    ];
                    assert!(triggers.contains(&kind), "{at}: {kind}");
                    assert!(contents.is_empty(), "{at}: a call while carrying");
                    there = f["loadable_there"];
                }
                "supply.call.assessed" => {
                    loadings += f["load"];
                    going_empty = f["relocate"] == 1;
                }
                "vessel.destination.programmed" if fact.causation().is_some() => {
                    if contents.is_empty() {
                        assert!(going_empty && there >= 10_000, "{at}: an idle departure");
                        relocations += 1;
                    }
                    going_empty = false;
                }
                "market.flows.applied" => {
                    *books.get_mut(&f["good"]).unwrap() += f["produced"] - f["consumed"];
                }
                "market.line.declared" => declared_lines += 1,
                _ => {}
            }
            market.apply(fact).expect("replayable");
            if declared_lines < setup.lines.len() {
                continue;
            }
            assert_eq!(balances.values().sum::<i64>(), total, "{at}");
            for (good, expected) in &books {
                let stocks: i64 = [A, B]
                    .iter()
                    .map(|station| market.line(*station, *good).unwrap().stock)
                    .sum();
                let carried: i64 = contents
                    .values()
                    .filter(|c| c.0 == *good)
                    .map(|c| c.1)
                    .sum();
                assert_eq!(stocks + carried, *expected, "{at}, good {good}");
            }
        }
        for (station, expected) in balances {
            let found = kernel.credit_balance(id(station));
            assert_eq!(found, Some(expected), "seed {seed}");
        }
    }
    // The runs exercise what they check.
    assert!(purchases > 300, "{purchases} purchases");
    assert!(unloadings > 300, "{unloadings} unloadings");
    assert!(relocations > 50, "{relocations} empty departures");
    assert!(loadings > 100, "{loadings} loadings");
}

/// RS-T06 (RS-I7): a snapshot taken during a loading, a flight or an unloading gives the same
/// next facts.
#[test]
fn rs_t06_a_snapshot_during_any_operation_gives_the_same_following_facts() {
    for tick in [1, 5, 31, 60, 100, 113] {
        let mut kernel = world(&shipping());
        kernel.advance_to(tick).expect("advanced");
        let snapshot = kernel.snapshot(tick).expect("taken");
        let log = kernel.fact_log().clone();
        let head = log.head();
        let mut restored = Kernel::restore(&snapshot, log, head).expect("restored");
        for kernel in [&mut kernel, &mut restored] {
            kernel.advance_to(1_200).expect("advanced");
            assert_eq!(kernel.check_live_state(), Ok(()), "tick {tick}");
        }
        assert_eq!(restored.fact_log(), kernel.fact_log(), "tick {tick}");
        let hashes = [kernel, restored].map(|mut k| k.snapshot(1_201).expect("taken").state_hash());
        assert_eq!(hashes[0], hashes[1], "tick {tick}");
    }
}

/// RS-I7: the same random world gives the same facts twice.
#[test]
fn rs_i7_the_same_facts_give_the_same_decisions() {
    for seed in 0..4 {
        let [first, second] = [0, 1].map(|_| random_run(seed, 1_500).0);
        assert_eq!(first.fact_log(), second.fact_log(), "seed {seed}");
    }
}

/// RS-T08 (section 3.9).
#[test]
fn rs_t08_each_refused_declaration_leaves_everything_unchanged() {
    let carrier_vessel = CARRIER;
    let cases: [(&str, u64, [i64; 2], i64, i64); 9] = [
        ("supply_unknown_vessel", 77, [A, B], LIMIT, HANDLING_MS),
        (
            "supply_no_container",
            BARE_VESSEL,
            [A, B],
            LIMIT,
            HANDLING_MS,
        ),
        (
            "supply_unknown_station",
            carrier_vessel,
            [A, 77],
            LIMIT,
            HANDLING_MS,
        ),
        (
            "supply_same_station",
            carrier_vessel,
            [A, A],
            LIMIT,
            HANDLING_MS,
        ),
        (
            "supply_unattached_station",
            carrier_vessel,
            [A, UNATTACHED],
            LIMIT,
            HANDLING_MS,
        ),
        (
            "supply_no_account",
            carrier_vessel,
            [NO_ACCOUNT, B],
            LIMIT,
            HANDLING_MS,
        ),
        ("supply_bad_value", carrier_vessel, [A, B], 0, HANDLING_MS),
        ("supply_bad_value", carrier_vessel, [A, B], LIMIT, 0),
        ("supply_bad_value", carrier_vessel, [A, B], LIMIT, -1),
    ];
    let attempt = |kernel: &mut Kernel, code: &str, case: (u64, [i64; 2], i64, i64)| {
        kernel.advance_to(1).expect("advanced");
        let log = kernel.fact_log().clone();
        let hash = kernel.clone().snapshot(1).expect("taken").state_hash();
        let (vessel, stations, acceleration, handling) = case;
        let refused = declare_service(kernel, 1, vessel, stations, acceleration, handling);
        match refused.expect_err(code) {
            SubmitError::Supply(error) => assert_eq!(error.code(), code),
            other => panic!("{code}: {other:?}"),
        }
        assert_eq!(kernel.fact_log(), &log, "{code}");
        let after = kernel.clone().snapshot(1).expect("taken").state_hash();
        assert_eq!(after, hash, "{code}");
    };
    for (code, vessel, stations, acceleration, handling) in cases {
        let mut kernel = bare_world(&shipping());
        attempt(
            &mut kernel,
            code,
            (vessel, stations, acceleration, handling),
        );
    }
    let mut kernel = world(&shipping());
    let again = (CARRIER, [B, C], LIMIT, HANDLING_MS);
    attempt(&mut kernel, "supply_service_exists", again);
}

/// Section 3.2: the due facts are the component's, and no rule declares a service.
#[test]
fn only_the_component_calls_a_carrier_and_no_rule_declares_a_service() {
    let mut kernel = world(&shipping());
    let injected = send(
        &mut kernel,
        0,
        "supply.call.due",
        &[
            ("vessel_id", carrier()),
            ("station", A),
            ("other_station", B),
            ("loadable_here", 20_000),
            ("loadable_there", 0),
        ],
    );
    assert!(matches!(injected, Err(SubmitError::EmitterNotAllowed)));
    let mut definition = rule_file("supply_departure");
    definition.key = "test_declaring".to_string();
    definition.emissions[0].fact = TypeRef {
        name: "supply.service.declared".to_string(),
        version: 1,
    };
    let refused = kernel.record_rules(0, Vec::new(), vec![definition]);
    match refused {
        Err(SubmitError::Admission(error)) => {
            assert_eq!(error.cause, AdmissionCause::UnhandledType);
        }
        other => panic!("{other:?}"),
    }
}

/// RS-T09 (section 3.8): once old facts are deleted, the purchases are still read.
#[test]
fn rs_t09_the_purchases_remain_readable_after_the_deletion_of_old_facts() {
    let mut kernel = world(&shipping());
    accept_later(&mut kernel);
    kernel.advance_to(600).expect("advanced");
    let before = facts(&kernel, "cargo.container.purchased");
    assert_eq!(before.len(), 3);
    let snapshot = kernel.snapshot(600).expect("taken");
    let verified = kernel.verify_snapshot(&snapshot).expect("verified");
    let deletion = kernel.delete_old_facts(&verified).expect("deleted");
    assert!(deletion.removed > 0);
    assert_eq!(facts(&kernel, "cargo.container.purchased"), before);
    assert!(facts(&kernel, "supply.container.due").is_empty());
}

/// Keeps purchases for good and the other ordinary facts a hundred ticks.
fn accept_later(kernel: &mut Kernel) {
    market_support::define_reasons(kernel, &[]);
    accept(
        kernel,
        vec![
            FactPayload::RetentionDurationDefined {
                duration_ms: 100 * TICK_MS,
                reason: "test".to_string(),
            },
            FactPayload::RetentionKindDefined {
                fact_type: "cargo.container.purchased".to_string(),
                ledger_reason: None,
                reason: "test".to_string(),
            },
        ],
    );
}

/// RS-T10 (RS-I9): no data identifier is written in the component.
#[test]
fn rs_t10_the_component_names_no_data_identifier() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut ids = Vec::new();
    for file in [
        "unite.json",
        "motif_comptable.json",
        "propriete.json",
        "bien.json",
        "corps.json",
    ] {
        let path = root.join("../../data/catalogue").join(file);
        let text = std::fs::read_to_string(&path).expect("readable catalogue file");
        let rows: Vec<serde_json::Value> = serde_json::from_str(&text).expect("JSON rows");
        assert!(!rows.is_empty(), "{file}");
        for row in rows {
            ids.push(row["id"].as_str().expect("an identifier").to_string());
        }
    }
    // A module is a sheet, named by its identifier.
    let sheets = std::fs::read_dir(root.join("../../data/catalogue/modules")).expect("modules");
    let known = ids.len();
    for entry in sheets {
        let path = entry.expect("an entry").path();
        let stem = path.file_stem().expect("a name");
        ids.push(stem.to_string_lossy().into_owned());
    }
    assert!(ids.len() > known, "the guard must know the modules");
    let source = std::fs::read_to_string(root.join("src/supply.rs")).expect("readable source");
    let mut literals = 0;
    for line in source.lines() {
        let line = line.split("//").next().unwrap_or("");
        for literal in line.split('"').skip(1).step_by(2) {
            literals += 1;
            assert!(!ids.contains(&literal.to_string()), "{literal}");
        }
        // Neither the threshold of the rule nor the values of the service are in the code.
        let digits: String = line.chars().filter(|c| *c != '_').collect();
        for value in ["10000", "9810", "900000"] {
            assert!(!digits.contains(value), "{line}");
        }
    }
    assert!(literals > 10, "the guard must read the component");
}

/// RS-T11 (RS-S6): after a cut of 26 weeks, the carrier travels both ways again.
#[test]
fn rs_t11_after_a_long_cut_the_carrier_travels_both_ways_again() {
    const WEEK: u64 = 10_080;
    let period = i64::try_from(WEEK).unwrap() * TICK_MS;
    let weekly = |station, good, demand, production| Line {
        period_ms: period,
        ..line(station, good, 4 * demand, demand, production)
    };
    let setup = Setup {
        lines: vec![
            weekly(A, 1, 2_000, 20_000),
            weekly(B, 1, 18_000, 0),
            weekly(B, 2, 2_000, 20_000),
            weekly(A, 2, 18_000, 0),
        ],
        ..Setup::default()
    };
    let mut kernel = world(&setup);
    let cut = 4 * WEEK + 5_000;
    kernel.advance_to(cut).expect("advanced");
    assert!(berth(&kernel).is_some() && carried(&kernel) == 0);
    let to = |destination| {
        [
            ("vessel_id", carrier()),
            ("destination", destination),
            ("acceleration", LIMIT),
        ]
    };
    send(&mut kernel, cut, "vessel.destination.programmed", &to(C)).expect("sent away");
    let back = cut + 26 * WEEK;
    kernel.advance_to(back).expect("advanced");
    assert_eq!(berth(&kernel), Some(C));
    let before = facts(&kernel, "cargo.container.purchased").len();
    let values = [
        ("vessel_id", carrier()),
        ("station", C),
        ("quantity", 1_000),
    ];
    send(&mut kernel, back, "vessel.refuel.completed", &values).expect("refuelled");
    send(&mut kernel, back, "vessel.destination.programmed", &to(A)).expect("sent back");
    kernel.advance_to(back + 8 * WEEK).expect("advanced");
    let resumed = facts(&kernel, "cargo.container.purchased").split_off(before);
    for buyer in [A, B] {
        let trips = resumed.iter().filter(|p| p.1["buyer"] == buyer).count();
        assert!(trips > 8, "buyer {buyer}: {trips} containers");
    }
}

fn run_rule(key: &str, inputs: &[(&str, i64)]) -> BTreeMap<String, i64> {
    let rule = rule_file(key);
    let inputs = Inputs {
        properties: fields(inputs),
        ..Inputs::default()
    };
    let evaluation = evaluate(&rule, &inputs).expect("evaluated");
    assert_eq!(evaluate(&rule, &inputs).as_ref(), Ok(&evaluation));
    assert_eq!(evaluation.facts.len(), 1);
    evaluation.facts[0].fields.clone()
}

/// `specs/regles/depart-de-ravitaillement.md`: the cases of the example, at the bounds.
#[test]
fn the_departure_rule_gives_the_three_cases_of_its_example() {
    for (here, there, load, relocate) in [
        (6_000, 40_000, 0, 1),
        (12_000, 0, 1, 0),
        (12_000, 40_000, 1, 0),
        (6_000, 9_999, 0, 0),
        (9_999, 10_000, 0, 1),
        (10_000, 10_000, 1, 0),
        (0, 0, 0, 0),
    ] {
        let found = run_rule(
            "supply_departure",
            &[
                ("supply_loadable_here", here),
                ("supply_loadable_there", there),
            ],
        );
        assert_eq!(found, answer(load, relocate), "{here}, {there}");
    }
}

fn container_quantity(limits: [i64; 4]) -> i64 {
    let [shortage, surplus, capacity, affordable] = limits;
    run_rule(
        "supply_container",
        &[
            ("supply_shortage", shortage),
            ("supply_surplus", surplus),
            ("supply_capacity", capacity),
            ("supply_affordable", affordable),
        ],
    )["quantity"]
}

/// `specs/regles/quantite-d-un-caisson.md`: the example, then the smallest of the four.
#[test]
fn the_container_rule_gives_the_smallest_of_its_four_limits() {
    for (limits, expected) in [
        ([25_000, 57_000, 10_000, 80_000], 10_000),
        ([7_000, 57_000, 10_000, 80_000], 7_000),
        ([25_000, 57_000, 10_000, 4_000], 4_000),
        ([25_000, 0, 10_000, 80_000], 0),
        ([25_000, 57_000, 10_000, i64::MAX / 2], 10_000),
    ] {
        assert_eq!(container_quantity(limits), expected, "{limits:?}");
    }
    for i in 0..500 {
        let drawn = philox4x64_10([i, 0, 0, 0], [3, 22]);
        let limits = drawn.map(|d| i64::try_from(d % 100_000).unwrap());
        let smallest = limits.into_iter().min().unwrap();
        assert_eq!(container_quantity(limits), smallest, "{limits:?}");
    }
}
