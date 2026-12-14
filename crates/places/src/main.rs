//! `places sheets` writes the sheets of the module scenes; `places draw <root> <page>` draws the
//! port plans; `places layout <root> <file>` writes them as data for the visit of a port. All run
//! from the root of the repository.

use std::path::Path;
use std::process::ExitCode;

const SCENES: &str = "client/lieux";
const SHEETS: &str = "data/lieux/modules";
const RECIPE: &str = "data/lieux/port.json";
const STYLES: &str = "data/lieux/styles.json";
const WORLD: &str = "data/monde-depart";
const CATALOGUE: &str = "data/catalogue";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let done = match words[..] {
        ["sheets"] => places::write_sheets(Path::new(SCENES), Path::new(SHEETS))
            .map(|count| format!("sheets: {count}"))
            .map_err(|e| format!("{}: {}", e.reason, e.detail)),
        ["draw", root, page] => {
            draw(root, Path::new(page), false).map(|()| format!("page: {page}"))
        }
        ["layout", root, file] => {
            draw(root, Path::new(file), true).map(|()| format!("layout: {file}"))
        }
        _ => Err("usage: places sheets | places draw <root> <page.html> | places layout <root> <file.json>".to_string()),
    };
    match done {
        Ok(message) => {
            println!("{message}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn draw(root: &str, target: &Path, as_data: bool) -> Result<(), String> {
    let root: u64 = root.parse().map_err(|_| format!("not a root: {root}"))?;
    let tool = |e: places::Error| format!("{}: {}", e.reason, e.detail);
    let world = |e: starting_world::LoadError| format!("{}: {}", e.reason, e.detail);
    let sources = starting_world::Sources::read(Path::new(WORLD), Path::new(CATALOGUE));
    let sources = sources.map_err(world)?;
    let mut bases = starting_world::settlements::settlements(&sources).map_err(world)?;
    bases.extend(starting_world::settlements::sites(&sources, root).map_err(world)?);
    let modules = places::read_sheets(Path::new(SHEETS)).map_err(tool)?;
    let text = std::fs::read_to_string(RECIPE).map_err(|e| format!("{RECIPE}: {e}"))?;
    let recipe = places::Recipe::parse(&text, &modules).map_err(tool)?;
    if as_data {
        let text = std::fs::read_to_string(STYLES).map_err(|e| format!("{STYLES}: {e}"))?;
        let styles = places::Styles::parse(&text).map_err(tool)?;
        let layout = places::layout(&bases, &recipe, &styles, &modules, root).map_err(tool)?;
        return places::write_layout(target, &layout).map_err(tool);
    }
    let page = places::page(&bases, &recipe, &modules, root).map_err(tool)?;
    places::write_page(target, &page).map_err(tool)
}
