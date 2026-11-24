//! PROVISIONAL(g1-storage): BS-T11 (plan P9), the cross-check of the commit count against the server's
//! transaction count, without a database: the server count is a bound, not an equality.
use g1_storage::runner::{CountError, Counts};

fn counts(bench: u64, server: u64, preparation: u64) -> Counts {
    Counts {
        bench_commits: bench,
        server_transactions: server,
        preparation_statements: preparation,
    }
}

#[test]
fn a_server_count_between_the_commits_and_the_bound_is_accepted() {
    assert_eq!(counts(1000, 1000, 2000).check(1000), Ok(()));
    assert_eq!(counts(1000, 1011, 2000).check(1000), Ok(()));
    assert_eq!(counts(1000, 3000, 2000).check(1000), Ok(()));
}

#[test]
fn a_commit_skipped_by_the_bench_is_detected() {
    assert_eq!(
        counts(999, 1000, 2000).check(1000),
        Err(CountError::Announced {
            expected: 1000,
            bench: 999
        })
    );
}

#[test]
fn a_server_count_below_the_bench_count_is_detected() {
    assert_eq!(
        counts(1000, 999, 2000).check(1000),
        Err(CountError::ServerBelowBench {
            bench: 1000,
            server: 999
        })
    );
}

#[test]
fn a_server_count_above_the_bound_is_detected() {
    assert_eq!(
        counts(1000, 3001, 2000).check(1000),
        Err(CountError::ServerAboveBound {
            bound: 3000,
            server: 3001
        })
    );
}
