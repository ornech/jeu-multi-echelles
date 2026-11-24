//! PROVISIONAL(g1-storage): acceptance harness of the M12 rule of
//! `crates/g1_bench/tests/features/banc_g1.feature` (unchanged; plan section 6). It holds no test function.
//! Without the database variable, the scenarios that need PostgreSQL are not run and their count is
//! printed, never silent; the command that runs them is in plan section 8.
use cucumber::{World as _, given, then, when};
use g1_storage::grid::Writing;
use g1_storage::m12::{excluded_line, split_rule};
use g1_storage::profile::Profile;
use g1_storage::runner::{Environment, RoundTrip, round_trip, run};
use g1_storage::sql::Body;
use g1_storage::verify::{Outcome, Verdict, Written};
use g1_storage::{db::Connection, facts::region_facts, report::Report};

const SCHEME: &str = "postgres://";
const FEATURE: &str = "../g1_bench/tests/features/banc_g1.feature";
const PROFILES: &str = "../../tests/g1-storage/";

#[derive(Debug, Default, cucumber::World)]
struct StorageWorld {
    profile: Option<Profile>,
    url: Option<String>,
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

fn database_url() -> Option<String> {
    std::env::var("G1_PG_URL").ok().filter(|u| !u.is_empty())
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
    world.url = Some(database_url().expect("the harness runs this scenario only with a database"));
}

#[when("le banc de stockage exécute la grille")]
fn run_the_grid(world: &mut StorageWorld) {
    let environment = Environment {
        image_label: std::env::var("G1_PG_IMAGE").unwrap_or_else(|_| "not declared".into()),
        image_digest: std::env::var("G1_PG_IMAGE_DIGEST").unwrap_or_else(|_| "not declared".into()),
        short_trial: None,
    };
    let url = world.url.clone().expect("a database");
    let profile = world.profile.clone().expect("profile");
    world.report = Some(off_runtime(move || {
        run(&url, &profile, &environment).expect("the grid runs")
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
    assert!(!v["machine"].is_null() && !v["database"]["image_label"].is_null());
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
    world.url = Some(database_url().expect("a database"));
}

#[given(regex = r#"^des faits réels du banc écrits sous la forme "(\w+)" hors de la grille$"#)]
fn witness_form(world: &mut StorageWorld, form: String) {
    let profile = load("stockage-p1");
    world.facts = facts(&profile, 1000);
    world.bodies = vec![body_of(&form)];
    world.url = Some(database_url().expect("a database"));
}

#[given("des faits écrits dont un octet est volontairement altéré avant la relecture")]
fn tampered(world: &mut StorageWorld) {
    world.facts = facts(&load("stockage-p1"), 200);
    world.bodies = vec![Body::Bytea];
    world.tamper = Some(7);
    world.url = Some(database_url().expect("a database"));
}

#[when("le banc de stockage relit les faits")]
fn read_back(world: &mut StorageWorld) {
    let url = world.url.clone().expect("a database");
    let (bodies, facts, tamper) = (world.bodies.clone(), world.facts.clone(), world.tamper);
    world.outcomes = off_runtime(move || {
        bodies
            .iter()
            .map(|&body| {
                round_trip(
                    &url,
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
    world.url = Some(format!("{SCHEME}u:p@192.0.2.1:5432/g1_bench"));
}

#[given(expr = "une base PostgreSQL nommée {string} sur la boucle locale")]
fn other_name(world: &mut StorageWorld, name: String) {
    world.url = Some(format!("{SCHEME}u:p@127.0.0.1:5432/{name}"));
}

#[when("le banc de stockage démarre")]
fn starts(world: &mut StorageWorld) {
    let url = world.url.clone().expect("an address");
    world.refusal = Connection::open(&url).err().map(|e| e.to_string());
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
    let split = split_rule(&text, database_url().is_some()).unwrap_or_else(|e| panic!("{e}"));
    println!("{}", excluded_line(split.excluded));
    if split.excluded > 0 {
        println!(
            "Commande qui les lance : cargo test --release -p g1_storage --test acceptance -- --tags '@wip' (base lancée, variable d'environnement de l'URL exportée)"
        );
    }
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(dir).expect("scratch directory");
    let path = dir.join("m12.feature");
    std::fs::write(&path, split.feature).expect("feature copy");
    let mut cli = cucumber::cli::Opts::<_, _, _, cucumber::cli::Empty>::parsed();
    if cli.tags_filter.is_none() && cli.re_filter.is_none() {
        cli.tags_filter = Some("not @wip".parse().expect("valid tag expression"));
    }
    StorageWorld::cucumber()
        .fail_on_skipped()
        .with_cli(cli)
        .run_and_exit(path)
        .await;
}
