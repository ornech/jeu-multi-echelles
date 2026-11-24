//! PROVISIONAL(g1-storage): generated SQL text, compared in full (BS-T15, BS-I9).
use g1_storage::grid::{Form, Organisation, Writing};
use g1_storage::sql::{
    self, Body, copy_statement, insert_statement, read_statement, schema_statements,
    size_statement, write_statement,
};

const S: &str = "g1_storage";
const HEAD: &str = "CREATE TABLE g1_storage.facts (region bigint NOT NULL, tick bigint NOT NULL, sequence bigint NOT NULL, body";
const KEY: &str = "NOT NULL, PRIMARY KEY (region, tick, sequence))";

#[test]
fn single_table_schema_is_dropped_and_recreated_for_each_body_type() {
    for (body, column) in [
        (Body::Bytea, "bytea"),
        (Body::Json, "json"),
        (Body::Jsonb, "jsonb"),
    ] {
        let got = schema_statements(S, body, Organisation::SingleTable, &[0, 1, 2]);
        assert_eq!(
            got,
            vec![
                "DROP SCHEMA IF EXISTS g1_storage CASCADE".to_string(),
                "CREATE SCHEMA g1_storage".to_string(),
                format!("{HEAD} {column} {KEY} WITH (autovacuum_enabled = false)"),
            ]
        );
    }
}

#[test]
fn partitioned_schema_has_one_list_partition_per_region() {
    let got = schema_statements(S, Body::Bytea, Organisation::PartitionedByRegion, &[3, 7]);
    assert_eq!(
        got,
        vec![
            "DROP SCHEMA IF EXISTS g1_storage CASCADE".to_string(),
            "CREATE SCHEMA g1_storage".to_string(),
            format!("{HEAD} bytea {KEY} PARTITION BY LIST (region)"),
            "CREATE TABLE g1_storage.facts_r3 PARTITION OF g1_storage.facts FOR VALUES IN (3) WITH (autovacuum_enabled = false)".to_string(),
            "CREATE TABLE g1_storage.facts_r7 PARTITION OF g1_storage.facts FOR VALUES IN (7) WITH (autovacuum_enabled = false)".to_string(),
        ]
    );
}

#[test]
fn single_row_insert_binds_every_value() {
    assert_eq!(
        insert_statement(S, Body::Bytea, 1),
        "INSERT INTO g1_storage.facts (region, tick, sequence, body) VALUES ($1, $2, $3, $4)"
    );
    assert_eq!(
        insert_statement(S, Body::Json, 1),
        "INSERT INTO g1_storage.facts (region, tick, sequence, body) VALUES ($1, $2, $3, $4::text::json)"
    );
    assert_eq!(
        insert_statement(S, Body::Jsonb, 1),
        "INSERT INTO g1_storage.facts (region, tick, sequence, body) VALUES ($1, $2, $3, $4::text::jsonb)"
    );
}

#[test]
fn multi_row_insert_numbers_parameters_row_after_row() {
    assert_eq!(
        insert_statement(S, Body::Bytea, 3),
        "INSERT INTO g1_storage.facts (region, tick, sequence, body) VALUES ($1, $2, $3, $4), ($5, $6, $7, $8), ($9, $10, $11, $12)"
    );
    assert_eq!(
        insert_statement(S, Body::Json, 2),
        "INSERT INTO g1_storage.facts (region, tick, sequence, body) VALUES ($1, $2, $3, $4::text::json), ($5, $6, $7, $8::text::json)"
    );
}

#[test]
fn copy_is_binary_and_names_its_columns() {
    assert_eq!(
        copy_statement(S),
        "COPY g1_storage.facts (region, tick, sequence, body) FROM STDIN BINARY"
    );
}

#[test]
fn every_writing_mode_gets_its_statement() {
    assert_eq!(
        write_statement(S, Writing::TransactionPerFact, Body::Bytea, 50),
        insert_statement(S, Body::Bytea, 1)
    );
    assert_eq!(
        write_statement(S, Writing::MultiRowInsertPerTick, Body::Json, 50),
        insert_statement(S, Body::Json, 50)
    );
    assert_eq!(
        write_statement(S, Writing::CopyPerTick, Body::Json, 50),
        copy_statement(S)
    );
}

#[test]
fn read_back_orders_by_key_and_reads_json_as_text() {
    assert_eq!(
        read_statement(S, Body::Bytea),
        "SELECT region, tick, sequence, body FROM g1_storage.facts ORDER BY region, tick, sequence"
    );
    assert_eq!(
        read_statement(S, Body::Json),
        "SELECT region, tick, sequence, body::text FROM g1_storage.facts ORDER BY region, tick, sequence"
    );
    assert_eq!(
        read_statement(S, Body::Jsonb),
        "SELECT region, tick, sequence, body::text FROM g1_storage.facts ORDER BY region, tick, sequence"
    );
}

#[test]
fn sizes_sum_the_leaf_tables_and_their_indexes_separately() {
    assert_eq!(
        size_statement(S),
        "SELECT COALESCE(SUM(pg_table_size(c.oid)), 0)::bigint, COALESCE(SUM(pg_indexes_size(c.oid)), 0)::bigint FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace WHERE n.nspname = 'g1_storage' AND c.relkind = 'r'"
    );
}

#[test]
fn a_grid_form_gives_its_body_type() {
    assert_eq!(Body::from(Form::Bytea), Body::Bytea);
    assert_eq!(Body::from(Form::Json), Body::Json);
}

#[test]
fn no_written_value_is_ever_part_of_the_text() {
    // Every statement of every combination only carries placeholders, never a fact value (BS-I9).
    for form in [Form::Bytea, Form::Json] {
        for writing in [
            Writing::TransactionPerFact,
            Writing::MultiRowInsertPerTick,
            Writing::CopyPerTick,
        ] {
            let text = write_statement(S, writing, Body::from(form), 4);
            assert!(!text.contains('\''), "{text}");
            assert!(!text.contains("\\x"), "{text}");
        }
    }
    assert_eq!(sql::COLUMNS, 4);
}

#[test]
fn the_autovacuum_witness_keeps_the_server_default_on_every_table() {
    use g1_storage::sql::schema_statements_with_autovacuum;
    for organisation in [Organisation::SingleTable, Organisation::PartitionedByRegion] {
        let measured = schema_statements(S, Body::Bytea, organisation, &[1, 2]);
        let witness = schema_statements_with_autovacuum(S, Body::Bytea, organisation, &[1, 2]);
        assert_eq!(measured.len(), witness.len());
        assert!(
            measured
                .iter()
                .any(|s| s.contains("autovacuum_enabled = false"))
        );
        assert!(!witness.iter().any(|s| s.contains("autovacuum")));
        let strip = |v: &[String]| -> Vec<String> {
            v.iter()
                .map(|s| s.replace(" WITH (autovacuum_enabled = false)", ""))
                .collect()
        };
        assert_eq!(strip(&measured), witness, "same schema otherwise");
    }
}
