//! Command line of the observation tool. Every message comes from the catalogue (A12).

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use po_catalog::Catalog;

#[derive(Parser)]
struct Cli {
    /// Root holding the schemas, the catalogue and the reference world.
    #[arg(long)]
    data: PathBuf,
    #[command(flatten)]
    origin: world_db::OriginArgs,
    /// Intention list (JSON).
    #[arg(long)]
    intents: PathBuf,
    /// Weeks of world time to reach once the intentions are played.
    #[arg(long)]
    weeks: Option<u64>,
    /// HTML page to write (replaced if it exists).
    #[arg(long)]
    out: PathBuf,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let catalog = Catalog::french();
    let origin = cli.origin.origin();
    let run = observer::run(
        &cli.data,
        &origin,
        &cli.intents,
        cli.weeks,
        &cli.out,
        &catalog,
    );
    match run {
        Ok(report) => {
            // Codes, not sentences: they go out as they are.
            for notice in report.notices {
                eprintln!("{notice}");
            }
            for id in report.missing {
                let warning = catalog.render("observer.warning.missing_translation", &[("id", id)]);
                eprintln!("{}", warning.text);
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{}", error.message(&catalog));
            ExitCode::FAILURE
        }
    }
}
