//! PROVISIONAL(g1-storage): the 72-combination grid of measure M12 and the summary of its
//! repetitions (BS-T09) ; exit: accepted decision on the durable FactLog schema.
use serde_json::Value;
use std::collections::HashSet;
use std::fmt;
use std::hash::Hash;

/// Number of combinations the grid must give (spec banc-g1-stockage, section 4).
pub const COMBINATIONS: usize = 72;
/// Fewest repetitions of one combination (spec banc-g1-stockage, Q4).
pub const MIN_REPETITIONS: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridError(pub String);

impl fmt::Display for GridError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

macro_rules! named_enum {
    ($(#[$meta:meta])* $name:ident { $($variant:ident => $text:expr),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $name { $($variant),+ }

        impl $name {
            pub fn name(self) -> &'static str {
                match self { $(Self::$variant => $text),+ }
            }

            pub fn from_name(name: &str) -> Option<Self> {
                match name { $($text => Some(Self::$variant),)+ _ => None }
            }
        }
    };
}

named_enum!(
    /// Form of the fact in the database.
    Form { Bytea => "bytea", Json => "json" }
);
named_enum!(
    /// One table for every region, or one partition per region.
    Organisation { SingleTable => "single_table", PartitionedByRegion => "partitioned_by_region" }
);
named_enum!(
    /// How the facts reach the database.
    Writing {
        TransactionPerFact => "transaction_per_fact",
        MultiRowInsertPerTick => "multi_row_insert_per_tick",
        CopyPerTick => "copy_per_tick",
    }
);
named_enum!(
    /// Value of `synchronous_commit` for the run.
    SyncCommit { On => "on", Off => "off" }
);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Combination {
    pub form: Form,
    pub organisation: Organisation,
    pub writing: Writing,
    pub synchronous_commit: SyncCommit,
    pub parallel_regions: u64,
}

/// The value lists of the grid, as read from the profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridSpec {
    pub forms: Vec<Form>,
    pub organisations: Vec<Organisation>,
    pub writings: Vec<Writing>,
    pub synchronous_commit: Vec<SyncCommit>,
    pub parallel_regions: Vec<u64>,
}

fn list<'a>(value: &'a Value, key: &str) -> Result<&'a Vec<Value>, GridError> {
    value
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| GridError(format!("grid: `{key}` must be a list")))
}

fn named<T: Copy + Eq + Hash>(
    value: &Value,
    key: &str,
    from_name: fn(&str) -> Option<T>,
) -> Result<Vec<T>, GridError> {
    let mut out = Vec::new();
    for item in list(value, key)? {
        let text = item
            .as_str()
            .ok_or_else(|| GridError(format!("grid: `{key}` holds a value that is not a name")))?;
        out.push(
            from_name(text)
                .ok_or_else(|| GridError(format!("grid: `{key}` does not accept `{text}`")))?,
        );
    }
    no_duplicate(key, &out)?;
    Ok(out)
}

fn no_duplicate<T: Eq + Hash>(key: &str, values: &[T]) -> Result<(), GridError> {
    if values.iter().collect::<HashSet<_>>().len() == values.len() {
        Ok(())
    } else {
        Err(GridError(format!("grid: `{key}` holds a value twice")))
    }
}

impl GridSpec {
    pub fn from_json(value: &Value) -> Result<GridSpec, GridError> {
        let mut parallel_regions = Vec::new();
        for item in list(value, "parallel_regions")? {
            let n = item.as_u64().filter(|n| *n > 0).ok_or_else(|| {
                GridError("grid: `parallel_regions` holds a value that is not positive".into())
            })?;
            parallel_regions.push(n);
        }
        no_duplicate("parallel_regions", &parallel_regions)?;
        let spec = GridSpec {
            forms: named(value, "forms", Form::from_name)?,
            organisations: named(value, "organisations", Organisation::from_name)?,
            writings: named(value, "writings", Writing::from_name)?,
            synchronous_commit: named(value, "synchronous_commit", SyncCommit::from_name)?,
            parallel_regions,
        };
        let count = spec.combinations().len();
        if count != COMBINATIONS {
            return Err(GridError(format!(
                "grid: {count} combinations, {COMBINATIONS} required"
            )));
        }
        Ok(spec)
    }

    /// Every combination, in a fixed order: form, organisation, writing, then `synchronous_commit`
    /// (as listed: `on` is measured before `off`), then the number of parallel regions.
    pub fn combinations(&self) -> Vec<Combination> {
        let mut all = Vec::new();
        for &form in &self.forms {
            for &organisation in &self.organisations {
                for &writing in &self.writings {
                    for &synchronous_commit in &self.synchronous_commit {
                        for &parallel_regions in &self.parallel_regions {
                            all.push(Combination {
                                form,
                                organisation,
                                writing,
                                synchronous_commit,
                                parallel_regions,
                            });
                        }
                    }
                }
            }
        }
        all
    }
}

/// Median, minimum and maximum of the durations (ns) of one combination.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Summary {
    pub median: u64,
    pub min: u64,
    pub max: u64,
}

/// Summary of the repetitions of one combination; the median of an even count is the mean of the
/// two middle values, rounded down.
pub fn summarize(samples: &[u64]) -> Result<Summary, GridError> {
    if samples.len() < MIN_REPETITIONS {
        return Err(GridError(format!(
            "{} repetition(s), {MIN_REPETITIONS} at least required",
            samples.len()
        )));
    }
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    let n = sorted.len();
    let median = if n % 2 == 1 {
        sorted[n / 2]
    } else {
        sorted[n / 2 - 1] + (sorted[n / 2] - sorted[n / 2 - 1]) / 2
    };
    Ok(Summary {
        median,
        min: sorted[0],
        max: sorted[n - 1],
    })
}
