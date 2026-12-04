//! The departure order given from the pilot console (`specs/noyau/ordre-de-depart.md`): OD-T01
//! to OD-T04, on the world of the flight tests whose stations have docks. No genre, station nor
//! class is named: they come from the helpers of the flight tests and the test plan.

mod common;
mod flight_support;
mod market_support;

use flight_support::*;
use kernel::{
    DepartureRefusal, EntityId, FactPayload, Intent, IntentBody, IntentRejection, IntentStatus,
    Kernel, PilotView,
};

const VESSEL: u64 = 11;
const CREW: EntityId = EntityId(7_001);
const DOCKS: u32 = 2;
/// A station with docks on a central body of its own.
const FAR: i64 = 5_010;
const FAR_BODY: &str = "test_far_centre";

/// The stations of the flight tests, each with docks; the vessel moored at B1 on dock 1, its crew
/// member in a room of `starting` genre, the pilot view seen from rooms of the first genre.
fn world_starting_in(starting: usize) -> Kernel {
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
            FactPayload::VesselRegistrationCompleted { .. } => with_dock(fact),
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
                walking_speed: 1_000,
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
    fill(&mut kernel, 0, VESSEL, TANK).expect("filled");
    kernel
}

fn with_dock(fact: FactPayload) -> FactPayload {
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
            dock: Some(1),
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
    assert!(
        vessel
            .max_acceleration
            .is_some_and(|max| max > 0 && max <= LIMIT)
    );
}
