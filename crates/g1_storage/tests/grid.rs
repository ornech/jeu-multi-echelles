//! PROVISIONAL(g1-storage): the 72-combination grid and its summaries (BS-T09).
use g1_storage::grid::{
    Combination, Form, GridSpec, MIN_REPETITIONS, Organisation, SyncCommit, Writing, summarize,
};
use serde_json::json;
use std::collections::HashSet;

fn spec() -> GridSpec {
    GridSpec::from_json(&json!({
        "forms": ["bytea", "json"],
        "organisations": ["single_table", "partitioned_by_region"],
        "writings": ["transaction_per_fact", "multi_row_insert_per_tick", "copy_per_tick"],
        "synchronous_commit": ["on", "off"],
        "parallel_regions": [1, 4, 16]
    }))
    .expect("valid grid")
}

fn count(all: &[Combination], keep: impl Fn(&Combination) -> bool) -> usize {
    all.iter().filter(|c| keep(c)).count()
}

#[test]
fn the_grid_has_72_distinct_combinations() {
    let all = spec().combinations();
    assert_eq!(all.len(), 72);
    assert_eq!(all.iter().collect::<HashSet<_>>().len(), 72);
}

#[test]
fn every_value_of_every_parameter_is_crossed_with_all_the_others() {
    let all = spec().combinations();
    assert_eq!(count(&all, |c| c.form == Form::Bytea), 36);
    assert_eq!(count(&all, |c| c.form == Form::Json), 36);
    assert_eq!(
        count(&all, |c| c.organisation == Organisation::SingleTable),
        36
    );
    assert_eq!(count(&all, |c| c.writing == Writing::CopyPerTick), 24);
    assert_eq!(count(&all, |c| c.synchronous_commit == SyncCommit::Off), 36);
    assert_eq!(count(&all, |c| c.parallel_regions == 16), 24);
}

#[test]
fn the_order_is_fixed_and_synchronous_commit_on_is_measured_before_off() {
    let all = spec().combinations();
    let first = &all[0];
    assert_eq!(
        (first.form, first.organisation, first.writing),
        (
            Form::Bytea,
            Organisation::SingleTable,
            Writing::TransactionPerFact
        )
    );
    assert_eq!(
        (first.synchronous_commit, first.parallel_regions),
        (SyncCommit::On, 1)
    );
    let last = &all[71];
    assert_eq!(
        (last.form, last.organisation, last.writing),
        (
            Form::Json,
            Organisation::PartitionedByRegion,
            Writing::CopyPerTick
        )
    );
    assert_eq!(
        (last.synchronous_commit, last.parallel_regions),
        (SyncCommit::Off, 16)
    );
    // Same four other parameters, `on` comes right before `off`.
    assert_eq!(all[0].synchronous_commit, SyncCommit::On);
    assert_eq!(all[3].synchronous_commit, SyncCommit::Off);
    assert_eq!(all[0].parallel_regions, all[3].parallel_regions);
    assert_eq!(all, spec().combinations(), "same input, same order");
}

#[test]
fn every_name_round_trips() {
    for c in spec().combinations() {
        assert_eq!(Form::from_name(c.form.name()), Some(c.form));
        assert_eq!(
            Organisation::from_name(c.organisation.name()),
            Some(c.organisation)
        );
        assert_eq!(Writing::from_name(c.writing.name()), Some(c.writing));
        assert_eq!(
            SyncCommit::from_name(c.synchronous_commit.name()),
            Some(c.synchronous_commit)
        );
    }
    assert_eq!(
        Form::from_name("jsonb"),
        None,
        "the jsonb witness is outside the grid"
    );
}

#[test]
fn a_summary_carries_median_minimum_and_maximum() {
    let s = summarize(&[30, 10, 20]).expect("3 samples");
    assert_eq!((s.median, s.min, s.max), (20, 10, 30));
    let s = summarize(&[10, 20, 30, 40]).expect("4 samples");
    assert_eq!(
        (s.median, s.min, s.max),
        (25, 10, 40),
        "even count: mean of the two middle values"
    );
}

#[test]
fn fewer_than_three_repetitions_give_no_summary() {
    assert_eq!(MIN_REPETITIONS, 3);
    assert!(summarize(&[]).is_err());
    assert!(summarize(&[1, 2]).is_err());
    assert!(summarize(&[1, 2, 3]).is_ok());
}

#[test]
fn a_grid_that_does_not_give_72_combinations_is_refused() {
    let mut value = json!({
        "forms": ["bytea", "json"],
        "organisations": ["single_table", "partitioned_by_region"],
        "writings": ["transaction_per_fact", "multi_row_insert_per_tick", "copy_per_tick"],
        "synchronous_commit": ["on", "off"],
        "parallel_regions": [1, 4, 16, 32]
    });
    let err = GridSpec::from_json(&value).expect_err("96 combinations");
    assert!(err.to_string().contains("72"), "{err}");
    value["parallel_regions"] = json!([1, 4, 4]);
    let err = GridSpec::from_json(&value).expect_err("duplicate value");
    assert!(err.to_string().contains("parallel_regions"), "{err}");
    value["parallel_regions"] = json!([1, 4, 16]);
    value["forms"] = json!(["bytea", "jsonb"]);
    let err = GridSpec::from_json(&value).expect_err("jsonb is not a grid form");
    assert!(err.to_string().contains("jsonb"), "{err}");
    value["forms"] = json!(["bytea", "json"]);
    value["writings"] = json!(["transaction_per_fact", "multi_row_insert_per_tick"]);
    assert!(GridSpec::from_json(&value).is_err(), "48 combinations");
}
