//! Cost of the onboard radar on the starting world (`specs/noyau/radar-de-bord.md`, section 3.4):
//! RD-T08, run in release by `tools/verifier.sh`.

mod common;

use std::time::Instant;

use common::crews::{three_hours, underway, world};
use kernel::RadarImage;

/// Below this, an image per session and per tick is affordable (RD-T08).
const BUDGET_MS: u128 = 50;

/// RD-T08: for a crew member on the bridge of a vessel in flight, an image is computed in less
/// than 50 ms; the measure is printed.
#[test]
fn rd_t08_an_image_of_the_starting_world_is_cheap() {
    let (kernel, character) = underway();
    let time_ms = i64::try_from(three_hours() * world().time.region_tick_ms).expect("a time");
    let runs: u32 = 20;
    let start = Instant::now();
    let mut seen = 0;
    for _ in 0..runs {
        if let RadarImage::On { blips } = kernel.radar(character, time_ms) {
            seen = blips.len();
        } else {
            panic!("the radar is on");
        }
    }
    let each = start.elapsed().as_micros() / u128::from(runs);
    println!("RD-T08 : image du radar en {each} µs, {seen} plot(s)");
    assert!(each < BUDGET_MS * 1_000, "{each} µs");
}
