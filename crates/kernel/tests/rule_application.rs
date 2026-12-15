//! Technical guarantees of the rule application
//! (`specs/noyau/application-des-regles.md`, section 5, AR-T02 to AR-T12; AR-T01 is carried by
//! the acceptance scenarios).

use std::collections::BTreeMap;

use kernel::{
    AdmissionError, DeclaredFact, Emitter, EvalCause, EvalError, Fact, FactLog, FactPayload,
    FactTypeDefinition, FieldKind, Kernel, RuleDefinition, Rulebook, Snapshot, SubmitError,
    TypeRef, VariableBinding, WorldTime, replay, replay_from_snapshot,
};

const SOURCE: &str = "test.source.set";
const EVENT: &str = "test.event.occurred";
const FIRST: &str = "test.first.computed";
const SECOND: &str = "test.second.computed";
const THIRD: &str = "test.third.computed";

fn type_ref(name: &str) -> TypeRef {
    TypeRef {
        name: name.into(),
        version: 1,
    }
}

/// A version 1 type with integer fields; `variables` is (name, value field, key fields).
fn fact_type(
    name: &str,
    emitters: &[Emitter],
    fields: &[&str],
    variables: &[(&str, &str, &[&str])],
) -> FactTypeDefinition {
    FactTypeDefinition {
        name: name.into(),
        version: 1,
        emitters: emitters.to_vec(),
        fields: fields
            .iter()
            .map(|field| (String::from(*field), FieldKind::Integer))
            .collect(),
        optional: Default::default(),
        variables: variables
            .iter()
            .map(|(variable, value, keys)| {
                let binding = VariableBinding {
                    value: (*value).into(),
                    keys: keys.iter().map(|key| String::from(*key)).collect(),
                };
                (String::from(*variable), binding)
            })
            .collect(),
    }
}

fn types() -> Vec<FactTypeDefinition> {
    let engine = [Emitter::WorldEngine];
    vec![
        fact_type(
            SOURCE,
            &engine,
            &["k", "v"],
            &[("setting_table", "v", &["k"])],
        ),
        fact_type(
            EVENT,
            &[Emitter::WorldEngine, Emitter::IntentValidator],
            &["k", "amount"],
            &[("event_key", "k", &[]), ("event_amount", "amount", &[])],
        ),
        fact_type(FIRST, &engine, &["result"], &[]),
        fact_type(SECOND, &engine, &["result"], &[]),
        fact_type(THIRD, &engine, &["result"], &[]),
    ]
}

fn list(names: &[&str]) -> String {
    let quoted: Vec<String> = names.iter().map(|name| format!("\"{name}\"")).collect();
    format!("[{}]", quoted.join(", "))
}

/// A rule file, read by the loader. Steps are (name, expression); emissions are (type name,
/// step giving `result`, further lines).
#[allow(clippy::too_many_arguments)]
fn rule(
    key: &str,
    version: u64,
    entry_tick: u64,
    reads: &[&str],
    trigger: &str,
    consumes: &[&str],
    steps: &[(&str, &str)],
    emissions: &[(&str, &str, &str)],
) -> RuleDefinition {
    let versioned: Vec<String> = consumes.iter().map(|name| format!("{name}@1")).collect();
    let versioned: Vec<&str> = versioned.iter().map(String::as_str).collect();
    let writes: Vec<&str> = steps.iter().map(|(name, _)| *name).collect();
    let mut text = format!(
        "key = \"{key}\"\nversion = {version}\nentry_tick = {entry_tick}\ntype = \"consequence\"\n\
         reads = {}\nwrites = {}\nconsumes = {}\ntrigger = \"{trigger}@1\"\n\
         [source]\nkey = \"test\"\nstatus = \"DÉCISION DE CONCEPTION\"\n",
        list(reads),
        list(&writes),
        list(&versioned),
    );
    for (name, expression) in steps {
        text.push_str(&format!(
            "[[steps]]\nname = \"{name}\"\nexpr = \"{expression}\"\n"
        ));
    }
    for (fact, result, more) in emissions {
        text.push_str(&format!(
            "[[emissions]]\nfact = \"{fact}@1\"\nfields = {{ result = \"{result}\" }}\n{more}\n"
        ));
    }
    rule_loader::load(&text).unwrap_or_else(|error| panic!("{error:?}\n{text}"))
}

/// Multiplies the amount of an event by the setting recorded for its key.
fn alpha(version: u64, entry_tick: u64, expression: &str) -> RuleDefinition {
    rule(
        "alpha",
        version,
        entry_tick,
        &["event_key", "event_amount", "setting_table"],
        EVENT,
        &[EVENT, SOURCE],
        &[("alpha_result", expression)],
        &[(FIRST, "alpha_result", "")],
    )
}

const PRODUCT: &str = "event_amount * lookup(setting_table, event_key)";

/// A second rule on the same trigger.
fn gamma() -> RuleDefinition {
    rule(
        "gamma",
        1,
        0,
        &["event_amount"],
        EVENT,
        &[EVENT],
        &[("gamma_result", "event_amount + event_amount")],
        &[(SECOND, "gamma_result", "")],
    )
}

/// A rule triggered by the fact of `alpha`, reading what it carries.
fn delta() -> RuleDefinition {
    rule(
        "delta",
        1,
        0,
        &["alpha_result"],
        FIRST,
        &[FIRST],
        &[("delta_result", "alpha_result + alpha_result")],
        &[(THIRD, "delta_result", "")],
    )
}

fn kernel_with(rules: Vec<RuleDefinition>) -> Kernel {
    let mut kernel = Kernel::new("r1");
    kernel
        .record_rules(0, types(), rules)
        .expect("admitted batch");
    kernel
}

fn fields(pairs: &[(&str, i64)]) -> BTreeMap<String, i64> {
    pairs
        .iter()
        .map(|(name, value)| (String::from(*name), *value))
        .collect()
}

/// Injects a source fact and returns the errors of the rules.
fn inject(kernel: &mut Kernel, tick: u64, name: &str, values: &[(&str, i64)]) -> Vec<EvalError> {
    kernel
        .inject_source_fact(tick, Emitter::WorldEngine, type_ref(name), fields(values))
        .expect("accepted source fact")
        .errors
}

fn setting(kernel: &mut Kernel, tick: u64, key: i64, value: i64) {
    assert!(inject(kernel, tick, SOURCE, &[("k", key), ("v", value)]).is_empty());
}

fn event(kernel: &mut Kernel, tick: u64, key: i64, amount: i64) -> Vec<EvalError> {
    inject(kernel, tick, EVENT, &[("k", key), ("amount", amount)])
}

/// The facts the rules produced, in log order.
fn produced(kernel: &Kernel) -> Vec<&Fact> {
    kernel
        .fact_log()
        .iter()
        .filter(|fact| fact.produced_by_rule().is_some())
        .collect()
}

fn result_of(fact: &Fact) -> i64 {
    match fact.payload() {
        FactPayload::Declared(DeclaredFact { fields, .. }) => fields["result"],
        other => panic!("not a declared fact: {other:?}"),
    }
}

/// (tick, type, version of the rule, result) of each produced fact.
fn summary(kernel: &Kernel) -> Vec<(u64, String, u64, i64)> {
    produced(kernel)
        .into_iter()
        .map(|fact| {
            let (_, version) = fact.produced_by_rule().expect("produced by a rule");
            (
                fact.tick(),
                fact.fact_type().into(),
                version,
                result_of(fact),
            )
        })
        .collect()
}

fn bytes(kernel: &Kernel) -> Vec<Vec<u8>> {
    kernel
        .fact_log()
        .iter()
        .map(|fact| fact.canonical_bytes().expect("canonical fact"))
        .collect()
}

fn rulebook(log: &FactLog) -> Rulebook {
    replay(Rulebook::default(), log).expect("replayable log")
}

#[test]
fn rule_emissions_may_omit_optional_fields_but_must_supply_required_fields() {
    let mut definitions = types();
    let first = definitions.iter_mut().find(|t| t.name == FIRST).unwrap();
    first.fields.insert("issuer".into(), FieldKind::Integer);
    first.optional.insert("issuer".into());
    let mut kernel = Kernel::new("r1");
    kernel
        .record_rules(0, definitions.clone(), vec![alpha(1, 0, PRODUCT)])
        .unwrap();
    setting(&mut kernel, 1, 7, 3);
    assert!(event(&mut kernel, 2, 7, 5).is_empty());
    assert_eq!(summary(&kernel).len(), 1);
    let mut incomplete = alpha(1, 0, PRODUCT);
    incomplete.emissions[0].fields.remove("result");
    let mut invalid = Kernel::new("r1");
    assert!(
        invalid
            .record_rules(0, definitions.clone(), vec![incomplete])
            .is_err()
    );
    let mut unknown = alpha(1, 0, PRODUCT);
    let expression = unknown.emissions[0].fields["result"].clone();
    unknown.emissions[0]
        .fields
        .insert("undeclared".into(), expression);
    assert!(invalid.record_rules(0, definitions, vec![unknown]).is_err());
}

#[test]
fn ar_t02_the_same_sequence_gives_the_same_fact_log() {
    let run = || {
        let mut kernel = kernel_with(vec![alpha(1, 0, PRODUCT), gamma(), delta()]);
        setting(&mut kernel, 1, 7, 3);
        assert!(event(&mut kernel, 2, 7, 5).is_empty());
        kernel
    };
    let (one, two) = (run(), run());
    assert_eq!(bytes(&one), bytes(&two));
    assert_eq!(produced(&one).len(), 3);
}

#[test]
fn ar_i2_a_produced_fact_names_the_rule_its_version_and_its_cause() {
    let mut kernel = kernel_with(vec![alpha(1, 0, PRODUCT)]);
    setting(&mut kernel, 1, 7, 3);
    let injection = kernel
        .inject_source_fact(
            2,
            Emitter::IntentValidator,
            type_ref(EVENT),
            fields(&[("k", 7), ("amount", 5)]),
        )
        .expect("accepted");
    let facts = produced(&kernel);
    assert_eq!(facts.len(), 1);
    assert_eq!(facts[0].produced_by_rule(), Some(("alpha", 1)));
    assert_eq!(facts[0].causation(), Some(injection.fact_id.as_str()));
    assert_eq!(facts[0].executor(), None);
    assert_eq!(facts[0].tick(), 2);
    assert_eq!(result_of(facts[0]), 15);
    let canonical = String::from_utf8(facts[0].canonical_bytes().unwrap()).unwrap();
    assert!(canonical.contains(r#""produced_by":{"key":"alpha","kind":"rule","version":1}"#));
}

/// AR-T03
#[test]
fn ar_t03_each_tick_applies_the_version_in_force() {
    let mut kernel = kernel_with(vec![
        alpha(1, 0, PRODUCT),
        alpha(2, 100, "event_amount + lookup(setting_table, event_key)"),
    ]);
    setting(&mut kernel, 1, 7, 3);
    event(&mut kernel, 50, 7, 5);
    event(&mut kernel, 100, 7, 5);
    event(&mut kernel, 150, 7, 5);
    assert_eq!(
        summary(&kernel),
        [
            (50, FIRST.into(), 1, 15),
            (100, FIRST.into(), 2, 8),
            (150, FIRST.into(), 2, 8)
        ]
    );
}

#[test]
fn ar_t03_before_its_entry_tick_a_rule_does_nothing() {
    let mut kernel = kernel_with(vec![alpha(1, 100, PRODUCT)]);
    setting(&mut kernel, 1, 7, 3);
    assert!(event(&mut kernel, 50, 7, 5).is_empty());
    assert!(produced(&kernel).is_empty());
}

#[test]
fn ar_6_a_definition_recorded_after_a_fact_does_not_apply_to_it() {
    let mut kernel = Kernel::new("r1");
    kernel.record_rules(0, types(), Vec::new()).expect("types");
    setting(&mut kernel, 0, 7, 3);
    event(&mut kernel, 0, 7, 5);
    kernel
        .record_rules(0, Vec::new(), vec![alpha(1, 0, PRODUCT)])
        .expect("rule");
    assert!(produced(&kernel).is_empty());
}

/// AR-I3: no other way to record the fact of a rule.
#[test]
fn ar_t04_a_fact_of_a_declared_type_is_not_a_world_fact_to_record() {
    let mut kernel = kernel_with(vec![alpha(1, 0, PRODUCT)]);
    let before = kernel.fact_log().clone();
    let forged = FactPayload::Declared(DeclaredFact {
        fact: type_ref(FIRST),
        fields: fields(&[("result", 1)]),
    });
    assert_eq!(
        kernel.record_world_fact(1, forged).map(|_| ()),
        Err(SubmitError::EmitterNotAllowed)
    );
    assert_eq!(kernel.fact_log(), &before);
}

/// AR-T04
#[test]
fn ar_t04_a_rule_produces_only_the_types_its_version_emits() {
    // The two versions of `alpha` emit different types.
    let later = rule(
        "alpha",
        2,
        100,
        &["event_amount"],
        EVENT,
        &[EVENT],
        &[("alpha_result", "event_amount + event_amount")],
        &[(SECOND, "alpha_result", "")],
    );
    let mut kernel = kernel_with(vec![alpha(1, 0, PRODUCT), later, delta()]);
    setting(&mut kernel, 1, 7, 3);
    event(&mut kernel, 50, 7, 5);
    event(&mut kernel, 150, 7, 5);
    let facts = produced(&kernel);
    assert_eq!(facts.len(), 3);
    for fact in facts {
        let (key, version) = fact.produced_by_rule().expect("produced by a rule");
        let rule = kernel
            .fact_log()
            .iter()
            .find_map(|recorded| match recorded.payload() {
                FactPayload::RuleDefined(rule) if rule.key == key && rule.version == version => {
                    Some(rule)
                }
                _ => None,
            })
            .expect("recorded rule version");
        let FactPayload::Declared(declared) = fact.payload() else {
            panic!("not a declared fact: {fact:?}");
        };
        assert!(
            rule.emissions
                .iter()
                .any(|emission| emission.fact == declared.fact),
            "{key} version {version} does not emit {:?}",
            declared.fact
        );
    }
}

/// AR-T05
#[test]
fn ar_t05_a_failing_rule_records_nothing_and_the_others_apply() {
    // Its second emission needs 0 or 1 and gets the amount.
    let beta = rule(
        "beta",
        1,
        0,
        &["event_amount"],
        EVENT,
        &[EVENT],
        &[("beta_result", "event_amount + event_amount")],
        &[
            (THIRD, "beta_result", ""),
            (THIRD, "beta_result", "when = \"event_amount\""),
        ],
    );
    let mut kernel = kernel_with(vec![beta, gamma()]);
    let errors = event(&mut kernel, 1, 7, 5);
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].rule, "beta");
    assert_eq!(errors[0].cause, EvalCause::NonBooleanCondition);
    assert_eq!(summary(&kernel), [(1, SECOND.into(), 1, 10)]);
}

#[test]
fn ar_6_an_overflow_is_an_error_and_changes_no_state() {
    let mut kernel = kernel_with(vec![alpha(1, 0, PRODUCT)]);
    setting(&mut kernel, 1, 7, i64::MAX);
    let before = rulebook(kernel.fact_log());
    let errors = event(&mut kernel, 2, 7, 2);
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].cause, EvalCause::Overflow);
    assert!(produced(&kernel).is_empty());
    assert_eq!(rulebook(kernel.fact_log()), before);
}

/// AR-T06
#[test]
fn ar_t06_without_a_recorded_value_the_key_is_missing() {
    let mut kernel = kernel_with(vec![alpha(1, 0, PRODUCT)]);
    setting(&mut kernel, 1, 8, 3);
    let errors = event(&mut kernel, 2, 7, 5);
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].cause, EvalCause::MissingKey);
    assert!(produced(&kernel).is_empty());
}

/// AR-T07
#[test]
fn ar_t07_only_the_facts_recorded_before_the_trigger_count() {
    let mut kernel = kernel_with(vec![alpha(1, 0, PRODUCT)]);
    setting(&mut kernel, 1, 7, 3);
    setting(&mut kernel, 1, 7, 4);
    event(&mut kernel, 2, 7, 5);
    setting(&mut kernel, 2, 7, 100);
    // The last value recorded before the event wins; the later one changes nothing.
    assert_eq!(summary(&kernel), [(2, FIRST.into(), 1, 20)]);
}

#[test]
fn ar_t07_a_trigger_does_not_count_for_its_own_table() {
    const ECHO: &str = "test.echo.set";
    let echo = fact_type(
        ECHO,
        &[Emitter::WorldEngine],
        &["k", "v"],
        &[("echo_table", "v", &["k"]), ("echo_key", "k", &[])],
    );
    let previous = rule(
        "previous",
        1,
        0,
        &["echo_key", "echo_table"],
        ECHO,
        &[ECHO],
        &[("previous_result", "lookup(echo_table, echo_key)")],
        &[(FIRST, "previous_result", "")],
    );
    let mut kernel = kernel_with(Vec::new());
    kernel
        .record_rules(0, vec![echo], vec![previous])
        .expect("admitted batch");
    let first = inject(&mut kernel, 1, ECHO, &[("k", 7), ("v", 3)]);
    assert_eq!(first.len(), 1);
    assert!(inject(&mut kernel, 2, ECHO, &[("k", 7), ("v", 4)]).is_empty());
    assert_eq!(summary(&kernel), [(2, FIRST.into(), 1, 3)]);
}

/// AR-T08
#[test]
fn ar_t08_replay_from_a_snapshot_gives_the_state_of_a_full_replay() {
    let mut kernel = kernel_with(vec![alpha(1, 0, PRODUCT), alpha(2, 100, PRODUCT)]);
    for (tick, key, value) in [(1, 7, 3), (120, 8, 4), (170, 7, 5)] {
        setting(&mut kernel, tick, key, value);
        event(&mut kernel, tick + 10, 7, 5);
    }
    let recorded = kernel.fact_log().facts();
    let cut = recorded.iter().filter(|fact| fact.tick() <= 150).count();
    let mut log = FactLog::new("r1");
    let append = |log: &mut FactLog, fact: &Fact| {
        log.append(fact.tick(), fact.executor(), fact.payload().clone())
            .expect("same order");
    };
    for fact in &recorded[..cut] {
        append(&mut log, fact);
    }
    let state = rulebook(&log);
    let snapshot =
        Snapshot::take(&mut log, 150, WorldTime(150_000), &state).expect("snapshot at tick 150");
    for fact in &recorded[cut..] {
        append(&mut log, fact);
    }
    let full = rulebook(&log);
    let resumed = replay_from_snapshot(&snapshot, &log).expect("from the snapshot");
    assert_eq!(full, resumed);
    assert_ne!(full, state);
    // Replay runs no rule: both states react alike to the same trigger.
    let trigger = log
        .iter()
        .rfind(|fact| fact.fact_type() == EVENT)
        .expect("an event");
    assert_eq!(full.react(trigger), resumed.react(trigger));
    assert_eq!(full.react(trigger).len(), 1);
}

/// The refusal code of a batch recorded on top of `recorded`, which leaves the log unchanged.
fn refusal(
    recorded: Vec<RuleDefinition>,
    new_types: Vec<FactTypeDefinition>,
    new_rules: Vec<RuleDefinition>,
) -> AdmissionError {
    let mut kernel = kernel_with(recorded);
    let before = kernel.fact_log().clone();
    let error = match kernel.record_rules(1, new_types, new_rules) {
        Err(SubmitError::Admission(error)) => error,
        other => panic!("not refused: {other:?}"),
    };
    assert_eq!(kernel.fact_log(), &before);
    error
}

fn code(rules: Vec<RuleDefinition>, new_types: Vec<FactTypeDefinition>) -> &'static str {
    refusal(Vec::new(), new_types, rules).cause.code()
}

/// A rule on events that emits `emitted` from one step.
fn simple(key: &str, emitted: &str, step: &str) -> RuleDefinition {
    rule(
        key,
        1,
        0,
        &["event_amount"],
        EVENT,
        &[EVENT],
        &[(step, "event_amount + event_amount")],
        &[(emitted, step, "")],
    )
}

/// AR-T09, one test or more for each refusal code.
#[test]
fn ar_t09_a_rule_naming_a_type_that_is_not_integers_is_refused() {
    let mut other = fact_type(
        "test.other.computed",
        &[Emitter::WorldEngine],
        &["result"],
        &[],
    );
    other.fields.insert("result".into(), FieldKind::Other);
    let rules = vec![simple("beta", "test.other.computed", "beta_result")];
    assert_eq!(code(rules, vec![other]), "type_non_traitable");
}

#[test]
fn ar_t09_a_type_with_a_shape_of_the_kernel_is_refused() {
    let taken = fact_type("rule.defined", &[Emitter::WorldEngine], &["result"], &[]);
    assert_eq!(code(Vec::new(), vec![taken]), "type_non_traitable");
}

#[test]
fn ar_t09_a_rule_naming_a_type_with_a_shape_of_the_kernel_is_refused() {
    let rules = vec![simple("beta", "rule.defined", "beta_result")];
    assert_eq!(code(rules, Vec::new()), "type_non_traitable");
}

#[test]
fn ar_t09_an_emission_with_other_fields_is_refused() {
    let wide = fact_type(
        "test.wide.computed",
        &[Emitter::WorldEngine],
        &["result", "extra"],
        &[],
    );
    let rules = vec![simple("beta", "test.wide.computed", "beta_result")];
    assert_eq!(code(rules, vec![wide]), "champs_non_conformes");
}

#[test]
fn ar_t09_an_emitted_type_closed_to_the_world_engine_is_refused() {
    let closed = fact_type(
        "test.closed.computed",
        &[Emitter::IntentValidator],
        &["result"],
        &[],
    );
    let rules = vec![simple("beta", "test.closed.computed", "beta_result")];
    assert_eq!(code(rules, vec![closed]), "emetteur_non_moteur");
}

#[test]
fn ar_t09_an_emitted_type_that_brings_a_variable_is_refused() {
    let bringing = fact_type(
        "test.bringing.computed",
        &[Emitter::WorldEngine],
        &["result"],
        &[("brought", "result", &[])],
    );
    let rules = vec![simple("beta", "test.bringing.computed", "beta_result")];
    assert_eq!(
        code(rules, vec![bringing]),
        "variable_apportee_par_une_regle"
    );
}

#[test]
fn ar_t09_a_read_the_trigger_cannot_resolve_is_refused() {
    let beta = rule(
        "beta",
        1,
        0,
        &["event_amount"],
        FIRST,
        &[FIRST, EVENT],
        &[("beta_result", "event_amount + event_amount")],
        &[(THIRD, "beta_result", "")],
    );
    let error = refusal(Vec::new(), Vec::new(), vec![beta]);
    assert_eq!(error.cause.code(), "lecture_non_resoluble");
    assert_eq!(error.names, ["event_amount", "beta"]);
}

#[test]
fn ar_t09_a_table_read_as_a_value_is_refused() {
    let beta = rule(
        "beta",
        1,
        0,
        &["setting_table"],
        EVENT,
        &[EVENT, SOURCE],
        &[("beta_result", "setting_table + setting_table")],
        &[(THIRD, "beta_result", "")],
    );
    let error = refusal(Vec::new(), Vec::new(), vec![beta]);
    assert_eq!(error.cause.code(), "nature_incompatible");
    assert_eq!(error.names, ["setting_table", "beta"]);
}

#[test]
fn ar_t09_a_table_looked_up_with_another_number_of_keys_is_refused() {
    let beta = rule(
        "beta",
        1,
        0,
        &["event_key", "setting_table"],
        EVENT,
        &[EVENT, SOURCE],
        &[("beta_result", "lookup(setting_table, event_key, event_key)")],
        &[(THIRD, "beta_result", "")],
    );
    assert_eq!(code(vec![beta], Vec::new()), "nature_incompatible");
}

#[test]
fn ar_t09_a_cycle_of_triggers_is_refused() {
    let back = rule(
        "back",
        1,
        0,
        &["gamma_result"],
        SECOND,
        &[SECOND],
        &[("back_result", "gamma_result + gamma_result")],
        &[(FIRST, "back_result", "")],
    );
    let forth = rule(
        "forth",
        1,
        0,
        &["back_result"],
        FIRST,
        &[FIRST],
        &[("gamma_result", "back_result + back_result")],
        &[(SECOND, "gamma_result", "")],
    );
    assert_eq!(
        code(vec![back, forth], Vec::new()),
        "cycle_de_declenchement"
    );
}

#[test]
fn ar_t09_a_variable_without_owner_is_refused() {
    let reader = rule(
        "beta",
        1,
        0,
        &["event_amount", "orphan"],
        EVENT,
        &[EVENT],
        &[("beta_result", "event_amount + orphan")],
        &[(SECOND, "beta_result", "")],
    );
    let error = refusal(Vec::new(), Vec::new(), vec![reader]);
    assert_eq!(error.cause.code(), "proprietaire_de_variable");
    assert_eq!(error.names, ["orphan"]);
}

/// A rule triggered by `trigger` that reads the variable `shared`.
fn reader_of_shared(trigger: &str) -> RuleDefinition {
    rule(
        "reader",
        1,
        0,
        &["shared"],
        trigger,
        &[trigger],
        &[("reader_result", "shared + shared")],
        &[(THIRD, "reader_result", "")],
    )
}

#[test]
fn ar_t09_a_transmitted_read_from_a_type_another_rule_emits_is_refused() {
    let mut owner = rule(
        "owner",
        1,
        0,
        &["event_amount"],
        EVENT,
        &[EVENT],
        &[("shared", "event_amount + event_amount")],
        &[(FIRST, "shared", ""), (SECOND, "shared", "")],
    );
    // The relay emits the reader's trigger without owning what it carries.
    let mut relay = rule(
        "relay",
        1,
        0,
        &["shared"],
        SECOND,
        &[SECOND],
        &[("relay_result", "shared + shared")],
        &[(FIRST, "relay_result", "")],
    );
    relay.emissions[0]
        .fields
        .insert("result".into(), "shared".into());
    owner.emissions.truncate(2);
    let rules = vec![owner, relay, reader_of_shared(FIRST)];
    let error = refusal(Vec::new(), Vec::new(), rules);
    assert_eq!(error.cause.code(), "lecture_non_resoluble");
    assert_eq!(error.names, ["shared", "reader"]);
}

#[test]
fn ar_t09_a_transmitted_read_carried_in_two_fields_is_refused() {
    const PAIR: &str = "test.pair.computed";
    let pair = fact_type(PAIR, &[Emitter::WorldEngine], &["left", "right"], &[]);
    let mut owner = rule(
        "owner",
        1,
        0,
        &["event_amount"],
        EVENT,
        &[EVENT],
        &[
            ("shared", "event_amount + event_amount"),
            ("other", "event_amount - event_amount"),
        ],
        &[(PAIR, "shared", ""), (PAIR, "other", "")],
    );
    for (emission, (left, right)) in owner
        .emissions
        .iter_mut()
        .zip([("shared", "other"), ("other", "shared")])
    {
        emission.fields = [("left", left), ("right", right)]
            .map(|(field, value)| (String::from(field), String::from(value)))
            .into();
    }
    let rules = vec![owner, reader_of_shared(PAIR)];
    let error = refusal(Vec::new(), vec![pair], rules);
    assert_eq!(error.cause.code(), "lecture_non_resoluble");
    assert_eq!(error.names, ["shared", "reader"]);
}

#[test]
fn ar_t09_two_writers_of_a_variable_are_refused() {
    let rules = vec![
        simple("beta", SECOND, "shared"),
        simple("zeta", THIRD, "shared"),
    ];
    let error = refusal(Vec::new(), Vec::new(), rules);
    assert_eq!(error.cause.code(), "proprietaire_de_variable");
    assert_eq!(error.names, ["shared", "beta", "zeta"]);
}

#[test]
fn ar_t09_a_type_without_emitter_is_refused() {
    let silent = fact_type("test.silent.computed", &[], &["result"], &[]);
    assert_eq!(code(Vec::new(), vec![silent]), "type_sans_emetteur");
}

#[test]
fn ar_t09_a_rule_version_or_entry_tick_already_recorded_is_refused() {
    for again in [alpha(1, 100, PRODUCT), alpha(2, 0, PRODUCT)] {
        let error = refusal(vec![alpha(1, 0, PRODUCT)], Vec::new(), vec![again]);
        assert_eq!(error.cause.code(), "version_de_regle");
        assert_eq!(error.names, ["alpha"]);
    }
}

#[test]
fn ar_t09_a_type_version_already_recorded_or_unknown_is_refused() {
    let again = types().remove(0);
    assert_eq!(code(Vec::new(), vec![again]), "version_de_type");
    let rules = vec![simple("beta", "test.unknown.computed", "beta_result")];
    let error = refusal(Vec::new(), Vec::new(), rules);
    assert_eq!(error.cause.code(), "version_de_type");
    assert_eq!(error.names, ["beta", "test.unknown.computed"]);
}

#[test]
fn ar_t09_one_refusal_records_nothing_of_the_batch() {
    let rules = vec![
        gamma(),
        simple("beta", "test.unknown.computed", "beta_result"),
    ];
    assert_eq!(code(rules, Vec::new()), "version_de_type");
}

#[test]
fn ar_3_2_a_batch_records_its_types_before_its_rules() {
    let kernel = kernel_with(vec![alpha(1, 0, PRODUCT), gamma()]);
    let kinds: Vec<bool> = kernel
        .fact_log()
        .iter()
        .map(|fact| matches!(fact.payload(), FactPayload::RuleDefined(_)))
        .collect();
    let types = types().len();
    assert_eq!(kinds.len(), types + 2);
    assert!(kinds[..types].iter().all(|is_rule| !is_rule));
    assert!(kinds[types..].iter().all(|is_rule| *is_rule));
}

/// AR-T10
#[test]
fn ar_t10_rules_apply_in_key_order_whatever_the_order_of_the_batch() {
    let run = |rules| {
        let mut kernel = kernel_with(rules);
        setting(&mut kernel, 1, 7, 3);
        event(&mut kernel, 2, 7, 5);
        summary(&kernel)
    };
    let expected = [(2, FIRST.into(), 1, 15), (2, SECOND.into(), 1, 10)];
    assert_eq!(run(vec![alpha(1, 0, PRODUCT), gamma()]), expected);
    assert_eq!(run(vec![gamma(), alpha(1, 0, PRODUCT)]), expected);
}

/// AR-T11
#[test]
fn ar_t11_chained_rules_apply_breadth_first_in_the_same_tick() {
    let mut kernel = kernel_with(vec![delta(), gamma(), alpha(1, 0, PRODUCT)]);
    setting(&mut kernel, 1, 7, 3);
    assert!(event(&mut kernel, 2, 7, 5).is_empty());
    assert_eq!(
        summary(&kernel),
        [
            (2, FIRST.into(), 1, 15),
            (2, SECOND.into(), 1, 10),
            (2, THIRD.into(), 1, 30)
        ]
    );
    let facts = produced(&kernel);
    assert_eq!(facts[2].causation(), Some(facts[0].id()));
}

#[test]
fn ar_t11_two_chains_record_each_level_before_the_next() {
    const FOURTH: &str = "test.fourth.computed";
    let fourth = fact_type(FOURTH, &[Emitter::WorldEngine], &["result"], &[]);
    let epsilon = rule(
        "epsilon",
        1,
        0,
        &["gamma_result"],
        SECOND,
        &[SECOND],
        &[("epsilon_result", "gamma_result + gamma_result")],
        &[(FOURTH, "epsilon_result", "")],
    );
    let mut kernel = kernel_with(vec![alpha(1, 0, PRODUCT), gamma(), delta()]);
    kernel
        .record_rules(0, vec![fourth], vec![epsilon])
        .expect("admitted batch");
    setting(&mut kernel, 1, 7, 3);
    assert!(event(&mut kernel, 2, 7, 5).is_empty());
    assert_eq!(
        summary(&kernel),
        [
            (2, FIRST.into(), 1, 15),
            (2, SECOND.into(), 1, 10),
            (2, THIRD.into(), 1, 30),
            (2, FOURTH.into(), 1, 20)
        ]
    );
}

#[test]
fn ar_t12_a_source_fact_must_match_its_definition() {
    let mut kernel = kernel_with(vec![gamma()]);
    let before = kernel.fact_log().clone();
    let full: &[(&str, i64)] = &[("k", 7), ("amount", 5)];
    let cases = [
        (
            Emitter::WorldEngine,
            type_ref(EVENT),
            fields(&[("k", 7)]),
            SubmitError::FieldsMismatch,
        ),
        (
            Emitter::WorldEngine,
            type_ref(EVENT),
            fields(&[("k", 7), ("amount", 5), ("more", 1)]),
            SubmitError::FieldsMismatch,
        ),
        (
            Emitter::Bubble,
            type_ref(EVENT),
            fields(full),
            SubmitError::EmitterNotAllowed,
        ),
        (
            Emitter::WorldEngine,
            TypeRef {
                name: EVENT.into(),
                version: 2,
            },
            fields(full),
            SubmitError::UndefinedFactType,
        ),
    ];
    for (emitter, fact, values, expected) in cases {
        let error = kernel
            .inject_source_fact(1, emitter, fact, values)
            .expect_err("refused");
        assert_eq!(error, expected);
    }
    assert_eq!(kernel.fact_log(), &before);
}
