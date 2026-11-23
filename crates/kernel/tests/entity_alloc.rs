//! Allocation of entity identifiers (`specs/noyau/entites.md`, lot 1):
//! EN-T01, T03, T04, T05, T06, T27, T29, T31.

use std::collections::BTreeSet;

use kernel::{AllocError, BlockAllocator, EntityId, IdBlock, RegionAllocator, entity_id_from_u128};

/// Allocator state after giving each region its block, regions assigned in `order`.
fn regions_with_blocks(size: u64, order: &[u64]) -> (BlockAllocator, Vec<(u64, RegionAllocator)>) {
    let mut global = BlockAllocator::new(size).unwrap();
    let mut regions = Vec::new();
    for (region, block) in global.assign(order).unwrap() {
        let mut alloc = RegionAllocator::new();
        alloc.add_block(block).unwrap();
        regions.push((region, alloc));
    }
    (global, regions)
}

#[test]
fn en_t01_maximum_identifier_accepted_and_65_bits_refused() {
    assert_eq!(
        entity_id_from_u128(u64::MAX as u128),
        Ok(EntityId(u64::MAX))
    );
    assert_eq!(
        entity_id_from_u128(u64::MAX as u128 + 1),
        Err(AllocError::OutOfRange)
    );
    // A block whose last identifier is 2^64 - 1 is valid; one more is not.
    let top = IdBlock::new(u64::MAX - 2, 3).unwrap();
    assert!(top.contains(EntityId(u64::MAX)));
    assert_eq!(IdBlock::new(u64::MAX - 2, 4), Err(AllocError::OutOfRange));
    assert_eq!(IdBlock::new(0, 0), Err(AllocError::InvalidBlockSize));
}

#[test]
fn en_t03_same_scenario_same_identifiers() {
    let run = || {
        let (_, mut regions) = regions_with_blocks(10, &[3, 1, 2]);
        let mut out = Vec::new();
        for _ in 0..7 {
            for (region, alloc) in regions.iter_mut() {
                out.push((*region, alloc.allocate().unwrap()));
            }
        }
        out
    };
    assert_eq!(run(), run());
}

#[test]
fn en_t04_t29_blocks_by_ascending_region_whatever_the_order() {
    let (global_a, regions_a) = regions_with_blocks(100, &[30, 10, 20]);
    let (global_b, regions_b) = regions_with_blocks(100, &[20, 30, 10]);
    let blocks = |r: &[(u64, RegionAllocator)]| {
        let mut v: Vec<(u64, Vec<IdBlock>)> =
            r.iter().map(|(id, a)| (*id, a.blocks().to_vec())).collect();
        v.sort_by_key(|(id, _)| *id);
        v
    };
    assert_eq!(blocks(&regions_a), blocks(&regions_b));
    assert_eq!(global_a, global_b);
    // Ascending region identifier gets ascending blocks.
    let b = blocks(&regions_a);
    assert_eq!(b[0].1[0].first(), 0);
    assert_eq!(b[1].1[0].first(), 100);
    assert_eq!(b[2].1[0].first(), 200);
}

#[test]
fn en_t04_regions_run_in_any_order_same_identifiers_per_region() {
    let (_, mut forward) = regions_with_blocks(10, &[1, 2, 3]);
    let (_, mut backward) = regions_with_blocks(10, &[1, 2, 3]);
    let mut ids_forward = Vec::new();
    for (region, alloc) in forward.iter_mut() {
        for _ in 0..5 {
            ids_forward.push((*region, alloc.allocate().unwrap()));
        }
    }
    let mut ids_backward = Vec::new();
    for (region, alloc) in backward.iter_mut().rev() {
        for _ in 0..5 {
            ids_backward.push((*region, alloc.allocate().unwrap()));
        }
    }
    ids_forward.sort();
    ids_backward.sort();
    assert_eq!(ids_forward, ids_backward);
}

#[test]
fn en_t05_no_identifier_is_ever_handed_out_twice() {
    let mut global = BlockAllocator::new(250).unwrap();
    let mut alloc = RegionAllocator::new();
    for (_, block) in global.assign(&[1]).unwrap() {
        alloc.add_block(block).unwrap();
    }
    let first = alloc.allocate().unwrap();
    // The entity "disappears": there is no release operation, its identifier stays used.
    let mut seen = BTreeSet::from([first]);
    for _ in 0..200 {
        assert!(seen.insert(alloc.allocate().unwrap()));
    }
}

#[test]
fn en_t06_region_exhaustion_refused_state_unchanged() {
    let (_, mut regions) = regions_with_blocks(3, &[1]);
    let alloc = &mut regions[0].1;
    for _ in 0..3 {
        alloc.allocate().unwrap();
    }
    let before = alloc.clone();
    assert_eq!(alloc.allocate(), Err(AllocError::RegionExhausted));
    assert_eq!(*alloc, before);
    // A new block lets the region resume, after the last identifier used.
    let mut global = BlockAllocator::new(3).unwrap();
    global.assign(&[9]).unwrap();
    let (_, block) = global.assign(&[1]).unwrap().remove(0);
    alloc.add_block(block).unwrap();
    assert_eq!(alloc.allocate(), Ok(EntityId(3)));
}

#[test]
fn en_t31_global_exhaustion_refused_state_unchanged() {
    // Blocks of 2^63 identifiers: only two exist.
    let mut global = BlockAllocator::new(1 << 63).unwrap();
    global.assign(&[1, 2]).unwrap();
    let before = global.clone();
    assert_eq!(global.assign(&[3]), Err(AllocError::GlobalExhausted));
    assert_eq!(global, before);
    // All or nothing: a request needing more blocks than remain assigns none.
    let mut global = BlockAllocator::new(1 << 63).unwrap();
    let before = global.clone();
    assert_eq!(global.assign(&[1, 2, 3]), Err(AllocError::GlobalExhausted));
    assert_eq!(global, before);
}

#[test]
fn duplicate_region_in_one_assignment_is_refused() {
    let mut global = BlockAllocator::new(10).unwrap();
    let before = global.clone();
    assert_eq!(global.assign(&[4, 4]), Err(AllocError::DuplicateRegion));
    assert_eq!(global, before);
    assert_eq!(BlockAllocator::new(0), Err(AllocError::InvalidBlockSize));
}

#[test]
fn a_region_refuses_an_overlapping_block() {
    let mut alloc = RegionAllocator::new();
    alloc.add_block(IdBlock::new(0, 10).unwrap()).unwrap();
    assert_eq!(
        alloc.add_block(IdBlock::new(9, 5).unwrap()),
        Err(AllocError::BlockOverlap)
    );
    alloc.add_block(IdBlock::new(10, 5).unwrap()).unwrap();
}

#[test]
fn en_t27_many_regions_no_duplicate_no_overlap() {
    let regions: Vec<u64> = (0..500).rev().collect();
    let (_, mut allocs) = regions_with_blocks(40, &regions);
    let mut seen = BTreeSet::new();
    for (_, alloc) in allocs.iter_mut() {
        for _ in 0..40 {
            assert!(seen.insert(alloc.allocate().unwrap()));
        }
    }
    assert_eq!(seen.len(), 500 * 40);
}
