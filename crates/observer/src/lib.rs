//! Observation tool (`specs/noyau/outil-observation.md`): loads a world, plays a list of
//! intentions on the kernel and writes one HTML page showing the truth of the world. A
//! development tool, never a game surface.

mod intent_list;
mod page;

use std::path::{Path, PathBuf};

use po_catalog::Catalog;

pub use intent_list::{ListError, ListedIntent, parse};
pub use page::{Page, observe};

/// Region of the loaded world, the same as the server's.
pub const REGION: &str = "r1";

/// Why no page was written.
#[derive(Debug)]
pub enum RunError {
    World(world::LoadError),
    Database(world_db::DbError),
    List(ListError),
    PageUnwritable(PathBuf),
}

impl RunError {
    /// The error as a translated sentence (A12).
    pub fn message(&self, catalog: &Catalog) -> String {
        let rendered = match self {
            RunError::World(error) => {
                let location = error.location.as_ref().map(|at| {
                    let mut text = at.file.clone();
                    for part in [at.line.map(|l| l.to_string()), at.column.clone()]
                        .into_iter()
                        .flatten()
                    {
                        text.push(':');
                        text.push_str(&part);
                    }
                    text
                });
                catalog.render(
                    "observer.error.world",
                    &[
                        ("cause", error.cause.id().to_owned()),
                        ("location", location.unwrap_or_default()),
                    ],
                )
            }
            RunError::Database(error) => catalog.render(
                "observer.error.database",
                &[
                    ("cause", error.code().to_owned()),
                    ("location", error.location()),
                ],
            ),
            RunError::List(error) => {
                let index = error.index().map(|i| i.to_string()).unwrap_or_default();
                catalog.render(error.id(), &[("index", index)])
            }
            RunError::PageUnwritable(path) => catalog.render(
                "observer.error.page_unwritable",
                &[("path", path.display().to_string())],
            ),
        };
        rendered.text
    }
}

/// A refusal of the loader keeps its own message wherever the rows come from.
fn unreadable_world(error: world_db::DbError) -> RunError {
    match error {
        world_db::DbError::Load(error) => RunError::World(error),
        error => RunError::Database(error),
    }
}

/// Loads the world of the repository `data` from `origin`, plays the intentions of the file `intents` and writes the page
/// to `out`, the only file written (OBS-I1). Returns the identifiers that had no translation.
pub fn run(
    data: &Path,
    origin: &world_db::Origin,
    intents: &Path,
    out: &Path,
    catalog: &Catalog,
) -> Result<Vec<String>, RunError> {
    let world_data = world_db::read_world(data, origin).map_err(unreadable_world)?;
    let kernel = world::load_sources(REGION, &world_data.sources).map_err(RunError::World)?;
    let text =
        std::fs::read_to_string(intents).map_err(|_| RunError::List(ListError::Unreadable))?;
    let intentions = parse(&text).map_err(RunError::List)?;
    let page = observe(kernel, &intentions, catalog);
    std::fs::write(out, page.html).map_err(|_| RunError::PageUnwritable(out.to_owned()))?;
    Ok(page.missing)
}
