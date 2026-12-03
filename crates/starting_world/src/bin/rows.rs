//! Writes the rows of the starting world, one JSON file per table
//! (`specs/noyau/carte-monde-de-depart.md`, section 2.1):
//! `rows <starting-world dir> <catalogue dir> <root> <output dir>`.

use std::path::Path;
use std::process::ExitCode;

use starting_world::{Sources, load, write_rows};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [data, catalogue, root, out] = args.as_slice() else {
        eprintln!("usage: rows <starting-world dir> <catalogue dir> <root> <output dir>");
        return ExitCode::FAILURE;
    };
    let Ok(root) = root.parse::<u64>() else {
        eprintln!("refusal: the root is not a whole number: {root}");
        return ExitCode::FAILURE;
    };
    let written = Sources::read(Path::new(data), Path::new(catalogue))
        .and_then(|sources| load(&sources, root))
        .and_then(|rows| {
            write_rows(&rows, Path::new(out))?;
            Ok(rows)
        });
    match written {
        Ok(rows) => {
            for (table, lines) in &rows {
                println!("{table}: {}", lines.len());
            }
            ExitCode::SUCCESS
        }
        Err(refusal) => {
            eprintln!("refusal: {} ({})", refusal.reason, refusal.detail);
            ExitCode::FAILURE
        }
    }
}
