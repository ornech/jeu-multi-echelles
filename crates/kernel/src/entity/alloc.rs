//! Deterministic allocation of entity identifiers by blocks
//! (`specs/noyau/entites.md`, EN-E01 to EN-E05 and EN-E13 to EN-E16).
//!
//! No randomness, no clock: an identifier is a function of the allocation
//! state alone (EN-I3). A refusal never changes the state and never wraps
//! around or truncates (D2).

use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

use crate::fact::EntityId;

/// Why an allocation was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AllocError {
    /// The value does not fit in 64 bits (EN-E05).
    OutOfRange,
    /// A block of 0 identifiers is meaningless.
    InvalidBlockSize,
    /// The global block counter (or the identifier range) is exhausted (EN-E16).
    GlobalExhausted,
    /// Every block of the region is used up (EN-E16).
    RegionExhausted,
    /// The same region appears twice in one assignment.
    DuplicateRegion,
    /// A block overlaps a block the region already holds (EN-I12).
    BlockOverlap,
}

/// The entity identifier for a value that may exceed 64 bits: refused, never truncated.
pub fn entity_id_from_u128(value: u128) -> Result<EntityId, AllocError> {
    u64::try_from(value)
        .map(EntityId)
        .map_err(|_| AllocError::OutOfRange)
}

/// A range of consecutive identifiers: `first`, `first + 1`, ... `first + len - 1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdBlock {
    first: u64,
    len: u64,
}

impl IdBlock {
    /// A block of `len` (at least 1) identifiers whose last one fits in 64 bits.
    pub fn new(first: u64, len: u64) -> Result<IdBlock, AllocError> {
        if len == 0 {
            return Err(AllocError::InvalidBlockSize);
        }
        first.checked_add(len - 1).ok_or(AllocError::OutOfRange)?;
        Ok(IdBlock { first, len })
    }

    pub fn first(&self) -> u64 {
        self.first
    }

    pub fn size(&self) -> u64 {
        self.len
    }

    /// The last identifier of the block (cannot overflow: checked by `new`).
    pub fn last(&self) -> u64 {
        self.first + (self.len - 1)
    }

    pub fn contains(&self, id: EntityId) -> bool {
        self.first <= id.0 && id.0 <= self.last()
    }

    fn overlaps(&self, other: &IdBlock) -> bool {
        self.first <= other.last() && other.first <= self.last()
    }
}

/// Global allocator of blocks: block number `k` is `[k * size, (k + 1) * size)`.
/// Its counter is part of the state and of the snapshot (EN-E15).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "BlockAllocatorRaw")]
pub struct BlockAllocator {
    block_size: u64,
    next_block: u64,
}

/// Unvalidated form of a `BlockAllocator`: what a snapshot contains.
#[derive(Deserialize)]
struct BlockAllocatorRaw {
    block_size: u64,
    next_block: u64,
}

impl TryFrom<BlockAllocatorRaw> for BlockAllocator {
    type Error = &'static str;

    /// A restored counter must describe blocks that fit in 64 bits (EN-E11).
    fn try_from(raw: BlockAllocatorRaw) -> Result<BlockAllocator, &'static str> {
        if raw.block_size == 0 {
            return Err("block size is 0");
        }
        if raw.next_block != 0 {
            let last = (raw.next_block - 1)
                .checked_mul(raw.block_size)
                .and_then(|first| first.checked_add(raw.block_size - 1));
            if last.is_none() {
                return Err("block counter beyond the identifier range");
            }
        }
        Ok(BlockAllocator {
            block_size: raw.block_size,
            next_block: raw.next_block,
        })
    }
}

impl BlockAllocator {
    /// Block size is data, fixed after the first G1 test bench.
    pub fn new(block_size: u64) -> Result<BlockAllocator, AllocError> {
        if block_size == 0 {
            return Err(AllocError::InvalidBlockSize);
        }
        Ok(BlockAllocator {
            block_size,
            next_block: 0,
        })
    }

    pub fn block_size(&self) -> u64 {
        self.block_size
    }

    /// Number of blocks assigned so far.
    pub fn blocks_assigned(&self) -> u64 {
        self.next_block
    }

    /// Assigns one block to each region, by ascending region identifier whatever
    /// the order of `regions` (EN-E14). All or nothing: on a refusal the state is unchanged.
    pub fn assign(&mut self, regions: &[u64]) -> Result<Vec<(u64, IdBlock)>, AllocError> {
        let mut sorted: Vec<u64> = regions.to_vec();
        sorted.sort_unstable();
        if sorted.windows(2).any(|w| w[0] == w[1]) {
            return Err(AllocError::DuplicateRegion);
        }
        let count = u64::try_from(sorted.len()).map_err(|_| AllocError::GlobalExhausted)?;
        let end = self
            .next_block
            .checked_add(count)
            .ok_or(AllocError::GlobalExhausted)?;
        let mut out = Vec::with_capacity(sorted.len());
        for (offset, region) in (0u64..).zip(sorted) {
            let first = (self.next_block + offset)
                .checked_mul(self.block_size)
                .ok_or(AllocError::GlobalExhausted)?;
            let block =
                IdBlock::new(first, self.block_size).map_err(|_| AllocError::GlobalExhausted)?;
            out.push((region, block));
        }
        self.next_block = end;
        Ok(out)
    }
}

/// Allocator of one region: hands out identifiers from the blocks it holds, in
/// order, never twice (EN-E04, EN-E13).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RegionAllocatorRaw")]
pub struct RegionAllocator {
    blocks: Vec<IdBlock>,
    block_index: usize,
    next_in_block: u64,
}

/// Unvalidated form of a `RegionAllocator`: what a snapshot contains.
#[derive(Deserialize)]
struct RegionAllocatorRaw {
    blocks: Vec<IdBlock>,
    block_index: usize,
    next_in_block: u64,
}

impl TryFrom<RegionAllocatorRaw> for RegionAllocator {
    type Error = &'static str;

    /// Blocks must not overlap (EN-I12) and the cursor must lie inside them.
    fn try_from(raw: RegionAllocatorRaw) -> Result<RegionAllocator, &'static str> {
        let mut allocator = RegionAllocator::new();
        for block in raw.blocks {
            // `IdBlock` fields are private: a deserialized block may still be
            // invalid (length 0, overflow), so rebuild it through `new`.
            let block = IdBlock::new(block.first(), block.size())
                .map_err(|_| "invalid identifier block")?;
            allocator
                .add_block(block)
                .map_err(|_| "overlapping identifier blocks")?;
        }
        let in_range = match allocator.blocks.get(raw.block_index) {
            Some(block) => raw.next_in_block <= block.size(),
            None => raw.block_index == allocator.blocks.len() && raw.next_in_block == 0,
        };
        if !in_range {
            return Err("allocation cursor outside the blocks");
        }
        allocator.block_index = raw.block_index;
        allocator.next_in_block = raw.next_in_block;
        Ok(allocator)
    }
}

impl RegionAllocator {
    pub fn new() -> RegionAllocator {
        RegionAllocator::default()
    }

    pub fn blocks(&self) -> &[IdBlock] {
        &self.blocks
    }

    /// Adds a block the global allocator assigned to this region.
    pub fn add_block(&mut self, block: IdBlock) -> Result<(), AllocError> {
        if self.blocks.iter().any(|b| b.overlaps(&block)) {
            return Err(AllocError::BlockOverlap);
        }
        self.blocks.push(block);
        Ok(())
    }

    /// Whether `id` lies in a block of this region and was already handed out.
    pub fn was_allocated(&self, id: EntityId) -> bool {
        self.blocks.iter().enumerate().any(|(i, b)| {
            b.contains(id)
                && (i < self.block_index
                    || (i == self.block_index && id.0 - b.first() < self.next_in_block))
        })
    }

    /// The next identifier. On exhaustion the state is left untouched (EN-E16).
    pub fn allocate(&mut self) -> Result<EntityId, AllocError> {
        let (mut index, mut offset) = (self.block_index, self.next_in_block);
        while let Some(block) = self.blocks.get(index) {
            if offset < block.size() {
                self.block_index = index;
                self.next_in_block = offset + 1;
                return Ok(EntityId(block.first() + offset));
            }
            index += 1;
            offset = 0;
        }
        Err(AllocError::RegionExhausted)
    }
}
