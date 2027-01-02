//! The departure order given from the pilot console (`specs/noyau/ordre-de-depart.md`): OD-T01
//! to OD-T04, on the world of the flight tests whose stations have docks. No genre, station nor
//! class is named: they come from the helpers of the flight tests and the test plan.

mod common;
mod flight_support;
mod market_support;

use flight_support::*;
use kernel::{
    DepartureRefusal, EntityId, FactPayload, Intent, IntentBody, IntentRejection, IntentStatus,
    Kernel, OrbitOrder, OrbitalPoint, PilotDestination, PilotFlight, PilotJump, PilotOrbit,
    PilotView, PlaceAnchor, VesselState,
};

const VESSEL: u64 = 11;
const CREW: EntityId = EntityId(7_001);
const DOCKS: u32 = 2;
/// The least clearance distance of `specs/noyau/saut-et-emergence.md`, in metres.
const CLEARANCE_M: i64 = 100_000;
/// A station with docks on a central body of its own.
const FAR: i64 = 5_010;
const FAR_BODY: &str = "test_far_centre";
/// A body without establishment, 1 000 km in mean radius, and the place at its centre.
const GIANT: i64 = 5_020;
const GIANT_BODY: &str = "test_giant";
const GIANT_RADIUS_M: i64 = 1_000_000;
/// Its gravitational parameter, in millionths of km³/s².
const GIANT_GM: i64 = 2_000_000_000;

/// The stations of the flight tests, each with docks; the vessel moored at B1 on dock 1, its crew
/// member in a room of `starting` genre, the pilot view seen from rooms of the first genre.
fn world_starting_in(starting: usize) -> Kernel {
    world_filled(starting, TANK)
}

fn world_with_fuel(tank: i64) -> Kernel {
    world_filled(0, tank)
}

fn world_filled(starting: usize, tank: i64) -> Kernel {
    world_filled_with_surface(starting, tank, false)
}

fn world_filled_with_surface(starting: usize, tank: i64, surface: bool) -> Kernel {
    let mut kernel = Kernel::new("r1");
    common::record_catalog(&mut kernel, 0);
    let mut facts = catalogue_facts(SETUP);
    if surface {
        let mut ceres = body("ceres", None);
        if let FactPayload::SpaceBodyDefined {
            mean_radius_m,
            rotation_initial_ndeg,
            rotation_ndeg_per_day,
            ..
        } = &mut ceres
        {
            *mean_radius_m = 469_700;
            *rotation_initial_ndeg = Some(0);
            *rotation_ndeg_per_day = Some(1);
        }
        facts.push(ceres);
    }
    facts.push(body(FAR_BODY, None));
    // 2 000 km³/s²: a kilometre a second, 1 000 km above the ground.
    let mut giant = body(GIANT_BODY, Some((40_000_000, 100_000_000_000, 0)));
    if let FactPayload::SpaceBodyDefined {
        gm_micro_km3_s2, ..
    } = &mut giant
    {
        *gm_micro_km3_s2 = Some(GIANT_GM);
    }
    facts.push(giant);
    let mut objects = objects();
    objects.push(FactPayload::PlaceCreationCompleted {
        place: id(GIANT),
        enclosing_place: None,
        name: Some(GIANT_BODY.to_string()),
        reason: common::reason(),
        docks: None,
    });
    objects.push(FactPayload::PlaceBodyDeclared {
        place: id(GIANT),
        body: GIANT_BODY.to_string(),
        anchor: None,
        distance_m: None,
        angle_ndeg: None,
    });
    objects.push(place(FAR));
    objects.push(FactPayload::PlaceBodyDeclared {
        place: id(FAR),
        body: FAR_BODY.to_string(),
        anchor: None,
        distance_m: None,
        angle_ndeg: None,
    });
    facts.extend(objects.into_iter().map(|fact| {
        match fact {
            FactPayload::PlaceBodyDeclared { place, .. }
                if surface && (place == id(B1) || place == id(P1)) =>
            {
                FactPayload::PlaceBodyDeclared {
                    place,
                    body: "ceres".to_string(),
                    anchor: Some(PlaceAnchor::Rotation),
                    distance_m: Some(469_700),
                    angle_ndeg: Some(if place == id(B1) { 0 } else { 90_000_000_000 }),
                }
            }
            FactPayload::PlaceCreationCompleted {
                place,
                enclosing_place,
                name,
                reason,
                docks: None,
            } if STATIONS
                .iter()
                .chain([FAR].iter())
                .any(|station| id(*station) == place) =>
            {
                FactPayload::PlaceCreationCompleted {
                    place,
                    enclosing_place,
                    name,
                    reason,
                    docks: Some(DOCKS),
                }
            }
            other => other,
        }
    }));
    accept(&mut kernel, facts);
    record_types(&mut kernel, SETUP);
    let plan = common::plan();
    let mut vessel = class_facts(VESSEL, &[DRIVE, HOLD], None);
    if let FactPayload::VesselClassDefined { plan: p, .. } = &mut vessel[0] {
        *p = plan.clone();
    }
    for fact in registration(VESSEL, B1, &[DRIVE, HOLD]) {
        vessel.push(match fact {
            FactPayload::VesselRegistrationCompleted { .. } => with_dock(fact, 1),
            other => other,
        });
    }
    accept(&mut kernel, vessel);
    accept(
        &mut kernel,
        vec![
            FactPayload::CharacterCreationCompleted {
                character: CREW,
                name: "crew".to_string(),
                place: EntityId(100 * VESSEL + 99),
                reason: common::reason(),
            },
            FactPayload::VesselCrewMemberAssigned {
                vessel: EntityId(VESSEL),
                character: CREW,
                role: None,
                reason: common::reason(),
            },
            FactPayload::PresenceConventionDefined {
                starting_genre: plan.pieces[starting].kind.clone(),

                crew_only_genres: Vec::new(),
                reason: common::reason(),
            },
            FactPayload::RadarConventionDefined {
                viewing_genre: plan.pieces[0].kind.clone(),
                range_m: 10_000_000,
                reason: common::reason(),
            },
        ],
    );
    fill(&mut kernel, 0, VESSEL, tank).expect("filled");
    kernel
}

fn with_dock(fact: FactPayload, dock: u32) -> FactPayload {
    match fact {
        FactPayload::VesselRegistrationCompleted {
            vessel,
            owner,
            vessel_class,
            place,
            moored_at,
            permanent_identity,
            name,
            flag,
            categories,
            systems,
            modules,
            reason,
            ..
        } => FactPayload::VesselRegistrationCompleted {
            vessel,
            owner,
            vessel_class,
            place,
            moored_at,
            permanent_identity,
            name,
            flag,
            categories,
            systems,
            modules,
            reason,
            dock: Some(dock),
        },
        other => other,
    }
}

fn world() -> Kernel {
    world_starting_in(0)
}

fn order(destination: &str, acceleration: i64, id: &str) -> Intent {
    Intent {
        intent_id: id.to_string(),
        character: CREW,
        session_character: CREW,
        body: IntentBody::DepartureOrder {
            destination: destination.to_string(),
            acceleration_mm_s2: acceleration,
        },
    }
}

/// The name the kernel lists for the docks of `station`.
fn dock_name(kernel: &Kernel, station: i64) -> Option<String> {
    kernel
        .docks()
        .into_iter()
        .find(|(place, _, _)| *place == id(station))
        .map(|(_, name, _)| name)
}

/// The name of a station other than the berth, from the docks the kernel lists.
fn elsewhere(kernel: &Kernel) -> String {
    dock_name(kernel, P1).expect("another station")
}

/// The name the helpers give a place without docks.
fn undocked_name() -> String {
    match place(NOWHERE) {
        FactPayload::PlaceCreationCompleted { name, .. } => name.expect("a name"),
        _ => unreachable!(),
    }
}

fn max_acceleration(kernel: &Kernel) -> Option<i64> {
    match kernel.pilot_view(CREW, 0) {
        PilotView::On(image) => image.vessel?.max_acceleration,
        PilotView::Unavailable => None,
    }
}

/// OD-T01 (3.2, OD-I1): an order from the console writes one programming fact, authored by the
/// character and produced by the intention; the pilot's image then shows the flight there.
#[test]
fn od_t01_an_order_from_the_console_starts_the_flight() {
    let mut kernel = world();
    let to = elsewhere(&kernel);
    let before = kernel.fact_log().len();
    let fact = kernel
        .submit_intent(1, &order(&to, LIMIT / 2, "order-1"))
        .expect("an accepted order")
        .clone();
    assert_eq!(fact.payload().fact_type(), "vessel.destination.programmed");
    assert_eq!(fact.executor(), Some(CREW));
    assert_eq!(fact.produced_by(), Some("order-1"));
    let written = kernel
        .fact_log()
        .iter()
        .skip(before)
        .filter(|f| f.payload().fact_type() == "vessel.destination.programmed")
        .count();
    assert_eq!(written, 1);
    let PilotView::On(image) = kernel.pilot_view(CREW, 600_000) else {
        panic!("the pilot view is on");
    };
    let flight = image.flight.expect("a flight");
    assert_eq!(flight.to, to);
    assert!(
        !flight.clearance,
        "an ordinary flight is no clearance (NV-6)"
    );
    assert_eq!(image.vessel.expect("the vessel").berth, None);
}

#[test]
fn j54_route_decisions_match_the_active_flight_without_writing_facts() {
    let mut kernel = world_filled_with_surface(0, TANK, true);
    let to = elsewhere(&kernel);
    kernel
        .submit_intent(1, &order(&to, LIMIT / 2, "route-trace"))
        .expect("an accepted order");
    let facts_before = kernel.fact_log().len();
    let decisions = kernel
        .pilot_route_decisions(CREW, ms(2))
        .expect("the reconstructed route must match the programmed flight");
    assert_eq!(decisions.len(), 1);
    assert_eq!(decisions[0].source, "Route::plan_with_decision");
    assert_eq!(kernel.fact_log().len(), facts_before);
}

/// OD-T02 (3.2): each refusal gives its code and writes nothing; FAR stands around another central
/// body than B1.
#[test]
fn od_t02_each_refusal_writes_nothing() {
    let refused = |refusal| Err(IntentRejection::Departure(refusal));
    let mut away = world_starting_in(1);
    let to = elsewhere(&away);
    let len = away.fact_log().len();
    assert_eq!(
        away.submit_intent(1, &order(&to, 1, "a")).map(drop),
        refused(DepartureRefusal::NotAtConsole)
    );
    assert_eq!(away.fact_log().len(), len);

    let mut kernel = world();
    let len = kernel.fact_log().len();
    let berth = dock_name(&kernel, B1).expect("a berth");
    let unnamed = undocked_name();
    let allowed = max_acceleration(&kernel).expect("a maximum");
    let far = dock_name(&kernel, FAR).expect("a station around another centre");
    for (destination, acceleration, refusal) in [
        ("", 1, DepartureRefusal::UnknownDestination),
        (unnamed.as_str(), 1, DepartureRefusal::UnknownDestination),
        (berth.as_str(), 1, DepartureRefusal::SamePlace),
        (to.as_str(), 0, DepartureRefusal::BadAcceleration),
        (to.as_str(), allowed + 1, DepartureRefusal::BadAcceleration),
        (far.as_str(), 1, DepartureRefusal::OutOfReach),
    ] {
        assert_eq!(
            kernel
                .submit_intent(1, &order(destination, acceleration, "b"))
                .map(drop),
            refused(refusal),
            "{destination} at {acceleration}"
        );
        assert_eq!(kernel.fact_log().len(), len);
    }
    kernel
        .submit_intent(1, &order(&to, allowed, "c"))
        .expect("an accepted order");
    let len = kernel.fact_log().len();
    assert_eq!(
        kernel.submit_intent(2, &order(&berth, 1, "d")).map(drop),
        refused(DepartureRefusal::InFlight)
    );
    assert_eq!(kernel.fact_log().len(), len);
}

/// OD-T03 (3.2): the replay gives the same flight; the same intention gives the same status.
#[test]
fn od_t03_replay_and_the_same_intention() {
    let mut kernel = world();
    let to = elsewhere(&kernel);
    let intent = order(&to, LIMIT / 2, "order-3");
    kernel.submit_intent(1, &intent).expect("an accepted order");
    assert!(matches!(
        kernel.intent_status(&intent),
        IntentStatus::Same(_)
    ));
    assert!(matches!(
        kernel.intent_status(&order(&to, LIMIT / 4, "order-3")),
        IntentStatus::Different(_)
    ));
    kernel
        .check_live_state()
        .expect("the replay gives the same state");
    let before = kernel.flight_progress(EntityId(VESSEL), 600_000);
    assert!(matches!(before, Ok(Some(_))));
    kernel.rebuild_live_state();
    assert_eq!(kernel.flight_progress(EntityId(VESSEL), 600_000), before);
}

/// OD-T04 (3.3, OD-I2): the docks are the stations with docks attached to a body, names
/// unique; moored, the pilot's image gives the berth and the highest acceleration.
#[test]
fn od_t04_docks_berth_and_maximum() {
    let kernel = world();
    let docks = kernel.docks();
    let mut expected: Vec<EntityId> = [B1, P1, R1, FAR].iter().map(|s| id(*s)).collect();
    expected.sort();
    let mut found: Vec<EntityId> = docks.iter().map(|(place, _, _)| *place).collect();
    found.sort();
    assert_eq!(found, expected);
    let mut names: Vec<&String> = docks.iter().map(|(_, name, _)| name).collect();
    names.dedup();
    assert_eq!(names.len(), docks.len());
    assert!(docks.iter().all(|(_, _, body)| !body.is_empty()));
    let PilotView::On(image) = kernel.pilot_view(CREW, 0) else {
        panic!("the pilot view is on");
    };
    let vessel = image.vessel.expect("the vessel");
    assert_eq!(vessel.berth, dock_name(&kernel, B1));
    assert!(!vessel.holding);
    assert!(
        vessel
            .max_acceleration
            .is_some_and(|max| max > 0 && max <= LIMIT)
    );
}

fn jump(destination: &str, id: &str) -> Intent {
    overdriven(destination, id, 100)
}

fn overdriven(destination: &str, id: &str, overdrive_pct: i64) -> Intent {
    Intent {
        intent_id: id.to_string(),
        character: CREW,
        session_character: CREW,
        body: IntentBody::JumpOrder {
            destination: destination.to_string(),
            overdrive_pct,
            orbit: None,
        },
    }
}

/// A jump to the orbit of the giant.
fn orbit_jump(altitude_m: i64, retrograde: bool, id: &str) -> Intent {
    let mut intent = jump(GIANT_BODY, id);
    if let IntentBody::JumpOrder { orbit, .. } = &mut intent.body {
        *orbit = Some(OrbitOrder {
            altitude_m,
            retrograde,
        });
    }
    intent
}

fn written(kernel: &Kernel, fact_type: &str) -> usize {
    kernel
        .fact_log()
        .iter()
        .filter(|f| f.payload().fact_type() == fact_type)
        .count()
}

fn clearance(destination: &str, id: &str) -> Intent {
    clearance_to(destination, id, CLEARANCE_M)
}

fn clearance_to(destination: &str, id: &str, distance_m: i64) -> Intent {
    Intent {
        intent_id: id.to_string(),
        character: CREW,
        session_character: CREW,
        body: IntentBody::ClearanceOrder {
            destination: destination.to_string(),
            acceleration_mm_s2: LIMIT / 2,
            distance_m,
        },
    }
}

/// Clears the berth towards `to` and advances until the vessel drifts at the clearance
/// distance; gives the tick reached.
fn cleared(kernel: &mut Kernel, to: &str) -> u64 {
    if written(kernel, "vessel.clearance.programmed") == 0 {
        kernel
            .submit_intent(1, &clearance(to, "clear"))
            .expect("an accepted clearance");
    }
    let mut tick = 1;
    while written(kernel, "vessel.clearance.completed") == 0 {
        tick += 10;
        assert!(tick < 10_000, "the clearance never ends");
        kernel.advance_to(tick).expect("advanced");
    }
    tick
}

/// World time of `tick`, in ms.
fn ms(tick: u64) -> i64 {
    i64::try_from(tick).unwrap() * 60_000
}

fn reserve(kernel: &Kernel, time_ms: i64) -> (i64, i64) {
    match kernel.pilot_view(CREW, time_ms) {
        PilotView::On(image) => {
            let vessel = image.vessel.expect("the vessel");
            (vessel.jump_reserve, vessel.jump_reserve_capacity)
        }
        PilotView::Unavailable => panic!("the pilot view is on"),
    }
}

/// SE-1 (`specs/noyau/saut-et-emergence.md`): the clearance leaves the berth and ends adrift;
/// a jump order then writes the start fact, the vessel is jumping and out of sight, then
/// emerges near the destination and, a dock being free, docks there after the approach
/// (provisional, until the CONTACT sequence).
#[test]
fn se_t01_a_jump_leaves_then_emerges_and_docks() {
    let mut kernel = world();
    let to = elsewhere(&kernel);
    let fact = kernel
        .submit_intent(1, &clearance(&to, "clear-1"))
        .expect("an accepted clearance")
        .clone();
    assert_eq!(fact.payload().fact_type(), "vessel.clearance.programmed");
    assert!(kernel.moored_at(EntityId(VESSEL)).is_none());
    kernel.advance_to(1_000).expect("advanced");
    assert_eq!(written(&kernel, "vessel.clearance.completed"), 1);
    assert_eq!(
        kernel.vessel_state(EntityId(VESSEL)),
        Ok(VesselState::Adrift)
    );
    kernel
        .submit_intent(1_000, &jump(&to, "jump-1"))
        .expect("an accepted jump");
    assert_eq!(written(&kernel, "vessel.jump.started"), 1);
    assert!(matches!(
        kernel.vessel_state(EntityId(VESSEL)),
        Ok(VesselState::Jumping { .. })
    ));
    kernel.advance_to(5_000_000).expect("advanced");
    assert_eq!(written(&kernel, "vessel.jump.emerged"), 1);
    assert_eq!(written(&kernel, "vessel.docking.completed"), 1);
    assert_eq!(kernel.moored_at(EntityId(VESSEL)), Some(id(P1)));
}

fn jump_hold(kernel: &Kernel, tick: u64) -> Option<&'static str> {
    match kernel.pilot_view(CREW, ms(tick)) {
        PilotView::On(image) => image.vessel.expect("the vessel").jump_hold,
        PilotView::Unavailable => panic!("the pilot view is on"),
    }
}

/// SE-T17: the pilot view tells what holds any jump back, in the words of the refusal the kernel
/// would give, and nothing once the vessel is clear; too fast, the jump only brakes first.
#[test]
fn se_t17_the_pilot_view_tells_what_holds_the_jump_back() {
    let mut kernel = world();
    let to = elsewhere(&kernel);
    assert!(jump_hold(&kernel, 0).is_some(), "a jump from a berth");
    kernel
        .submit_intent(1, &clearance(&to, "clear"))
        .expect("an accepted clearance");
    kernel.advance_to(2).expect("advanced");
    let held = jump_hold(&kernel, 2).expect("held near the station");
    let refused = kernel
        .submit_intent(2, &jump(&to, "early"))
        .expect_err("a jump too early");
    assert_eq!(refused.reason(), held);
    let tick = cleared(&mut kernel, &to);
    assert_eq!(jump_hold(&kernel, tick), None);
    kernel
        .submit_intent(tick, &jump(&to, "jump"))
        .expect("an accepted jump");

    let mut fast = world();
    let tick = launched_at(&mut fast, &to, 14_000_000);
    assert_eq!(jump_hold(&fast, tick), Some("departure.too_fast"));
}

/// SE-1, no dock free: the vessel emerges and holds near the destination; the pilot view
/// names that station as the berth, marked holding.
#[test]
fn se_t01b_a_jump_to_a_full_station_emerges_holding() {
    let mut kernel = world();
    for (other, dock) in [(21, 1), (22, 2)] {
        let mut facts = class_facts(other, &[DRIVE, HOLD], None);
        facts.extend(
            registration(other, P1, &[DRIVE, HOLD])
                .into_iter()
                .map(|fact| with_dock(fact, dock)),
        );
        accept(&mut kernel, facts);
    }
    let to = elsewhere(&kernel);
    kernel
        .submit_intent(1, &clearance(&to, "clear-1"))
        .expect("an accepted clearance");
    kernel.advance_to(1_000).expect("advanced");
    kernel
        .submit_intent(1_000, &jump(&to, "jump-1"))
        .expect("an accepted jump");
    kernel.advance_to(5_000_000).expect("advanced");
    assert_eq!(written(&kernel, "vessel.docking.completed"), 0);
    assert_eq!(written(&kernel, "vessel.holding.started"), 1);
    let PilotView::On(image) = kernel.pilot_view(CREW, ms(5_000_000)) else {
        panic!("the pilot view is on");
    };
    let vessel = image.vessel.expect("the vessel");
    assert_eq!(vessel.berth, Some(to));
    assert!(vessel.holding);
}

/// SE-2: the refusals write nothing: a jump from the berth is too close, a jump during the
/// clearance too, a clearance needs a berth.
#[test]
fn se_t02_refusals_write_nothing() {
    let refused = |refusal| Err(IntentRejection::Departure(refusal));
    let mut kernel = world();
    let to = elsewhere(&kernel);
    let berth = dock_name(&kernel, B1).expect("a berth");
    let len = kernel.fact_log().len();
    for (destination, refusal) in [
        ("", DepartureRefusal::UnknownDestination),
        (to.as_str(), DepartureRefusal::TooClose),
    ] {
        assert_eq!(
            kernel.submit_intent(1, &jump(destination, "x")).map(drop),
            refused(refusal)
        );
        assert_eq!(kernel.fact_log().len(), len);
    }
    assert_eq!(
        kernel.submit_intent(1, &clearance(&berth, "x")).map(drop),
        refused(DepartureRefusal::SamePlace)
    );
    assert_eq!(kernel.fact_log().len(), len);
    kernel
        .submit_intent(1, &clearance(&to, "y"))
        .expect("accepted");
    let len = kernel.fact_log().len();
    assert_eq!(
        kernel.submit_intent(2, &jump(&to, "z")).map(drop),
        refused(DepartureRefusal::TooClose)
    );
    assert_eq!(
        kernel.submit_intent(2, &clearance(&to, "z")).map(drop),
        refused(DepartureRefusal::InFlight)
    );
    assert_eq!(kernel.fact_log().len(), len);
}

/// SE-3: the replay of the facts gives the same state, while clearing, jumping and after
/// emerging.
#[test]
fn se_t03_replay_is_reproducible() {
    let mut kernel = world();
    let to = elsewhere(&kernel);
    kernel
        .submit_intent(1, &clearance(&to, "c"))
        .expect("accepted");
    kernel
        .check_live_state()
        .expect("same state while clearing");
    let tick = cleared(&mut kernel, &to);
    kernel.check_live_state().expect("same state adrift");
    kernel
        .submit_intent(tick, &jump(&to, "j"))
        .expect("accepted");
    kernel.check_live_state().expect("same state while jumping");
    kernel.advance_to(tick + 5_000_000).expect("advanced");
    kernel.check_live_state().expect("same state once emerged");
    let before = kernel.vessel_state(EntityId(VESSEL));
    kernel.rebuild_live_state();
    assert_eq!(kernel.vessel_state(EntityId(VESSEL)), before);
}

/// Flies towards `to` at full thrust until the vessel goes at `speed_mm_s` relative to the
/// place it left; gives the tick reached.
fn launched_at(kernel: &mut Kernel, to: &str, speed_mm_s: i64) -> u64 {
    kernel
        .submit_intent(1, &order(to, LIMIT, "leave"))
        .expect("an accepted departure");
    let flight = flight_view(kernel, ms(2)).expect("a flight under way");
    let velocity = |tick| {
        kernel
            .flight_progress(EntityId(VESSEL), ms(tick))
            .expect("asked")
            .expect("a flight")
            .velocity_mm_s
    };
    let left = velocity(1);
    let ticks = (2..)
        .find(|tick| {
            let (x, y) = velocity(*tick);
            ((x - left.0).pow(2) + (y - left.1).pow(2)).isqrt() > speed_mm_s
        })
        .expect("a tick");
    assert!(ms(ticks) < flight.switch_at_ms, "too short a flight");
    kernel.advance_to(ticks).expect("advanced");
    ticks
}

fn fuel(kernel: &Kernel, tick: u64) -> i64 {
    kernel
        .fuel_on_board(EntityId(VESSEL), ms(tick))
        .expect("a tank")
}

/// SE-13: a jump order in flight, under the entry speed, cuts the thrust and jumps at once.
#[test]
fn se_t13_a_jump_order_cuts_the_engines() {
    let mut kernel = world();
    let to = elsewhere(&kernel);
    let tick = launched_at(&mut kernel, &to, 5_000_000);
    let before = fuel(&kernel, tick);
    kernel
        .submit_intent(tick, &jump(&to, "j"))
        .expect("an accepted jump");
    assert_eq!(written(&kernel, "vessel.jump.started"), 1);
    assert_eq!(written(&kernel, "vessel.jump.programmed"), 0);
    assert_eq!(fuel(&kernel, tick), before, "the flight burned its fuel");
    kernel.check_live_state().expect("same state while jumping");
    kernel.advance_to(tick + 5_000).expect("advanced");
    assert_eq!(written(&kernel, "vessel.flight.arrived"), 0);
    assert_eq!(kernel.moored_at(EntityId(VESSEL)), Some(id(P1)));
}

/// A same-body jump cannot emerge beneath the surface; refusal preserves the active flight.
#[test]
fn se_unsafe_emergence_preserves_the_active_flight() {
    let mut kernel = world_filled_with_surface(0, TANK, true);
    let to = elsewhere(&kernel);
    kernel
        .submit_intent(1, &order(&to, LIMIT, "surface-flight"))
        .expect("departure");
    let tick = (2..100)
        .find(|&tick| {
            kernel.advance_to(tick).expect("ordinary flight advances");
            jump_hold(&kernel, tick).is_none()
                && kernel
                    .flight_progress(EntityId(VESSEL), ms(tick))
                    .expect("progress")
                    .is_some()
        })
        .expect("an unsafe emergence while in flight");
    let state_before = kernel.vessel_state(EntityId(VESSEL));
    let progress_before = kernel
        .flight_progress(EntityId(VESSEL), ms(tick))
        .expect("progress");
    let facts_before = kernel.fact_log().len();
    assert_eq!(
        kernel
            .submit_intent(tick, &jump(&to, "unsafe-jump"))
            .map(drop),
        Err(IntentRejection::Departure(
            DepartureRefusal::UnsafeEmergence
        ))
    );
    assert_eq!(kernel.fact_log().len(), facts_before);
    assert_eq!(kernel.vessel_state(EntityId(VESSEL)), state_before);
    assert_eq!(
        kernel
            .flight_progress(EntityId(VESSEL), ms(tick))
            .expect("progress"),
        progress_before
    );
    assert_eq!(written(&kernel, "vessel.jump.started"), 0);
    assert_eq!(written(&kernel, "vessel.jump.programmed"), 0);
    kernel
        .advance_to(tick + 1)
        .expect("ordinary flight advances");
    assert!(
        kernel
            .flight_progress(EntityId(VESSEL), ms(tick + 1))
            .expect("progress")
            .is_some()
    );
}

/// SE-14: above the entry speed, the vessel brakes first, and the engine writes the jump by
/// itself at the end of the braking, with the overdrive ordered.
#[test]
fn se_t14_a_vessel_too_fast_brakes_then_jumps() {
    let run = |drifting: bool, overdrive_pct: i64| {
        let mut kernel = world();
        let to = elsewhere(&kernel);
        let mut tick = launched_at(&mut kernel, &to, 14_000_000);
        if drifting {
            kernel.submit_intent(tick, &reset("cut")).expect("cut");
            tick += 30;
            kernel.advance_to(tick).expect("advanced");
        }
        let before = fuel(&kernel, tick);
        let (full, _) = reserve(&kernel, ms(tick));
        let fact = kernel
            .submit_intent(tick, &overdriven(&to, "j", overdrive_pct))
            .expect("an accepted jump")
            .clone();
        assert_eq!(fact.payload().fact_type(), "vessel.jump.programmed");
        assert_eq!(written(&kernel, "vessel.jump.started"), 0);
        kernel.check_live_state().expect("same state while braking");
        let flight = flight_view(&kernel, ms(tick)).expect("a braking under way");
        assert!(flight.clearance && flight.braking && !flight.runs_dry);
        // From about 14 km/s to 9.9 km/s at full thrust, straight.
        let least = 4_100_000 * 1_000 / LIMIT;
        let lasted = flight.arrival_ms - flight.departure_ms;
        assert!(
            (least..least + least / 5).contains(&lasted),
            "{lasted} ms, at least {least}"
        );
        let end = u64::try_from(flight.arrival_ms.div_euclid(60_000)).unwrap() + 1;
        kernel
            .advance_to(end - 1)
            .expect("advanced to the business tick");
        assert_eq!(written(&kernel, "vessel.jump.started"), 0);
        assert!(
            kernel
                .advance_interactive_to(flight.arrival_ms)
                .expect("braking ends")
        );
        assert_eq!(written(&kernel, "vessel.jump.started"), 1);
        assert_eq!(written(&kernel, "vessel.clearance.completed"), 0);
        assert!(fuel(&kernel, end) < before, "braking burns fuel");
        let (started, emerges) = jump_window(&kernel, flight.arrival_ms).expect("a jump under way");
        assert_eq!(
            started, flight.arrival_ms,
            "jump begins at the physical end of braking"
        );
        assert!(emerges > started);
        let (left, _) = reserve(&kernel, flight.arrival_ms);
        kernel.check_live_state().expect("same state while jumping");
        kernel.advance_to(end + 5_000).expect("advanced");
        assert_eq!(kernel.moored_at(EntityId(VESSEL)), Some(id(P1)));
        full - left
    };
    for drifting in [false, true] {
        let (once, twice) = (run(drifting, 100), run(drifting, 200));
        assert!(
            once > 0 && (twice - 2 * once).abs() <= 2,
            "the overdrive is lost: {twice} against {once}"
        );
    }
}

/// SE-15: RESET NAV during the braking cancels the jump.
#[test]
fn se_t15_a_nav_reset_cancels_the_braking() {
    let mut kernel = world();
    let to = elsewhere(&kernel);
    let tick = launched_at(&mut kernel, &to, 14_000_000);
    kernel
        .submit_intent(tick, &jump(&to, "j"))
        .expect("braking");
    kernel.advance_to(tick + 2).expect("advanced");
    kernel.submit_intent(tick + 2, &reset("cut")).expect("cut");
    kernel.advance_to(tick + 5_000).expect("advanced");
    assert_eq!(written(&kernel, "vessel.jump.started"), 0);
    assert_eq!(
        kernel.vessel_state(EntityId(VESSEL)),
        Ok(VesselState::Adrift)
    );
}

/// SE-16: without the fuel to brake, the jump is refused at the order and nothing is written.
#[test]
fn se_t16_a_jump_without_the_fuel_to_brake_is_refused() {
    let mut kernel = world_with_fuel(TANK / 15);
    let to = elsewhere(&kernel);
    let flight = {
        kernel
            .submit_intent(1, &order(&to, LIMIT, "leave"))
            .expect("an accepted departure");
        flight_view(&kernel, ms(2)).expect("a flight under way")
    };
    assert!(flight.runs_dry);
    let tick = u64::try_from(flight.end_ms / 60_000).unwrap() - 1;
    kernel.advance_to(tick).expect("advanced");
    let len = kernel.fact_log().len();
    assert_eq!(
        kernel.submit_intent(tick, &jump(&to, "j")).map(drop),
        Err(IntentRejection::Departure(DepartureRefusal::FuelTooLow))
    );
    assert_eq!(kernel.fact_log().len(), len);
}

fn reset(id: &str) -> Intent {
    Intent {
        intent_id: id.to_string(),
        character: CREW,
        session_character: CREW,
        body: IntentBody::NavReset,
    }
}

/// SE-7: the jump spends its distance from the reserve, which refills in an hour.
#[test]
fn se_t04_the_jump_spends_the_reserve_which_refills() {
    let mut kernel = world();
    let to = elsewhere(&kernel);
    let (full, capacity) = reserve(&kernel, 0);
    assert_eq!(full, capacity);
    assert!(capacity > 0);
    let tick = cleared(&mut kernel, &to);
    kernel
        .submit_intent(tick, &jump(&to, "j"))
        .expect("accepted");
    let jumped_ms = ms(tick);
    let (left, _) = reserve(&kernel, jumped_ms);
    assert!(left < capacity);
    let (later, _) = reserve(&kernel, jumped_ms + 3_600_000);
    assert_eq!(later, capacity);
}

/// SE-8: the pilot chooses the clearance distance, never under the least one: a shorter one
/// is refused as too close and writes nothing, a longer one is accepted.
#[test]
fn se_t05_the_clearance_distance_is_chosen_above_the_least() {
    let mut kernel = world();
    let to = elsewhere(&kernel);
    let before = kernel.fact_log().len();
    assert_eq!(
        kernel
            .submit_intent(1, &clearance_to(&to, "clear-short", CLEARANCE_M - 1))
            .map(|_| ()),
        Err(IntentRejection::Departure(DepartureRefusal::TooClose))
    );
    assert_eq!(kernel.fact_log().len(), before);
    kernel
        .submit_intent(1, &clearance_to(&to, "clear-long", 3 * CLEARANCE_M))
        .expect("an accepted clearance");
    kernel.advance_to(1_000).expect("advanced");
    assert_eq!(written(&kernel, "vessel.clearance.completed"), 1);
    kernel
        .submit_intent(1_000, &jump(&to, "jump-long"))
        .expect("an accepted jump");
}

fn jump_window(kernel: &Kernel, time_ms: i64) -> Option<(i64, i64)> {
    jump_view(kernel, time_ms).map(|j| (j.started_ms, j.emerges_ms))
}

fn jump_view(kernel: &Kernel, time_ms: i64) -> Option<PilotJump> {
    match kernel.pilot_view(CREW, time_ms) {
        PilotView::On(image) => image.vessel.expect("the vessel").jump,
        PilotView::Unavailable => panic!("the pilot view is on"),
    }
}

fn flight_view(kernel: &Kernel, time_ms: i64) -> Option<PilotFlight> {
    match kernel.pilot_view(CREW, time_ms) {
        PilotView::On(image) => image.flight,
        PilotView::Unavailable => panic!("the pilot view is on"),
    }
}

/// SE-7b (`specs/noyau/saut-et-emergence.md`, rule 1 bis): a clearance at the declared
/// acceleration lasts between one minute and a minute and a half of real time (k = 24), its
/// acceleration lowered to last that long; a longer clearance keeps it.
#[test]
fn se_t11_the_clearance_lasts_about_75_s_of_real_time() {
    let lasting = |distance_m: i64| {
        let mut kernel = world();
        let to = elsewhere(&kernel);
        kernel
            .submit_intent(1, &clearance_to(&to, "clear-d", distance_m))
            .expect("an accepted clearance");
        let flight = flight_view(&kernel, ms(2)).expect("a clearance under way");
        flight.arrival_ms - flight.departure_ms
    };
    for distance_m in [CLEARANCE_M, 10 * CLEARANCE_M] {
        let lasted = lasting(distance_m);
        assert!(
            (1_440_000..=2_160_000).contains(&lasted),
            "{lasted} ms for {distance_m} m"
        );
    }
}

/// NV-6 (`specs/noyau/mfd-nav.md`, section 3.5): the pilot view marks a clearance as such and
/// names the destination of the jump under way.
#[test]
fn nv_t06_the_pilot_view_names_the_clearance_and_the_jump() {
    let mut kernel = world();
    let to = elsewhere(&kernel);
    kernel
        .submit_intent(1, &clearance(&to, "clear-n"))
        .expect("an accepted clearance");
    let flight = flight_view(&kernel, ms(2)).expect("a clearance under way");
    assert!(flight.clearance);
    assert_eq!(flight.to, to);
    let tick = cleared(&mut kernel, &to);
    kernel
        .submit_intent(tick, &jump(&to, "jump-n"))
        .expect("an accepted jump");
    assert_eq!(jump_view(&kernel, ms(tick)).expect("a jump").to, to);
}

/// SE-9: the pilot view gives the window of the jump under way, start and emergence, which the
/// cockpit plays; none before the jump nor after the emergence.
#[test]
fn se_t06_the_pilot_view_gives_the_jump_window() {
    let mut kernel = world();
    let to = elsewhere(&kernel);
    let tick = cleared(&mut kernel, &to);
    assert_eq!(jump_window(&kernel, ms(tick)), None);
    kernel
        .submit_intent(tick, &jump(&to, "jump-w"))
        .expect("an accepted jump");
    let (started, emerges) = jump_window(&kernel, ms(tick)).expect("a jump under way");
    assert_eq!(started, ms(tick));
    assert!(emerges > started);
    kernel.advance_to(5_000_000).expect("advanced");
    assert_eq!(written(&kernel, "vessel.jump.emerged"), 1);
    assert_eq!(jump_window(&kernel, ms(5_000_000)), None);
}

/// VP-1 (`specs/noyau/vue-pilote.md`, 3.3), regression: the image lost the central body once the
/// clearance had ended, though the vessel waits around it for its jump.
#[test]
fn vp_t08_the_central_body_stays_after_the_clearance() {
    let mut kernel = world();
    let frame = |kernel: &Kernel, time_ms: i64| match kernel.pilot_view(CREW, time_ms) {
        PilotView::On(image) => image.frame,
        PilotView::Unavailable => panic!("the pilot view is on"),
    };
    let to = elsewhere(&kernel);
    let docked = frame(&kernel, ms(1));
    assert!(docked.is_some());
    let tick = cleared(&mut kernel, &to);
    assert_eq!(flight_view(&kernel, ms(tick)), None);
    assert_eq!(frame(&kernel, ms(tick)), docked);
}

fn metres_between(a: OrbitalPoint, b: OrbitalPoint) -> i64 {
    let (dx, dy) = (i128::from(a.x_m - b.x_m), i128::from(a.y_m - b.y_m));
    i64::try_from((dx * dx + dy * dy).isqrt()).unwrap()
}

/// SE-1 (`specs/noyau/saut-et-emergence.md`, rule 6): the vessel emerges at the limit of the
/// control zone (halfway, from a closer place), approaches the station over about 30 simulated
/// minutes plus the terminal leg, and docks at the physical end of that approach.
#[test]
fn se_t08_the_emergence_glides_to_the_station_then_docks() {
    let mut kernel = world();
    let to = elsewhere(&kernel);
    let tick = cleared(&mut kernel, &to);
    kernel
        .submit_intent(tick, &jump(&to, "jump-g"))
        .expect("an accepted jump");
    let (_, emerges) = jump_window(&kernel, ms(tick)).expect("a jump under way");
    let emerged = u64::try_from(emerges).unwrap().div_ceil(60_000);
    kernel.advance_to(emerged).expect("advanced");
    assert_eq!(written(&kernel, "vessel.jump.emerged"), 1);
    assert_eq!(written(&kernel, "vessel.docking.completed"), 0);
    let emergence = kernel
        .fact_log()
        .iter()
        .find(|f| f.payload().fact_type() == "vessel.jump.emerged")
        .expect("the emergence");
    let start = match emergence.payload() {
        FactPayload::Declared(declared) => {
            *declared.fields.get("event_ms").expect("exact emergence")
        }
        _ => unreachable!("emergence is a declared fact"),
    };
    let vessel = EntityId(VESSEL);
    let at = |kernel: &Kernel, time| kernel.vessel_position(vessel, time).expect("seen");
    let glide = [at(&kernel, start), at(&kernel, start + 900_000)];
    let flight = flight_view(&kernel, start + 900_000).expect("the glide as a flight");
    // As any other trip: from as still as the station to as still as it, in half an hour, then
    // the slow last way to the berth.
    let docked = start + 1_800_000 + 2_142_857;
    assert!((docked - 60_000..=docked).contains(&flight.end_ms));
    assert_eq!(flight_view(&kernel, docked), None);
    let station = at(&kernel, docked);
    kernel
        .advance_to(u64::try_from((flight.end_ms - 1).div_euclid(60_000)).unwrap())
        .expect("advanced before the physical deadline");
    assert_eq!(written(&kernel, "vessel.docking.completed"), 0);
    assert!(
        !kernel
            .advance_interactive_to(flight.end_ms - 1)
            .expect("not yet due")
    );
    assert!(
        kernel
            .advance_interactive_to(flight.end_ms)
            .expect("exact docking")
    );
    assert_eq!(written(&kernel, "vessel.docking.completed"), 1);
    assert_eq!(kernel.moored_at(vessel), Some(id(P1)));
    assert!(metres_between(at(&kernel, flight.end_ms), station) < 1_000_000);
    // At the limit of the control zone, 200 000 km, or halfway when the places are closer.
    let apart = kernel
        .distance_between(id(B1), id(P1), start)
        .expect("one body");
    let expected = (apart / 2).min(200_000_000);
    let then = kernel.place_position(id(P1), start).expect("the station");
    let reach = metres_between(glide[0], then);
    assert!(
        (reach - expected).abs() < 1_000_000,
        "{reach} for {expected}"
    );
    // Half the time gone, it is more than half way: it slows down gently at the end.
    let then = kernel
        .place_position(id(P1), start + 900_000)
        .expect("the station");
    let left = metres_between(glide[1], then);
    assert!((reach / 5..reach / 2).contains(&left), "{left} of {reach}");
}

#[test]
fn p0_the_minute_in_progress_processed_early_records_no_arrival_to_come() {
    let mut kernel = world();
    let to = elsewhere(&kernel);
    kernel
        .submit_intent(1, &order(&to, LIMIT / 2, "p0-early-tick"))
        .expect("departure accepted");
    let end = flight_view(&kernel, ms(1)).expect("flight").end_ms;
    let closing = u64::try_from((end + 59_999) / 60_000).unwrap();
    kernel.advance_to(closing - 1).unwrap();
    assert!(!kernel.advance_interactive_to(end - 1).unwrap());
    // A command of that minute, dated from the tick that closes it.
    let _ = kernel.submit_intent(closing, &order(&to, LIMIT / 2, "p0-early-command"));
    assert_eq!(written(&kernel, "vessel.flight.arrived"), 0);
    assert!(kernel.advance_interactive_to(end).unwrap());
    assert_eq!(written(&kernel, "vessel.flight.arrived"), 1);
    assert_eq!(
        kernel.fact_log().iter().last().expect("arrival").tick(),
        closing,
        "the fact takes the tick that reaches the instant"
    );
}

#[test]
fn p0_flight_completion_is_recorded_once_at_its_physical_deadline() {
    let mut kernel = world();
    let snapshot = kernel.snapshot(0).expect("zero-state snapshot");
    let to = elsewhere(&kernel);
    kernel
        .submit_intent(1, &order(&to, LIMIT / 2, "p0-precise-flight"))
        .expect("departure accepted");
    let end = flight_view(&kernel, ms(1)).expect("flight").end_ms;
    assert_ne!(
        end.rem_euclid(60_000),
        0,
        "scenario needs a sub-tick arrival"
    );
    kernel
        .advance_to(u64::try_from(end.div_euclid(60_000)).unwrap())
        .unwrap();
    assert!(!kernel.advance_interactive_to(end - 1).unwrap());
    assert_eq!(written(&kernel, "vessel.flight.arrived"), 0);
    assert!(kernel.advance_interactive_to(end).unwrap());
    assert_eq!(written(&kernel, "vessel.flight.arrived"), 1);
    assert_eq!(written(&kernel, "vessel.docking.completed"), 1);
    assert!(!kernel.advance_interactive_to(end).unwrap());
    kernel
        .advance_to(u64::try_from((end + 59_999) / 60_000).unwrap())
        .unwrap();
    assert_eq!(written(&kernel, "vessel.docking.completed"), 1);
    kernel.fact_log().verify().expect("ordered FactLog");
    let log = kernel.fact_log().clone();
    let count = log.len();
    let head = log.head();
    let mut resumed = Kernel::restore(&snapshot, log, head).expect("replayed exact arrival");
    assert!(
        !resumed
            .advance_interactive_to(end)
            .expect("resume is idempotent")
    );
    assert_eq!(
        resumed.fact_log().len(),
        count,
        "no arrival or docking is duplicated"
    );
}

#[test]
fn p0_jump_emergence_starts_its_approach_between_business_ticks() {
    let mut kernel = world();
    let to = elsewhere(&kernel);
    let tick = cleared(&mut kernel, &to);
    kernel
        .submit_intent(tick, &jump(&to, "p0-precise-jump"))
        .expect("jump accepted");
    let (_, emerges_ms) = jump_window(&kernel, ms(tick)).expect("jump underway");
    assert_ne!(emerges_ms.rem_euclid(60_000), 0);
    kernel
        .advance_to(u64::try_from(emerges_ms.div_euclid(60_000)).unwrap())
        .unwrap();
    assert_eq!(written(&kernel, "vessel.jump.emerged"), 0);
    assert!(!kernel.advance_interactive_to(emerges_ms - 1).unwrap());
    assert!(kernel.advance_interactive_to(emerges_ms).unwrap());
    assert_eq!(written(&kernel, "vessel.jump.emerged"), 1);
    assert!(flight_view(&kernel, emerges_ms).is_some());
    assert!(!kernel.advance_interactive_to(emerges_ms).unwrap());
    kernel.fact_log().verify().expect("ordered FactLog");
}

/// SE-10 (`specs/noyau/saut-et-emergence.md`, rule 4): at overdrive 2 the jump lasts no longer
/// and spends twice the reserve; an overdrive outside the levels is refused, writing
/// nothing.
#[test]
fn se_t07_the_overdrive_trades_reserve_for_time() {
    let run = |overdrive_pct: i64| {
        let mut kernel = world();
        let to = elsewhere(&kernel);
        let tick = cleared(&mut kernel, &to);
        let (full, _) = reserve(&kernel, ms(tick));
        kernel
            .submit_intent(tick, &overdriven(&to, "jump-o", overdrive_pct))
            .expect("an accepted jump");
        let (started, emerges) = jump_window(&kernel, ms(tick)).expect("a jump under way");
        let (left, _) = reserve(&kernel, ms(tick));
        (emerges - started, full - left)
    };
    let (slow, spent) = run(100);
    let (fast, spent_twice) = run(200);
    // The durations themselves are checked in flight.rs: in this world a jump lasts one tick.
    assert!(fast <= slow);
    assert!(
        (spent_twice - 2 * spent).abs() <= 2,
        "{spent_twice} against {spent}"
    );
    let mut kernel = world();
    let to = elsewhere(&kernel);
    let tick = cleared(&mut kernel, &to);
    let len = kernel.fact_log().len();
    assert_eq!(
        kernel
            .submit_intent(tick, &overdriven(&to, "jump-x", 120))
            .map(drop),
        Err(IntentRejection::Departure(DepartureRefusal::Refused))
    );
    assert_eq!(kernel.fact_log().len(), len);
}

/// The Logbook of the vessel and the robot serving it (`specs/noyau/logbook-du-trajet.md`).
const LOGBOOK: EntityId = EntityId(9_001);
const ROBOT: EntityId = EntityId(9_002);

/// The world with a Logbook held by the crew member and a robot of the test model aboard.
fn world_with_robot() -> Kernel {
    let mut kernel = world();
    kernel
        .record_world_fact(
            1,
            FactPayload::LogbookCreationCompleted {
                logbook: LOGBOOK,
                rights_holder: CREW,
                original_vessel: EntityId(VESSEL),
                reason: common::reason(),
            },
        )
        .expect("the Logbook is created");
    kernel
        .record_world_fact(
            1,
            FactPayload::RobotCreationCompleted {
                robot: ROBOT,
                logbook: LOGBOOK,
                place: EntityId(100 * VESSEL + 99),
                interface_port: EntityId(9_003),
                interface_type: common::interface_type(),
                model_version: common::model_version().0,
                reason: common::reason(),
            },
        )
        .expect("the robot is created");
    kernel
}

/// The robot entries of the Logbook, as (message, causing fact type).
fn trip_entries(kernel: &Kernel) -> Vec<(String, String)> {
    kernel
        .logbook_entries(LOGBOOK)
        .filter_map(|entry| {
            let FactPayload::LogbookEntryRecorded {
                author,
                content: kernel::EntryContent::Robot { message_id, .. },
                ..
            } = entry.payload()
            else {
                return None;
            };
            assert_eq!(*author, ROBOT);
            let cause = entry.causation().expect("a robot entry has a cause");
            let caused = kernel
                .fact_log()
                .iter()
                .find(|f| f.id() == cause)
                .expect("the cause is in the FactLog");
            Some((message_id.clone(), caused.fact_type().to_string()))
        })
        .filter(|(message, _)| message.starts_with("trajet."))
        .collect()
}

fn entry(message: &str, cause: &str) -> (String, String) {
    (message.to_string(), cause.to_string())
}

/// LT-A1 (LT-1): a departure by intention gives one `trajet.depart` entry of the robot, caused by
/// the programmed destination.
#[test]
fn lt_a1_a_departure_order_is_logged_by_the_robot() {
    let mut kernel = world_with_robot();
    let to = elsewhere(&kernel);
    let fact = kernel
        .submit_intent(1, &order(&to, LIMIT / 2, "order-1"))
        .expect("an accepted order")
        .clone();
    let entries: Vec<_> = kernel.logbook_entries(LOGBOOK).collect();
    let depart = entries
        .iter()
        .find(|e| {
            matches!(e.payload(), FactPayload::LogbookEntryRecorded {
                content: kernel::EntryContent::Robot { message_id, .. }, ..
            } if message_id == "trajet.depart")
        })
        .expect("a trajet.depart entry");
    assert_eq!(depart.causation(), Some(fact.id()));
    assert_eq!(
        trip_entries(&kernel),
        vec![entry("trajet.depart", "vessel.destination.programmed")]
    );
}

/// LT-A2 (LT-2, LT-3): a clearance, its jump and the emergence each give their entry, in that
/// order; the berthing that ends a flight gives `trajet.arrivee`. After an emergence the vessel
/// holds until a dock or the approach of CONTACT berths it, so the arrival is checked on an
/// ordinary flight.
#[test]
fn lt_a2_jump_emergence_and_arrival_are_logged_in_order() {
    let mut kernel = world_with_robot();
    let to = elsewhere(&kernel);
    kernel
        .submit_intent(1, &clearance(&to, "clear-1"))
        .expect("an accepted clearance");
    kernel.advance_to(1_000).expect("advanced");
    kernel
        .submit_intent(1_000, &jump(&to, "jump-1"))
        .expect("an accepted jump");
    kernel.advance_to(5_000_000).expect("advanced");
    assert_eq!(
        trip_entries(&kernel),
        vec![
            entry("trajet.depart", "vessel.clearance.programmed"),
            entry("trajet.saut", "vessel.jump.started"),
            entry("trajet.emergence", "vessel.jump.emerged"),
            entry("trajet.arrivee", "vessel.docking.completed"),
        ]
    );

    let mut kernel = world_with_robot();
    kernel
        .submit_intent(1, &order(&to, LIMIT / 2, "order-1"))
        .expect("an accepted order");
    kernel.advance_to(50_000_000).expect("advanced");
    assert_eq!(written(&kernel, "vessel.docking.completed"), 1);
    assert_eq!(
        trip_entries(&kernel),
        vec![
            entry("trajet.depart", "vessel.destination.programmed"),
            entry("trajet.arrivee", "vessel.docking.completed"),
        ]
    );
}

/// LT-A3 (LT-4): a fact outside the protocol gives no entry.
#[test]
fn lt_a3_a_fact_outside_the_protocol_gives_no_entry() {
    let mut kernel = world_with_robot();
    let before = kernel.logbook_entries(LOGBOOK).count();
    for fact in [
        FactPayload::CharacterCreationCompleted {
            character: EntityId(7_002),
            name: "second".to_string(),
            place: EntityId(100 * VESSEL + 99),
            reason: common::reason(),
        },
        FactPayload::VesselCrewMemberAssigned {
            vessel: EntityId(VESSEL),
            character: EntityId(7_002),
            role: None,
            reason: common::reason(),
        },
    ] {
        kernel.record_world_fact(2, fact).expect("an accepted fact");
    }
    assert_eq!(kernel.logbook_entries(LOGBOOK).count(), before);
    assert!(trip_entries(&kernel).is_empty());
}

/// LT-A4: two identical worlds given the same orders hold the same entries, with the same ids.
#[test]
fn lt_a4_the_trip_entries_are_reproducible() {
    let run = || {
        let mut kernel = world_with_robot();
        let to = elsewhere(&kernel);
        kernel
            .submit_intent(1, &order(&to, LIMIT / 2, "order-1"))
            .expect("an accepted order");
        kernel.advance_to(50_000_000).expect("advanced");
        kernel
            .logbook_entries(LOGBOOK)
            .map(|e| (e.id().to_string(), e.tick(), e.payload().clone()))
            .collect::<Vec<_>>()
    };
    let first = run();
    assert!(!first.is_empty());
    assert_eq!(first, run());
}

fn nav_reset(id: &str) -> Intent {
    Intent {
        intent_id: id.to_string(),
        character: CREW,
        session_character: CREW,
        body: IntentBody::NavReset,
    }
}

/// RESET NAV: with no flight it is refused and writes nothing; in flight it cuts the thrust,
/// authored by the character, and the vessel drifts; a new order then resumes the flight from
/// the drift (specs/noyau/reprise-et-remorquage.md, 3.3).
#[test]
fn od_t05_the_nav_reset_cuts_the_flight_and_a_new_order_resumes() {
    let mut kernel = world();
    let len = kernel.fact_log().len();
    assert_eq!(
        kernel.submit_intent(1, &nav_reset("reset-0")).map(drop),
        Err(IntentRejection::Departure(DepartureRefusal::NotInFlight))
    );
    assert_eq!(kernel.fact_log().len(), len);
    let to = elsewhere(&kernel);
    kernel
        .submit_intent(1, &order(&to, LIMIT / 2, "order-1"))
        .expect("an accepted order");
    let fact = kernel
        .submit_intent(2, &nav_reset("reset-1"))
        .expect("an accepted reset")
        .clone();
    assert_eq!(fact.payload().fact_type(), "vessel.engine.cut");
    assert_eq!(fact.executor(), Some(CREW));
    assert_eq!(fact.produced_by(), Some("reset-1"));
    assert_eq!(
        kernel.vessel_state(EntityId(VESSEL)),
        Ok(VesselState::Adrift)
    );
    // Regression: the pilot was told of a vessel at rest once its engines were cut.
    let seen = |time_ms| match kernel.pilot_view(CREW, time_ms) {
        PilotView::On(image) => *image,
        other => panic!("no pilot view: {other:?}"),
    };
    let (cut, later) = (seen(ms(2)), seen(ms(2) + 10_000));
    assert_ne!(cut.velocity_mm_s, (0, 0), "the vessel stopped at once");
    assert_eq!(cut.velocity_mm_s, later.velocity_mm_s);
    let moved = later.position.x_m - cut.position.x_m;
    assert!(
        (moved - cut.velocity_mm_s.0 / 100).abs() <= 1,
        "moved {moved} m"
    );
    let berth = dock_name(&kernel, B1).expect("the former berth");
    let fact = kernel
        .submit_intent(3, &order(&berth, LIMIT / 2, "order-2"))
        .expect("an order from the drift")
        .clone();
    assert_eq!(fact.payload().fact_type(), "vessel.resumption.programmed");
    assert!(matches!(
        kernel.vessel_state(EntityId(VESSEL)),
        Ok(VesselState::InFlight { .. })
    ));
}

fn orbit_view(kernel: &Kernel, time_ms: i64) -> Option<PilotOrbit> {
    match kernel.pilot_view(CREW, time_ms) {
        PilotView::On(image) => image.vessel.expect("a vessel").orbit,
        _ => panic!("no pilot view"),
    }
}

/// Where the vessel is from the centre of the giant.
fn from_giant(kernel: &Kernel, vessel: u64, time_ms: i64) -> (i64, i64) {
    let at = kernel
        .vessel_position(EntityId(vessel), time_ms)
        .expect("a position");
    let centre = kernel.place_position(id(GIANT), time_ms).expect("attached");
    (at.x_m - centre.x_m, at.y_m - centre.y_m)
}

/// Clears the berth, jumps to the orbit and advances until the emergence; gives its tick.
fn emerged_at_giant(kernel: &mut Kernel, altitude_m: i64, retrograde: bool) -> u64 {
    let mut tick = cleared(kernel, GIANT_BODY);
    kernel
        .submit_intent(tick, &orbit_jump(altitude_m, retrograde, "to-orbit"))
        .expect("an accepted jump");
    while written(kernel, "vessel.jump.emerged") == 0 {
        tick += 1;
        kernel.advance_to(tick).expect("advanced");
    }
    tick
}

/// MO-T04 (`specs/noyau/mise-en-orbite.md`): out of the jump the vessel glides to the circle it
/// asked for, enters it without a leap, then travels it for good in the sense it asked for.
#[test]
fn mo_t04_a_jump_to_a_body_without_station_ends_in_the_orbit_asked_for() {
    for retrograde in [false, true] {
        let mut kernel = world();
        let tick = emerged_at_giant(&mut kernel, 1_000_000, retrograde);
        let vessel = EntityId(VESSEL);
        let orbiting = VesselState::Orbiting { place: id(GIANT) };
        assert_eq!(kernel.vessel_state(vessel), Ok(orbiting));
        assert_eq!(bound_for(&kernel, tick), None, "still bound for its orbit");
        let orbit = orbit_view(&kernel, ms(tick)).expect("an orbit");
        assert_eq!(orbit.body, GIANT_BODY);
        assert_eq!(orbit.altitude_m, 1_000_000);
        assert!(ms(tick) < orbit.start_ms, "a glide first");
        let flight = flight_view(&kernel, ms(tick)).expect("the insertion");
        assert_eq!(flight.to, GIANT_BODY);
        assert_eq!(flight.arrival_ms, orbit.start_ms);
        kernel.check_live_state().expect("same state in the glide");

        let radius = GIANT_RADIUS_M + 1_000_000;
        let distance = |(x, y): (i64, i64)| (x.pow(2) + y.pow(2)).isqrt();
        assert!(distance(from_giant(&kernel, VESSEL, ms(tick))) > radius);
        // No leap at the entry: a kilometre a second at most.
        let (before, entry) = (
            from_giant(&kernel, VESSEL, orbit.start_ms - 1),
            from_giant(&kernel, VESSEL, orbit.start_ms),
        );
        assert_eq!(entry, (orbit.x_m, orbit.y_m));
        let leap = distance((entry.0 - before.0, entry.1 - before.1));
        assert!(leap < 100, "a leap of {leap} m");

        kernel.advance_to(tick + 10_000).expect("advanced");
        assert_eq!(written(&kernel, "vessel.docking.completed"), 0);
        assert_eq!(kernel.vessel_state(vessel), Ok(orbiting));
        assert_eq!(flight_view(&kernel, ms(tick + 10_000)), None);
        // A quarter of a turn after the entry, the vessel is across its first radius, on the
        // side of its sense.
        let turn = 360_000_000_000 * 86_400 / orbit.mean_motion_ndeg_per_day.abs() * 1_000;
        let quarter = from_giant(&kernel, VESSEL, orbit.start_ms + turn / 4);
        assert!((distance(quarter) - radius).abs() < 5);
        let sense = if retrograde { -1 } else { 1 };
        assert!((quarter.0 + sense * entry.1).abs() < 2_000);
        assert!((quarter.1 - sense * entry.0).abs() < 2_000);
        // A thousand metres a second: 2 pi times 2 000 km.
        assert!((turn / 1_000 - 12_566).abs() < 5, "{turn} ms");
        kernel.rebuild_live_state();
        assert_eq!(
            from_giant(&kernel, VESSEL, orbit.start_ms + turn / 4),
            quarter
        );
    }
}

/// MO-T05: the giant is offered with its altitudes, and only as a jump; a jump there asks for
/// an orbit within them, and a jump to a station for none.
#[test]
fn mo_t05_an_orbit_is_asked_where_there_is_one() {
    let mut kernel = world();
    let limits = [500_000, 1_500_000, GIANT_GM];
    assert_eq!(
        kernel.orbits(),
        [(id(GIANT), GIANT_BODY.to_string(), limits)]
    );
    assert!(
        kernel
            .stations()
            .iter()
            .all(|(place, _)| *place != id(GIANT))
    );
    let to = elsewhere(&kernel);
    assert_eq!(
        kernel
            .submit_intent(1, &order(GIANT_BODY, LIMIT, "fly"))
            .map(drop),
        Err(IntentRejection::Departure(
            DepartureRefusal::UnknownDestination
        ))
    );
    let tick = cleared(&mut kernel, GIANT_BODY);
    let mut to_station = orbit_jump(1_000_000, false, "station");
    if let IntentBody::JumpOrder { destination, .. } = &mut to_station.body {
        *destination = to;
    }
    for refused in [
        jump(GIANT_BODY, "none"),
        orbit_jump(limits[0] - 1, false, "low"),
        orbit_jump(limits[1] + 1, false, "high"),
        to_station,
    ] {
        assert_eq!(
            kernel.submit_intent(tick, &refused).map(drop),
            Err(IntentRejection::Departure(DepartureRefusal::BadOrbit)),
            "{}",
            refused.intent_id
        );
    }
    assert_eq!(written(&kernel, "vessel.jump.started"), 0);
}

/// MO-T06: a vessel leaves its orbit, or the way to it, by a jump at once, or on its engines.
#[test]
fn mo_t06_a_vessel_leaves_its_orbit() {
    for waited in [1, 500] {
        let mut kernel = world();
        let to = elsewhere(&kernel);
        let tick = emerged_at_giant(&mut kernel, 500_000, false) + waited;
        kernel.advance_to(tick).expect("advanced");
        let mut flown = kernel.clone();
        kernel
            .submit_intent(tick, &jump(&to, "away"))
            .expect("an accepted jump");
        assert_eq!(written(&kernel, "vessel.jump.started"), 2);
        kernel.check_live_state().expect("same state while jumping");

        let before = from_giant(&flown, VESSEL, ms(tick));
        flown
            .submit_intent(tick, &order(&to, LIMIT, "home"))
            .expect("an accepted departure");
        assert_eq!(written(&flown, "vessel.resumption.programmed"), 1);
        let after = from_giant(&flown, VESSEL, ms(tick));
        assert!((after.0 - before.0).abs() < 3 && (after.1 - before.1).abs() < 3);
        flown.check_live_state().expect("same state in flight");
        assert_eq!(orbit_view(&flown, ms(tick)), None);
    }
}

/// MO-T07: a vessel that joins one in orbit goes around with it.
#[test]
fn mo_t07_a_vessel_joins_another_in_orbit() {
    const JOINER: u64 = 31;
    let mut kernel = world();
    let mut joiner = class_facts(JOINER, &[DRIVE, HOLD], None);
    for fact in registration(JOINER, B1, &[DRIVE, HOLD]) {
        joiner.push(match fact {
            FactPayload::VesselRegistrationCompleted { .. } => with_dock(fact, 2),
            other => other,
        });
    }
    accept(&mut kernel, joiner);
    fill(&mut kernel, 0, JOINER, TANK).expect("filled");
    let tick = emerged_at_giant(&mut kernel, 1_000_000, true) + 100;
    kernel.advance_to(tick).expect("advanced");
    let fields = [
        ("vessel_id", i64::try_from(JOINER).unwrap()),
        ("target", i64::try_from(VESSEL).unwrap()),
        ("acceleration", LIMIT),
        ("pursuit", 1),
    ];
    send(&mut kernel, tick, "vessel.rendezvous.programmed", &fields).expect("programmed");
    let mut at = tick;
    while written(&kernel, "vessel.rendezvous.completed") == 0 {
        at += 10;
        assert!(at < tick + 20_000, "never joined");
        kernel.advance_to(at).expect("advanced");
    }
    assert_eq!(
        kernel.vessel_state(EntityId(JOINER)),
        Ok(VesselState::Orbiting { place: id(GIANT) })
    );
    for time_ms in [ms(at), ms(at + 1_000)] {
        assert_eq!(
            from_giant(&kernel, JOINER, time_ms),
            from_giant(&kernel, VESSEL, time_ms)
        );
    }
    kernel.check_live_state().expect("same state together");
}

/// A station on a body right across the central body from B1, turning with it: always hidden.
const HIDDEN: i64 = 5_030;
const HIDDEN_BODY: &str = "test_hidden";

/// The world with the hidden station; gives its name.
fn hidden_world() -> (Kernel, String) {
    let mut kernel = world();
    let mut station = place(HIDDEN);
    if let FactPayload::PlaceCreationCompleted { docks, .. } = &mut station {
        *docks = Some(DOCKS);
    }
    accept(
        &mut kernel,
        vec![
            body(
                HIDDEN_BODY,
                Some((23_458_413, 285_137_431_840, 17_050_705_314)),
            ),
            station,
            FactPayload::PlaceBodyDeclared {
                place: id(HIDDEN),
                body: HIDDEN_BODY.to_string(),
                anchor: None,
                distance_m: None,
                angle_ndeg: None,
            },
        ],
    );
    let name = dock_name(&kernel, HIDDEN).expect("the hidden station");
    (kernel, name)
}

fn bound_for(kernel: &Kernel, tick: u64) -> Option<PilotDestination> {
    match kernel.pilot_view(CREW, ms(tick)) {
        PilotView::On(image) => image.vessel.expect("the vessel").destination,
        PilotView::Unavailable => panic!("the pilot view is on"),
    }
}

/// SE-T18 (rule 1): the jump opens during the departure itself, ten kilometres from the station
/// left, without waiting for its end; the pilot view gives the destination and its distance.
#[test]
fn se_t18_the_jump_opens_during_the_departure() {
    let mut kernel = world();
    let to = elsewhere(&kernel);
    assert_eq!(bound_for(&kernel, 0), None, "a destination at the berth");
    kernel
        .submit_intent(1, &clearance_to(&to, "clear", 10 * CLEARANCE_M))
        .expect("an accepted clearance");
    let mut tick = 2;
    kernel.advance_to(tick).expect("advanced");
    assert_eq!(jump_hold(&kernel, tick), Some("departure.too_close"));
    while jump_hold(&kernel, tick).is_some() {
        tick += 1;
        assert!(tick < 1_000, "the jump never opens");
        kernel.advance_to(tick).expect("advanced");
    }
    assert_eq!(written(&kernel, "vessel.clearance.completed"), 0);
    let bound = bound_for(&kernel, tick).expect("a destination");
    assert_eq!((bound.name.as_str(), bound.obstacle), (to.as_str(), None));
    assert!(bound.length_m > 1_000_000, "{} m", bound.length_m);
    kernel
        .submit_intent(tick, &jump(&to, "jump"))
        .expect("a jump during the departure");
    assert_eq!(written(&kernel, "vessel.jump.started"), 1);
    kernel.check_live_state().expect("same state");
}

/// SE-T19 (rule 1): a flight of the engines within the system opens the jump just the same.
#[test]
fn se_t19_a_flight_of_the_engines_opens_the_jump() {
    let mut kernel = world();
    let to = elsewhere(&kernel);
    let tick = launched_at(&mut kernel, &to, 5_000_000);
    assert_eq!(bound_for(&kernel, tick).expect("a destination").name, to);
    assert_eq!(jump_hold(&kernel, tick), None);
}

/// SE-T20 (rule 1): a body across the line holds the jump back and is named; the departure then
/// goes aside of it, and the line is free at its end.
#[test]
fn se_t20_a_body_across_the_line_holds_the_jump_back() {
    let (mut kernel, to) = hidden_world();
    kernel
        .submit_intent(1, &clearance(&to, "clear"))
        .expect("an accepted clearance");
    let mut tick = 2;
    kernel.advance_to(tick).expect("advanced");
    while jump_hold(&kernel, tick) == Some("departure.too_close") {
        tick += 1;
        kernel.advance_to(tick).expect("advanced");
    }
    assert_eq!(jump_hold(&kernel, tick), Some("departure.obstructed"));
    let bound = bound_for(&kernel, tick).expect("a destination");
    assert_eq!(bound.obstacle.as_deref(), Some("mars"));
    let len = kernel.fact_log().len();
    assert_eq!(
        kernel.submit_intent(tick, &jump(&to, "early")).map(drop),
        Err(IntentRejection::Departure(DepartureRefusal::Obstructed))
    );
    assert_eq!(kernel.fact_log().len(), len);
    let tick = cleared(&mut kernel, &to);
    assert_eq!(jump_hold(&kernel, tick), None);
    assert_eq!(
        bound_for(&kernel, tick).expect("a destination").obstacle,
        None
    );
    kernel
        .submit_intent(tick, &jump(&to, "jump"))
        .expect("a jump once the line is free");
    kernel.check_live_state().expect("same state");
}

/// SE-T22 (rule 1), regression: once its departure is over, a vessel drifts with its destination.
/// RESET NAV forgets it there too, and moves nothing; with no destination left it is refused.
#[test]
fn se_t22_a_reset_at_large_forgets_the_destination_and_moves_nothing() {
    let (mut kernel, mut control) = (world(), world());
    let to = elsewhere(&kernel);
    let tick = cleared(&mut kernel, &to);
    assert_eq!(cleared(&mut control, &to), tick);
    assert_eq!(bound_for(&kernel, tick).expect("a destination").name, to);
    let seen = |kernel: &Kernel, time_ms: i64| match kernel.pilot_view(CREW, time_ms) {
        PilotView::On(image) => (
            image.position,
            image.velocity_mm_s,
            image.vessel.expect("a vessel").fuel,
        ),
        PilotView::Unavailable => panic!("no view"),
    };
    kernel
        .submit_intent(tick, &reset("reset"))
        .expect("an accepted reset");
    assert_eq!(bound_for(&kernel, tick), None);
    for later in [ms(tick), ms(tick + 500)] {
        assert_eq!(seen(&kernel, later), seen(&control, later));
    }
    assert_eq!(
        kernel.submit_intent(tick, &reset("twice")).map(drop),
        Err(IntentRejection::Departure(DepartureRefusal::NotInFlight))
    );
    kernel.check_live_state().expect("same state");
    kernel.rebuild_live_state();
    assert_eq!(bound_for(&kernel, tick), None);
    kernel
        .submit_intent(tick, &clearance(&to, "again"))
        .expect("another departure order");
}

/// SE-T21 (rule 1 bis): one order leaves for any destination. In the open with a free line it
/// only sets the course; hidden, it goes aside; a navigation reset forgets the destination.
#[test]
fn se_t21_one_order_from_the_open() {
    let (mut kernel, hidden) = hidden_world();
    let to = elsewhere(&kernel);
    let tick = cleared(&mut kernel, &to);
    kernel
        .submit_intent(tick, &clearance(&to, "course"))
        .expect("an accepted course");
    assert_eq!(flight_view(&kernel, ms(tick)), None, "a needless move");
    assert_eq!(bound_for(&kernel, tick).expect("a destination").name, to);
    kernel
        .submit_intent(tick, &clearance(&hidden, "aside"))
        .expect("an accepted departure");
    assert!(flight_view(&kernel, ms(tick)).is_some_and(|flight| flight.clearance));
    assert_eq!(
        bound_for(&kernel, tick).expect("a destination").name,
        hidden
    );
    kernel
        .submit_intent(tick + 1, &reset("reset"))
        .expect("an accepted reset");
    assert_eq!(bound_for(&kernel, tick + 1), None);
    kernel
        .submit_intent(tick + 1, &clearance(&hidden, "again"))
        .expect("an accepted departure");
    let mut later = tick + 1;
    while flight_view(&kernel, ms(later)).is_some() {
        later += 10;
        assert!(later < tick + 10_000, "the departure never ends");
        kernel.advance_to(later).expect("advanced");
    }
    assert_eq!(jump_hold(&kernel, later), None);
    kernel.check_live_state().expect("same state");
    let before = bound_for(&kernel, later);
    kernel.rebuild_live_state();
    assert_eq!(bound_for(&kernel, later), before);
}
