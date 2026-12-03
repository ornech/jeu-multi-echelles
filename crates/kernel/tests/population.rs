//! Technical guarantees of the cohorts (`specs/noyau/cohortes.md`, section 5, CH-T02, CH-T03
//! and CH-T05 to CH-T09); the other criteria belong to the loader and the database. Every name
//! and value here is test data.

mod market_support;
mod population_support;

use std::collections::BTreeMap;

use kernel::{
    BOOTSTRAP_REASON, DefinitionError, EntityId, FactLog, FactPayload, GenesisError, Kernel,
    LedgerDirection, Market, Population, Snapshot, SubmitError, WorldTime, philox4x64_10, replay,
    replay_from_snapshot, state_hash,
};
use market_support::{
    Line, REASONS, TICK_MS, declare, direction_of, facts_of, kernel_with, ledger_reason, rules,
    types,
};
use population_support::{
    ARRIVAL, DEPARTURE, INITIAL, ORGANIZATION, authority, category, cohort, consumption,
    convention, define_population_reasons, entered, good, left, moved, organization, place,
    population, record,
};

const OTHER: &str = "other_authority";
/// Period of the lines and consumptions of these tests: two ticks.
const PERIOD: i64 = 2 * TICK_MS;

/// Reproducible pseudo-random samples (no global generator).
fn sample(seed: u64, i: u64) -> u64 {
    philox4x64_10([i, 0, 0, 0], [seed, 1])[0]
}

fn between(seed: u64, i: u64, low: i64, high: i64) -> i64 {
    low + i64::try_from(sample(seed, i) % u64::try_from(high - low + 1).unwrap()).unwrap()
}

fn line(station: i64, good: i64) -> Line {
    Line {
        station,
        good,
        initial_stock: 4_000,
        initial_price: 15_000,
        production: 500,
        period_ms: PERIOD,
        first_deadline_ms: PERIOD,
        reference_demand: 900,
        reference_price: 15_000,
        demand_sensitivity: 500,
        coverage: 4,
        price_sensitivity: 100,
    }
}

/// Stations 1 and 2 with a line of goods 1 and 2.
fn bare_world() -> Kernel {
    let mut kernel = kernel_with(rules());
    define_population_reasons(&mut kernel);
    for fact in [place(1), place(2), good(1), good(2)] {
        record(&mut kernel, 0, fact).expect("accepted");
    }
    for station in [1, 2] {
        for good in [1, 2] {
            declare(&mut kernel, 0, &line(station, good)).expect("accepted line");
        }
    }
    kernel
}

/// The declarations of one organization in power at both stations, with two categories.
fn society() -> Vec<FactPayload> {
    vec![
        organization(35, ORGANIZATION),
        authority(1, ORGANIZATION),
        authority(2, ORGANIZATION),
        category(1, ORGANIZATION),
        category(2, ORGANIZATION),
        consumption(1, 1, 1_000, PERIOD),
        consumption(1, 2, 1_500, PERIOD),
        consumption(2, 1, 1_700, PERIOD),
    ]
}

fn settled_world() -> Kernel {
    let mut kernel = bare_world();
    for fact in society() {
        record(&mut kernel, 0, fact).expect("accepted");
    }
    kernel
}

/// Identifier, station and category of the four cohorts of the random runs.
const COHORTS: [(u64, u64, i64); 4] = [(101, 1, 1), (102, 1, 2), (201, 2, 1), (202, 2, 2)];

fn headcounts(population: &Population) -> BTreeMap<EntityId, i64> {
    population
        .cohorts()
        .map(|(id, cohort)| (id, cohort.headcount))
        .collect()
}

/// What a run of random movements should leave, counted apart from the kernel.
struct Run {
    kernel: Kernel,
    initial: i64,
    entered: i64,
    left: i64,
    accepted: usize,
    refused: usize,
}

fn random_run(seed: u64, last: u64) -> Run {
    let mut kernel = settled_world();
    let mut initial = 0;
    for (index, (id, station, category)) in COHORTS.into_iter().enumerate() {
        let headcount = between(seed, index as u64, 0, 5_000);
        initial += headcount;
        record(&mut kernel, 0, cohort(id, station, category, headcount)).expect("accepted");
    }
    let mut run = Run {
        kernel,
        initial,
        entered: 0,
        left: 0,
        accepted: 0,
        refused: 0,
    };
    for tick in 1..=last {
        let draw = |i, low, high| between(seed, 1_000 * tick + i, low, high);
        let pick = |i| COHORTS[usize::try_from(draw(i, 0, 3)).unwrap()].0;
        let count = draw(1, -10, 3_000);
        let kind = draw(2, 0, 2);
        let fact = match kind {
            0 => moved(pick(3), pick(4), count),
            1 => entered(pick(3), count),
            _ => left(pick(3), count),
        };
        run.kernel.advance_to(tick).expect("advance");
        let before = population(&run.kernel);
        match record(&mut run.kernel, tick, fact) {
            Ok(()) => {
                run.accepted += 1;
                run.entered += if kind == 1 { count } else { 0 };
                run.left += if kind == 2 { count } else { 0 };
            }
            Err(SubmitError::Population(_)) => {
                run.refused += 1;
                assert_eq!(population(&run.kernel), before);
            }
            Err(other) => panic!("unexpected error {other:?}"),
        }
    }
    run
}

/// CH-T02 (CH-I1, CH-I2)
#[test]
fn ch_t02_the_total_follows_the_entries_and_exits() {
    let (mut accepted, mut refused) = (0, 0);
    for seed in 0..10 {
        let run = random_run(seed, 80);
        let counts = headcounts(&population(&run.kernel));
        assert!(counts.values().all(|count| *count >= 0), "seed {seed}");
        assert_eq!(
            counts.values().sum::<i64>(),
            run.initial + run.entered - run.left,
            "seed {seed}"
        );
        accepted += run.accepted;
        refused += run.refused;
    }
    assert!(
        accepted > 200 && refused > 100,
        "{accepted} accepted, {refused} refused"
    );
}

/// CH-T03 (CH-I3)
#[test]
fn ch_t03_replay_and_snapshot_give_the_same_headcounts_and_hash() {
    for seed in 0..5 {
        let run = random_run(seed, 40);
        let mut log: FactLog = run.kernel.fact_log().clone();
        let first = replay(Population::default(), &log).expect("replay");
        let again = replay(Population::default(), &log).expect("replay");
        assert_eq!(first, again);
        assert_eq!(state_hash(&first).unwrap(), state_hash(&again).unwrap());
        let snapshot =
            Snapshot::take(&mut log, 40, WorldTime(40 * TICK_MS), &first).expect("taken");
        let restored = replay_from_snapshot(&snapshot, &log).expect("from the snapshot");
        assert_eq!(headcounts(&restored), headcounts(&first));
        assert_eq!(state_hash(&restored).unwrap(), state_hash(&first).unwrap());
        // The hash sees a headcount.
        let mut other = run.kernel;
        record(&mut other, 41, entered(101, 1)).expect("accepted");
        assert_ne!(
            state_hash(&population(&other)).unwrap(),
            state_hash(&first).unwrap()
        );
    }
}

fn refused(kernel: &mut Kernel, fact: FactPayload, code: &str) {
    let before = kernel.fact_log().clone();
    match record(kernel, 0, fact.clone()) {
        Err(
            SubmitError::Population(error)
            | SubmitError::Definition(DefinitionError::Population(error)),
        ) => assert_eq!(error.code(), code, "{fact:?}"),
        other => panic!("{fact:?}: {other:?}"),
    }
    assert_eq!(kernel.fact_log(), &before);
}

/// CH-T09 (CH-I10): the goods consumed in a station share one period, even while the deadlines
/// of its lines still coincide.
#[test]
fn ch_t09_a_station_consumes_all_its_goods_at_one_period() {
    let mut kernel = kernel_with(rules());
    define_population_reasons(&mut kernel);
    for fact in [place(1), place(2), good(1), good(2)] {
        record(&mut kernel, 0, fact).expect("accepted");
    }
    // Good 2 has twice the period of good 1 in station 1, with the same first deadline;
    // station 2 has only good 2.
    for (station, good, period_ms) in [(1, 1, PERIOD), (1, 2, 2 * PERIOD), (2, 2, 2 * PERIOD)] {
        let line = Line {
            period_ms,
            ..line(station, good)
        };
        declare(&mut kernel, 0, &line).expect("accepted line");
    }
    for fact in [
        organization(35, ORGANIZATION),
        authority(1, ORGANIZATION),
        authority(2, ORGANIZATION),
        category(1, ORGANIZATION),
        category(2, ORGANIZATION),
        category(3, ORGANIZATION),
        consumption(1, 1, 10, PERIOD),
        consumption(2, 2, 10, 2 * PERIOD),
        cohort(101, 1, 1, 50),
    ] {
        record(&mut kernel, 0, fact).expect("accepted");
    }
    // A second category of the station, then a second good of the category already there.
    let k = &mut kernel;
    refused(k, cohort(102, 1, 2, 50), "cohort_period_mismatch");
    refused(
        k,
        consumption(1, 2, 10, 2 * PERIOD),
        "cohort_period_mismatch",
    );
    // Another station keeps its own period.
    record(k, 0, cohort(202, 2, 2, 50)).expect("accepted");
    // A category that consumes both goods enters no station.
    record(k, 0, consumption(3, 1, 10, PERIOD)).expect("accepted");
    record(k, 0, consumption(3, 2, 10, 2 * PERIOD)).expect("accepted");
    refused(k, cohort(103, 1, 3, 1), "cohort_period_mismatch");
}

/// CH-T05: every refusal of section 3.4, the state unchanged.
#[test]
fn ch_t05_each_refusal_has_its_code_and_changes_nothing() {
    let mut kernel = settled_world();
    // Place 3 has no authority; good 3 is defined and has no line.
    for fact in [place(3), good(3), organization(37, OTHER)] {
        record(&mut kernel, 0, fact).unwrap();
    }
    record(&mut kernel, 0, category(3, OTHER)).unwrap();
    record(&mut kernel, 0, category(4, ORGANIZATION)).unwrap();
    record(&mut kernel, 0, consumption(4, 3, 10, PERIOD)).unwrap();
    record(&mut kernel, 0, cohort(101, 1, 1, 50)).unwrap();
    record(&mut kernel, 0, cohort(102, 1, 2, i64::MAX / 2)).unwrap();
    let k = &mut kernel;

    refused(k, organization(35, "new_name"), "organization_exists");
    refused(k, organization(38, ORGANIZATION), "organization_exists");
    refused(k, category(5, "nobody"), "organization_unknown");
    refused(k, authority(3, "nobody"), "organization_unknown");
    refused(k, authority(1, OTHER), "place_authority_exists");
    refused(k, authority(9, OTHER), "cohort_unknown_station");
    refused(k, category(1, OTHER), "population_category_exists");
    refused(
        k,
        consumption(9, 1, 10, PERIOD),
        "population_unknown_category",
    );
    refused(k, cohort(300, 2, 9, 1), "population_unknown_category");
    refused(
        k,
        consumption(1, 1, 10, PERIOD),
        "population_consumption_exists",
    );
    refused(k, consumption(2, 9, 10, PERIOD), "market_unknown_good");
    refused(
        k,
        consumption(2, 2, -1, PERIOD),
        "population_bad_consumption",
    );
    refused(k, consumption(2, 2, 10, 0), "population_bad_consumption");
    refused(k, cohort(101, 2, 2, 1), "cohort_exists");
    refused(k, cohort(300, 1, 1, 1), "cohort_exists");
    refused(k, cohort(300, 9, 1, 1), "cohort_unknown_station");
    refused(k, cohort(300, 2, 3, 1), "cohort_foreign_category");
    refused(k, cohort(300, 3, 1, 1), "cohort_foreign_category");
    // At the declaration of a cohort, then of a consumption of a populated station.
    refused(k, cohort(300, 1, 4, 1), "cohort_missing_line");
    refused(k, consumption(1, 3, 10, PERIOD), "cohort_missing_line");
    refused(k, consumption(2, 2, 10, TICK_MS), "cohort_period_mismatch");
    refused(k, moved(101, 999, 1), "cohort_unknown");
    refused(k, moved(999, 101, 1), "cohort_unknown");
    refused(k, entered(999, 1), "cohort_unknown");
    refused(k, left(999, 1), "cohort_unknown");
    refused(k, cohort(300, 2, 1, -1), "cohort_bad_count");
    for count in [0, -1] {
        refused(k, moved(101, 102, count), "cohort_bad_count");
        refused(k, entered(101, count), "cohort_bad_count");
        refused(k, left(101, count), "cohort_bad_count");
    }
    refused(k, moved(101, 101, 1), "cohort_same");
    refused(k, moved(101, 102, 51), "cohort_insufficient_headcount");
    refused(k, left(101, 51), "cohort_insufficient_headcount");
    // An undefined reason, then a reason of the other direction.
    for (fact, other_direction) in [(entered(101, 1), DEPARTURE), (left(101, 1), ARRIVAL)] {
        for reason in ["test.undefined", other_direction] {
            refused(k, with_reason(fact.clone(), reason), "unknown_reason");
        }
    }
    // A headcount, then a demand, out of range.
    refused(k, entered(102, i64::MAX), "depassement");
    refused(k, cohort(300, 2, 2, i64::MAX), "depassement");
}

fn with_reason(mut fact: FactPayload, reason: &str) -> FactPayload {
    if let FactPayload::CohortMembersEntered { ledger_reason, .. }
    | FactPayload::CohortMembersLeft { ledger_reason, .. } = &mut fact
    {
        *ledger_reason = reason.into();
    }
    fact
}

/// CH-T05: a line at another period than the consumption, and the missing creation or ledger
/// reason of a declaration.
#[test]
fn ch_t05_declarations_check_periods_and_reasons() {
    let mut kernel = bare_world();
    record(&mut kernel, 0, organization(35, ORGANIZATION)).unwrap();
    record(&mut kernel, 0, authority(1, ORGANIZATION)).unwrap();
    record(&mut kernel, 0, category(1, ORGANIZATION)).unwrap();
    record(&mut kernel, 0, consumption(1, 1, 10, TICK_MS)).unwrap();
    refused(&mut kernel, cohort(101, 1, 1, 1), "cohort_period_mismatch");
    for mut fact in [category(2, ORGANIZATION), consumption(1, 2, 10, PERIOD)] {
        if let FactPayload::PopulationCategoryDefined { reason, .. }
        | FactPayload::PopulationConsumptionDefined { reason, .. } = &mut fact
        {
            *reason = "undefined".into();
        }
        refused(&mut kernel, fact, "unknown_reason");
    }
    // Without the convention that names the reason of a declared headcount.
    let mut partial = kernel_with(rules());
    for fact in [
        place(1),
        organization(35, ORGANIZATION),
        authority(1, ORGANIZATION),
        category(1, ORGANIZATION),
    ] {
        record(&mut partial, 0, fact).unwrap();
    }
    refused(
        &mut partial,
        cohort(101, 1, 1, 1),
        "population_convention_missing",
    );
    // The convention names a defined reason, and a reason of creation.
    refused(&mut partial, convention(), "unknown_reason");
    let wrong = ledger_reason(INITIAL, LedgerDirection::Destruction);
    record(&mut partial, 0, wrong).unwrap();
    refused(&mut partial, convention(), "unknown_reason");
    // The convention is defined once.
    refused(&mut kernel, convention(), "population_convention_exists");
}

/// The facts of the market after the declarations: tick, type and fields, in log order.
fn chain(kernel: &Kernel) -> Vec<(u64, String, BTreeMap<String, i64>)> {
    kernel
        .fact_log()
        .iter()
        .filter_map(|fact| match fact.payload() {
            FactPayload::Declared(declared) if declared.fact.name != "market.line.declared" => {
                Some((
                    fact.tick(),
                    declared.fact.name.clone(),
                    declared.fields.clone(),
                ))
            }
            _ => None,
        })
        .collect()
}

/// CH-T06 (CH-I4)
#[test]
fn ch_t06_without_a_consuming_cohort_the_market_is_unchanged() {
    let run = |mut kernel: Kernel| {
        kernel.advance_to(40).unwrap();
        kernel
    };
    let plain = run(bare_world());
    // Society declared, no resident.
    let empty = run(settled_world());
    assert_eq!(chain(&plain), chain(&empty));
    // Residents of a category that consumes nothing.
    let mut idle = settled_world();
    record(&mut idle, 0, category(3, ORGANIZATION)).unwrap();
    record(&mut idle, 0, cohort(300, 1, 3, 10_000)).unwrap();
    assert_eq!(chain(&plain), chain(&run(idle)));
    // Residents of station 2 leave station 1 and the good they do not consume unchanged.
    let mut managers = settled_world();
    record(&mut managers, 0, cohort(202, 2, 2, 10_000)).unwrap();
    let managers = run(managers);
    let demands: BTreeMap<(i64, i64), i64> = facts_of(&managers, "market.period.due")
        .map(|due| ((due["station"], due["good"]), due["reference_demand"]))
        .collect();
    let expected = [
        ((1, 1), 900),
        ((1, 2), 900),
        ((2, 1), 17_000),
        ((2, 2), 900),
    ];
    assert_eq!(demands, BTreeMap::from(expected));
}

/// CH-T06 (CH-I5)
#[test]
fn ch_t06_the_order_of_the_cohorts_does_not_change_the_demand() {
    for seed in 0..5 {
        let mut chains = Vec::new();
        for order in [[0, 1, 2, 3], [3, 2, 1, 0], [2, 0, 3, 1]] {
            let mut kernel = settled_world();
            for index in order {
                let (id, station, category) = COHORTS[index];
                let headcount = between(seed, index as u64, 0, 5_000);
                record(&mut kernel, 0, cohort(id, station, category, headcount)).unwrap();
            }
            kernel.advance_to(10).unwrap();
            chains.push(chain(&kernel));
        }
        assert_eq!(chains[0], chains[1], "seed {seed}");
        assert_eq!(chains[0], chains[2], "seed {seed}");
    }
}

/// The facts of a starting world, in the order of section 3.3, and its movements.
fn genesis() -> Vec<FactPayload> {
    let creation = |id: &str, genesis_admitted| FactPayload::WorldCreationReasonDefined {
        creation_reason: id.into(),
        designation: id.into(),
        genesis_admitted,
        reason: BOOTSTRAP_REASON.into(),
    };
    let mut facts = vec![
        creation(BOOTSTRAP_REASON, false),
        creation("start", true),
        creation("test", true),
    ];
    facts.extend(
        REASONS
            .into_iter()
            .map(|id| ledger_reason(id, direction_of(id))),
    );
    facts.extend(
        population_support::REASONS
            .into_iter()
            .map(|(id, direction)| ledger_reason(id, direction)),
    );
    facts.push(convention());
    facts.extend([good(1), organization(35, ORGANIZATION)]);
    facts.extend([category(1, ORGANIZATION), consumption(1, 1, 1_000, PERIOD)]);
    facts.extend(
        types()
            .into_iter()
            .map(|t| FactPayload::FactTypeDefined(Box::new(t))),
    );
    facts.extend(
        rules()
            .into_iter()
            .map(|r| FactPayload::RuleDefined(Box::new(r))),
    );
    facts.push(place(1));
    facts.push(Market::declaration(line(1, 1).fields()));
    facts.extend([authority(1, ORGANIZATION), cohort(101, 1, 1, 700)]);
    facts
}

#[test]
fn ch_t05_a_genesis_opens_the_population_or_nothing() {
    let mut kernel = Kernel::from_genesis("r1", genesis()).expect("accepted genesis");
    kernel.advance_to(2).unwrap();
    let due = facts_of(&kernel, "market.period.due").next().unwrap();
    assert_eq!(due["reference_demand"], 700);
    let mut bad = genesis();
    bad.push(cohort(102, 1, 9, 1));
    let index = bad.len() - 1;
    let error = Kernel::from_genesis("r1", bad).unwrap_err();
    assert!(matches!(error, GenesisError::Submission { index: i, .. } if i == index));
    assert_eq!(error.code(), Some("population_unknown_category"));
}

/// CH-T07: a genesis admits no movement, and no public production function writes one (the
/// write guard, `write_guard.rs`).
#[test]
fn ch_t07_a_genesis_admits_no_movement() {
    for movement in [moved(101, 101, 1), entered(101, 1), left(101, 1)] {
        let mut facts = genesis();
        facts.push(movement);
        let index = facts.len() - 1;
        assert_eq!(
            Kernel::from_genesis("r1", facts).unwrap_err(),
            GenesisError::NotAGenesisFact { index }
        );
    }
}

/// CH-T08 (CH-I7): no population fact is a perception.
#[test]
fn ch_t08_each_population_schema_admits_the_world_kind_only() {
    for name in [
        "organization.declared",
        "place.authority.declared",
        "population.category.defined",
        "population.consumption.defined",
        "cohort.declared",
        "cohort.members.moved",
        "cohort.members.entered",
        "cohort.members.left",
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../schemas/facts/{name}.v1.schema.json"));
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
        let schema: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(schema["x-kinds"], serde_json::json!(["world"]), "{name}");
    }
    let facts = [
        organization(35, ORGANIZATION),
        authority(1, ORGANIZATION),
        category(1, ORGANIZATION),
        consumption(1, 1, 1, PERIOD),
        cohort(101, 1, 1, 1),
        moved(101, 102, 1),
        entered(101, 1),
        left(101, 1),
    ];
    assert!(facts.iter().all(|f| f.kind() == kernel::FactKind::World));
}
