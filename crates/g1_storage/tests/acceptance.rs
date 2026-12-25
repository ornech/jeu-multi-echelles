//! PROVISIONAL(g1-storage): acceptance harness of the M12 rule of
//! `crates/g1_bench/tests/features/banc_g1.feature` (unchanged; plan section 6). It holds no test function.
//! Without the configuration file, the scenarios that need PostgreSQL are not run and their count is
//! printed, never silent; the command that runs them is in plan section 8.
use cucumber::cli::Parser as _;
use cucumber::tag::Ext as _;
use cucumber::{World as _, given, then, when};
use g1_storage::grid::Writing;
use g1_storage::m12::{excluded_line, exclusion, split_rule, without_libtest_options};
use g1_storage::pgconfig::{PgConfig, default_path};
use g1_storage::profile::Profile;
use g1_storage::runner::{Environment, RoundTrip, round_trip, run};
use g1_storage::sql::Body;
use g1_storage::verify::{Outcome, Verdict, Written};
use g1_storage::{facts::region_facts, report::Report};
use std::os::unix::fs::PermissionsExt;

const FEATURE: &str = "../g1_bench/tests/features/banc_g1.feature";
const PROFILES: &str = "../../tests/g1-storage/";

#[derive(Debug, Default, cucumber::World)]
struct StorageWorld {
    profile: Option<Profile>,
    config: Option<PgConfig>,
    report: Option<Report>,
    facts: Vec<Written>,
    bodies: Vec<Body>,
    tamper: Option<usize>,
    outcomes: Vec<Outcome>,
    refusal: Option<String>,
}

/// The synchronous `postgres` client starts its own runtime: it must not run inside cucumber's.
fn off_runtime<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::spawn(work)
        .join()
        .expect("the database thread finished")
}

/// The configuration for one scenario: cucumber runs scenarios in parallel, so each one gets a schema of
/// its own (numbered in this process) and never drops the tables of another.
fn scenario_config() -> PgConfig {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let number = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    database_config()
        .expect("the harness runs this scenario only with a configuration file")
        .with_schema(&g1_storage::sql::schema_for_test(&format!(
            "acceptance_{number}"
        )))
        .expect("a usable schema name")
}

/// The default configuration file, read only when it exists (a missing file is not an error here:
/// the scenarios that need the database are then counted and not run).
fn database_config() -> Option<PgConfig> {
    let path = default_path(
        std::env::var("XDG_CONFIG_HOME").ok().as_deref(),
        std::env::var("HOME").ok().as_deref(),
    )?;
    if !path.exists() {
        return None;
    }
    Some(PgConfig::load(&path).unwrap_or_else(|e| panic!("{e}")))
}

/// A private configuration file under the scratch directory, for the refusal scenarios.
fn scratch_config(name: &str, host: &str, dbname: &str) -> std::path::PathBuf {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(dir).expect("scratch directory");
    let path = dir.join(name);
    std::fs::write(
        &path,
        format!(r#"{{"host":"{host}","port":5432,"dbname":"{dbname}","user":"u","password":"x"}}"#),
    )
    .expect("write config");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).expect("chmod");
    path
}

fn facts(profile: &Profile, count: usize) -> Vec<Written> {
    let mut all = Vec::new();
    for region in 1..=profile.params.regions {
        all.extend(region_facts(&profile.params, region).expect("region runs"));
        if all.len() >= count {
            break;
        }
    }
    all.truncate(count);
    all
}

fn load(name: &str) -> Profile {
    let text = std::fs::read_to_string(format!("{PROFILES}{name}.json"))
        .unwrap_or_else(|e| panic!("profile {name}: {e}"));
    Profile::from_json(&text).expect("valid profile")
}

fn body_of(name: &str) -> Body {
    match name {
        "bytea" => Body::Bytea,
        "json" => Body::Json,
        "jsonb" => Body::Jsonb,
        other => panic!("unknown form {other}"),
    }
}

#[given(expr = "le profil de stockage {string}")]
fn the_profile(world: &mut StorageWorld, name: String) {
    let mut profile = load(&name);
    profile.facts_target = 600;
    world.profile = Some(profile);
}

#[given(expr = "une base PostgreSQL jetable nommée {string} sur la boucle locale")]
fn the_database(world: &mut StorageWorld, _name: String) {
    world.config = Some(scenario_config());
}

#[when("le banc de stockage exécute la grille")]
fn run_the_grid(world: &mut StorageWorld) {
    let environment = Environment { short_trial: None };
    let config = world.config.clone().expect("a database");
    let profile = world.profile.clone().expect("profile");
    world.report = Some(off_runtime(move || {
        run(&config, &profile, &environment).expect("the grid runs")
    }));
}

#[then(regex = r"^la grille compte 72 combinaisons")]
fn seventy_two(world: &mut StorageWorld) {
    assert_eq!(
        world.report.as_ref().expect("report").combinations.len(),
        72
    );
}

#[then(
    regex = r"^chaque combinaison donne la médiane, le minimum et le maximum d'au moins 3 répétitions$"
)]
fn three_repetitions(world: &mut StorageWorld) {
    assert!(
        world
            .report
            .as_ref()
            .expect("report")
            .combinations
            .iter()
            .all(|c| c.repetitions >= 3)
    );
}

fn json(world: &StorageWorld) -> serde_json::Value {
    g1_storage::report::to_json(world.report.as_ref().expect("report")).expect("report json")
}

#[then("le rapport donne, par combinaison, les faits écrits par seconde")]
fn throughput(world: &mut StorageWorld) {
    assert!(
        json(world)["combinations"]
            .as_array()
            .expect("list")
            .iter()
            .all(|c| !c["m12a_facts_per_second"].is_null())
    );
}

#[then("le rapport donne la durée d'écriture d'un tick, en médiane et en maximum")]
fn tick_duration(world: &mut StorageWorld) {
    assert!(
        json(world)["combinations"]
            .as_array()
            .expect("list")
            .iter()
            .all(|c| !c["m12b_tick_median_ns"].is_null() && !c["m12b_tick_max_ns"].is_null())
    );
}

#[then(
    "le rapport donne la taille de la table et celle de l'index par million de faits, avec le nombre réel de faits écrits"
)]
fn sizes(world: &mut StorageWorld) {
    let v = json(world);
    assert!(v["facts_written"].as_u64().unwrap_or(0) > 0);
    assert!(
        v["combinations"]
            .as_array()
            .expect("list")
            .iter()
            .all(|c| !c["m12c_table_bytes_per_million"].is_null()
                && !c["m12c_index_bytes_per_million"].is_null())
    );
}

#[then("le rapport décrit la machine, l'image de la base, sa version et le commit")]
fn describes(world: &mut StorageWorld) {
    let v = json(world);
    assert!(!v["machine"].is_null());
    assert!(!v["database"]["server_version"].is_null() && !v["version"]["commit"].is_null());
}

#[then("le rapport ne contient ni conclusion ni recommandation, y compris sur le schéma")]
fn no_conclusion(world: &mut StorageWorld) {
    let text = json(world).to_string().to_lowercase();
    for word in [
        "conclusion\":",
        "recommendation",
        "recommandation\":",
        "verdict",
    ] {
        assert!(!text.contains(word), "forbidden field {word}");
    }
}

#[given(
    regex = r#"^des faits réels du banc écrits sous la forme "(\w+)" puis sous la forme "(\w+)"$"#
)]
fn two_forms(world: &mut StorageWorld, first: String, second: String) {
    let profile = load("stockage-p1");
    world.facts = facts(&profile, 1000);
    world.bodies = vec![body_of(&first), body_of(&second)];
    world.config = Some(scenario_config());
}

#[given(regex = r#"^des faits réels du banc écrits sous la forme "(\w+)" hors de la grille$"#)]
fn witness_form(world: &mut StorageWorld, form: String) {
    let profile = load("stockage-p1");
    world.facts = facts(&profile, 1000);
    world.bodies = vec![body_of(&form)];
    world.config = Some(scenario_config());
}

#[given("des faits écrits dont un octet est volontairement altéré avant la relecture")]
fn tampered(world: &mut StorageWorld) {
    world.facts = facts(&load("stockage-p1"), 200);
    world.bodies = vec![Body::Bytea];
    world.tamper = Some(7);
    world.config = Some(scenario_config());
}

#[when("le banc de stockage relit les faits")]
fn read_back(world: &mut StorageWorld) {
    let config = world.config.clone().expect("a database");
    let (bodies, facts, tamper) = (world.bodies.clone(), world.facts.clone(), world.tamper);
    world.outcomes = off_runtime(move || {
        bodies
            .iter()
            .map(|&body| {
                round_trip(
                    &config,
                    &RoundTrip {
                        body,
                        writing: Writing::CopyPerTick,
                        facts: facts.clone(),
                        parameter_limit: 65_535,
                        tamper,
                    },
                )
                .expect("round trip")
            })
            .collect()
    });
}

#[then("les octets relus sont identiques aux octets écrits pour chaque forme")]
fn identical(world: &mut StorageWorld) {
    assert!(world.outcomes.iter().all(|o| *o == Outcome::Passed));
}

#[then("leur empreinte SHA-256 égale celle du fait")]
fn same_hash(world: &mut StorageWorld) {
    assert_eq!(world.outcomes.len(), 2, "both forms were read");
}

#[then(regex = r#"^le témoin est classé "écart attendu" et non en échec$"#)]
fn expected_gap(world: &mut StorageWorld) {
    let verdict =
        g1_storage::verify::classify(g1_storage::verify::Kind::JsonbWitness, world.outcomes[0]);
    assert!(
        matches!(verdict, Verdict::ExpectedGap { .. }),
        "{verdict:?}"
    );
}

#[then(
    "il ne compte ni parmi les 72 combinaisons, ni dans les médianes, ni comme échec de l'aller-retour"
)]
fn outside_grid(world: &mut StorageWorld) {
    let verdict =
        g1_storage::verify::classify(g1_storage::verify::Kind::JsonbWitness, world.outcomes[0]);
    assert!(!verdict.counts_in_medians() && !verdict.is_round_trip_failure());
}

#[then("la combinaison est signalée en échec avec son premier fait différent")]
fn failure(world: &mut StorageWorld) {
    let verdict = g1_storage::verify::classify(g1_storage::verify::Kind::Grid, world.outcomes[0]);
    assert!(verdict.is_round_trip_failure(), "{verdict:?}");
}

#[then("les durées de la combinaison sont exclues des mesures")]
fn excluded(world: &mut StorageWorld) {
    let verdict = g1_storage::verify::classify(g1_storage::verify::Kind::Grid, world.outcomes[0]);
    assert!(!verdict.counts_in_medians());
}

#[given("une adresse de base hors de la boucle locale")]
fn outside_loopback(world: &mut StorageWorld) {
    world.refusal = PgConfig::load(&scratch_config("outside.json", "192.0.2.1", "g1_bench"))
        .err()
        .map(|e| e.to_string());
}

#[given(expr = "une base PostgreSQL nommée {string} sur la boucle locale")]
fn other_name(world: &mut StorageWorld, name: String) {
    world.refusal = PgConfig::load(&scratch_config("othername.json", "127.0.0.1", &name))
        .err()
        .map(|e| e.to_string());
}

#[when("le banc de stockage démarre")]
fn starts(world: &mut StorageWorld) {
    assert!(world.refusal.is_some(), "the configuration was loaded");
}

#[then("le banc refuse de se connecter, avec son motif")]
fn refuses(world: &mut StorageWorld) {
    let reason = world.refusal.as_ref().expect("a refusal");
    assert!(reason.contains("refused"), "{reason}");
}

#[then("aucune mesure n'est faite")]
fn no_measure(world: &mut StorageWorld) {
    assert!(world.report.is_none());
}

#[tokio::main]
async fn main() {
    let text = std::fs::read_to_string(FEATURE).unwrap_or_else(|e| panic!("{FEATURE}: {e}"));
    let split = split_rule(&text, database_config().is_some()).unwrap_or_else(|e| panic!("{e}"));
    let mut cli = cucumber::cli::Opts::<_, _, _, cucumber::cli::Empty>::parse_from(
        without_libtest_options(std::env::args().collect()),
    );
    if cli.tags_filter.is_none() && cli.re_filter.is_none() {
        cli.tags_filter = Some("not @wip".parse().expect("valid tag expression"));
    }
    let rule_selected = cli.re_filter.is_some()
        || cli
            .tags_filter
            .as_ref()
            .is_none_or(|filter| filter.eval(split.tags.iter()));
    let exclusion = exclusion(&split, rule_selected);
    println!("{}", excluded_line(&exclusion));
    if exclusion != g1_storage::m12::Exclusion::None {
        println!(
            "Commande qui les lance : cargo test --release -p g1_storage --test acceptance -- --tags '@wip' (fichier de configuration présent)"
        );
    }
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(dir).expect("scratch directory");
    // One copy per process: `harness_options` launches this harness several times at once.
    let path = dir.join(format!("m12-{}.feature", std::process::id()));
    std::fs::write(&path, split.feature).expect("feature copy");
    StorageWorld::cucumber()
        .after(|_, _, _, finished, world| {
            Box::pin(async move {
                // A scenario that passed drops its schema; one that failed keeps it for examination.
                let passed = matches!(finished, cucumber::event::ScenarioFinished::StepPassed);
                if let (true, Some(config)) = (passed, world.and_then(|w| w.config.clone())) {
                    off_runtime(move || {
                        let statement =
                            format!("DROP SCHEMA IF EXISTS {} CASCADE", config.schema());
                        g1_storage::db::Connection::open(&config)
                            .and_then(|mut c| c.execute_all(&[statement]))
                            .expect("the schema of the scenario is dropped");
                    });
                }
            })
        })
        .fail_on_skipped()
        .with_cli(cli)
        .run_and_exit(path.clone())
        .await;
    let _ = std::fs::remove_file(path);
}
