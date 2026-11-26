//! Steps of the rule definition scenarios (`definition_des_regles.feature`) and of the first
//! rules (`droits_de_douane.feature`, `licences.feature`). The rules of the second group are the
//! files of `regles/`, read by the loader, with the fact types of `schemas/facts/`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use cucumber::{given, then, when};
use kernel::{
    AdmissionError, AdmissionNotice, Emitter, Fact, FactLog, FactPayload, FactTypeDefinition,
    FieldKind, Kernel, RuleDefinition, Rulebook, Snapshot, SubmitError, TypeRef, VariableBinding,
    WorldTime, replay, replay_from_snapshot,
};
use rule_loader::LoadError;

use crate::{KernelWorld, assert_conforms_to_schema};

/// State of the rule scenarios.
#[derive(Debug, Default)]
pub struct Rules {
    /// Rules and fact types described by the scenario, recorded when the engine loads them.
    drafts: Vec<DraftRule>,
    types: Vec<FactTypeDefinition>,
    loading: Option<Loading>,
    /// The state after a full replay and after a replay from a snapshot.
    replays: Option<(Rulebook, Rulebook)>,
    /// Test-side mapping from the names used in the scenarios to codes.
    codes: BTreeMap<String, i64>,
    tick: u64,
    /// Origin and mass of the flow a scenario describes before it crosses the border.
    flow: Option<(String, i64)>,
    /// Origin and rate of the tariffs to decree for the product of the first flow.
    tariffs: Vec<(String, i64)>,
    tariffs_decreed: bool,
    /// Results of the flows, by tariff year or by origin.
    results: BTreeMap<String, FlowResult>,
    last_result: Option<FlowResult>,
    /// Identifier of the last licence request.
    request: Option<String>,
}

impl Rules {
    pub fn loading(&self) -> Option<&Loading> {
        self.loading.as_ref()
    }

    fn code(&mut self, name: &str) -> i64 {
        let next = i64::try_from(self.codes.len()).expect("few names") + 1;
        *self.codes.entry(name.into()).or_insert(next)
    }
}

/// What the engine did with the rules of the scenario.
#[derive(Debug)]
pub enum Loading {
    Accepted(Vec<AdmissionNotice>),
    Unreadable(LoadError),
    Refused(AdmissionError),
}

#[derive(Debug, Clone, Copy)]
struct FlowResult {
    duty_due: i64,
    declared_mass: i64,
    evaded_mass: i64,
}

// ---------------------------------------------------------------------------------------------
// Rules described by a scenario
// ---------------------------------------------------------------------------------------------

const EVENT: &str = "test.event.occurred";
const MEASURE: &str = "test.wear.measured";

#[derive(Debug)]
struct DraftRule {
    key: String,
    version: u64,
    entry_tick: u64,
    rule_type: &'static str,
    /// Variable read; the amount of the test event when the scenario names none.
    read: Option<String>,
    /// Name of the single step.
    written: String,
    expression: Option<&'static str>,
    /// Lines of a parameter block.
    parameter: Option<String>,
    source_status: &'static str,
    /// Fact type version the rule declares, when the scenario names one.
    consumed: Option<(String, u32)>,
}

impl DraftRule {
    fn new(key: &str) -> Self {
        DraftRule {
            key: key.into(),
            version: 1,
            entry_tick: 0,
            rule_type: "consequence",
            read: None,
            written: format!("{key}_result"),
            expression: None,
            parameter: None,
            source_status: "DÉCISION DE CONCEPTION",
            consumed: None,
        }
    }

    fn writer(key: &str, variable: &str) -> Self {
        DraftRule {
            written: variable.into(),
            ..DraftRule::new(key)
        }
    }

    fn reader(key: &str, variable: &str) -> Self {
        DraftRule {
            read: Some(variable.into()),
            ..DraftRule::new(key)
        }
    }

    fn output(&self) -> String {
        format!("test.{}.computed", self.key)
    }
}

fn test_type(
    name: &str,
    version: u32,
    emitters: &[Emitter],
    field: &str,
    variable: Option<&str>,
) -> FactTypeDefinition {
    FactTypeDefinition {
        name: name.into(),
        version,
        emitters: emitters.to_vec(),
        fields: BTreeMap::from([(field.into(), FieldKind::Integer)]),
        variables: variable
            .map(|variable| {
                let binding = VariableBinding {
                    value: field.into(),
                    keys: Vec::new(),
                };
                (String::from(variable), binding)
            })
            .into_iter()
            .collect(),
    }
}

/// The type that triggers a draft rule: the one it declares, else the one bringing what it reads,
/// else the one its writer emits, else the test event.
fn trigger_of(draft: &DraftRule, rules: &Rules) -> (String, u32) {
    if let Some(consumed) = &draft.consumed {
        return consumed.clone();
    }
    let Some(variable) = &draft.read else {
        return (EVENT.into(), 1);
    };
    if let Some(definition) = rules
        .types
        .iter()
        .find(|definition| definition.variables.contains_key(variable))
    {
        return (definition.name.clone(), definition.version);
    }
    match rules.drafts.iter().find(|other| &other.written == variable) {
        Some(writer) => (writer.output(), 1),
        None => (EVENT.into(), 1),
    }
}

fn rule_text(draft: &DraftRule, rules: &Rules) -> String {
    let (trigger, version) = trigger_of(draft, rules);
    let read = draft.read.as_deref().unwrap_or("event_amount");
    let expression = draft
        .expression
        .map_or_else(|| format!("{read} + {read}"), String::from);
    format!(
        "key = \"{key}\"\nversion = {rule_version}\nentry_tick = {entry}\ntype = \"{rule_type}\"\n\
         reads = [\"{read}\"]\nwrites = [\"{written}\"]\nconsumes = [\"{trigger}@{version}\"]\n\
         trigger = \"{trigger}@{version}\"\n\
         [source]\nkey = \"test\"\nstatus = \"{status}\"\n{parameter}\
         [[steps]]\nname = \"{written}\"\nexpr = \"{expression}\"\n\
         [[emissions]]\nfact = \"{output}@1\"\nfields = {{ result = \"{written}\" }}\n",
        key = draft.key,
        rule_version = draft.version,
        entry = draft.entry_tick,
        rule_type = draft.rule_type,
        written = draft.written,
        status = draft.source_status,
        parameter = draft.parameter.as_deref().unwrap_or(""),
        output = draft.output(),
    )
}

/// Reads the drafts with the loader and hands them to the kernel.
fn load_drafts(kernel: &mut Kernel, rules: &Rules) -> Loading {
    let engine = [Emitter::WorldEngine];
    let mut types = rules.types.clone();
    types.push(test_type(EVENT, 1, &engine, "amount", Some("event_amount")));
    let mut outputs = BTreeSet::new();
    let mut definitions: Vec<RuleDefinition> = Vec::new();
    for draft in &rules.drafts {
        if outputs.insert(draft.output()) {
            types.push(test_type(&draft.output(), 1, &engine, "result", None));
        }
        match rule_loader::load(&rule_text(draft, rules)) {
            Ok(definition) => definitions.push(definition),
            Err(error) => return Loading::Unreadable(error),
        }
    }
    match kernel.record_rules(0, types, definitions) {
        Ok(notices) => Loading::Accepted(notices),
        Err(SubmitError::Admission(error)) => Loading::Refused(error),
        Err(error) => panic!("unexpected refusal: {error:?}"),
    }
}

fn accepted_drafts(world: &mut KernelWorld) {
    let loading = load_drafts(&mut world.kernel, &world.rules);
    assert!(matches!(loading, Loading::Accepted(_)), "{loading:?}");
    world.rules.loading = Some(loading);
}

/// Injects an accepted source fact on which no rule fails, and returns its identifier.
fn inject(
    kernel: &mut Kernel,
    tick: u64,
    emitter: Emitter,
    name: &str,
    fields: &[(&str, i64)],
) -> String {
    let fields = fields
        .iter()
        .map(|(field, value)| (String::from(*field), *value))
        .collect();
    let fact = TypeRef {
        name: name.into(),
        version: 1,
    };
    let injection = kernel
        .inject_source_fact(tick, emitter, fact, fields)
        .expect("accepted source fact");
    assert!(injection.errors.is_empty(), "{:?}", injection.errors);
    injection.fact_id
}

#[given(regex = r"^deux règles qui écrivent la variable « (\w+) »$")]
fn two_writers(world: &mut KernelWorld, variable: String) {
    for key in ["first_writer", "second_writer"] {
        world.rules.drafts.push(DraftRule::writer(key, &variable));
    }
}

#[given(regex = r"^une variable « (\w+) » lue par une règle$")]
fn variable_read(world: &mut KernelWorld, variable: String) {
    world
        .rules
        .drafts
        .push(DraftRule::reader("reader", &variable));
}

#[given(regex = r"^aucune règle qui écrit la variable « (\w+) »$")]
fn no_writer(world: &mut KernelWorld, variable: String) {
    assert!(world.rules.drafts.iter().all(|d| d.written != variable));
}

#[given(regex = r"^aucun type de fait qui apporte la variable « (\w+) »$")]
fn no_bringing_type(world: &mut KernelWorld, variable: String) {
    let types = &world.rules.types;
    assert!(types.iter().all(|t| !t.variables.contains_key(&variable)));
}

#[given(regex = r"^un (?:seul )?type de fait qui apporte la variable « (\w+) »$")]
fn bringing_type(world: &mut KernelWorld, variable: String) {
    let engine = [Emitter::WorldEngine];
    let definition = test_type(MEASURE, 1, &engine, "measured", Some(&variable));
    world.rules.types.push(definition);
}

#[given(regex = r"^une règle qui écrit la variable « (\w+) »$")]
fn one_writer(world: &mut KernelWorld, variable: String) {
    world
        .rules
        .drafts
        .push(DraftRule::writer("writer", &variable));
}

#[given(regex = r"^une autre règle qui lit la variable « (\w+) »$")]
fn another_reader(world: &mut KernelWorld, variable: String) {
    world
        .rules
        .drafts
        .push(DraftRule::reader("reader", &variable));
}

#[given("une règle dont la forme contient le nombre 3 au lieu d'un paramètre")]
fn literal_number(world: &mut KernelWorld) {
    world.rules.drafts.push(DraftRule {
        expression: Some("event_amount + 3"),
        ..DraftRule::new("literal")
    });
}

fn with_parameter(world: &mut KernelWorld, lines: &str) {
    let parameter =
        format!("[[parameters]]\nname = \"factor\"\nvalue = 2\nunit = \"unit\"\n{lines}\n");
    world.rules.drafts.push(DraftRule {
        expression: Some("event_amount * factor"),
        parameter: Some(parameter),
        ..DraftRule::new("scaled")
    });
}

#[given("une règle dont un paramètre n'a pas de statut")]
fn parameter_without_status(world: &mut KernelWorld) {
    with_parameter(world, "provisional = false");
}

#[given("une règle dont un paramètre est provisoire sans phénomène de remplacement")]
fn provisional_without_replacement(world: &mut KernelWorld) {
    with_parameter(
        world,
        "status = \"DÉCISION DE CONCEPTION\"\nprovisional = true",
    );
}

#[given("une règle dont un paramètre est provisoire avec son phénomène de remplacement")]
fn provisional_with_replacement(world: &mut KernelWorld) {
    with_parameter(
        world,
        "status = \"DÉCISION DE CONCEPTION\"\nprovisional = true\nreplaced_by = \"measure\"",
    );
}

#[given("une règle dont la forme est fictive sans exception consignée")]
fn fictive_form(world: &mut KernelWorld) {
    world.rules.drafts.push(DraftRule {
        source_status: "CHOIX FICTIF",
        ..DraftRule::new("fictive")
    });
}

#[given("une règle dont la forme est fictive et relève de la fiction documentée")]
fn documented_fiction(world: &mut KernelWorld) {
    world.rules.drafts.push(DraftRule {
        source_status: "FICTION DOCUMENTÉE PROVISOIRE",
        ..DraftRule::new("fiction")
    });
}

#[given("un type de fait lu par une règle et émis par personne")]
fn type_without_emitter(world: &mut KernelWorld) {
    let definition = test_type(MEASURE, 1, &[], "measured", Some("measured_wear"));
    world.rules.types.push(definition);
    let reader = DraftRule::reader("reader", "measured_wear");
    world.rules.drafts.push(reader);
}

#[given("un type de fait qui déclare l'émetteur « validateur d'intentions »")]
fn type_of_the_validator(world: &mut KernelWorld) {
    let validator = [Emitter::IntentValidator];
    let definition = test_type(MEASURE, 1, &validator, "measured", Some("measured_wear"));
    world.rules.types.push(definition);
}

#[given("une règle qui lit ce type de fait")]
fn reader_of_the_type(world: &mut KernelWorld) {
    let reader = DraftRule::reader("reader", "measured_wear");
    world.rules.drafts.push(reader);
}

#[given("un type de fait émis par une règle et lu par personne")]
fn type_without_reader(world: &mut KernelWorld) {
    world.rules.drafts.push(DraftRule::new("producer"));
}

fn two_versions_of_the_type(world: &mut KernelWorld) {
    for version in [1, 2] {
        let engine = [Emitter::WorldEngine];
        let definition = test_type(MEASURE, version, &engine, "measured", Some("measured_wear"));
        world.rules.types.push(definition);
    }
}

#[given("une règle qui déclare lire la version 3 d'un type de fait qui n'a que deux versions")]
fn unknown_type_version(world: &mut KernelWorld) {
    two_versions_of_the_type(world);
    world.rules.drafts.push(DraftRule {
        consumed: Some((MEASURE.into(), 3)),
        ..DraftRule::reader("reader", "measured_wear")
    });
}

#[given("un type de fait avec deux versions")]
fn two_type_versions(world: &mut KernelWorld) {
    two_versions_of_the_type(world);
}

#[given("une règle qui déclare lire la version 1 de ce type")]
fn old_type_version(world: &mut KernelWorld) {
    world.rules.drafts.push(DraftRule {
        consumed: Some((MEASURE.into(), 1)),
        ..DraftRule::reader("reader", "measured_wear")
    });
}

fn dated(version: u64, entry_tick: u64) -> DraftRule {
    DraftRule {
        version,
        entry_tick,
        ..DraftRule::new("dated")
    }
}

#[given("deux versions d'une même règle avec le même tick d'entrée")]
fn same_entry_tick(world: &mut KernelWorld) {
    world.rules.drafts.extend([dated(1, 0), dated(2, 0)]);
}

#[given("une règle avec une version en vigueur au tick 0 et une autre au tick 100")]
fn two_dated_versions(world: &mut KernelWorld) {
    world.rules.drafts.extend([dated(1, 0), dated(2, 100)]);
}

#[given("un monde avancé jusqu'au tick 200")]
fn world_advanced(world: &mut KernelWorld) {
    accepted_drafts(world);
    for tick in [0, 50, 99, 100, 150, 200] {
        let fields = [("amount", 5)];
        inject(
            &mut world.kernel,
            tick,
            Emitter::WorldEngine,
            EVENT,
            &fields,
        );
    }
}

#[given(regex = r"^une règle de décision d'acteur de clé « (\w+) » en version (\d+)$")]
fn actor_decision(world: &mut KernelWorld, key: String, version: u64) {
    world.rules.drafts.push(DraftRule {
        version,
        rule_type: "actor_decision",
        ..DraftRule::new(&key)
    });
}

#[when("le moteur charge les règles")]
fn engine_loads(world: &mut KernelWorld) {
    world.rules.loading = Some(load_drafts(&mut world.kernel, &world.rules));
}

#[when("le monde est rejoué en entier, puis depuis un instantané au tick 150")]
fn replayed_twice(world: &mut KernelWorld) {
    let recorded = world.kernel.fact_log().facts();
    let cut = recorded.iter().filter(|fact| fact.tick() <= 150).count();
    // The snapshot appends its checkpoint: the same facts are written to a second log.
    let mut log = FactLog::new("r1");
    let append = |log: &mut FactLog, fact: &Fact| {
        log.append(fact.tick(), fact.executor(), fact.payload().clone())
            .expect("same order");
    };
    for fact in &recorded[..cut] {
        append(&mut log, fact);
    }
    let state = replay(Rulebook::default(), &log).expect("replay up to tick 150");
    let snapshot =
        Snapshot::take(&mut log, 150, WorldTime(150), &state).expect("snapshot at tick 150");
    for fact in &recorded[cut..] {
        append(&mut log, fact);
    }
    let full = replay(Rulebook::default(), &log).expect("full replay");
    let resumed = replay_from_snapshot(&snapshot, &log).expect("replay from the snapshot");
    world.rules.replays = Some((full, resumed));
}

#[when("la règle émet un fait du monde")]
fn rule_emits(world: &mut KernelWorld) {
    accepted_drafts(world);
    let fields = [("amount", 5)];
    inject(&mut world.kernel, 1, Emitter::WorldEngine, EVENT, &fields);
}

fn notices(world: &KernelWorld) -> &[AdmissionNotice] {
    match world.rules.loading() {
        Some(Loading::Accepted(notices)) => notices,
        other => panic!("not accepted: {other:?}"),
    }
}

fn admission_names(world: &KernelWorld) -> &[String] {
    match world.rules.loading() {
        Some(Loading::Refused(error)) => &error.names,
        other => panic!("not refused by the admission: {other:?}"),
    }
}

fn assert_names(world: &KernelWorld, expected: &[&str]) {
    let names = admission_names(world);
    for name in expected {
        assert!(names.iter().any(|n| n == name), "{name} not in {names:?}");
    }
}

#[then("le chargement est accepté")]
fn load_is_accepted(world: &mut KernelWorld) {
    notices(world);
}

#[then(regex = r"^le refus nomme la variable « (\w+) » et les deux règles$")]
fn names_variable_and_rules(world: &mut KernelWorld, variable: String) {
    assert_names(world, &[&variable, "first_writer", "second_writer"]);
}

#[then(regex = r"^le refus nomme la variable « (\w+) »$")]
fn names_variable(world: &mut KernelWorld, variable: String) {
    assert_names(world, &[&variable]);
}

#[then(regex = r"^le refus nomme la variable « (\w+) », le type de fait et la règle$")]
fn names_variable_type_and_rule(world: &mut KernelWorld, variable: String) {
    assert_names(world, &[&variable, MEASURE, "writer"]);
}

#[then("le refus nomme le paramètre")]
fn names_parameter(world: &mut KernelWorld) {
    match world.rules.loading() {
        Some(Loading::Unreadable(error)) => {
            assert_eq!(error.parameter.as_deref(), Some("factor"), "{error:?}");
        }
        other => panic!("not refused by the loader: {other:?}"),
    }
}

#[then("le refus nomme le type de fait")]
fn names_type(world: &mut KernelWorld) {
    assert_names(world, &[MEASURE]);
}

#[then("le refus nomme la règle et le type de fait")]
fn names_rule_and_type(world: &mut KernelWorld) {
    assert_names(world, &["reader", MEASURE]);
}

#[then("le refus nomme la règle")]
fn names_rule(world: &mut KernelWorld) {
    assert_names(world, &["dated"]);
}

#[then("un avertissement nomme le type de fait")]
fn warns_about_type(world: &mut KernelWorld) {
    let expected = AdmissionNotice::TypeWithoutReader {
        fact_type: "test.producer.computed".into(),
    };
    assert!(notices(world).contains(&expected), "{:?}", notices(world));
}

#[then("un avertissement nomme la règle, le type de fait et les versions 1 et 2")]
fn warns_about_versions(world: &mut KernelWorld) {
    let expected = AdmissionNotice::NewerTypeVersion {
        rule: "reader".into(),
        fact_type: MEASURE.into(),
        read: 1,
        newest: 2,
    };
    assert!(notices(world).contains(&expected), "{:?}", notices(world));
}

/// Tick, rule key and rule version of each fact a rule produced.
fn produced(world: &KernelWorld) -> Vec<(u64, String, u64)> {
    world
        .kernel
        .fact_log()
        .iter()
        .filter_map(|fact| {
            let (key, version) = fact.produced_by_rule()?;
            Some((fact.tick(), key.into(), version))
        })
        .collect()
}

#[then("l'état au tick 200 est le même dans les deux cas")]
fn same_state(world: &mut KernelWorld) {
    let (full, resumed) = world.rules.replays.as_ref().expect("two replays");
    assert_eq!(full, resumed);
    assert_ne!(full, &Rulebook::default());
}

fn assert_version(world: &KernelWorld, ticks: &[u64], version: u64) {
    let facts = produced(world);
    let found: Vec<(u64, u64)> = facts
        .iter()
        .filter(|(tick, ..)| ticks.contains(tick))
        .map(|(tick, _, version)| (*tick, *version))
        .collect();
    let expected: Vec<(u64, u64)> = ticks.iter().map(|tick| (*tick, version)).collect();
    assert_eq!(found, expected, "{facts:?}");
}

#[then("les faits avant le tick 100 portent la première version")]
fn first_version_before(world: &mut KernelWorld) {
    assert_version(world, &[0, 50, 99], 1);
}

#[then("les faits à partir du tick 100 portent la seconde version")]
fn second_version_after(world: &mut KernelWorld) {
    assert_version(world, &[100, 150, 200], 2);
}

#[then(regex = r"^le fait a pour producteur la règle « (\w+) » en version (\d+)$")]
fn produced_by(world: &mut KernelWorld, key: String, version: u64) {
    assert_eq!(produced(world), [(1, key, version)]);
}

// ---------------------------------------------------------------------------------------------
// The rules of `regles/`
// ---------------------------------------------------------------------------------------------

fn repository_text(path: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// Records one rule file with the fact types it cites, and returns the rule.
fn record_rule_file(world: &mut KernelWorld, file: &str) -> RuleDefinition {
    let rule = rule_loader::load(&repository_text(file)).expect("readable rule file");
    let cited: BTreeSet<(String, u32)> = rule
        .consumes
        .iter()
        .chain([&rule.trigger])
        .chain(rule.emissions.iter().map(|emission| &emission.fact))
        .map(|fact| (fact.name.clone(), fact.version))
        .collect();
    let types = cited
        .iter()
        .map(|(name, version)| {
            let schema = format!("schemas/facts/{name}.v{version}.schema.json");
            rule_loader::load_fact_type(&repository_text(&schema)).expect("readable schema")
        })
        .collect();
    world
        .kernel
        .record_rules(0, types, vec![rule.clone()])
        .expect("admitted rule file");
    rule
}

/// A number as the scenarios write it, with spaces between groups of digits.
fn number(text: &str) -> i64 {
    text.replace(' ', "").parse().expect("a number")
}

fn parameter(rule: &RuleDefinition, name: &str) -> i64 {
    rule.parameters
        .iter()
        .find(|parameter| parameter.name == name)
        .unwrap_or_else(|| panic!("no parameter {name}"))
        .value
}

const PRODUCT: &str = "sucre brun";
const JURISDICTION: &str = "juridiction";
/// The unit of the rates the scenarios quote, in kilograms.
const TARIFF_UNIT: i64 = 100;

#[given(regex = r"^une part contournée de (\d+) pour mille$")]
fn evaded_share(world: &mut KernelWorld, share: i64) {
    let rule = record_rule_file(world, "regles/import_duty.toml");
    assert_eq!(parameter(&rule, "evasion_share"), share);
    assert_eq!(parameter(&rule, "tariff_unit"), TARIFF_UNIT);
}

#[given(regex = r"^un flux (national|étranger) de ([\d ]+) kg de sucre brun$")]
fn described_flow(world: &mut KernelWorld, origin: String, mass: String) {
    world.rules.flow = Some((origin, number(&mass)));
}

#[given(
    regex = r"^un tarif de \d+ à (\d+) francs par 100 kg pour l'origine nationale et (\d+) francs pour l'origine étrangère$"
)]
fn two_tariffs(world: &mut KernelWorld, national: i64, foreign: i64) {
    world.rules.tariffs = vec![("national".into(), national), ("étranger".into(), foreign)];
}

#[given(regex = r"^un tarif à (\d+) francs par 100 kg pour l'origine nationale$")]
fn national_tariff(world: &mut KernelWorld, rate: i64) {
    world.rules.tariffs = vec![("national".into(), rate)];
}

fn decree(world: &mut KernelWorld, origin: &str, rate: i64) {
    world.rules.tick += 1;
    let fields = [
        ("jurisdiction", world.rules.code(JURISDICTION)),
        ("product", world.rules.code(PRODUCT)),
        ("origin", world.rules.code(origin)),
        ("rate", rate),
    ];
    inject(
        &mut world.kernel,
        world.rules.tick,
        Emitter::IntentValidator,
        "tariff.decreed",
        &fields,
    );
}

/// A flow crosses the border: what the rules recorded about it.
fn cross(world: &mut KernelWorld, origin: &str, mass: i64) -> FlowResult {
    world.rules.tick += 1;
    let fields = [
        ("mass", mass),
        ("product", world.rules.code(PRODUCT)),
        ("origin", world.rules.code(origin)),
        ("jurisdiction", world.rules.code(JURISDICTION)),
    ];
    let flow = inject(
        &mut world.kernel,
        world.rules.tick,
        Emitter::WorldEngine,
        "goods.flow.arrived",
        &fields,
    );
    let mut values: BTreeMap<String, i64> = BTreeMap::new();
    let mut types = Vec::new();
    for fact in world.kernel.fact_log().iter() {
        if fact.causation() != Some(flow.as_str()) {
            continue;
        }
        assert_conforms_to_schema(fact);
        types.push(fact.fact_type().to_string());
        match fact.payload() {
            FactPayload::Declared(declared) => values.extend(declared.fields.clone()),
            other => panic!("not a declared fact: {other:?}"),
        }
    }
    assert_eq!(types, ["duty.assessed", "goods.flow.evaded"]);
    let result = FlowResult {
        duty_due: values["duty_due"],
        declared_mass: values["declared_mass"],
        evaded_mass: values["evaded_mass"],
    };
    world.rules.last_result = Some(result);
    result
}

#[when(
    regex = r"^le (?:même )?flux franchit la frontière sous le tarif de (\d+) à (\d+) francs par 100 kg$"
)]
fn flow_under_tariff(world: &mut KernelWorld, year: String, rate: i64) {
    let (origin, mass) = world.rules.flow.clone().expect("a described flow");
    decree(world, &origin, rate);
    let result = cross(world, &origin, mass);
    world.rules.results.insert(year, result);
}

#[when(regex = r"^un flux (national|étranger) de ([\d ]+) kg de sucre brun franchit la frontière$")]
fn flow_crosses(world: &mut KernelWorld, origin: String, mass: String) {
    if !world.rules.tariffs_decreed {
        for (tariff_origin, rate) in world.rules.tariffs.clone() {
            decree(world, &tariff_origin, rate);
        }
        world.rules.tariffs_decreed = true;
    }
    let result = cross(world, &origin, number(&mass));
    world.rules.results.insert(origin, result);
}

#[then(regex = r"^le droit dû sous le tarif de (\d+) est de ([\d ]+) francs$")]
fn duty_under_tariff(world: &mut KernelWorld, year: String, duty: String) {
    assert_eq!(world.rules.results[&year].duty_due, number(&duty));
}

#[then(regex = r"^le droit dû pour le flux (national|étranger) est de ([\d ]+) francs$")]
fn duty_for_origin(world: &mut KernelWorld, origin: String, duty: String) {
    assert_eq!(world.rules.results[&origin].duty_due, number(&duty));
}

fn last_result(world: &KernelWorld) -> FlowResult {
    world.rules.last_result.expect("a flow crossed")
}

#[then(regex = r"^le droit dû est de ([\d ]+) francs$")]
fn only_duty(world: &mut KernelWorld, amount: String) {
    assert_eq!(last_result(world).duty_due, number(&amount));
}

#[then(regex = r"^la masse contournée est de ([\d ]+) kg$")]
fn evaded(world: &mut KernelWorld, mass: String) {
    assert_eq!(last_result(world).evaded_mass, number(&mass));
}

#[then(regex = r"^la masse déclarée est de ([\d ]+) kg$")]
fn declared(world: &mut KernelWorld, mass: String) {
    assert_eq!(last_result(world).declared_mass, number(&mass));
}

#[then(regex = r"^la somme des masses déclarée et contournée est de ([\d ]+) kg$")]
fn total(world: &mut KernelWorld, mass: String) {
    let result = last_result(world);
    assert_eq!(result.declared_mass + result.evaded_mass, number(&mass));
}

const AUTHORITY: &str = "autorité";

fn licence_fields(world: &mut KernelWorld, product: &str) -> [(&'static str, i64); 4] {
    [
        ("authority", world.rules.code(AUTHORITY)),
        ("requester_class", world.rules.code("national")),
        ("product", world.rules.code(product)),
        ("origin", world.rules.code("étranger")),
    ]
}

/// The statute refuses sugar of foreign origin, and grants cotton of the same origin so that a
/// refusal comes from the statute, not from the absence of a licence.
#[given("une autorité dont le statut refuse les licences pour le sucre d'origine étrangère")]
fn licence_statute(world: &mut KernelWorld) {
    record_rule_file(world, "regles/licence_decision.toml");
    for (product, decision) in [("sucre", 0), ("coton", 1)] {
        let mut fields = licence_fields(world, product).to_vec();
        fields.push(("decision", decision));
        world.rules.tick += 1;
        inject(
            &mut world.kernel,
            world.rules.tick,
            Emitter::WorldEngine,
            "licence.statute.declared",
            &fields,
        );
    }
}

/// No fact decrees a general ban: the sentence states that none was recorded.
#[given("aucune interdiction générale d'importer en vigueur")]
fn no_general_ban(_world: &mut KernelWorld) {}

#[when(
    regex = r"^un demandeur national demande une licence pour du (sucre|coton) d'origine étrangère$"
)]
fn licence_request(world: &mut KernelWorld, product: String) {
    let fields = licence_fields(world, &product);
    world.rules.tick += 1;
    let request = inject(
        &mut world.kernel,
        world.rules.tick,
        Emitter::IntentValidator,
        "licence.requested",
        &fields,
    );
    world.rules.request = Some(request);
}

fn assert_decision(world: &KernelWorld, expected: &str) {
    let request = world.rules.request.as_deref().expect("a request");
    let answers: Vec<&Fact> = world
        .kernel
        .fact_log()
        .iter()
        .filter(|fact| fact.causation() == Some(request))
        .collect();
    assert_eq!(answers.len(), 1, "{answers:?}");
    assert_conforms_to_schema(answers[0]);
    assert_eq!(answers[0].fact_type(), expected);
    assert_eq!(answers[0].produced_by_rule(), Some(("licence_decision", 1)));
}

#[then("la licence est refusée")]
fn licence_denied(world: &mut KernelWorld) {
    assert_decision(world, "licence.denied");
}

#[then("la licence est accordée")]
fn licence_granted(world: &mut KernelWorld) {
    assert_decision(world, "licence.granted");
}
