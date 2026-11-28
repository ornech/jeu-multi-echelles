//! Technical guarantees of the series of the rules (`specs/noyau/series-des-regles.md`):
//! SE-T01 to SE-T08, SE-T10, SE-T11 and SE-T13, and the summary of a deletion (SF-T14,
//! `specs/noyau/suppression-des-faits.md`). SE-T09 is the rule loader
//! (`crates/rule_loader/tests/series.rs`); SE-T12 is the rest of the test suite. Every name and
//! value here is test data.

use std::collections::BTreeMap;

use kernel::{
    AdmissionCause, BOOTSTRAP_REASON, Deletion, Emitter, EvalCause, FactPayload,
    FactTypeDefinition, Hash, Injection, Kernel, RuleDefinition, RuleType, Rulebook, SubmitError,
    TypeRef, UnstoredFacts, parse_expr, philox4x64_10, replay,
};

const TICK_MS: i64 = 60_000;
/// Ticks in a period of the series of these tests.
const PERIOD: u64 = 5;

const SALE: &str = "test.sale.recorded";
const REQUEST: &str = "test.report.requested";
const REPORT: &str = "test.report.computed";

// ---------------------------------------------------------------------------------------------
// A world of sales and report requests
// ---------------------------------------------------------------------------------------------

fn fact_type(name: &str, fields: &[&str], variables: &str) -> FactTypeDefinition {
    let required: Vec<String> = fields.iter().map(|f| format!("\"{f}\"")).collect();
    let properties: Vec<String> = fields
        .iter()
        .map(|f| format!("\"{f}\": {{\"type\": \"integer\"}}"))
        .collect();
    rule_loader::load_fact_type(&format!(
        r#"{{"$id": "schemas/facts/{name}.v1.schema.json", "title": "{name}",
            "x-kinds": ["world"], "x-emitters": ["world-engine"],
            "type": "object", "additionalProperties": false, "required": [{}],
            "properties": {{{}}}{variables}}}"#,
        required.join(", "),
        properties.join(", "),
    ))
    .expect("loadable schema")
}

fn types() -> Vec<FactTypeDefinition> {
    vec![
        fact_type(SALE, &["station", "good", "price", "quantity"], ""),
        fact_type(
            REQUEST,
            &["station", "good"],
            r#", "x-variables": {"report_station": {"value": "station"},
                                 "report_good": {"value": "good"}}"#,
        ),
        fact_type(REPORT, &["amount", "quantity", "periods"], ""),
    ]
}

/// A rule that reports one series of the sales for the key a request names.
#[derive(Clone, Copy)]
struct Report {
    key: &'static str,
    version: u64,
    entry_tick: u64,
    window: i64,
    incomplete: &'static str,
    value: &'static str,
    weight: Option<&'static str>,
}

const fn report(key: &'static str, window: i64, incomplete: &'static str) -> Report {
    Report {
        key,
        version: 1,
        entry_tick: 0,
        window,
        incomplete,
        value: "price",
        weight: Some("quantity"),
    }
}

fn rule(spec: Report) -> RuleDefinition {
    let Report {
        key,
        version,
        entry_tick,
        window,
        incomplete,
        value,
        weight,
    } = spec;
    let weight = weight.map_or(String::new(), |field| format!("weight = \"{field}\"\n"));
    let period_ms = PERIOD as i64 * TICK_MS;
    let text = format!(
        r#"key = "{key}"
version = {version}
entry_tick = {entry_tick}
type = "consequence"
reads = ["report_station", "report_good"]
writes = ["{key}_amount", "{key}_quantity", "{key}_covered"]
consumes = ["{REQUEST}@1", "{SALE}@1"]
trigger = "{REQUEST}@1"
[source]
key = "test"
status = "DÉCISION DE CONCEPTION"
[[parameters]]
name = "period_ms"
value = {period_ms}
unit = "milliseconde du monde"
status = "DÉCISION DE CONCEPTION"
provisional = false
[[parameters]]
name = "window_periods"
value = {window}
unit = "période"
status = "DÉCISION DE CONCEPTION"
provisional = false
[[series]]
name = "sales"
fact = "{SALE}@1"
keys = ["station", "good"]
value = "{value}"
{weight}period = "period_ms"
window = "window_periods"
incomplete = "{incomplete}"
[[steps]]
name = "{key}_amount"
expr = "lookup(sales_amount, report_station, report_good)"
[[steps]]
name = "{key}_quantity"
expr = "lookup(sales_quantity, report_station, report_good)"
[[steps]]
name = "{key}_covered"
expr = "sales_periods"
[[emissions]]
fact = "{REPORT}@1"
fields = {{ amount = "{key}_amount", quantity = "{key}_quantity", periods = "{key}_covered" }}
"#
    );
    rule_loader::load(&text).unwrap_or_else(|error| panic!("{error:?}\n{text}"))
}

/// Two windows on the same weighted series, and a series without weight.
fn three_reports() -> Vec<RuleDefinition> {
    let mut count = report("count", 3, "wait");
    count.weight = None;
    vec![
        rule(report("long", 4, "wait")),
        rule(report("short", 2, "partial")),
        rule(count),
    ]
}

fn kernel_with(rules: Vec<RuleDefinition>) -> Kernel {
    let mut kernel = Kernel::new("r1");
    let reason = FactPayload::WorldCreationReasonDefined {
        creation_reason: "test".into(),
        designation: "reason.test".into(),
        genesis_admitted: false,
        reason: BOOTSTRAP_REASON.into(),
    };
    kernel.record_world_fact(0, reason).expect("a new reason");
    kernel
        .record_rules(0, types(), rules)
        .expect("admitted batch");
    kernel
}

fn inject(kernel: &mut Kernel, tick: u64, name: &str, values: &[(&str, i64)]) -> Injection {
    let fact = TypeRef {
        name: name.into(),
        version: 1,
    };
    let fields: BTreeMap<String, i64> = values
        .iter()
        .map(|(field, value)| (String::from(*field), *value))
        .collect();
    kernel
        .inject_source_fact(tick, Emitter::WorldEngine, fact, fields)
        .expect("accepted source fact")
}

fn sale(kernel: &mut Kernel, tick: u64, key: (i64, i64), price: i64, quantity: i64) {
    let values = [
        ("station", key.0),
        ("good", key.1),
        ("price", price),
        ("quantity", quantity),
    ];
    assert!(inject(kernel, tick, SALE, &values).errors.is_empty());
}

/// Amount, quantity and covered periods, as a rule reported them.
type Values = (i64, i64, i64);

/// What each rule answered to one request: values, or the cause of its failure.
type Answers = BTreeMap<String, Result<Values, EvalCause>>;

fn ask(kernel: &mut Kernel, tick: u64, key: (i64, i64)) -> Answers {
    let injection = inject(
        kernel,
        tick,
        REQUEST,
        &[("station", key.0), ("good", key.1)],
    );
    let mut answers: Answers = injection
        .errors
        .iter()
        .map(|error| (error.rule.clone(), Err(error.cause)))
        .collect();
    for fact in kernel.fact_log().iter() {
        if fact.causation() != Some(injection.fact_id.as_str()) {
            continue;
        }
        let FactPayload::Declared(declared) = fact.payload() else {
            panic!("a rule fact");
        };
        let (rule, _) = fact.produced_by_rule().expect("a rule fact");
        let field = |name: &str| declared.fields[name];
        let values = (field("amount"), field("quantity"), field("periods"));
        assert!(answers.insert(rule.to_string(), Ok(values)).is_none());
    }
    answers
}

fn one(rule: &str, answer: Result<Values, EvalCause>) -> Answers {
    [(rule.to_string(), answer)].into_iter().collect()
}

fn book(kernel: &Kernel) -> Rulebook {
    replay(Rulebook::default(), kernel.fact_log()).expect("replay")
}

/// Reproducible pseudo-random samples (no global generator).
struct Draws {
    seed: u64,
    count: u64,
}

impl Draws {
    fn between(&mut self, low: i64, high: i64) -> i64 {
        self.count += 1;
        let drawn = philox4x64_10([self.count, 0, 0, 0], [self.seed, 13])[0];
        low + i64::try_from(drawn % u64::try_from(high - low + 1).expect("ordered")).expect("small")
    }

    fn key(&mut self) -> (i64, i64) {
        (self.between(1, 2), self.between(1, 2))
    }
}

/// One sale or one request, at a tick that may or may not move: what a request answered.
fn step(kernel: &mut Kernel, draws: &mut Draws, tick: &mut u64) -> Option<((i64, i64), Answers)> {
    *tick += draws.between(0, 4) as u64;
    let key = draws.key();
    if draws.between(0, 2) == 0 {
        Some((key, ask(kernel, *tick, key)))
    } else {
        let price = draws.between(-50, 100);
        sale(kernel, *tick, key, price, draws.between(0, 20));
        None
    }
}

// ---------------------------------------------------------------------------------------------
// The guarantees
// ---------------------------------------------------------------------------------------------

/// A sale of the reference: its tick, key, price and quantity.
type Sold = (u64, (i64, i64), i64, i64);

/// What a rule declared at tick 0 should answer, from the sales alone.
fn reference(
    sales: &[Sold],
    tick: u64,
    key: (i64, i64),
    window: u64,
    partial: bool,
    weighted: bool,
) -> Option<Result<Values, EvalCause>> {
    let current = tick / PERIOD;
    let low = current.saturating_sub(window);
    let covered = current - low;
    if covered == 0 || (!partial && covered < window) {
        return None;
    }
    let read: Vec<&Sold> = sales
        .iter()
        .filter(|(at, of, _, _)| *of == key && (low..current).contains(&(at / PERIOD)))
        .collect();
    if read.is_empty() {
        return Some(Err(EvalCause::MissingKey));
    }
    let amount = read
        .iter()
        .map(|(_, _, price, quantity)| if weighted { price * quantity } else { *price })
        .sum();
    let quantity = read
        .iter()
        .map(|(_, _, _, quantity)| if weighted { *quantity } else { 1 })
        .sum();
    Some(Ok((amount, quantity, covered as i64)))
}

#[test]
fn se_t01_each_value_read_is_the_one_the_facts_give() {
    // SE-T01.
    let (mut read, mut absent) = (0, 0);
    for seed in 0..12 {
        let mut kernel = kernel_with(three_reports());
        let mut draws = Draws { seed, count: 0 };
        let mut tick = 0;
        let mut sales: Vec<Sold> = Vec::new();
        for i in 0..200 {
            tick += draws.between(0, 3) as u64;
            let key = draws.key();
            if draws.between(0, 2) > 0 {
                let price = draws.between(-50, 100);
                let quantity = draws.between(0, 20);
                sale(&mut kernel, tick, key, price, quantity);
                sales.push((tick, key, price, quantity));
                continue;
            }
            let expected: Answers = [
                ("long", 4, false, true),
                ("short", 2, true, true),
                ("count", 3, false, false),
            ]
            .into_iter()
            .filter_map(|(name, window, partial, weighted)| {
                let answer = reference(&sales, tick, key, window, partial, weighted)?;
                Some((name.to_string(), answer))
            })
            .collect();
            let answers = ask(&mut kernel, tick, key);
            assert_eq!(answers, expected, "{seed}/{i} tick {tick} {key:?}");
            read += answers.values().filter(|a| a.is_ok()).count();
            absent += answers.values().filter(|a| a.is_err()).count();
        }
    }
    assert!(read > 500 && absent > 0, "{read} {absent}");
}

#[test]
fn se_t02_replay_snapshot_and_live_series_are_equal() {
    // SE-T02.
    for seed in 0..6 {
        let mut kernel = kernel_with(three_reports());
        let mut draws = Draws { seed, count: 0 };
        let mut tick = 0;
        for _ in 0..80 {
            step(&mut kernel, &mut draws, &mut tick);
        }
        assert_eq!(kernel.check_live_state(), Ok(()));
        tick += 1;
        kernel.advance_to(tick).expect("a later tick");
        let snapshot = kernel.snapshot(tick).expect("a snapshot");
        let log = kernel.fact_log().clone();
        let head = log.head();
        let mut restored = Kernel::restore(&snapshot, log, head).expect("restored");
        assert_eq!(restored.check_live_state(), Ok(()));
        // The snapshot closes its tick.
        tick += 1;
        let mut other = Draws {
            seed,
            count: draws.count,
        };
        let mut other_tick = tick;
        for _ in 0..80 {
            let live = step(&mut kernel, &mut draws, &mut tick);
            assert_eq!(live, step(&mut restored, &mut other, &mut other_tick));
        }
        assert_eq!(kernel.fact_log().head(), restored.fact_log().head());
        // A book replayed from the first fact answers a request as the live one did.
        let last = kernel
            .fact_log()
            .iter()
            .rfind(|fact| fact.fact_type() == REQUEST)
            .expect("a request");
        let mut replayed = Rulebook::default();
        for fact in kernel.fact_log().iter() {
            if fact.id() == last.id() {
                break;
            }
            kernel::RegionState::apply(&mut replayed, fact).expect("applied");
        }
        let produced = replayed
            .react(last)
            .into_iter()
            .filter_map(Result::ok)
            .flat_map(|production| production.facts)
            .count();
        let recorded = kernel
            .fact_log()
            .iter()
            .filter(|fact| fact.causation() == Some(last.id()))
            .count();
        assert_eq!(produced, recorded);
        assert_eq!(book(&kernel), book(&restored));
    }
}

fn keeping(ticks: i64) -> Vec<FactPayload> {
    vec![FactPayload::RetentionDurationDefined {
        duration_ms: ticks * TICK_MS,
        reason: "test".into(),
    }]
}

#[test]
fn se_t03_deletion_and_retention_settings_change_no_value() {
    // SE-T03.
    let mut removed = 0;
    for seed in 0..6 {
        // Sales kept for one tick, for thirty, or for good.
        for (ticks, sales_kept) in [(1, false), (30, false), (1, true)] {
            let mut witness = kernel_with(three_reports());
            let mut subject = witness.clone();
            let mut retention = keeping(ticks);
            if sales_kept {
                retention.push(FactPayload::RetentionKindDefined {
                    fact_type: SALE.into(),
                    ledger_reason: None,
                    reason: "test".into(),
                });
            }
            for fact in retention {
                subject.record_world_fact(0, fact).expect("accepted");
            }
            let [mut drawn, mut same] = [0, 1].map(|_| Draws { seed, count: 0 });
            let (mut tick, mut other_tick) = (0, 0);
            for i in 0..150 {
                if i % 20 == 19 {
                    tick += 1;
                    other_tick += 1;
                    subject.advance_to(tick).expect("a later tick");
                    let snapshot = subject.snapshot(tick).expect("a snapshot");
                    let verified = subject.verify_snapshot(&snapshot).expect("verified");
                    removed += subject
                        .delete_old_facts(&verified)
                        .expect("deleted")
                        .removed;
                    let log = subject.fact_log().clone();
                    let head = log.head();
                    subject = Kernel::restore(&snapshot, log, head).expect("restored");
                    // The next facts come after the checkpoint.
                    tick += 1;
                    other_tick += 1;
                }
                assert_eq!(
                    step(&mut subject, &mut drawn, &mut tick),
                    step(&mut witness, &mut same, &mut other_tick),
                    "{seed}/{ticks}/{i}"
                );
            }
        }
    }
    assert!(removed > 500, "{removed}");
}

#[test]
fn se_t04_one_identity_gives_one_series() {
    // SE-T04.
    let mut kernel = kernel_with(vec![
        rule(report("long", 4, "wait")),
        rule(report("short", 2, "wait")),
    ]);
    for tick in 0..20 {
        sale(&mut kernel, tick, (1, 1), tick as i64, 1);
    }
    assert_eq!(book(&kernel).series_sizes(), vec![(4, 4)]);
    // Periods 0 to 3 for the long window, 2 and 3 for the short one.
    let mut expected = one("long", Ok(((0..20).sum(), 20, 4)));
    expected.extend(one("short", Ok(((10..20).sum(), 10, 2))));
    assert_eq!(ask(&mut kernel, 20, (1, 1)), expected);
    // Another value field is another series.
    let mut other = report("other", 2, "wait");
    other.value = "quantity";
    let three = kernel_with(vec![rule(report("long", 4, "wait")), rule(other)]);
    assert_eq!(book(&three).series_sizes(), vec![(4, 0), (2, 0)]);
}

#[test]
fn se_t04_two_declarations_of_one_rule_may_read_two_windows() {
    // SE-T04, section 6: a trend.
    let text = format!(
        r#"key = "trend"
version = 1
entry_tick = 0
type = "dynamic"
reads = ["report_station", "report_good"]
writes = ["recent", "whole", "covered"]
consumes = ["{REQUEST}@1", "{SALE}@1"]
trigger = "{REQUEST}@1"
[source]
key = "test"
status = "DÉCISION DE CONCEPTION"
[[parameters]]
name = "period_ms"
value = {}
unit = "milliseconde du monde"
status = "DÉCISION DE CONCEPTION"
provisional = false
[[parameters]]
name = "one"
value = 1
unit = "période"
status = "DÉCISION DE CONCEPTION"
provisional = false
[[parameters]]
name = "three"
value = 3
unit = "période"
status = "DÉCISION DE CONCEPTION"
provisional = false
[[series]]
name = "last"
fact = "{SALE}@1"
keys = ["station", "good"]
value = "price"
period = "period_ms"
window = "one"
incomplete = "wait"
[[series]]
name = "all"
fact = "{SALE}@1"
keys = ["station", "good"]
value = "price"
period = "period_ms"
window = "three"
incomplete = "wait"
[[steps]]
name = "recent"
expr = "floor_div(lookup(last_amount, report_station, report_good), lookup(last_quantity, report_station, report_good))"
[[steps]]
name = "whole"
expr = "floor_div(lookup(all_amount, report_station, report_good), lookup(all_quantity, report_station, report_good))"
[[steps]]
name = "covered"
expr = "all_periods"
[[emissions]]
fact = "{REPORT}@1"
fields = {{ amount = "recent", quantity = "whole", periods = "covered" }}
"#,
        PERIOD as i64 * TICK_MS
    );
    let mut kernel = kernel_with(vec![rule_loader::load(&text).expect("loadable")]);
    for tick in 0..15 {
        // Prices of 10, 20 then 60 in the three periods.
        let price = [10, 20, 60][(tick / PERIOD) as usize];
        sale(&mut kernel, tick, (1, 1), price, 1);
    }
    assert_eq!(book(&kernel).series_sizes().len(), 1);
    assert_eq!(ask(&mut kernel, 15, (1, 1)), one("trend", Ok((60, 30, 3))));
}

#[test]
fn se_t05_the_size_of_a_series_does_not_depend_on_the_age_of_the_world() {
    // SE-T05.
    for ticks in [50, 500, 2_000] {
        let mut kernel = kernel_with(vec![rule(report("long", 4, "wait"))]);
        for tick in 0..ticks {
            sale(&mut kernel, tick, (1, 1), 1, 1);
            sale(&mut kernel, tick, (2, 1), 1, 1);
        }
        assert_eq!(book(&kernel).series_sizes(), vec![(4, 5)], "{ticks}");
    }
}

#[test]
fn se_t06_an_incomplete_series_follows_the_declared_behaviour() {
    // SE-T06.
    let mut kernel = kernel_with(vec![
        rule(report("waiting", 2, "wait")),
        rule(report("partial", 2, "partial")),
    ]);
    sale(&mut kernel, 1, (1, 1), 7, 2);
    // The current period is never read.
    assert_eq!(ask(&mut kernel, PERIOD - 1, (1, 1)), Answers::new());
    assert_eq!(
        ask(&mut kernel, PERIOD, (1, 1)),
        one("partial", Ok((14, 2, 1)))
    );
    sale(&mut kernel, PERIOD + 1, (1, 1), 3, 1);
    let mut both = one("waiting", Ok((17, 3, 2)));
    both.extend(one("partial", Ok((17, 3, 2))));
    assert_eq!(ask(&mut kernel, 2 * PERIOD, (1, 1)), both);
    // A period without a sale counts for nothing, as long as the key is there.
    let mut empty = one("waiting", Ok((3, 1, 2)));
    empty.extend(one("partial", Ok((3, 1, 2))));
    assert_eq!(ask(&mut kernel, 3 * PERIOD, (1, 1)), empty);
    // A key silent for the whole window, or never seen, has no value.
    let mut absent = one("waiting", Err(EvalCause::MissingKey));
    absent.extend(one("partial", Err(EvalCause::MissingKey)));
    assert_eq!(ask(&mut kernel, 4 * PERIOD, (1, 1)), absent);
    assert_eq!(ask(&mut kernel, 4 * PERIOD, (9, 9)), absent);
}

fn add_rule(kernel: &mut Kernel, tick: u64, spec: Report) {
    kernel
        .record_rules(tick, Vec::new(), vec![rule(spec)])
        .expect("admitted");
}

#[test]
fn se_t07_a_series_declared_during_play_starts_at_the_next_period() {
    // SE-T07, section 6: a declaration on the bound of a period.
    let mut kernel = kernel_with(Vec::new());
    for tick in 0..2 * PERIOD {
        sale(&mut kernel, tick, (1, 1), 1, 1);
    }
    add_rule(&mut kernel, 2 * PERIOD, report("late", 2, "partial"));
    for tick in 2 * PERIOD..4 * PERIOD {
        sale(&mut kernel, tick, (1, 1), 100, 1);
    }
    assert_eq!(ask(&mut kernel, 4 * PERIOD - 1, (1, 1)), Answers::new());
    assert_eq!(
        ask(&mut kernel, 4 * PERIOD, (1, 1)),
        one("late", Ok((500, 5, 1)))
    );
}

#[test]
fn se_t07_a_series_declared_after_a_fact_of_tick_zero_does_not_claim_that_period() {
    // SE-T07, section 6: the sale recorded before the rule is not in the series.
    let mut kernel = kernel_with(Vec::new());
    sale(&mut kernel, 0, (1, 1), 1, 1);
    add_rule(&mut kernel, 0, report("late", 2, "partial"));
    for tick in 0..2 * PERIOD {
        sale(&mut kernel, tick, (1, 1), 100, 1);
    }
    assert_eq!(ask(&mut kernel, 2 * PERIOD - 1, (1, 1)), Answers::new());
    assert_eq!(
        ask(&mut kernel, 2 * PERIOD, (1, 1)),
        one("late", Ok((500, 5, 1)))
    );
}

#[test]
fn se_t07_a_new_identity_is_empty_and_a_version_recorded_early_fills_its_own() {
    // SE-T07.
    let mut kernel = kernel_with(vec![rule(report("price", 2, "partial"))]);
    sale(&mut kernel, 1, (1, 1), 7, 2);
    let mut counted = report("price", 2, "wait");
    counted.version = 2;
    counted.entry_tick = 8 * PERIOD;
    counted.weight = None;
    add_rule(&mut kernel, 2, counted);
    for tick in PERIOD..8 * PERIOD {
        sale(&mut kernel, tick, (1, 1), 4, 3);
    }
    // At its entry the new version finds its window full: two periods of five sales.
    assert_eq!(
        ask(&mut kernel, 8 * PERIOD, (1, 1)),
        one("price", Ok((40, 10, 2)))
    );
    // A change of identity at the entry leaves nothing to read.
    let mut squared = report("price", 2, "partial");
    squared.version = 3;
    squared.entry_tick = 9 * PERIOD;
    squared.value = "quantity";
    add_rule(&mut kernel, 9 * PERIOD, squared);
    assert_eq!(ask(&mut kernel, 9 * PERIOD, (1, 1)), Answers::new());
}

#[test]
fn se_t07_a_longer_window_does_not_bring_dropped_periods_back() {
    // SE-T07.
    let mut kernel = kernel_with(vec![rule(report("price", 2, "wait"))]);
    for tick in 0..6 * PERIOD {
        sale(&mut kernel, tick, (1, 1), (tick / PERIOD) as i64, 1);
    }
    let mut longer = report("price", 4, "partial");
    longer.version = 2;
    longer.entry_tick = 6 * PERIOD;
    add_rule(&mut kernel, 6 * PERIOD, longer);
    // In period 6, periods 4 and 5 alone are sure to be whole.
    assert_eq!(
        ask(&mut kernel, 6 * PERIOD, (1, 1)),
        one("price", Ok((5 * 4 + 5 * 5, 10, 2)))
    );
    for tick in 6 * PERIOD..8 * PERIOD {
        sale(&mut kernel, tick, (1, 1), (tick / PERIOD) as i64, 1);
    }
    assert_eq!(
        ask(&mut kernel, 8 * PERIOD, (1, 1)),
        one("price", Ok((5 * (4 + 5 + 6 + 7), 20, 4)))
    );
    assert_eq!(book(&kernel).series_sizes(), vec![(4, 5)]);
}

#[test]
fn se_t08_each_refused_series_leaves_the_log_unchanged() {
    // SE-T08.
    use AdmissionCause::{
        DuplicateName, FieldsMismatch, IncompatibleNature, SeriesForbidden, SeriesNotConsumed,
        SeriesParameter,
    };
    type Damage = fn(&mut RuleDefinition);
    fn step_of(rule: &mut RuleDefinition, text: &str) {
        rule.steps[0].expr = parse_expr(text).expect("an expression");
    }
    let cases: [(AdmissionCause, Damage); 17] = [
        (SeriesForbidden, |r| r.rule_type = RuleType::ActorDecision),
        (SeriesForbidden, |r| r.rule_type = RuleType::Information),
        (SeriesNotConsumed, |r| r.consumes.retain(|f| f.name != SALE)),
        (FieldsMismatch, |r| r.series[0].keys.clear()),
        (FieldsMismatch, |r| r.series[0].keys[1] = "nowhere".into()),
        (FieldsMismatch, |r| r.series[0].value = "nowhere".into()),
        (FieldsMismatch, |r| {
            r.series[0].weight = Some("nowhere".into())
        }),
        (SeriesParameter, |r| r.series[0].period = "nowhere".into()),
        (SeriesParameter, |r| r.series[0].window = "nowhere".into()),
        (SeriesParameter, |r| r.parameters[0].value = 0),
        (SeriesParameter, |r| r.parameters[0].value = -60_000),
        (SeriesParameter, |r| r.parameters[0].value = 90_000),
        (SeriesParameter, |r| r.parameters[1].value = 0),
        (DuplicateName, |r| {
            let again = r.series[0].clone();
            r.series.push(again);
        }),
        (DuplicateName, |r| {
            r.parameters[1].name = "sales_periods".into();
            r.series[0].window = "sales_periods".into();
        }),
        (IncompatibleNature, |r| step_of(r, "sales_amount")),
        (IncompatibleNature, |r| {
            step_of(r, "lookup(sales_amount, report_station)")
        }),
    ];
    for (i, (cause, damage)) in cases.into_iter().enumerate() {
        let mut kernel = kernel_with(Vec::new());
        let log = kernel.fact_log().clone();
        let mut definition = rule(report("price", 2, "wait"));
        damage(&mut definition);
        match kernel.record_rules(0, Vec::new(), vec![definition]) {
            Err(SubmitError::Admission(error)) => assert_eq!(error.cause, cause, "case {i}"),
            other => panic!("case {i}: {other:?}"),
        }
        assert_eq!(kernel.fact_log(), &log, "case {i}");
    }
    // The undamaged rule is admitted, and the codes are those of the specification.
    add_rule(&mut kernel_with(Vec::new()), 0, report("price", 2, "wait"));
    let codes = [
        SeriesForbidden,
        SeriesNotConsumed,
        SeriesParameter,
        DuplicateName,
    ]
    .map(AdmissionCause::code);
    assert_eq!(
        codes,
        [
            "serie_interdite",
            "serie_type_non_lu",
            "serie_parametre",
            "nom_en_double"
        ]
    );
}

// ---------------------------------------------------------------------------------------------
// A past the retention may have destroyed
// ---------------------------------------------------------------------------------------------

/// Ticks an ordinary fact is kept in the tests of the destroyed past.
const KEPT: i64 = 10;

/// A world with the types and these retention definitions, without rules, and one sale at each
/// tick before `ticks`.
fn old_world(retention: Vec<FactPayload>, ticks: u64) -> Kernel {
    let mut kernel = kernel_with(Vec::new());
    for fact in retention {
        kernel.record_world_fact(0, fact).expect("accepted");
    }
    for tick in 0..ticks {
        sale(&mut kernel, tick, (1, 1), 1, 1);
    }
    kernel
}

/// A new version of a rule, recorded at `tick` and in force from `entry`.
fn version(key: &'static str, number: u64, entry: u64, window: i64) -> Report {
    let mut spec = report(key, window, "wait");
    spec.version = number;
    spec.entry_tick = entry;
    spec
}

/// Whether the rule is admitted at `tick`; a refusal names the destroyed past and leaves the log.
fn admitted(kernel: &mut Kernel, tick: u64, spec: Report) -> bool {
    let log = kernel.fact_log().clone();
    match kernel.record_rules(tick, Vec::new(), vec![rule(spec)]) {
        Ok(_) => true,
        Err(SubmitError::Admission(error)) => {
            assert_eq!(error.cause, AdmissionCause::SeriesPastDestroyed);
            assert_eq!(error.cause.code(), "serie_passe_detruit");
            assert_eq!(error.names, ["sales", spec.key]);
            assert_eq!(kernel.fact_log(), &log);
            false
        }
        Err(other) => panic!("{other:?}"),
    }
}

#[test]
fn se_t13_a_window_that_reaches_destroyed_facts_is_refused() {
    // SE-T13: a window of two periods asks for tick 10 at ticks 20 and 21.
    for incomplete in ["wait", "partial"] {
        for (tick, expected) in [(20, true), (21, false)] {
            let mut spec = version("late", 1, tick, 2);
            spec.incomplete = incomplete;
            let mut kernel = old_world(keeping(KEPT), tick);
            assert_eq!(
                admitted(&mut kernel, tick, spec),
                expected,
                "{incomplete} {tick}"
            );
        }
    }
    // One period more reaches tick 5 at tick 20.
    let mut kernel = old_world(keeping(KEPT), 20);
    assert!(!admitted(&mut kernel, 20, version("late", 1, 20, 3)));
}

#[test]
fn se_t13_a_rule_that_asks_for_nothing_destroyed_is_admitted() {
    // SE-T13: no retention, no fact of the type, or a sort kept for good.
    let kept_sales = FactPayload::RetentionKindDefined {
        fact_type: SALE.into(),
        ledger_reason: None,
        reason: "test".into(),
    };
    let mut kept = keeping(KEPT);
    kept.push(kept_sales);
    for (retention, sales) in [(Vec::new(), 200), (keeping(KEPT), 0), (kept, 200)] {
        let mut kernel = old_world(retention, sales);
        kernel.advance_to(200).expect("a later tick");
        assert!(admitted(&mut kernel, 200, version("late", 1, 200, 30)));
    }
    // A version recorded early enough fills its window before it applies.
    for (entry, expected) in [(40, false), (55, true), (60, true)] {
        let mut kernel = old_world(keeping(KEPT), 40);
        let spec = version("early", 1, entry, 3);
        assert_eq!(admitted(&mut kernel, 40, spec), expected, "{entry}");
    }
}

#[test]
fn se_t13_a_series_already_held_asks_for_nothing_more() {
    // SE-T13: a series of two periods, open from the origin.
    for (kept, window, expected) in [
        (KEPT, 1, true),
        (KEPT, 2, true),
        (KEPT, 3, false),
        (30, 3, true),
        (KEPT, 4, false),
    ] {
        let mut kernel = kernel_with(Vec::new());
        for fact in keeping(kept) {
            kernel.record_world_fact(0, fact).expect("accepted");
        }
        add_rule(&mut kernel, 0, report("price", 2, "wait"));
        for tick in 0..40 {
            sale(&mut kernel, tick, (1, 1), 1, 1);
        }
        let spec = version("price", 2, 40, window);
        assert_eq!(admitted(&mut kernel, 40, spec), expected, "{kept} {window}");
    }
}

#[test]
fn se_t13_a_held_series_that_misses_destroyed_periods_serves_no_new_rule() {
    // SE-T13: a rule recorded early opens a series that misses periods 0 to 8.
    let mut kernel = old_world(keeping(KEPT), 40);
    assert!(admitted(&mut kernel, 40, version("early", 1, 60, 3)));
    // Another rule, or an earlier entry of the same rule, asks for them now.
    assert!(!admitted(&mut kernel, 40, version("other", 1, 40, 3)));
    assert!(!admitted(&mut kernel, 40, version("early", 2, 40, 3)));
    // It is admitted if it applies once the series holds its window.
    assert!(admitted(&mut kernel, 40, version("other", 1, 60, 3)));

    // A series opened while nothing was old, then read once its missing periods are.
    let mut young = old_world(keeping(KEPT), 9);
    assert!(admitted(&mut young, 9, version("price", 1, 9, 2)));
    assert!(!admitted(&mut young, 11, version("other", 1, 11, 2)));
    // A later version of the rule that declares it asks for nothing more.
    assert!(admitted(&mut young, 11, version("price", 2, 11, 2)));
}

/// Deletes what is old at a tick after `tick`, and returns what the deletion removed.
fn delete(kernel: &mut Kernel, tick: &mut u64) -> Deletion {
    *tick += 1;
    kernel.advance_to(*tick).expect("a later tick");
    let snapshot = kernel.snapshot(*tick).expect("a snapshot");
    let verified = kernel.verify_snapshot(&snapshot).expect("verified");
    *tick += 1;
    kernel.delete_old_facts(&verified).expect("deleted")
}

#[test]
fn se_t13_a_deleting_world_refuses_as_its_witness_does() {
    // SE-T13: the answer depends on what may be deleted, not on what was.
    for seed in 0..8 {
        let mut subject = old_world(keeping(KEPT), 0);
        let mut witness = subject.clone();
        let mut draws = Draws { seed, count: 0 };
        let mut tick = 0;
        for _ in 0..draws.between(1, 60) {
            tick += draws.between(0, 2) as u64;
            sale(&mut subject, tick, (1, 1), 1, 1);
            sale(&mut witness, tick, (1, 1), 1, 1);
        }
        delete(&mut subject, &mut tick);
        witness.advance_to(tick).expect("a later tick");
        let window = draws.between(1, 8);
        let spec = version("late", 1, tick, window);
        assert_eq!(
            admitted(&mut subject, tick, spec),
            admitted(&mut witness, tick, spec),
            "{seed}"
        );
    }
}

#[test]
fn sf_t14_a_deletion_tells_which_facts_no_series_keeps() {
    // SF-T14: the series opens at tick 7, so it keeps the sales from tick 10 on.
    let mut kernel = old_world(keeping(100), 7);
    add_rule(&mut kernel, 7, report("late", 2, "partial"));
    for tick in 7..60 {
        sale(&mut kernel, tick, (1, 1), 1, 1);
        ask(&mut kernel, tick, (1, 1));
    }
    // Nothing is old enough yet.
    let mut tick = 60;
    let nothing = delete(&mut kernel, &mut tick);
    assert_eq!((nothing.removed, nothing.unstored), (0, Vec::new()));
    tick = 150;
    kernel.advance_to(tick).expect("a later tick");
    let before = kernel.fact_log().clone();
    let deletion = delete(&mut kernel, &mut tick);
    let left: Vec<&str> = kernel.fact_log().iter().map(|fact| fact.id()).collect();
    let mut removed = 0;
    let mut expected: BTreeMap<&str, (usize, u64, u64)> = BTreeMap::new();
    for fact in before.iter().filter(|fact| !left.contains(&fact.id())) {
        removed += 1;
        let stored = fact.fact_type() == SALE && fact.tick() >= 10;
        if stored || fact.fact_type() == "region.checkpointed" {
            continue;
        }
        let entry = expected
            .entry(fact.fact_type())
            .or_insert((0, fact.tick(), fact.tick()));
        entry.0 += 1;
        entry.1 = entry.1.min(fact.tick());
        entry.2 = entry.2.max(fact.tick());
    }
    let expected: Vec<UnstoredFacts> = expected
        .into_iter()
        .map(|(name, (count, first_tick, last_tick))| UnstoredFacts {
            fact_type: name.into(),
            count,
            first_tick,
            last_tick,
        })
        .collect();
    assert_eq!((deletion.removed, &deletion.unstored), (removed, &expected));
    // The sales recorded before the series are among them, and no later one.
    let sales = expected.iter().find(|facts| facts.fact_type == SALE);
    assert_eq!(
        sales.map(|f| (f.count, f.first_tick, f.last_tick)),
        Some((10, 0, 9))
    );
}

#[test]
fn se_t10_a_total_too_large_is_an_error_until_its_period_leaves() {
    // SE-T10.
    let overflow = one("price", Err(EvalCause::Overflow));
    // A product, then a sum inside a period, then a sum across periods.
    let large = i64::MAX / 2 + 1;
    for sales in [
        vec![(1, i64::MAX, 2)],
        vec![(1, large, 1), (2, large, 1)],
        vec![(1, large, 1), (PERIOD, large, 1)],
    ] {
        let mut kernel = kernel_with(vec![rule(report("price", 2, "wait"))]);
        for (tick, price, quantity) in sales {
            sale(&mut kernel, tick, (1, 1), price, quantity);
        }
        sale(&mut kernel, PERIOD + 1, (1, 1), 0, 0);
        assert_eq!(ask(&mut kernel, 2 * PERIOD, (1, 1)), overflow);
        sale(&mut kernel, 2 * PERIOD, (1, 1), 5, 1);
        sale(&mut kernel, 3 * PERIOD, (1, 1), 6, 1);
        assert_eq!(
            ask(&mut kernel, 4 * PERIOD, (1, 1)),
            one("price", Ok((11, 2, 2)))
        );
    }
}

#[test]
fn se_t11_the_same_calls_give_the_same_log_and_snapshot() {
    // SE-T11.
    for seed in 0..4 {
        let run = || -> (Hash, Hash) {
            let mut kernel = kernel_with(three_reports());
            let mut draws = Draws { seed, count: 0 };
            let mut tick = 0;
            for _ in 0..100 {
                step(&mut kernel, &mut draws, &mut tick);
            }
            tick += 1;
            kernel.advance_to(tick).expect("a later tick");
            let snapshot = kernel.snapshot(tick).expect("a snapshot");
            (kernel.fact_log().head(), snapshot.state_hash())
        };
        assert_eq!(run(), run());
    }
}
