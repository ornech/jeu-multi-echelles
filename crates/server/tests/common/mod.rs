//! Test doubles and a scripted client: no network, no real clock, no random generator.

#![allow(dead_code)]

pub mod crews;

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ed25519_dalek::SigningKey;
use kernel::{
    EntityId, Intent, IntentRejection, Kernel, LogbookView, PositionView, QueryRefusal, VesselView,
};
use protocol::message::{
    AuthBody, Frame, Hello, HelloMarker, IntentBody, QueryBody, ServerMessage, Signed, SubmitBody,
};
use protocol::signing::{encode_device_key, sign};
use server::clock::Clock;
use server::connection::{Connection, Reply, Server};
use server::enrollment::Enrollments;
use server::entropy::Entropy;
use server::world_port::{PortStatus, WorldPort, WorldTime};

/// A clock the test moves by hand: 30 seconds pass in one call, not in 30 seconds.
#[derive(Default)]
pub struct ManualClock(AtomicU64);

impl ManualClock {
    pub fn advance(&self, ms: u64) {
        self.0.fetch_add(ms, Ordering::SeqCst);
    }
}

impl Clock for ManualClock {
    fn now_ms(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

/// Entropy that counts: the n-th byte requested is n. Never two equal challenges in a row.
#[derive(Default)]
pub struct CountingEntropy(u8);

impl Entropy for CountingEntropy {
    fn fill(&mut self, buf: &mut [u8]) {
        for b in buf {
            self.0 = self.0.wrapping_add(1);
            *b = self.0;
        }
    }
}

pub const ACCOUNT: &str = "compte-test";

pub fn key(seed: u8) -> SigningKey {
    SigningKey::from_bytes(&[seed; 32])
}

pub fn public(seed: u8) -> String {
    encode_device_key(&key(seed).verifying_key())
}

/// One enrollment file line, for the account and the device of the given seed.
pub fn enrolments_of(accounts: &[(&str, u8)]) -> Enrollments {
    let text: String = accounts
        .iter()
        .map(|(a, s)| {
            format!(
                "{{\"account\":\"{a}\",\"public_key\":\"{}\"}}\n",
                public(*s)
            )
        })
        .collect();
    Enrollments::parse(&text, |_| true).expect("well-formed file")
}

pub struct Rig {
    pub server: Arc<Server>,
    pub clock: Arc<ManualClock>,
}

/// A server that knows device 1 as `compte-test`.
pub fn rig() -> Rig {
    let clock = Arc::new(ManualClock::default());
    let server = Server::new(
        enrolments_of(&[(ACCOUNT, 1)]),
        clock.clone(),
        Box::new(CountingEntropy::default()),
    );
    Rig { server, clock }
}

pub fn hello_json(versions: &[u32], formats: &[&str], device: &str) -> String {
    serde_json::to_string(&Hello {
        kind: HelloMarker::Hello,
        versions: versions.to_vec(),
        formats: formats.iter().map(|f| f.to_string()).collect(),
        device: device.to_string(),
    })
    .unwrap()
}

pub fn frame_json(session: &str, counter: u64, message: &Signed, proof: String) -> String {
    serde_json::to_string(&Frame::new(session, counter, message, proof)).unwrap()
}

pub fn reason_of(reply: &Reply) -> Option<&str> {
    match &reply.send {
        Some(ServerMessage::Refusal { reason, .. }) => Some(reason),
        _ => None,
    }
}

/// A scripted client of device `seed`, offering version 1 and format json.
pub struct Client {
    pub seed: u8,
    pub conn: Connection,
    pub session: String,
    pub challenge: String,
    pub version: u32,
    pub counter: u64,
}

impl Client {
    /// Sends the hello and keeps what the server answers; panics if it does not accept.
    pub fn hello(server: &Arc<Server>, seed: u8) -> Client {
        let mut conn = server.connect();
        let reply = conn.receive(&hello_json(
            &[protocol::message::VERSION],
            &["json"],
            &public(seed),
        ));
        let Some(ServerMessage::HelloAccepted {
            version,
            session,
            challenge,
            ..
        }) = reply.send
        else {
            panic!("hello not accepted");
        };
        Client {
            seed,
            conn,
            session,
            challenge,
            version,
            counter: 0,
        }
    }

    pub fn auth_body(&self) -> AuthBody {
        AuthBody {
            challenge: self.challenge.clone(),
            device: public(self.seed),
            versions: vec![protocol::message::VERSION],
            formats: vec!["json".into()],
        }
    }

    pub fn auth_frame(&self, body: AuthBody) -> String {
        let message = Signed::AuthResponse(body);
        let proof = sign(&key(self.seed), self.version, &self.session, 0, &message);
        frame_json(&self.session, 0, &message, proof)
    }

    pub fn authenticate(&mut self) -> Reply {
        let frame = self.auth_frame(self.auth_body());
        self.conn.receive(&frame)
    }

    /// A signed frame with an explicit counter (for replay tests).
    pub fn signed_at(&self, counter: u64, message: &Signed) -> String {
        let proof = sign(
            &key(self.seed),
            self.version,
            &self.session,
            counter,
            message,
        );
        frame_json(&self.session, counter, message, proof)
    }

    /// A signed frame with the next counter.
    pub fn next(&mut self, message: &Signed) -> String {
        self.counter += 1;
        self.signed_at(self.counter, message)
    }
}

/// An authenticated client.
pub fn open(server: &Arc<Server>, seed: u8) -> Client {
    let mut c = Client::hello(server, seed);
    let reply = c.authenticate();
    assert_eq!(reply.send, Some(ServerMessage::AuthAccepted {}));
    c
}

// ---- The reference world behind a spy ----

pub const BOB: &str = "compte-b";
pub const ORPHAN: &str = "compte-orphelin";
pub const ALMA: u64 = 3;
pub const AUBE_PLACE: u64 = 2;
pub const LOGBOOK: u64 = 6;

/// The kernel loaded from `data/`, shared with the test, behind a port that notes every call.
/// `control` replaces `controlled_character` (S11 f); `pause` widens the gap between the
/// consultation and the submission, so that a missing common lock shows in S11 g.
#[derive(Clone)]
pub struct Probe {
    pub kernel: Arc<Mutex<Kernel>>,
    pub calls: Arc<Mutex<Vec<&'static str>>>,
    pub control: Arc<Mutex<Option<HashMap<String, u64>>>>,
    pub pause: Duration,
}

impl Probe {
    pub fn load() -> Probe {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let kernel = world::load("r1", &world::Layout::under(&root)).expect("reference world");
        Probe {
            kernel: Arc::new(Mutex::new(kernel)),
            calls: Arc::default(),
            control: Arc::default(),
            pause: Duration::ZERO,
        }
    }

    fn note(&self, call: &'static str) {
        self.calls.lock().unwrap().push(call);
    }

    pub fn calls(&self) -> Vec<&'static str> {
        self.calls.lock().unwrap().clone()
    }

    pub fn fact_count(&self) -> usize {
        self.kernel.lock().unwrap().fact_log().len()
    }
}

impl WorldPort for Probe {
    fn controlled_character(&self, account: &str) -> Option<EntityId> {
        self.note("controlled_character");
        if let Some(map) = &*self.control.lock().unwrap() {
            return map.get(account).copied().map(EntityId);
        }
        self.kernel.lock().unwrap().controlled_character(account)
    }

    fn name_characters_after(&mut self, accounts: std::collections::BTreeSet<String>) {
        self.kernel.lock().unwrap().name_characters_after(accounts);
    }

    fn needs_of(&self, character: EntityId, tick: u64) -> Option<kernel::NeedsView> {
        self.kernel.lock().unwrap().needs_of(character, tick)
    }

    fn present_characters(&self) -> Vec<EntityId> {
        self.kernel.lock().unwrap().present_characters()
    }

    fn recovers_at(&self, character: EntityId) -> Option<u64> {
        self.kernel.lock().unwrap().recovers_at(character)
    }

    fn initial_affiliation_display_of(&self, character: EntityId) -> Option<(String, String)> {
        self.kernel
            .lock()
            .unwrap()
            .initial_affiliation_display_of(character)
    }

    fn intent_status(&self, intent: &Intent) -> PortStatus {
        self.note("intent_status");
        let status = match self.kernel.lock().unwrap().intent_status(intent) {
            kernel::IntentStatus::Unknown => PortStatus::Unknown,
            kernel::IntentStatus::Same(_) => PortStatus::Same,
            kernel::IntentStatus::Different(_) => PortStatus::Different,
        };
        std::thread::sleep(self.pause);
        status
    }

    fn submit_intent(&mut self, tick: u64, intent: &Intent) -> Result<(), IntentRejection> {
        self.note("submit_intent");
        self.kernel
            .lock()
            .unwrap()
            .submit_intent(tick, intent)
            .map(|_| ())
    }

    fn advance_to(&mut self, tick: u64) -> Result<Vec<&'static str>, String> {
        self.note("advance_to");
        WorldPort::advance_to(&mut *self.kernel.lock().unwrap(), tick)
    }

    fn next_interactive_due_ms(&self) -> Option<i64> {
        self.kernel.lock().unwrap().next_interactive_due_ms()
    }

    fn last_fact_tick(&self) -> u64 {
        WorldPort::last_fact_tick(&*self.kernel.lock().unwrap())
    }

    fn advance_interactive_to(&mut self, world_ms: i64) -> Result<bool, String> {
        WorldPort::advance_interactive_to(&mut *self.kernel.lock().unwrap(), world_ms)
    }

    fn read_logbook(
        &self,
        reader: EntityId,
        logbook: Option<EntityId>,
    ) -> Result<LogbookView, QueryRefusal> {
        self.note("read_logbook");
        self.kernel.lock().unwrap().read_logbook(reader, logbook)
    }

    fn where_am_i(&self, character: EntityId) -> Result<PositionView, QueryRefusal> {
        self.note("where_am_i");
        self.kernel.lock().unwrap().where_am_i(character)
    }

    fn vessel_view(&self, character: EntityId) -> Result<VesselView, QueryRefusal> {
        self.note("vessel_view");
        self.kernel.lock().unwrap().vessel_view(character)
    }

    fn personal_storage_view(
        &self,
        character: EntityId,
    ) -> Result<Vec<kernel::PersonalItemInstance>, QueryRefusal> {
        self.kernel.lock().unwrap().personal_storage_view(character)
    }

    fn personal_storage_equipped(
        &self,
        character: EntityId,
    ) -> Result<Option<kernel::ItemId>, QueryRefusal> {
        self.kernel
            .lock()
            .unwrap()
            .personal_storage_equipped(character)
    }

    fn personal_item_equipable(&self, item_type: kernel::ItemTypeId) -> bool {
        self.kernel
            .lock()
            .unwrap()
            .personal_item_equipable(item_type)
    }

    fn delivery_station_for_character(
        &self,
        character: EntityId,
    ) -> Result<EntityId, QueryRefusal> {
        self.kernel
            .lock()
            .unwrap()
            .delivery_station_for_character(character)
    }

    fn station_counter(&self, station: EntityId) -> Option<EntityId> {
        self.kernel.lock().unwrap().station_counter(station)
    }

    fn clerk_hp(&self, counter: EntityId) -> Option<u32> {
        self.kernel.lock().unwrap().clerk_hp(counter)
    }

    fn clerk_dead_at(&self, counter: EntityId) -> Option<u64> {
        self.kernel.lock().unwrap().clerk_dead_at(counter)
    }

    fn crew_hp(&self, character: EntityId) -> Option<u32> {
        self.kernel.lock().unwrap().crew_hp(character)
    }

    fn crew_dead_at(&self, character: EntityId) -> Option<u64> {
        self.kernel.lock().unwrap().crew_dead_at(character)
    }

    fn place_name(&self, place: EntityId) -> Option<String> {
        self.kernel
            .lock()
            .unwrap()
            .place_name(place)
            .map(String::from)
    }

    fn quests(&self) -> Option<kernel::Quests> {
        Some(self.kernel.lock().unwrap().quests().clone())
    }

    fn quest_terms(
        &self,
        character: EntityId,
        request: EntityId,
    ) -> server::world_port::QuestTerms {
        WorldPort::quest_terms(&*self.kernel.lock().unwrap(), character, request)
    }

    fn in_station_port(&self, character: EntityId, station: EntityId) -> bool {
        self.kernel
            .lock()
            .unwrap()
            .in_station_port(character, station)
    }

    fn uniform_available(&self, victim: EntityId) -> bool {
        self.kernel.lock().unwrap().uniform_available(victim)
    }

    fn hand_items(&self, character: EntityId) -> Vec<(u64, Vec<String>)> {
        WorldPort::hand_items(&*self.kernel.lock().unwrap(), character)
    }

    fn carried_item_types(&self, character: EntityId) -> Vec<u64> {
        WorldPort::carried_item_types(&*self.kernel.lock().unwrap(), character)
    }

    fn openable_services(&self, character: EntityId) -> Vec<String> {
        let kernel = self.kernel.lock().unwrap();
        kernel
            .personal_items()
            .openable_services(character)
            .into_iter()
            .collect()
    }

    fn uniform_inventory(&self, character: EntityId) -> Vec<(u64, String, String)> {
        let kernel = self.kernel.lock().unwrap();
        kernel
            .uniform_inventory(character)
            .into_iter()
            .enumerate()
            .filter_map(|(index, id)| {
                kernel
                    .uniform_appearance(id)
                    .map(|(name, kind)| (index as u64 + 1, name, kind))
            })
            .collect()
    }

    fn carried_items(&self, character: EntityId) -> Vec<(u64, u64)> {
        WorldPort::carried_items(&*self.kernel.lock().unwrap(), character)
    }

    fn floor_items(&self, character: EntityId) -> Vec<(u64, u64)> {
        WorldPort::floor_items(&*self.kernel.lock().unwrap(), character)
    }

    fn crew_uniform_item(&self, character: EntityId, member: u64) -> Option<kernel::ItemId> {
        WorldPort::crew_uniform_item(&*self.kernel.lock().unwrap(), character, member)
    }

    fn station_uniform_item(&self, character: EntityId, handle: u64) -> Option<kernel::ItemId> {
        WorldPort::station_uniform_item(&*self.kernel.lock().unwrap(), character, handle)
    }

    fn uniform_choice(&self, character: EntityId, handle: u64) -> Option<Option<kernel::ItemId>> {
        WorldPort::uniform_choice(&*self.kernel.lock().unwrap(), character, handle)
    }

    fn worn_uniform_display(&self, character: EntityId) -> Option<(String, String)> {
        let kernel = self.kernel.lock().unwrap();
        Some(
            kernel
                .worn_uniform(character)
                .and_then(|id| kernel.uniform_appearance(id))
                .unwrap_or_default(),
        )
    }

    fn logbook_held_by(&self, character: EntityId) -> Option<EntityId> {
        self.note("logbook_held_by");
        self.kernel.lock().unwrap().logbook_held_by(character)
    }

    fn radar(&self, character: EntityId, time_ms: i64) -> kernel::RadarImage {
        self.note("radar");
        self.kernel.lock().unwrap().radar(character, time_ms)
    }

    fn room_of(&self, character: EntityId) -> kernel::RoomOf {
        self.note("room_of");
        self.kernel.lock().unwrap().room_of(character)
    }
    fn contact_states(&self, character: EntityId, tick: u64) -> Vec<kernel::ContactState> {
        self.kernel.lock().unwrap().contact_states(character, tick)
    }
    fn activity(&self, character: EntityId, tick: u64) -> Option<String> {
        self.note("activity");
        WorldPort::activity(&*self.kernel.lock().unwrap(), character, tick)
    }
    fn speech(
        &self,
        vessel: EntityId,
        tick: u64,
        memory: &mut kernel::SpeechMemory,
    ) -> Vec<kernel::Utterance> {
        self.note("speech");
        WorldPort::speech(&*self.kernel.lock().unwrap(), vessel, tick, memory)
    }
    fn pilot_view(&self, character: EntityId, time_ms: i64) -> kernel::PilotView {
        self.note("pilot_view");
        self.kernel.lock().unwrap().pilot_view(character, time_ms)
    }

    fn pilot_route_decisions(
        &self,
        character: EntityId,
        time_ms: i64,
    ) -> Option<Vec<kernel::NavigationRouteDecision>> {
        self.kernel
            .lock()
            .unwrap()
            .pilot_route_decisions(character, time_ms)
    }

    // Read once when the server starts, before any message: not a call S8 watches.
    fn sky(&self) -> Vec<protocol::message::SkyBody> {
        server::world_port::sky_bodies(self.kernel.lock().unwrap().fact_log())
    }

    fn docks(&self) -> Vec<protocol::message::SkyDock> {
        WorldPort::docks(&*self.kernel.lock().unwrap())
    }

    fn orbits(&self) -> Vec<protocol::message::SkyOrbit> {
        WorldPort::orbits(&*self.kernel.lock().unwrap())
    }
}

pub struct WorldRig {
    pub server: Arc<Server>,
    pub clock: Arc<ManualClock>,
    pub probe: Probe,
}

/// The time parameters of the reference world, read from its data.
pub fn world_time() -> WorldTime {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    WorldTime::from(world::read_time(&world::Layout::under(&root)).expect("reference time"))
}

/// Device 1 is `compte-test` (controls Alma), 2 is `compte-b` (controls nobody in the data),
/// 3 is `compte-orphelin` (controls nobody).
pub fn world_rig() -> WorldRig {
    world_rig_with(Probe::load())
}

pub fn world_rig_with(probe: Probe) -> WorldRig {
    world_rig_timed(probe, world_time())
}

pub fn world_rig_timed(probe: Probe, time: WorldTime) -> WorldRig {
    let clock = Arc::new(ManualClock::default());
    let server = Server::with_world(
        enrolments_of(&[(ACCOUNT, 1), (BOB, 2), (ORPHAN, 3)]),
        clock.clone(),
        Box::new(CountingEntropy::default()),
        Box::new(probe.clone()),
        time,
    );
    WorldRig {
        server,
        clock,
        probe,
    }
}

pub fn departure(base: &str) -> serde_json::Value {
    serde_json::json!({
        "logbook": LOGBOOK,
        "category": "navigation",
        "claim": {"type": "vessel.departure.occurred", "params": {"vessel": 5, "base": base}}
    })
}

pub fn submit_body(request: u64, intent_id: &str, payload: serde_json::Value) -> Signed {
    Signed::IntentSubmit(SubmitBody {
        request,
        intent_id: intent_id.to_owned(),
        intent: IntentBody {
            kind: "logbook.entry.add".into(),
            type_version: 1,
            payload,
        },
    })
}

/// Signs `message` with the next counter and gives it to the connection.
pub fn send(c: &mut Client, message: &Signed) -> Reply {
    let frame = c.next(message);
    c.conn.receive(&frame)
}

pub fn submit(c: &mut Client, request: u64, id: &str, payload: serde_json::Value) -> Reply {
    send(c, &submit_body(request, id, payload))
}

pub fn position(c: &mut Client, request: u64) -> Reply {
    send(c, &Signed::Query(QueryBody::Position { request }))
}

pub fn vessel(c: &mut Client, request: u64) -> Reply {
    send(c, &Signed::Query(QueryBody::Vessel { request }))
}

pub fn logbook(c: &mut Client, request: u64, which: Option<u64>) -> Reply {
    send(
        c,
        &Signed::Query(QueryBody::Logbook {
            request,
            logbook: which,
        }),
    )
}
