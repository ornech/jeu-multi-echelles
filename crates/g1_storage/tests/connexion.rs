//! PROVISIONAL(g1-storage): BS-T13, an unreachable database gives a clear error that names host, port
//! and database, never the secret, and no measure (plan P10, step 7). No database is needed.
use g1_storage::db::Connection;
use g1_storage::profile::Profile;
use g1_storage::runner::{Environment, run};

const SCHEME: &str = "postgres://";
const SECRET: &str = "s3cr3t-never-printed";

fn closed_port_url() -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a free port");
    let port = listener.local_addr().expect("address").port();
    drop(listener);
    format!("{SCHEME}bench_user:{SECRET}@127.0.0.1:{port}/g1_bench")
}

fn profile() -> Profile {
    let text = std::fs::read_to_string("../../tests/g1-storage/stockage-p1.json")
        .expect("the storage profile");
    Profile::from_json(&text).expect("the profile is valid")
}

#[test]
fn an_unreachable_database_is_named_without_its_secret() {
    let url = closed_port_url();
    let error = Connection::open(&url)
        .err()
        .expect("no server listens")
        .to_string();
    assert!(error.contains("127.0.0.1"), "host: {error}");
    assert!(error.contains("g1_bench"), "database: {error}");
    let port = url.rsplit(':').next().unwrap().split('/').next().unwrap();
    assert!(error.contains(port), "port: {error}");
    assert!(!error.contains(SECRET), "secret leaked: {error}");
    assert!(!error.contains("bench_user"), "user leaked: {error}");
}

#[test]
fn a_run_against_an_unreachable_database_gives_no_report() {
    let url = closed_port_url();
    let environment = Environment {
        image_label: "none".into(),
        image_digest: "none".into(),
        short_trial: Some(10),
    };
    let result = run(&url, &profile(), &environment);
    let error = result
        .expect_err("no report without a database")
        .to_string();
    assert!(!error.contains(SECRET), "secret leaked: {error}");
    assert!(error.contains("g1_bench"), "database: {error}");
}

#[test]
fn a_url_outside_the_loopback_is_refused_before_any_connection() {
    let url = format!("{SCHEME}u:{SECRET}@192.0.2.1:5432/g1_bench");
    let error = Connection::open(&url).err().expect("refused").to_string();
    assert!(error.contains("loopback"), "{error}");
    assert!(!error.contains(SECRET), "secret leaked: {error}");
}
