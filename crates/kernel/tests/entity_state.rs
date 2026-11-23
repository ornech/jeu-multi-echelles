//! Facts and snapshot state of entities (`specs/noyau/entites.md`, lot 4):
//! EN-T09, T10, T20, T21, T23, T25, T30, invalid snapshots.

use std::collections::BTreeMap;

use kernel::{
    EntityId, EntityState, FactLog, FactPayload, Kernel, ReasonId, Snapshot, SubmitError,
    WorldTime, replay, replay_from_snapshot, state_hash,
};

const REASON: ReasonId = ReasonId(1);
const SIZE: u64 = 100;

fn state() -> EntityState {
    EntityState::new(SIZE, 50).unwrap()
}

/// Test-local deterministic stream (splitmix64), seeded; no global state.
fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// A scripted history for one seed: the facts, in recording order, each with its tick.
fn history(seed: u64, steps: u64) -> (EntityState, Vec<(u64, FactPayload)>) {
    let mut rng = seed;
    let mut s = state();
    let mut facts = Vec::new();
    for f in s.assign_blocks(&[3, 7]).unwrap() {
        facts.push((0, f));
    }
    let mut alive: Vec<(u64, EntityId)> = Vec::new();
    for tick in 1..=steps {
        let region = if next(&mut rng).is_multiple_of(2) {
            3
        } else {
            7
        };
        if !next(&mut rng).is_multiple_of(3) || alive.is_empty() {
            if let Ok(f) = s.create(region, REASON, BTreeMap::new()) {
                if let FactPayload::EntityCreated { entity, .. } = &f {
                    alive.push((region, *entity));
                }
                facts.push((tick, f));
            }
        } else {
            let i = (next(&mut rng) % alive.len() as u64) as usize;
            let (r, id) = alive.remove(i);
            facts.push((tick, s.destroy(r, id, tick, REASON, 0).unwrap()));
        }
    }
    (s, facts)
}

fn log_of(facts: &[(u64, FactPayload)]) -> FactLog {
    let mut log = FactLog::new("r1");
    for (tick, f) in facts {
        log.append(*tick, None, f.clone()).unwrap();
    }
    log
}

fn schema(fact_type: &str) -> serde_json::Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../../schemas/facts/{fact_type}.v1.schema.json"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn en_t09_one_fact_per_operation_conforming_to_its_schema() {
    let mut s = state();
    let blocks = s.assign_blocks(&[2, 1]).unwrap();
    assert_eq!(blocks.len(), 2);
    let created = s
        .create(1, REASON, BTreeMap::from([("hp".into(), 7)]))
        .unwrap();
    let FactPayload::EntityCreated { entity, .. } = created else {
        panic!("wrong variant")
    };
    let destroyed = s.destroy(1, entity, 5, REASON, 0).unwrap();
    for fact in blocks.iter().chain([&created, &destroyed]) {
        let name = fact.fact_type();
        let sch = schema(name);
        assert_eq!(sch["x-kinds"], serde_json::json!(["world"]));
        assert_eq!(sch["x-emitters"], serde_json::json!(["world-engine"]));
        let validator = jsonschema::draft202012::new(&sch).unwrap();
        let instance = serde_json::to_value(fact).unwrap();
        let errors: Vec<_> = validator
            .iter_errors(&instance)
            .map(|e| e.to_string())
            .collect();
        assert!(errors.is_empty(), "{name}: {errors:?}");
    }
}

#[test]
fn en_t10_only_the_world_engine_emits_entity_facts() {
    let mut s = state();
    let blocks = s.assign_blocks(&[1]).unwrap();
    let created = s.create(1, REASON, BTreeMap::new()).unwrap();
    for fact in blocks.iter().chain([&created]) {
        assert!(!fact.is_emitted_by_intent_validator());
        assert!(fact.is_emitted_by_world_engine());
    }
    // The world engine records them; a log on its own accepts them.
    let mut kernel = Kernel::new("r1");
    for f in blocks.into_iter().chain([created]) {
        assert!(kernel.record_world_fact(1, f).is_ok());
    }
    assert_eq!(kernel.fact_log().len(), 2);
    let _ = SubmitError::EmitterNotAllowed;
}

#[test]
fn en_t20_t21_snapshot_restoration_equals_full_replay() {
    for seed in 0..10u64 {
        let (live, facts) = history(seed, 300);
        let cut = facts.len() / 2;
        // Build the state at the cut by replaying the first half.
        let mut log = log_of(&facts[..cut]);
        let at_cut = replay(state(), &log).unwrap();
        let tick = facts[cut - 1].0;
        let snap = Snapshot::take(&mut log, tick, WorldTime(0), &at_cut).unwrap();
        for (t, f) in &facts[cut..] {
            log.append(*t, None, f.clone()).unwrap();
        }
        let full = replay(state(), &log).unwrap();
        let restored = replay_from_snapshot(&snap, &log).unwrap();
        assert_eq!(full, restored, "seed {seed}");
        assert_eq!(state_hash(&full).unwrap(), state_hash(&restored).unwrap());
        assert_eq!(
            full, live,
            "seed {seed}: replay differs from the live state"
        );
    }
}

#[test]
fn en_t21_the_deadline_index_is_rebuilt_identically() {
    let (mut s, _) = history(1, 100);
    let ids: Vec<EntityId> = s.region(3).unwrap().living().take(3).collect();
    for (i, id) in ids.iter().enumerate() {
        s.region_mut(3)
            .unwrap()
            .schedule(*id, 10 + i as u64)
            .unwrap();
    }
    let json = serde_json::to_string(&s).unwrap();
    assert!(
        !json.contains("\"schedule\""),
        "the index is not serialized"
    );
    let back: EntityState = serde_json::from_str(&json).unwrap();
    assert_eq!(back, s);
    let a: Vec<_> = s.region(3).unwrap().schedule_index().collect();
    let b: Vec<_> = back.region(3).unwrap().schedule_index().collect();
    assert_eq!(a, b);
    assert_eq!(state_hash(&s).unwrap(), state_hash(&back).unwrap());
}

#[test]
fn en_t30_the_global_counter_is_in_the_snapshot() {
    let (s, _) = history(2, 10);
    let back: EntityState = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(back.blocks().blocks_assigned(), 2);
    let mut back = back;
    let next = back.assign_blocks(&[9]).unwrap();
    assert_eq!(
        next,
        vec![FactPayload::RegionIdBlockAssigned {
            region: 9,
            first: 2 * SIZE,
            size: SIZE
        }]
    );
}

#[test]
fn en_t23_no_displayable_string_in_entity_schemas() {
    for name in [
        "entity.created",
        "entity.destroyed",
        "region.id_block_assigned",
    ] {
        let sch = schema(name);
        for (key, prop) in sch["properties"].as_object().unwrap() {
            assert_ne!(prop["type"], "string", "{name}.{key}");
        }
    }
}

#[test]
fn en_t25_same_seed_same_journal() {
    for seed in 0..10u64 {
        let a = log_of(&history(seed, 200).1);
        let b = log_of(&history(seed, 200).1);
        assert_eq!(a.head(), b.head(), "seed {seed}");
    }
}

#[test]
fn an_operation_refused_leaves_the_state_unchanged() {
    let mut s = state();
    let before = s.clone();
    assert!(s.create(1, REASON, BTreeMap::new()).is_err());
    assert_eq!(s, before);
    s.assign_blocks(&[1]).unwrap();
    let before = s.clone();
    assert!(s.assign_blocks(&[4, 4]).is_err());
    assert_eq!(s, before);
}

#[test]
fn a_fact_that_does_not_follow_the_counter_is_refused() {
    use kernel::RegionState;
    let mut log = FactLog::new("r1");
    log.append(
        1,
        None,
        FactPayload::RegionIdBlockAssigned {
            region: 1,
            first: 500,
            size: SIZE,
        },
    )
    .unwrap();
    let mut s = state();
    assert!(s.apply(&log.facts()[0]).is_err());
}

#[test]
fn an_incoherent_snapshot_is_refused() {
    let (s, _) = history(3, 20);
    let good = serde_json::to_value(&s).unwrap();
    // A block shared by two regions.
    let mut shared = good.clone();
    let blocks = shared["regions"][0][1]["allocator"].clone();
    shared["regions"][1][1]["allocator"] = blocks;
    assert!(serde_json::from_value::<EntityState>(shared).is_err());
    // A counter behind the blocks handed out.
    let mut behind = good.clone();
    behind["blocks"]["next_block"] = serde_json::json!(1);
    assert!(serde_json::from_value::<EntityState>(behind).is_err());
    // A different maximum.
    let mut other = good;
    other["max_living"] = serde_json::json!(49);
    assert!(serde_json::from_value::<EntityState>(other).is_err());
}
