//! Technical guarantees of the departures (`specs/regles/depart-pour-privation.md`,
//! DP-T01 to DP-T05, and its limit cases). Every name and value here is test data.

mod market_support;
mod population_support;

use std::collections::BTreeMap;

use kernel::{
    Emitter, EntityId, FactKind, FactLog, FactPayload, Kernel, Population, Snapshot, SubmitError,
    TypeRef, WorldTime, philox4x64_10, replay, replay_from_snapshot, state_hash,
};
use market_support::{Line, TICK_MS, declare, facts_of, fields, kernel_with, rules};
use population_support::{
    ORGANIZATION, authority, category, cohort, consumption, define_population_reasons, departure,
    departure_types, entered, good, left, moved, organization, place, population, record,
    record_departure_rule, weight,
};

/// Period of the lines and consumptions of these tests: two ticks.
const PERIOD: i64 = 2 * TICK_MS;
/// Identifier, station and category of the cohorts of the random runs.
const COHORTS: [(u64, u64, i64); 4] = [(101, 1, 1), (102, 1, 2), (201, 2, 1), (202, 2, 2)];
/// Rank, unrest threshold, departure threshold, rate and contagion of the two categories.
const PARAMETERS: [(i64, [i64; 5]); 2] =
    [(1, [2, 100, 200, 100, 300]), (2, [1, 50, 100, 200, 500])];

/// Reproducible pseudo-random samples (no global generator).
fn between(seed: u64, i: u64, low: i64, high: i64) -> i64 {
    let drawn = philox4x64_10([i, 0, 0, 0], [seed, 2])[0];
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

/// Two stations under one organization with two categories consuming goods 1 and 2; each
/// line produces `production`. No departure data and no cohort yet.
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
    kernel
}

/// The society with its departure rule, parameters and equal weights.
fn leaving_society(production: i64) -> Kernel {
    let mut kernel = society(production);
    record_departure_rule(&mut kernel);
    for (category, values) in PARAMETERS {
        record(&mut kernel, 0, departure(category, values)).expect("accepted");
        for good in [1, 2] {
            record(&mut kernel, 0, weight(category, good, 1)).expect("accepted");
        }
    }
    kernel
}

fn headcounts(population: &Population) -> BTreeMap<EntityId, i64> {
    population
        .cohorts()
        .map(|(id, cohort)| (id, cohort.headcount))
        .collect()
}

/// Tick, cohort and number of each departure of the log, with whether the component made it.
fn departures(kernel: &Kernel) -> Vec<(u64, u64, i64, bool)> {
    kernel
        .fact_log()
        .iter()
        .filter_map(|fact| match fact.payload() {
            FactPayload::CohortMembersLeft { cohort, count, .. } => {
                Some((fact.tick(), cohort.0, *count, fact.causation().is_some()))
            }
            _ => None,
        })
        .collect()
}

struct Run {
    kernel: Kernel,
    initial: i64,
    entered: i64,
}

/// Random periods and movements, over lines producing less than the cohorts need.
fn random_run(seed: u64, order: [usize; 4], movements: bool) -> Run {
    let mut kernel = leaving_society(between(seed, 0, 500, 4_000));
    let mut initial = 0;
    for index in order {
        let (id, station, category) = COHORTS[index];
        let headcount = between(seed, 1 + index as u64, 0, 3_000);
        initial += headcount;
        record(&mut kernel, 0, cohort(id, station, category, headcount)).expect("accepted");
    }
    let mut run = Run {
        kernel,
        initial,
        entered: 0,
    };
    for tick in 1..=40 {
        run.kernel.advance_to(tick).expect("advance");
        if !movements {
            continue;
        }
        let draw = |i, low, high| between(seed, 1_000 * tick + i, low, high);
        let pick = |i| COHORTS[usize::try_from(draw(i, 0, 3)).unwrap()].0;
        let count = draw(1, 1, 300);
        let kind = draw(2, 0, 2);
        let fact = match kind {
            0 => moved(pick(3), pick(4), count),
            1 => entered(pick(3), count),
            _ => left(pick(3), count),
        };
        match record(&mut run.kernel, tick, fact) {
            Ok(()) => run.entered += if kind == 1 { count } else { 0 },
            Err(SubmitError::Population(_)) => {}
            Err(other) => panic!("unexpected error {other:?}"),
        }
    }
    run
}

/// DP-T01
#[test]
fn dp_t01_the_total_follows_the_entries_and_exits() {
    let mut by_privation = 0;
    for seed in 0..10 {
        let run = random_run(seed, [0, 1, 2, 3], true);
        let counts = headcounts(&population(&run.kernel));
        assert!(counts.values().all(|count| *count >= 0), "seed {seed}");
        let exits = departures(&run.kernel);
        let left: i64 = exits.iter().map(|exit| exit.2).sum();
        assert_eq!(
            counts.values().sum::<i64>(),
            run.initial + run.entered - left,
            "seed {seed}"
        );
        by_privation += exits.iter().filter(|exit| exit.3).count();
    }
    assert!(by_privation > 100, "{by_privation} departures");
}

/// DP-T02: the log alone gives headcounts, shares left and unrest again.
#[test]
fn dp_t02_replay_and_snapshot_give_the_same_population() {
    for seed in 0..5 {
        let run = random_run(seed, [0, 1, 2, 3], true);
        let mut log: FactLog = run.kernel.fact_log().clone();
        let first = replay(Population::default(), &log).expect("replay");
        let snapshot =
            Snapshot::take(&mut log, 40, WorldTime(40 * TICK_MS), &first).expect("taken");
        let restored = replay_from_snapshot(&snapshot, &log).expect("from the snapshot");
        assert_eq!(headcounts(&restored), headcounts(&first));
        for (id, _, _) in COHORTS {
            assert_eq!(restored.unrest(EntityId(id)), first.unrest(EntityId(id)));
        }
        assert_eq!(state_hash(&restored).unwrap(), state_hash(&first).unwrap());
    }
    // One long advance and many short ones record the same facts, shares left included.
    let world = || {
        let mut kernel = leaving_society(900);
        for (id, station, category) in COHORTS {
            record(&mut kernel, 0, cohort(id, station, category, 2_000)).expect("accepted");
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
    assert!(facts_of(&at_once, "cohort.period.due").any(|due| due["share_left"] > 0));
}

/// DP-T03
#[test]
fn dp_t03_the_order_of_the_cohorts_does_not_change_the_departures() {
    for seed in 0..5 {
        let runs: Vec<Vec<(u64, u64, i64, bool)>> = [[0, 1, 2, 3], [3, 2, 1, 0], [2, 0, 3, 1]]
            .into_iter()
            .map(|order| departures(&random_run(seed, order, false).kernel))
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

/// DP-T04: every refusal of the departure data, the state unchanged.
#[test]
fn dp_t04_each_refusal_has_its_code_and_changes_nothing() {
    let mut kernel = society(900);
    let k = &mut kernel;
    let fine = [1, 100, 200, 100, 0];
    for bad in [
        [0, 100, 200, 100, 0],
        [-1, 100, 200, 100, 0],
        [1, 201, 200, 100, 0],
        [1, 100, 1_000, 100, 0],
        [1, -1, 200, 100, 0],
        [1, 100, 200, -1, 0],
        [1, 100, 200, 1_001, 0],
        [1, 100, 200, 100, -1],
    ] {
        refused(k, departure(1, bad), "population_bad_departure");
    }
    refused(k, departure(9, fine), "population_unknown_category");
    refused(k, weight(9, 1, 1), "population_unknown_category");
    refused(k, weight(1, 9, 1), "market_unknown_good");
    refused(k, weight(1, 1, -1), "population_bad_weight");
    // An undefined departure reason, then a reason that creates.
    for reason in ["test.undefined", population_support::ARRIVAL] {
        let mut fact = departure(1, fine);
        if let FactPayload::PopulationDepartureDefined {
            departure_reason, ..
        } = &mut fact
        {
            *departure_reason = reason.into();
        }
        refused(k, fact, "unknown_reason");
    }
    for mut fact in [departure(1, fine), weight(1, 1, 1)] {
        if let FactPayload::PopulationDepartureDefined { reason, .. }
        | FactPayload::PopulationWeightDefined { reason, .. } = &mut fact
        {
            *reason = "undefined".into();
        }
        refused(k, fact, "unknown_reason");
    }
    record(k, 0, departure(1, fine)).expect("accepted");
    record(k, 0, weight(1, 1, 1)).expect("accepted");
    refused(k, departure(1, fine), "population_departure_exists");
    refused(k, weight(1, 1, 2), "population_departure_exists");

    // Category 1 leaves, category 2 does not: they cannot share a station.
    record(k, 0, cohort(101, 1, 1, 10)).expect("accepted");
    refused(k, cohort(102, 1, 2, 10), "population_missing_departure");
    record(k, 0, cohort(202, 2, 2, 10)).expect("accepted");
    refused(k, cohort(201, 2, 1, 10), "population_missing_departure");
    // A consumption makes a category consuming.
    record(k, 0, category(3, ORGANIZATION)).expect("accepted");
    record(k, 0, cohort(103, 1, 3, 10)).expect("a cohort consuming nothing");
    refused(
        k,
        consumption(3, 1, 10, PERIOD),
        "population_missing_departure",
    );
    // A departure given afterwards to one of two categories of a station.
    record(k, 0, category(4, ORGANIZATION)).expect("accepted");
    record(k, 0, consumption(4, 1, 10, PERIOD)).expect("accepted");
    record(k, 0, cohort(204, 2, 4, 10)).expect("accepted");
    refused(k, departure(4, fine), "population_missing_departure");
}

/// DP-T04: the consumed lines of a station share their deadlines.
#[test]
fn dp_t04_lines_consumed_at_different_deadlines_are_refused() {
    let mut kernel = society(900);
    record(&mut kernel, 0, place(3)).expect("accepted");
    record(&mut kernel, 0, authority(3, ORGANIZATION)).expect("accepted");
    let first = line(3, 1, 900);
    let later = Line {
        good: 2,
        first_deadline_ms: PERIOD + TICK_MS,
        ..first
    };
    for line in [first, later] {
        declare(&mut kernel, 0, &line).expect("accepted line");
    }
    refused(
        &mut kernel,
        cohort(301, 3, 1, 10),
        "cohort_deadline_mismatch",
    );
    // At the declaration of a consumption of a populated station.
    record(&mut kernel, 0, category(3, ORGANIZATION)).expect("accepted");
    record(&mut kernel, 0, consumption(3, 1, 10, PERIOD)).expect("accepted");
    record(&mut kernel, 0, cohort(303, 3, 3, 10)).expect("accepted");
    refused(
        &mut kernel,
        consumption(3, 2, 10, PERIOD),
        "cohort_deadline_mismatch",
    );
}

/// DP-T05
#[test]
fn dp_t05_no_fact_of_the_departures_is_a_perception() {
    for name in [
        "population.departure.defined",
        "population.weight.defined",
        "cohort.period.due",
        "cohort.departure.assessed",
        "cohort.members.left",
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../schemas/facts/{name}.v1.schema.json"));
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
        let schema: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(schema["x-kinds"], serde_json::json!(["world"]), "{name}");
    }
    let run = random_run(0, [0, 1, 2, 3], false);
    assert!(
        run.kernel
            .fact_log()
            .iter()
            .all(|fact| fact.payload().kind() == FactKind::World)
    );
}

/// The facts of one type, with their tick.
fn ticks_of<'a>(kernel: &'a Kernel, fact_type: &'a str) -> Vec<u64> {
    kernel
        .fact_log()
        .iter()
        .filter(|fact| fact.fact_type() == fact_type)
        .map(|fact| fact.tick())
        .collect()
}

/// Section "Privation": the need of a rank is whole, so a rank fully served lacks nothing.
#[test]
fn a_rank_fully_served_is_never_deprived() {
    let mut kernel = leaving_society(900);
    // 3 managers need 5.1 units of each good; the market asks for 5 and serves them.
    record(&mut kernel, 0, cohort(102, 1, 2, 3)).expect("accepted");
    kernel.advance_to(2).expect("advance");
    let due = facts_of(&kernel, "cohort.period.due").next().expect("due");
    assert_eq!(due["privation"], 0);
}

/// Limit case: fewer than one candidate, no departure; the unrest is assessed all the same.
#[test]
fn less_than_one_candidate_moves_nobody() {
    let mut kernel = leaving_society(0);
    record(&mut kernel, 0, cohort(101, 1, 1, 9)).expect("accepted");
    kernel.advance_to(2).expect("advance");
    // Nine residents, all deprived, at a rate of a tenth.
    assert_eq!(departures(&kernel), []);
    assert_eq!(population(&kernel).unrest(EntityId(101)), Some(1_000));
}

/// Limit case: a deadline without flows, then the share left after it.
#[test]
fn a_period_without_flows_is_not_evaluated() {
    let mut kernel = leaving_society(0);
    record(&mut kernel, 0, cohort(101, 1, 1, 1_000)).expect("accepted");
    kernel.advance_to(2).expect("advance");
    assert_eq!(departures(&kernel).len(), 1);
    // The demand rule fails on a line of station 1: a gap to the reference price times an
    // enormous sensitivity.
    let mut broken = line(3, 1, 0);
    broken.initial_price = 30_000;
    broken.demand_sensitivity = i64::MAX;
    broken.first_deadline_ms = 2 * PERIOD;
    record(&mut kernel, 2, place(3)).expect("accepted");
    record(&mut kernel, 2, authority(3, ORGANIZATION)).expect("accepted");
    declare(&mut kernel, 2, &broken).expect("accepted line");
    record(&mut kernel, 2, category(3, ORGANIZATION)).expect("accepted");
    record(&mut kernel, 2, departure(3, [1, 0, 0, 100, 0])).expect("accepted");
    record(&mut kernel, 2, consumption(3, 1, 1_000, PERIOD)).expect("accepted");
    record(&mut kernel, 2, cohort(303, 3, 3, 1_000)).expect("accepted");
    let reactions = kernel.advance_to(4).expect("advance");
    assert!(!reactions.errors.is_empty());
    let evaluated: Vec<i64> = facts_of(&kernel, "cohort.period.due")
        .map(|due| due["cohort"])
        .collect();
    assert_eq!(evaluated, [101, 101]);
}

/// Limit case: a failing departure rule moves nobody and its error reaches the caller; the
/// next period counts no share left.
#[test]
fn a_failing_departure_rule_moves_nobody_and_reports_it() {
    let mut kernel = leaving_society(0);
    // Residents times excess times rate no longer fit an integer.
    record(&mut kernel, 0, cohort(101, 1, 1, 1_000_000_000_000_000)).expect("accepted");
    let reactions = kernel.advance_to(2).expect("advance");
    assert_eq!(reactions.errors.len(), 1);
    assert_eq!(reactions.errors[0].rule, "cohort_departure");
    assert_eq!(departures(&kernel), []);
    assert_eq!(population(&kernel).unrest(EntityId(101)), None);
}

/// Limit case: without the departure rule, nobody leaves.
#[test]
fn without_the_departure_rule_nobody_leaves() {
    let mut kernel = society(0);
    kernel
        .record_rules(0, departure_types(), Vec::new())
        .expect("admitted types");
    record(&mut kernel, 0, departure(1, [1, 0, 0, 100, 0])).expect("accepted");
    record(&mut kernel, 0, weight(1, 1, 1)).expect("accepted");
    record(&mut kernel, 0, cohort(101, 1, 1, 1_000)).expect("accepted");
    let reactions = kernel.advance_to(4).expect("advance");
    assert!(reactions.errors.is_empty());
    assert_eq!(ticks_of(&kernel, "cohort.period.due"), [2, 4]);
    assert_eq!(departures(&kernel), []);
}

/// The share left counts the departures of the previous period only.
#[test]
fn the_share_left_is_that_of_the_previous_period() {
    let mut kernel = leaving_society(0);
    record(&mut kernel, 0, cohort(101, 1, 1, 1_000)).expect("accepted");
    // A departure of a scenario is no departure for privation.
    kernel.advance_to(2).expect("advance");
    record(&mut kernel, 2, left(101, 500)).expect("accepted");
    kernel.advance_to(4).expect("advance");
    let shares: Vec<i64> = facts_of(&kernel, "cohort.period.due")
        .map(|due| due["share_left"])
        .collect();
    // At the first period a tenth of a fully deprived cohort leaves.
    assert_eq!(shares, [0, 100]);
}

/// Without departure data a station is not evaluated, and only the component writes an
/// evaluation.
#[test]
fn only_the_component_evaluates_cohorts_with_departure_data() {
    let mut kernel = society(0);
    record_departure_rule(&mut kernel);
    record(&mut kernel, 0, cohort(101, 1, 1, 1_000)).expect("accepted");
    kernel.advance_to(4).expect("advance");
    assert_eq!(ticks_of(&kernel, "cohort.period.due"), [] as [u64; 0]);
    let evaluation = TypeRef {
        name: "cohort.period.due".into(),
        version: 1,
    };
    let refused = kernel.inject_source_fact(4, Emitter::WorldEngine, evaluation, fields(&[]));
    assert_eq!(refused.unwrap_err(), SubmitError::EmitterNotAllowed);
}
