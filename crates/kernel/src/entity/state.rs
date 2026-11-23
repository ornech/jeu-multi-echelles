//! State of the entities of a world, rebuilt by applying facts
//! (`specs/noyau/entites.md`: EN-E07, EN-E11, EN-E13 to EN-E16, EN-I9).
//!
//! The state holds the global block counter (EN-E15) and, per region, its
//! entities. The producers (`assign_blocks`, `create`, `destroy`) change the
//! state and return the fact to record: exactly one fact per operation. They
//! write nothing themselves: the world engine records the facts they return.
//! Replay applies the same facts through the same code (`RegionState::apply`).
//! The state serializes into the canonical JSON of snapshots and refuses an
//! incoherent snapshot when it is read back.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

use super::alloc::{AllocError, BlockAllocator, IdBlock, RegionAllocator};
use super::lifecycle::{LifecycleError, ReasonId, RegionEntities};
use crate::fact::{EntityId, Fact, FactPayload};
use crate::snapshot::{ApplyError, RegionState};

/// Why an operation on the entities was refused: the state is unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntityError {
    /// The region has no block yet.
    UnknownRegion,
    Alloc(AllocError),
    Lifecycle(LifecycleError),
}

/// Entities of every region and the global block counter.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "EntityStateRaw")]
pub struct EntityState {
    blocks: BlockAllocator,
    max_living: u64,
    #[serde(with = "super::pairs")]
    regions: BTreeMap<u64, RegionEntities>,
}

/// Unvalidated form of `EntityState`: what a snapshot contains.
#[derive(Deserialize)]
struct EntityStateRaw {
    blocks: BlockAllocator,
    max_living: u64,
    #[serde(with = "super::pairs")]
    regions: BTreeMap<u64, RegionEntities>,
}

impl TryFrom<EntityStateRaw> for EntityState {
    type Error = &'static str;

    /// Every block of every region must be one of the blocks the counter has
    /// handed out, and no block may belong to two regions (EN-I12).
    fn try_from(raw: EntityStateRaw) -> Result<EntityState, &'static str> {
        let size = raw.blocks.block_size();
        let mut seen = BTreeSet::new();
        for entities in raw.regions.values() {
            if entities.max_living() != raw.max_living {
                return Err("region maximum differs from the world maximum");
            }
            for block in entities.allocator().blocks() {
                let number = block.first() / size;
                let aligned = block.first() % size == 0 && block.size() == size;
                if !aligned || number >= raw.blocks.blocks_assigned() || !seen.insert(number) {
                    return Err("identifier block not assigned by the counter, or shared");
                }
            }
        }
        if seen.len() as u64 != raw.blocks.blocks_assigned() {
            return Err("a block counted as assigned belongs to no region");
        }
        Ok(EntityState {
            blocks: raw.blocks,
            max_living: raw.max_living,
            regions: raw.regions,
        })
    }
}

impl EntityState {
    /// `block_size` and `max_living` are data, fixed after the first G1 test bench.
    pub fn new(block_size: u64, max_living: u64) -> Result<EntityState, AllocError> {
        Ok(EntityState {
            blocks: BlockAllocator::new(block_size)?,
            max_living,
            regions: BTreeMap::new(),
        })
    }

    pub fn blocks(&self) -> &BlockAllocator {
        &self.blocks
    }

    pub fn region(&self, region: u64) -> Option<&RegionEntities> {
        self.regions.get(&region)
    }

    pub fn region_mut(&mut self, region: u64) -> Option<&mut RegionEntities> {
        self.regions.get_mut(&region)
    }

    /// Assigns one block to each region, by ascending region identifier (EN-E14).
    /// Returns one fact per block, in the order to record them. All or nothing.
    pub fn assign_blocks(&mut self, regions: &[u64]) -> Result<Vec<FactPayload>, EntityError> {
        // Dry run on the small counter: the state changes only if it succeeds.
        let assigned = self
            .blocks
            .clone()
            .assign(regions)
            .map_err(EntityError::Alloc)?;
        let mut facts = Vec::with_capacity(assigned.len());
        for (region, block) in assigned {
            let fact = FactPayload::RegionIdBlockAssigned {
                region,
                first: block.first(),
                size: block.size(),
            };
            self.apply_payload(0, &fact)
                .expect("a block just computed is applicable");
            facts.push(fact);
        }
        Ok(facts)
    }

    /// Creates an entity in `region`; returns the fact to record.
    pub fn create(
        &mut self,
        region: u64,
        reason: ReasonId,
        components: BTreeMap<String, i64>,
    ) -> Result<FactPayload, EntityError> {
        let entities = self
            .regions
            .get_mut(&region)
            .ok_or(EntityError::UnknownRegion)?;
        let entity = entities.create().map_err(EntityError::Lifecycle)?;
        Ok(FactPayload::EntityCreated {
            entity,
            region,
            reason: reason.0,
            components,
        })
    }

    /// Makes an entity vanish at `tick`; returns the fact to record.
    /// `outstanding_holdings` as for `RegionEntities::destroy`.
    pub fn destroy(
        &mut self,
        region: u64,
        entity: EntityId,
        tick: u64,
        reason: ReasonId,
        outstanding_holdings: u64,
    ) -> Result<FactPayload, EntityError> {
        self.regions
            .get_mut(&region)
            .ok_or(EntityError::UnknownRegion)?
            .destroy(entity, tick, reason, outstanding_holdings)
            .map_err(EntityError::Lifecycle)?;
        Ok(FactPayload::EntityDestroyed {
            entity,
            region,
            reason: reason.0,
        })
    }

    fn apply_payload(&mut self, tick: u64, payload: &FactPayload) -> Result<(), ApplyError> {
        match payload {
            FactPayload::RegionIdBlockAssigned {
                region,
                first,
                size,
            } => {
                if *size != self.blocks.block_size()
                    || *first != self.blocks.blocks_assigned().wrapping_mul(*size)
                {
                    return Err(ApplyError("block does not follow the global counter"));
                }
                let block = IdBlock::new(*first, *size)
                    .map_err(|_| ApplyError("invalid identifier block"))?;
                let max_living = self.max_living;
                let entities = self
                    .regions
                    .entry(*region)
                    .or_insert_with(|| RegionEntities::new(RegionAllocator::new(), max_living));
                entities
                    .allocator_mut()
                    .add_block(block)
                    .map_err(|_| ApplyError("block overlaps the region"))?;
                self.blocks
                    .assign(&[*region])
                    .map_err(|_| ApplyError("global counter exhausted"))?;
                Ok(())
            }
            FactPayload::EntityCreated { entity, region, .. } => {
                let entities = self
                    .regions
                    .get_mut(region)
                    .ok_or(ApplyError("unknown region"))?;
                match entities.create() {
                    Ok(id) if id == *entity => Ok(()),
                    Ok(_) => Err(ApplyError("identifier differs from the allocation")),
                    Err(_) => Err(ApplyError("creation refused")),
                }
            }
            FactPayload::EntityDestroyed {
                entity,
                region,
                reason,
            } => self
                .regions
                .get_mut(region)
                .ok_or(ApplyError("unknown region"))?
                .destroy(*entity, tick, ReasonId(*reason), 0)
                .map_err(|_| ApplyError("disappearance refused")),
            // Other facts do not concern the entities.
            _ => Ok(()),
        }
    }
}

impl RegionState for EntityState {
    fn apply(&mut self, fact: &Fact) -> Result<(), ApplyError> {
        self.apply_payload(fact.tick(), fact.payload())
    }
}
