//! World loader: reads `data/catalogue/`, `data/monde-reference/`, `regles/` and
//! `schemas/facts/`, checks the tables against `schemas/tables/`, turns all into facts and submits them to
//! the kernel (`Kernel::from_genesis`). The kernel never reads a file; this
//! crate is the only one that does, and the kernel does not depend on it. Specifications:
//! `specs/noyau/controles-des-donnees-du-monde.md`, `specs/noyau/fiches-de-catalogue.md`.

mod cargo;
mod constraints;
mod credit;
mod distress;
mod error;
mod facts;
mod flight;
pub mod graph;
pub mod item_looks;
mod market;
mod notices;
pub mod place_layouts;
mod population;
mod presence;
mod radar;
mod rescue;
mod retention;
mod routine;
mod sheets;
mod sources;
pub mod starting;
mod supply;
mod time;
mod validate;

#[cfg(test)]
mod tests;

pub use error::{Cause, LoadError, Location};
pub use facts::{CLIENT_FUNCTIONS, build_facts, build_zero_state};
pub use notices::{Notice, notices};
pub use retention::{KeptSort, RetentionParameters, check_retention};
pub use sheets::{RowOrigin, sheet_directories};
pub use sources::{
    Definitions, Layout, Sources, Table, TextFile, read_definitions, read_schemas, read_sources,
};
pub use time::{TimeParameters, check_time, read_time};
pub use validate::validate;

use kernel::{Kernel, KernelSnapshot};

/// Checks `sources`, builds the facts and submits them, then applies the constraints of the
/// table schemas. Nothing is submitted when the data fails the first checks, and no kernel is
/// returned when it is refused.
pub fn load_sources(region: &str, sources: &Sources) -> Result<Kernel, LoadError> {
    validate(sources)?;
    let facts = build_facts(sources)?;
    let kernel =
        Kernel::from_genesis(region, facts).map_err(|e| LoadError::new(Cause::Genesis(e)))?;
    constraints::check(sources).map_err(|e| sources.locate(e))?;
    Ok(kernel)
}

/// Checks `sources`, records the facts of the catalogue, then imports the objects of the
/// starting world as the zero state (`specs/noyau/genese-du-monde-de-depart.md`, section 2):
/// the kernel returned holds the definitions, then the checkpoint of tick 0; the snapshot is
/// the zero state a replay starts from.
pub fn load_zero_state(
    region: &str,
    sources: &Sources,
) -> Result<(Kernel, KernelSnapshot), LoadError> {
    validate(sources)?;
    let (definitions, objects) = build_zero_state(sources)?;
    let mut kernel =
        Kernel::from_genesis(region, definitions).map_err(|e| LoadError::new(Cause::Genesis(e)))?;
    let snapshot = kernel
        .import_zero_state_with_health(objects, sources.crew_max_hp)
        .map_err(|e| LoadError::new(Cause::ZeroState(e)))?;
    constraints::check(sources).map_err(|e| sources.locate(e))?;
    Ok((kernel, snapshot))
}

/// The audit of a zero state (section 4): rebuilds it from `sources` and compares its
/// fingerprint with `recorded`, the one the checkpoint of tick 0 carries. A difference is a
/// refusal, never a world loaded in silence.
pub fn audit_zero_state(region: &str, sources: &Sources, recorded: &str) -> Result<(), LoadError> {
    let (_, snapshot) = load_zero_state(region, sources)?;
    if snapshot.state_hash().to_hex() == recorded {
        Ok(())
    } else {
        Err(LoadError::new(Cause::ZeroStateMismatch))
    }
}

/// Reads the files of `layout`, then loads them.
pub fn load(region: &str, layout: &Layout) -> Result<Kernel, LoadError> {
    load_sources(region, &read_sources(layout)?)
}
