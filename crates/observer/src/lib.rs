//! Observation tool (`specs/noyau/outil-observation.md`, `outil-observation-courbes.md`): loads
//! a world, plays a list of intentions on the kernel, advances world time and writes one HTML
//! page showing the truth of the world. A development tool, never a game surface.

mod curve;
mod history;
mod intent_list;
mod page;

use std::path::{Path, PathBuf};

use kernel::TickDuration;
use po_catalog::Catalog;

pub use history::history;
pub use intent_list::{ListError, ListedIntent, parse};
pub use page::{Page, observe};

/// Region of the loaded world, the same as the server's.
pub const REGION: &str = "r1";

/// A week of world time, in milliseconds.
const WEEK_MS: u64 = 604_800_000;

/// The tick that ends `weeks` weeks of world time; `None` if no tick can count that far.
fn horizon(weeks: u64) -> Option<u64> {
    weeks.checked_mul(WEEK_MS / TickDuration::REGION_DEFAULT_MS)
}

/// Why no page was written.
#[derive(Debug)]
pub enum RunError {
    World(world::LoadError),
    /// The genesis refused the files of the starting world.
    Genesis(starting_world::LoadError),
    Database(world_db::DbError),
    List(ListError),
    /// The requested duration has more ticks than an integer can count.
    Duration,
    /// Rule failures and market refusals met while world time advanced.
    TimeAdvance {
        failures: usize,
        refusals: usize,
    },
    PageUnwritable(PathBuf),
    HistoryUnwritable(PathBuf),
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
            RunError::Genesis(error) => catalog.render(
                "observer.error.genesis",
                &[
                    ("reason", error.reason.to_owned()),
                    ("detail", error.detail.clone()),
                ],
            ),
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
            RunError::Duration => catalog.render("observer.error.duration", &[]),
            RunError::TimeAdvance { failures, refusals } => catalog.render(
                "observer.error.time_advance",
                &[
                    ("failures", failures.to_string()),
                    ("refusals", refusals.to_string()),
                ],
            ),
            RunError::PageUnwritable(path) => catalog.render(
                "observer.error.page_unwritable",
                &[("path", path.display().to_string())],
            ),
            RunError::HistoryUnwritable(path) => catalog.render(
                "observer.error.history_unwritable",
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

/// What a run that wrote its page has to report.
#[derive(Debug)]
pub struct Report {
    /// Identifiers that had no translation.
    pub missing: Vec<String>,
    /// World data the loading left out.
    pub notices: Vec<world::Notice>,
}

/// Loads the world of the repository `data` from `origin`, plays the intentions of the file
/// `intents`, advances world time to `weeks` weeks if given, and writes the page to `out`, the
/// only file written (OBS-I1).
pub fn run(
    data: &Path,
    origin: &world_db::Origin,
    intents: &Path,
    weeks: Option<u64>,
    out: &Path,
    catalog: &Catalog,
) -> Result<Report, RunError> {
    let world_data = world_db::read_world(data, origin).map_err(unreadable_world)?;
    let kernel = world::load_sources(REGION, &world_data.sources).map_err(RunError::World)?;
    let text =
        std::fs::read_to_string(intents).map_err(|_| RunError::List(ListError::Unreadable))?;
    let intentions = parse(&text).map_err(RunError::List)?;
    let page = observe(kernel, &intentions, weeks, catalog)?;
    std::fs::write(out, page.html).map_err(|_| RunError::PageUnwritable(out.to_owned()))?;
    Ok(Report {
        missing: page.missing,
        notices: world::notices(&world_data.sources),
    })
}

/// Loads the world of the repository `data` from `origin`, advances world time to `weeks` weeks
/// without any intention, and writes the history to `out`, the only file written (PH-I2).
pub fn prehistory(
    data: &Path,
    origin: &world_db::Origin,
    weeks: u64,
    out: &Path,
) -> Result<Vec<world::Notice>, RunError> {
    // World time is counted in milliseconds by a signed integer.
    let end_ms = weeks
        .checked_mul(WEEK_MS)
        .filter(|ms| i64::try_from(*ms).is_ok())
        .ok_or(RunError::Duration)?;
    let end = horizon(weeks).ok_or(RunError::Duration)?;
    let world_data = world_db::read_world(data, origin).map_err(unreadable_world)?;
    let mut kernel = world::load_sources(REGION, &world_data.sources).map_err(RunError::World)?;
    page::advance(&mut kernel, end)?;
    write_history(&kernel, &[], end_ms, out)?;
    Ok(world::notices(&world_data.sources))
}

/// Loads the starting world of the repository `data` as the server does, advances world time
/// to `weeks` weeks without any player, and writes its history to `out`, the only file written
/// (`specs/noyau/histoire-du-monde-de-depart.md`, HDD-I2).
pub fn starting_history(
    data: &Path,
    weeks: u64,
    out: &Path,
) -> Result<Vec<world::Notice>, RunError> {
    let end_ms = weeks
        .checked_mul(WEEK_MS)
        .filter(|ms| i64::try_from(*ms).is_ok())
        .ok_or(RunError::Duration)?;
    let end = horizon(weeks).ok_or(RunError::Duration)?;
    let mut loaded = world::starting::load(data).map_err(|error| match error {
        world::starting::StartingError::Genesis(error) => RunError::Genesis(error),
        world::starting::StartingError::World(error) => RunError::World(error),
        world::starting::StartingError::Layout(detail) => {
            RunError::Genesis(starting_world::LoadError {
                reason: "place_layout",
                detail,
            })
        }
    })?;
    page::advance(&mut loaded.kernel, end)?;
    write_history(&loaded.kernel, &loaded.objects, end_ms, out)?;
    Ok(world::notices(&loaded.sources))
}

/// Writes the history of `kernel`, whose zero state holds `zero`, to `out`; the missing
/// directories of the path are created.
fn write_history(
    kernel: &kernel::Kernel,
    zero: &[kernel::FactPayload],
    end_ms: u64,
    out: &Path,
) -> Result<(), RunError> {
    let facts: Vec<&kernel::Fact> = kernel.fact_log().iter().collect();
    let unwritable = |_| RunError::HistoryUnwritable(out.to_owned());
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent).map_err(unwritable)?;
    }
    std::fs::write(out, history(zero, &facts, end_ms)).map_err(unwritable)
}
