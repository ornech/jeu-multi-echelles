//! Technical guarantees of `specs/noyau/positions-des-etablissements.md`: PE-T03 to PE-T06 and
//! PE-T10, on a fictitious world of two levels: a star, two planets, a moon of the first. The
//! values are test values; PE-T01, PE-T02 belong to the tool, PE-T07 to the existing suites,
//! PE-T08 to the loader, PE-T09 to the client.

mod common;

use kernel::{
    DefinitionError, EntityId, FactPayload, Kernel, PlaceAnchor, SpaceError, SubmitError,
};

const DAY_MS: i64 = 86_400_000;
const FULL_TURN_NDEG: i64 = 360_000_000_000;
const HALF_TURN_NDEG: i64 = FULL_TURN_NDEG / 2;

/// Radius (m), mean motion (ndeg per day), initial phase (ndeg).
const PLANET: (i64, i64, i64) = (150_000_000_000, 985_600_000, 63_000_000_000);
const OTHER: (i64, i64, i64) = (228_000_000_000, 524_000_000, 112_000_000_000);
const MOON: (i64, i64, i64) = (385_000_000, 13_128_500_000, 119_000_000_000);
/// Rotation of the planet: initial angle, ndeg per day.
const SPIN: (i64, i64) = (98_000_000_000, 360_985_600_000);
const SYNCHRONOUS_M: i64 = 42_164_000;
const L1_M: i64 = 58_200_000;
const L2_M: i64 = 64_700_000;

/// Turning with the planet, at L1 and L2 of the moon, at the centre of the other planet.
const HIGH: EntityId = EntityId(1);
const FIRST: EntityId = EntityId(2);
const SECOND: EntityId = EntityId(3);
const AWAY: EntityId = EntityId(4);
const GROUND: EntityId = EntityId(5);
const SPARE: EntityId = EntityId(6);

fn body(
    id: &str,
    center: Option<&str>,
    orbit: Option<(i64, i64, i64)>,
    spin: Option<(i64, i64)>,
) -> FactPayload {
    FactPayload::SpaceBodyDefined {
        body: id.to_string(),
        designation: format!("body.{id}"),
        mean_radius_m: 1_000_000,
        central_body: center.map(str::to_string),
        orbit_radius_m: orbit.map(|o| o.0),
        mean_motion_ndeg_per_day: orbit.map(|o| o.1),
        initial_phase_ndeg: orbit.map(|o| o.2),
        rotation_initial_ndeg: spin.map(|s| s.0),
        rotation_ndeg_per_day: spin.map(|s| s.1),
        gm_micro_km3_s2: None,
        reason: common::reason(),
    }
}

fn place(id: EntityId) -> FactPayload {
    FactPayload::PlaceCreationCompleted {
        place: id,
        enclosing_place: None,
        name: Some(format!("place {}", id.0)),
        reason: common::reason(),
        docks: None,
    }
}

fn anchored(place: EntityId, body: &str, anchor: Option<(PlaceAnchor, i64, i64)>) -> FactPayload {
    FactPayload::PlaceBodyDeclared {
        place,
        body: body.to_string(),
        anchor: anchor.map(|a| a.0),
        distance_m: anchor.map(|a| a.1),
        angle_ndeg: anchor.map(|a| a.2),
    }
}

fn record(kernel: &mut Kernel, fact: FactPayload) -> Result<(), SubmitError> {
    kernel.record_world_fact(1, fact).map(drop)
}

fn accept(kernel: &mut Kernel, facts: Vec<FactPayload>) {
    for fact in facts {
        record(kernel, fact).expect("an accepted fact");
    }
}

fn world() -> Kernel {
    let mut kernel = common::kernel_with_catalog();
    accept(
        &mut kernel,
        vec![
            body("star", None, None, None),
            body("planet", Some("star"), Some(PLANET), Some(SPIN)),
            body("other", Some("star"), Some(OTHER), None),
            body("moon", Some("planet"), Some(MOON), None),
        ],
    );
    accept(
        &mut kernel,
        [HIGH, FIRST, SECOND, AWAY, GROUND, SPARE]
            .map(place)
            .to_vec(),
    );
    accept(
        &mut kernel,
        vec![
            anchored(
                HIGH,
                "planet",
                Some((PlaceAnchor::Rotation, SYNCHRONOUS_M, 307_000_000_000)),
            ),
            anchored(
                FIRST,
                "moon",
                Some((PlaceAnchor::Alignment, L1_M, HALF_TURN_NDEG)),
            ),
            anchored(SECOND, "moon", Some((PlaceAnchor::Alignment, L2_M, 0))),
            anchored(AWAY, "other", None),
        ],
    );
    kernel
}

fn at(kernel: &Kernel, place: EntityId, time_ms: i64) -> (f64, f64) {
    let point = kernel.place_position(place, time_ms).expect("a position");
    (point.x_m as f64, point.y_m as f64)
}

fn length((x, y): (f64, f64)) -> f64 {
    x.hypot(y)
}

/// PE-T03: the refusals of the declarations.
#[test]
fn pe_t03_each_refused_declaration_has_its_code_and_changes_nothing() {
    let mut kernel = world();
    let cases = [
        (
            body("new", Some("missing"), Some(MOON), None),
            "space_unknown_center",
        ),
        (
            body("new", Some("star"), Some(MOON), Some((0, 0))),
            "space_bad_orbit",
        ),
        (
            body("new", Some("star"), Some(MOON), Some((FULL_TURN_NDEG, 1))),
            "space_bad_orbit",
        ),
        (
            anchored(GROUND, "other", Some((PlaceAnchor::Rotation, 1_000_000, 0))),
            "space_place_without_rotation",
        ),
        (
            anchored(GROUND, "star", Some((PlaceAnchor::Alignment, 1_000_000, 0))),
            "space_place_without_orbit",
        ),
        (
            anchored(GROUND, "planet", Some((PlaceAnchor::Rotation, -1, 0))),
            "space_bad_anchor",
        ),
        (
            anchored(
                GROUND,
                "planet",
                Some((PlaceAnchor::Rotation, 1, FULL_TURN_NDEG)),
            ),
            "space_bad_anchor",
        ),
        (
            anchored(GROUND, "planet", Some((PlaceAnchor::Centre, 1, 0))),
            "space_bad_anchor",
        ),
        (
            FactPayload::PlaceBodyDeclared {
                place: GROUND,
                body: "planet".into(),
                anchor: Some(PlaceAnchor::Rotation),
                distance_m: None,
                angle_ndeg: Some(0),
            },
            "space_bad_anchor",
        ),
    ];
    let before = kernel.fact_log().clone();
    for (fact, code) in cases {
        let found = match record(&mut kernel, fact.clone()) {
            Err(SubmitError::Space(error)) => error.code(),
            Err(SubmitError::Definition(DefinitionError::Space(error))) => error.code(),
            other => panic!("{code}: {other:?}"),
        };
        assert_eq!(found, code, "{fact:?}");
    }
    assert_eq!(kernel.fact_log(), &before);
    // A body around a satellite, and a declaration at the centre, are accepted.
    accept(
        &mut kernel,
        vec![
            body("pebble", Some("moon"), Some((10_000_000, 1, 0)), None),
            anchored(GROUND, "planet", Some((PlaceAnchor::Centre, 0, 0))),
        ],
    );
    assert_eq!(kernel.check_live_state(), Ok(()));
}

/// PE-T04: a place turning with its body comes back after one rotation, at its distance; its
/// speed is the angular rate times the distance, across its offset.
#[test]
fn pe_t04_a_turning_place_follows_the_rotation_of_its_body() {
    let kernel = world();
    let period_ms = (i128::from(DAY_MS) * i128::from(FULL_TURN_NDEG) / i128::from(SPIN.1)) as i64;
    for start in [0, 3 * DAY_MS + 17, 400 * DAY_MS] {
        let here = at(&kernel, HIGH, start);
        assert!(
            (length(here) - SYNCHRONOUS_M as f64).abs() < 2.0,
            "{here:?}"
        );
        let back = at(&kernel, HIGH, start + period_ms);
        assert!(
            length((back.0 - here.0, back.1 - here.1)) < 50.0,
            "{here:?} {back:?}"
        );
        let next = at(&kernel, HIGH, start + 1_000);
        let step = (next.0 - here.0, next.1 - here.1);
        let rate = (SPIN.1 as f64).to_radians() / 1e9 / 86_400.0;
        assert!(
            (length(step) - rate * SYNCHRONOUS_M as f64).abs() < 3.0,
            "{step:?}"
        );
        let across = (step.0 * here.0 + step.1 * here.1) / (length(step) * length(here));
        assert!(across.abs() < 1e-3, "{across}");
    }
}

/// PE-T05: L1 stays between the planet and the moon, L2 beyond the moon, on their line.
#[test]
fn pe_t05_lagrange_places_stay_aligned_with_the_moon() {
    let kernel = world();
    for time in [0, DAY_MS / 3, 27 * DAY_MS, 3_000 * DAY_MS + 5] {
        let (first, second) = (at(&kernel, FIRST, time), at(&kernel, SECOND, time));
        let moon = (length(first) + L1_M as f64, length(second) - L2_M as f64);
        assert!((moon.0 - MOON.0 as f64).abs() < 2.0, "{first:?}");
        assert!((moon.1 - MOON.0 as f64).abs() < 2.0, "{second:?}");
        let cross = first.0 * second.1 - first.1 * second.0;
        // Positions in whole metres: a few metres off the line at most.
        assert!(
            cross.abs() / (length(first) * length(second)) < 1e-8,
            "{cross}"
        );
        assert!(first.0 * second.0 + first.1 * second.1 > 0.0);
    }
}

/// PE-T06: within a system, in its frame; between two systems, in the frame of the root.
#[test]
fn pe_t06_distances_within_and_across_systems() {
    let kernel = world();
    for time in [0, 11 * DAY_MS] {
        let (high, first) = (at(&kernel, HIGH, time), at(&kernel, FIRST, time));
        let within = kernel
            .distance_between(HIGH, FIRST, time)
            .expect("a distance") as f64;
        assert!((within - length((high.0 - first.0, high.1 - first.1))).abs() <= 1.0);
        // The planet and the other planet on their circles around the star.
        let circle = |(radius, motion, phase): (i64, i64, i64)| {
            let angle = (phase as f64 + motion as f64 * time as f64 / DAY_MS as f64) / 1e9;
            let angle = angle.to_radians();
            (radius as f64 * angle.cos(), radius as f64 * angle.sin())
        };
        let (planet, other) = (circle(PLANET), circle(OTHER));
        let across = kernel
            .distance_between(HIGH, AWAY, time)
            .expect("a distance") as f64;
        let expected = length((planet.0 + high.0 - other.0, planet.1 + high.1 - other.1));
        assert!((across - expected).abs() < 1_000.0, "{across} {expected}");
        // A trip stays within one system until the trajectories between systems.
        assert_eq!(
            kernel.travel_estimate(HIGH, AWAY, time, 9_810),
            Err(SpaceError::DifferentCenter)
        );
        assert!(kernel.travel_estimate(HIGH, FIRST, time, 9_810).is_ok());
    }
}

/// PE-T10: a restart from a snapshot gives the same positions.
#[test]
fn pe_t10_a_restart_gives_the_same_positions() {
    let mut kernel = world();
    let snapshot = kernel.snapshot(2).expect("taken");
    // After the snapshot: the restart replays it.
    kernel
        .record_world_fact(
            3,
            anchored(GROUND, "moon", Some((PlaceAnchor::Alignment, L1_M, 0))),
        )
        .expect("accepted");
    let log = kernel.fact_log().clone();
    let head = log.head();
    let restored = Kernel::restore(&snapshot, log, head).expect("restored");
    assert_eq!(restored.check_live_state(), Ok(()));
    for place in [HIGH, FIRST, SECOND, AWAY, GROUND] {
        for time in [0, 5 * DAY_MS + 3] {
            assert_eq!(
                kernel.place_position(place, time),
                restored.place_position(place, time)
            );
        }
    }
}
