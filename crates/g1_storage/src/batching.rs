//! PROVISIONAL(g1-storage): splitting of a tick into INSERT batches under the protocol parameter
//! limit, all in one transaction (BS-T16, BS-I8) ; exit: accepted decision on the durable FactLog schema.
use crate::sql::COLUMNS;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BatchError<E> {
    /// The parameter limit cannot hold one row.
    LimitTooLow(u64),
    /// A tick has at least one fact.
    EmptyTick,
    /// The sink (the database) refused a step; the transaction is not committed.
    Sink(E),
}

impl<E: fmt::Display> fmt::Display for BatchError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BatchError::LimitTooLow(limit) => {
                write!(
                    f,
                    "parameter limit {limit} cannot hold one row of {COLUMNS}"
                )
            }
            BatchError::EmptyTick => f.write_str("a tick has at least one fact"),
            BatchError::Sink(error) => write!(f, "{error}"),
        }
    }
}

/// Where a tick is written: one transaction, any number of `INSERT`s.
pub trait TickSink<T> {
    type Error;
    fn begin(&mut self) -> Result<(), Self::Error>;
    fn insert(&mut self, rows: &[T]) -> Result<(), Self::Error>;
    fn commit(&mut self) -> Result<(), Self::Error>;
}

/// Rows of one `INSERT` under a limit of bound parameters.
pub fn rows_per_batch(limit: u64) -> Result<usize, BatchError<std::convert::Infallible>> {
    let rows = limit / COLUMNS as u64;
    if rows == 0 {
        return Err(BatchError::LimitTooLow(limit));
    }
    Ok(rows as usize)
}

/// Writes a whole tick in one transaction; returns the number of `INSERT` statements.
pub fn write_tick<T, S: TickSink<T>>(
    sink: &mut S,
    rows: &[T],
    limit: u64,
) -> Result<usize, BatchError<S::Error>> {
    let per_batch = match rows_per_batch(limit) {
        Ok(per_batch) => per_batch,
        Err(BatchError::LimitTooLow(limit)) => return Err(BatchError::LimitTooLow(limit)),
        Err(_) => unreachable!("rows_per_batch only refuses a low limit"),
    };
    if rows.is_empty() {
        return Err(BatchError::EmptyTick);
    }
    sink.begin().map_err(BatchError::Sink)?;
    let mut statements = 0;
    for batch in rows.chunks(per_batch) {
        sink.insert(batch).map_err(BatchError::Sink)?;
        statements += 1;
    }
    sink.commit().map_err(BatchError::Sink)?;
    Ok(statements)
}
