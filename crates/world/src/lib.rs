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
mod market;
mod notices;
mod population;
mod rescue;
mod retention;
mod sheets;
mod sources;
mod supply;
mod time;
mod validate;

#[cfg(test)]
mod tests;

pub use error::{Cause, LoadError, Location};
pub use facts::build_facts;
pub use notices::{Notice, notices};
pub use retention::{KeptSort, RetentionParameters, check_retention};
pub use sheets::{RowOrigin, sheet_directories};
pub use sources::{
    Definitions, Layout, Sources, Table, TextFile, read_definitions, read_schemas, read_sources,
};
pub use time::{TimeParameters, check_time, read_time};
pub use validate::validate;

use kernel::Kernel;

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

/// Reads the files of `layout`, then loads them.
pub fn load(region: &str, layout: &Layout) -> Result<Kernel, LoadError> {
    load_sources(region, &read_sources(layout)?)
}
