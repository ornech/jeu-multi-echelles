//! Tests that need a PostgreSQL server (`specs/noyau/stockage-du-monde-postgresql.md`,
//! section 5). They are ignored by default and only ever touch the test database:
//! `cargo test -p world_db -- --ignored`, with `$XDG_CONFIG_HOME/sillage/world-test.json`.

mod support;

use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use support::{copy_of_repository, repository};
use world_db::{
    DbError, DriftKind, Origin, PgConfig, check, default_path, import, read, read_world,
};

const TEST_DATABASE: &str = "sillage_world_test";

/// The tests share one schema: they run one at a time.
fn database() -> (MutexGuard<'static, ()>, PgConfig) {
    static LOCK: Mutex<()> = Mutex::new(());
    let guard = LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let config = PgConfig::load(&default_path("world-test.json")).expect("the test configuration");
    assert_eq!(config.dbname(), TEST_DATABASE, "the tests drop the schema");
    (guard, config)
}

fn execute(config: &PgConfig, sql: &str) {
    config
        .connect()
        .expect("the server")
        .batch_execute(sql)
        .expect("the statement");
}

/// Every row of every table, as text.
fn contents(config: &PgConfig) -> Vec<String> {
    let mut client = config.connect().expect("the server");
    let tables: Vec<String> = client
        .query(
            "select tablename::text from pg_tables where schemaname = 'monde' order by 1",
            &[],
        )
        .expect("the tables")
        .iter()
        .map(|row| row.get(0))
        .collect();
    tables
        .iter()
        .flat_map(|table| {
            let query = format!(
                "select '{table} ' || row_to_json(t)::text from monde.\"{table}\" t order by 1"
            );
            client.query(&query, &[]).expect("the rows")
        })
        .map(|row| row.get(0))
        .collect()
}

fn rewrite(root: &Path, file: &str, from: &str, to: &str) {
    let path = root.join(file);
    let text = std::fs::read_to_string(&path).expect("a file");
    assert!(text.contains(from), "{file}: {from}");
    std::fs::write(path, text.replace(from, to)).expect("written");
}

fn code(result: Result<(), DbError>) -> &'static str {
    result.expect_err("a refusal").code()
}

// WD-T01 (WD-I1), ML-T04 (ML-I2) and CH-T04: the database and the files give the same fact
// log, at the start and after the same advance.
#[test]
#[ignore = "needs the PostgreSQL test database"]
fn the_database_gives_the_same_facts_as_the_files() {
    let (_guard, config) = database();
    import(&config, &repository()).expect("imported");
    let files = read_world(&repository(), &Origin::Files).expect("files");
    let stored = read(&config, &repository()).expect("database");
    assert_eq!(files.time, stored.time);
    let mut from_files = world::load_sources("r1", &files.sources).expect("loaded");
    let mut from_database = world::load_sources("r1", &stored.sources).expect("loaded");
    assert_eq!(from_files.fact_log(), from_database.fact_log());
    // The population is among the facts compared.
    assert!(
        from_database
            .fact_log()
            .iter()
            .any(|f| f.fact_type() == "cohort.declared")
    );
    // A year of weekly deadlines, in ticks of one minute.
    let year = 52 * 7 * 24 * 60;
    from_files.advance_to(year).expect("advance");
    from_database.advance_to(year).expect("advance");
    assert_eq!(from_files.fact_log(), from_database.fact_log());
    assert_eq!(
        from_files.fact_log().head(),
        from_database.fact_log().head()
    );
}

// WD-T02 (WD-I2): importing twice gives the same content.
#[test]
#[ignore = "needs the PostgreSQL test database"]
fn two_imports_give_the_same_content() {
    let (_guard, config) = database();
    import(&config, &repository()).expect("imported");
    let first = contents(&config);
    import(&config, &repository()).expect("imported again");
    assert!(first.len() > 20);
    assert_eq!(first, contents(&config));
}

// WD-T03 (WD-I2): an import that fails half-way leaves the previous database.
#[test]
#[ignore = "needs the PostgreSQL test database"]
fn a_failed_import_leaves_the_previous_database() {
    let (_guard, config) = database();
    import(&config, &repository()).expect("imported");
    let before = contents(&config);
    let root = copy_of_repository("failed_import");
    let path = root.join("schemas/sql/monde.sql");
    let mut definition = std::fs::read_to_string(&path).expect("the definition");
    definition.push_str("alter table monde.\"robot\" add check (false);\n");
    std::fs::write(path, definition).expect("written");
    assert_eq!(code(import(&config, &root)), "pg_query_failed");
    assert_eq!(before, contents(&config));
}

// WD-T04 (WD-I3): data the loader refuses never reaches the database.
#[test]
#[ignore = "needs the PostgreSQL test database"]
fn refused_data_leaves_the_database_untouched() {
    let (_guard, config) = database();
    import(&config, &repository()).expect("imported");
    let before = contents(&config);
    let cases = [
        (
            "data/monde-reference/vaisseau.json",
            "\"amarrer\": 1",
            "\"amarrer\": 99",
        ),
        (
            "data/monde-reference/parametres/temps.json",
            "\"k\": 24",
            "\"k\": \"a\"",
        ),
        ("data/monde-reference/lieu.json", "[", "[7,"),
    ];
    for (rank, (file, from, to)) in cases.into_iter().enumerate() {
        let root = copy_of_repository(&format!("refused_{rank}"));
        rewrite(&root, file, from, to);
        assert!(import(&config, &root).is_err(), "{file}");
        assert_eq!(before, contents(&config), "{file}");
    }
}

// WD-T05 (section 3.2): the check names what changed since the import.
#[test]
#[ignore = "needs the PostgreSQL test database"]
fn the_check_names_added_removed_and_changed_files() {
    let (_guard, config) = database();
    let root = copy_of_repository("drift");
    import(&config, &root).expect("imported");
    assert_eq!(check(&config, &root).expect("checked"), []);
    rewrite(
        &root,
        "data/monde-reference/parametres/temps.json",
        "24",
        "25",
    );
    std::fs::remove_file(root.join("data/monde-reference/robot.json")).expect("removed");
    std::fs::write(root.join("data/monde-reference/equipage.json"), "[]").expect("added");
    rewrite(&root, "schemas/sql/monde.sql", "ne pas modifier", "changed");
    let drifts: Vec<(String, DriftKind)> = check(&config, &root)
        .expect("checked")
        .into_iter()
        .map(|d| (d.file, d.kind))
        .collect();
    assert_eq!(
        drifts,
        [
            (
                "data/monde-reference/equipage.json".to_owned(),
                DriftKind::Added
            ),
            (
                "data/monde-reference/parametres/temps.json".to_owned(),
                DriftKind::Changed
            ),
            (
                "data/monde-reference/robot.json".to_owned(),
                DriftKind::Removed
            ),
            ("schemas/sql/monde.sql".to_owned(), DriftKind::Changed),
        ]
    );
}

// WD-T06 (section 3.5): a missing schema or table stops the reading with its code.
#[test]
#[ignore = "needs the PostgreSQL test database"]
fn a_missing_schema_or_table_is_refused() {
    let (_guard, config) = database();
    execute(&config, "drop schema if exists monde cascade");
    let missing = read(&config, &repository()).expect_err("no schema");
    assert_eq!(missing.code(), "pg_world_missing");
    assert_eq!(
        check(&config, &repository()).expect_err("no schema").code(),
        "pg_world_missing"
    );
    for table in ["lieu", "parametre"] {
        import(&config, &repository()).expect("imported");
        execute(&config, &format!("drop table monde.\"{table}\" cascade"));
        let error = read(&config, &repository()).expect_err(table);
        assert_eq!(error.code(), "pg_world_incomplete");
        assert_eq!(error.location(), table);
    }
}
