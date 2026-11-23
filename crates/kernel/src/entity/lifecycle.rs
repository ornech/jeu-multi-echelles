//! Life cycle of the entities of one region (`specs/noyau/entites.md`:
//! EN-E04, EN-E07, EN-I2, EN-I11, Q2, Q4, Q7, Q12).
//!
//! An entity is only an identifier. Creation allocates the next identifier of
//! the region; disappearance leaves a tombstone and the identifier is never
//! allocated again. Every refusal leaves the state unchanged. Facts and
//! components are not here yet.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

use super::alloc::{AllocError, RegionAllocator};
use crate::fact::EntityId;
use crate::rng::{RngError, tick_order};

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
/// Ordered tables, never hashed (EN-E06). The index of the deadlines is not
/// serialized: it is rebuilt from the deadlines (EN-E11), so the fingerprint
/// of the state does not count it twice.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RegionEntitiesRaw")]
pub struct RegionEntities {
    allocator: RegionAllocator,
    living: BTreeSet<EntityId>,
    #[serde(with = "super::pairs")]
    tombstones: BTreeMap<EntityId, Tombstone>,
    max_living: u64,
    /// Wake-up deadline per entity (EN-E10).
    #[serde(with = "super::pairs")]
    deadlines: BTreeMap<EntityId, u64>,
    /// Index of the deadlines, ordered by (deadline tick, identifier). Always
    /// consistent with `deadlines`.
    #[serde(skip_serializing)]
    schedule: BTreeSet<(u64, EntityId)>,
}

/// Unvalidated form of `RegionEntities`: what a snapshot contains.
#[derive(Deserialize)]
struct RegionEntitiesRaw {
    allocator: RegionAllocator,
    living: BTreeSet<EntityId>,
    #[serde(with = "super::pairs")]
    tombstones: BTreeMap<EntityId, Tombstone>,
    max_living: u64,
    #[serde(with = "super::pairs")]
    deadlines: BTreeMap<EntityId, u64>,
}

impl TryFrom<RegionEntitiesRaw> for RegionEntities {
    type Error = &'static str;

    /// Refuses an incoherent snapshot (EN-E11): an identifier never handed
    /// out, living and vanished at once, a deadline for a non-living entity,
    /// more living entities than the maximum. Rebuilds the index of deadlines.
    fn try_from(raw: RegionEntitiesRaw) -> Result<RegionEntities, &'static str> {
        if raw.living.len() as u64 > raw.max_living {
            return Err("more living entities than the maximum");
        }
        let known = |id: &EntityId| raw.allocator.was_allocated(*id);
        if !raw.living.iter().all(known) || !raw.tombstones.keys().all(known) {
            return Err("entity identifier never allocated by the region");
        }
        if raw.living.iter().any(|id| raw.tombstones.contains_key(id)) {
            return Err("entity both living and vanished");
        }
        if raw.deadlines.keys().any(|id| !raw.living.contains(id)) {
            return Err("deadline of an entity that is not living");
        }
        let schedule = raw.deadlines.iter().map(|(&id, &d)| (d, id)).collect();
        Ok(RegionEntities {
            allocator: raw.allocator,
            living: raw.living,
            tombstones: raw.tombstones,
            max_living: raw.max_living,
            deadlines: raw.deadlines,
            schedule,
        })
    }
}

impl RegionEntities {
    /// `max_living` is data (Q7), fixed after the first G1 test bench.
    pub fn new(allocator: RegionAllocator, max_living: u64) -> RegionEntities {
        RegionEntities {
            allocator,
            living: BTreeSet::new(),
            tombstones: BTreeMap::new(),
            max_living,
            deadlines: BTreeMap::new(),
            schedule: BTreeSet::new(),
        }
    }

    pub fn max_living(&self) -> u64 {
        self.max_living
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
        self.unschedule(id);
        self.tombstones.insert(id, Tombstone { tick, reason });
        Ok(())
    }

    /// Sets the wake-up deadline of a living entity (replaces any previous one).
    pub fn schedule(&mut self, id: EntityId, deadline: u64) -> Result<(), LifecycleError> {
        if !self.living.contains(&id) {
            return Err(LifecycleError::NotLiving);
        }
        self.unschedule(id);
        self.deadlines.insert(id, deadline);
        self.schedule.insert((deadline, id));
        Ok(())
    }

    /// Removes the deadline of an entity, if any.
    pub fn unschedule(&mut self, id: EntityId) {
        if let Some(deadline) = self.deadlines.remove(&id) {
            self.schedule.remove(&(deadline, id));
        }
    }

    pub fn deadline(&self, id: EntityId) -> Option<u64> {
        self.deadlines.get(&id).copied()
    }

    /// The index of the deadlines, in (deadline, identifier) order.
    pub fn schedule_index(&self) -> impl Iterator<Item = (u64, EntityId)> + '_ {
        self.schedule.iter().copied()
    }

    /// Active entities at `tick` (EN-E10, G1): those whose deadline is at most
    /// `tick`, in ascending identifier order. A function of the state alone.
    pub fn active_at(&self, tick: u64) -> Vec<EntityId> {
        let mut active: Vec<EntityId> = self
            .schedule
            .range(..=(tick, EntityId(u64::MAX)))
            .map(|&(_, id)| id)
            .collect();
        active.sort();
        active
    }

    /// Processing order of the active entities at `tick` (HC, D2): "order-tick"
    /// key, ties broken by ascending identifier.
    pub fn processing_order(
        &self,
        seed: u64,
        region_id: u64,
        tick: u64,
    ) -> Result<Vec<EntityId>, RngError> {
        tick_order(seed, region_id, tick, &self.active_at(tick))
    }
}

/// Table of one component: the state of the entities, ordered by identifier
/// (EN-E06, EN-I8). Only living entities may hold a component.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComponentTable<C> {
    #[serde(
        with = "super::pairs",
        bound(serialize = "C: Serialize", deserialize = "C: Deserialize<'de>")
    )]
    rows: BTreeMap<EntityId, C>,
}

impl<C> Default for ComponentTable<C> {
    fn default() -> ComponentTable<C> {
        ComponentTable {
            rows: BTreeMap::new(),
        }
    }
}

impl<C> ComponentTable<C> {
    pub fn new() -> ComponentTable<C> {
        ComponentTable::default()
    }

    /// Sets the component of a living entity; returns the previous value.
    pub fn insert(
        &mut self,
        entities: &RegionEntities,
        id: EntityId,
        value: C,
    ) -> Result<Option<C>, LifecycleError> {
        if !entities.is_living(id) {
            return Err(LifecycleError::NotLiving);
        }
        Ok(self.rows.insert(id, value))
    }

    pub fn get(&self, id: EntityId) -> Option<&C> {
        self.rows.get(&id)
    }

    /// To be called for a vanished entity (EN-I11); returns the removed value.
    pub fn remove(&mut self, id: EntityId) -> Option<C> {
        self.rows.remove(&id)
    }

    /// Ascending identifier order.
    pub fn iter(&self) -> impl Iterator<Item = (EntityId, &C)> {
        self.rows.iter().map(|(&id, value)| (id, value))
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}
