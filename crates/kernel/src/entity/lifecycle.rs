//! Life cycle of the entities of one region (`specs/noyau/entites.md`:
//! EN-E04, EN-E07, EN-I2, EN-I11, Q2, Q4, Q7, Q12).
//!
//! An entity is only an identifier. Creation allocates the next identifier of
//! the region; disappearance leaves a tombstone and the identifier is never
//! allocated again. Every refusal leaves the state unchanged. Facts and
//! components are not here yet.

use alloc::collections::{BTreeMap, BTreeSet};
use serde::{Deserialize, Serialize};

use super::alloc::{AllocError, RegionAllocator};
use crate::fact::EntityId;

/// Identifier of a named reason of a registry (data). No displayable text (A12).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ReasonId(pub u32);

/// What remains of a vanished entity: when and why, as integers (Q4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tombstone {
    pub tick: u64,
    pub reason: ReasonId,
}

/// Why a life-cycle operation was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LifecycleError {
    /// The allocator refused (EN-E05, EN-E16).
    Alloc(AllocError),
    /// The region already holds its maximum of living entities (Q7).
    RegionFull,
    /// The entity is not living (never created, or already vanished).
    NotLiving,
    /// Quantities are still held: they must be settled by conservation facts first (CO-I2).
    HoldingsOutstanding,
}

impl From<AllocError> for LifecycleError {
    fn from(error: AllocError) -> LifecycleError {
        LifecycleError::Alloc(error)
    }
}

/// The living entities, the tombstones and the allocator of one region.
/// Ordered tables, never hashed (EN-E06).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegionEntities {
    allocator: RegionAllocator,
    living: BTreeSet<EntityId>,
    tombstones: BTreeMap<EntityId, Tombstone>,
    max_living: u64,
}

impl RegionEntities {
    /// `max_living` is data (Q7), fixed after the first G1 test bench.
    pub fn new(allocator: RegionAllocator, max_living: u64) -> RegionEntities {
        RegionEntities {
            allocator,
            living: BTreeSet::new(),
            tombstones: BTreeMap::new(),
            max_living,
        }
    }

    pub fn allocator_mut(&mut self) -> &mut RegionAllocator {
        &mut self.allocator
    }

    pub fn allocator(&self) -> &RegionAllocator {
        &self.allocator
    }

    pub fn is_living(&self, id: EntityId) -> bool {
        self.living.contains(&id)
    }

    pub fn living(&self) -> impl Iterator<Item = EntityId> + '_ {
        self.living.iter().copied()
    }

    pub fn living_count(&self) -> u64 {
        self.living.len() as u64
    }

    pub fn tombstone(&self, id: EntityId) -> Option<&Tombstone> {
        self.tombstones.get(&id)
    }

    pub fn tombstone_count(&self) -> u64 {
        self.tombstones.len() as u64
    }

    /// Creates an entity: the next identifier of the region.
    pub fn create(&mut self) -> Result<EntityId, LifecycleError> {
        if self.living_count() >= self.max_living {
            return Err(LifecycleError::RegionFull);
        }
        let id = self.allocator.allocate()?;
        self.living.insert(id);
        Ok(id)
    }

    /// Makes a living entity vanish at `tick`. `outstanding_holdings` is the
    /// number of non-zero quantities it still holds: they must be settled first.
    pub fn destroy(
        &mut self,
        id: EntityId,
        tick: u64,
        reason: ReasonId,
        outstanding_holdings: u64,
    ) -> Result<(), LifecycleError> {
        if !self.living.contains(&id) {
            return Err(LifecycleError::NotLiving);
        }
        if outstanding_holdings != 0 {
            return Err(LifecycleError::HoldingsOutstanding);
        }
        self.living.remove(&id);
        self.tombstones.insert(id, Tombstone { tick, reason });
        Ok(())
    }
}
