//! Port plans of the establishments with docks (`specs/noyau/plans-des-lieux.md`): place modules drawn by
//! hand, assembled from a recipe into one page. The tool writes nothing into the world.

mod assemble;
mod module;
mod page;
mod recipe;
mod style;

pub use assemble::{Placed, Port, Ring, Skeleton, assemble};
pub use module::{
    Connector, Module, Rect, Side, read_scene, read_sheets, sheet_text, stale_sheets, write_sheets,
};
pub use page::{layout, layout_for, layout_for_capacities, page, write_layout, write_page};
pub use recipe::Recipe;
pub use style::{Style, Styles};
mod docking;
pub use docking::dock_capacities;

/// Stored with a materialized layout so later code can distinguish its generator revision.
pub const GENERATOR_VERSION: &str = concat!("places/", env!("CARGO_PKG_VERSION"), "/compact-1");

/// Why the tool stopped: a stable key and what it is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub reason: &'static str,
    pub detail: String,
}

fn refuse<T>(reason: &'static str, detail: impl Into<String>) -> Result<T, Error> {
    Err(Error {
        reason,
        detail: detail.into(),
    })
}

/// FNV-1a over the bytes of a text: the checksum of a scene, the draw entity of a base.
fn fingerprint(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}
