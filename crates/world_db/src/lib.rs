//! World data in PostgreSQL (`specs/noyau/stockage-du-monde-postgresql.md`): the JSON files
//! are the source of truth, this crate rebuilds the tables from them and reads them back as the
//! sources of the loader. Only this crate talks to the database; neither the kernel nor the
//! loader depends on it.

mod config;
mod error;
mod files;
mod store;

use std::path::{Path, PathBuf};

use world::{Layout, Sources, TimeParameters};

pub use config::{PgConfig, default_path};
pub use error::DbError;
pub use store::{Drift, DriftKind, check, file_notices, import, read};

/// Name of the configuration file of the game database.
pub const CONFIG_NAME: &str = "world.json";

/// What a program needs from the world data at start.
#[derive(Clone, Debug)]
pub struct WorldData {
    pub sources: Sources,
    pub time: TimeParameters,
}

/// Where the rows and the parameters are read. There is no fallback from one to the other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Origin {
    /// The database; `None` is the default configuration file.
    Database(Option<PathBuf>),
    Files,
}

/// Command-line options shared by the programs that load a world.
#[derive(Clone, Debug, clap::Args)]
pub struct OriginArgs {
    /// Database connection file; default `$XDG_CONFIG_HOME/sillage/world.json`.
    #[arg(long)]
    pg_config: Option<PathBuf>,
    /// Reads the JSON files instead of the database (tests, machines without a server).
    #[arg(long, conflicts_with = "pg_config")]
    from_files: bool,
}

impl OriginArgs {
    pub fn origin(self) -> Origin {
        if self.from_files {
            Origin::Files
        } else {
            Origin::Database(self.pg_config)
        }
    }
}

/// Reads the world data of the repository rooted at `root` from `origin`.
pub fn read_world(root: &Path, origin: &Origin) -> Result<WorldData, DbError> {
    let layout = Layout::under(root);
    match origin {
        Origin::Files => Ok(WorldData {
            sources: world::read_sources(&layout)?,
            time: world::read_time(&layout)?,
        }),
        Origin::Database(path) => {
            let path = path.clone().unwrap_or_else(|| default_path(CONFIG_NAME));
            read(&PgConfig::load(&path)?, root)
        }
    }
}
