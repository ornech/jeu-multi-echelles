//! Entities of the kernel (`specs/noyau/entites.md`): an entity is only an
//! identifier; its state lives in tables per component. Lot 1: allocation.

mod alloc;

pub use alloc::{AllocError, BlockAllocator, IdBlock, RegionAllocator, entity_id_from_u128};
