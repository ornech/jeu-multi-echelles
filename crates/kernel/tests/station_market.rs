//! Technical guarantees of the station market (`specs/noyau/marche-de-station.md`, section 5,
//! MS-T02 to MS-T10; MS-T01 is carried by the acceptance scenarios).

mod market_support;

use std::collections::BTreeMap;

use kernel::{
    EvalCause, Fact, FactLog, FactPayload, Kernel, Market, MarketError, RuleDefinition, Snapshot,
    SubmitError, WorldTime, philox4x64_10, replay, replay_from_snapshot,
};
use market_support::{
    Line, REASONS, TICK_MS, declare, define_reasons, facts_of, fields, inject, kernel_with, market,
    rule_file, rules, set_production, types,
};

/// Reproducible pseudo-random samples (no global generator).
fn sample(seed: u64, i: u64) -> u64 {
    philox4x64_10([i, 0, 0, 0], [seed, 0])[0]
}

fn between(seed: u64, i: u64, low: i64, high: i64) -> i64 {
    low + i64::try_from(sample(seed, i) % u64::try_from(high - low + 1).unwrap()).unwrap()
}

/// A line due every `period` ticks, first at the end of the first period.
fn line(station: i64, good: i64, period: i64) -> Line {
    Line {
        station,
        good,
        initial_stock: 4_000,
        initial_price: 15_000,
        production: 500,
        period_ms: period * TICK_MS,
        first_deadline_ms: period * TICK_MS,
        reference_demand: 1_000,
        reference_price: 15_000,
        demand_sensitivity: 500,
        coverage: 4,
        price_sensitivity: 100,
    }
}

fn random_line(seed: u64, station: i64, good: i64) -> Line {
    let base = 1_000 * u64::try_from(10 * station + good).unwrap();
    let draw = |i, low, high| between(seed, base + i, low, high);
    Line {
        initial_stock: draw(1, 0, 20_000),
        initial_price: draw(2, 0, 60_000),
        production: draw(3, 0, 5_000),
        reference_demand: draw(4, 0, 5_000),
        reference_price: draw(5, 1, 40_000),
        demand_sensitivity: draw(6, 0, 2_000),
        coverage: draw(7, 1, 8),
        price_sensitivity: draw(8, 0, 1_000),
        ..line(station, good, draw(9, 1, 4))
    }
}

const KEYS: [(i64, i64); 4] = [(1, 1), (1, 2), (2, 1), (2, 2)];

/// Four random lines whose production changes at random, run up to `last` tick.
fn random_run(seed: u64, last: u64) -> (Kernel, Vec<Line>) {
    let mut kernel = kernel_with(rules());
    let lines: Vec<Line> = KEYS
        .iter()
        .map(|(station, good)| random_line(seed, *station, *good))
        .collect();
    for line in &lines {
        declare(&mut kernel, 0, line).expect("accepted line");
    }
    for tick in 1..=last {
        if sample(seed, 50_000 + tick).is_multiple_of(5) {
            let (station, good) = KEYS[(sample(seed, 60_000 + tick) % 4) as usize];
            let production = between(seed, 70_000 + tick, 0, 5_000);
            set_production(&mut kernel, tick, station, good, production).expect("accepted");
        }
        let reactions = kernel.advance_to(tick).expect("advance");
        assert!(reactions.refusals.is_empty(), "{reactions:?}");
    }
    (kernel, lines)
}

/// Facts of the market after the declarations: type and fields, in log order.
fn chain(kernel: &Kernel) -> Vec<(u64, String, BTreeMap<String, i64>)> {
    kernel
        .fact_log()
        .iter()
        .filter_map(|fact| match fact.payload() {
            // The market chain only: the delivery component may follow it with its own facts.
            FactPayload::Declared(declared)
                if declared.fact.name.starts_with("market.")
                    && declared.fact.name != "market.line.declared" =>
            {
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

fn count(kernel: &Kernel, name: &str) -> usize {
    facts_of(kernel, name).count()
}

/// PM-T04 / increment 2: the projection's flow values come from the last
/// applied market fact, not from a second aggregate ledger.
#[test]
fn pm_t04_last_applied_flow_is_the_market_component_value() {
    let (kernel, _) = random_run(7, 20);
    let mut last = BTreeMap::new();
    for fact in facts_of(&kernel, "market.flows.applied") {
        last.insert(
            (fact["station"], fact["good"]),
            (fact["produced"], fact["consumed"]),
        );
    }
    let state = market(&kernel);
    for ((station, good), (produced, consumed)) in last {
        let line = state.line(station, good).expect("line");
        assert_eq!(
            (line.last_produced, line.last_consumed),
            (produced, consumed)
        );
    }
}

/// MS-T02
#[test]
fn ms_t02_the_books_of_each_good_balance_after_every_fact() {
    for seed in 0..10 {
        let (kernel, lines) = random_run(seed, 120);
        // Per good: initial stocks, plus production, minus consumption.
        let mut books: BTreeMap<i64, i64> = BTreeMap::new();
        for line in &lines {
            *books.entry(line.good).or_default() += line.initial_stock;
        }
        let mut state = Market::default();
        let mut declared = 0;
        let mut flows = 0;
        for fact in kernel.fact_log().iter() {
            kernel::RegionState::apply(&mut state, fact).expect("replayable");
            let FactPayload::Declared(payload) = fact.payload() else {
                continue;
            };
            declared += usize::from(payload.fact.name == "market.line.declared");
            if payload.fact.name == "market.flows.applied" {
                flows += 1;
                *books.get_mut(&payload.fields["good"]).unwrap() +=
                    payload.fields["produced"] - payload.fields["consumed"];
            }
            if declared == lines.len() {
                for (good, expected) in &books {
                    let held: i64 = [1, 2]
                        .iter()
                        .map(|station| state.line(*station, *good).unwrap().stock)
                        .sum();
                    assert_eq!(held, *expected, "seed {seed}, fact {}", fact.id());
                }
            }
        }
        assert!(flows > 100, "seed {seed}: {flows} flows");
    }
}

/// MS-T03
#[test]
fn ms_t03_a_demand_above_what_is_available_empties_the_stock() {
    let mut shortages = 0;
    for seed in 0..20 {
        let (kernel, _) = random_run(seed, 120);
        for flows in facts_of(&kernel, "market.flows.applied") {
            let available = flows["opening_stock"] + flows["produced"];
            assert_eq!(flows["consumed"] + flows["unmet"], flows["demanded"]);
            assert_eq!(flows["consumed"], flows["demanded"].min(available));
            assert!(flows["consumed"] >= 0 && flows["unmet"] >= 0);
            shortages += usize::from(flows["demanded"] > available);
        }
        for (station, good) in KEYS {
            let state = market(&kernel);
            let line = state.line(station, good).unwrap();
            assert!(line.stock >= 0 && line.price >= 0);
        }
    }
    assert!(shortages > 50, "{shortages} shortages");
    let mut kernel = kernel_with(rules());
    let scarce = Line {
        initial_stock: 100,
        production: 20,
        ..line(1, 1, 1)
    };
    declare(&mut kernel, 0, &scarce).unwrap();
    kernel.advance_to(1).unwrap();
    let flows = facts_of(&kernel, "market.flows.applied").next().unwrap();
    assert_eq!((flows["consumed"], flows["unmet"]), (120, 880));
    assert_eq!(market(&kernel).line(1, 1).unwrap().stock, 0);
}

fn two_lines(first: Line, second: Line) -> Kernel {
    let mut kernel = kernel_with(rules());
    declare(&mut kernel, 0, &first).unwrap();
    declare(&mut kernel, 0, &second).unwrap();
    kernel
}

/// MS-T04
#[test]
fn ms_t04_one_jump_or_tick_by_tick_records_the_same_bytes() {
    let build = || two_lines(line(1, 1, 3), line(2, 1, 5));
    let mut jump = build();
    jump.advance_to(300).unwrap();
    let mut steps = build();
    for tick in 1..=300 {
        steps.advance_to(tick).unwrap();
    }
    assert_eq!(jump.fact_log(), steps.fact_log());
    assert_eq!(count(&jump, "market.period.due"), 100 + 60);
    // Every deadline, at its tick, once.
    let due: Vec<u64> = chain(&jump)
        .into_iter()
        .filter(|(_, name, fields)| name == "market.period.due" && fields["station"] == 1)
        .map(|(tick, _, _)| tick)
        .collect();
    assert_eq!(due, (1..=100).map(|n| 3 * n).collect::<Vec<_>>());
}

/// MS-T05
#[test]
fn ms_t05_replay_from_a_snapshot_between_deadlines_gives_the_same_state() {
    for seed in 0..5 {
        let (kernel, _) = random_run(seed, 90);
        let recorded = kernel.fact_log().facts();
        for cut_tick in [1, 31, 62] {
            let cut = recorded.iter().filter(|f| f.tick() <= cut_tick).count();
            let mut log = FactLog::new("r1");
            let append = |log: &mut FactLog, fact: &Fact| {
                log.append_caused_by(
                    fact.tick(),
                    fact.executor(),
                    fact.causation().map(String::from),
                    fact.payload().clone(),
                )
                .expect("same order");
            };
            for fact in &recorded[..cut] {
                append(&mut log, fact);
            }
            let state = replay(Market::default(), &log).expect("up to the cut");
            let time = WorldTime(i64::try_from(cut_tick).unwrap() * TICK_MS);
            let snapshot = Snapshot::take(&mut log, cut_tick, time, &state).expect("snapshot");
            for fact in &recorded[cut..] {
                append(&mut log, fact);
            }
            let full = replay(Market::default(), &log).expect("full replay");
            let resumed = replay_from_snapshot(&snapshot, &log).expect("from the snapshot");
            assert_eq!(full, resumed, "seed {seed}, cut {cut_tick}");
            assert_ne!(full, state);
            assert_eq!(full, market(&kernel));
            for (station, good) in KEYS {
                let next = |m: &Market| m.line(station, good).unwrap().next_deadline_ms;
                assert_eq!(next(&full), next(&resumed));
                assert!(next(&full).unwrap() > 90 * TICK_MS);
            }
        }
    }
}

/// A refused source fact leaves the log unchanged.
fn assert_refused(
    kernel: &mut Kernel,
    expected: MarketError,
    code: &str,
    write: impl FnOnce(&mut Kernel) -> Result<kernel::Injection, SubmitError>,
) {
    let before = kernel.fact_log().clone();
    assert_eq!(write(kernel).unwrap_err(), SubmitError::Market(expected));
    assert_eq!(expected.code(), code);
    assert_eq!(kernel.fact_log(), &before, "{code}");
}

/// MS-T06
#[test]
fn ms_t06_each_refusal_leaves_the_log_unchanged() {
    let mut kernel = kernel_with(rules());
    declare(&mut kernel, 0, &line(1, 1, 10)).unwrap();
    assert_refused(
        &mut kernel,
        MarketError::LineExists,
        "market_line_exists",
        |k| declare(k, 1, &line(1, 1, 10)),
    );
    let fresh = line(1, 2, 10);
    let negative = [
        Line {
            initial_stock: -1,
            ..fresh
        },
        Line {
            initial_price: -1,
            ..fresh
        },
        Line {
            production: -1,
            ..fresh
        },
        Line {
            reference_demand: -1,
            ..fresh
        },
        Line {
            demand_sensitivity: -1,
            ..fresh
        },
        Line {
            price_sensitivity: -1,
            ..fresh
        },
    ];
    for bad in negative {
        let error = MarketError::NegativeQuantity;
        assert_refused(&mut kernel, error, "market_negative_quantity", |k| {
            declare(k, 1, &bad)
        });
    }
    let periods = [
        Line {
            period_ms: 0,
            ..fresh
        },
        Line {
            period_ms: -TICK_MS,
            ..fresh
        },
        Line {
            period_ms: TICK_MS + 1,
            ..fresh
        },
        Line {
            first_deadline_ms: 10 * TICK_MS + 1,
            ..fresh
        },
    ];
    for bad in periods {
        assert_refused(
            &mut kernel,
            MarketError::BadPeriod,
            "market_bad_period",
            |k| declare(k, 1, &bad),
        );
    }
    for first in [0, TICK_MS] {
        let late = Line {
            first_deadline_ms: first,
            ..fresh
        };
        let error = MarketError::DeadlinePast;
        assert_refused(&mut kernel, error, "market_deadline_past", |k| {
            declare(k, 1, &late)
        });
    }
    let references = [
        Line {
            reference_price: 0,
            ..fresh
        },
        Line {
            reference_price: -1,
            ..fresh
        },
        Line {
            coverage: 0,
            ..fresh
        },
        Line {
            coverage: -1,
            ..fresh
        },
    ];
    for bad in references {
        let error = MarketError::BadReference;
        assert_refused(&mut kernel, error, "market_bad_reference", |k| {
            declare(k, 1, &bad)
        });
    }
    // Each of the three reasons is required.
    for missing in REASONS {
        let others: Vec<&str> = REASONS.into_iter().filter(|r| *r != missing).collect();
        let mut partial = Kernel::new("r1");
        define_reasons(&mut partial, &others);
        partial.record_rules(0, types(), rules()).unwrap();
        assert_refused(
            &mut partial,
            MarketError::UnknownReason,
            "unknown_reason",
            |k| declare(k, 1, &fresh),
        );
    }
    assert_refused(
        &mut kernel,
        MarketError::UnknownLine,
        "market_unknown_line",
        |k| set_production(k, 1, 1, 2, 10),
    );
    let error = MarketError::NegativeQuantity;
    assert_refused(&mut kernel, error, "market_negative_quantity", |k| {
        set_production(k, 1, 1, 1, -1)
    });
    // Only the component records deadlines and flows.
    for name in ["market.period.due", "market.flows.applied"] {
        let definition = types().into_iter().find(|t| t.name == name).unwrap();
        let values = definition.fields.keys().map(|k| (k.clone(), 1)).collect();
        let before = kernel.fact_log().clone();
        assert_eq!(
            inject(&mut kernel, 1, name, values).unwrap_err(),
            SubmitError::EmitterNotAllowed
        );
        assert_eq!(kernel.fact_log(), &before);
    }
}

/// MS-T06: a market type definition that lacks a field the market needs.
#[test]
fn ms_t06_a_definition_lacking_a_field_is_refused() {
    let mut definitions = types();
    let set = definitions
        .iter_mut()
        .find(|t| t.name == "market.production.set")
        .unwrap();
    set.fields.remove("production");
    let mut kernel = Kernel::new("r1");
    define_reasons(&mut kernel, &REASONS);
    kernel.record_rules(0, definitions, Vec::new()).unwrap();
    declare(&mut kernel, 0, &line(1, 1, 10)).unwrap();
    let error = MarketError::MissingField;
    assert_refused(&mut kernel, error, "champs_non_conformes", |k| {
        let values = fields(&[("station", 1), ("good", 1)]);
        inject(k, 1, "market.production.set", values)
    });
}

/// MS-T07
#[test]
fn ms_t07_simultaneous_lines_run_by_station_then_good() {
    let mut chains = Vec::new();
    for order in [[0, 1, 2, 3], [3, 2, 1, 0], [2, 0, 3, 1]] {
        let mut kernel = kernel_with(rules());
        for index in order {
            let (station, good) = KEYS[index];
            declare(&mut kernel, 0, &line(station, good, 2)).unwrap();
        }
        kernel.advance_to(4).unwrap();
        chains.push(chain(&kernel));
    }
    assert_eq!(chains[0], chains[1]);
    assert_eq!(chains[0], chains[2]);
    // Each line ends its four facts before the next one starts.
    let names: Vec<&str> = chains[0].iter().map(|(_, name, _)| name.as_str()).collect();
    let one = [
        "market.period.due",
        "market.demand.assessed",
        "market.flows.applied",
        "market.price.assessed",
    ];
    assert_eq!(names, one.repeat(8));
    let due: Vec<(i64, i64)> = chains[0]
        .iter()
        .filter(|(_, name, _)| name == "market.period.due")
        .map(|(_, _, fields)| (fields["station"], fields["good"]))
        .collect();
    assert_eq!(due, KEYS.repeat(2));
}

/// MS-T07, envelope of section 3.2: causes along the chain, and the rules that produced.
#[test]
fn ms_t07_each_fact_of_a_chain_is_caused_by_the_previous_one() {
    let mut kernel = kernel_with(rules());
    let declaration = declare(&mut kernel, 0, &line(1, 1, 2)).unwrap().fact_id;
    kernel.advance_to(4).unwrap();
    let facts: Vec<&Fact> = kernel
        .fact_log()
        .iter()
        .skip_while(|f| f.id() != declaration)
        .skip(1)
        .filter(|f| match f.payload() {
            FactPayload::Declared(declared) => declared.fact.name.starts_with("market."),
            _ => true,
        })
        .collect();
    assert_eq!(facts.len(), 8);
    for four in facts.chunks(4) {
        assert_eq!(four[0].causation(), Some(declaration.as_str()));
        for pair in four.windows(2) {
            assert_eq!(pair[1].causation(), Some(pair[0].id()));
            assert_eq!(pair[1].tick(), pair[0].tick());
        }
        let rules: Vec<_> = four.iter().map(|f| f.produced_by_rule()).collect();
        assert_eq!(
            rules,
            [
                None,
                Some(("station_demand", 1)),
                None,
                Some(("station_price", 1))
            ]
        );
        assert!(four.iter().all(|f| f.executor().is_none()));
    }
}

/// A rule of key `key` triggered by `trigger`, writing one field of a market fact.
fn test_rule(key: &str, trigger: &str, emitted: &str, field: &str, expr: &str) -> RuleDefinition {
    let read = if trigger == "market.period.due" {
        "due_price"
    } else {
        "flows_price"
    };
    let text = format!(
        "key = \"{key}\"\nversion = 1\nentry_tick = 0\ntype = \"dynamic\"\nreads = [\"{read}\"]\n\
         writes = [\"{key}_result\"]\nconsumes = [\"{trigger}@1\"]\ntrigger = \"{trigger}@1\"\n\
         [source]\nkey = \"test\"\nstatus = \"DÉCISION DE CONCEPTION\"\n\
         [[parameters]]\nname = \"huge\"\nvalue = {huge}\nunit = \"u\"\n\
         status = \"DÉCISION DE CONCEPTION\"\nprovisional = false\n\
         [[steps]]\nname = \"{key}_result\"\nexpr = \"{expr}\"\n\
         [[emissions]]\nfact = \"{emitted}@1\"\nfields = {{ {field} = \"{key}_result\" }}\n",
        huge = i64::MAX,
    );
    rule_loader::load(&text).unwrap_or_else(|error| panic!("{error:?}\n{text}"))
}

fn demand_rule(key: &str, expr: &str) -> RuleDefinition {
    let (due, demand) = ("market.period.due", "market.demand.assessed");
    test_rule(key, due, demand, "quantity", expr)
}

/// One line run over two deadlines with these rules.
fn two_deadlines(rules: Vec<RuleDefinition>, line: Line) -> (Kernel, kernel::Reactions) {
    let mut kernel = kernel_with(rules);
    declare(&mut kernel, 0, &line).unwrap();
    let reactions = kernel.advance_to(2).unwrap();
    // The next deadline took place whatever happened at the first.
    assert_eq!(count(&kernel, "market.period.due"), 2);
    (kernel, reactions)
}

fn assert_untouched(kernel: &Kernel, line: &Line) {
    let state = market(kernel);
    let after = state.line(line.station, line.good).unwrap();
    assert_eq!(
        (after.stock, after.price),
        (line.initial_stock, line.initial_price)
    );
    assert_eq!(count(kernel, "market.flows.applied"), 0);
    assert_eq!(count(kernel, "market.price.assessed"), 0);
}

/// MS-T08
#[test]
fn ms_t08_without_a_demand_nothing_changes() {
    let plain = line(1, 1, 1);
    // No rule in force: the deadlines are still recorded.
    let (kernel, reactions) = two_deadlines(Vec::new(), plain);
    assert_eq!(reactions, kernel::Reactions::default());
    assert_untouched(&kernel, &plain);
    // A rule that fails.
    let failing = demand_rule("failing", "due_price * huge");
    let (kernel, reactions) = two_deadlines(vec![failing, rule_file("station_price")], plain);
    assert_eq!(reactions.errors.len(), 2);
    assert_eq!(reactions.errors[0].cause, EvalCause::Overflow);
    assert_untouched(&kernel, &plain);
    // A negative demand.
    let negative = demand_rule("negative", "due_price - huge");
    let (kernel, reactions) = two_deadlines(vec![negative], plain);
    assert_eq!(reactions.refusals, [MarketError::NegativeQuantity; 2]);
    assert_eq!(count(&kernel, "market.demand.assessed"), 0);
    assert_untouched(&kernel, &plain);
}

/// MS-T08
#[test]
fn ms_t08_an_overflow_of_the_stock_leaves_the_line_unchanged() {
    let full = Line {
        initial_stock: i64::MAX,
        production: 1,
        ..line(1, 1, 1)
    };
    let (kernel, reactions) = two_deadlines(vec![rule_file("station_demand")], full);
    assert_eq!(reactions.refusals, [MarketError::Overflow; 2]);
    assert_eq!(MarketError::Overflow.code(), "depassement");
    assert_untouched(&kernel, &full);
}

/// MS-T08
#[test]
fn ms_t08_without_a_price_the_flows_apply_and_the_price_stays() {
    let plain = line(1, 1, 1);
    let demand = || rule_file("station_demand");
    let (flows, price) = ("market.flows.applied", "market.price.assessed");
    let failing = test_rule("failing", flows, price, "price", "flows_price * huge");
    let negative = test_rule("negative", flows, price, "price", "flows_price - huge");
    for rules in [
        vec![demand()],
        vec![demand(), failing],
        vec![demand(), negative],
    ] {
        let refused = rules.iter().any(|rule| rule.key == "negative");
        let failed = rules.iter().any(|rule| rule.key == "failing");
        let (kernel, reactions) = two_deadlines(rules, plain);
        assert_eq!(reactions.errors.len(), if failed { 2 } else { 0 });
        let expected = vec![MarketError::NegativeQuantity; if refused { 2 } else { 0 }];
        assert_eq!(reactions.refusals, expected);
        let state = market(&kernel);
        let after = state.line(1, 1).unwrap();
        assert_eq!((after.stock, after.price), (3_000, 15_000));
        assert_eq!(count(&kernel, price), 0);
    }
}

/// MS-T08
#[test]
fn ms_t08_an_unexpected_demand_or_price_is_refused() {
    let plain = line(1, 1, 1);
    // A second demand for the same deadline.
    let twice = vec![
        demand_rule("first", "due_price - due_price"),
        demand_rule("second", "due_price"),
    ];
    let (kernel, reactions) = two_deadlines(twice, plain);
    assert_eq!(reactions.refusals, [MarketError::UnexpectedDemand; 2]);
    assert_eq!(count(&kernel, "market.demand.assessed"), 2);
    assert!(facts_of(&kernel, "market.flows.applied").all(|f| f["demanded"] == 0));
    // A price that answers a deadline instead of flows.
    let early = test_rule(
        "early",
        "market.period.due",
        "market.price.assessed",
        "price",
        "due_price",
    );
    let (kernel, reactions) = two_deadlines(vec![early], plain);
    assert_eq!(reactions.refusals, [MarketError::UnexpectedPrice; 2]);
    assert_untouched(&kernel, &plain);
    // Written by the world engine, they answer nothing.
    let mut kernel = kernel_with(Vec::new());
    declare(&mut kernel, 0, &plain).unwrap();
    kernel.advance_to(1).unwrap();
    let error = MarketError::UnexpectedDemand;
    assert_refused(&mut kernel, error, "market_unexpected_demand", |k| {
        inject(k, 1, "market.demand.assessed", fields(&[("quantity", 1)]))
    });
    let error = MarketError::UnexpectedPrice;
    assert_refused(&mut kernel, error, "market_unexpected_price", |k| {
        inject(k, 1, "market.price.assessed", fields(&[("price", 1)]))
    });
}

/// MS-T09
#[test]
fn ms_t09_the_same_run_records_the_same_facts() {
    for seed in 0..5 {
        let (first, _) = random_run(seed, 80);
        let (second, _) = random_run(seed, 80);
        assert_eq!(first.fact_log(), second.fact_log(), "seed {seed}");
        assert_eq!(market(&first), market(&second));
    }
}

/// MS-T10
#[test]
fn ms_t10_a_production_change_applies_from_the_next_deadline() {
    let mut kernel = kernel_with(rules());
    declare(&mut kernel, 0, &line(1, 1, 10)).unwrap();
    // Between two deadlines, then at the tick of a deadline, which runs first.
    set_production(&mut kernel, 15, 1, 1, 70).unwrap();
    set_production(&mut kernel, 30, 1, 1, 90).unwrap();
    kernel.advance_to(40).unwrap();
    let produced: Vec<i64> = facts_of(&kernel, "market.flows.applied")
        .map(|flows| flows["produced"])
        .collect();
    assert_eq!(produced, [500, 70, 70, 90]);
}

/// Section 6: a deadline of a tick runs before any fact submitted at that tick, whatever the
/// way the fact is written.
#[test]
fn a_deadline_runs_before_a_batch_of_rules_of_its_tick() {
    let mut kernel = kernel_with(Vec::new());
    declare(&mut kernel, 0, &line(1, 1, 5)).unwrap();
    kernel
        .record_rules(5, Vec::new(), rules())
        .expect("admitted");
    // The deadline of tick 5 ran without rules, that of tick 10 with them.
    kernel.advance_to(10).unwrap();
    let demands: Vec<u64> = kernel
        .fact_log()
        .iter()
        .filter(|f| f.fact_type() == "market.demand.assessed")
        .map(Fact::tick)
        .collect();
    assert_eq!(demands, [10]);
    // A world fact of a later tick comes after the deadlines before it.
    let departure = FactPayload::VesselDepartureOccurred {
        vessel: kernel::EntityId(1),
        base: "b".into(),
    };
    kernel.record_world_fact(22, departure).expect("recorded");
    assert_eq!(count(&kernel, "market.period.due"), 4);
}
