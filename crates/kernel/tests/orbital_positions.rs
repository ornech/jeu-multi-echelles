//! Technical guarantees of `specs/noyau/positions-orbitales.md`, section 5, PO-T01 to PO-T10;
//! the other criteria belong to the loader and to the tool that computes the orbits. The
//! orbits are those of section 3.2, under test names; the places are fictitious.

mod common;

use kernel::{
    DefinitionError, EntityId, FactPayload, GenesisError, Kernel, OrbitalPoint, SpaceError,
    SubmitError, TravelEstimate, philox4x64_10,
};

const DAY_MS: i64 = 86_400_000;
const FULL_TURN_NDEG: i64 = 360_000_000_000;
const HUNDRED_YEARS_MS: i64 = 3_155_760_000_000;
const ONE_G: i64 = 9_810;

/// Radius (m), mean motion (ndeg per day), initial phase (ndeg).
const FAR: (i64, i64, i64) = (23_458_413, 285_137_431_840, 197_050_705_314);
const NEAR: (i64, i64, i64) = (9_378_562, 1_127_970_594_380, 42_245_105_582);

/// The places: on the far moon, on the near one, on a moon of another center, on no body.
const B: EntityId = EntityId(1);
const P: EntityId = EntityId(2);
const ELSEWHERE: EntityId = EntityId(3);
const NOWHERE: EntityId = EntityId(4);
const UNKNOWN: EntityId = EntityId(99);

/// Time, far x, far y, near x, near y, distance: the circle computed outside the kernel from
/// the whole values above, with exact angles (control times, then times drawn at random up to
/// a hundred years).
#[rustfmt::skip]
const REFERENCES: [[i64; 6]; 25] = [
    [0, -22427313, -6878426, 6942720, 6305241, 32193291],
    [3600000, -20530786, -11348302, 123763, 9377745, 29260544],
    [86400000, -12496322, 19852937, -35307, 9378496, 16278538],
    [31557600000, 12946775, -19562161, -9119252, -2190130, 28083750],
    [504490870077, -11267698, 20575134, 1769132, 9210190, 17295112],
    [419962776054, -21891836, 8428800, 5600641, -7522649, 31784981],
    [64373442230, -10868958, -20788528, -8006153, -4884561, 16159574],
    [1733619580607, 22992583, 4651697, 8753701, -3366028, 16341043],
    [1582224206077, 13064706, 19483598, -4721814, -8103203, 32823648],
    [2413484543425, -23426640, -1220519, 7427752, -5725899, 31181597],
    [3066022294864, -23044162, 4389046, 5128723, -7851982, 30717328],
    [1022446412585, -22492578, -6661911, -7162792, -6054076, 15341832],
    [1579449349675, -4648672, -22993194, 9122376, 2177080, 28691191],
    [2830795071264, 19911254, 12403189, -8874171, 3034225, 30271739],
    [2177060373800, 13279465, 19337863, 7779189, 5238477, 15134257],
    [2122529529923, -1119563, 23431682, -8692359, -3521409, 27996720],
    [1581700032216, -13880005, 18911441, -5167135, -7826758, 28121973],
    [2640189424519, 1974941, -23375131, 1080453, 9316118, 32703484],
    [205448098117, 21629437, -9081001, -8006693, -4883676, 29931885],
    [543432068065, -8983487, 21670120, -7668094, 5399792, 16323414],
    [1810996865350, -15723618, 17408761, 9356529, -642486, 30900830],
    [1848637049715, -20768213, 10907725, 9363749, -526898, 32228648],
    [1492989729793, 16765906, 16407362, -6691793, -6570946, 32836965],
    [2912358727902, 7421223, -22253597, -3545807, 8682435, 32822459],
    [3155760000000, 17501687, 15620118, 6250526, 6992020, 14178600],
];

fn body(id: &str, center: Option<&str>, orbit: Option<(i64, i64, i64)>) -> FactPayload {
    FactPayload::SpaceBodyDefined {
        body: id.to_string(),
        designation: format!("body.{id}"),
        central_body: center.map(str::to_string),
        orbit_radius_m: orbit.map(|o| o.0),
        mean_motion_ndeg_per_day: orbit.map(|o| o.1),
        initial_phase_ndeg: orbit.map(|o| o.2),
        reason: common::reason(),
    }
}

fn place(id: EntityId) -> FactPayload {
    FactPayload::PlaceCreationCompleted {
        place: id,
        enclosing_place: None,
        name: Some(format!("place {}", id.0)),
        reason: common::reason(),
    }
}

fn attach(place: EntityId, body: &str) -> FactPayload {
    FactPayload::PlaceBodyDeclared {
        place,
        body: body.to_string(),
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

fn definitions() -> Vec<FactPayload> {
    vec![
        body("centre", None, None),
        body("far", Some("centre"), Some(FAR)),
        body("near", Some("centre"), Some(NEAR)),
    ]
}

fn world() -> Kernel {
    let mut kernel = common::kernel_with_catalog();
    accept(&mut kernel, definitions());
    accept(&mut kernel, [B, P, ELSEWHERE, NOWHERE].map(place).to_vec());
    accept(&mut kernel, vec![attach(B, "far"), attach(P, "near")]);
    accept(
        &mut kernel,
        vec![
            body("other", None, None),
            body(
                "stray",
                Some("other"),
                Some((1_000_000, 360_000_000_000, 0)),
            ),
            attach(ELSEWHERE, "stray"),
        ],
    );
    kernel
}

/// Reproducible pseudo-random time from 0 to `last` (no global generator).
fn drawn(seed: u64, i: u64, last: i64) -> i64 {
    let sample = philox4x64_10([i, 0, 0, 0], [seed, 7])[0];
    i64::try_from(sample % u64::try_from(last).unwrap()).unwrap()
}

fn isqrt_distance(a: OrbitalPoint, b: OrbitalPoint) -> i64 {
    let square = |from: i64, to: i64| u128::from(from.abs_diff(to)).pow(2);
    i64::try_from((square(a.x_m, b.x_m) + square(a.y_m, b.y_m)).isqrt()).unwrap()
}

/// PO-T01 (section 3.9).
#[test]
fn po_t01_positions_and_distances_stay_within_the_bounds_up_to_a_hundred_years() {
    let kernel = world();
    for [t, far_x, far_y, near_x, near_y, distance] in REFERENCES {
        for (id, x, y) in [(B, far_x, far_y), (P, near_x, near_y)] {
            let point = kernel.place_position(id, t).expect("a position");
            assert!(
                point.x_m.abs_diff(x) <= 10 && point.y_m.abs_diff(y) <= 10,
                "{t}: {point:?}, expected ({x}, {y})"
            );
        }
        let found = kernel.distance_between(B, P, t).expect("a distance");
        assert!(found.abs_diff(distance) <= 20, "{t}: {found}, {distance}");
    }
}

/// PO-T02: a whole turn, to the millisecond.
#[test]
fn po_t02_a_body_comes_back_after_each_whole_turn() {
    let kernel = world();
    for (id, (_, motion, _)) in [(B, FAR), (P, NEAR)] {
        let start = kernel.place_position(id, 0).unwrap();
        for turns in [1, 2, 7, 365, 10_000, 100_000_i64] {
            let t = i128::from(turns) * i128::from(FULL_TURN_NDEG) * i128::from(DAY_MS)
                / i128::from(motion);
            let t = i64::try_from(t).unwrap();
            if t > HUNDRED_YEARS_MS {
                continue;
            }
            let point = kernel.place_position(id, t).unwrap();
            assert!(
                isqrt_distance(start, point) <= 10,
                "{turns} turns: {start:?}, {point:?}"
            );
        }
    }
}

fn reads(kernel: &Kernel, t: i64) -> (OrbitalPoint, i64, TravelEstimate) {
    (
        kernel.place_position(B, t).unwrap(),
        kernel.distance_between(B, P, t).unwrap(),
        kernel.travel_estimate(B, P, t, ONE_G).unwrap(),
    )
}

/// PO-T03 (PO-I3): run in debug and in release, against the same frozen integers.
#[test]
fn po_t03_the_same_reads_give_the_same_integers_in_any_order() {
    let kernel = world();
    let forward: Vec<_> = REFERENCES.iter().map(|r| reads(&kernel, r[0])).collect();
    let other = world();
    let mut backward: Vec<_> = REFERENCES
        .iter()
        .rev()
        .map(|r| reads(&other, r[0]))
        .collect();
    backward.reverse();
    assert_eq!(forward, backward);
    let last = REFERENCES.len() - 1;
    assert_eq!(
        [forward[0], forward[last]].map(|(point, distance, estimate)| [
            point.x_m,
            point.y_m,
            distance,
            estimate.duration_ms,
            estimate.length_m
        ]),
        FROZEN
    );
}

/// Far position, distance, duration and length at the first and last reference times.
#[rustfmt::skip]
const FROZEN: [[i64; 5]; 2] = [
    [-22_427_313, -6_878_426, 32_193_289, 3_388_389, 28_157_590],
    [17_501_687, 15_620_118, 14_178_600, 2_675_294, 17_553_019],
];

/// PO-T04 (PO-I2).
#[test]
fn po_t04_thousands_of_reads_change_neither_the_log_nor_the_snapshot() {
    let mut read = world();
    let mut untouched = world();
    for i in 0..3_000 {
        let t = drawn(4, i, HUNDRED_YEARS_MS);
        reads(&read, t);
        assert!(read.travel_estimate(B, NOWHERE, t, ONE_G).is_err());
    }
    assert_eq!(read.fact_log(), untouched.fact_log());
    let [a, b] = [&mut read, &mut untouched].map(|kernel| kernel.snapshot(2).expect("taken"));
    assert_eq!(a.state_hash(), b.state_hash());
    assert_eq!(read.fact_log(), untouched.fact_log());
}

/// PO-T05 (PO-I4).
#[test]
fn po_t05_a_thousand_bodies_change_neither_the_result_nor_what_is_consulted() {
    let small = world();
    let mut large = world();
    for i in 0..1_000 {
        let orbit = (1_000_000 + i, 1_000_000_000 + i, i);
        accept(
            &mut large,
            vec![body(&format!("extra-{i}"), Some("centre"), Some(orbit))],
        );
    }
    let consulted = |kernel: &Kernel| {
        let before = kernel.space_consulted().0;
        let result = reads(kernel, 86_400_000);
        (result, kernel.space_consulted().0 - before)
    };
    let (result, count) = consulted(&small);
    assert_eq!(consulted(&large), (result, count));
    // One body for the position, two for the distance, two for the estimate.
    assert_eq!(count, 5);
}

/// PO-T06 (section 3.10).
#[test]
fn po_t06_the_control_durations_are_found() {
    let kernel = world();
    let cases = [
        (B, P, 0, 3_388_389),
        (B, P, 3_600_000, 3_100_556),
        (B, P, 86_400_000, 2_396_140),
        (P, B, 0, 3_649_294),
    ];
    for (from, to, departure, expected) in cases {
        let estimate = kernel
            .travel_estimate(from, to, departure, ONE_G)
            .expect("an estimate");
        assert!(
            estimate.duration_ms.abs_diff(expected) <= 20,
            "{departure}: {estimate:?}, expected {expected}"
        );
    }
}

/// PO-T07 (PO-I7).
#[test]
fn po_t07_every_departure_converges_to_a_consistent_estimate() {
    let kernel = world();
    for acceleration in [981, 2_943, ONE_G, 29_430] {
        for i in 0..400 {
            let departure = drawn(7, i, HUNDRED_YEARS_MS);
            let (from, to) = if i % 2 == 0 { (B, P) } else { (P, B) };
            let e = kernel
                .travel_estimate(from, to, departure, acceleration)
                .unwrap_or_else(|error| panic!("{departure} at {acceleration}: {error:?}"));
            assert_eq!(e.arrival_ms, departure + e.duration_ms);
            // The duration is the smallest whole number of ms with t² a >= 4e9 d.
            let target = 4_000_000_000 * i128::from(e.length_m);
            let covers = |t: i64| i128::from(t).pow(2) * i128::from(acceleration) >= target;
            assert!(covers(e.duration_ms) && !covers(e.duration_ms - 1), "{e:?}");
            // The length joins the departure place to the arrival place near the arrival.
            let start = kernel.place_position(from, departure).unwrap();
            let near = (e.arrival_ms - 10..=e.arrival_ms + 10).any(|t| {
                isqrt_distance(start, kernel.place_position(to, t).unwrap()) == e.length_m
            });
            assert!(near, "{departure} at {acceleration}: {e:?}");
        }
    }
}

/// A departure that never settles at 98 mm/s², found by trying one a minute.
fn endless_departure(kernel: &Kernel) -> i64 {
    (0..20_000)
        .map(|minute| minute * 60_000)
        .find(|&t| kernel.travel_estimate(B, P, t, 98) == Err(SpaceError::NotConverged))
        .expect("a departure that does not converge")
}

/// PO-T08.
#[test]
fn po_t08_a_departure_that_never_settles_is_refused_after_sixty_four_tries() {
    let kernel = world();
    let departure = endless_departure(&kernel);
    let before = kernel.space_consulted().1;
    let result = kernel.travel_estimate(B, P, departure, 98);
    assert_eq!(result, Err(SpaceError::NotConverged));
    assert_eq!(kernel.space_consulted().1 - before, 64);
}

/// Trip between a central body and the far moon at 1 g, in ms
/// (specs/noyau/colonie-et-navette.md, section 2).
const SURFACE_TRIP_MS: i64 = 3_092_750;

/// CN-T01 (specs/noyau/colonie-et-navette.md, section 2): a place on a central body.
#[test]
fn cn_t01_a_place_on_a_central_body_stands_at_the_origin_and_trips_from_it_are_estimated() {
    let mut kernel = world();
    let twin = EntityId(5);
    accept(
        &mut kernel,
        vec![
            attach(NOWHERE, "centre"),
            place(twin),
            attach(twin, "centre"),
        ],
    );
    let origin = OrbitalPoint { x_m: 0, y_m: 0 };
    for i in 0..500 {
        let t = drawn(41, i, HUNDRED_YEARS_MS);
        assert_eq!(kernel.place_position(NOWHERE, t), Ok(origin));
        let found = kernel.distance_between(NOWHERE, B, t).unwrap();
        assert!(found.abs_diff(FAR.0) <= 20, "{t}: {found}");
        for (from, to) in [(NOWHERE, B), (B, NOWHERE)] {
            let trip = kernel.travel_estimate(from, to, t, ONE_G).unwrap();
            assert!(trip.duration_ms.abs_diff(SURFACE_TRIP_MS) <= 20, "{trip:?}");
            assert_eq!(trip.arrival_ms, t + trip.duration_ms);
        }
    }
    // The central body is its own center: another center stays out of reach.
    assert_eq!(
        kernel.distance_between(NOWHERE, ELSEWHERE, 0),
        Err(SpaceError::DifferentCenter)
    );
    assert_eq!(
        kernel.travel_estimate(NOWHERE, ELSEWHERE, 0, ONE_G),
        Err(SpaceError::DifferentCenter)
    );
    assert_eq!(
        kernel.travel_estimate(NOWHERE, twin, 0, ONE_G),
        Err(SpaceError::SameBody)
    );
}

/// PO-T09: the refusals of the declarations.
#[test]
fn po_t09_each_refused_declaration_has_its_code_and_changes_nothing() {
    let mut kernel = world();
    let orbit = Some((5, 5, 5));
    let incomplete = FactPayload::SpaceBodyDefined {
        body: "new".into(),
        designation: "body.new".into(),
        central_body: Some("centre".into()),
        orbit_radius_m: Some(5),
        mean_motion_ndeg_per_day: None,
        initial_phase_ndeg: Some(5),
        reason: common::reason(),
    };
    let bad = |orbit| body("new", Some("centre"), Some(orbit));
    let cases = [
        (body("far", None, None), "space_body_exists"),
        (body("new", Some("missing"), orbit), "space_unknown_center"),
        (body("new", Some("far"), orbit), "space_unknown_center"),
        (incomplete, "space_bad_orbit"),
        (body("new", None, orbit), "space_bad_orbit"),
        (body("new", Some("centre"), None), "space_bad_orbit"),
        (bad((0, 5, 5)), "space_bad_orbit"),
        (bad((5, 0, 5)), "space_bad_orbit"),
        (bad((5, -1, 5)), "space_bad_orbit"),
        (bad((5, 5, -1)), "space_bad_orbit"),
        (bad((5, 5, FULL_TURN_NDEG)), "space_bad_orbit"),
        (attach(UNKNOWN, "far"), "space_unknown_place"),
        (attach(NOWHERE, "missing"), "space_unknown_body"),
        (attach(B, "near"), "space_place_attached"),
    ];
    let before = kernel.fact_log().clone();
    let estimate = kernel.travel_estimate(B, P, 0, ONE_G);
    for (fact, code) in cases {
        let found = match record(&mut kernel, fact.clone()) {
            Err(SubmitError::Space(error)) => error.code(),
            Err(SubmitError::Definition(DefinitionError::Space(error))) => error.code(),
            other => panic!("{code}: {other:?}"),
        };
        assert_eq!(found, code, "{fact:?}");
    }
    assert_eq!(kernel.fact_log(), &before);
    assert_eq!(kernel.travel_estimate(B, P, 0, ONE_G), estimate);
    assert_eq!(kernel.check_live_state(), Ok(()));
}

/// PO-T09: the refusals of the queries, and the limit cases of section 6.
#[test]
fn po_t09_each_refused_query_has_its_code() {
    let mut kernel = world();
    let travel = |from, to, departure, acceleration| {
        kernel
            .travel_estimate(from, to, departure, acceleration)
            .map(|e| e.duration_ms)
            .map_err(SpaceError::code)
    };
    assert_eq!(travel(B, UNKNOWN, 0, ONE_G), Err("space_unknown_place"));
    assert_eq!(travel(NOWHERE, P, 0, ONE_G), Err("travel_unattached_place"));
    assert_eq!(travel(B, B, 0, ONE_G), Err("travel_same_body"));
    assert_eq!(
        travel(B, ELSEWHERE, 0, ONE_G),
        Err("travel_different_center")
    );
    assert_eq!(travel(B, P, -1, ONE_G), Err("travel_bad_time"));
    assert_eq!(travel(B, P, 0, 0), Err("travel_bad_acceleration"));
    assert_eq!(travel(B, P, 0, -1), Err("travel_bad_acceleration"));
    assert_eq!(travel(B, P, i64::MAX, ONE_G), Err("depassement"));
    // A very high acceleration still takes a millisecond.
    assert_eq!(travel(B, P, 0, i64::MAX), Ok(1));
    let endless = endless_departure(&kernel);
    assert_eq!(
        kernel
            .travel_estimate(B, P, endless, 98)
            .map_err(SpaceError::code),
        Err("travel_not_converged")
    );
    assert_eq!(kernel.distance_between(B, B, 5), Ok(0));
    assert_eq!(kernel.place_position(B, -1), Err(SpaceError::BadTime));
    assert_eq!(kernel.distance_between(B, P, -1), Err(SpaceError::BadTime));
    assert_eq!(
        kernel.distance_between(B, ELSEWHERE, 0),
        Err(SpaceError::DifferentCenter)
    );
    // A very large time is computed without overflow.
    assert!(kernel.distance_between(B, P, i64::MAX).is_ok());
    // Two bodies on the same circle at the same place: no length, no duration.
    accept(
        &mut kernel,
        vec![
            body("twin", Some("centre"), Some(FAR)),
            attach(NOWHERE, "twin"),
        ],
    );
    let twin = kernel.travel_estimate(B, NOWHERE, 0, ONE_G).unwrap();
    assert_eq!((twin.length_m, twin.duration_ms), (0, 0));
}

/// PO-T09: at genesis, a refusal cancels the whole launch and keeps its code.
#[test]
fn po_t09_a_refusal_at_genesis_keeps_its_code() {
    let start = common::definitions().len();
    let launch = |added: Vec<FactPayload>| {
        let mut facts = common::definitions();
        for fact in &mut facts {
            // The test catalogue admits its first other reason at genesis.
            if let FactPayload::WorldCreationReasonDefined {
                genesis_admitted, ..
            } = fact
            {
                *genesis_admitted = true;
            }
        }
        facts.extend(added);
        Kernel::from_genesis("r1", facts)
    };
    assert!(launch(definitions()).is_ok());
    let twice = launch(vec![body("centre", None, None), body("centre", None, None)]);
    let error = twice.expect_err("refused");
    assert!(
        matches!(error, GenesisError::Definition { index, .. } if index == start + 1),
        "{error:?}"
    );
    assert_eq!(error.code(), Some("space_body_exists"));
    let error = launch(vec![attach(UNKNOWN, "centre")]).expect_err("refused");
    assert!(
        matches!(error, GenesisError::Submission { index, .. } if index == start),
        "{error:?}"
    );
    assert_eq!(error.code(), Some("space_unknown_place"));
}

/// PO-T10.
#[test]
fn po_t10_replay_and_snapshot_give_the_same_bodies_attachments_and_estimates() {
    let mut kernel = world();
    let snapshot = kernel.snapshot(2).expect("taken");
    // A body and an attachment after the snapshot: the restart replays them.
    for fact in [
        body(
            "late",
            Some("centre"),
            Some((5_000_000, 700_000_000_000, 9)),
        ),
        attach(NOWHERE, "late"),
    ] {
        kernel.record_world_fact(3, fact).expect("accepted");
    }
    assert_eq!(kernel.check_live_state(), Ok(()));
    let log = kernel.fact_log().clone();
    let head = log.head();
    let restored = Kernel::restore(&snapshot, log, head).expect("restored");
    assert_eq!(restored.check_live_state(), Ok(()));
    let estimates = |kernel: &Kernel| {
        [(B, P), (P, NOWHERE), (NOWHERE, B), (B, ELSEWHERE)].map(|(from, to)| {
            (
                kernel.distance_between(from, to, 3_600_000),
                kernel.travel_estimate(from, to, 3_600_000, ONE_G),
            )
        })
    };
    assert_eq!(estimates(&restored), estimates(&kernel));
    assert!(estimates(&kernel)[1].1.is_ok());
    let [a, b] =
        [kernel, restored].map(|mut kernel| kernel.snapshot(4).expect("taken").state_hash());
    assert_eq!(a, b);
}
