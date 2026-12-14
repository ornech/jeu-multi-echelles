//! The deck plan of each vessel class, as the loader builds it (`specs/noyau/outil-plans.md`,
//! section 3): `plans <root> [--catalogue <directory>]` loads the reference world and writes, in
//! JSON, the plan each class fact carries; a refusal goes to the error output.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;

use kernel::FactPayload;
use world::graph::{self, Failure};
use world::{Layout, load};

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(root) = args.next() else {
        eprintln!("usage : plans <root> [--catalogue <directory> | --graphe [--check]]");
        return ExitCode::from(2);
    };
    let mut layout = Layout::under(&PathBuf::from(&root));
    match (args.next().as_deref(), args.next()) {
        (Some("--graphe"), mode) => return graphe(&PathBuf::from(root), mode.as_deref()),
        (None, _) => {}
        (Some("--catalogue"), Some(directory)) => layout.catalogue = PathBuf::from(directory),
        _ => {
            eprintln!("usage : plans <root> [--catalogue <directory> | --graphe [--check]]");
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

/// `plans <root> --graphe`: writes the `graphe` section of each class sheet from its scene;
/// with `--check`, writes nothing and fails when a sheet differs from what the scene gives.
fn graphe(root: &std::path::Path, mode: Option<&str>) -> ExitCode {
    let check = match mode {
        None => false,
        Some("--check") => true,
        Some(_) => {
            eprintln!("usage : plans <root> --graphe [--check]");
            return ExitCode::from(2);
        }
    };
    let sheets = match graph::generated_sheets(root) {
        Ok(sheets) => sheets,
        Err(Failure::Unreadable(what)) => {
            eprintln!("illisible : {what}");
            return ExitCode::FAILURE;
        }
        Err(Failure::Refused { class, cause }) => {
            eprintln!("refus : scène de la classe {class} : {cause:?}");
            return ExitCode::FAILURE;
        }
    };
    let mut stale = false;
    for (path, text) in sheets {
        if std::fs::read_to_string(&path).is_ok_and(|current| current == text) {
            continue;
        }
        if check {
            eprintln!("périmé : {}", path.display());
            stale = true;
        } else if let Err(error) = std::fs::write(&path, text) {
            eprintln!("{} : {error}", path.display());
            return ExitCode::FAILURE;
        }
    }
    if stale {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
