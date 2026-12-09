//! The first loop of the starting world (industry, economy, trade, transport) is reproducible:
//! the same starting world gives the same facts, and a restart from a snapshot taken in the
//! middle of the loop gives the same continuation (`.claude/rules/noyau.md`).

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use kernel::Kernel;
use server::starting::{self, StartingWorld};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn world() -> &'static StartingWorld {
    static WORLD: OnceLock<StartingWorld> = OnceLock::new();
    WORLD.get_or_init(|| starting::load(&root()).expect("the starting world loads"))
}

/// The tick `hours` world hours after the start.
fn after(world: &StartingWorld, hours: u64) -> u64 {
    let start = world
        .kernel
        .fact_log()
        .iter()
        .last()
        .map_or(0, |f| f.tick());
    start + hours * 3_600_000 / world.time.region_tick_ms
}

fn advanced(mut kernel: Kernel, tick: u64) -> Kernel {
    kernel.advance_to(tick).expect("the world advances");
    kernel
}

#[test]
fn the_loop_is_reproducible_from_the_start_and_from_a_snapshot() {
    let world = world();
    let middle = after(world, 24);
    let end = after(world, 48);
    let mut first = advanced(world.kernel.clone(), middle);
    let second = advanced(world.kernel.clone(), middle);
    assert_eq!(first.fact_log(), second.fact_log());

    let snapshot = first.snapshot(middle).expect("taken");
    let log = first.fact_log().clone();
    let restored = Kernel::restore(&snapshot, log.clone(), log.head()).expect("restored");
    let first = advanced(first, end);
    let restored = advanced(restored, end);
    assert_eq!(restored.fact_log(), first.fact_log());
}
