//! Entities of the kernel (`specs/noyau/entites.md`): an entity is only an
//! identifier; its state lives in tables per component. Allocation (lot 1), life cycle (lot 2).

mod alloc;
mod lifecycle;

pub use alloc::{AllocError, BlockAllocator, IdBlock, RegionAllocator, entity_id_from_u128};
pub use lifecycle::{LifecycleError, ReasonId, RegionEntities, Tombstone};
