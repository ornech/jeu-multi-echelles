//! PROVISIONAL(g1-storage): round-trip comparison and classification of the jsonb witness (BS-T08, BS-T17).
use g1_storage::verify::{
    FactKey, Kind, Outcome, Read, Reason, Verdict, Written, classify, compare, sha256,
};

fn key(region: u64, tick: u64, sequence: u64) -> FactKey {
    FactKey {
        region,
        tick,
        sequence,
    }
}

fn written(region: u64, tick: u64, sequence: u64, bytes: &[u8]) -> Written {
    Written {
        key: key(region, tick, sequence),
        bytes: bytes.to_vec(),
        hash: sha256(bytes),
    }
}

fn read(region: u64, tick: u64, sequence: u64, bytes: &[u8]) -> Read {
    Read {
        key: key(region, tick, sequence),
        bytes: bytes.to_vec(),
    }
}

fn facts() -> (Vec<Written>, Vec<Read>) {
    (
        vec![
            written(0, 1, 0, b"{\"a\":1}"),
            written(0, 1, 1, b"{\"b\":2}"),
            written(1, 1, 0, b"{\"c\":3}"),
        ],
        vec![
            read(0, 1, 0, b"{\"a\":1}"),
            read(0, 1, 1, b"{\"b\":2}"),
            read(1, 1, 0, b"{\"c\":3}"),
        ],
    )
}

#[test]
fn sha256_matches_the_standard_vector() {
    let hex: String = sha256(b"abc").iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(
        hex,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn identical_bytes_pass() {
    let (w, r) = facts();
    assert_eq!(compare(&w, &r), Outcome::Passed);
}

#[test]
fn one_differing_byte_fails_and_names_the_first_differing_fact() {
    let (w, mut r) = facts();
    r[1].bytes[2] = b'X';
    r[2].bytes[2] = b'Y'; // a later difference never replaces the first one
    assert_eq!(
        compare(&w, &r),
        Outcome::Failed {
            first: key(0, 1, 1),
            reason: Reason::BytesDiffer
        }
    );
}

#[test]
fn a_difference_in_the_very_first_fact_is_found() {
    let (w, mut r) = facts();
    r[0].bytes.push(b' ');
    assert_eq!(
        compare(&w, &r),
        Outcome::Failed {
            first: key(0, 1, 0),
            reason: Reason::BytesDiffer
        }
    );
}

#[test]
fn a_missing_fact_fails_and_names_it() {
    let (w, mut r) = facts();
    r.pop();
    assert_eq!(
        compare(&w, &r),
        Outcome::Failed {
            first: key(1, 1, 0),
            reason: Reason::Missing
        }
    );
}

#[test]
fn an_extra_fact_fails_and_names_it() {
    let (w, mut r) = facts();
    r.push(read(1, 1, 1, b"{}"));
    assert_eq!(
        compare(&w, &r),
        Outcome::Failed {
            first: key(1, 1, 1),
            reason: Reason::Unexpected
        }
    );
}

#[test]
fn a_fact_read_under_another_key_fails() {
    let (w, mut r) = facts();
    r.swap(0, 1);
    assert_eq!(
        compare(&w, &r),
        Outcome::Failed {
            first: key(0, 1, 0),
            reason: Reason::KeyDiffers
        }
    );
}

#[test]
fn identical_bytes_with_a_wrong_expected_hash_fail_on_the_hash() {
    let (mut w, r) = facts();
    w[2].hash = sha256(b"something else");
    assert_eq!(
        compare(&w, &r),
        Outcome::Failed {
            first: key(1, 1, 0),
            reason: Reason::HashDiffers
        }
    );
}

#[test]
fn a_grid_combination_that_differs_stays_a_failure() {
    let failed = Outcome::Failed {
        first: key(0, 1, 1),
        reason: Reason::BytesDiffer,
    };
    assert_eq!(
        classify(Kind::Grid, failed),
        Verdict::Failed {
            first: key(0, 1, 1),
            reason: Reason::BytesDiffer
        }
    );
    assert_eq!(classify(Kind::Grid, Outcome::Passed), Verdict::Passed);
}

#[test]
fn a_witness_that_differs_is_an_expected_gap_not_a_failure() {
    let failed = Outcome::Failed {
        first: key(0, 1, 1),
        reason: Reason::BytesDiffer,
    };
    assert_eq!(
        classify(Kind::JsonbWitness, failed),
        Verdict::ExpectedGap {
            first: key(0, 1, 1)
        }
    );
}

#[test]
fn a_witness_that_is_identical_is_reported_as_expected_gap_absent() {
    assert_eq!(
        classify(Kind::JsonbWitness, Outcome::Passed),
        Verdict::ExpectedGapAbsent
    );
}

#[test]
fn only_a_passed_grid_combination_enters_the_medians() {
    let failed = Outcome::Failed {
        first: key(0, 0, 0),
        reason: Reason::Missing,
    };
    assert!(classify(Kind::Grid, Outcome::Passed).counts_in_medians());
    assert!(!classify(Kind::Grid, failed).counts_in_medians());
    assert!(!classify(Kind::JsonbWitness, failed).counts_in_medians());
    assert!(!classify(Kind::JsonbWitness, Outcome::Passed).counts_in_medians());
}

#[test]
fn only_a_grid_failure_counts_as_a_round_trip_failure() {
    let failed = Outcome::Failed {
        first: key(0, 0, 0),
        reason: Reason::Missing,
    };
    assert!(classify(Kind::Grid, failed).is_round_trip_failure());
    assert!(!classify(Kind::Grid, Outcome::Passed).is_round_trip_failure());
    assert!(!classify(Kind::JsonbWitness, failed).is_round_trip_failure());
    assert!(!classify(Kind::JsonbWitness, Outcome::Passed).is_round_trip_failure());
}
