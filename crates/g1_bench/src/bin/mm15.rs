//! Reference measurements for MM-15 on the existing toy world.
//!
//! This executable deliberately does not change the kernel or the toy-world
//! engine. Its activity proportions measure the existing toy-world activity
//! path, not a generic deadline scheduler.

use std::fs;
use std::time::Instant;

use kernel::{Context, ContextKind, DrawKey, DrawType, chance_ppm, replay};
use serde_json::{Value, json};
use toy_world::{Params, Region, ToyState, run_region};

#[derive(Debug)]
struct Profile {
    base_entities: u64,
    ticks: u64,
    activity_ppm: Vec<u64>,
    repetitions: u64,
}

fn read_profile(path: &str) -> Result<Profile, String> {
    let raw: Value = serde_json::from_str(
        &fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?,
    )
    .map_err(|error| format!("{path}: {error}"))?;
    let params = &raw["params"];
    let base_entities = raw["base_entities"].as_u64().ok_or("base_entities")?;
    let ticks = params["ticks"].as_u64().ok_or("params.ticks")?;
    let repetitions = raw["repetitions"]
        .as_u64()
        .filter(|value| *value >= 5)
        .ok_or("repetitions")?;
    let activity_ppm = raw["activity_ppm"]
        .as_array()
        .ok_or("activity_ppm")?
        .iter()
        .map(|value| value.as_u64().ok_or("activity_ppm value"))
        .collect::<Result<Vec<_>, _>>()?;
    if base_entities == 0 || ticks == 0 || activity_ppm.is_empty() {
        return Err("empty MM-15 profile".into());
    }
    if activity_ppm.iter().any(|value| *value > 1_000_000) {
        return Err("activity_ppm above 1000000".into());
    }
    Ok(Profile {
        base_entities,
        ticks,
        activity_ppm,
        repetitions,
    })
}

fn params(entities: u64, ticks: u64, activity_ppm: u64) -> Params {
    Params {
        seed: 1,
        regions: 1,
        holders_per_region: entities,
        initial_balance: 0,
        activity_ppm,
        transfer_ppm: 0,
        create_ppm: 0,
        destroy_ppm: 0,
        max_create: 1,
        tick_duration_ms: 3_600_000,
        ticks,
        checkpoint_every: ticks.max(1),
    }
}

fn rss_bytes() -> Option<u64> {
    let text = fs::read_to_string("/proc/self/status").ok()?;
    let line = text.lines().find(|line| line.starts_with("VmRSS:"))?;
    line.split_whitespace()
        .nth(1)?
        .parse::<u64>()
        .ok()
        .map(|kib| kib * 1024)
}

fn stats(values: &[u128]) -> Value {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    json!({
        "median_ns": sorted[sorted.len() / 2],
        "min_ns": sorted[0],
        "max_ns": sorted[sorted.len() - 1],
    })
}

fn measure(entities: u64, profile: &Profile, activity_ppm: u64) -> Result<Value, String> {
    let mut construction = Vec::new();
    let mut zero_tick = Vec::new();
    let mut total = Vec::new();
    let mut replay_time = Vec::new();
    let mut memory_delta = Vec::new();
    let mut sample = None;

    for _ in 0..profile.repetitions {
        let p = params(entities, profile.ticks, activity_ppm);
        let start = Instant::now();
        let _region = Region::new(&p, 1).map_err(|error| format!("{error:?}"))?;
        construction.push(start.elapsed().as_nanos());

        let zero = params(entities, 0, activity_ppm);
        let start = Instant::now();
        run_region(&zero, 1).map_err(|error| format!("{error:?}"))?;
        zero_tick.push(start.elapsed().as_nanos());

        let before = rss_bytes().unwrap_or(0);
        let start = Instant::now();
        let region = run_region(&p, 1).map_err(|error| format!("{error:?}"))?;
        total.push(start.elapsed().as_nanos());
        let after = rss_bytes().unwrap_or(before);
        memory_delta.push(after.saturating_sub(before));

        let start = Instant::now();
        replay(ToyState::new(), region.log()).map_err(|error| format!("{error:?}"))?;
        replay_time.push(start.elapsed().as_nanos());

        if sample.is_none() {
            let evaluations = region.draws().iter().filter(|draw| draw.index == 0).count() as u64;
            let mut active = 0u64;
            for draw in region.draws().iter().filter(|draw| draw.index == 0) {
                let key = DrawKey {
                    seed: p.seed,
                    entity: kernel::EntityId(draw.entity),
                    context: Context::new(ContextKind::Region, 1)
                        .map_err(|error| format!("{error:?}"))?,
                    local_tick: draw.tick,
                    draw_type: DrawType::Breakdown,
                };
                if chance_ppm(&key, 0, activity_ppm).map_err(|error| format!("{error:?}"))? {
                    active += 1;
                }
            }
            let fact_bytes: u64 = region
                .log()
                .iter()
                .filter_map(|fact| fact.canonical_bytes().ok())
                .map(|bytes| bytes.len() as u64)
                .sum();
            sample = Some(json!({
                "entities_evaluated_per_run": evaluations,
                "active_events_per_run": active,
                "facts_produced": region.log().len() as u64,
                "fact_log_canonical_bytes": fact_bytes,
                "rules_evaluated": 0,
                "deadlines_processed": 0,
            }));
        }
    }

    Ok(json!({
        "entities": entities,
        "activity_ppm": activity_ppm,
        "initialization": {
            "region_construction": stats(&construction),
            "zero_tick_run_including_genesis": stats(&zero_tick),
        },
        "simulation": {
            "run_including_initialization": stats(&total),
            "resident_memory_bytes_delta": stats(
                &memory_delta
                    .iter()
                    .map(|value| u128::from(*value))
                    .collect::<Vec<_>>(),
            ),
            "replay": stats(&replay_time),
        },
        "counts": sample.ok_or("no sample")?,
        "interpretation": {
            "entities_evaluated": "toy-world scans every holder on every tick",
            "active_events": "toy-world activity decisions, not kernel deadlines",
            "rules_evaluated": "toy-world has no rulebook",
            "deadlines_processed": "toy-world has no deadline queue",
        }
    }))
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let profile_path = args
        .next()
        .ok_or("usage: mm15 <profile.json> <report.json>")?;
    let report_path = args
        .next()
        .ok_or("usage: mm15 <profile.json> <report.json>")?;
    let profile = read_profile(&profile_path)?;
    let mut runs = Vec::new();
    for multiplier in [1, 10, 100] {
        let entities = profile
            .base_entities
            .checked_mul(multiplier)
            .ok_or("entity count overflow")?;
        for &activity_ppm in &profile.activity_ppm {
            runs.push(measure(entities, &profile, activity_ppm)?);
        }
    }
    let report = json!({
        "experiment": "MM-15 reference on existing toy-world",
        "profile": profile_path,
        "runs": runs,
        "limitation": "This is a baseline of the current tick-driven toy-world. It does not prove event-driven Kernel deadlines.",
    });
    fs::write(
        &report_path,
        serde_json::to_string_pretty(&report).map_err(|error| error.to_string())?,
    )
    .map_err(|error| format!("{report_path}: {error}"))?;
    Ok(())
}
