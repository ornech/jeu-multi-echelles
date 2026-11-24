//! PROVISIONAL(g1-storage): only the loopback address and the database g1_bench are accepted
//! (BS-T05, BS-T06, BS-I5, BS-I6, plan P10).
use g1_storage::target::{Target, TargetError, validate};

const SECRET: &str = "s3cr3t-pw";

/// Scheme kept apart: no URL with a password may be written in full in a file of the repository (BS-T04).
const SCHEME: &str = "postgres://";

fn refused(url: &str) -> TargetError {
    validate(url).expect_err(url)
}

#[test]
fn a_loopback_url_on_g1_bench_is_accepted() {
    let t = validate(&format!(
        "{SCHEME}postgres:{SECRET}@127.0.0.1:55432/g1_bench"
    ))
    .unwrap();
    assert_eq!(
        (t.host.as_str(), t.port, t.database.as_str()),
        ("127.0.0.1", 55432, "g1_bench")
    );
    assert_eq!(
        validate("postgresql://u@localhost/g1_bench").unwrap().port,
        5432
    );
    assert_eq!(
        validate(&format!("{SCHEME}u:{SECRET}@[::1]:5433/g1_bench"))
            .unwrap()
            .host,
        "::1"
    );
    assert_eq!(
        validate("postgres://u@127.1.2.3/g1_bench").unwrap().host,
        "127.1.2.3"
    );
}

#[test]
fn an_address_outside_the_loopback_is_refused_with_its_reason() {
    for url in [
        format!("{SCHEME}u:{SECRET}@10.0.0.5:5432/g1_bench"),
        format!("{SCHEME}u:{SECRET}@db.example.org/g1_bench"),
        format!("{SCHEME}u:{SECRET}@0.0.0.0/g1_bench"),
        format!("{SCHEME}u:{SECRET}@[2001:db8::1]/g1_bench"),
        format!("{SCHEME}u:{SECRET}@localhost.example.org/g1_bench"),
    ] {
        let err = refused(&url);
        assert!(matches!(err, TargetError::NotLoopback { .. }), "{err}");
        assert!(err.to_string().contains("loopback"), "{err}");
    }
}

#[test]
fn a_host_hidden_behind_the_user_part_or_a_query_is_not_trusted() {
    // The host is what follows the last '@': 127.0.0.1 here is a user name.
    let err = refused("postgres://127.0.0.1@evil.example.org/g1_bench");
    assert!(matches!(err, TargetError::NotLoopback { .. }), "{err}");
    // A query string can override the host (libpq): none is accepted.
    let err = refused("postgres://u@127.0.0.1/g1_bench?host=evil.example.org");
    assert!(matches!(err, TargetError::QueryNotAccepted), "{err}");
    // Several hosts and sockets are not a single loopback address.
    assert!(matches!(
        refused("postgres://u@127.0.0.1,10.0.0.5/g1_bench"),
        TargetError::NotLoopback { .. }
    ));
    assert!(matches!(
        refused("postgres://u@%2Fvar%2Frun%2Fpostgresql/g1_bench"),
        TargetError::NotLoopback { .. }
    ));
}

#[test]
fn a_database_other_than_g1_bench_is_refused_with_its_reason() {
    for db in [
        "production",
        "postgres",
        "G1_BENCH",
        "g1_bench2",
        "g1_bench/x",
        "",
    ] {
        let err = refused(&format!("{SCHEME}u:{SECRET}@127.0.0.1:5432/{db}"));
        assert!(
            matches!(err, TargetError::WrongDatabase { .. }),
            "{db}: {err}"
        );
        assert!(err.to_string().contains("g1_bench"), "{err}");
    }
    assert!(matches!(
        refused("postgres://u@127.0.0.1:5432"),
        TargetError::WrongDatabase { .. }
    ));
}

#[test]
fn a_malformed_url_is_refused() {
    for url in [
        "",
        "mysql://u@127.0.0.1/g1_bench",
        "127.0.0.1/g1_bench",
        "postgres://",
        "postgres:///g1_bench",
        "postgres://u@127.0.0.1:notaport/g1_bench",
        "postgres://u@127.0.0.1:99999/g1_bench",
    ] {
        assert!(validate(url).is_err(), "{url}");
    }
}

#[test]
fn no_message_and_no_debug_output_ever_carries_the_password() {
    let urls = [
        format!("{SCHEME}u:{SECRET}@10.0.0.5:5432/g1_bench"),
        format!("{SCHEME}u:{SECRET}@127.0.0.1:5432/production"),
        format!("{SCHEME}u:{SECRET}@127.0.0.1:{SECRET}/g1_bench"),
        format!("{SCHEME}u:{SECRET}@127.0.0.1/g1_bench?host=x"),
        format!("{SCHEME}u:{SECRET}"),
        format!("{SCHEME}{SECRET}@@10.0.0.5/g1_bench"),
        format!("mysql://u:{SECRET}@127.0.0.1/g1_bench"),
        format!("{SCHEME}u:{SECRET}@127.0.0.1/g1_bench"),
    ];
    for url in urls {
        match validate(&url) {
            Ok(t) => assert!(!format!("{t:?}").contains(SECRET), "debug of {t:?}"),
            Err(e) => {
                assert!(!e.to_string().contains(SECRET), "display: {e}");
                assert!(!format!("{e:?}").contains(SECRET), "debug: {e:?}");
            }
        }
    }
    let _: fn(&str) -> Result<Target, TargetError> = validate;
}
