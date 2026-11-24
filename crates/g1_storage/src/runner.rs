//! PROVISIONAL(g1-storage): runs the grid, the witnesses and the round trip (plan section 3, P6 to P9) ;
//! exit: accepted decision on the durable FactLog schema. The only clock of the bench is here.
use crate::db::{Connection, DbError};
use crate::facts::{FactsError, region_digest, region_facts, region_quota, ticks_within};
use crate::grid::{
    Combination, Form, MIN_REPETITIONS, Organisation, Summary, SyncCommit, Writing, summarize,
};
use crate::pgconfig::PgConfig;
use crate::profile::Profile;
use crate::report::{CombinationResult, Database, Measures, Report, State, machine, version};
use crate::sql::Body;
use crate::storage::{Reading, resolve};
use crate::verify::{Kind, Outcome, Read, Verdict, Written, classify, compare};
use std::fmt;
use std::sync::{Arc, Barrier};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunError(pub String);

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<DbError> for RunError {
    fn from(error: DbError) -> Self {
        RunError(error.0)
    }
}

impl From<FactsError> for RunError {
    fn from(error: FactsError) -> Self {
        RunError(error.to_string())
    }
}

/// What the person declares about the run; nothing here is read from the database.
#[derive(Clone, Debug)]
pub struct Environment {
    /// `Some(n)`: one repetition of the grid on `n` facts, not retained.
    pub short_trial: Option<u64>,
}

/// One round trip: write the facts, read them back, compare.
#[derive(Clone, Debug)]
pub struct RoundTrip {
    pub body: Body,
    pub writing: Writing,
    pub facts: Vec<Written>,
    pub parameter_limit: u64,
    /// Index (in key order) of a fact whose first byte is altered after the read, to see the failure.
    pub tamper: Option<usize>,
}

/// Commits the bench issued and transactions the server consumed (BS-I8, plan P9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counts {
    pub bench_commits: u64,
    pub server_transactions: u64,
    /// Statements other than `COMMIT` the bench sent during the write phase, counted by the bench.
    pub preparation_statements: u64,
}

/// Why the server's transaction count does not back the bench's commit count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CountError {
    /// The bench did not issue the announced number of commits.
    Announced { expected: u64, bench: u64 },
    /// The server consumed fewer transactions than the bench committed.
    ServerBelowBench { bench: u64, server: u64 },
    /// The server consumed more than the commits plus the counted preparation statements.
    ServerAboveBound { bound: u64, server: u64 },
}

impl Counts {
    /// BS-T11 (plan P9): the bench count is the reported value and must equal the announced one; the server
    /// count is a bound, not an equality: at least the bench commits, at most the commits plus the
    /// non-`COMMIT` statements the bench counted.
    pub fn check(&self, expected: u64) -> Result<(), CountError> {
        if self.bench_commits != expected {
            return Err(CountError::Announced {
                expected,
                bench: self.bench_commits,
            });
        }
        if self.server_transactions < self.bench_commits {
            return Err(CountError::ServerBelowBench {
                bench: self.bench_commits,
                server: self.server_transactions,
            });
        }
        let bound = self.bench_commits + self.preparation_statements;
        if self.server_transactions > bound {
            return Err(CountError::ServerAboveBound {
                bound,
                server: self.server_transactions,
            });
        }
        Ok(())
    }
}

fn regions_of(facts: &[Written]) -> Vec<u64> {
    let mut regions: Vec<u64> = facts.iter().map(|f| f.key.region).collect();
    regions.sort_unstable();
    regions.dedup();
    regions
}

/// The facts split by (region, tick), in order.
fn ticks(facts: &[Written]) -> Vec<&[Written]> {
    let mut result = Vec::new();
    let mut start = 0;
    for index in 1..=facts.len() {
        if index == facts.len()
            || (facts[index].key.region, facts[index].key.tick)
                != (facts[start].key.region, facts[start].key.tick)
        {
            result.push(&facts[start..index]);
            start = index;
        }
    }
    result
}

fn sorted(facts: &[Written]) -> Vec<Written> {
    let mut facts = facts.to_vec();
    facts.sort_by_key(|f| f.key);
    facts
}

fn write_all(
    connection: &mut Connection,
    writing: Writing,
    body: Body,
    facts: &[Written],
    limit: u64,
) -> Result<(), DbError> {
    for tick in ticks(facts) {
        connection.write_tick(writing, body, tick, limit)?;
    }
    Ok(())
}

pub fn round_trip(config: &PgConfig, request: &RoundTrip) -> Result<Outcome, RunError> {
    let mut connection = Connection::open(config)?;
    let written = sorted(&request.facts);
    connection.reset_schema(
        request.body,
        Organisation::SingleTable,
        &regions_of(&written),
        false,
    )?;
    write_all(
        &mut connection,
        request.writing,
        request.body,
        &written,
        request.parameter_limit,
    )?;
    let mut read: Vec<Read> = connection.read_all(request.body)?;
    if let Some(byte) = request
        .tamper
        .and_then(|index| read.get_mut(index))
        .and_then(|r| r.bytes.first_mut())
    {
        *byte ^= 1;
    }
    Ok(compare(&written, &read))
}

pub fn write_counting(config: &PgConfig, request: &RoundTrip) -> Result<Counts, RunError> {
    let mut connection = Connection::open(config)?;
    let written = sorted(&request.facts);
    connection.reset_schema(
        request.body,
        Organisation::SingleTable,
        &regions_of(&written),
        false,
    )?;
    let before = connection.next_transaction()?;
    let others_before = connection.preparation_statements();
    write_all(
        &mut connection,
        request.writing,
        request.body,
        &written,
        request.parameter_limit,
    )?;
    let after = connection.next_transaction()?;
    Ok(Counts {
        bench_commits: connection.commits(),
        server_transactions: after - before,
        preparation_statements: connection.preparation_statements() - others_before,
    })
}

/// The facts of the profile: whole ticks, a quota per region, the same set for every combination.
fn selected_facts(profile: &Profile, target: u64) -> Result<Vec<Written>, RunError> {
    let quota = region_quota(target, profile.params.regions).max(1);
    let mut all = Vec::new();
    for region in 1..=profile.params.regions {
        let facts = region_facts(&profile.params, region)?;
        let kept = ticks_within(&facts, quota);
        all.extend_from_slice(&facts[..kept]);
    }
    Ok(all)
}

/// Per region: number of facts kept and digest of those facts; used to compare two runs (BS-T14).
pub fn stored_digests(
    config: &PgConfig,
    profile: &Profile,
    target: u64,
) -> Result<Vec<(u64, [u8; 32], usize)>, RunError> {
    let facts = selected_facts(profile, target)?;
    let mut connection = Connection::open(config)?;
    connection.reset_schema(
        Body::Bytea,
        Organisation::SingleTable,
        &regions_of(&facts),
        false,
    )?;
    write_all(
        &mut connection,
        Writing::CopyPerTick,
        Body::Bytea,
        &facts,
        profile.insert_parameter_limit,
    )?;
    let read = connection.read_all(Body::Bytea)?;
    let mut digests = Vec::new();
    for region in regions_of(&facts) {
        let stored: Vec<Written> = read
            .iter()
            .filter(|r| r.key.region == region)
            .map(|r| Written {
                key: r.key,
                bytes: r.bytes.clone(),
                hash: crate::verify::sha256(&r.bytes),
            })
            .collect();
        digests.push((region, region_digest(&stored), stored.len()));
    }
    Ok(digests)
}

struct Execution {
    elapsed_ns: u64,
    tick_ns: Vec<u64>,
    outcome: Outcome,
    table_bytes: u64,
    index_bytes: u64,
}

fn execute(
    config: &PgConfig,
    profile: &Profile,
    combination: &Combination,
    facts: &[Written],
    autovacuum: bool,
) -> Result<Execution, RunError> {
    let body = Body::from(combination.form);
    let regions = regions_of(facts);
    let mut control = Connection::open(config)?;
    control.reset_schema(body, combination.organisation, &regions, autovacuum)?;
    let threads = combination.parallel_regions.max(1) as usize;
    let mut shares: Vec<Vec<Written>> = vec![Vec::new(); threads];
    for fact in facts {
        shares[(fact.key.region as usize - 1) % threads].push(fact.clone());
    }
    let barrier = Arc::new(Barrier::new(threads + 1));
    let on = combination.synchronous_commit == SyncCommit::On;
    let (limit, writing) = (profile.insert_parameter_limit, combination.writing);
    let handles: Vec<_> = shares
        .into_iter()
        .map(|share| {
            let (barrier, config) = (Arc::clone(&barrier), config.clone());
            std::thread::spawn(move || -> Result<Vec<u64>, DbError> {
                let opened = Connection::open(&config).and_then(|mut c| {
                    c.set_synchronous_commit(on)?;
                    Ok(c)
                });
                barrier.wait();
                let mut connection = opened?;
                let mut durations = Vec::new();
                for tick in ticks(&share) {
                    let start = Instant::now();
                    connection.write_tick(writing, body, tick, limit)?;
                    durations.push(start.elapsed().as_nanos() as u64);
                }
                Ok(durations)
            })
        })
        .collect();
    barrier.wait();
    let start = Instant::now();
    let mut tick_ns = Vec::new();
    let mut failure = None;
    for handle in handles {
        match handle.join() {
            Ok(Ok(durations)) => tick_ns.extend(durations),
            Ok(Err(error)) => failure = Some(RunError::from(error)),
            Err(_) => failure = Some(RunError("a writing thread panicked".to_string())),
        }
    }
    let elapsed_ns = start.elapsed().as_nanos() as u64;
    if let Some(error) = failure {
        return Err(error);
    }
    let (table_bytes, index_bytes) = control.sizes()?;
    let read = control.read_all(body)?;
    Ok(Execution {
        elapsed_ns: elapsed_ns.max(1),
        tick_ns,
        outcome: compare(&sorted(facts), &read),
        table_bytes,
        index_bytes,
    })
}

fn summary(samples: &[u64]) -> Result<Summary, RunError> {
    if samples.len() >= MIN_REPETITIONS {
        return summarize(samples).map_err(|e| RunError(e.to_string()));
    }
    // A short trial has one repetition: median, minimum and maximum are that sample.
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    Ok(Summary {
        median: sorted[sorted.len() / 2],
        min: sorted[0],
        max: sorted[sorted.len() - 1],
    })
}

fn median(values: &mut [u64]) -> u64 {
    values.sort_unstable();
    values[values.len() / 2]
}

fn measure(
    config: &PgConfig,
    profile: &Profile,
    combination: Combination,
    facts: &[Written],
    repetitions: u64,
    autovacuum: bool,
) -> Result<CombinationResult, RunError> {
    let (mut throughput, mut medians, mut maxima) = (Vec::new(), Vec::new(), Vec::new());
    let (mut table, mut index) = (0, 0);
    for _ in 0..repetitions {
        let run = execute(config, profile, &combination, facts, autovacuum)?;
        if let Verdict::Failed { first, reason } = classify(Kind::Grid, run.outcome) {
            return Ok(CombinationResult {
                combination,
                repetitions,
                state: State::Failed { first, reason },
            });
        }
        let mut ticks = run.tick_ns;
        throughput.push(facts.len() as u64 * 1_000_000_000 / run.elapsed_ns);
        maxima.push(ticks.iter().copied().max().unwrap_or(0));
        medians.push(median(&mut ticks));
        (table, index) = (run.table_bytes, run.index_bytes);
    }
    let per_million = |bytes: u64| (u128::from(bytes) * 1_000_000 / facts.len() as u128) as u64;
    Ok(CombinationResult {
        combination,
        repetitions,
        state: State::Retained(Measures {
            throughput: summary(&throughput)?,
            tick_median_ns: summary(&medians)?,
            tick_max_ns: summary(&maxima)?,
            table_bytes_per_million: per_million(table),
            index_bytes_per_million: per_million(index),
        }),
    })
}

/// Runs the whole grid, the jsonb witness and the autovacuum witness; no report without a database.
pub fn run(
    config: &PgConfig,
    profile: &Profile,
    environment: &Environment,
) -> Result<Report, RunError> {
    run_observed(config, profile, environment, &mut |_, _| {})
}

/// `run`, telling `observe` the wall-clock duration of each grid combination once it is done.
pub fn run_observed(
    config: &PgConfig,
    profile: &Profile,
    environment: &Environment,
    observe: &mut dyn FnMut(&Combination, Duration),
) -> Result<Report, RunError> {
    let mut control = Connection::open(config)?;
    let server_version = control.server_version()?;
    let settings = control.settings()?;
    let target = environment.short_trial.unwrap_or(profile.facts_target);
    let facts = selected_facts(profile, target)?;
    let repetitions = if environment.short_trial.is_some() {
        1
    } else {
        profile.repetitions
    };
    let mut combinations = Vec::new();
    for combination in profile.grid.combinations() {
        let start = Instant::now();
        let result = measure(config, profile, combination, &facts, repetitions, false)?;
        observe(&combination, start.elapsed());
        combinations.push(result);
    }
    let witness_run = round_trip(
        config,
        &RoundTrip {
            body: Body::Jsonb,
            writing: Writing::MultiRowInsertPerTick,
            facts: facts.clone(),
            parameter_limit: profile.insert_parameter_limit,
            tamper: None,
        },
    )?;
    let witness_combination = Combination {
        form: Form::Bytea,
        organisation: Organisation::SingleTable,
        writing: Writing::CopyPerTick,
        synchronous_commit: SyncCommit::On,
        parallel_regions: 16.min(profile.params.regions),
    };
    let autovacuum_witness = measure(
        config,
        profile,
        witness_combination,
        &facts,
        repetitions,
        true,
    )?;
    Ok(Report {
        profile: profile.raw.clone(),
        machine: machine(),
        version: version(),
        database: Database {
            server_version,
            settings,
        },
        storage: resolve(&profile.storage_declared, &Reading::default()),
        copy_format: profile.copy_format.clone(),
        facts_written: facts.len() as u64,
        combinations,
        witness: classify(Kind::JsonbWitness, witness_run),
        autovacuum_witness,
    })
}
