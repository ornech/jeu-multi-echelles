//! The flights the tests of the client replay (`client/tests/flights.json`): what a pilot receives
//! on the starting world, tick after tick, for each kind of trip. The client never tests a flight
//! made by hand: those the kernel flies are written here from the kernel itself.
//! `WRITE_REFERENCE=1 cargo test -p server --test client_flights` writes the file again.

mod common;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::crews::{crews, root, world};
use common::{ACCOUNT, Client, Probe, open, world_rig_timed};
use kernel::{EntityId, Intent, IntentBody, ManualCommand, OrbitOrder, Rest};
use serde_json::Value;
use server::net::PROJECTION_PERIOD_MS;

const FILE: &str = "client/tests/flights.json";
const START: u64 = 2;
const ACCELERATION: i64 = 9_810;
/// A bounded subset of the 2.5 s publications, still below the client's silence threshold.
const REPLAY_SAMPLE_MS: u64 = PROJECTION_PERIOD_MS * 6;

/// What the client needs of a pilot's image to place the vessel.
const KEPT: [&str; 8] = [
    "type",
    "tick",
    "state",
    "time_ms",
    "frame",
    "x_m",
    "y_m",
    "velocity_mm_s",
];
const KEPT_VESSEL: [&str; 4] = ["berth", "jump", "orbit", "circle"];

struct Pilot {
    probe: Probe,
    server: Arc<server::connection::Server>,
    client: Client,
    character: EntityId,
    tick: u64,
    ordered: u32,
    images: Vec<Value>,
}

impl Pilot {
    /// The player's vessel at its berth, the player at the controls.
    fn at_the_berth() -> Self {
        let (character, _) = crews().players[0];
        let probe = Probe {
            kernel: Arc::new(Mutex::new(world().kernel.clone())),
            calls: Arc::default(),
            control: Arc::new(Mutex::new(Some(HashMap::from([(
                ACCOUNT.to_string(),
                character.0,
            )])))),
            pause: Duration::ZERO,
        };
        let rig = world_rig_timed(probe, world().time);
        let mut pilot = Self {
            probe: rig.probe.clone(),
            server: rig.server.clone(),
            client: open(&rig.server, 1),
            character,
            tick: START,
            ordered: 0,
            images: Vec::new(),
        };
        pilot.order(IntentBody::Rest { rest: Rest::Awake });
        pilot.note();
        pilot.next();
        pilot
    }

    fn order(&mut self, body: IntentBody) {
        self.ordered += 1;
        let intent = Intent {
            intent_id: format!("flight-{}", self.ordered),
            character: self.character,
            session_character: self.character,
            body: body.clone(),
        };
        let answer = {
            let mut kernel = self.probe.kernel.lock().unwrap();
            kernel
                .submit_intent(self.tick, &intent)
                .map(|_| ())
                .map_err(|refusal| format!("{refusal:?}"))
        };
        answer.unwrap_or_else(|refusal| panic!("{body:?} at {}: {refusal:?}", self.tick));
    }

    fn depart(&mut self, destination: &str) {
        self.order(IntentBody::DepartureOrder {
            destination: destination.into(),
            acceleration_mm_s2: ACCELERATION,
        });
        self.note();
    }

    /// Lets the world go on to the next tick; the image the client receives then.
    fn next(&mut self) -> Value {
        // The network continues to publish while the economic tick remains unchanged.
        let tick_ms = world().time.region_tick_ms;
        for offset in (REPLAY_SAMPLE_MS..tick_ms).step_by(REPLAY_SAMPLE_MS as usize) {
            self.note_at(self.tick * tick_ms + offset);
        }
        self.tick += 1;
        self.probe
            .kernel
            .lock()
            .unwrap()
            .advance_to(self.tick)
            .expect("advanced");
        self.note()
    }

    fn note(&mut self) -> Value {
        self.note_at(self.tick * world().time.region_tick_ms)
    }

    fn note_at(&mut self, world_ms: u64) -> Value {
        // The live server records exact physical transitions before publishing each image.
        self.probe
            .kernel
            .lock()
            .unwrap()
            .advance_interactive_to(i64::try_from(world_ms).expect("world time"))
            .expect("physical transitions");
        let image = self
            .client
            .conn
            .pilot_at(self.tick, world_ms)
            .expect("an image");
        let image = serde_json::to_value(image).expect("serialised");
        let mut kept = serde_json::Map::new();
        for key in KEPT.into_iter().chain(["flight"]) {
            if let Some(value) = image.get(key).filter(|value| !value.is_null()) {
                kept.insert(key.into(), value.clone());
            }
        }
        let mut vessel = serde_json::Map::new();
        for key in KEPT_VESSEL {
            if let Some(value) = image["vessel"].get(key) {
                vessel.insert(key.into(), value.clone());
            }
        }
        kept.insert("vessel".into(), Value::Object(vessel));
        // Two orders at the same instant: only the last image reaches the client.
        self.images.retain(|one| one["time_ms"] != kept["time_ms"]);
        self.images.push(Value::Object(kept.clone()));
        Value::Object(kept)
    }

    /// Goes on until `done`, at most `ticks` ticks.
    fn until(&mut self, ticks: u64, done: impl Fn(&Value) -> bool) {
        for _ in 0..ticks {
            if done(&self.next()) {
                return;
            }
        }
        panic!("not done at {}: {}", self.tick, self.images.last().unwrap());
    }

    /// A body a vessel can orbit, and the least altitude there.
    fn lowest_orbit(&self) -> (String, i64) {
        let orbits = self.probe.kernel.lock().unwrap().orbits();
        let (_, body, [altitude_m, ..]) = orbits.into_iter().next().expect("a body to orbit");
        (body, altitude_m)
    }

    fn wait(&mut self, ticks: u64) {
        for _ in 0..ticks {
            self.next();
        }
    }

    /// Goes on until the vessel is at a berth, then a little more.
    fn until_moored(&mut self) {
        self.until(3_000, |image| !image["vessel"]["berth"].is_null());
        self.next();
    }

    fn jump(&mut self, destination: &str, orbit: Option<OrbitOrder>) {
        self.order(IntentBody::ClearanceOrder {
            destination: destination.into(),
            acceleration_mm_s2: ACCELERATION,
            distance_m: 100_000,
        });
        self.note();
        self.until(200, |image| image["flight"].is_null());
        self.order(IntentBody::JumpOrder {
            destination: destination.into(),
            overdrive_pct: 100,
            orbit,
        });
        self.note();
        self.until(200, |image| image["flight"]["emerged"] == true);
    }

    /// The images, a flight that has not changed since the one before being told by `true`.
    fn told(mut self) -> Vec<Value> {
        for index in (1..self.images.len()).rev() {
            if self.images[index]["flight"].is_object()
                && self.images[index]["flight"] == self.images[index - 1]["flight"]
            {
                self.images[index]["flight"] = Value::Bool(true);
            }
        }
        self.images
    }
}

/// A trip by the kernel, from the berth the player starts at.
fn trip(fly: impl Fn(&mut Pilot)) -> Vec<Value> {
    let mut pilot = Pilot::at_the_berth();
    fly(&mut pilot);
    pilot.told()
}

#[test]
fn active_flight_projection_is_readable_by_the_following_client() {
    let mut pilot = Pilot::at_the_berth();
    pilot.depart("Base de Baïkonour");
    pilot.next();
    let image = pilot.client.conn.pilot(pilot.tick).expect("an image");
    let raw = serde_json::to_string(&image).unwrap();
    assert!(raw.contains("\"braking_distance_m\""));
    let value: Value = serde_json::from_str(&raw).unwrap();
    let profile = &value["flight"]["ground_profile_snapshot"];
    assert_eq!(profile["ground_clearance_percent"], "25");
    assert_eq!(profile["held_thrust_tenths"], "9");
    assert_eq!(profile["final_entry_speed_um_s"], "2800000");
    assert_eq!(profile["rise_duration_ms"], 60_000);
    assert!(value["flight"].get("route_decisions").is_none());
    serde_json::from_str::<protocol::message::ServerMessage>(&raw)
        .unwrap_or_else(|error| panic!("active pilot projection cannot be decoded: {error}"));
    let mut legacy = value;
    legacy["flight"]
        .as_object_mut()
        .unwrap()
        .remove("ground_profile_snapshot");
    serde_json::from_value::<protocol::message::ServerMessage>(legacy)
        .expect("an older flight without a diagnostic snapshot remains readable");
}

#[test]
fn local_route_decisions_are_optional_and_match_the_flown_segments() {
    let mut pilot = Pilot::at_the_berth();
    pilot.server.enable_local_route_diagnostics();
    pilot.depart("Base de Baïkonour");
    pilot.next();
    let image = pilot.client.conn.pilot(pilot.tick).expect("an image");
    let raw = serde_json::to_string(&image).expect("serialized projection");
    let value: Value = serde_json::from_str(&raw).expect("readable projection");
    let decisions = value["flight"]["route_decisions"]
        .as_array()
        .expect("local diagnostic route decisions");
    assert!(!decisions.is_empty());
    assert_eq!(decisions[0]["source"], "Route::plan_with_decision");
    let mut baseline = Pilot::at_the_berth();
    baseline.depart("Base de Baïkonour");
    baseline.next();
    let baseline_image: Value = serde_json::to_value(
        baseline
            .client
            .conn
            .pilot(baseline.tick)
            .expect("baseline image"),
    )
    .expect("baseline serializes");
    assert_eq!(value["flight"]["legs"], baseline_image["flight"]["legs"]);
    assert_eq!(
        value["flight"]["arrival_ms"],
        baseline_image["flight"]["arrival_ms"]
    );
    serde_json::from_str::<protocol::message::ServerMessage>(&raw)
        .expect("client protocol accepts optional decisions");
}

#[test]
fn the_flights_the_client_replays_are_those_of_the_kernel() {
    let sky = Pilot::at_the_berth().client.conn.sky().expect("a sky");
    let mut sky = serde_json::to_value(sky).expect("serialised");
    // The places are not given to this server: it has no latitude to tell.
    for dock in sky["docks"].as_array_mut().expect("the docks") {
        let name = dock["name"].as_str().expect("a name").to_owned();
        if let Some(latitude) = world().layouts.latitude_ndeg(&name) {
            dock["latitude_ndeg"] = latitude.into();
        }
    }
    let trips = [
        (
            "hop",
            trip(|pilot| {
                pilot.depart("Base de Baïkonour");
                pilot.until_moored();
            }),
        ),
        (
            "to_the_moon",
            trip(|pilot| {
                pilot.depart("Colonie de Tycho");
                pilot.until_moored();
            }),
        ),
        (
            "on_the_moon",
            trip(|pilot| {
                pilot.depart("Colonie de Tycho");
                pilot.until_moored();
                pilot.images.clear();
                pilot.next();
                pilot.next();
                pilot.depart("Colonie de Serenitatis");
                pilot.until_moored();
            }),
        ),
        (
            "to_a_balance_point",
            trip(|pilot| {
                pilot.depart("Station capitale de Lagrange");
                pilot.until_moored();
            }),
        ),
        (
            "resumed",
            trip(|pilot| {
                pilot.depart("Colonie de Tycho");
                pilot.wait(4);
                pilot.order(IntentBody::NavReset);
                pilot.note();
                pilot.wait(6);
                pilot.depart("Colonie de Shackleton");
                pilot.until_moored();
            }),
        ),
        (
            "jump_to_a_base",
            trip(|pilot| {
                pilot.jump("Ville de Tharsis", None);
                pilot.until_moored();
            }),
        ),
        (
            "jump_to_a_moon",
            trip(|pilot| {
                pilot.jump("Relais de Phobos L1", None);
                pilot.until_moored();
            }),
        ),
        (
            "jump_to_an_orbit",
            trip(|pilot| {
                let (body, altitude_m) = pilot.lowest_orbit();
                pilot.jump(
                    &body,
                    Some(OrbitOrder {
                        altitude_m,
                        retrograde: false,
                    }),
                );
                pilot.until(3_000, |image| image["flight"].is_null());
                pilot.wait(20);
            }),
        ),
        (
            "by_hand",
            trip(|pilot| {
                pilot.depart("Colonie de Tycho");
                pilot.wait(10);
                pilot.order(IntentBody::ThrustCommand {
                    manual: Some(ManualCommand {
                        setpoint: 3_000,
                        backward: false,
                    }),
                });
                pilot.note();
                pilot.wait(5);
                pilot.order(IntentBody::ThrustCommand {
                    manual: Some(ManualCommand {
                        setpoint: 5_000,
                        backward: true,
                    }),
                });
                pilot.note();
                pilot.wait(5);
            }),
        ),
    ];
    // One image a line: the file stays readable, and small.
    let mut told = format!("{{\n\"sky\": {sky},\n\"trips\": {{");
    for (index, (name, images)) in trips.iter().enumerate() {
        let lines: Vec<String> = images.iter().map(Value::to_string).collect();
        let comma = if index == 0 { "" } else { "," };
        told += &format!("{comma}\n\"{name}\": [\n{}\n]", lines.join(",\n"));
    }
    told += "\n}\n}\n";
    let path = root().join(FILE);
    if std::env::var_os("WRITE_REFERENCE").is_some() {
        std::fs::write(&path, told).expect("written");
        return;
    }
    let found = std::fs::read_to_string(&path).expect("the file");
    assert!(found == told, "{FILE} is no longer what the kernel flies");
}
