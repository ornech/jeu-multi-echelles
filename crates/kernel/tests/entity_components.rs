//! Components, deadlines, active set (`specs/noyau/entites.md`, lot 3):
//! EN-T08, T15 to T19, T22 (components and deadlines), T24.

use kernel::{
    BlockAllocator, ComponentTable, EntityId, LifecycleError, ReasonId, RegionAllocator,
    RegionEntities,
};

fn region() -> RegionEntities {
    let mut global = BlockAllocator::new(10_000).unwrap();
    let (_, block) = global.assign(&[1]).unwrap().remove(0);
    let mut allocator = RegionAllocator::new();
    allocator.add_block(block).unwrap();
    RegionEntities::new(allocator, 1_000)
}

fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[test]
fn en_t08_tables_iterate_in_identifier_order_whatever_the_insertion_order() {
    for seed in 0..20u64 {
        let mut rng = seed;
        let mut entities = region();
        let ids: Vec<EntityId> = (0..50).map(|_| entities.create().unwrap()).collect();
        let mut table = ComponentTable::new();
        let mut order = ids.clone();
        for i in (1..order.len()).rev() {
            order.swap(i, (next(&mut rng) % (i as u64 + 1)) as usize);
        }
        for id in order {
            table.insert(&entities, id, id.0 * 2).unwrap();
        }
        let walked: Vec<EntityId> = table.iter().map(|(id, _)| id).collect();
        assert_eq!(walked, ids, "seed {seed}");
    }
}

#[test]
fn a_component_cannot_be_given_to_a_non_living_entity() {
    let entities = region();
    let mut table: ComponentTable<u32> = ComponentTable::new();
    assert_eq!(
        table.insert(&entities, EntityId(0), 1),
        Err(LifecycleError::NotLiving)
    );
    assert!(table.is_empty());
}

#[test]
fn en_t19_deadline_above_tick_is_inactive_at_or_below_is_active() {
    let mut entities = region();
    let a = entities.create().unwrap();
    let b = entities.create().unwrap();
    let c = entities.create().unwrap();
    entities.schedule(a, 9).unwrap();
    entities.schedule(b, 10).unwrap();
    entities.schedule(c, 11).unwrap();
    assert_eq!(entities.active_at(10), vec![a, b]);
    assert_eq!(entities.active_at(8), vec![]);
    assert_eq!(entities.active_at(11), vec![a, b, c]);
}

#[test]
fn rescheduling_replaces_the_previous_deadline() {
    let mut entities = region();
    let a = entities.create().unwrap();
    entities.schedule(a, 5).unwrap();
    entities.schedule(a, 50).unwrap();
    assert_eq!(entities.deadline(a), Some(50));
    assert_eq!(entities.schedule_index().count(), 1);
    assert_eq!(entities.active_at(10), vec![]);
    entities.unschedule(a);
    assert_eq!(entities.deadline(a), None);
    assert_eq!(entities.schedule_index().count(), 0);
}

#[test]
fn scheduling_a_non_living_entity_is_refused() {
    let mut entities = region();
    assert_eq!(
        entities.schedule(EntityId(3), 1),
        Err(LifecycleError::NotLiving)
    );
}

#[test]
fn en_t15_same_tables_and_deadlines_same_active_set_whatever_the_history() {
    // Two different histories reaching the same deadlines.
    let mut x = region();
    let ids: Vec<EntityId> = (0..10).map(|_| x.create().unwrap()).collect();
    for (i, id) in ids.iter().enumerate() {
        x.schedule(*id, 100 - i as u64).unwrap();
    }
    let mut y = region();
    let same: Vec<EntityId> = (0..10).map(|_| y.create().unwrap()).collect();
    for (i, id) in same.iter().enumerate().rev() {
        y.schedule(*id, 1).unwrap(); // detour
        y.schedule(*id, 100 - i as u64).unwrap();
    }
    for tick in [0, 92, 95, 100] {
        assert_eq!(x.active_at(tick), y.active_at(tick));
        assert_eq!(
            x.processing_order(7, 1, tick).unwrap(),
            y.processing_order(7, 1, tick).unwrap()
        );
    }
}

#[test]
fn en_t16_t17_adding_an_inactive_entity_changes_neither_set_nor_relative_order() {
    for seed in 0..20u64 {
        let mut entities = region();
        let ids: Vec<EntityId> = (0..30).map(|_| entities.create().unwrap()).collect();
        for id in &ids {
            entities.schedule(*id, 5).unwrap();
        }
        let before = entities.processing_order(seed, 1, 5).unwrap();
        let late = entities.create().unwrap();
        entities.schedule(late, 6).unwrap();
        assert_eq!(entities.processing_order(seed, 1, 5).unwrap(), before);
        // Same seed, same result (no clock, no global generator).
        assert_eq!(entities.processing_order(seed, 1, 5).unwrap(), before);
    }
}

#[test]
fn en_t18_processing_order_covers_exactly_the_active_set_ties_by_identifier() {
    let mut entities = region();
    for _ in 0..40 {
        let id = entities.create().unwrap();
        entities.schedule(id, 3).unwrap();
    }
    let order = entities.processing_order(11, 2, 3).unwrap();
    let mut sorted = order.clone();
    sorted.sort();
    assert_eq!(sorted, entities.active_at(3));
    // Stable for equal keys: a second call gives the identical order.
    assert_eq!(order, entities.processing_order(11, 2, 3).unwrap());
}

#[test]
fn en_t22_vanishing_leaves_no_deadline_and_the_component_is_removable() {
    let mut entities = region();
    let id = entities.create().unwrap();
    let mut table = ComponentTable::new();
    table.insert(&entities, id, 7u32).unwrap();
    entities.schedule(id, 4).unwrap();
    entities.destroy(id, 4, ReasonId(1), 0).unwrap();
    assert_eq!(table.remove(id), Some(7));
    assert!(table.get(id).is_none());
    assert_eq!(entities.deadline(id), None);
    assert_eq!(entities.schedule_index().count(), 0);
    assert_eq!(entities.active_at(100), vec![]);
}

#[test]
fn en_t24_no_hashed_structure_and_en_t16_no_clock_in_entity_sources() {
    for (name, source) in [
        ("alloc.rs", include_str!("../src/entity/alloc.rs")),
        ("lifecycle.rs", include_str!("../src/entity/lifecycle.rs")),
        ("mod.rs", include_str!("../src/entity/mod.rs")),
    ] {
        for forbidden in [
            "HashMap",
            "HashSet",
            "RandomState",
            "SystemTime",
            "Instant",
            "thread_rng",
            "f32",
            "f64",
        ] {
            assert!(!source.contains(forbidden), "{name} uses {forbidden}");
        }
    }
}
