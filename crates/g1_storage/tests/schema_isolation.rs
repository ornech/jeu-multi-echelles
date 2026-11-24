//! PROVISIONAL(g1-storage): tests that share the disposable database run in parallel, so each one works in
//! a schema of its own (reply of 2026-11-24: "clé dupliquée pg_namespace_nspname_index", "la relation
//! g1_storage.facts n'existe pas"). Nothing here needs the database.
use g1_storage::grid::Organisation;
use g1_storage::pgconfig::PgConfig;
use g1_storage::sql::{
    Body, DEFAULT_SCHEMA, copy_statement, insert_statement, is_schema_name, read_statement,
    schema_for_test, schema_statements, size_statement,
};
use std::collections::BTreeSet;
use std::os::unix::fs::PermissionsExt;

/// Names of the tests of `tests/database.rs`, read from its source.
fn database_tests() -> Vec<(String, String)> {
    let source = std::fs::read_to_string("tests/database.rs").expect("tests/database.rs");
    let mut tests = Vec::new();
    let mut name = String::new();
    for line in source.lines() {
        if let Some(rest) = line.strip_prefix("fn ")
            && let Some(end) = rest.find('(')
        {
            name = rest[..end].to_string();
        }
        if line.contains("config(\"") {
            let start = line.find("config(\"").unwrap() + "config(\"".len();
            let given = line[start..].split('"').next().unwrap().to_string();
            tests.push((name.clone(), given));
        }
    }
    tests
}

#[test]
fn a_schema_name_derived_from_a_test_name_is_usable_and_distinct() {
    let names = [
        "bs_t07_every_write_path_and_form_reads_back_the_same_bytes",
        "bs_t10_the_report_gives_every_measure_of_every_combination",
        "bs_t11_the_commits_are_the_announced_ones",
        "bs_t14_two_runs_store_the_same_bytes",
        "the_short_trial_reports_the_duration_of_each_combination",
        "acceptance_0",
        "acceptance_1",
        "Same-Letters",
        "same_letters",
    ];
    let schemas: BTreeSet<String> = names.iter().map(|n| schema_for_test(n)).collect();
    assert_eq!(schemas.len(), names.len(), "one schema per test name");
    for schema in &schemas {
        assert!(is_schema_name(schema), "{schema}");
        assert_ne!(schema, DEFAULT_SCHEMA, "never the schema of the real bench");
    }
}

#[test]
fn two_long_names_that_differ_only_at_the_end_stay_distinct() {
    let common = "x".repeat(80);
    let first = schema_for_test(&format!("{common}a"));
    let second = schema_for_test(&format!("{common}b"));
    assert_ne!(first, second);
    assert!(is_schema_name(&first) && is_schema_name(&second));
}

#[test]
fn the_name_is_the_same_each_time() {
    assert_eq!(schema_for_test("a_test"), schema_for_test("a_test"));
}

#[test]
fn only_plain_lower_case_names_are_accepted_as_schema_names() {
    for bad in ["", "1abc", "Abc", "a-b", "a b", "a;drop", &"a".repeat(64)] {
        assert!(!is_schema_name(bad), "{bad:?}");
    }
    assert!(is_schema_name("g1_storage") && is_schema_name(&"a".repeat(63)));
}

#[test]
fn every_statement_names_the_schema_it_is_given_and_never_another() {
    let schema = schema_for_test("a_test");
    let mut all = schema_statements(
        &schema,
        Body::Bytea,
        Organisation::PartitionedByRegion,
        &[1, 2],
    );
    all.push(insert_statement(&schema, Body::Json, 2));
    all.push(copy_statement(&schema));
    all.push(read_statement(&schema, Body::Bytea));
    all.push(size_statement(&schema));
    for statement in &all {
        assert!(statement.contains(&schema), "{statement}");
        assert!(
            !statement.contains("g1_storage.") && !statement.contains("'g1_storage'"),
            "{statement}"
        );
    }
}

#[test]
fn a_configuration_takes_a_schema_of_its_own_and_refuses_an_unusable_one() {
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("isolation.copy");
    std::fs::copy(
        "../../schemas/banc-stockage/connexion.v1.json.example",
        &path,
    )
    .expect("copy");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).expect("rights");
    let config = PgConfig::load(&path).expect("loaded");
    std::fs::remove_file(&path).expect("cleanup");
    assert_eq!(config.schema(), DEFAULT_SCHEMA);
    assert!(config.clone().with_schema("Bad;name").is_err());
    let own = config
        .with_schema(&schema_for_test("a_test"))
        .expect("usable");
    assert_eq!(own.schema(), schema_for_test("a_test"));
}

#[test]
fn every_database_test_passes_its_own_name_so_none_shares_a_schema() {
    let tests = database_tests();
    assert!(tests.len() >= 5, "the tests of tests/database.rs are found");
    for (test, given) in &tests {
        assert_eq!(test, given, "a test must pass its own name to config()");
    }
    let schemas: BTreeSet<String> = tests.iter().map(|(t, _)| schema_for_test(t)).collect();
    let names: BTreeSet<&String> = tests.iter().map(|(t, _)| t).collect();
    assert_eq!(schemas.len(), names.len());
    assert_eq!(names.len(), tests.len(), "each test is listed once");
}
