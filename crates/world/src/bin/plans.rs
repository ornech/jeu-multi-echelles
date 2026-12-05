//! The deck plan of each vessel class, as the loader builds it (`specs/noyau/outil-plans.md`,
//! section 3): `plans <root> [--catalogue <directory>]` loads the reference world and writes, in
//! JSON, the plan each class fact carries; a refusal goes to the error output.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;

use kernel::FactPayload;
use world::{Layout, load};

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(root) = args.next() else {
        eprintln!("usage : plans <root> [--catalogue <directory>]");
        return ExitCode::from(2);
    };
    let mut layout = Layout::under(&PathBuf::from(root));
    match (args.next().as_deref(), args.next()) {
        (None, _) => {}
        (Some("--catalogue"), Some(directory)) => layout.catalogue = PathBuf::from(directory),
        _ => {
            eprintln!("usage : plans <root> [--catalogue <directory>]");
            return ExitCode::from(2);
        }
    }
    let kernel = match load("r1", &layout) {
        Ok(kernel) => kernel,
        Err(error) => {
            let (file, field) = error.location.as_ref().map_or((String::new(), None), |at| {
                (at.file.clone(), at.column.clone())
            });
            eprintln!(
                "refus : {} {file} {}",
                error.cause.id(),
                field.unwrap_or_default()
            );
            return ExitCode::FAILURE;
        }
    };
    let plans: BTreeMap<&str, _> = kernel
        .fact_log()
        .facts()
        .iter()
        .filter_map(|fact| match fact.payload() {
            FactPayload::VesselClassDefined {
                vessel_class, plan, ..
            } => Some((vessel_class.as_str(), plan)),
            _ => None,
        })
        .collect();
    match serde_json::to_string(&plans) {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
