//! Command line of the history of the starting world
//! (`specs/noyau/histoire-du-monde-de-depart.md`). Every message comes from the catalogue (A12).

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use po_catalog::Catalog;

#[derive(Parser)]
struct Cli {
    // Repository root: the schemas, the catalogue and `data/monde-depart/`.
    #[arg(long)]
    data: PathBuf,
    // Weeks of world time to compute; a setting of the tool.
    #[arg(long, default_value_t = 1)]
    weeks: u64,
    // History file to write (replaced if it exists).
    #[arg(long)]
    out: Option<PathBuf>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let catalog = Catalog::french();
    let out = cli
        .out
        .unwrap_or_else(|| cli.data.join("data/astronomy/map_history_depart.json"));
    match observer::starting_history(&cli.data, cli.weeks, &out) {
        Ok(notices) => {
            // Codes, not sentences: they go out as they are.
            for notice in notices {
                eprintln!("{notice}");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{}", error.message(&catalog));
            ExitCode::FAILURE
        }
    }
}
