//! PROVISIONAL(g1-storage): BS-T13, an unreachable database gives a clear error that names host, port
//! and database, never the secret, and no measure (plan P10, step 7). No database is needed.
use g1_storage::db::Connection;
use g1_storage::pgconfig::PgConfig;
use g1_storage::profile::Profile;
use g1_storage::runner::{Environment, run};
use std::os::unix::fs::PermissionsExt;

const SECRET: &str = "s3cr3t-never-printed";

fn config_file(name: &str, host: &str, port: u16) -> PgConfig {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(dir).expect("scratch directory");
    let path = dir.join(name);
    let text = format!(
        r#"{{"host":"{host}","port":{port},"dbname":"g1_bench","user":"bench_user","password":"{SECRET}"}}"#
    );
    std::fs::write(&path, text).expect("write config");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).expect("chmod");
    PgConfig::load(&path).unwrap_or_else(|e| panic!("{e}"))
}

fn closed_port() -> u16 {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a free port");
    let port = listener.local_addr().expect("address").port();
    drop(listener);
    port
}

fn profile() -> Profile {
    let text = std::fs::read_to_string("../../tests/g1-storage/stockage-p1.json")
        .expect("the storage profile");
    Profile::from_json(&text).expect("the profile is valid")
}

#[test]
fn an_unreachable_database_is_named_without_its_secret() {
    let port = closed_port();
    let config = config_file("connexion-closed.cfg", "127.0.0.1", port);
    let error = Connection::open(&config)
        .map(drop)
        .expect_err("no server listens")
        .to_string();
    assert!(error.contains("127.0.0.1"), "host: {error}");
    assert!(error.contains("g1_bench"), "database: {error}");
    assert!(error.contains(&port.to_string()), "port: {error}");
    assert!(!error.contains(SECRET), "secret leaked: {error}");
    assert!(!error.contains("bench_user"), "user leaked: {error}");
}

#[test]
fn a_run_against_an_unreachable_database_gives_no_report() {
    let config = config_file("connexion-run.cfg", "127.0.0.1", closed_port());
    let environment = Environment {
        short_trial: Some(10),
    };
    let error = run(&config, &profile(), &environment)
        .expect_err("no report without a database")
        .to_string();
    assert!(!error.contains(SECRET), "secret leaked: {error}");
    assert!(error.contains("g1_bench"), "database: {error}");
}

#[test]
fn a_host_outside_the_loopback_is_refused_before_any_connection() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    let path = dir.join("connexion-remote.cfg");
    std::fs::write(
        &path,
        format!(r#"{{"host":"192.0.2.1","port":5432,"dbname":"g1_bench","user":"u","password":"{SECRET}"}}"#),
    )
    .expect("write");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).expect("chmod");
    let error = PgConfig::load(&path).expect_err("refused").to_string();
    assert!(error.contains("loopback"), "{error}");
    assert!(!error.contains(SECRET), "secret leaked: {error}");
}
