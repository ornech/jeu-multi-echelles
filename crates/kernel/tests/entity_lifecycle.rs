//! Life cycle of entities (`specs/noyau/entites.md`, lot 2):
//! EN-T02, T05, T07, T22 (living part), T28 (size indicator), same-tick case.

use std::collections::BTreeSet;

use kernel::{
    BlockAllocator, EntityId, LifecycleError, ReasonId, RegionAllocator, RegionEntities, Tombstone,
};

const REASON: ReasonId = ReasonId(1);

fn region(block_size: u64, max_living: u64) -> RegionEntities {
    let mut global = BlockAllocator::new(block_size).unwrap();
    let (_, block) = global.assign(&[1]).unwrap().remove(0);
    let mut allocator = RegionAllocator::new();
    allocator.add_block(block).unwrap();
    RegionEntities::new(allocator, max_living)
}

/// Test-local deterministic stream (splitmix64), seeded; no global state.
fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[test]
fn en_t02_no_identifier_appears_twice_in_the_history() {
    for seed in 0..20u64 {
        let mut rng = seed;
        let mut entities = region(10_000, 50);
        let mut history = Vec::new();
        let mut alive: Vec<EntityId> = Vec::new();
        for tick in 0..2_000u64 {
            if next(&mut rng).is_multiple_of(2) {
                if let Ok(id) = entities.create() {
                    history.push(id);
                    alive.push(id);
                }
            } else if !alive.is_empty() {
                let i = (next(&mut rng) % alive.len() as u64) as usize;
                let id = alive.swap_remove(i);
                entities.destroy(id, tick, REASON, 0).unwrap();
            }
        }
        let distinct: BTreeSet<_> = history.iter().copied().collect();
        assert_eq!(distinct.len(), history.len(), "seed {seed}");
        assert_eq!(entities.living_count(), alive.len() as u64);
    }
}

#[test]
fn en_t05_a_vanished_identifier_is_never_allocated_again() {
    let mut entities = region(2_000, 10);
    let first = entities.create().unwrap();
    entities.destroy(first, 1, REASON, 0).unwrap();
    for _ in 0..1_000 {
        let id = entities.create().unwrap();
        assert_ne!(id, first);
        entities.destroy(id, 2, REASON, 0).unwrap();
    }
}

#[test]
fn en_t07_one_more_than_the_maximum_is_refused_state_unchanged() {
    let mut entities = region(100, 3);
    for _ in 0..3 {
        entities.create().unwrap();
    }
    let before = entities.clone();
    assert_eq!(entities.create(), Err(LifecycleError::RegionFull));
    assert_eq!(entities, before);
}

#[test]
fn exhausted_allocator_is_refused_state_unchanged() {
    let mut entities = region(2, 100);
    entities.create().unwrap();
    entities.create().unwrap();
    let before = entities.clone();
    assert!(matches!(entities.create(), Err(LifecycleError::Alloc(_))));
    assert_eq!(entities, before);
}

#[test]
fn en_t22_a_vanished_entity_is_no_longer_living_and_leaves_a_tombstone() {
    let mut entities = region(100, 10);
    let id = entities.create().unwrap();
    assert!(entities.is_living(id));
    entities.destroy(id, 42, ReasonId(7), 0).unwrap();
    assert!(!entities.is_living(id));
    assert_eq!(
        entities.tombstone(id),
        Some(&Tombstone {
            tick: 42,
            reason: ReasonId(7)
        })
    );
    assert_eq!(entities.living().count(), 0);
}

#[test]
fn vanishing_twice_or_unknown_is_refused_state_unchanged() {
    let mut entities = region(100, 10);
    let id = entities.create().unwrap();
    entities.destroy(id, 1, REASON, 0).unwrap();
    let before = entities.clone();
    assert_eq!(
        entities.destroy(id, 2, REASON, 0),
        Err(LifecycleError::NotLiving)
    );
    assert_eq!(
        entities.destroy(EntityId(9_999), 2, REASON, 0),
        Err(LifecycleError::NotLiving)
    );
    assert_eq!(entities, before);
}

#[test]
fn held_quantities_must_be_settled_before_vanishing() {
    let mut entities = region(100, 10);
    let id = entities.create().unwrap();
    let before = entities.clone();
    assert_eq!(
        entities.destroy(id, 1, REASON, 2),
        Err(LifecycleError::HoldingsOutstanding)
    );
    assert_eq!(entities, before);
    entities.destroy(id, 1, REASON, 0).unwrap();
}

#[test]
fn same_tick_vanishing_before_creation_is_refused_after_creation_accepted() {
    let mut entities = region(100, 10);
    // The identifier the next creation will get does not exist yet.
    assert_eq!(
        entities.destroy(EntityId(0), 5, REASON, 0),
        Err(LifecycleError::NotLiving)
    );
    let id = entities.create().unwrap();
    assert_eq!(id, EntityId(0));
    entities.destroy(id, 5, REASON, 0).unwrap();
}

#[test]
fn an_entity_without_component_is_living() {
    let mut entities = region(100, 10);
    let id = entities.create().unwrap();
    assert!(entities.is_living(id));
}

#[test]
fn en_t28_indicator_a_tombstone_entry_stays_within_32_bytes() {
    // Estimate of the spec: 20 to 30 bytes. The real cost for 100 000
    // entities is measured at the G1 bench (step 15), not here.
    assert!(std::mem::size_of::<(EntityId, Tombstone)>() <= 32);
}

#[test]
fn same_operations_same_state() {
    let run = || {
        let mut entities = region(1_000, 20);
        let mut rng = 3u64;
        for tick in 0..200u64 {
            if !next(&mut rng).is_multiple_of(3) {
                let _ = entities.create();
            } else {
                let first = entities.living().next();
                if let Some(id) = first {
                    entities.destroy(id, tick, REASON, 0).unwrap();
                }
            }
        }
        entities
    };
    assert_eq!(run(), run());
}
