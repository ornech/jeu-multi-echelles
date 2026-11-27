//! Technical guarantees CR-T01 to CR-T09 (specs/noyau/chargeur-de-regles.md, section 8).

mod common;

use std::fs;
use std::path::Path;

use common::{REFERENCE, replace_once};
use kernel::{
    Emitter, EvalCause, EvalSite, Evaluation, FieldKind, Inputs, RuleDefinition, VariableBinding,
    evaluate,
};
use rule_loader::{LoadCause, load, load_fact_type};

/// Masses of the evaluation grid, negative values and large ones included.
const MASSES: [i64; 11] = [
    -1_000_000_007,
    -10_000,
    -1_004,
    -5,
    -1,
    0,
    1,
    5,
    1_004,
    10_000,
    1_000_000_007,
];

fn inputs(mass: i64, rate: i64) -> Inputs {
    let mut inputs = Inputs::default();
    inputs.properties.insert("mass".to_owned(), mass);
    inputs.properties.insert("rate".to_owned(), rate);
    inputs
}

fn values(rule: &RuleDefinition, inputs: &Inputs) -> Evaluation {
    evaluate(rule, inputs).expect("evaluated")
}

// CR-T01
#[test]
fn cr_t01_the_same_file_gives_the_same_definition_in_the_same_order() {
    let first = load(REFERENCE).expect("accepted");
    for _ in 0..100 {
        assert_eq!(load(REFERENCE).expect("accepted"), first);
    }
    let names: Vec<&str> = first.steps.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["evaded", "declared", "duty"]);
    let two = format!("{REFERENCE}\n[[emissions]]\nfact = \"goods.flow.evaded@1\"\n");
    let evaluation = values(&load(&two).expect("accepted"), &inputs(10_000, 50));
    let facts: Vec<&str> = evaluation
        .facts
        .iter()
        .map(|fact| fact.fact.name.as_str())
        .collect();
    assert_eq!(facts, ["duty.assessed", "goods.flow.evaded"]);
}

// CR-T02
#[test]
fn cr_t02_evaluation_is_reproducible_and_rounds_down() {
    let rule = load(REFERENCE).expect("accepted");
    for mass in MASSES {
        let results = values(&rule, &inputs(mass, 50));
        assert_eq!(values(&rule, &inputs(mass, 50)), results);
        // The divisor is positive: the euclidean quotient is the floor quotient.
        assert_eq!(
            results.steps[0].1,
            (mass * 200).div_euclid(1000),
            "mass {mass}"
        );
    }
}

// CR-T03
#[test]
fn cr_t03_declared_plus_evaded_is_the_mass() {
    for share in ["0", "1", "200", "333", "999", "1000"] {
        let file = replace_once(REFERENCE, "value = 200\n", &format!("value = {share}\n"));
        let rule = load(&file).expect("accepted");
        for mass in MASSES {
            let results = values(&rule, &inputs(mass, 50));
            assert_eq!(
                results.steps[0].1 + results.steps[1].1,
                mass,
                "share {share}, mass {mass}"
            );
        }
    }
}

// CR-T04
#[test]
fn cr_t04_an_overflow_is_an_error_never_a_result() {
    let rule = load(REFERENCE).expect("accepted");
    for (mass, step) in [(i64::MAX, "evaded"), (i64::MIN, "evaded")] {
        let error = evaluate(&rule, &inputs(mass, 50)).expect_err("overflow");
        assert_eq!(
            (error.site, error.cause),
            (EvalSite::Step(step.to_owned()), EvalCause::Overflow)
        );
    }
    // The only quotient that does not fit in 64 bits.
    let file = replace_once(
        REFERENCE,
        "floor_div(mass * evasion_share, per_mille)",
        "floor_div(mass, rate)",
    );
    let rule = load(&file).expect("accepted");
    let error = evaluate(&rule, &inputs(i64::MIN, -1)).expect_err("overflow");
    assert_eq!(error.cause, EvalCause::Overflow);
}

// CR-T05
#[test]
fn cr_t05_refusals_and_errors_are_codes() {
    let is_code = |code: &str| code.chars().all(|c| c.is_ascii_lowercase() || c == '_');
    // A syntax error carries no message of the TOML reader.
    let error = load("key = ").expect_err("refused");
    assert_eq!((error.cause, error.subject), (LoadCause::InvalidToml, None));
    let refused = [
        ("version = 1\n", "", LoadCause::MissingField),
        (
            "version = 1\n",
            "version = 1\nother = 1\n",
            LoadCause::UnknownField,
        ),
        ("version = 1\n", "version = -1\n", LoadCause::InvalidField),
        (
            "\"mass - evaded\"",
            "\"mass -\"",
            LoadCause::InvalidExpression,
        ),
        (
            "\"mass - evaded\"",
            "\"floor_div(mass)\"",
            LoadCause::InvalidExpression,
        ),
        (
            "\"mass - evaded\"",
            "\"lookup(tariff_table)\"",
            LoadCause::InvalidExpression,
        ),
        (
            "\"mass - evaded\"",
            "\"lookup(evaded, mass)\"",
            LoadCause::UndeclaredName,
        ),
        (
            "name = \"declared\"",
            "name = \"mass\"",
            LoadCause::DuplicateName,
        ),
        (
            "name = \"per_mille\"",
            "name = \"rate\"",
            LoadCause::DuplicateName,
        ),
        (
            "duty = \"duty\"",
            "duty = \"per_mille\"",
            LoadCause::UnknownOutput,
        ),
        (
            "duty = \"duty\" }",
            "duty = \"duty\" }\nwhen = \"unknown\"",
            LoadCause::UnknownOutput,
        ),
        (
            "duty = \"duty\" }",
            "duty = \"duty\" }\nwhen = \"rate\"\nunless = \"rate\"",
            LoadCause::InvalidField,
        ),
        (
            "duty = \"duty\" }",
            "duty = \"duty\" }\nother = 1",
            LoadCause::UnknownField,
        ),
        (
            "trigger = \"goods.flow.arrived@1\"",
            "trigger = \"goods.flow.arrived@2\"",
            LoadCause::TriggerNotConsumed,
        ),
        (
            "writes = [\"duty\"]",
            "writes = [\"rate\"]",
            LoadCause::WriteWithoutFact,
        ),
    ];
    for (from, to, cause) in refused {
        let error = load(&replace_once(REFERENCE, from, to)).expect_err(to);
        assert_eq!(error.cause, cause, "{to}");
        assert!(is_code(error.cause.code()));
    }
    let start = REFERENCE.find("[[emissions]]").expect("an emission");
    let empty = format!("emissions = []\n{}", &REFERENCE[..start]);
    let error = load(&empty).expect_err("no emission");
    assert_eq!(error.cause, LoadCause::InvalidField);
    let rule = load(REFERENCE).expect("accepted");
    let error = evaluate(&rule, &Inputs::default()).expect_err("no property");
    assert_eq!(error.cause, EvalCause::MissingProperty);
    assert!(is_code(error.cause.code()));
}

// CR-T06
#[test]
fn cr_t06_the_kernel_does_not_depend_on_the_loader() {
    let manifest = include_str!("../../kernel/Cargo.toml");
    // The kernel tests read rules through the loader: only the kernel itself must not.
    let (_, rest) = manifest
        .split_once("\n[dependencies]\n")
        .expect("dependencies section");
    let dependencies = rest.split("\n[").next().expect("section body");
    assert!(dependencies.contains("serde"));
    assert!(!dependencies.contains("rule_loader"));
}

// CR-T07
#[test]
fn cr_t07_every_repository_rule_file_loads_under_its_key() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../regles");
    let mut loaded = 0;
    for entry in fs::read_dir(directory).expect("rules directory") {
        let path = entry.expect("directory entry").path();
        if path.extension().is_none_or(|extension| extension != "toml") {
            continue;
        }
        let rule = load(&fs::read_to_string(&path).expect("readable file"))
            .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
        assert_eq!(path.file_stem().expect("file name"), rule.key.as_str());
        loaded += 1;
    }
    assert!(loaded > 0, "no rule file found");
}

const SCHEMA: &str = r#"{
  "$id": "schemas/facts/test.rate.declared.v2.schema.json",
  "x-emitters": ["intent-validator", "world-engine", "bubble"],
  "x-variables": {
    "test_table": { "value": "rate", "keys": ["product"] },
    "test_label": { "value": "label" }
  },
  "properties": {
    "product": { "type": "integer" },
    "rate": { "type": "integer" },
    "label": { "type": "string" }
  }
}"#;

// CR-T08
#[test]
fn cr_t08_a_fact_type_comes_from_its_schema() {
    let definition = load_fact_type(SCHEMA).expect("accepted");
    assert_eq!(
        (definition.name.as_str(), definition.version),
        ("test.rate.declared", 2)
    );
    let emitters = [
        Emitter::IntentValidator,
        Emitter::WorldEngine,
        Emitter::Bubble,
    ];
    assert_eq!(definition.emitters, emitters);
    let fields: Vec<(&str, FieldKind)> = definition
        .fields
        .iter()
        .map(|(name, kind)| (name.as_str(), *kind))
        .collect();
    let expected = [
        ("label", FieldKind::Other),
        ("product", FieldKind::Integer),
        ("rate", FieldKind::Integer),
    ];
    assert_eq!(fields, expected);
    let table = VariableBinding {
        value: "rate".into(),
        keys: vec!["product".into()],
    };
    assert_eq!(definition.variables["test_table"], table);
    assert!(definition.variables["test_label"].keys.is_empty());

    let refused = [
        ("{\n  \"$id\"", "\n  \"$id\"", LoadCause::InvalidJson),
        ("\"x-emitters\"", "\"x-other\"", LoadCause::MissingField),
        ("\"bubble\"]", "\"player\"]", LoadCause::InvalidField),
        (".v2.schema.json", ".schema.json", LoadCause::InvalidField),
        ("\"value\": \"rate\", ", "", LoadCause::MissingField),
        (
            "\"value\": \"label\"",
            "\"value\": \"unknown\"",
            LoadCause::InvalidField,
        ),
        ("[\"product\"]", "[\"unknown\"]", LoadCause::InvalidField),
    ];
    for (from, to, cause) in refused {
        let error = load_fact_type(&replace_once(SCHEMA, from, to)).expect_err(to);
        assert_eq!(error.cause, cause, "{to}");
    }
}

// CR-T08
#[test]
fn cr_t08_every_repository_fact_schema_loads_under_its_file_name() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schemas/facts");
    let mut loaded = 0;
    for entry in fs::read_dir(directory).expect("schema directory") {
        let path = entry.expect("directory entry").path();
        let name = path.file_name().and_then(|name| name.to_str());
        let name = name.expect("file name");
        if name == "envelope.schema.json" {
            continue;
        }
        let definition = load_fact_type(&fs::read_to_string(&path).expect("readable file"))
            .unwrap_or_else(|error| panic!("{name}: {error:?}"));
        let expected = format!("{}.v{}.schema.json", definition.name, definition.version);
        assert_eq!(name, expected);
        assert!(!definition.emitters.is_empty(), "{name}");
        loaded += 1;
    }
    assert!(loaded > 0, "no schema found");
}

// CR-T09
#[test]
fn cr_t09_a_fictive_form_needs_a_documented_exception() {
    let status = "key = \"test_source\"\nstatus = \"DÉCISION DE CONCEPTION\"";
    let fictive = "key = \"test_source\"\nstatus = \"CHOIX FICTIF\"";
    let error = load(&replace_once(REFERENCE, status, fictive)).expect_err("fictive form");
    assert_eq!(error.cause, LoadCause::FictiveForm);
    let documented = "key = \"test_source\"\nstatus = \"FICTION DOCUMENTÉE PROVISOIRE\"";
    load(&replace_once(REFERENCE, status, documented)).expect("documented fiction");
}

// CR-T09
#[test]
fn cr_t09_a_refused_parameter_is_named() {
    let refused = [
        (
            "unit = \"per mille\"\nstatus = \"DÉCISION DE CONCEPTION\"\n",
            "unit = \"per mille\"\n",
            LoadCause::MissingField,
        ),
        ("value = 1000", "value = \"1000\"", LoadCause::InvalidField),
        (
            "value = 1000",
            "value = 1000\nother = 1",
            LoadCause::UnknownField,
        ),
    ];
    for (from, to, cause) in refused {
        let error = load(&replace_once(REFERENCE, from, to)).expect_err(to);
        assert_eq!(error.cause, cause, "{to}");
        assert_eq!(error.parameter.as_deref(), Some("per_mille"), "{to}");
    }
}

// CR-T10
#[test]
fn cr_t10_max_gives_the_greater_value_and_takes_two_arguments() {
    let text = replace_once(REFERENCE, "\"mass - evaded\"", "\"max(mass, evaded)\"");
    let rule = load(&text).expect("accepted");
    for mass in MASSES {
        for share in MASSES {
            let mut grid = inputs(mass, 50);
            grid.properties.insert("rate".to_owned(), share);
            let evaluation = values(&rule, &grid);
            let (evaded, greater) = (evaluation.steps[0].1, evaluation.steps[1].1);
            assert_eq!(greater, i64::max(mass, evaded), "mass {mass}");
        }
    }
    for wrong in ["\"max(mass)\"", "\"max(mass, mass, mass)\""] {
        let error = load(&replace_once(REFERENCE, "\"mass - evaded\"", wrong)).expect_err(wrong);
        assert_eq!(error.cause, LoadCause::InvalidExpression, "{wrong}");
    }
}
