//! PROVISIONAL(g1-storage): splitting of a tick into INSERT batches (BS-T16, BS-I8).
use g1_storage::batching::{BatchError, TickSink, rows_per_batch, write_tick};

#[derive(Debug, PartialEq, Eq)]
enum Event {
    Begin,
    Insert(Vec<u32>),
    Commit,
}

#[derive(Default)]
struct Recorder {
    events: Vec<Event>,
    fail_on_insert: Option<usize>,
}

impl TickSink<u32> for Recorder {
    type Error = &'static str;

    fn begin(&mut self) -> Result<(), Self::Error> {
        self.events.push(Event::Begin);
        Ok(())
    }

    fn insert(&mut self, rows: &[u32]) -> Result<(), Self::Error> {
        let inserts = self
            .events
            .iter()
            .filter(|e| matches!(e, Event::Insert(_)))
            .count();
        if self.fail_on_insert == Some(inserts) {
            return Err("insert refused");
        }
        self.events.push(Event::Insert(rows.to_vec()));
        Ok(())
    }

    fn commit(&mut self) -> Result<(), Self::Error> {
        self.events.push(Event::Commit);
        Ok(())
    }
}

fn inserts(recorder: &Recorder) -> Vec<&Vec<u32>> {
    recorder
        .events
        .iter()
        .filter_map(|e| match e {
            Event::Insert(rows) => Some(rows),
            _ => None,
        })
        .collect()
}

#[test]
fn the_protocol_limit_gives_16383_rows_of_four_parameters() {
    assert_eq!(rows_per_batch(65_535), Ok(16_383));
    assert_eq!(rows_per_batch(8), Ok(2));
    assert_eq!(rows_per_batch(4), Ok(1));
}

#[test]
fn a_limit_below_one_row_is_refused() {
    assert_eq!(rows_per_batch(3), Err(BatchError::LimitTooLow(3)));
    assert_eq!(rows_per_batch(0), Err(BatchError::LimitTooLow(0)));
}

#[test]
fn a_split_tick_stays_in_one_transaction() {
    let rows: Vec<u32> = (0..10).collect();
    let mut sink = Recorder::default();
    let statements = write_tick(&mut sink, &rows, 12).expect("write");
    assert_eq!(statements, 4); // 3 rows per batch: 3 + 3 + 3 + 1
    assert_eq!(sink.events.first(), Some(&Event::Begin));
    assert_eq!(sink.events.last(), Some(&Event::Commit));
    let begins = sink.events.iter().filter(|e| **e == Event::Begin).count();
    let commits = sink.events.iter().filter(|e| **e == Event::Commit).count();
    assert_eq!((begins, commits), (1, 1));
}

#[test]
fn every_row_is_written_once_in_order_and_no_batch_exceeds_the_limit() {
    let rows: Vec<u32> = (0..10).collect();
    let mut sink = Recorder::default();
    write_tick(&mut sink, &rows, 12).expect("write");
    let batches = inserts(&sink);
    assert_eq!(
        batches,
        vec![&vec![0, 1, 2], &vec![3, 4, 5], &vec![6, 7, 8], &vec![9]]
    );
    for batch in &batches {
        assert!(batch.len() * 4 <= 12);
    }
    let flat: Vec<u32> = batches.iter().flat_map(|b| b.iter().copied()).collect();
    assert_eq!(flat, rows);
}

#[test]
fn a_tick_under_the_limit_is_one_statement() {
    let rows: Vec<u32> = (0..5).collect();
    let mut sink = Recorder::default();
    assert_eq!(write_tick(&mut sink, &rows, 65_535), Ok(1));
    assert_eq!(inserts(&sink), vec![&rows]);
}

#[test]
fn a_tick_of_exactly_one_full_batch_is_one_statement() {
    let rows: Vec<u32> = (0..3).collect();
    let mut sink = Recorder::default();
    assert_eq!(write_tick(&mut sink, &rows, 12), Ok(1));
}

#[test]
fn a_failed_insert_never_commits() {
    let rows: Vec<u32> = (0..10).collect();
    let mut sink = Recorder {
        fail_on_insert: Some(1),
        ..Recorder::default()
    };
    assert_eq!(
        write_tick(&mut sink, &rows, 12),
        Err(BatchError::Sink("insert refused"))
    );
    assert!(!sink.events.contains(&Event::Commit));
}

#[test]
fn an_empty_tick_is_refused_without_opening_a_transaction() {
    let mut sink = Recorder::default();
    assert_eq!(write_tick(&mut sink, &[], 12), Err(BatchError::EmptyTick));
    assert!(sink.events.is_empty());
}
