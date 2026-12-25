//! Two players of the starting world meet in a port and share a vessel
//! (`docs/decisions/2026-12-24-equipage-de-joueurs.md`): what each one is told of the other, and
//! the signals their clients exchange.

mod common;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use common::{ACCOUNT, Client, CountingEntropy, ManualClock, enrolments_of, open, send};
use kernel::{EntityId, Intent, IntentBody as KernelIntent};
use protocol::message::{
    IntentBody, Outcome, Players, ServerMessage, SignalBody, SignalKind, Signed, SubmitBody,
};
use serde_json::{Value, json};
use server::connection::Server;
use server::starting;
use starting_world::Sources;

const GUEST: &str = "compte-b";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The starting files with a second account, and enough money to buy any vessel.
fn sources() -> Sources {
    let mut files = Sources::read(
        &root().join("data/monde-depart"),
        &root().join("data/catalogue"),
    )
    .expect("the starting files");
    files.settlement = files
        .settlement
        .lines()
        .map(|line| match line.starts_with("solde_du_joueur = ") {
            true => "solde_du_joueur = 1000000000\n".to_owned(),
            false => format!("{line}\n"),
        })
        .collect();
    let (before, account) = files.game.split_once("[[compte]]").expect("an account");
    let account = account.split("[[compte]]").next().unwrap();
    let second: String = account
        .lines()
        .filter(|line| !line.starts_with("vaisseau = "))
        .map(|line| format!("{}\n", line.replace(ACCOUNT, GUEST)))
        .collect();
    files.game = format!("{before}[[compte]]{account}\n[[compte]]{second}");
    files
}

struct Quay {
    server: Arc<Server>,
    clock: Arc<ManualClock>,
    /// Real time of a tick, in ms.
    step: u64,
    captain: Client,
    guest: Client,
    requests: u64,
}

impl Quay {
    fn submit(&mut self, guest: bool, kind: &str, payload: Value) -> Result<(), String> {
        self.requests += 1;
        let message = Signed::IntentSubmit(SubmitBody {
            request: self.requests,
            intent_id: format!("quay-{}", self.requests),
            intent: IntentBody {
                kind: kind.into(),
                type_version: 1,
                payload,
            },
        });
        let client = if guest {
            &mut self.guest
        } else {
            &mut self.captain
        };
        match send(client, &message).send {
            Some(ServerMessage::IntentResult {
                outcome: Outcome::Accepted,
                ..
            }) => Ok(()),
            Some(ServerMessage::IntentResult { reason, .. }) => Err(reason.expect("a reason")),
            Some(ServerMessage::Refusal { reason, .. }) => Err(reason),
            other => panic!("{other:?}"),
        }
    }

    fn players(&self, guest: bool) -> Option<Players> {
        let client = if guest { &self.guest } else { &self.captain };
        let message = client.conn.aboard(self.server.current_tick().unwrap())?;
        let value = serde_json::to_value(&message).unwrap();
        let schema: Value = serde_json::from_str(
            &std::fs::read_to_string(root().join("schemas/protocol/aboard.schema.json")).unwrap(),
        )
        .unwrap();
        let errors: Vec<String> = jsonschema::draft202012::new(&schema)
            .unwrap()
            .iter_errors(&value)
            .map(|error| error.to_string())
            .collect();
        assert!(errors.is_empty(), "{errors:?}");
        match message {
            ServerMessage::Aboard { players, .. } => players,
            _ => unreachable!(),
        }
    }
}

/// Both players in the port, the captain in command of the dearest vessel on sale.
fn met() -> Quay {
    let loaded = starting::load_files(&root(), &sources()).unwrap();
    let mut world = loaded.kernel;
    let captain = world.controlled_character(ACCOUNT).unwrap();
    let guest = world.controlled_character(GUEST).unwrap();
    let vessel = world.vessel_view(captain).unwrap().vessel;
    let station = world.moored_at(vessel).unwrap();
    let (offer, shop) = world
        .vessel_offers()
        .max_by_key(|(_, offer)| offer.price_credits)
        .map(|(id, offer)| (id, offer.shop.clone()))
        .unwrap();
    let layout: Value = serde_json::from_str(world.place_layout(station).unwrap().1).unwrap();
    let module = layout["modules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|module| {
            module["function"] == *shop
                || module["places"]
                    .as_array()
                    .is_some_and(|places| places.iter().any(|place| *place == *shop))
        })
        .expect("a shipyard")["id"]
        .as_u64()
        .and_then(|id| u32::try_from(id).ok())
        .unwrap();
    world.advance_to(1).unwrap();
    let mut act = |who: EntityId, id: &str, body: KernelIntent| {
        world
            .submit_intent(
                2,
                &Intent {
                    intent_id: id.into(),
                    character: who,
                    session_character: who,
                    body,
                },
            )
            .map(|_| ())
            .unwrap();
    };
    let walk = || KernelIntent::StationPresence {
        module,
        x_mm: 1000,
        y_mm: 1000,
        armed: false,
        present: true,
    };
    act(captain, "arrive", walk());
    act(guest, "arrive-b", walk());
    act(
        captain,
        "vessel",
        KernelIntent::VesselOrder {
            module,
            offer,
            trade_in: false,
        },
    );
    act(captain, "back", walk());
    let clock = Arc::new(ManualClock::default());
    let step = loaded.time.region_tick_ms.div_ceil(loaded.time.k);
    let server = Server::with_restored_world_and_layouts(
        enrolments_of(&[(ACCOUNT, 1), (GUEST, 2)]),
        clock.clone(),
        Box::new(CountingEntropy::default()),
        Box::new(world),
        loaded.time,
        None,
        2,
        Some(loaded.layouts),
        loaded.items,
    );
    clock.advance(2 * step);
    let (captain, guest) = (open(&server, 1), open(&server, 2));
    Quay {
        server,
        clock,
        step,
        captain,
        guest,
        requests: 0,
    }
}

#[test]
fn a_player_invited_on_the_quay_joins_the_crew_and_leaves_it() {
    let mut quay = met();
    let seen = quay.players(false).expect("somebody is there");
    let [other] = &seen.port[..] else {
        panic!("one other player: {seen:?}")
    };
    let name = other.name.clone();
    assert!(!seen.guest && seen.invitation.is_none() && seen.crew.is_empty());
    assert_eq!(
        quay.submit(false, "crew.invite", json!({"name": "Nobody"})),
        Err("crew.not_in_port".into())
    );
    quay.submit(false, "crew.invite", json!({"name": name}))
        .unwrap();
    let captain = quay.players(true).unwrap().port[0].name.clone();
    let invitation = quay.players(true).unwrap().invitation.expect("invited");
    assert_eq!(invitation.captain, captain);

    quay.submit(true, "crew.invite.answer", json!({"accepted": true}))
        .unwrap();
    let joined = quay.players(true).unwrap();
    assert!(joined.guest && joined.invitation.is_none());
    let crew = quay.players(false).unwrap().crew;
    assert_eq!(crew.len(), 1);
    assert_eq!(joined.crew.len(), 1);

    quay.submit(false, "crew.dismiss", json!({"member": crew[0]}))
        .unwrap();
    assert!(!quay.players(true).unwrap().guest);
    assert_eq!(
        quay.submit(true, "crew.leave", json!({})),
        Err("crew.unknown_member".into())
    );
    assert_eq!(
        quay.submit(true, "crew.leave", json!({"now": 1})),
        Err("protocol.malformed".into())
    );
}

#[test]
fn a_signal_reaches_the_other_player_of_the_place_and_nobody_else() {
    let mut quay = met();
    let mut signals = quay.server.subscribe_signals();
    let walk = Signed::Signal(SignalBody {
        kind: SignalKind::Move,
        payload: json!({"x": 1.5}),
    });
    let reply = send(&mut quay.captain, &walk);
    assert_eq!(reply, server::connection::Reply::default());
    let emitted = signals.try_recv().unwrap();
    let heard = quay.guest.conn.hears(&emitted).expect("next to it");
    let ServerMessage::Signal {
        from,
        kind: SignalKind::Move,
        payload,
        vessel: None,
    } = &heard
    else {
        panic!("{heard:?}")
    };
    assert_eq!(*from, quay.players(true).unwrap().port[0].name);
    assert_eq!(payload["x"], 1.5);
    let schema: Value = serde_json::from_str(
        &std::fs::read_to_string(root().join("schemas/protocol/signal.schema.json")).unwrap(),
    )
    .unwrap();
    assert!(
        jsonschema::draft202012::new(&schema)
            .unwrap()
            .is_valid(&serde_json::to_value(&heard).unwrap())
    );
    assert!(quay.captain.conn.hears(&emitted).is_none());

    // Back in its own vessel, the guest hears the port no more.
    let away = json!({"module": 0, "x_mm": 0, "y_mm": 0, "armed": false, "present": false});
    quay.submit(true, "station.presence.report", away).unwrap();
    send(&mut quay.captain, &walk);
    let emitted = signals.try_recv().unwrap();
    assert!(quay.guest.conn.hears(&emitted).is_none());

    let long = Signed::Signal(SignalBody {
        kind: SignalKind::Say,
        payload: json!({"text": "a".repeat(5_000)}),
    });
    assert!(send(&mut quay.captain, &long).send.is_some());
    assert!(signals.try_recv().is_err());
}

#[test]
fn two_vessels_know_each_other_and_talk_by_radio() {
    let mut quay = met();
    let away = json!({"module": 0, "x_mm": 0, "y_mm": 0, "armed": false, "present": false});
    for guest in [false, true] {
        quay.submit(guest, "station.presence.report", away.clone())
            .unwrap();
    }
    let mut signals = quay.server.subscribe_signals();
    let mut heard = |quay: &mut Quay, kind| {
        let payload = json!({"text": "hello"});
        send(
            &mut quay.captain,
            &Signed::Signal(SignalBody { kind, payload }),
        );
        quay.guest.conn.hears(&signals.try_recv().unwrap())
    };
    assert!(heard(&mut quay, SignalKind::Move).is_none());
    let words = heard(&mut quay, SignalKind::Say).expect("around the same body");
    let ServerMessage::Signal {
        vessel: Some(name), ..
    } = &words
    else {
        panic!("{words:?}")
    };
    let schema = |file: &str| {
        let text = std::fs::read_to_string(root().join("schemas/protocol").join(file)).unwrap();
        jsonschema::draft202012::new(&serde_json::from_str(&text).unwrap()).unwrap()
    };
    assert!(schema("signal.schema.json").is_valid(&serde_json::to_value(&words).unwrap()));

    // The console of the guest shows the vessel it hears.
    let tick = quay.server.current_tick().unwrap();
    let systems = quay.guest.conn.systems(tick).expect("aboard");
    let ServerMessage::Systems {
        vessel: Some(own), ..
    } = &systems
    else {
        panic!("{systems:?}")
    };
    let [link] = &own.links[..] else {
        panic!("{:?}", own.links)
    };
    assert_eq!((&link.name, link.status.as_str()), (name, "in_port"));

    for (kind, payload, reason) in [
        (
            "vessel.join",
            json!({"registration": link.registration, "acceleration_mm_s2": 1}),
            "departure.target_not_adrift",
        ),
        (
            "vessel.fuel.give",
            json!({"registration": link.registration, "quantity_kg": 1}),
            "departure.not_alongside",
        ),
        (
            "vessel.circle",
            json!({"radius_m": 1_000, "lap_s": 600, "retrograde": true}),
            "departure.not_alongside",
        ),
        ("vessel.circle", json!({}), "protocol.malformed"),
        ("vessel.join", json!({}), "protocol.malformed"),
        ("vessel.fuel.give", json!({}), "protocol.malformed"),
    ] {
        assert_eq!(quay.submit(true, kind, payload), Err(reason.into()));
    }
}

#[test]
fn a_vessel_in_flight_sees_the_tanker_it_calls() {
    let mut quay = met();
    let away = json!({"module": 0, "x_mm": 0, "y_mm": 0, "armed": false, "present": false});
    quay.submit(true, "station.presence.report", away).unwrap();
    let schema: Value = serde_json::from_str(
        &std::fs::read_to_string(root().join("schemas/protocol/pilot.schema.json")).unwrap(),
    )
    .unwrap();
    let schema = jsonschema::draft202012::new(&schema["properties"]["vessel"]).unwrap();
    // What the console of the guest says of its vessel, hence of the tanker.
    let console = |quay: &Quay| {
        let tick = quay.server.current_tick().unwrap();
        let Some(ServerMessage::Systems {
            vessel: Some(own), ..
        }) = quay.guest.conn.systems(tick)
        else {
            panic!("aboard")
        };
        assert!(schema.is_valid(&serde_json::to_value(&own).unwrap()));
        own
    };
    let refuel = |quay: &Quay| console(quay).refuel;
    let request = |quay: &mut Quay| quay.submit(true, "vessel.refuel.request", json!({}));
    assert!(refuel(&quay).is_none(), "moored");
    assert_eq!(request(&mut quay), Err("departure.not_in_flight".into()));

    let Some(ServerMessage::Sky { docks, .. }) = quay.guest.conn.sky() else {
        panic!("a sky")
    };
    let acceleration = console(&quay).max_acceleration_mm_s2;
    let left = docks.into_iter().any(|dock| {
        let order = json!({"destination": dock.name, "acceleration_mm_s2": acceleration});
        quay.submit(true, "vessel.departure.order", order).is_ok()
    });
    assert!(left, "no port within reach");
    quay.clock.advance(60 * quay.step);
    while !quay.server.advance_step().unwrap().caught_up {}
    quay.submit(true, "vessel.nav.reset", json!({})).unwrap();
    let offer = refuel(&quay).expect("a tanker is free");
    assert_eq!(offer.status, "offered");
    assert!(offer.fuel_kg > Some(0) && offer.price > Some(0) && offer.price_decimals.is_some());
    request(&mut quay).unwrap();
    assert_eq!(request(&mut quay), Err("departure.refuelling".into()));
    let coming = refuel(&quay).expect("on its way");
    assert_eq!(coming.status, "coming");
    assert!(coming.name.is_some() && coming.price.is_none());
}

/// MO-T08 (`specs/noyau/mise-en-orbite.md`): on the starting world, the sky offers bodies to
/// orbit; a jump order to one, with its orbit, ends on that orbit, which the console shows.
#[test]
fn mo_t08_a_player_goes_into_orbit_around_a_body_without_station() {
    let mut quay = met();
    let away = json!({"module": 0, "x_mm": 0, "y_mm": 0, "armed": false, "present": false});
    quay.submit(true, "station.presence.report", away).unwrap();
    let schema: Value = serde_json::from_str(
        &std::fs::read_to_string(root().join("schemas/protocol/pilot.schema.json")).unwrap(),
    )
    .unwrap();
    let schema = jsonschema::draft202012::new(&schema["properties"]["vessel"]).unwrap();
    let console = |quay: &Quay| {
        let tick = quay.server.current_tick().unwrap();
        let Some(ServerMessage::Systems {
            vessel: Some(own), ..
        }) = quay.guest.conn.systems(tick)
        else {
            panic!("aboard")
        };
        assert!(schema.is_valid(&serde_json::to_value(&own).unwrap()));
        own
    };
    let Some(ServerMessage::Sky { orbits, .. }) = quay.guest.conn.sky() else {
        panic!("a sky")
    };
    let acceleration = console(&quay).max_acceleration_mm_s2;
    let clearance = json!({
        "destination": orbits[0].body, "acceleration_mm_s2": acceleration, "distance_m": 100_000,
    });
    quay.submit(true, "vessel.clearance.order", clearance)
        .unwrap();
    // Out of the reach of the reserve, or in it: the first in reach.
    let ordered = (0..40).find_map(|_| {
        quay.clock.advance(5 * quay.step);
        while !quay.server.advance_step().unwrap().caught_up {}
        orbits.iter().find(|orbit| {
            let order = json!({
                "destination": orbit.body, "altitude_m": orbit.highest_m, "retrograde": true,
            });
            quay.submit(true, "vessel.jump.order", order).is_ok()
        })
    });
    let ordered = ordered.expect("no body within reach");
    let orbit = (0..400)
        .find_map(|_| {
            quay.clock.advance(20 * quay.step);
            while !quay.server.advance_step().unwrap().caught_up {}
            console(&quay).orbit
        })
        .expect("never in orbit");
    assert_eq!(
        (&orbit.body, orbit.altitude_m),
        (&ordered.body, ordered.highest_m)
    );
    assert!(orbit.mean_motion_ndeg_per_day < 0);
}

/// `specs/noyau/pilotage-auto-manuel.md`, on the starting world: the pilot in flight commands
/// the thrust, and the console shows whose hand the vessel is in; the engine takes it back when
/// asked.
#[test]
fn a_pilot_in_flight_commands_the_thrust() {
    let mut quay = met();
    let away = json!({"module": 0, "x_mm": 0, "y_mm": 0, "armed": false, "present": false});
    quay.submit(true, "station.presence.report", away).unwrap();
    let schema: Value = serde_json::from_str(
        &std::fs::read_to_string(root().join("schemas/protocol/pilot.schema.json")).unwrap(),
    )
    .unwrap();
    let schema = jsonschema::draft202012::new(&schema).unwrap();
    let flight = |quay: &Quay| {
        let tick = quay.server.current_tick().unwrap();
        let message = quay.guest.conn.pilot(tick).expect("a pilot message");
        let value = serde_json::to_value(&message).unwrap();
        assert!(schema.is_valid(&value), "{value}");
        let ServerMessage::Pilot { flight, .. } = message else {
            panic!("a pilot message")
        };
        flight
    };
    let by_hand = |setpoint: i64| json!({"mode": "manual", "setpoint": setpoint});
    let thrust = |quay: &mut Quay, order| quay.submit(true, "vessel.thrust", order);
    assert_eq!(
        thrust(&mut quay, by_hand(5_000)),
        Err("thrust.not_flying".into())
    );
    let tick = quay.server.current_tick().unwrap();
    let Some(ServerMessage::Systems {
        vessel: Some(own), ..
    }) = quay.guest.conn.systems(tick)
    else {
        panic!("aboard")
    };
    let Some(ServerMessage::Sky { docks, .. }) = quay.guest.conn.sky() else {
        panic!("a sky")
    };
    let left = docks.into_iter().any(|dock| {
        let order = json!({
            "destination": dock.name, "acceleration_mm_s2": own.max_acceleration_mm_s2,
        });
        quay.submit(true, "vessel.departure.order", order).is_ok()
    });
    assert!(left, "no port within reach");
    quay.clock.advance(20 * quay.step);
    while !quay.server.advance_step().unwrap().caught_up {}
    let plan = flight(&quay).expect("in flight");
    assert_eq!(plan.manual, None);

    for order in [
        json!({}),
        json!({"mode": "manual"}),
        json!({"mode": "auto", "setpoint": 1}),
    ] {
        assert_eq!(thrust(&mut quay, order), Err("protocol.malformed".into()));
    }
    let too_much = thrust(&mut quay, by_hand(10_001));
    assert_eq!(too_much, Err("thrust.value_out_of_range".into()));
    thrust(&mut quay, by_hand(3_000)).unwrap();
    let flown = flight(&quay).expect("in flight");
    assert_eq!(flown.to, plan.to);
    let manual = flown.manual.expect("by hand");
    assert_eq!((manual.setpoint, manual.backward), (3_000, false));
    assert!(manual.braking_ms.is_some(), "it nears its destination");
    assert_ne!((manual.aim_x_m, manual.aim_y_m), (0, 0));
    thrust(&mut quay, json!({"mode": "auto"})).unwrap();
    assert_eq!(flight(&quay).expect("in flight").manual, None);
}
