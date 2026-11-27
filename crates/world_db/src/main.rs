//! `world_db import` rebuilds the database from the files; `world_db check` lists the files that
//! changed since. Output is made of codes and paths only (A12).

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use world_db::{CONFIG_NAME, DbError, PgConfig, default_path};

#[derive(Parser)]
#[command(name = "world_db")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(clap::Args)]
struct Target {
    /// Repository root holding `data/` and `schemas/`.
    #[arg(long)]
    data: PathBuf,
    /// Connection file; default `$XDG_CONFIG_HOME/sillage/world.json`.
    #[arg(long)]
    pg_config: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Command {
    /// Drops and rebuilds the `monde` schema from the files.
    Import(Target),
    /// Fails when the files differ from the last import.
    Check(Target),
}

fn config(target: &Target) -> Result<PgConfig, DbError> {
    let path = target
        .pg_config
        .clone()
        .unwrap_or_else(|| default_path(CONFIG_NAME));
    PgConfig::load(&path)
}

fn run(command: Command) -> Result<bool, DbError> {
    match command {
        Command::Import(target) => {
            for notice in world_db::import(&config(&target)?, &target.data)? {
                eprintln!("{notice}");
            }
            Ok(true)
        }
        Command::Check(target) => {
            let drifts = world_db::check(&config(&target)?, &target.data)?;
            for drift in &drifts {
                eprintln!("{} {}", drift.kind.code(), drift.file);
            }
            for notice in world_db::file_notices(&target.data) {
                eprintln!("{notice}");
            }
            Ok(drifts.is_empty())
        }
    }
}

fn main() -> ExitCode {
    match run(Cli::parse().command) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
