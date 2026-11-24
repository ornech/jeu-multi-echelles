//! PROVISIONAL(g1-storage): tests that need the disposable PostgreSQL database (BS-T07, BS-T10, BS-T11,
//! BS-T14). All `#[ignore]`: `verifier.sh` never runs them (BS-I4); the command is in plan section 8.
//! Without the configuration file they fail with a clear message, never a silent pass.
use g1_storage::facts::{region_digest, region_facts};
use g1_storage::grid::Writing;
use g1_storage::pgconfig::{PgConfig, default_path};
use g1_storage::profile::Profile;
use g1_storage::runner::{
    Environment, RoundTrip, round_trip, run, run_observed, stored_digests, write_counting,
};
use g1_storage::sql::Body;
use g1_storage::verify::{Outcome, Written};

fn config() -> PgConfig {
    let path = default_path(
        std::env::var("XDG_CONFIG_HOME").ok().as_deref(),
        std::env::var("HOME").ok().as_deref(),
    )
    .expect("no configuration path: set HOME");
    PgConfig::load(&path).unwrap_or_else(|e| panic!("{e} (plan section 8)"))
}

fn profile() -> Profile {
    let text = std::fs::read_to_string("../../tests/g1-storage/stockage-p1.json")
        .expect("the storage profile");
    Profile::from_json(&text).expect("the profile is valid")
}

fn facts(count: usize) -> Vec<Written> {
    let p = profile();
    let mut all = Vec::new();
    for region in 1..=p.params.regions {
        all.extend(region_facts(&p.params, region).expect("region runs"));
        if all.len() >= count {
            break;
        }
    }
    all.truncate(count);
    all
}

fn request(body: Body, writing: Writing, limit: u64) -> RoundTrip {
    RoundTrip {
        body,
        writing,
        facts: facts(1000),
        parameter_limit: limit,
        tamper: None,
    }
}

#[test]
#[ignore = "needs the disposable database"]
fn bs_t07_every_write_path_and_form_reads_back_the_same_bytes() {
    let url = config();
    for body in [Body::Bytea, Body::Json] {
        for (writing, limit) in [
            (Writing::TransactionPerFact, 65_535),
            (Writing::MultiRowInsertPerTick, 40),
            (Writing::CopyPerTick, 65_535),
        ] {
            let outcome = round_trip(&url, &request(body, writing, limit)).expect("round trip");
            assert_eq!(outcome, Outcome::Passed, "{body:?} {writing:?}");
        }
    }
}

#[test]
#[ignore = "needs the disposable database"]
fn bs_t10_the_report_gives_every_measure_of_every_combination() {
    let environment = Environment {
        short_trial: Some(300),
    };
    let report = run(&config(), &profile(), &environment).expect("a short trial runs");
    let json = g1_storage::report::to_json(&report).expect("report");
    let combinations = json["combinations"].as_array().expect("combinations");
    assert_eq!(combinations.len(), 72);
    for c in combinations {
        for key in [
            "m12a_facts_per_second",
            "m12b_tick_median_ns",
            "m12b_tick_max_ns",
            "m12c_table_bytes_per_million",
            "m12c_index_bytes_per_million",
        ] {
            assert!(!c[key].is_null(), "{key} missing in {c}");
        }
    }
    assert!(json["facts_written"].as_u64().unwrap_or(0) > 0);
}

#[test]
#[ignore = "needs the disposable database"]
fn bs_t11_the_commits_are_the_announced_ones() {
    let url = config();
    let p = request(Body::Bytea, Writing::TransactionPerFact, 65_535);
    let ticks = p
        .facts
        .iter()
        .map(|f| (f.key.region, f.key.tick))
        .collect::<std::collections::BTreeSet<_>>()
        .len() as u64;
    let n = p.facts.len() as u64;
    let per_fact = write_counting(&url, &p).expect("write");
    assert_eq!(
        (per_fact.bench_commits, per_fact.server_transactions),
        (n, n)
    );
    for writing in [Writing::MultiRowInsertPerTick, Writing::CopyPerTick] {
        let counts = write_counting(&url, &request(Body::Bytea, writing, 65_535)).expect("write");
        assert_eq!(
            (counts.bench_commits, counts.server_transactions),
            (ticks, ticks),
            "{writing:?}"
        );
    }
}

#[test]
#[ignore = "needs the disposable database"]
fn bs_t14_two_runs_store_the_same_bytes() {
    let url = config();
    let p = profile();
    let first = stored_digests(&url, &p, 2_000).expect("first run");
    let second = stored_digests(&url, &p, 2_000).expect("second run");
    assert_eq!(first, second);
    let expected =
        region_digest(&region_facts(&p.params, first[0].0).expect("region")[..first[0].2]);
    assert_eq!(
        first[0].1, expected,
        "the stored bytes are the generated ones"
    );
}

#[test]
#[ignore = "needs the disposable database"]
fn the_short_trial_reports_the_duration_of_each_combination() {
    let environment = Environment {
        short_trial: Some(300),
    };
    let mut seen = Vec::new();
    run_observed(
        &config(),
        &profile(),
        &environment,
        &mut |combination, elapsed| {
            seen.push((*combination, elapsed));
        },
    )
    .expect("a short trial runs");
    assert_eq!(seen.len(), 72, "one duration per grid combination");
    assert!(seen.iter().all(|(_, elapsed)| !elapsed.is_zero()));
}
