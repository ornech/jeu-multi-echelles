//! The departure order given from the pilot console (`specs/noyau/ordre-de-depart.md`): OD-T01
//! to OD-T04, on the world of the flight tests whose stations have docks. No genre, station nor
//! class is named: they come from the helpers of the flight tests and the test plan.

mod common;
mod flight_support;
mod market_support;

use flight_support::*;
use kernel::{
    DepartureRefusal, EntityId, FactPayload, Intent, IntentBody, IntentRejection, IntentStatus,
    Kernel, OrbitalPoint, PilotFlight, PilotJump, PilotView, VesselState,
};

const VESSEL: u64 = 11;
const CREW: EntityId = EntityId(7_001);
const DOCKS: u32 = 2;
/// The least clearance distance of `specs/noyau/saut-et-emergence.md`, in metres.
const CLEARANCE_M: i64 = 100_000;
/// A station with docks on a central body of its own.
const FAR: i64 = 5_010;
const FAR_BODY: &str = "test_far_centre";

/// The stations of the flight tests, each with docks; the vessel moored at B1 on dock 1, its crew
/// member in a room of `starting` genre, the pilot view seen from rooms of the first genre.
fn world_starting_in(starting: usize) -> Kernel {
    world_filled(starting, TANK)
}

fn world_with_fuel(tank: i64) -> Kernel {
    world_filled(0, tank)
}

fn world_filled(starting: usize, tank: i64) -> Kernel {
    let mut kernel = Kernel::new("r1");
    common::record_catalog(&mut kernel, 0);
    let mut facts = catalogue_facts(SETUP);
    facts.push(body(FAR_BODY, None));
    let mut objects = objects();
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
        },
    }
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
    let ticks = u64::try_from(speed_mm_s * 1_000 / LIMIT / 60_000).unwrap() + 2;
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
        let end = u64::try_from(flight.arrival_ms / 60_000).unwrap() + 1;
        kernel.advance_to(end).expect("advanced");
        assert_eq!(written(&kernel, "vessel.jump.started"), 1);
        assert_eq!(written(&kernel, "vessel.clearance.completed"), 0);
        assert!(fuel(&kernel, end) < before, "braking burns fuel");
        let (started, emerges) = jump_window(&kernel, ms(end)).expect("a jump under way");
        assert_eq!(started, ms(end));
        assert!(emerges > started);
        let (left, _) = reserve(&kernel, ms(end));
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
/// control zone (halfway, from a closer place), glides to the station in a straight line at a constant speed for 30 min (75 s of real time),
/// the pilot view showing that glide as a flight without thrust, and docks at the tick it ends.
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
    let emerged = kernel
        .fact_log()
        .iter()
        .find(|f| f.payload().fact_type() == "vessel.jump.emerged")
        .expect("the emergence")
        .tick();
    let start = ms(emerged);
    let vessel = EntityId(VESSEL);
    let at = |kernel: &Kernel, time| kernel.vessel_position(vessel, time).expect("seen");
    let glide = [at(&kernel, start), at(&kernel, start + 900_000)];
    let flight = flight_view(&kernel, start + 900_000).expect("the glide as a flight");
    assert_eq!(flight.end_ms, start + 1_800_000);
    assert_eq!(flight.departure_velocity_um_s, flight.arrival_velocity_um_s);
    assert_eq!(flight_view(&kernel, start + 1_800_000), None);
    let station = at(&kernel, start + 1_800_000);
    kernel.advance_to(emerged + 29).expect("advanced");
    assert_eq!(written(&kernel, "vessel.docking.completed"), 0);
    kernel.advance_to(emerged + 30).expect("advanced");
    assert_eq!(written(&kernel, "vessel.docking.completed"), 1);
    assert_eq!(kernel.moored_at(vessel), Some(id(P1)));
    assert!(metres_between(at(&kernel, ms(emerged + 30)), station) < 1_000_000);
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
    let halfway = OrbitalPoint {
        x_m: (glide[0].x_m + station.x_m) / 2,
        y_m: (glide[0].y_m + station.y_m) / 2,
    };
    assert!(metres_between(glide[1], halfway) < 1_000);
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
