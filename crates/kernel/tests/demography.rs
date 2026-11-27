//! Technical guarantees of the demography (`specs/regles/demographie.md`, DM-T01 to DM-T07,
//! DM-T09 and its limit cases; DM-T08 is on the reference world, in `crates/world`). Every
//! name and value here is test data.

mod market_support;
mod population_support;

use std::collections::BTreeMap;

use kernel::{
    Emitter, EntityId, FactKind, FactLog, FactPayload, Kernel, Population, Snapshot, SubmitError,
    TypeRef, WorldTime, philox4x64_10, replay, replay_from_snapshot, state_hash,
};
use market_support::{Line, TICK_MS, declare, facts_of, fields, kernel_with, rules};
use population_support::{
    ARRIVAL, BIRTH, DEATH, ORGANIZATION, authority, category, children, cohort, consumption,
    define_population_reasons, demography, demography_types, departure, entered, good, left, moved,
    organization, place, population, record, record_demography_rule, record_departure_rule, weight,
};

/// Period of the lines and consumptions of these tests: two ticks.
const PERIOD: i64 = 2 * TICK_MS;
/// Identifier, station and category of the cohorts of the random runs.
const COHORTS: [(u64, u64, i64); 4] = [(101, 1, 1), (102, 1, 2), (201, 2, 1), (202, 2, 2)];
/// Births, deaths, years of childhood, child consumption, crisis threshold, recoverable share
/// and catch-up. With periods of two ticks, the rates are felt through large headcounts.
const DEMOGRAPHIES: [(i64, [i64; 7]); 2] = [
    (1, [1_000, 400, 1, 500, 100, 800, 500]),
    (2, [800, 1_000, 2, 250, 300, 1_000, 1_000]),
];
/// Headcounts large enough for whole births within a few ticks.
const SCALE: i64 = 100_000;

/// Reproducible pseudo-random samples (no global generator).
fn between(seed: u64, i: u64, low: i64, high: i64) -> i64 {
    let drawn = philox4x64_10([i, 0, 0, 0], [seed, 3])[0];
    low + i64::try_from(drawn % u64::try_from(high - low + 1).unwrap()).unwrap()
}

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

/// Two stations under one organization with two categories consuming goods 1 and 2, which
/// leave under privation; each line produces `production`. No demography and no cohort yet.
fn society(production: i64) -> Kernel {
    let mut kernel = kernel_with(rules());
    define_population_reasons(&mut kernel);
    for fact in [place(1), place(2), good(1), good(2)] {
        record(&mut kernel, 0, fact).expect("accepted");
    }
    for station in [1, 2] {
        for good in [1, 2] {
            declare(&mut kernel, 0, &line(station, good, production)).expect("accepted line");
        }
    }
    for fact in [
        organization(35, ORGANIZATION),
        authority(1, ORGANIZATION),
        authority(2, ORGANIZATION),
        category(1, ORGANIZATION),
        category(2, ORGANIZATION),
        consumption(1, 1, 1_000, PERIOD),
        consumption(1, 2, 1_000, PERIOD),
        consumption(2, 1, 1_700, PERIOD),
        consumption(2, 2, 1_700, PERIOD),
    ] {
        record(&mut kernel, 0, fact).expect("accepted");
    }
    record_departure_rule(&mut kernel);
    for (category, values) in [(1, [2, 100, 500, 100, 0]), (2, [1, 50, 400, 200, 0])] {
        record(&mut kernel, 0, departure(category, values)).expect("accepted");
        for good in [1, 2] {
            record(&mut kernel, 0, weight(category, good, 1)).expect("accepted");
        }
    }
    kernel
}

/// The society with its demography rule and data.
fn living_society(production: i64) -> Kernel {
    let mut kernel = society(production);
    record_demography_rule(&mut kernel);
    for (category, values) in DEMOGRAPHIES {
        record(&mut kernel, 0, demography(category, values)).expect("accepted");
    }
    kernel
}

/// Adults and children of each cohort.
fn headcounts(population: &Population) -> BTreeMap<EntityId, (i64, i64)> {
    population
        .cohorts()
        .map(|(id, cohort)| (id, (cohort.headcount, cohort.children)))
        .collect()
}

/// Residents that entered and left the world according to the log, births and deaths included.
fn balance(kernel: &Kernel) -> (i64, i64) {
    kernel
        .fact_log()
        .iter()
        .fold((0, 0), |(into, out), fact| match fact.payload() {
            FactPayload::CohortDeclared { headcount, .. } => (into + headcount, out),
            FactPayload::CohortChildrenDeclared { children, .. } => (into + children, out),
            FactPayload::CohortMembersEntered { count, .. } => (into + count, out),
            FactPayload::CohortMembersLeft { count, .. }
            | FactPayload::CohortChildrenLeft { count, .. } => (into, out + count),
            FactPayload::CohortDemographyApplied {
                births,
                adult_deaths,
                child_deaths,
                ..
            } => (into + births, out + adult_deaths + child_deaths),
            _ => (into, out),
        })
}

/// Random periods and movements, over lines producing less than the cohorts need at times.
fn random_run(seed: u64, order: [usize; 4], movements: bool) -> Kernel {
    let mut kernel = living_society(between(seed, 0, 50, 400) * SCALE);
    for index in order {
        let (id, station, category) = COHORTS[index];
        let draw = |i| between(seed, i + index as u64, 0, 100) * SCALE;
        record(&mut kernel, 0, cohort(id, station, category, draw(1))).expect("accepted");
        record(&mut kernel, 0, children(id, draw(10))).expect("accepted");
    }
    for tick in 1..=40 {
        kernel.advance_to(tick).expect("advance");
        if !movements {
            continue;
        }
        let draw = |i, low, high| between(seed, 1_000 * tick + i, low, high);
        let pick = |i| COHORTS[usize::try_from(draw(i, 0, 3)).unwrap()].0;
        let count = draw(1, 1, 30) * SCALE;
        let fact = match draw(2, 0, 2) {
            0 => moved(pick(3), pick(4), count),
            1 => entered(pick(3), count),
            _ => left(pick(3), count),
        };
        match record(&mut kernel, tick, fact) {
            Ok(()) | Err(SubmitError::Population(_)) => {}
            Err(other) => panic!("unexpected error {other:?}"),
        }
    }
    kernel
}

/// DM-T01
#[test]
fn dm_t01_the_totals_follow_the_entries_exits_births_and_deaths() {
    let mut born = 0;
    let mut children_left = 0;
    for seed in 0..10 {
        let kernel = random_run(seed, [0, 1, 2, 3], true);
        let counts = headcounts(&population(&kernel));
        assert!(
            counts.values().all(|(a, c)| *a >= 0 && *c >= 0),
            "seed {seed}"
        );
        let (into, out) = balance(&kernel);
        let total: i64 = counts.values().map(|(a, c)| a + c).sum();
        assert_eq!(total, into - out, "seed {seed}");
        for fact in kernel.fact_log().iter() {
            match fact.payload() {
                FactPayload::CohortDemographyApplied { births, .. } => born += births,
                FactPayload::CohortChildrenLeft { count, .. } => children_left += count,
                _ => {}
            }
        }
    }
    assert!(born > 0 && children_left > 0, "{born} {children_left}");
}

/// DM-T02: the log alone gives headcounts, debts and fractions again.
#[test]
fn dm_t02_replay_and_snapshot_give_the_same_population() {
    for seed in 0..5 {
        let kernel = random_run(seed, [0, 1, 2, 3], true);
        let mut log: FactLog = kernel.fact_log().clone();
        let first = replay(Population::default(), &log).expect("replay");
        let snapshot =
            Snapshot::take(&mut log, 40, WorldTime(40 * TICK_MS), &first).expect("taken");
        let restored = replay_from_snapshot(&snapshot, &log).expect("from the snapshot");
        assert_eq!(headcounts(&restored), headcounts(&first));
        assert_eq!(state_hash(&restored).unwrap(), state_hash(&first).unwrap());
    }
    // One long advance and many short ones record the same facts.
    let world = || {
        let mut kernel = living_society(150 * SCALE);
        for (id, station, category) in COHORTS {
            record(&mut kernel, 0, cohort(id, station, category, 100 * SCALE)).expect("accepted");
        }
        kernel
    };
    let mut at_once = world();
    at_once.advance_to(40).expect("advance");
    let mut step_by_step = world();
    for tick in 1..=40 {
        step_by_step.advance_to(tick).expect("advance");
    }
    assert_eq!(at_once.fact_log(), step_by_step.fact_log());
    let due = |name| facts_of(&at_once, "cohort.demography.due").any(|due| due[name] > 0);
    assert!(due("birth_debt") && due("birth_rest"));
}

/// The facts of the demography, identifiers and causes apart, which follow the log order.
fn flows(kernel: &Kernel) -> Vec<(u64, FactPayload)> {
    kernel
        .fact_log()
        .iter()
        .filter(|fact| {
            matches!(
                fact.fact_type(),
                "cohort.demography.due" | "cohort.demography.applied"
            )
        })
        .map(|fact| (fact.tick(), fact.payload().clone()))
        .collect()
}

/// DM-T03
#[test]
fn dm_t03_the_order_of_the_cohorts_does_not_change_the_demography() {
    for seed in 0..5 {
        let runs: Vec<_> = [[0, 1, 2, 3], [3, 2, 1, 0], [2, 0, 3, 1]]
            .into_iter()
            .map(|order| flows(&random_run(seed, order, false)))
            .collect();
        assert!(!runs[0].is_empty(), "seed {seed}");
        assert_eq!(runs[0], runs[1], "seed {seed}");
        assert_eq!(runs[0], runs[2], "seed {seed}");
    }
}

fn refused(kernel: &mut Kernel, fact: FactPayload, code: &str) {
    let before = kernel.fact_log().clone();
    match record(kernel, 0, fact.clone()) {
        Err(SubmitError::Population(error)) => assert_eq!(error.code(), code, "{fact:?}"),
        other => panic!("{fact:?}: {other:?}"),
    }
    assert_eq!(kernel.fact_log(), &before);
}

/// A demography with one field changed.
fn with(change: impl Fn(&mut FactPayload)) -> FactPayload {
    let mut fact = demography(1, [15, 12, 18, 500, 150, 500, 10]);
    change(&mut fact);
    fact
}

/// DM-T04: every refusal of the demography, the state unchanged.
#[test]
fn dm_t04_each_refusal_has_its_code_and_changes_nothing() {
    let mut kernel = society(900);
    let k = &mut kernel;
    record_demography_rule(k);
    let fine = [15, 12, 18, 500, 150, 500, 10];
    for (index, value) in [
        (0, -1),
        (0, 1_001),
        (1, -1),
        (1, 1_001),
        (2, 0),
        (2, -1),
        (3, -1),
        (3, 1_001),
        (4, -1),
        (4, 1_000),
        (5, -1),
        (5, 1_001),
        (6, -1),
        (6, 1_001),
    ] {
        let mut bad = fine;
        bad[index] = value;
        refused(k, demography(1, bad), "population_bad_demography");
    }
    refused(k, demography(9, fine), "population_unknown_category");
    record(k, 0, category(3, ORGANIZATION)).expect("accepted");
    refused(
        k,
        demography(3, fine),
        "population_demography_without_departure",
    );
    // An undefined ledger reason, then one of the wrong direction, for births and deaths.
    for (birth, death) in [
        ("test.undefined", DEATH),
        (DEATH, DEATH),
        (BIRTH, "test.undefined"),
        (BIRTH, ARRIVAL),
    ] {
        let fact = with(|fact| {
            if let FactPayload::PopulationDemographyDefined {
                birth_reason,
                death_reason,
                ..
            } = fact
            {
                *birth_reason = birth.into();
                *death_reason = death.into();
            }
        });
        refused(k, fact, "unknown_reason");
    }
    let undefined = with(|fact| {
        if let FactPayload::PopulationDemographyDefined { reason, .. } = fact {
            *reason = "undefined".into();
        }
    });
    refused(k, undefined, "unknown_reason");

    record(k, 0, cohort(101, 1, 1, 10)).expect("accepted");
    refused(k, children(101, 5), "population_missing_demography");
    refused(k, children(999, 5), "cohort_unknown");
    record(k, 0, demography(1, fine)).expect("accepted");
    refused(k, demography(1, fine), "population_demography_exists");
    refused(k, children(101, -1), "cohort_bad_count");
    record(k, 0, children(101, 5)).expect("accepted");
    refused(k, children(101, 5), "cohort_children_exists");
    // Children that no longer fit the demand of their station.
    record(k, 0, demography(2, [15, 12, 18, 1_000, 150, 500, 10])).expect("accepted");
    record(k, 0, cohort(201, 2, 2, 10)).expect("accepted");
    refused(k, children(201, i64::MAX), "depassement");
}

/// Only the component writes the evaluations, the flows and the children who leave.
#[test]
fn only_the_component_applies_the_demography() {
    let mut kernel = living_society(0);
    record(&mut kernel, 0, cohort(101, 1, 1, 10)).expect("accepted");
    for fact in [
        FactPayload::CohortChildrenLeft {
            cohort: EntityId(101),
            count: 1,
            ledger_reason: DEATH.into(),
        },
        FactPayload::CohortDemographyApplied {
            cohort: EntityId(101),
            births: 1,
            adult_deaths: 0,
            child_deaths: 0,
            coming_of_age: 0,
            birth_reason: BIRTH.into(),
            death_reason: DEATH.into(),
        },
    ] {
        let refused = record(&mut kernel, 0, fact);
        assert_eq!(refused.unwrap_err(), SubmitError::EmitterNotAllowed);
    }
    let evaluation = TypeRef {
        name: "cohort.demography.due".into(),
        version: 1,
    };
    let refused = kernel.inject_source_fact(0, Emitter::WorldEngine, evaluation, fields(&[]));
    assert_eq!(refused.unwrap_err(), SubmitError::EmitterNotAllowed);
}

/// DM-T05
#[test]
fn dm_t05_no_fact_of_the_demography_is_a_perception() {
    for name in [
        "population.demography.defined",
        "cohort.children.declared",
        "cohort.demography.due",
        "cohort.demography.assessed",
        "cohort.demography.applied",
        "cohort.children.left",
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../schemas/facts/{name}.v1.schema.json"));
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
        let schema: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(schema["x-kinds"], serde_json::json!(["world"]), "{name}");
    }
    let run = random_run(0, [0, 1, 2, 3], false);
    assert!(
        run.fact_log()
            .iter()
            .all(|fact| fact.payload().kind() == FactKind::World)
    );
}

/// One station fully supplied, with a cohort whose adults neither die nor grow in number:
/// its children eat nothing, die never and take ages to come of age.
fn childless_forever(adults: i64, birth_rate: i64) -> Kernel {
    let mut kernel = society(i64::from(u32::MAX));
    record_demography_rule(&mut kernel);
    let values = [birth_rate, 0, 1_000_000_000_000, 0, 999, 0, 0];
    record(&mut kernel, 0, demography(1, values)).expect("accepted");
    record(&mut kernel, 0, cohort(101, 1, 1, adults)).expect("accepted");
    kernel
}

/// DM-T06: no birth is lost to rounding.
#[test]
fn dm_t06_the_births_add_up_to_the_exact_sum() {
    const PERIODS: i64 = 520;
    // Millionths of a 365.25-day year in a period of two ticks of these tests.
    let year_share = PERIOD * 1_000_000 / 31_557_600_000;
    for seed in 0..5 {
        let adults = between(seed, 1, 1_000, 100_000);
        let birth_rate = between(seed, 2, 1, 1_000);
        let mut kernel = childless_forever(adults, birth_rate);
        let ticks = u64::try_from(PERIODS * PERIOD / TICK_MS).unwrap();
        kernel.advance_to(ticks).expect("advance");
        let cohort = headcounts(&population(&kernel))[&EntityId(101)];
        // Billionths of a person per period: adults times rate times share of a year.
        let exact = PERIODS * adults * birth_rate * year_share / 1_000_000_000;
        assert_eq!(cohort, (adults, exact), "seed {seed}");
    }
}

/// DM-T07: without demography data, the world is the one before this rule.
#[test]
fn dm_t07_without_demography_data_the_facts_are_unchanged() {
    let run = |with_rule: bool| {
        let mut kernel = society(900);
        if with_rule {
            record_demography_rule(&mut kernel);
        }
        for (id, station, category) in COHORTS {
            record(&mut kernel, 0, cohort(id, station, category, 2_000)).expect("accepted");
        }
        kernel.advance_to(40).expect("advance");
        // The definitions of the demography apart, and the identifiers, which count them.
        kernel
            .fact_log()
            .iter()
            .filter(|fact| !matches!(fact.fact_type(), "rule.defined" | "fact_type.defined"))
            .map(|fact| (fact.tick(), fact.payload().clone()))
            .collect::<Vec<_>>()
    };
    let without = run(false);
    assert!(
        without
            .iter()
            .any(|(_, p)| p.fact_type() == "cohort.members.left")
    );
    assert_eq!(run(true), without);
}

/// Cohort 101, deprived of everything, owes births; its other rates let nothing else change
/// the debt. Cohort 102, of a category without demography, can give and take residents.
fn indebted() -> Kernel {
    let mut kernel = society(0);
    record_demography_rule(&mut kernel);
    let values = [1_000, 0, 1_000, 0, 100, 1_000, 0];
    record(&mut kernel, 0, demography(1, values)).expect("accepted");
    record(&mut kernel, 0, cohort(101, 1, 1, 1_000_000)).expect("accepted");
    record(&mut kernel, 0, cohort(102, 1, 2, 1_000_000)).expect("accepted");
    kernel
}

fn adults(kernel: &Kernel) -> i64 {
    headcounts(&population(kernel))[&EntityId(101)].0
}

/// Adults of cohort 101 who left by privation at a tick.
fn departed(kernel: &Kernel, at: u64) -> i64 {
    kernel
        .fact_log()
        .iter()
        .filter(|fact| fact.tick() == at)
        .filter_map(|fact| match fact.payload() {
            FactPayload::CohortMembersLeft { cohort, count, .. } if cohort.0 == 101 => Some(*count),
            _ => None,
        })
        .sum()
}

fn share(whole: i64, part: i64, total: i64) -> i64 {
    i64::try_from(i128::from(whole) * i128::from(part) / i128::from(total)).unwrap()
}

/// DM-T09: adults who leave, by privation, movement or move, take their share of the debt;
/// those who arrive bring none.
#[test]
fn dm_t09_the_birth_debt_leaves_with_the_adults_and_none_arrives() {
    for (movement, leaving) in [
        (None, 0),
        (Some(left(101, 300_000)), 300_000),
        (Some(moved(101, 102, 500_000)), 500_000),
        (Some(entered(101, 700_000)), 0),
        (Some(moved(102, 101, 400_000)), 0),
    ] {
        let mut kernel = indebted();
        kernel.advance_to(2).expect("advance");
        let owed = facts_of(&kernel, "cohort.demography.assessed")
            .next()
            .expect("assessed")["birth_debt"];
        assert!(owed > 0);
        let present = adults(&kernel);
        if let Some(fact) = movement.clone() {
            record(&mut kernel, 2, fact).expect("accepted");
        }
        let after_movement = owed - share(owed, leaving, present);
        let present = adults(&kernel);
        kernel.advance_to(4).expect("advance");
        let gone = departed(&kernel, 4);
        assert!(gone > 0, "{movement:?}");
        let started = facts_of(&kernel, "cohort.demography.due")
            .nth(1)
            .expect("a second evaluation")["birth_debt"];
        let expected = after_movement - share(after_movement, gone, present);
        assert_eq!(started, expected, "{movement:?}");
    }
}

/// Limit case: without adults nobody is born, the debt that remains is kept, and the
/// children still come of age.
#[test]
fn without_adults_the_debt_is_kept_and_the_children_come_of_age() {
    let mut kernel = society(i64::from(u32::MAX));
    record_demography_rule(&mut kernel);
    let values = [1_000, 0, 1, 0, 999, 1_000, 1_000];
    record(&mut kernel, 0, demography(1, values)).expect("accepted");
    record(&mut kernel, 0, cohort(101, 1, 1, 0)).expect("accepted");
    record(&mut kernel, 0, children(101, 1_000_000_000)).expect("accepted");
    kernel.advance_to(2).expect("advance");
    let applied = kernel
        .fact_log()
        .iter()
        .find_map(|fact| match fact.payload() {
            FactPayload::CohortDemographyApplied {
                births,
                coming_of_age,
                ..
            } => Some((*births, *coming_of_age)),
            _ => None,
        })
        .expect("applied");
    assert_eq!(applied.0, 0);
    assert!(applied.1 > 0);
}

/// Limit case: a failing demography rule changes nothing and its error reaches the caller.
#[test]
fn a_failing_demography_rule_changes_nothing_and_reports_it() {
    let mut kernel = society(i64::from(u32::MAX));
    record_demography_rule(&mut kernel);
    let values = [0, 0, 18, 0, 999, 0, 0];
    record(&mut kernel, 0, demography(1, values)).expect("accepted");
    record(&mut kernel, 0, cohort(101, 1, 1, 10)).expect("accepted");
    // Children times the share of a year times a thousand no longer fit an integer.
    let many = i64::MAX / 2;
    record(&mut kernel, 0, children(101, many)).expect("accepted");
    let reactions = kernel.advance_to(2).expect("advance");
    assert!(
        reactions
            .errors
            .iter()
            .any(|error| error.rule == "cohort_demography")
    );
    assert!(
        !kernel
            .fact_log()
            .iter()
            .any(|fact| fact.fact_type() == "cohort.demography.applied")
    );
    assert_eq!(headcounts(&population(&kernel))[&EntityId(101)], (10, many));
}

/// Limit cases: no demography between deadlines nor for a category without it; without the
/// rule, a due evaluation changes nothing.
#[test]
fn without_deadline_data_or_rule_nobody_is_born_or_dies() {
    let mut kernel = society(900);
    kernel
        .record_rules(0, demography_types(), Vec::new())
        .expect("admitted types");
    record(
        &mut kernel,
        0,
        demography(1, [15, 12, 18, 500, 150, 500, 10]),
    )
    .expect("accepted");
    record(&mut kernel, 0, cohort(102, 1, 2, 1_000)).expect("accepted");
    kernel.advance_to(2).expect("advance");
    assert_eq!(facts_of(&kernel, "cohort.demography.due").count(), 0);
    record(&mut kernel, 2, cohort(101, 1, 1, 1_000)).expect("accepted");
    kernel.advance_to(3).expect("advance");
    assert_eq!(facts_of(&kernel, "cohort.demography.due").count(), 0);
    kernel.advance_to(4).expect("advance");
    assert_eq!(facts_of(&kernel, "cohort.demography.due").count(), 1);
    assert!(
        !kernel
            .fact_log()
            .iter()
            .any(|fact| fact.fact_type() == "cohort.demography.applied")
    );
}
