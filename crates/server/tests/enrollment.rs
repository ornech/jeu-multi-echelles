//! S12 and the `enroll` command: the enrollment file, read at start-up.

mod common;

use common::{enrolments_of, public};
use server::enrollment::{EnrollmentError, Enrollments, append, load};

fn line(account: &str, seed: u8) -> String {
    format!(
        "{{\"account\":\"{account}\",\"public_key\":\"{}\"}}",
        public(seed)
    )
}

fn known(account: &str) -> bool {
    account == "compte-test" || account == "autre"
}

#[test]
fn a_well_formed_file_maps_each_device_to_its_account() {
    let text = format!("{}\n{}\n", line("compte-test", 1), line("autre", 2));
    let e = Enrollments::parse(&text, known).expect("accepted");
    assert_eq!(e.account_of(&public(1)), Some("compte-test"));
    assert_eq!(e.account_of(&public(2)), Some("autre"));
    assert_eq!(e.account_of(&public(3)), None);
}

/// Another list of the invitations opens the door to the new ones and closes it to the others,
/// without touching the devices of the file.
#[test]
fn the_invitations_change_while_the_server_runs() {
    let mut e = Enrollments::parse(&line("compte-test", 1), known).expect("accepted");
    let invited = |seed: u8| [(public(seed), "autre".to_owned())].into_iter().collect();
    e.invite(invited(2));
    assert_eq!(e.account_of(&public(2)), Some("autre"));
    e.invite(invited(3));
    assert_eq!(e.account_of(&public(2)), None);
    assert_eq!(e.account_of(&public(3)), Some("autre"));
    assert_eq!(e.account_of(&public(1)), Some("compte-test"));
}

#[test]
fn a_malformed_line_is_refused_and_named_by_its_number() {
    let cases = [
        "not json".to_string(),
        "{\"account\":\"compte-test\"}".to_string(),
        format!(
            "{{\"account\":\"compte-test\",\"public_key\":\"{}\",\"extra\":1}}",
            public(1)
        ),
        "{\"account\":\"compte-test\",\"public_key\":\"AAAA\"}".to_string(),
        "{\"account\":\"\",\"public_key\":\"AAAA\"}".to_string(),
        String::new(),
    ];
    for bad in cases {
        let text = format!("{}\n{}\n", line("compte-test", 1), bad);
        assert_eq!(
            Enrollments::parse(&text, known),
            Err(EnrollmentError::Malformed { line: 2 }),
            "{bad:?}"
        );
    }
}

#[test]
fn an_account_unknown_to_the_world_is_refused() {
    let text = format!("{}\n{}\n", line("compte-test", 1), line("inconnu", 2));
    assert_eq!(
        Enrollments::parse(&text, known),
        Err(EnrollmentError::UnknownAccount { line: 2 })
    );
}

#[test]
fn a_key_given_twice_is_refused_even_for_one_account() {
    let text = format!("{}\n{}\n", line("compte-test", 1), line("compte-test", 1));
    assert_eq!(
        Enrollments::parse(&text, known),
        Err(EnrollmentError::DuplicateKey { line: 2 })
    );
    let text = format!("{}\n{}\n", line("compte-test", 1), line("autre", 1));
    assert_eq!(
        Enrollments::parse(&text, known),
        Err(EnrollmentError::DuplicateKey { line: 2 })
    );
}

#[test]
fn the_error_names_the_line_and_never_the_key() {
    let text = format!("{}\n{}\n", line("compte-test", 1), line("autre", 1));
    let shown = Enrollments::parse(&text, known).unwrap_err().to_string();
    assert!(shown.contains('2'));
    assert!(!shown.contains(&public(1)));
}

#[test]
fn a_missing_file_means_no_enrollment() {
    let dir = scratch("missing");
    let e = load(&dir.join("absent.jsonl"), known).expect("accepted");
    assert_eq!(e.account_of(&public(1)), None);
}

#[test]
fn enroll_appends_one_line_and_nothing_else() {
    let dir = scratch("append");
    let file = dir.join("enrolments.jsonl");
    append(&file, "compte-test", &public(1)).expect("written");
    append(&file, "autre", &public(2)).expect("written");
    let text = std::fs::read_to_string(&file).unwrap();
    assert_eq!(
        text,
        format!("{}\n{}\n", line("compte-test", 1), line("autre", 2))
    );
    let e = load(&file, known).expect("the written file is read back");
    assert_eq!(e.account_of(&public(2)), Some("autre"));
}

#[test]
fn enroll_refuses_a_key_that_is_not_a_key_and_writes_nothing() {
    let dir = scratch("badkey");
    let file = dir.join("enrolments.jsonl");
    assert!(append(&file, "compte-test", "AAAA").is_err());
    assert!(!file.exists());
}

#[test]
fn the_fixture_helper_agrees_with_the_parser() {
    assert_eq!(enrolments_of(&[("a", 1)]).account_of(&public(1)), Some("a"));
}

/// A fresh directory under the target directory: no shared state between tests.
fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("enrol-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}
