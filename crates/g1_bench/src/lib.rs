//! G1 bench (specs/noyau/banc-g1.md): measures the kernel and the toy world as
//! they are, never modifies them. The wall clock is read here only.
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::time::Instant;

use kernel::{
    EntityState, Fact, FactLog, Payload, ReasonId, RegionState, load_anchored, replay, state_hash,
    verify_prefix,
};
use serde_json::{Value, json};
use toy_world::{Params, Region, ToyPayload, ToyState, run_region};

/// A fault injected on purpose, to prove that the bench excludes bad runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    None,
    /// The conservation check ignores the first creation of the log.
    Conservation,
    /// The parallel result is compared with a different seed.
    Determinism,
    /// The snapshot of the first region is checked against the log of the second.
    Snapshot,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BenchError {
    InvalidProfile(String),
    Toy(String),
}

/// A load profile read from `tests/g1-bench/` (BG-I3: nothing hard-coded).
#[derive(Clone, Debug)]
pub struct Profile {
    pub raw: Value,
    pub name: String,
    pub params: Params,
    pub repetitions: u32,
    pub conservation_seeds: u64,
    pub thread_counts: Vec<usize>,
}

fn invalid(reason: &str) -> BenchError {
    BenchError::InvalidProfile(reason.into())
}

impl Profile {
    pub fn from_json(text: &str) -> Result<Profile, BenchError> {
        let raw: Value = serde_json::from_str(text).map_err(|e| invalid(&e.to_string()))?;
        let name = raw["name"].as_str().ok_or_else(|| invalid("name"))?.into();
        let params = Params::from_json(&raw["params"].to_string())
            .map_err(|e| invalid(&format!("{e:?}")))?;
        let repetitions = raw["repetitions"]
            .as_u64()
            .filter(|n| *n >= 5)
            .ok_or_else(|| invalid("repetitions below 5"))? as u32;
        let conservation_seeds = raw["conservation_seeds"]
            .as_u64()
            .filter(|n| *n >= 1)
            .ok_or_else(|| invalid("conservation_seeds"))?;
        let thread_counts: Vec<usize> = raw["thread_counts"]
            .as_array()
            .ok_or_else(|| invalid("thread_counts"))?
            .iter()
            .filter_map(|v| v.as_u64().map(|n| n as usize))
            .collect();
        if thread_counts.is_empty() || thread_counts.contains(&0) {
            return Err(invalid("thread_counts"));
        }
        Ok(Profile {
            raw,
            name,
            params,
            repetitions,
            conservation_seeds,
            thread_counts,
        })
    }
}

fn generate(params: &Params, regions: &[u64]) -> Result<Vec<Region>, BenchError> {
    regions
        .iter()
        .map(|r| run_region(params, *r).map_err(|e| BenchError::Toy(format!("{e:?}"))))
        .collect()
}

fn generate_parallel(params: &Params, threads: usize) -> Result<Vec<Region>, BenchError> {
    let ids: Vec<u64> = (1..=params.regions).collect();
    let chunk = ids.len().div_ceil(threads);
    let parts: Result<Vec<Vec<Region>>, BenchError> = std::thread::scope(|scope| {
        let handles: Vec<_> = ids
            .chunks(chunk)
            .map(|part| scope.spawn(move || generate(params, part)))
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("generation thread"))
            .collect()
    });
    Ok(parts?.into_iter().flatten().collect())
}

/// M8: the ledger balances at every checkpoint and the total of each unit
/// equals created minus destroyed, recomputed from the facts.
pub fn conserves(region: &Region, fault: Fault) -> bool {
    if region.state().ledger().check_all().is_err()
        || region
            .snapshots()
            .iter()
            .any(|s| s.state().ledger().check_all().is_err())
    {
        return false;
    }
    let mut expected: BTreeMap<&str, i128> = BTreeMap::new();
    let mut skipped = fault != Fault::Conservation;
    for fact in region.log().iter() {
        match fact.payload() {
            ToyPayload::Created { unit, amount, .. } => {
                if skipped {
                    *expected.entry(unit).or_default() += i128::from(*amount);
                }
                skipped = true;
            }
            ToyPayload::Destroyed { unit, amount, .. } => {
                *expected.entry(unit).or_default() -= i128::from(*amount);
            }
            _ => {}
        }
    }
    expected.iter().all(|(unit, total)| {
        region
            .state()
            .ledger()
            .total(unit)
            .is_ok_and(|t| i128::try_from(t) == Ok(*total))
    })
}

fn same_logs(a: &[Region], b: &[Region]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(x, y)| {
            x.log().len() == y.log().len()
                && x.log()
                    .iter()
                    .zip(y.log().iter())
                    .all(|(f, g)| f.canonical_bytes() == g.canonical_bytes())
        })
}

fn timed<T>(f: impl FnOnce() -> T) -> (T, u64) {
    let start = Instant::now();
    let out = f();
    (out, start.elapsed().as_nanos() as u64)
}

fn median(values: &[u64]) -> u64 {
    let mut v = values.to_vec();
    v.sort_unstable();
    v[v.len() / 2]
}

fn replay_total_median_ns(verify: &[u64], apply: &[u64]) -> Option<u64> {
    let total: Vec<u64> = verify.iter().zip(apply).map(|(v, a)| v + a).collect();
    (!total.is_empty()).then(|| median(&total))
}

fn stats(values: &[u64]) -> Value {
    let mut v = values.to_vec();
    v.sort_unstable();
    let (min, max) = (v[0], v[v.len() - 1]);
    json!({
        "median_ns": v[v.len() / 2],
        "min_ns": min,
        "max_ns": max,
        "dispersion_above_20_percent": u128::from(max - min) * 100 > 20 * u128::from(min),
    })
}

/// Applies facts in recording order, skipping checkpoints as the kernel does,
/// and returns the duration of the application alone (no chain check).
fn timed_apply(state: &mut ToyState, facts: &[Fact<ToyPayload>]) -> u64 {
    let (_, ns) = timed(|| {
        for fact in facts
            .iter()
            .filter(|f| f.payload().as_checkpoint().is_none())
        {
            let _ = state.apply(fact);
        }
    });
    ns
}

/// One replay measured on one region (M3, M4). Every duration is timed
/// directly, never by subtracting two timings. `snapshot_load_ns` is one whole
/// anchored load (`load_anchored`): authentication of the state, check of the
/// suffix chain and application of the suffix; it does not read the prefix.
/// `suffix_ns` times the application of the suffix alone, for comparison.
struct ReplayRun {
    verify_ns: u64,
    apply_ns: u64,
    snapshot_load_ns: u64,
    suffix_ns: u64,
    suffix_facts: u64,
    full_ok: bool,
    snapshot_ok: bool,
}

fn replay_region(regions: &[Region], index: usize, fault: Fault) -> ReplayRun {
    let region = &regions[index];
    let log = region.log();
    let expected = state_hash(region.state()).ok();
    let (verified, verify_ns) = timed(|| log.verify().is_ok());
    let (full, _) = timed(|| replay(ToyState::new(), log));
    let apply_ns = timed_apply(&mut ToyState::new(), log.facts());
    let full_ok = verified && full.ok().and_then(|s| state_hash(&s).ok()) == expected;
    let mut run = ReplayRun {
        verify_ns,
        apply_ns,
        snapshot_load_ns: 0,
        suffix_ns: 0,
        suffix_facts: 0,
        full_ok,
        snapshot_ok: false,
    };
    let Some(snapshot) = region.snapshots().first() else {
        return run;
    };
    let target = snapshot_target(regions, index, fault);
    let checkpoint = target
        .facts()
        .iter()
        .position(|f| f.id() == snapshot.checkpoint_id());
    run.suffix_facts = checkpoint.map_or(0, |i| (target.len() - i - 1) as u64);
    let (loaded, load_ns) = timed(|| load_anchored(snapshot, target, target.head()));
    run.snapshot_load_ns = load_ns;
    if let Some(i) = checkpoint {
        let mut state = snapshot.state().clone();
        run.suffix_ns = timed_apply(&mut state, &target.facts()[i + 1..]);
    }
    run.snapshot_ok = loaded.ok().and_then(|l| state_hash(&l.state).ok()) == expected;
    run
}

/// The log a region's first snapshot is confronted with: its own, or under
/// `Fault::Snapshot` the next region's.
fn snapshot_target(regions: &[Region], index: usize, fault: Fault) -> &FactLog<ToyPayload> {
    if fault == Fault::Snapshot {
        regions[(index + 1) % regions.len()].log()
    } else {
        regions[index].log()
    }
}

/// M11: verifies the prefix of the first snapshot of each region in `part`
/// (indices into `regions`). Returns the number of prefix facts checked and
/// whether every verification succeeded.
fn verify_prefixes(regions: &[Region], part: &[usize], fault: Fault) -> (u64, bool) {
    let mut facts = 0;
    let mut ok = true;
    for &i in part {
        let Some(snapshot) = regions[i].snapshots().first() else {
            continue;
        };
        let target = snapshot_target(regions, i, fault);
        facts += target
            .facts()
            .iter()
            .position(|f| f.id() == snapshot.checkpoint_id())
            .map_or(0, |p| p as u64);
        ok &= verify_prefix(snapshot, target).is_ok();
    }
    (facts, ok)
}

/// M11 on the caller side: one chunk of regions per thread, no state shared.
fn verify_prefixes_parallel(regions: &[Region], threads: usize, fault: Fault) -> (u64, bool) {
    let indices: Vec<usize> = (0..regions.len()).collect();
    let chunk = indices.len().div_ceil(threads).max(1);
    std::thread::scope(|scope| {
        let handles: Vec<_> = indices
            .chunks(chunk)
            .map(|part| scope.spawn(move || verify_prefixes(regions, part, fault)))
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("prefix thread"))
            .fold((0, true), |(f, ok), (g, k)| (f + g, ok && k))
    })
}

/// Result of one level: durations are kept only if M8 and M9 hold (BG-I4).
#[derive(Debug, Default)]
pub struct Level {
    pub facts: u64,
    pub exclusions: Vec<&'static str>,
    pub generation: Option<Value>,
    pub replay: Option<Value>,
    pub measures: BTreeMap<&'static str, u64>,
    /// M10: the throughput needed by the load model against the measured one.
    pub load: Option<Value>,
    /// The resource with the least headroom (compute, memory, storage or toy world).
    pub limiting: Option<&'static str>,
    /// Set when the level was not run because the memory limit would be exceeded.
    /// This is a limit of the machine, never a failure of the kernel.
    pub stopped: Option<Value>,
    pub peak_resident_bytes: Option<u64>,
}

/// Copies of a level's regions alive at once: the sequential result is kept
/// while the parallel one is built.
const COPIES_IN_MEMORY: u64 = 2;

fn kib_field(path: &str, key: &str) -> Option<u64> {
    proc_field(path, key)?
        .split_whitespace()
        .next()?
        .parse::<u64>()
        .ok()
        .map(|kib| kib * 1024)
}

/// Memory and log bytes a whole level needs, extrapolated from one region.
/// The memory figure is a lower bound: the larger of the resident-size growth
/// and the serialized size of the region.
struct Footprint {
    memory_bytes: u64,
    log_bytes: u64,
}

fn footprint(params: &Params) -> Result<Footprint, BenchError> {
    let before = kib_field("/proc/self/status", "VmRSS").unwrap_or(0);
    let region = run_region(params, 1).map_err(|e| BenchError::Toy(format!("{e:?}")))?;
    let after = kib_field("/proc/self/status", "VmRSS").unwrap_or(0);
    let log_bytes: u64 = region
        .log()
        .iter()
        .map(|f| f.canonical_bytes().map_or(0, |b| b.len() as u64))
        .sum();
    let per_region = after.saturating_sub(before).max(log_bytes);
    Ok(Footprint {
        memory_bytes: per_region * params.regions * COPIES_IN_MEMORY,
        log_bytes: log_bytes * params.regions,
    })
}

fn free_disk_bytes() -> Option<u64> {
    command("df", &["--output=avail", "-B1", "."])?
        .lines()
        .nth(1)?
        .trim()
        .parse()
        .ok()
}

fn entities_of(profile: &Profile) -> u64 {
    profile.params.regions
        * profile.raw["params"]["holders_per_region"]
            .as_u64()
            .unwrap_or(0)
}

/// M10: facts per second the load model requires at `entities`, against the
/// best parallel throughput measured. Integers only (milli-facts per second).
fn load_report(
    profile: &Profile,
    facts: u64,
    parallel: &BTreeMap<usize, Vec<u64>>,
) -> Option<Value> {
    let model = &profile.raw["load_model"];
    let per_hour = model["facts_per_entity_per_hour"].as_u64()?;
    let perception = model["perception_facts_per_fact"].as_u64()?;
    let acceleration = model["acceleration"].as_u64()?;
    let entities = entities_of(profile);
    let required_milli = u128::from(entities)
        * u128::from(per_hour)
        * u128::from(1 + perception)
        * u128::from(acceleration)
        * 1000
        / SECONDS_PER_HOUR;
    let (threads, rate) = parallel
        .iter()
        .map(|(t, v)| {
            (
                *t,
                u128::from(facts) * 1_000_000_000 / u128::from(median(v).max(1)),
            )
        })
        .max_by_key(|(_, rate)| *rate)?;
    Some(json!({
        "entities": entities,
        "perception_factor": 1 + perception,
        "acceleration": acceleration,
        "required_milli_facts_per_s": required_milli as u64,
        "measured_parallel_facts_per_s": rate as u64,
        "best_threads": threads,
        "ratio_ppm": (rate * 1_000_000_000 / required_milli.max(1)) as u64,
    }))
}

const SECONDS_PER_HOUR: u128 = 3600;

/// Names the resource with the least headroom: capacity over need, in ppm.
/// Compute counts as the toy world when a region of the reference size runs
/// markedly faster per fact than the profile's regions (cost grows with H).
fn limiting_factor(
    profile: &Profile,
    load: Option<&Value>,
    footprint: &Footprint,
    memory_limit: u64,
    sequential_ns: u64,
    facts: u64,
) -> Option<&'static str> {
    let compute = u128::from(load?["ratio_ppm"].as_u64()?);
    let memory = u128::from(memory_limit) * 1_000_000 / u128::from(footprint.memory_bytes.max(1));
    let storage = free_disk_bytes().map_or(u128::MAX, |d| {
        u128::from(d) * 1_000_000 / u128::from(footprint.log_bytes.max(1))
    });
    if compute <= memory && compute <= storage {
        let reference = profile.raw["reference_holders"].as_u64();
        let toy = reference.and_then(|h| {
            let mut raw = profile.raw["params"].clone();
            raw["holders_per_region"] = h.into();
            raw["regions"] = 1.into();
            let params = Params::from_json(&raw.to_string()).ok()?;
            let (region, ns) = timed(|| run_region(&params, 1));
            let n = region.ok()?.log().len() as u64;
            let reference_rate = u128::from(n) * 1_000_000_000 / u128::from(ns.max(1));
            let rate = u128::from(facts) * 1_000_000_000 / u128::from(sequential_ns.max(1));
            Some(rate * 100 < reference_rate * 80)
        });
        return Some(if toy == Some(true) {
            "toy_world"
        } else {
            "compute"
        });
    }
    Some(if memory <= storage {
        "memory"
    } else {
        "storage"
    })
}

pub fn run_level(profile: &Profile, fault: Fault) -> Result<Level, BenchError> {
    let params = &profile.params;
    let footprint = footprint(params)?;
    let memory_limit = profile.raw["memory_limit_bytes"]
        .as_u64()
        .or_else(|| kib_field("/proc/meminfo", "MemAvailable"))
        .unwrap_or(u64::MAX);
    if footprint.memory_bytes > memory_limit {
        return Ok(Level {
            limiting: Some("memory"),
            stopped: Some(json!({
                "reason": "memory_limit",
                "estimated_bytes": footprint.memory_bytes,
                "limit_bytes": memory_limit,
                "reached_level": null,
            })),
            peak_resident_bytes: kib_field("/proc/self/status", "VmHWM"),
            ..Level::default()
        });
    }
    let ids: Vec<u64> = (1..=params.regions).collect();
    let mut exclusions = Vec::new();
    let mut sequential = Vec::new();
    let mut parallel: BTreeMap<usize, Vec<u64>> = BTreeMap::new();
    let mut facts = 0;
    let (mut verify, mut apply, mut load, mut suffix) = (vec![], vec![], vec![], vec![]);
    let mut suffix_facts = 0;
    let mut prefix_facts = 0;
    let mut prefix_seq = Vec::new();
    let mut prefix_par: BTreeMap<usize, Vec<u64>> = BTreeMap::new();
    let mut prefix_ok = true;
    let (mut full_ok, mut snapshot_ok) = (true, true);
    let mut conservation_ok = true;
    let mut determinism_ok = true;
    for _ in 0..profile.repetitions {
        let (seq, ns) = timed(|| generate(params, &ids));
        let seq = seq?;
        sequential.push(ns);
        facts = seq.iter().map(|r| r.log().len() as u64).sum();
        conservation_ok &= seq.iter().all(|r| conserves(r, fault));
        let runs: Vec<ReplayRun> = (0..seq.len())
            .map(|i| replay_region(&seq, i, fault))
            .collect();
        verify.push(runs.iter().map(|r| r.verify_ns).sum());
        apply.push(runs.iter().map(|r| r.apply_ns).sum());
        load.push(runs.iter().map(|r| r.snapshot_load_ns).sum());
        suffix.push(runs.iter().map(|r| r.suffix_ns).sum());
        suffix_facts = runs.iter().map(|r| r.suffix_facts).sum();
        full_ok &= runs.iter().all(|r| r.full_ok);
        snapshot_ok &= runs.iter().all(|r| r.snapshot_ok);
        let all: Vec<usize> = (0..seq.len()).collect();
        let ((facts_checked, ok), ns) = timed(|| verify_prefixes(&seq, &all, fault));
        prefix_facts = facts_checked;
        prefix_ok &= ok;
        prefix_seq.push(ns);
        for &threads in &profile.thread_counts {
            let ((_, ok), ns) = timed(|| verify_prefixes_parallel(&seq, threads, fault));
            prefix_ok &= ok;
            prefix_par.entry(threads).or_default().push(ns);
        }
        for &threads in &profile.thread_counts {
            let (par, ns) = timed(|| generate_parallel(params, threads));
            parallel.entry(threads).or_default().push(ns);
            let par = par?;
            let reference = if fault == Fault::Determinism {
                generate(
                    &Params {
                        seed: params.seed + 1,
                        ..params.clone()
                    },
                    &ids,
                )?
            } else {
                Vec::new()
            };
            determinism_ok &= if fault == Fault::Determinism {
                same_logs(&reference, &par)
            } else {
                same_logs(&seq, &par)
            };
        }
    }
    for seed in 1..=profile.conservation_seeds {
        let seeded = Params {
            seed,
            ..params.clone()
        };
        conservation_ok &= generate(&seeded, &[1])?.iter().all(|r| conserves(r, fault));
    }
    if !conservation_ok {
        exclusions.push("conservation");
    }
    if !determinism_ok {
        exclusions.push("determinism");
    }
    if !full_ok {
        exclusions.push("replay");
    }
    if !snapshot_ok {
        exclusions.push("snapshot");
    }
    if !prefix_ok {
        exclusions.push("prefix");
    }
    let generation = exclusions.is_empty().then(|| {
        let by_threads: BTreeMap<String, Value> = parallel
            .iter()
            .map(|(t, v)| (t.to_string(), stats(v)))
            .collect();
        json!({ "sequential": stats(&sequential), "parallel_by_threads": by_threads })
    });
    let replay = exclusions.is_empty().then(|| {
        json!({
            "verify": stats(&verify),
            "apply": stats(&apply),
            "snapshot_load": stats(&load),
            "snapshot_suffix_apply": stats(&suffix),
            "snapshot_suffix_facts": suffix_facts,
            "prefix_verify": prefix_report(prefix_facts, &prefix_seq, &prefix_par),
        })
    });
    let mut measures = BTreeMap::new();
    if let Some(total) = replay_total_median_ns(&verify, &apply) {
        measures.insert(
            "replay_vs_generation_ppm",
            (u128::from(median(&sequential)) * 1_000_000 / u128::from(total.max(1))) as u64,
        );
    }
    let load = if exclusions.is_empty() {
        load_report(profile, facts, &parallel)
    } else {
        None
    };
    let limiting = load.as_ref().and_then(|_| {
        limiting_factor(
            profile,
            load.as_ref(),
            &footprint,
            memory_limit,
            median(&sequential),
            facts,
        )
    });
    Ok(Level {
        facts,
        exclusions,
        generation,
        replay,
        measures,
        load,
        limiting,
        stopped: None,
        peak_resident_bytes: kib_field("/proc/self/status", "VmHWM"),
    })
}

/// M11 report: durations by thread count and the speed-up at the best count,
/// in ppm of the sequential duration.
fn prefix_report(facts: u64, sequential: &[u64], parallel: &BTreeMap<usize, Vec<u64>>) -> Value {
    let by_threads: BTreeMap<String, Value> = parallel
        .iter()
        .map(|(t, v)| (t.to_string(), stats(v)))
        .collect();
    let best = parallel
        .iter()
        .map(|(t, v)| (*t, median(v)))
        .min_by_key(|(_, m)| *m);
    json!({
        "facts": facts,
        "sequential": stats(sequential),
        "parallel_by_threads": by_threads,
        "best_threads": best.map(|(t, _)| t),
        "speedup_ppm": best.map(|(_, m)| {
            u128::from(median(sequential)) * 1_000_000 / u128::from(m.max(1))
        }).map(|v| v as u64),
    })
}

/// Runs the levels in order and stops at the first one the memory cannot hold;
/// that level records the last level completed. Returns one level per profile run.
pub fn run_scale(profiles: &[Profile], fault: Fault) -> Result<Vec<Level>, BenchError> {
    let mut levels: Vec<Level> = Vec::new();
    for (i, profile) in profiles.iter().enumerate() {
        let mut level = run_level(profile, fault)?;
        let stop = level.stopped.is_some();
        if let Some(stopped) = level.stopped.as_mut() {
            stopped["reached_level"] = i
                .checked_sub(1)
                .map_or(Value::Null, |p| profiles[p].name.clone().into());
        }
        levels.push(level);
        if stop {
            break;
        }
    }
    Ok(levels)
}

fn proc_field(path: &str, key: &str) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    text.lines()
        .find(|l| l.starts_with(key))
        .and_then(|l| l.split_once(':'))
        .map(|(_, v)| v.trim().to_string())
}

fn command(program: &str, args: &[&str]) -> Option<String> {
    let out = std::process::Command::new(program)
        .args(args)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn machine() -> Value {
    let logical = std::fs::read_to_string("/proc/cpuinfo")
        .map(|t| t.lines().filter(|l| l.starts_with("processor")).count())
        .unwrap_or(0);
    json!({
        "processor": proc_field("/proc/cpuinfo", "model name"),
        "physical_cores_per_socket": proc_field("/proc/cpuinfo", "cpu cores"),
        "logical_threads": logical,
        "memory": proc_field("/proc/meminfo", "MemTotal"),
        "system": command("uname", &["-sr"]),
    })
}

/// The repository state (BG-I6). Read once per batch, before the first measure: the files the
/// bench writes afterwards must not count. `reproducible` holds only if the commit is known and
/// the tree is clean.
pub fn version() -> Value {
    let commit = command("git", &["rev-parse", "HEAD"]);
    let modified = command("git", &["status", "--porcelain"]).map(|s| !s.is_empty());
    json!({
        "reproducible": commit.is_some() && modified == Some(false),
        "commit": commit,
        "modified": modified,
    })
}

fn measured(profile: &Profile, level: &Level, id: &str) -> Option<u64> {
    match id {
        "replay_vs_generation_ppm" if level.replay.is_some() => level.measures.get(id).copied(),
        "entities" => {
            let params = &profile.raw["params"];
            Some(params["regions"].as_u64()? * params["holders_per_region"].as_u64()?)
        }
        _ => None,
    }
}

fn compare_targets(profile: &Profile, level: &Level) -> Vec<Value> {
    profile.raw["targets"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|target| {
            let id = target["id"].as_str().unwrap_or_default();
            let value = target["value"].as_u64().unwrap_or_default();
            let measure = measured(profile, level, id);
            let relation = measure.map(|m| {
                if m >= value {
                    "greater_or_equal"
                } else {
                    "less"
                }
            });
            json!({"id": id, "target": value, "measured": measure, "relation": relation})
        })
        .collect()
}

thread_local! {
    static LIVE_BYTES: Cell<i64> = const { Cell::new(0) };
    static INSTALLED: Cell<bool> = const { Cell::new(false) };
}

/// Global allocator that counts the bytes alive per thread, so that the memory
/// of a data structure is measured exactly rather than inferred from the
/// resident size. Installed by the bench binary and by its tests only.
pub struct CountingAllocator;

// SAFETY: every call is forwarded unchanged to the system allocator; the
// counters are thread-local cells without destructor, touched after the call.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        let _ = LIVE_BYTES.try_with(|c| c.set(c.get() + layout.size() as i64));
        let _ = INSTALLED.try_with(|c| c.set(true));
        ptr
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) };
        let _ = LIVE_BYTES.try_with(|c| c.set(c.get() - layout.size() as i64));
    }
}

fn live_bytes() -> i64 {
    LIVE_BYTES.with(Cell::get)
}

/// EN-T28: memory cost of the tombstones, measured on the kernel's own
/// `EntityState` (driven through its public interface). Entities are created
/// in every region, then `destroyed_per_region` of them are destroyed.
/// Returns `None` when the profile has no `tombstones` section or when the
/// counting allocator is not installed (not measurable then).
fn tombstone_cost(profile: &Profile) -> Option<Value> {
    let cfg = profile.raw.get("tombstones")?;
    let regions = profile.params.regions;
    let created = cfg["entities_per_region"].as_u64()?;
    let destroyed = cfg["destroyed_per_region"].as_u64()?;
    let block = cfg["block_size"].as_u64()?;
    LIVE_BYTES.with(|c| c.set(0));
    drop(Box::new(0u8));
    if !INSTALLED.with(Cell::get) {
        return None;
    }
    let region_ids: Vec<u64> = (1..=regions).collect();
    let base = live_bytes();
    let mut state = EntityState::new(block, created).ok()?;
    drop(state.assign_blocks(&region_ids).ok()?);
    for &r in &region_ids {
        for _ in 0..created {
            drop(state.create(r, ReasonId(1), BTreeMap::new()).ok()?);
        }
    }
    let after_create = i128::from(live_bytes() - base);
    for &r in &region_ids {
        let ids: Vec<_> = state.region(r)?.living().take(destroyed as usize).collect();
        for id in ids {
            drop(state.destroy(r, id, 1, ReasonId(1), 0).ok()?);
        }
    }
    let after_destroy = i128::from(live_bytes() - base);
    let total_created = i128::from(regions * created);
    let total_destroyed = i128::from(regions * destroyed);
    let counted: u64 = region_ids
        .iter()
        .filter_map(|r| state.region(*r))
        .map(kernel::RegionEntities::tombstone_count)
        .sum();
    if total_destroyed == 0 || i128::from(counted) != total_destroyed {
        return None;
    }
    let living_per_entity = after_create / total_created;
    let gross =
        (after_destroy - living_per_entity * (total_created - total_destroyed)) / total_destroyed;
    Some(json!({
        "created": total_created as u64,
        "destroyed": total_destroyed as u64,
        "bytes_per_tombstone": gross as i64,
        "net_bytes_per_destroyed_entity": ((after_destroy - after_create) / total_destroyed) as i64,
        "bytes_per_living_entity": living_per_entity as i64,
    }))
}

/// The report of one level: everything needed to replay the measure (BG-I3).
/// It states measures and exclusions, never a gate verdict (BG-I5).
pub fn report(profile: &Profile, level: &Level) -> Value {
    report_with_version(profile, level, &version())
}

/// Same as [`report`], with the repository state read once by the caller (BG-I6).
pub fn report_with_version(profile: &Profile, level: &Level, version: &Value) -> Value {
    json!({
        "targets": compare_targets(profile, level),
        "replay": level.replay,
        "profile": profile.raw,
        "machine": machine(),
        "version": version,
        "facts": level.facts,
        "exclusions": level.exclusions,
        "generation": level.generation,
        "load": level.load,
        "limiting_factor": level.limiting,
        "stopped": level.stopped,
        "peak_resident_bytes": level.peak_resident_bytes,
        "tombstones": tombstone_cost(profile),
    })
}
