//! The onboard radar (`specs/noyau/radar-de-bord.md`): RD-T01 to RD-T05, on the world of the
//! flight tests; and the pilot's image seen from the same room (`specs/noyau/vue-pilote.md`):
//! VP-T03 and VP-T04. Genres come from the test plan, never named here; the range is the test's own.

mod common;
mod flight_support;
mod market_support;

use flight_support::*;
use kernel::{
    Blip, DeckDoor, DeckPlan, EntityId, FactPayload, Intent, IntentBody, Kernel, PilotImage,
    PilotView, RadarImage,
};

/// Vessels of the test: the watcher and a neighbour leave B1 for two stations, a far one leaves
/// R1, one stays moored at B1.
const WATCHER: u64 = 11;
const NEIGHBOUR: u64 = 12;
const FAR: u64 = 13;
const MOORED: u64 = 14;
const CREW: EntityId = EntityId(7_001);
/// A tenth of an hour of flight, in ms.
const AT_MS: i64 = 360_000;
/// 10 000 km: the vessels leaving B1 together are within; R1 is farther than 26 000 km from B1.
const RANGE_M: u64 = 10_000_000;

/// The test plan with a door between its two rooms.
fn plan() -> DeckPlan {
    let mut plan = common::plan();
    let [a, b] = [&plan.pieces[0].piece, &plan.pieces[1].piece];
    plan.doors.push(DeckDoor {
        between: [a.clone(), b.clone()],
        rect: [4, 1, 1, 2],
        cost_mm: 5_000,
    });
    plan
}

/// The genre of the first room of the plan, and of the second.
fn genres() -> [String; 2] {
    let plan = plan();
    [plan.pieces[0].kind.clone(), plan.pieces[1].kind.clone()]
}

fn rooms() -> [String; 2] {
    let plan = plan();
    [plan.pieces[0].piece.clone(), plan.pieces[1].piece.clone()]
}

/// Registers `vessel` at `station`, with the plan of the test.
fn register_with_plan(kernel: &mut Kernel, vessel: u64, station: i64) {
    let mut facts = class_facts(vessel, &[DRIVE, HOLD], None);
    if let FactPayload::VesselClassDefined { plan: p, .. } = &mut facts[0] {
        *p = plan();
    }
    facts.extend(registration(vessel, station, &[DRIVE, HOLD]));
    accept(kernel, facts);
}

/// The world: the crew member of the watcher starts in a room of `starting` genre; the radar is
/// seen from rooms of `viewing` genre, up to `range` metres. `depart` makes the watcher leave.
fn world_with(starting: &str, viewing: &str, range: u64, depart: bool) -> Kernel {
    let mut kernel = world_of(SETUP);
    for (vessel, station) in [(WATCHER, B1), (NEIGHBOUR, B1), (FAR, R1), (MOORED, B1)] {
        register_with_plan(&mut kernel, vessel, station);
    }
    accept(
        &mut kernel,
        vec![
            FactPayload::CharacterCreationCompleted {
                character: CREW,
                name: "crew".to_string(),
                place: EntityId(100 * WATCHER + 99),
                reason: common::reason(),
            },
            FactPayload::VesselCrewMemberAssigned {
                vessel: EntityId(WATCHER),
                character: CREW,
                role: None,
                reason: common::reason(),
            },
            FactPayload::PresenceConventionDefined {
                starting_genre: starting.to_string(),

                crew_only_genres: Vec::new(),
                reason: common::reason(),
            },
            FactPayload::RadarConventionDefined {
                viewing_genre: viewing.to_string(),
                range_m: range,
                reason: common::reason(),
            },
        ],
    );
    let leaving: &[(u64, i64)] = if depart {
        &[(WATCHER, P1), (NEIGHBOUR, R1), (FAR, P1)]
    } else {
        &[(NEIGHBOUR, R1), (FAR, P1)]
    };
    for &(vessel, to) in leaving {
        fill(&mut kernel, 0, vessel, TANK).expect("filled");
        program(&mut kernel, 0, vessel, to, LIMIT).expect("programmed");
    }
    kernel
}

fn world() -> Kernel {
    let [viewing, _] = genres();
    world_with(&viewing, &viewing, RANGE_M, true)
}

/// The position of `other` from `vessel` at `AT_MS`.
fn relative(kernel: &Kernel, vessel: u64, other: u64) -> (i64, i64) {
    let a = kernel
        .vessel_position(EntityId(vessel), AT_MS)
        .expect("a position");
    let b = kernel
        .vessel_position(EntityId(other), AT_MS)
        .expect("a position");
    (b.x_m - a.x_m, b.y_m - a.y_m)
}

fn blips(image: RadarImage) -> Vec<Blip> {
    match image {
        RadarImage::On { blips } => blips,
        other => panic!("the radar is on: {other:?}"),
    }
}

/// The label key `class_facts` gives the class of `vessel`.
fn designation(vessel: u64) -> String {
    format!("vessel.{vessel}")
}

/// RD-T01 (RD-I1): the neighbour is seen with its place, class and registration; the far vessel,
/// the moored one and the watcher itself are not.
#[test]
fn rd_t01_a_vessel_in_range_is_seen() {
    let kernel = world();
    let (dx_m, dy_m) = relative(&kernel, WATCHER, NEIGHBOUR);
    let (fx, fy) = relative(&kernel, WATCHER, FAR);
    let far = (i128::from(fx).pow(2) + i128::from(fy).pow(2)).isqrt();
    assert!(far > i128::from(RANGE_M), "the far vessel is out of range");
    assert_eq!(
        blips(kernel.radar(CREW, AT_MS)),
        vec![Blip {
            dx_m,
            dy_m,
            vessel_class: designation(NEIGHBOUR),
            registration: format!("PI-{NEIGHBOUR}"),
            band: String::new(),
        }]
    );
}

/// RD-T02 (RD-I2): moored, the radar is off; in another room or on the way, unavailable.
#[test]
fn rd_t02_moored_off_elsewhere_unavailable() {
    let [viewing, other] = genres();
    let moored = world_with(&viewing, &viewing, RANGE_M, false);
    assert_eq!(moored.radar(CREW, AT_MS), RadarImage::Off);
    let elsewhere = world_with(&other, &viewing, RANGE_M, true);
    assert_eq!(elsewhere.radar(CREW, AT_MS), RadarImage::Unavailable);
    let mut walking = world();
    let [_, to] = rooms();
    walking
        .submit_intent(
            1,
            &Intent {
                intent_id: "w-1".to_string(),
                character: CREW,
                session_character: CREW,
                body: IntentBody::RoomMove { room: to },
            },
        )
        .expect("a walk");
    assert_eq!(walking.radar(CREW, AT_MS), RadarImage::Unavailable);
    assert_eq!(
        walking.radar(EntityId(9_999), AT_MS),
        RadarImage::Unavailable
    );
}

/// RD-T03: a vessel exactly at the range is seen, one metre farther it is not.
#[test]
fn rd_t03_the_range_is_inclusive() {
    let [viewing, _] = genres();
    let probe = world();
    let (dx, dy) = relative(&probe, WATCHER, NEIGHBOUR);
    let squared = u128::from(dx.unsigned_abs()).pow(2) + u128::from(dy.unsigned_abs()).pow(2);
    let distance = u64::try_from(squared.isqrt()).expect("a distance");
    // The smallest range whose square reaches the squared distance.
    let exact = if u128::from(distance).pow(2) == squared {
        distance
    } else {
        distance + 1
    };
    let at = world_with(&viewing, &viewing, exact, true);
    assert_eq!(blips(at.radar(CREW, AT_MS)).len(), 1);
    let short = world_with(&viewing, &viewing, exact - 1, true);
    assert!(blips(short.radar(CREW, AT_MS)).is_empty());
    let widest = world_with(&viewing, &viewing, u64::MAX, true);
    let seen = blips(widest.radar(CREW, AT_MS));
    assert_eq!(seen.len(), 2, "every vessel in flight but its own");
    assert_eq!(
        seen[0].registration,
        format!("PI-{NEIGHBOUR}"),
        "nearest first"
    );
}

/// RD-T04 (RD-I4): the range and the viewing genre come from the data.
#[test]
fn rd_t04_range_and_viewing_genre_come_from_the_data() {
    let [viewing, other] = genres();
    let tiny = world_with(&viewing, &viewing, 1, true);
    assert!(blips(tiny.radar(CREW, AT_MS)).is_empty());
    let from_other = world_with(&other, &other, RANGE_M, true);
    assert_eq!(blips(from_other.radar(CREW, AT_MS)).len(), 1);
    let source = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/radar.rs"),
    )
    .expect("the component");
    let code = source.split("#[cfg(test)]").next().expect("the code");
    for genre in common::plan().pieces.iter().map(|p| &p.kind) {
        assert!(!code.contains(&format!("\"{genre}\"")), "{genre}");
    }
}

/// RD-T05 (RD-I3): images at several times write nothing and leave the live state as rebuilt.
#[test]
fn rd_t05_an_image_writes_nothing() {
    let kernel = world();
    let head = kernel.fact_log().head().to_hex();
    let len = kernel.fact_log().len();
    let first: Vec<RadarImage> = [AT_MS, 2 * AT_MS, 3 * AT_MS]
        .iter()
        .map(|&t| kernel.radar(CREW, t))
        .collect();
    let again: Vec<RadarImage> = [AT_MS, 2 * AT_MS, 3 * AT_MS]
        .iter()
        .map(|&t| kernel.radar(CREW, t))
        .collect();
    assert_eq!(first, again);
    assert_eq!(kernel.fact_log().head().to_hex(), head);
    assert_eq!(kernel.fact_log().len(), len);
    kernel.check_live_state().expect("the same live state");
}

fn pilot(view: PilotView) -> PilotImage {
    match view {
        PilotView::On(image) => *image,
        PilotView::Unavailable => panic!("the pilot view is on"),
    }
}

/// VP-T03 (VP-I5): in flight, the pilot's image gives the central body, the position, the
/// velocity and the flight of the vessel, by names and keys only.
#[test]
fn vp_t03_the_pilot_sees_its_flight() {
    let kernel = world();
    let image = pilot(kernel.pilot_view(CREW, AT_MS));
    let centrals: Vec<String> = kernel
        .fact_log()
        .iter()
        .filter_map(|f| match f.payload() {
            FactPayload::SpaceBodyDefined {
                designation,
                central_body: None,
                ..
            } => Some(designation.clone()),
            _ => None,
        })
        .collect();
    assert!(centrals.contains(image.frame.as_ref().expect("a central body")));
    let progress = kernel
        .flight_progress(EntityId(WATCHER), AT_MS)
        .expect("a progress")
        .expect("a flight");
    assert_eq!(image.position, progress.position);
    assert_eq!(image.velocity_mm_s, progress.velocity_mm_s);
    assert_ne!(image.velocity_mm_s, (0, 0));
    let flight = image.flight.expect("a flight");
    assert!(!flight.from.is_empty() && !flight.to.is_empty() && flight.from != flight.to);
    assert_eq!(
        (
            flight.departure_ms,
            flight.switch_at_ms,
            flight.arrival_ms,
            flight.runs_dry
        ),
        (
            progress.departure_ms,
            progress.switch_at_ms,
            progress.arrival_ms,
            progress.runs_dry
        )
    );
    assert_eq!(flight.arrival, progress.arrival_point);
}

/// VP-T04: in another room, unavailable; moored, on without a flight and at rest.
#[test]
fn vp_t04_elsewhere_unavailable_moored_without_flight() {
    let [viewing, other] = genres();
    let elsewhere = world_with(&other, &viewing, RANGE_M, true);
    assert_eq!(elsewhere.pilot_view(CREW, AT_MS), PilotView::Unavailable);
    let moored = world_with(&viewing, &viewing, RANGE_M, false);
    let image = pilot(moored.pilot_view(CREW, AT_MS));
    assert!(image.frame.is_some());
    assert_eq!(image.flight, None);
    assert_eq!(image.velocity_mm_s, (0, 0));
    assert_eq!(
        image.position,
        moored
            .vessel_position(EntityId(WATCHER), AT_MS)
            .expect("a position")
    );
}

/// MP-T01 (`specs/noyau/mfd-pilote.md`, 3.1; MP-I3): the pilot's image carries the vessel, with
/// the fuel of the kernel at the time asked about, and the flight with its bodies, its two
/// thrusts, its end and its fuel, by names and keys only.
#[test]
fn mp_t01_the_pilot_sees_its_vessel_and_engines() {
    let kernel = world();
    let image = pilot(kernel.pilot_view(CREW, AT_MS));
    let sheet = kernel.vessel_view(CREW).expect("a sheet");
    let vessel = image.vessel.expect("the vessel");
    assert_eq!(
        (vessel.name.as_str(), vessel.class.as_str()),
        (sheet.name.as_str(), sheet.class_designation.as_str())
    );
    assert_eq!(
        vessel.fuel,
        kernel
            .fuel_on_board(EntityId(WATCHER), AT_MS)
            .expect("a fuel")
    );
    assert!(vessel.fuel < TANK && vessel.fuel <= vessel.tank_capacity);
    assert!(vessel.fuel_flow > 0);
    let modules: Vec<(String, u32)> = sheet
        .modules
        .iter()
        .map(|m| (m.designation.clone(), m.count))
        .collect();
    assert_eq!(vessel.modules, modules);
    let flight = image.flight.expect("a flight");
    let progress = kernel
        .flight_progress(EntityId(WATCHER), AT_MS)
        .expect("a progress")
        .expect("a flight");
    assert!(flight.from_body.is_some() && flight.to_body.is_some());
    assert_eq!(flight.end_ms, progress.end_ms);
    assert_eq!(flight.departure_fuel, TANK);
    assert_eq!(
        flight.end_fuel,
        kernel
            .fuel_on_board(EntityId(WATCHER), flight.end_ms)
            .expect("a fuel")
    );
    let [first, second] = flight.thrust_nm_s2;
    assert_ne!(first, (0, 0));
    assert!(
        i128::from(first.0) * i128::from(second.0) + i128::from(first.1) * i128::from(second.1) < 0,
        "the switch turns the thrust"
    );
}

/// `kernel` once the watcher has cut its engine at its switch and resumed ten ticks later, and the
/// time of the resumption.
fn resumed_too_fast(kernel: &Kernel) -> (Kernel, i64) {
    let mut kernel = kernel.clone();
    let vessel = i64::try_from(WATCHER).expect("a number");
    let planned = kernel
        .flight_progress(EntityId(WATCHER), AT_MS)
        .expect("a progress")
        .expect("a flight");
    let tick = u64::try_from(planned.switch_at_ms / market_support::TICK_MS).expect("a tick");
    kernel.advance_to(tick).expect("advanced");
    let cut = [("vessel_id", vessel)];
    send(&mut kernel, tick, "vessel.engine.cut", &cut).expect("cut");
    kernel.advance_to(tick + 10).expect("advanced");
    let values = [
        ("vessel_id", vessel),
        ("destination", P1),
        ("acceleration", LIMIT),
    ];
    send(
        &mut kernel,
        tick + 10,
        "vessel.resumption.programmed",
        &values,
    )
    .expect("resumed");
    let resumed_ms = i64::try_from(tick + 10).expect("a time") * market_support::TICK_MS;
    let turned = kernel
        .flight_progress(EntityId(WATCHER), resumed_ms)
        .expect("a progress")
        .expect("a flight");
    assert!(turned.turn.is_some(), "no turn: {turned:?}");
    (kernel, resumed_ms)
}

/// MP-T02 (`specs/noyau/mfd-pilote.md`, 3.1), kernel side: `client/tests/trajectory.json` holds
/// the flights of this world as the pilot's image gives them, and the positions the kernel
/// computes along them. The client test retraces them from the two thrusts. The last flight
/// starts with a turn: cut on its way, too fast to stop, then resumed.
#[test]
fn mp_t02_the_client_reference_holds_the_kernel_trajectories() {
    let kernel = world();
    let (resumed, resumed_ms) = resumed_too_fast(&kernel);
    let flights: Vec<serde_json::Value> = [
        (&kernel, WATCHER, AT_MS),
        (&kernel, NEIGHBOUR, AT_MS),
        (&kernel, FAR, AT_MS),
        (&resumed, WATCHER, resumed_ms),
    ]
    .into_iter()
    .map(|(kernel, vessel, at_ms)| {
        let p = kernel
            .flight_progress(EntityId(vessel), at_ms)
            .expect("a progress")
            .expect("a flight");
        let span = p.arrival_ms - p.departure_ms;
        let positions: Vec<serde_json::Value> = (0..=8)
            .map(|step| p.departure_ms + span * step / 8)
            .chain([p.switch_at_ms - 1, p.switch_at_ms, p.switch_at_ms + 1])
            .map(|t| {
                let at = kernel
                    .vessel_position(EntityId(vessel), t)
                    .expect("a position");
                serde_json::json!([t, at.x_m, at.y_m])
            })
            .collect();
        let mut flight = serde_json::json!({
            "departure_ms": p.departure_ms,
            "switch_at_ms": p.switch_at_ms,
            "arrival_ms": p.arrival_ms,
            "departure_x_m": p.departure_point.x_m,
            "departure_y_m": p.departure_point.y_m,
            "arrival_x_m": p.arrival_point.x_m,
            "arrival_y_m": p.arrival_point.y_m,
            "departure_velocity_um_s": [p.departure_velocity_um_s.0, p.departure_velocity_um_s.1],
            "arrival_velocity_um_s": [p.arrival_velocity_um_s.0, p.arrival_velocity_um_s.1],
            "thrust_nm_s2": p.thrust_nm_s2.map(|(x, y)| [x, y]),
            "positions": positions,
        });
        if let Some(turn) = p.turn {
            flight["turn"] = serde_json::json!({
                "end_ms": turn.end_ms,
                "x_m": turn.position.x_m,
                "y_m": turn.position.y_m,
                "velocity_um_s": [turn.velocity_um_s.0, turn.velocity_um_s.1],
                "thrust_nm_s2": [turn.thrust_nm_s2.0, turn.thrust_nm_s2.1],
            });
        }
        flight
    })
    .collect();
    let expected = serde_json::json!({
        "_comment": "Written from the kernel; checked by crates/kernel/tests/radar.rs (MP-T02). Positions: time, x, y, in metres.",
        "flights": flights,
    });
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../client/tests/trajectory.json");
    let found: serde_json::Value = std::fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    if std::env::var_os("WRITE_REFERENCE").is_some() {
        std::fs::write(&path, format!("{expected:#}\n")).expect("written");
        return;
    }
    assert_eq!(found, expected, "expected:\n{expected:#}");
}
