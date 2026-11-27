//! Refusals that need no server, and the dependency boundary.

mod support;

use std::path::Path;
use std::process::Command;

use support::{config_file, repository, workspace};
use world_db::{Origin, PgConfig, read_world};

const PASSWORD: &str = "s3cret-word";

fn text(host: &str, extra: &str) -> String {
    format!(
        r#"{{"host":"{host}","port":1,"dbname":"d","user":"u","password":"{PASSWORD}"{extra}}}"#
    )
}

fn refused(path: &Path, code: &str) {
    let error = PgConfig::load(path).expect_err(code);
    assert_eq!(error.code(), code);
    assert!(!format!("{error} {error:?}").contains(PASSWORD));
}

// WD-T08 (section 3.5): unreadable, too open, invalid and remote configurations.
#[test]
fn bad_configurations_are_refused_without_showing_the_password() {
    let root = workspace("config");
    refused(&root.join("absent.json"), "pg_config_unreadable");
    for mode in [0o640, 0o604] {
        refused(
            &config_file(&root, &text("localhost", ""), mode),
            "pg_config_unreadable",
        );
        std::fs::remove_file(root.join("world.json")).expect("removed");
    }
    for bad in [
        "not json".to_owned(),
        "[]".to_owned(),
        format!(r#"{{"host":"localhost","password":"{PASSWORD}"}}"#),
        text("localhost", r#","other":1"#),
        text("localhost", "").replace("\"port\":1", "\"port\":0"),
    ] {
        refused(&config_file(&root, &bad, 0o600), "pg_config_invalid");
    }
    for host in ["example.org", "192.0.2.1"] {
        refused(
            &config_file(&root, &text(host, ""), 0o600),
            "pg_remote_host",
        );
    }
    for host in ["localhost", "127.0.0.1", "::1", "/var/run/postgresql"] {
        let path = config_file(&root, &text(host, ""), 0o600);
        let config = PgConfig::load(&path).expect("loopback");
        assert!(!format!("{config:?}").contains(PASSWORD));
    }
}

// WD-T08 and WD-T10: an unreachable server stops the reading; the files are not read instead.
#[test]
fn an_unreachable_server_does_not_fall_back_to_the_files() {
    let root = workspace("unreachable");
    let path = config_file(&root, &text("127.0.0.1", ""), 0o600);
    let error = read_world(&repository(), &Origin::Database(Some(path))).expect_err("no server");
    assert_eq!(error.code(), "pg_unreachable");
    assert!(!format!("{error} {error:?}").contains(PASSWORD));
    assert!(read_world(&repository(), &Origin::Files).is_ok());
}

// WD-T09 (WD-I6): neither the kernel nor the loader depends on a database client.
#[test]
fn neither_the_kernel_nor_the_loader_depends_on_a_database_client() {
    for package in ["kernel", "world"] {
        let output = Command::new(env!("CARGO"))
            .args([
                "tree",
                "--package",
                package,
                "--edges",
                "normal,build",
                "--prefix",
                "none",
            ])
            .current_dir(repository())
            .output()
            .expect("cargo tree");
        assert!(output.status.success(), "{package}");
        let tree = String::from_utf8(output.stdout).expect("text");
        assert!(tree.starts_with(package), "{package}: {tree}");
        let client = tree.lines().find(|line| {
            ["postgres", "tokio-postgres", "sqlx", "diesel"]
                .iter()
                .any(|name| line.starts_with(name))
        });
        assert_eq!(client, None, "{package}");
    }
}

// Section 3.3: with files, the sources are those of the loader.
#[test]
fn the_files_give_a_loadable_world() {
    let data = read_world(&repository(), &Origin::Files).expect("the repository");
    assert!(world::load_sources("r1", &data.sources).is_ok());
    assert!(data.time.k > 0);
}
