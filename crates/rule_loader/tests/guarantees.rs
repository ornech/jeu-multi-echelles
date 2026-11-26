//! Technical guarantees CR-T01 to CR-T07 (specs/noyau/chargeur-de-regles.md, section 8).

mod common;

use std::fs;
use std::path::Path;

use common::{REFERENCE, replace_once};
use rule_loader::{EvalCause, Inputs, LoadCause, evaluate, load};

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

// CR-T01
#[test]
fn cr_t01_the_same_file_gives_the_same_definition_in_the_same_order() {
    let first = load(REFERENCE).expect("accepted");
    for _ in 0..100 {
        assert_eq!(load(REFERENCE).expect("accepted"), first);
    }
    let names: Vec<&str> = first.steps.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["evaded", "declared", "duty"]);
}

// CR-T02
#[test]
fn cr_t02_evaluation_is_reproducible_and_rounds_down() {
    let rule = load(REFERENCE).expect("accepted");
    for mass in MASSES {
        let results = evaluate(&rule, &inputs(mass, 50)).expect("evaluated");
        assert_eq!(
            evaluate(&rule, &inputs(mass, 50)).expect("evaluated"),
            results
        );
        // The divisor is positive: the euclidean quotient is the floor quotient.
        assert_eq!(results[0].1, (mass * 200).div_euclid(1000), "mass {mass}");
    }
}

// CR-T03
#[test]
fn cr_t03_declared_plus_evaded_is_the_mass() {
    for share in ["0", "1", "200", "333", "999", "1000"] {
        let file = replace_once(REFERENCE, "value = 200\n", &format!("value = {share}\n"));
        let rule = load(&file).expect("accepted");
        for mass in MASSES {
            let results = evaluate(&rule, &inputs(mass, 50)).expect("evaluated");
            assert_eq!(
                results[0].1 + results[1].1,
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
            (error.step.as_str(), error.cause),
            (step, EvalCause::Overflow)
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
            "\"declared\", \"duty\"]",
            "\"unknown\"]",
            LoadCause::UnknownOutput,
        ),
    ];
    for (from, to, cause) in refused {
        let error = load(&replace_once(REFERENCE, from, to)).expect_err(to);
        assert_eq!(error.cause, cause, "{to}");
        assert!(is_code(error.cause.code()));
    }
    let rule = load(REFERENCE).expect("accepted");
    let error = evaluate(&rule, &Inputs::default()).expect_err("no property");
    assert_eq!(error.cause, EvalCause::MissingProperty);
    assert!(is_code(error.cause.code()));
}

// CR-T06
#[test]
fn cr_t06_the_kernel_does_not_depend_on_the_loader() {
    let manifest = include_str!("../../kernel/Cargo.toml");
    assert!(!manifest.contains("rule_loader"));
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
