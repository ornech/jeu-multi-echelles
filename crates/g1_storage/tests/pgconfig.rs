//! PROVISIONAL(g1-storage): the connection file and its guards (BS-T05, BS-T06, BS-I5, BS-I6): mode 0600
//! required, file present, loopback host only, database g1_bench only, password never printed.
use g1_storage::pgconfig::{PgConfig, PgConfigError, default_path};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

const SECRET: &str = "s3cr3t-pw";

fn json(host: &str, port: u16, dbname: &str) -> String {
    format!(
        r#"{{"host":"{host}","port":{port},"dbname":"{dbname}","user":"g1_bench","password":"{SECRET}"}}"#
    )
}

fn file(name: &str, text: &str, mode: u32) -> PathBuf {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("pgconfig");
    std::fs::create_dir_all(&dir).expect("scratch directory");
    let path = dir.join(name);
    let _ = std::fs::remove_file(&path);
    std::fs::write(&path, text).expect("write");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).expect("chmod");
    path
}

fn refused(name: &str, text: &str) -> PgConfigError {
    PgConfig::load(&file(name, text, 0o600)).expect_err(text)
}

#[test]
fn a_private_file_on_the_loopback_and_g1_bench_is_accepted() {
    for host in ["127.0.0.1", "localhost", "::1", "/var/run/postgresql"] {
        let c = PgConfig::load(&file("ok.cfg", &json(host, 5432, "g1_bench"), 0o600)).expect(host);
        assert_eq!((c.host(), c.port(), c.dbname()), (host, 5432, "g1_bench"));
        assert_eq!(c.user(), "g1_bench");
    }
}

#[test]
fn a_file_readable_by_others_is_refused_with_the_chmod_command() {
    for mode in [0o644, 0o640, 0o604, 0o660, 0o666, 0o700] {
        let path = file("open.cfg", &json("127.0.0.1", 5432, "g1_bench"), mode);
        let error = PgConfig::load(&path).expect_err("refused");
        assert!(
            matches!(error, PgConfigError::Permissions { .. }),
            "{error}"
        );
        let text = error.to_string();
        assert!(
            text.contains(&format!("chmod 600 {}", path.display())),
            "{text}"
        );
        assert!(!text.contains(SECRET), "{text}");
    }
}

#[test]
fn a_missing_file_names_the_expected_path() {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("pgconfig/absent.cfg");
    let _ = std::fs::remove_file(&path);
    let error = PgConfig::load(&path).expect_err("absent");
    assert!(matches!(error, PgConfigError::Missing { .. }), "{error}");
    assert!(
        error.to_string().contains(&path.display().to_string()),
        "{error}"
    );
}

#[test]
fn a_host_outside_the_loopback_is_refused_with_its_reason() {
    for host in [
        "10.0.0.5",
        "db.example.org",
        "0.0.0.0",
        "2001:db8::1",
        "localhost.example.org",
        "127.0.0.1,10.0.0.5",
        "",
        "var/run/postgresql",
    ] {
        let error = refused("host.cfg", &json(host, 5432, "g1_bench"));
        assert!(
            matches!(error, PgConfigError::NotLoopback { .. }),
            "{host}: {error}"
        );
        assert!(error.to_string().contains("loopback"), "{error}");
    }
}

#[test]
fn a_database_other_than_g1_bench_is_refused_with_its_reason() {
    for db in ["production", "postgres", "G1_BENCH", "g1_bench2", ""] {
        let error = refused("db.cfg", &json("127.0.0.1", 5432, db));
        assert!(
            matches!(error, PgConfigError::WrongDatabase { .. }),
            "{db}: {error}"
        );
        assert!(error.to_string().contains("g1_bench"), "{error}");
    }
}

#[test]
fn a_malformed_file_is_refused() {
    for text in [
        "",
        "not json",
        "[]",
        r#"{"host":"127.0.0.1","port":5432,"dbname":"g1_bench","user":"u"}"#,
        r#"{"host":"127.0.0.1","port":"5432","dbname":"g1_bench","user":"u","password":"p"}"#,
        r#"{"host":"127.0.0.1","port":99999,"dbname":"g1_bench","user":"u","password":"p"}"#,
        r#"{"host":"127.0.0.1","port":5432,"dbname":"g1_bench","user":"u","password":"p","options":"-c x=y"}"#,
    ] {
        let error = refused("bad.cfg", text);
        assert!(
            matches!(error, PgConfigError::Malformed(_)),
            "{text}: {error}"
        );
    }
}

#[test]
fn no_message_and_no_debug_output_ever_carries_the_password() {
    let texts = [
        json("10.0.0.5", 5432, "g1_bench"),
        json("127.0.0.1", 5432, "production"),
        json("127.0.0.1", 5432, "g1_bench"),
        format!(r#"{{"password":"{SECRET}","extra":1}}"#),
        format!(r#"{{"password":"{SECRET}""#),
    ];
    for text in texts {
        match PgConfig::load(&file("secret.cfg", &text, 0o600)) {
            Ok(c) => assert!(!format!("{c:?}").contains(SECRET), "{c:?}"),
            Err(e) => {
                assert!(!e.to_string().contains(SECRET), "{e}");
                assert!(!format!("{e:?}").contains(SECRET), "{e:?}");
            }
        }
    }
    let open = file(
        "secret-open.cfg",
        &json("127.0.0.1", 5432, "g1_bench"),
        0o644,
    );
    let error = PgConfig::load(&open).expect_err("refused");
    assert!(!format!("{error} {error:?}").contains(SECRET));
}

#[test]
fn the_default_path_follows_xdg_then_the_home_directory() {
    assert_eq!(
        default_path(Some("/x/cfg"), Some("/home/u")),
        Some(PathBuf::from("/x/cfg/sillage/g1-storage.json"))
    );
    assert_eq!(
        default_path(None, Some("/home/u")),
        Some(PathBuf::from("/home/u/.config/sillage/g1-storage.json"))
    );
    assert_eq!(
        default_path(Some(""), Some("/home/u")),
        Some(PathBuf::from("/home/u/.config/sillage/g1-storage.json"))
    );
    assert_eq!(default_path(None, None), None);
}
