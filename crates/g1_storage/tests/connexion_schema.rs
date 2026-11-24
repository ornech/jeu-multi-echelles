//! PROVISIONAL(g1-storage): the connection file format is fixed by a versioned schema; the shipped example
//! follows it and carries only a fictitious password (plan section 8).
use serde_json::{Value, json};

const SCHEMA: &str = "../../schemas/banc-stockage/connexion.v1.schema.json";
const EXAMPLE: &str = "../../schemas/banc-stockage/connexion.v1.json.example";

fn read(path: &str) -> Value {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_str(&text).expect("json")
}

fn valid(schema: &Value, document: &Value) -> bool {
    jsonschema::validator_for(schema)
        .expect("a valid schema")
        .is_valid(document)
}

#[test]
fn the_shipped_example_follows_the_schema_with_a_fictitious_password() {
    let example = read(EXAMPLE);
    assert!(valid(&read(SCHEMA), &example));
    assert_eq!(example["password"], "CHANGER");
}

#[test]
fn the_schema_refuses_another_database_a_missing_key_and_an_unknown_key() {
    let schema = read(SCHEMA);
    let mut other = read(EXAMPLE);
    other["dbname"] = json!("postgres");
    assert!(!valid(&schema, &other));
    let mut missing = read(EXAMPLE);
    missing.as_object_mut().unwrap().remove("password");
    assert!(!valid(&schema, &missing));
    let mut unknown = read(EXAMPLE);
    unknown["sslmode"] = json!("disable");
    assert!(!valid(&schema, &unknown));
}

#[test]
fn the_code_loads_the_shipped_example_so_its_key_names_are_the_ones_it_reads() {
    use std::os::unix::fs::PermissionsExt;
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("connexion-example.copy");
    std::fs::copy(EXAMPLE, &path).expect("copy of the example");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).expect("rights");
    let config = g1_storage::pgconfig::PgConfig::load(&path).expect("the example is loaded as is");
    assert_eq!(config.host(), "127.0.0.1");
    assert_eq!(config.port(), 5432);
    assert_eq!(config.dbname(), "g1_bench");
    assert_eq!(config.user(), "g1_bench");
    std::fs::remove_file(&path).expect("cleanup");
}
