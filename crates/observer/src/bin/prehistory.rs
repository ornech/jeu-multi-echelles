//! Command line of the prehistory launcher. Every message comes from the catalogue (A12).

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use po_catalog::Catalog;

#[derive(Parser)]
struct Cli {
    // Root holding the schemas, the catalogue and the reference world.
    #[arg(long)]
    data: PathBuf,
    #[command(flatten)]
    origin: world_db::OriginArgs,
    // Weeks of world time to compute; a setting of the tool.
    #[arg(long, default_value_t = 520)]
    weeks: u64,
    // History file to write (replaced if it exists).
    #[arg(long)]
    out: Option<PathBuf>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let catalog = Catalog::french();
    let origin = cli.origin.origin();
    let out = cli
        .out
        .unwrap_or_else(|| cli.data.join("data/astronomy/map_history.json"));
    match observer::prehistory(&cli.data, &origin, cli.weeks, &out) {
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
