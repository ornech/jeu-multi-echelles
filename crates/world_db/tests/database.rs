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

fn code<T: std::fmt::Debug>(result: Result<T, DbError>) -> &'static str {
    result.expect_err("a refusal").code()
}

// WD-T01 (WD-I1), CP-T09, ML-T04 (ML-I2), CH-T04 and FC-T10: the database and the files, sheets
// included, give the same fact log, at the start and after the same advance.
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

// QD-T03 (QD-I2): the database refuses the violation of each form of constraint.
#[test]
#[ignore = "needs the PostgreSQL test database"]
fn the_database_refuses_each_form_of_constraint() {
    let (_guard, config) = database();
    import(&config, &repository()).expect("imported");
    let mut client = config.connect().expect("the server");
    // SQLSTATE: not null 23502, unique 23505, check 23514.
    for (statement, state) in [
        ("update monde.bien set unite = null", "23502"),
        ("update monde.cohorte set statut = null", "23502"),
        ("update monde.lieu set rang = 0", "23505"),
        ("update monde.bien set code = 1", "23505"),
        (
            "update monde.ligne_de_marche set porter_sur_bien = 'sugar'",
            "23505",
        ),
        ("update monde.cohorte set statut = 'x'", "23514"),
        (
            "update monde.vaisseau set posseder_par_organisation = 35",
            "23514",
        ),
        (
            "update monde.lieu set posseder_lieu_par_organisation = 35, \
             posseder_lieu_par_personnage = 3",
            "23514",
        ),
        (
            "update monde.categorie_de_population set seuil_de_depart = null",
            "23514",
        ),
        (
            "update monde.categorie_de_population set rang_de_service = 0",
            "23514",
        ),
        (
            "update monde.categorie_de_population set seuil_de_depart = 1000",
            "23514",
        ),
        (
            "update monde.categorie_de_population set rythme_de_depart = 1001",
            "23514",
        ),
        (
            "update monde.categorie_de_population set seuil_de_troubles = 999",
            "23514",
        ),
        ("update monde.lieu set contenir_lieu = id", "23514"),
        (
            "update monde.personnage set detenir_autorite_equipage_fonction = 'x'",
            "23514",
        ),
        ("update monde.motif_comptable set sens = 'x'", "23514"),
        (
            "update monde.parametre_affirmable set nature = 'entity:'",
            "23514",
        ),
        (
            "update monde.import set empreinte = 'x' where fichier = 'schemas/sql/monde.sql'",
            "23514",
        ),
    ] {
        let mut transaction = client.transaction().expect("a transaction");
        let error = transaction
            .batch_execute(statement)
            .expect_err("a violation");
        assert_eq!(
            error.code().map(|c| c.code()),
            Some(state),
            "{statement}: {error}"
        );
    }
}

// QD-T09: the files and the database give the same notices, rows included.
#[test]
#[ignore = "needs the PostgreSQL test database"]
fn the_database_gives_the_same_notices_as_the_files() {
    let (_guard, config) = database();
    let root = copy_of_repository("notices");
    std::fs::write(
        root.join("data/monde-reference/equipage.json"),
        r#"[{"id": 900}, {"id": 901}]"#,
    )
    .expect("added");
    let imported = import(&config, &root).expect("imported");
    let files = read_world(&root, &Origin::Files).expect("files");
    let stored = read(&config, &root).expect("database");
    let from_files = world::notices(&files.sources);
    assert_eq!(from_files, world::notices(&stored.sources));
    assert_eq!(from_files, imported);
    assert!(
        from_files
            .iter()
            .any(|n| n.to_string() == "world.row_not_loaded equipage 1")
    );
}

// QD-T10: both commands write the notices on the error output and succeed.
#[test]
#[ignore = "needs the PostgreSQL test database"]
fn the_commands_signal_the_unloaded_data_and_succeed() {
    let (_guard, _config) = database();
    for command in ["import", "check"] {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_world_db"))
            .arg(command)
            .arg("--data")
            .arg(repository())
            .arg("--pg-config")
            .arg(default_path("world-test.json"))
            .output()
            .expect("the command starts");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{command}: {stderr}");
        assert!(
            stderr
                .lines()
                .any(|line| line == "world.column_not_loaded lieu quartier 1"),
            "{command}: {stderr}"
        );
    }
}

// CP-T10 (section 3.8): a changed preset sheet or sort table changes the fingerprints the
// check compares.
#[test]
#[ignore = "needs the PostgreSQL test database"]
fn cp_t10_a_changed_preset_sheet_or_sort_table_is_named() {
    let (_guard, config) = database();
    let root = copy_of_repository("preset-drift");
    import(&config, &root).expect("imported");
    assert_eq!(check(&config, &root).expect("checked"), []);
    rewrite(
        &root,
        "data/catalogue/prereglages/light_freighter.standard.json",
        "\"quantite\": 2",
        "\"quantite\": 3",
    );
    rewrite(
        &root,
        "data/catalogue/sortes.json",
        "\"designation\": \"sort.reactor\"",
        "\"designation\": \"sort.reactor_changed\"",
    );
    let drifts: Vec<(String, DriftKind)> = check(&config, &root)
        .expect("checked")
        .into_iter()
        .map(|d| (d.file, d.kind))
        .collect();
    assert_eq!(
        drifts,
        [
            (
                "data/catalogue/prereglages/light_freighter.standard.json".to_owned(),
                DriftKind::Changed
            ),
            ("data/catalogue/sortes.json".to_owned(), DriftKind::Changed),
        ]
    );
}

// CP-T11 (section 3.8, PR12): the descriptive information of a class is the same read from the
// sheet and from the imported database.
#[test]
#[ignore = "needs the PostgreSQL test database"]
fn cp_t11_the_class_descriptive_information_is_the_same() {
    let (_guard, config) = database();
    import(&config, &repository()).expect("imported");
    let files = read_world(&repository(), &Origin::Files).expect("files");
    let stored = read(&config, &repository()).expect("database");
    let class_row = |sources: &world::Sources| {
        sources.catalogue["classe_de_vaisseau"]
            .rows
            .iter()
            .find(|row| row["id"] == "light_freighter")
            .cloned()
            .expect("the class")
    };
    let from_files = class_row(&files.sources);
    assert_eq!(from_files, class_row(&stored.sources));
    for field in [
        "designation",
        "description",
        "role",
        "equipage_minimum",
        "equipage_maximum",
        "longueur",
        "largeur",
        "hauteur",
        "places_de_module",
    ] {
        assert!(from_files.get(field).is_some(), "{field}");
    }
    assert_eq!(
        from_files["description"],
        "vessel_class.light_freighter.description"
    );
    assert_eq!(from_files["longueur"], 60);
    assert_eq!(from_files["equipage_maximum"], 4);
}
