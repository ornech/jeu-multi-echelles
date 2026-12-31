//! The connection state machine (specs/noyau/squelette-protocole.md, sections 2 and 4).
//!
//! `Connection::receive` takes one text message and returns what to send, whether to close,
//! and, after verification, the message to hand to the next layer. S1 stops there: nothing here
//! calls the kernel, and a message is handed over only after its proof has been verified.
//! S2: a server built with a world answers the verified message itself (`service`).

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use protocol::message::{
    AboardAccess, AboardMarketLine, AboardState, Aftermath, Armament, Attack, AuthBody,
    CounterClerk, CrewInvitation, CrewWhereabouts, DockedVessel, DoorState, Frame, Gauges,
    GoodsAmount, HandlingTask, Hello, Inspection, Interception, NavyHail, Need, PilotContainer,
    PilotEstablishment, PilotFlight, PilotModule, PilotState, PilotStock, PilotVessel,
    PlayerInPort, Players, RadarBlip, RadarState, ServerMessage, SettledBounty, SignalBody, Signed,
    StationPasser, StationPolice, StationShot, StationTradeCounter, Summons, SystemDamage,
    WantedNotice, Whereabouts, reason,
};
use protocol::signing::{device_key, encode_device_key, verify};
use tokio::sync::{Notify, broadcast, watch};

use crate::clock::Clock;
use crate::enrollment::Enrollments;
use crate::entropy::Entropy;
use crate::persistence::Store;
use crate::service::{self, World};
use crate::signals::Emitted;
use crate::world_port::{WorldPort, WorldTime};

fn contract_detail(
    diagnostics: &mut Vec<(i64, serde_json::Map<String, serde_json::Value>)>,
    contract: i64,
) -> &mut serde_json::Map<String, serde_json::Value> {
    if let Some(index) = diagnostics.iter().position(|(id, _)| *id == contract) {
        return &mut diagnostics[index].1;
    }
    diagnostics.push((contract, serde_json::Map::new()));
    &mut diagnostics.last_mut().expect("just inserted").1
}

fn set_contract_status(states: &mut Vec<(i64, &'static str)>, contract: i64, status: &'static str) {
    if let Some((_, current)) = states.iter_mut().find(|(id, _)| *id == contract) {
        *current = status;
    } else {
        states.push((contract, status));
    }
}

fn observatory_history(log: Option<&kernel::FactLog>) -> serde_json::Value {
    let Some(log) = log else {
        return serde_json::json!({"market": [], "contracts": []});
    };
    let mut market = Vec::new();
    let mut contracts: Vec<(i64, &'static str)> = Vec::new();
    let mut contract_goods: Vec<(i64, i64)> = Vec::new();
    let mut contract_ships: Vec<(i64, i64)> = Vec::new();
    let mut contract_history = Vec::new();
    let mut contract_diagnostics: Vec<(i64, serde_json::Map<String, serde_json::Value>)> =
        Vec::new();
    let mut publication_refusals = Vec::new();

    macro_rules! field {
        ($fields:expr, $name:expr) => {
            $fields.get($name).copied()
        };
    }
    let snapshot_contracts = |states: &[(i64, &'static str)], goods: &[(i64, i64)]| {
        let mut counts = serde_json::Map::new();
        for (_, status) in states {
            let count = counts
                .get(*status)
                .and_then(|value| value.as_i64())
                .unwrap_or(0);
            counts.insert((*status).to_owned(), serde_json::json!(count + 1));
        }
        let mut by_good = serde_json::Map::new();
        for (contract, status) in states {
            let Some((_, good)) = goods.iter().find(|(id, _)| id == contract) else {
                continue;
            };
            let statuses = by_good
                .entry(good.to_string())
                .or_insert_with(|| serde_json::json!({}));
            if let Some(statuses) = statuses.as_object_mut() {
                let count = statuses
                    .get(*status)
                    .and_then(|value| value.as_i64())
                    .unwrap_or(0);
                statuses.insert((*status).to_owned(), serde_json::json!(count + 1));
            }
        }
        serde_json::json!({
            "available": counts.get("available").and_then(|value| value.as_i64()).unwrap_or(0),
            "attributed": counts.get("attributed").and_then(|value| value.as_i64()).unwrap_or(0),
            "transit": counts.get("transit").and_then(|value| value.as_i64()).unwrap_or(0),
            "delivered": counts.get("delivered").and_then(|value| value.as_i64()).unwrap_or(0),
            "expired": counts.get("expired").and_then(|value| value.as_i64()).unwrap_or(0),
            "failed": counts.get("failed").and_then(|value| value.as_i64()).unwrap_or(0),
            "seized": counts.get("seized").and_then(|value| value.as_i64()).unwrap_or(0),
            "by_good": by_good,
        })
    };

    for fact in log.iter() {
        let kernel::FactPayload::Declared(declared) = fact.payload() else {
            continue;
        };
        let fields = &declared.fields;
        match declared.fact.name.as_str() {
            "market.flows.applied" => {
                if let (
                    Some(station),
                    Some(good),
                    Some(opening_stock),
                    Some(produced),
                    Some(demanded),
                    Some(consumed),
                    Some(price),
                ) = (
                    field!(fields, "station"),
                    field!(fields, "good"),
                    field!(fields, "opening_stock"),
                    field!(fields, "produced"),
                    field!(fields, "demanded"),
                    field!(fields, "consumed"),
                    field!(fields, "price"),
                ) {
                    market.push(serde_json::json!({
                        "tick": fact.tick(),
                        "station": station,
                        "good": good,
                        "opening_stock": opening_stock,
                        "stock": opening_stock.saturating_add(produced).saturating_sub(consumed),
                        "produced": produced,
                        "demand": demanded,
                        "consumed": consumed,
                        "price": price,
                    }));
                }
            }
            "delivery.contract.declared" => {
                if let Some(contract) = field!(fields, "contract") {
                    let detail = contract_detail(&mut contract_diagnostics, contract);
                    detail.insert("contract".into(), serde_json::json!(contract));
                    for name in [
                        "offer_station",
                        "destination",
                        "good",
                        "quantity",
                        "payment",
                    ] {
                        if let Some(value) = field!(fields, name) {
                            detail.insert(name.into(), serde_json::json!(value));
                        }
                    }
                    detail.insert("status".into(), serde_json::json!("available"));
                    set_contract_status(&mut contracts, contract, "available");
                    if let Some(good) = field!(fields, "good") {
                        contract_goods.push((contract, good));
                    }
                    contract_history.push(serde_json::json!({
                        "tick": fact.tick(),
                        "counts": snapshot_contracts(&contracts, &contract_goods),
                    }));
                }
            }
            "delivery.contract.scheduled" | "delivery.contract.published" => {
                if let Some(contract) = field!(fields, "contract") {
                    let detail = contract_detail(&mut contract_diagnostics, contract);
                    detail.insert("contract".into(), serde_json::json!(contract));
                    for name in ["published_at", "acceptance_deadline", "expires_at"] {
                        if let Some(value) = field!(fields, name) {
                            detail.insert(name.into(), serde_json::json!(value));
                        }
                    }
                }
            }
            "delivery.contract.candidate.available" => {
                if let Some(contract) = field!(fields, "contract") {
                    let detail = contract_detail(&mut contract_diagnostics, contract);
                    detail.insert("contract".into(), serde_json::json!(contract));
                    let candidates = detail
                        .entry("candidate_count")
                        .or_insert_with(|| serde_json::json!(0));
                    if let Some(count) = candidates.as_i64() {
                        *candidates = serde_json::json!(count.saturating_add(1));
                    }
                    let vessels = detail
                        .entry("candidate_vessels")
                        .or_insert_with(|| serde_json::json!([]));
                    if let (Some(values), Some(vessel)) =
                        (vessels.as_array_mut(), field!(fields, "ship"))
                        && !values.iter().any(|value| value.as_i64() == Some(vessel))
                    {
                        values.push(serde_json::json!(vessel));
                    }
                }
            }
            "delivery.contract.acceptance.due" => {
                if let Some(contract) = field!(fields, "contract") {
                    let detail = contract_detail(&mut contract_diagnostics, contract);
                    detail.insert("contract".into(), serde_json::json!(contract));
                    let attempts = detail
                        .entry("attempts")
                        .or_insert_with(|| serde_json::json!([]));
                    if let Some(values) = attempts.as_array_mut() {
                        values.push(serde_json::json!(fact.tick()));
                    }
                }
            }
            "delivery.contract.attribution.deferred" => {
                if let Some(contract) = field!(fields, "contract") {
                    let detail = contract_detail(&mut contract_diagnostics, contract);
                    detail.insert("contract".into(), serde_json::json!(contract));
                    let refusals = detail
                        .entry("attribution_refusals")
                        .or_insert_with(|| serde_json::json!([]));
                    if let Some(values) = refusals.as_array_mut() {
                        values.push(serde_json::json!({
                            "tick": fact.tick(),
                            "reason": field!(fields, "reason"),
                            "next_attempt_at": field!(fields, "next_attempt_at"),
                        }));
                    }
                }
            }
            "delivery.contract.publication.deferred" => {
                publication_refusals.push(serde_json::json!({
                    "tick": fact.tick(),
                    "destination": field!(fields, "destination"),
                    "good": field!(fields, "good"),
                    "reason": field!(fields, "reason"),
                }));
            }
            "delivery.contract.accepted" => {
                if let (Some(contract), Some(ship)) =
                    (field!(fields, "contract"), field!(fields, "ship"))
                {
                    let detail = contract_detail(&mut contract_diagnostics, contract);
                    detail.insert("contract".into(), serde_json::json!(contract));
                    detail.insert("status".into(), serde_json::json!("attributed"));
                    set_contract_status(&mut contracts, contract, "attributed");
                    contract_ships.push((ship, contract));
                    contract_history.push(serde_json::json!({
                        "tick": fact.tick(),
                        "counts": snapshot_contracts(&contracts, &contract_goods),
                    }));
                }
            }
            "vessel.destination.programmed" => {
                if let Some(ship) = field!(fields, "vessel_id")
                    && let Some(contract) = contract_ships
                        .iter()
                        .find(|(id, _)| *id == ship)
                        .map(|(_, contract)| *contract)
                {
                    set_contract_status(&mut contracts, contract, "transit");
                    contract_history.push(serde_json::json!({
                        "tick": fact.tick(),
                        "counts": snapshot_contracts(&contracts, &contract_goods),
                    }));
                }
            }
            "delivery.contract.completed" => {
                if let Some(contract) = field!(fields, "contract") {
                    let detail = contract_detail(&mut contract_diagnostics, contract);
                    detail.insert("contract".into(), serde_json::json!(contract));
                    detail.insert("status".into(), serde_json::json!("delivered"));
                    set_contract_status(&mut contracts, contract, "delivered");
                    contract_history.push(serde_json::json!({
                        "tick": fact.tick(),
                        "counts": snapshot_contracts(&contracts, &contract_goods),
                    }));
                }
            }
            "delivery.contract.expired" => {
                if let Some(contract) = field!(fields, "contract") {
                    let detail = contract_detail(&mut contract_diagnostics, contract);
                    detail.insert("contract".into(), serde_json::json!(contract));
                    detail.insert("status".into(), serde_json::json!("expired"));
                    set_contract_status(&mut contracts, contract, "expired");
                    contract_history.push(serde_json::json!({
                        "tick": fact.tick(),
                        "counts": snapshot_contracts(&contracts, &contract_goods),
                    }));
                }
            }
            "delivery.contract.failed" => {
                if let Some(contract) = field!(fields, "contract") {
                    let detail = contract_detail(&mut contract_diagnostics, contract);
                    detail.insert("contract".into(), serde_json::json!(contract));
                    detail.insert("status".into(), serde_json::json!("failed"));
                    set_contract_status(&mut contracts, contract, "failed");
                    contract_history.push(serde_json::json!({
                        "tick": fact.tick(),
                        "counts": snapshot_contracts(&contracts, &contract_goods),
                    }));
                }
            }
            "delivery.cargo.seized" => {
                if let Some(contract) = field!(fields, "contract") {
                    let detail = contract_detail(&mut contract_diagnostics, contract);
                    detail.insert("contract".into(), serde_json::json!(contract));
                    detail.insert("status".into(), serde_json::json!("seized"));
                    set_contract_status(&mut contracts, contract, "seized");
                    contract_history.push(serde_json::json!({
                        "tick": fact.tick(),
                        "counts": snapshot_contracts(&contracts, &contract_goods),
                    }));
                }
            }
            _ => {}
        }
    }

    serde_json::json!({
        "market": market,
        "contracts": contract_history,
        "contract_diagnostics": contract_diagnostics
            .into_iter()
            .map(|(_, detail)| serde_json::Value::Object(detail))
            .collect::<Vec<_>>(),
        "publication_refusals": publication_refusals,
    })
}

fn observatory_time(world: &World, tick: u64) -> serde_json::Value {
    let world_ms = tick.saturating_mul(world.time.region_tick_ms);
    let world_minutes = world_ms / 60_000;
    let world_days = world_minutes / 1_440;
    let world_hours = (world_minutes % 1_440) / 60;
    let world_remainder_minutes = world_minutes % 60;
    let real_ms_per_tick = world.time.region_tick_ms / world.time.k.max(1);
    serde_json::json!({
        "tick": tick,
        "world_time_ms": world_ms,
        "world_time_days": world_days,
        "world_time_hours": world_hours,
        "world_time_minutes": world_remainder_minutes,
        "time_scale": world.time.k,
        "world_ms_per_tick": world.time.region_tick_ms,
        "real_ms_per_tick": real_ms_per_tick,
        "real_seconds_per_tick": format!("{}.{}", real_ms_per_tick / 1000, (real_ms_per_tick % 1000) / 100),
    })
}

/// Versions and formats this server speaks.
pub const SUPPORTED_VERSIONS: [u32; 1] = [protocol::message::VERSION];
pub const SUPPORTED_FORMATS: [&str; 1] = ["json"];
/// Default lifetime of a challenge, in milliseconds of server clock.
pub const CHALLENGE_TTL_MS: u64 = 30_000;

/// Shared by every connection: what does not belong to one connection.
pub struct Server {
    enrolments: RwLock<Enrollments>,
    clock: Arc<dyn Clock>,
    // Several connection tasks draw randomness: the generator is behind a lock.
    entropy: Mutex<Box<dyn Entropy>>,
    challenge_ttl_ms: u64,
    // `None`: the S1 server, which hands verified messages to its caller.
    world: Option<World>,
    /// The last tick the advance task reached once caught up: what the sessions send their
    /// radar image at (specs/noyau/radar-de-bord.md, section 3.3).
    ticks: watch::Sender<u64>,
    paused: AtomicBool,
    signals: broadcast::Sender<Emitted>,
}

impl Server {
    /// Enables ephemeral route diagnostics only when the local runner explicitly requests them.
    pub fn enable_local_route_diagnostics(&self) {
        if let Some(world) = &self.world {
            world
                .route_diagnostics_enabled
                .store(true, Ordering::Relaxed);
        }
    }

    pub fn new(
        enrolments: Enrollments,
        clock: Arc<dyn Clock>,
        entropy: Box<dyn Entropy>,
    ) -> Arc<Server> {
        Self::new_with_challenge_ttl_ms(enrolments, clock, entropy, CHALLENGE_TTL_MS)
    }

    pub fn new_with_challenge_ttl_ms(
        enrolments: Enrollments,
        clock: Arc<dyn Clock>,
        entropy: Box<dyn Entropy>,
        challenge_ttl_ms: u64,
    ) -> Arc<Server> {
        Arc::new(Server {
            enrolments: RwLock::new(enrolments),
            clock,
            entropy: Mutex::new(entropy),
            challenge_ttl_ms,
            world: None,
            ticks: watch::Sender::new(0),
            paused: AtomicBool::new(false),
            signals: broadcast::Sender::new(crate::signals::BACKLOG),
        })
    }

    /// A server over a world: verified messages are answered with views and refusals.
    pub fn with_world(
        enrolments: Enrollments,
        clock: Arc<dyn Clock>,
        entropy: Box<dyn Entropy>,
        world: Box<dyn WorldPort>,
        time: WorldTime,
    ) -> Arc<Server> {
        Self::with_world_and_observer(enrolments, clock, entropy, world, time)
    }

    /// A server over a world with an optional loopback-only privileged observer.
    pub fn with_world_and_observer(
        enrolments: Enrollments,
        clock: Arc<dyn Clock>,
        entropy: Box<dyn Entropy>,
        world: Box<dyn WorldPort>,
        time: WorldTime,
    ) -> Arc<Server> {
        Self::with_restored_world(enrolments, clock, entropy, world, time, None, 0)
    }

    /// Starts a previously saved run at its reached tick.
    pub fn with_restored_world(
        enrolments: Enrollments,
        clock: Arc<dyn Clock>,
        entropy: Box<dyn Entropy>,
        world: Box<dyn WorldPort>,
        time: WorldTime,
        persistence: Option<Store>,
        reached: u64,
    ) -> Arc<Server> {
        Self::with_restored_world_and_layouts(
            enrolments,
            clock,
            entropy,
            world,
            time,
            persistence,
            reached,
            None,
            world::item_looks::ItemLooks::default(),
        )
    }

    /// Starts a saved world with the generator data used on the first visit to a port.
    #[allow(clippy::too_many_arguments)]
    pub fn with_restored_world_and_layouts(
        enrolments: Enrollments,
        clock: Arc<dyn Clock>,
        entropy: Box<dyn Entropy>,
        world: Box<dyn WorldPort>,
        time: WorldTime,
        persistence: Option<Store>,
        reached: u64,
        layouts: Option<crate::place_layouts::PlaceLayouts>,
        items: world::item_looks::ItemLooks,
    ) -> Arc<Server> {
        Arc::new(Server {
            enrolments: RwLock::new(enrolments),
            clock,
            entropy: Mutex::new(entropy),
            challenge_ttl_ms: CHALLENGE_TTL_MS,
            world: Some(World {
                sky: world.sky(),
                orbits: world.orbits(),
                docks: world
                    .docks()
                    .into_iter()
                    .map(|dock| protocol::message::SkyDock {
                        latitude_ndeg: layouts.as_ref().and_then(|l| l.latitude_ndeg(&dock.name)),
                        ..dock
                    })
                    .collect(),
                port: Mutex::new(world),
                interactive_changed: Notify::new(),
                route_diagnostics_enabled: AtomicBool::new(false),
                route_cache: Mutex::new(std::collections::BTreeMap::new()),
                layouts,
                items,
                speech: crate::speech::Memories::default(),
                time,
                reached: AtomicU64::new(reached),
                attendance: crate::attendance::Attendance::default(),
                persistence,
                persistence_failure: Mutex::new(None),
            }),
            ticks: watch::Sender::new(reached),
            paused: AtomicBool::new(false),
            signals: broadcast::Sender::new(crate::signals::BACKLOG),
        })
    }

    /// A new connection, in the state "waiting for the hello".
    pub fn connect(self: &Arc<Self>) -> Connection {
        Connection {
            server: Arc::clone(self),
            state: State::AwaitingHello,
            present: None,
        }
    }

    pub(crate) fn world(&self) -> Option<&World> {
        self.world.as_ref()
    }

    /// Lets in the devices whose keys `invited` holds, in place of those invited before.
    pub(crate) fn invite(&self, invited: crate::enrollment::InvitedKeys) {
        self.enrolments
            .write()
            .expect("enrolments lock")
            .invite(invited);
    }

    pub(crate) fn clock(&self) -> &Arc<dyn Clock> {
        &self.clock
    }

    pub fn subscribe_signals(&self) -> broadcast::Receiver<Emitted> {
        self.signals.subscribe()
    }

    /// The ticks reached once caught up; a session reads only the last one.
    pub fn subscribe_ticks(&self) -> watch::Receiver<u64> {
        self.ticks.subscribe()
    }

    pub(crate) fn reached_tick(&self, tick: u64) {
        self.ticks.send_replace(tick);
    }

    /// The conversion of server time into world time, for a server over a world.
    pub fn world_time(&self) -> Option<WorldTime> {
        self.world.as_ref().map(|w| w.time)
    }

    pub fn current_tick(&self) -> Option<u64> {
        self.world
            .as_ref()
            .map(|world| world.reached.load(Ordering::SeqCst))
    }

    /// Independent projection clock. Repeated publications can carry the same business tick
    /// while the physical trajectory advances continuously between ticks.
    pub fn projection_time(&self) -> Option<(u64, u64)> {
        let world = self.world.as_ref()?;
        let world_ms = world.time.simulation_ms(self.clock.now_ms())?;
        let reached = world.reached.load(Ordering::SeqCst);
        Some((
            reached,
            world_ms.max(reached.saturating_mul(world.time.region_tick_ms)),
        ))
    }

    pub fn observatory_paused(&self) -> bool {
        self.paused.load(Ordering::SeqCst)
    }

    pub fn observatory_set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::SeqCst);
        if let Some(world) = &self.world {
            world.interactive_changed.notify_one();
        }
    }

    pub fn observatory_advance(&self, ticks: u64) -> Result<u64, String> {
        let world = self.world.as_ref().ok_or("world.unavailable".to_owned())?;
        let current = world.reached.load(Ordering::SeqCst);
        let target = current.saturating_add(ticks);
        self.observatory_advance_to(target)
    }

    pub fn observatory_advance_to(&self, target: u64) -> Result<u64, String> {
        let world = self.world.as_ref().ok_or("world.unavailable".to_owned())?;
        let current = world.reached.load(Ordering::SeqCst);
        if target < current {
            return Err("world.time_target_before_current".to_owned());
        }
        let mut port = world.port.lock().map_err(|_| "world.locked".to_owned())?;
        port.advance_to(target)?;
        port.advance_port_police(target, world.time)?;
        world.settle(&mut **port, target);
        world.persist(&**port, None)?;
        world.reached.store(target, Ordering::SeqCst);
        self.reached_tick(target);
        Ok(target)
    }

    pub fn save_clean_tick(&self) -> Result<(), String> {
        let Some(world) = &self.world else {
            return Ok(());
        };
        if !self.observatory_paused() {
            while !self.advance_step()?.caught_up {}
        }
        let port = world.port.lock().map_err(|_| "world.locked".to_owned())?;
        let last_fact = port
            .fact_log()
            .and_then(|log| log.facts().last())
            .map_or(0, |fact| fact.tick());
        let reached = world.reached.load(Ordering::SeqCst).max(last_fact);
        if let Some(store) = &world.persistence {
            let log = port.fact_log().ok_or("world.persistence_no_factlog")?;
            let world_ms = world
                .time
                .simulation_ms(self.clock.now_ms())
                .ok_or("world.time_overflow")?
                .max(reached.saturating_mul(world.time.region_tick_ms))
                .min(
                    reached
                        .saturating_add(1)
                        .saturating_mul(world.time.region_tick_ms)
                        .saturating_sub(1),
                );
            store
                .save_at(log, Some(reached), Some(world_ms))
                .inspect_err(|error| {
                    *world.persistence_failure.lock().expect("persistence lock") =
                        Some(error.clone());
                })
        } else {
            Ok(())
        }
    }

    /// JSON-ready read-only projection for the local web observatory.
    pub fn observatory_snapshot(&self) -> Option<serde_json::Value> {
        let world = self.world.as_ref()?;
        let port = world.port.lock().ok()?;
        let tick = world.reached.load(Ordering::SeqCst);
        let stations = port
            .stations()
            .into_iter()
            .map(|(id, name)| serde_json::json!({"id": id.0, "name": name}))
            .collect::<Vec<_>>();
        let history = observatory_history(port.fact_log());
        Some(serde_json::json!({
            "tick": tick,
            "time": observatory_time(world, tick),
            "region": "r1",
            "paused": self.observatory_paused(),
            "stations": stations,
            "projections": stations
                .iter()
                .filter_map(|station| {
                    let id = station.get("id")?.as_u64()?;
                    let projection = port
                        .macroscopic_projection_at_place(kernel::EntityId(id))
                        .ok()?;
                    Some(serde_json::json!({
                        "place": projection.place.0,
                        "market": projection.market,
                        "population": projection.population,
                        "residents": projection.residents,
                        "authority": projection.authority,
                        "delivery": projection.delivery,
                        "situations": projection.situations,
                    }))
                })
                .collect::<Vec<_>>(),
            "events": port
                .fact_log()
                .into_iter()
                .flat_map(|log| log.iter().rev().take(100))
                .map(|fact| {
                    serde_json::json!({
                        "id": fact.id(),
                        "tick": fact.tick(),
                        "type": fact.fact_type(),
                        "executor": fact.executor().map(|id| id.0),
                        "payload": format!("{:?}", fact.payload()),
                    })
                })
                .collect::<Vec<_>>(),
            "economic_events": port
                .fact_log()
                .into_iter()
                .flat_map(|log| log.iter().rev())
                .filter(|fact| {
                    let kind = fact.fact_type();
                    kind.starts_with("market.")
                        || kind.starts_with("supply.")
                        || kind.starts_with("delivery.")
                        || kind.starts_with("cargo.")
                        || kind.starts_with("vessel.")
                        || kind.starts_with("industry.")
                })
                .take(200)
                .map(|fact| {
                    serde_json::json!({
                        "id": fact.id(),
                        "tick": fact.tick(),
                        "type": fact.fact_type(),
                        "executor": fact.executor().map(|id| id.0),
                        "payload": match fact.payload() {
                            kernel::FactPayload::Declared(declared) => serde_json::json!({
                                "fact": declared.fact.name,
                                "fields": declared.fields,
                            }),
                            payload => serde_json::json!(format!("{payload:?}")),
                        },
                    })
                })
                .collect::<Vec<_>>(),
            "history": history,
        }))
    }

    pub fn observatory_station(&self, place: kernel::EntityId) -> Option<serde_json::Value> {
        let world = self.world.as_ref()?;
        let port = world.port.lock().ok()?;
        let name = port
            .stations()
            .into_iter()
            .find(|(id, _)| *id == place)
            .map(|(_, name)| name)?;
        let projection = port.macroscopic_projection_at_place(place).ok()?;
        let time = observatory_time(world, projection.tick);
        let history = observatory_history(port.fact_log());
        let market_history = history["market"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|point| point["station"].as_i64() == Some(place.0 as i64))
            .cloned()
            .collect::<Vec<_>>();
        Some(serde_json::json!({
            "tick": projection.tick,
            "time": time,
            "place": projection.place.0,
            "name": name,
            "residents": projection.residents,
            "authority": projection.authority,
            "market": projection.market,
            "population": projection.population,
            "delivery": projection.delivery,
            "situations": projection.situations,
            "history": {
                "market": market_history,
                "contract_diagnostics": history["contract_diagnostics"],
                "publication_refusals": history["publication_refusals"],
            },
            "economic_events": port
                .fact_log()
                .into_iter()
                .flat_map(|log| log.iter().rev())
                .filter(|fact| {
                    let kind = fact.fact_type();
                    kind.starts_with("market.")
                        || kind.starts_with("supply.")
                        || kind.starts_with("delivery.")
                        || kind.starts_with("cargo.")
                        || kind.starts_with("vessel.")
                        || kind.starts_with("industry.")
                })
                .take(100)
                .map(|fact| {
                    serde_json::json!({
                        "id": fact.id(),
                        "tick": fact.tick(),
                        "type": fact.fact_type(),
                        "executor": fact.executor().map(|id| id.0),
                        "payload": match fact.payload() {
                            kernel::FactPayload::Declared(declared) => serde_json::json!({
                                "fact": declared.fact.name,
                                "fields": declared.fields,
                            }),
                            payload => serde_json::json!(format!("{payload:?}")),
                        },
                    })
                })
                .collect::<Vec<_>>(),
        }))
    }

    fn random_b64(&self, bytes: usize) -> String {
        let mut buf = vec![0u8; bytes];
        self.entropy.lock().expect("entropy lock").fill(&mut buf);
        URL_SAFE_NO_PAD.encode(buf)
    }
}

/// A message that passed every check of this layer, with the account it came from. The account
/// stays inside the server, but as the name of the character of a user (`Server::recognise`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verified {
    pub account: String,
    pub message: Signed,
}

/// What the connection asks its driver to do after one received message.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Reply {
    pub send: Option<ServerMessage>,
    pub close: bool,
    pub verified: Option<Verified>,
}

impl Reply {
    fn refuse(reason: &str, close: bool) -> Reply {
        Reply {
            send: Some(ServerMessage::Refusal {
                request: None,
                reason: reason.to_owned(),
            }),
            close,
            verified: None,
        }
    }
}

struct Pending {
    version: u32,
    session: String,
    challenge: String,
    issued_ms: u64,
    hello: Hello,
    account: String,
}

struct Open {
    version: u32,
    session: String,
    device: String,
    account: String,
    last_counter: u64,
}

enum State {
    AwaitingHello,
    AwaitingAuth(Box<Pending>),
    Open(Open),
    Closed,
}

pub struct Connection {
    server: Arc<Server>,
    state: State,
    /// The character this session keeps there (`specs/noyau/survie-du-personnage.md`).
    present: Option<kernel::EntityId>,
}

impl Drop for Connection {
    fn drop(&mut self) {
        if let (Some(character), Some(world)) = (self.present, self.server.world.as_ref()) {
            world.leave(character);
        }
    }
}

/// What decides whether the port a connection was sent is still the right one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortKey {
    pub station: kernel::EntityId,
    pub dock: u32,
    pub owned_vessels: Vec<protocol::message::OwnedVessel>,
    pub equipment_offers: Vec<protocol::message::EquipmentOffer>,
}

impl Connection {
    /// Where the player's vessel is moored and which vessels it owns there, if it is at a world
    /// establishment. The network driver uses this cheap key to send a large plan only when it
    /// changes.
    pub fn port_key(&self) -> Option<PortKey> {
        let (State::Open(open), Some(world)) = (&self.state, self.server.world.as_ref()) else {
            return None;
        };
        let port = world.port.lock().ok()?;
        let character = port.controlled_character(&open.account)?;
        let vessel = port.vessel_view(character).ok()?.vessel;
        let kernel::VesselState::Moored { station } = port.vessel_state(character)? else {
            return None;
        };
        Some(PortKey {
            station,
            dock: port.dock_of(vessel)?,
            owned_vessels: port
                .vessels_owned_at(character, station)
                .into_iter()
                .map(|owned| protocol::message::OwnedVessel {
                    vessel: owned.vessel.0,
                    name: owned.name,
                    vessel_class: owned.vessel_class,
                    dock: owned.dock,
                    commanded: owned.vessel == vessel,
                })
                .collect(),
            equipment_offers: port
                .equipment_offers_at(character, station)
                .into_iter()
                .map(|sold| protocol::message::EquipmentOffer {
                    offer: sold.offer,
                    shop: sold.shop,
                    designation: sold.designation,
                    parts: sold.parts,
                    price_credits: sold.price_credits,
                    fitting_ms: u64::from(sold.fitting_ticks)
                        .saturating_mul(world.time.region_tick_ms),
                    changes: sold
                        .changes
                        .into_iter()
                        .map(|change| protocol::message::PropertyChange {
                            designation: change.designation,
                            unit: change.unit,
                            before: change.before,
                            after: change.after,
                        })
                        .collect(),
                })
                .collect(),
        })
    }

    /// The effective plan at the dock. Its first request writes a materialization fact and
    /// persists it before the plan is sent; later requests use the recorded content.
    pub fn port_layout(&self, tick: u64) -> Result<Option<ServerMessage>, String> {
        let Some(PortKey {
            station,
            dock,
            owned_vessels,
            equipment_offers,
        }) = self.port_key()
        else {
            return Ok(None);
        };
        let Some(world) = &self.server.world else {
            return Ok(None);
        };
        let mut port = world.port.lock().map_err(|_| "world.locked")?;
        let Some(json) = world.layout_for_place(&mut **port, tick, station)? else {
            return Ok(None);
        };
        let layout = serde_json::from_str(&json).map_err(|_| "places.invalid_recorded_layout")?;
        let shops = port
            .personal_item_offers()
            .into_iter()
            .map(|(offer, sold)| {
                let look = world.items.of(sold.item_type.0);
                protocol::message::ShopOffer {
                    offer,
                    shop: sold.shop,
                    designation: look.designation,
                    sprite: look.sprite,
                    price_credits: sold.price_credits,
                }
            })
            .collect();
        let vessel_offers = port
            .vessel_offers()
            .into_iter()
            .map(|sold| protocol::message::VesselOffer {
                offer: sold.offer,
                shop: sold.shop,
                vessel_class: sold.vessel_class,
                length_m: sold.hull[0],
                price_credits: sold.price_credits,
            })
            .collect();
        Ok(Some(ServerMessage::PortLayout {
            tick,
            dock,
            layout,
            shops,
            vessel_offers,
            equipment_offers,
            owned_vessels,
        }))
    }

    pub fn receive(&mut self, text: &str) -> Reply {
        self.receive_with_logs(text, crate::logging::Logs::default())
    }

    pub(crate) fn receive_with_logs(&mut self, text: &str, logs: crate::logging::Logs) -> Reply {
        // `mem::replace` takes the state out: the challenge in `Pending` is consumed by value,
        // so it cannot be used twice, whatever the outcome.
        let reply = match std::mem::replace(&mut self.state, State::Closed) {
            State::AwaitingHello => self.on_hello(text),
            State::AwaitingAuth(pending) => self.on_auth(*pending, text),
            State::Open(open) => self.on_frame(open, text, logs),
            State::Closed => Reply {
                send: None,
                close: true,
                verified: None,
            },
        };
        // An account may take its character long after its session opened.
        if let (None, State::Open(open), Some(world)) =
            (self.present, &self.state, self.server.world.as_ref())
        {
            self.present = world.arrive(&open.account);
        }
        reply
    }

    /// The radar image of the character of an open session at `tick`, computed under the world
    /// lock; nothing for a session not open or a server without a world.
    pub fn radar(&self, tick: u64) -> Option<ServerMessage> {
        let world = self.server.world.as_ref()?;
        self.radar_at(tick, tick.saturating_mul(world.time.region_tick_ms))
    }

    pub fn radar_at(&self, tick: u64, world_ms: u64) -> Option<ServerMessage> {
        let (State::Open(open), Some(world)) = (&self.state, self.server.world.as_ref()) else {
            return None;
        };
        let port = world.port.lock().expect("world lock");
        let character = port.controlled_character(&open.account)?;
        let time_ms = i64::try_from(world_ms).ok()?;
        let (state, blips) = match port.radar(character, time_ms) {
            kernel::RadarImage::Unavailable => (RadarState::Unavailable, Vec::new()),
            kernel::RadarImage::Off => (RadarState::Off, Vec::new()),
            kernel::RadarImage::On { blips } => (
                RadarState::On,
                blips
                    .into_iter()
                    .map(|b| RadarBlip {
                        dx_m: b.dx_m,
                        dy_m: b.dy_m,
                        vessel_class: b.vessel_class,
                        registration: b.registration,
                        band: b.band,
                    })
                    .collect(),
            ),
        };
        Some(ServerMessage::Radar { tick, state, blips })
    }

    /// The bodies of the sky and the pace of world time (specs/noyau/vue-pilote.md, section
    /// 3.2), sent once the session is open; nothing before, or without a world.
    pub fn sky(&self) -> Option<ServerMessage> {
        let (State::Open(_), Some(world)) = (&self.state, self.server.world.as_ref()) else {
            return None;
        };
        Some(ServerMessage::Sky {
            time_rate: world.time.k,
            bodies: world.sky.clone(),
            docks: world.docks.clone(),
            orbits: world.orbits.clone(),
        })
    }

    /// The pilot's image of the character of an open session at `tick`
    /// (specs/noyau/vue-pilote.md, section 3.3); `None` before the session is open.
    pub fn pilot(&self, tick: u64) -> Option<ServerMessage> {
        let world = self.server.world.as_ref()?;
        self.pilot_at(tick, tick.saturating_mul(world.time.region_tick_ms))
    }

    pub fn pilot_at(&self, tick: u64, world_ms: u64) -> Option<ServerMessage> {
        let (State::Open(open), Some(world)) = (&self.state, self.server.world.as_ref()) else {
            return None;
        };
        let port = world.port.lock().expect("world lock");
        let character = port.controlled_character(&open.account)?;
        let time_ms = i64::try_from(world_ms).ok()?;
        let decimals = port.credit_unit().map_or(0, |(_, decimals)| decimals);
        let unavailable = ServerMessage::Pilot {
            tick,
            state: PilotState::Unavailable,
            time_ms: None,
            frame: None,
            x_m: None,
            y_m: None,
            velocity_mm_s: None,
            flight: None,
            vessel: None,
            ground_ms: None,
            establishments: Vec::new(),
        };
        let kernel::PilotView::On(image) = port.pilot_view(character, time_ms) else {
            return Some(unavailable);
        };
        let route_decisions = if world.route_diagnostics_enabled.load(Ordering::Relaxed) {
            image.flight.as_ref().and_then(|flight| {
                let key = (character.0, flight.departure_ms);
                let mut cache = world.route_cache.lock().expect("route cache lock");
                if !cache.contains_key(&key) {
                    cache.retain(|(owner, _), _| *owner != character.0);
                    cache.insert(key, port.pilot_route_decisions(character, time_ms));
                }
                cache.get(&key).cloned().flatten().map(|decisions| {
                    decisions
                        .into_iter()
                        .map(route_decision)
                        .collect::<Vec<_>>()
                })
            })
        } else {
            None
        };
        Some(ServerMessage::Pilot {
            tick,
            state: PilotState::On,
            time_ms: Some(time_ms),
            frame: image.frame,
            x_m: Some(image.position.x_m),
            y_m: Some(image.position.y_m),
            velocity_mm_s: Some([image.velocity_mm_s.0, image.velocity_mm_s.1]),
            flight: image.flight.map(|flight| {
                let mut projected = pilot_flight(flight);
                projected.route_decisions = route_decisions;
                Box::new(projected)
            }),
            ground_ms: image.ground_ms,
            establishments: image
                .establishments
                .into_iter()
                .map(|place| PilotEstablishment {
                    name: place.name,
                    inhabitants: place.inhabitants,
                    docks: place.docks,
                    stocks: place
                        .stocks
                        .into_iter()
                        .map(|(good, stock_kg)| PilotStock { good, stock_kg })
                        .collect(),
                })
                .collect(),
            vessel: image.vessel.map(|v| PilotVessel {
                links: v.links.into_iter().map(vessel_link).collect(),
                refuel: v.refuel.map(|view| refuel(view, decimals)),
                name: v.name,
                class: v.class,
                fuel_kg: v.fuel,
                tank_capacity_kg: v.tank_capacity,
                fuel_flow_g_s: v.fuel_flow,
                berth: v.berth,
                holding: v.holding,
                max_acceleration_mm_s2: v.max_acceleration,
                jump_reserve_m: v.jump_reserve,
                jump_reserve_capacity_m: v.jump_reserve_capacity,
                jump_hold: v.jump_hold.map(String::from),
                destination: v.destination.map(pilot_destination),
                jump: v.jump.map(|j| protocol::message::PilotJump {
                    started_ms: j.started_ms,
                    emerges_ms: j.emerges_ms,
                    to: j.to,
                }),
                orbit: v.orbit.map(pilot_orbit),
                circle: v.circle.map(pilot_circle),
                propulsion: v
                    .propulsion
                    .into_iter()
                    .map(|engine| protocol::message::PropulsionEngine {
                        engine: engine.engine,
                        designation: engine.designation,
                        levels: engine
                            .levels
                            .into_iter()
                            .map(|level| protocol::message::PropulsionLevel {
                                key: level.key,
                                order: level.order,
                                setpoint: level.setpoint,
                            })
                            .collect(),
                    })
                    .collect(),
                containers: v
                    .containers
                    .into_iter()
                    .map(|c| PilotContainer {
                        id: c.id,
                        quantity_kg: c.quantity,
                        capacity_kg: c.capacity,
                        good: c.good,
                        recipient: c.recipient,
                        contract: None,
                        sender: None,
                        destination: None,
                        due_tick: None,
                        slot: 0,
                        locked: false,
                    })
                    .collect(),
                modules: v
                    .modules
                    .into_iter()
                    .map(|(designation, count)| PilotModule { designation, count })
                    .collect(),
            }),
        })
    }

    /// The vessel systems image at a tick. Unlike `pilot`, it remains available while the
    /// character is in any room aboard the vessel (specs/noyau/acces-aux-systemes-et-panneaux.md).
    pub fn systems(&self, tick: u64) -> Option<ServerMessage> {
        let world = self.server.world.as_ref()?;
        self.systems_at(tick, tick.saturating_mul(world.time.region_tick_ms))
    }

    pub fn systems_at(&self, tick: u64, world_ms: u64) -> Option<ServerMessage> {
        let (State::Open(open), Some(world)) = (&self.state, self.server.world.as_ref()) else {
            return None;
        };
        let port = world.port.lock().expect("world lock");
        let character = port.controlled_character(&open.account)?;
        if matches!(port.room_of(character), kernel::RoomOf::NotAboard) {
            return None;
        }
        let time_ms = i64::try_from(world_ms).ok()?;
        let decimals = port.credit_unit().map_or(0, |(_, decimals)| decimals);
        let (radar, blips) = match port.radar(character, time_ms) {
            kernel::RadarImage::On { blips } => (
                RadarState::On,
                blips
                    .into_iter()
                    .map(|b| RadarBlip {
                        dx_m: b.dx_m,
                        dy_m: b.dy_m,
                        vessel_class: b.vessel_class,
                        registration: b.registration,
                        band: b.band,
                    })
                    .collect(),
            ),
            kernel::RadarImage::Off => (RadarState::Off, Vec::new()),
            kernel::RadarImage::Unavailable => (RadarState::Unavailable, Vec::new()),
        };
        let kernel::PilotView::On(image) = port.systems_view(character, time_ms) else {
            return Some(ServerMessage::Systems {
                tick,
                state: PilotState::Unavailable,
                time_ms: None,
                frame: None,
                x_m: None,
                y_m: None,
                velocity_mm_s: None,
                flight: None,
                vessel: None,
                radar,
                blips,
            });
        };
        Some(ServerMessage::Systems {
            tick,
            state: PilotState::On,
            time_ms: Some(time_ms),
            frame: image.frame,
            x_m: Some(image.position.x_m),
            y_m: Some(image.position.y_m),
            velocity_mm_s: Some([image.velocity_mm_s.0, image.velocity_mm_s.1]),
            flight: image.flight.map(pilot_flight).map(Box::new),
            vessel: image.vessel.map(|v| PilotVessel {
                links: v.links.into_iter().map(vessel_link).collect(),
                refuel: v.refuel.map(|view| refuel(view, decimals)),
                name: v.name,
                class: v.class,
                fuel_kg: v.fuel,
                tank_capacity_kg: v.tank_capacity,
                fuel_flow_g_s: v.fuel_flow,
                berth: v.berth,
                holding: v.holding,
                max_acceleration_mm_s2: v.max_acceleration,
                jump_reserve_m: v.jump_reserve,
                jump_reserve_capacity_m: v.jump_reserve_capacity,
                jump_hold: v.jump_hold.map(String::from),
                destination: v.destination.map(pilot_destination),
                jump: v.jump.map(|j| protocol::message::PilotJump {
                    started_ms: j.started_ms,
                    emerges_ms: j.emerges_ms,
                    to: j.to,
                }),
                orbit: v.orbit.map(pilot_orbit),
                circle: v.circle.map(pilot_circle),
                propulsion: v
                    .propulsion
                    .into_iter()
                    .map(|engine| protocol::message::PropulsionEngine {
                        engine: engine.engine,
                        designation: engine.designation,
                        levels: engine
                            .levels
                            .into_iter()
                            .map(|level| protocol::message::PropulsionLevel {
                                key: level.key,
                                order: level.order,
                                setpoint: level.setpoint,
                            })
                            .collect(),
                    })
                    .collect(),
                containers: v
                    .containers
                    .into_iter()
                    .map(|c| PilotContainer {
                        id: c.id,
                        quantity_kg: c.quantity,
                        capacity_kg: c.capacity,
                        good: c.good,
                        recipient: c.recipient,
                        contract: None,
                        sender: None,
                        destination: None,
                        due_tick: None,
                        slot: 0,
                        locked: false,
                    })
                    .collect(),
                modules: v
                    .modules
                    .into_iter()
                    .map(|(designation, count)| PilotModule { designation, count })
                    .collect(),
            }),
            radar,
            blips,
        })
    }

    /// What the character of an open session perceives of its vessel at `tick`
    /// (specs/noyau/bord-du-vaisseau.md, sections 3.1 and 3.2): its plan, where the character
    /// stands and where each other crew member stands, by name. `None` before the session is
    /// open.
    pub fn aboard(&self, tick: u64) -> Option<ServerMessage> {
        let world = self.server.world.as_ref()?;
        self.aboard_at(tick, tick.saturating_mul(world.time.region_tick_ms))
    }

    pub fn aboard_at(&self, tick: u64, world_ms: u64) -> Option<ServerMessage> {
        let (State::Open(open), Some(world)) = (&self.state, self.server.world.as_ref()) else {
            return None;
        };
        let port = world.port.lock().expect("world lock");
        let character = port.controlled_character(&open.account)?;
        let quests: Vec<_> = crate::service::perceived_quests(&**port, &world.items, character)
            .into_iter()
            .map(|(_, quest)| quest)
            .collect();
        let ashore = ServerMessage::Aboard {
            tick,
            world_time_ms: world_ms,
            state: AboardState::Ashore,
            access: None,
            vessel_class: None,
            plan: None,
            me: None,
            crew: Vec::new(),
            station_npcs: Vec::new(),
            passers: Vec::new(),
            port_shot: None,
            port_police: None,
            port_closed_until_ms: None,
            wanted: Vec::new(),
            trade_counters: Vec::new(),
            doors: Vec::new(),
            contacts: Vec::new(),
            docked_vessels: Vec::new(),
            clerk: None,
            cargo: Vec::new(),
            drop_zone: Vec::new(),
            market: Vec::new(),
            ramp: 0,
            handling: Vec::new(),
            speech: Vec::new(),
            quests: quests.clone(),
            interception: None,
            armament: None,
            fitting_until_ms: None,
            players: None,
        };
        let Some(mut me) = whereabouts(port.room_of(character)) else {
            return Some(ashore);
        };
        me.hp = port.crew_hp(character);
        me.cuffed = port.character_cuffed(character);
        if let Some(needs) = port.needs_of(character, tick) {
            me.hunger = need(needs.hunger);
            me.tiredness = need(needs.tiredness);
            me.asleep = needs.rest == kernel::Rest::Asleep;
            me.rested = needs.rested;
            me.wounded = needs.wounded;
            me.gauges = Some(Gauges {
                health: needs.gauges.health,
                satiety: needs.gauges.satiety,
                vigour: needs.gauges.vigour,
            });
            me.can_recover = port.recovers_at(character).is_some_and(|at| at <= tick);
        }
        if let Some((name, kind)) = port.initial_affiliation_display_of(character) {
            me.affiliation = Some(name);
            me.affiliation_type = Some(kind);
        }
        let (outfit, outfit_type) = port
            .worn_uniform_display(character)
            .unwrap_or_else(|| (String::new(), String::new()));
        me.outfit = Some(outfit);
        me.outfit_type = Some(outfit_type);
        me.uniforms = port
            .uniform_inventory(character)
            .into_iter()
            .map(|(handle, name, kind)| protocol::message::UniformOption { handle, name, kind })
            .collect();
        me.services = port.openable_services(character);
        me.items = port
            .hand_items(character)
            .into_iter()
            .map(|(item, actions)| protocol::message::HandItem { item, actions })
            .collect();
        let mut functions: Vec<String> = port
            .carried_item_types(character)
            .into_iter()
            .flat_map(|item_type| world.items.of(item_type).functions)
            .collect();
        functions.sort();
        functions.dedup();
        me.functions = functions;
        let seen = |(item, item_type): (u64, u64)| {
            let look = world.items.of(item_type);
            protocol::message::ItemSeen {
                item,
                designation: look.designation,
                sprite: look.sprite,
            }
        };
        me.carried = port
            .carried_items(character)
            .into_iter()
            .map(seen)
            .collect();
        me.floor = port.floor_items(character).into_iter().map(seen).collect();
        me.floor_module = match port.floor_of(character) {
            Some(kernel::ItemLocation::StationFloor { module, .. }) => Some(module),
            _ => None,
        };
        let Ok(view) = port.vessel_view(character) else {
            return Some(ashore);
        };
        let docked_vessels = match port.vessel_state(character) {
            Some(kernel::VesselState::Moored { station }) => port
                .docked_vessels_at(station)
                .into_iter()
                .map(|vessel| DockedVessel {
                    dock: vessel.dock,
                    name: vessel.name,
                    registration: vessel.registration,
                    vessel_class: vessel.vessel_class,
                    hull: vessel.hull,
                })
                .collect(),
            _ => Vec::new(),
        };
        // The crew number: the rank by entity identifier, from 1
        // (specs/noyau/ordres-a-l-equipage.md, section 3.2).
        let mut members = view.crew;
        members.sort_by_key(|member| member.id);
        let players = players_at_hand(&**port, character, &members);
        let speech = crate::speech::heard(&world.speech, &**port, character, tick, &members);
        let crew = members
            .into_iter()
            .zip(1..)
            .filter(|(member, _)| member.id != character)
            .filter_map(|(member, handle)| {
                let kernel::RoomOf::InRoom { room, .. } = port.room_of(member.id) else {
                    return None;
                };
                let corpse_visible = port.crew_dead_at(member.id).map(|death| {
                    tick.saturating_sub(death)
                        < 120_000u64.div_ceil(world.time.region_tick_ms.max(1))
                });
                Some(CrewWhereabouts {
                    handle,
                    activity: port.activity(member.id, tick),
                    name: member.name,
                    hp: port.crew_hp(member.id),
                    uniform_available: corpse_visible
                        .map(|visible| visible && port.uniform_available(member.id)),
                    affiliation: port.worn_uniform_display(member.id).map(|(name, _)| name),
                    affiliation_type: port.worn_uniform_display(member.id).map(|(_, kind)| kind),
                    corpse_visible,
                    room: Some(room),
                })
            })
            .collect();
        let clerk = port
            .delivery_station_for_character(character)
            .ok()
            .and_then(|station| port.station_counter(station))
            .and_then(|counter| {
                port.clerk_hp(counter).map(|hp| CounterClerk {
                    counter: counter.0,
                    hp,
                    corpse_visible: hp == 0
                        && port.clerk_dead_at(counter).is_some_and(|death| {
                            tick < death.saturating_add(
                                120_000u64.div_ceil(world.time.region_tick_ms.max(1)),
                            )
                        }),
                })
            });
        let station_npcs = match port.vessel_state(character) {
            Some(kernel::VesselState::Moored { station }) => {
                let layout = port.place_plan(station);
                let police_room = layout
                    .as_ref()
                    .and_then(|layout| layout["modules"].as_array())
                    .and_then(|modules| {
                        modules.iter().find(|module| {
                            module["function"] == "poste de police"
                                || module["function"] == "commissariat"
                        })
                    })
                    .and_then(|module| module["id"].as_u64())
                    .map(|id| format!("port_{id}_room"));
                let mut officers = Vec::new();
                if let Some(police_room) = police_room {
                    let place_affiliation = port
                        .characters_at(station)
                        .into_iter()
                        .find_map(|(id, _)| port.initial_affiliation_display_of(id));
                    let seen = port.police_seen(station);
                    let corpse_seen = |id: kernel::EntityId| {
                        port.crew_dead_at(id).is_some_and(|death| {
                            tick < death.saturating_add(
                                120_000u64.div_ceil(world.time.region_tick_ms.max(1)),
                            )
                        })
                    };
                    // One of them keeps to the public hall, the others to the post; a dead
                    // officer leaves the hall to the next one when the body is removed.
                    let in_hall = seen
                        .iter()
                        .find(|(_, id, _)| port.crew_hp(*id) != Some(0) || corpse_seen(*id))
                        .map(|(handle, _, _)| *handle);
                    for (handle, id, name) in seen {
                        let incident_room = port
                            .port_police(station)
                            .filter(|incident| !incident.closed)
                            .map(|incident| {
                                incident
                                    .target
                                    .and_then(|target| port.port_presence(target))
                                    .filter(|presence| {
                                        presence.present && presence.station == station
                                    })
                                    .map_or(incident.module, |presence| presence.module)
                            });
                        let room = if let Some(module) = incident_room {
                            format!("port_{module}_room")
                        } else if in_hall == Some(handle) {
                            format!("port_{}_room", port.port_public_hall(station))
                        } else {
                            police_room.clone()
                        };
                        let hp = port.crew_hp(id).unwrap_or(3);
                        let corpse_visible = corpse_seen(id);
                        // An officer drawn from the inhabitants wears the uniform of the place.
                        let (affiliation, affiliation_type) = port
                            .initial_affiliation_display_of(id)
                            .or_else(|| place_affiliation.clone())
                            .unwrap_or_default();
                        officers.push(protocol::message::StationNpc {
                            handle,
                            name,
                            room,
                            hp,
                            corpse_visible,
                            uniform_available: corpse_visible && port.uniform_available(id),
                            affiliation,
                            affiliation_type,
                        });
                    }
                }
                officers
            }
            _ => Vec::new(),
        };
        let passers = match port.vessel_state(character) {
            Some(kernel::VesselState::Moored { station }) => {
                let victims = port.port_victims(station);
                let corpse_real_ms = port
                    .place_plan(station)
                    .and_then(|layout| layout["passer_corpse_real_ms"].as_u64())
                    .unwrap_or(0);
                let corpse_ticks = corpse_real_ms
                    .saturating_mul(world.time.k)
                    .div_ceil(world.time.region_tick_ms.max(1));
                port.port_passer_slots(station)
                    .into_iter()
                    .map(|(slot, module)| {
                        let victim = victims.iter().find(|victim| victim.slot == slot);
                        StationPasser {
                            slot,
                            room: format!(
                                "port_{}_room",
                                victim.map_or(module, |victim| victim.module)
                            ),
                            alive: victim.is_none(),
                            corpse_visible: victim.is_some_and(|victim| {
                                tick.saturating_sub(victim.dead_at) < corpse_ticks
                            }),
                            x_mm: victim.map(|victim| victim.x_mm),
                            y_mm: victim.map(|victim| victim.y_mm),
                        }
                    })
                    .collect()
            }
            _ => Vec::new(),
        };
        Some(ServerMessage::Aboard {
            tick,
            world_time_ms: world_ms,
            state: AboardState::Aboard,
            access: Some(match port.vessel_state(character) {
                Some(kernel::VesselState::Moored { .. }) => AboardAccess::Docked,
                Some(
                    kernel::VesselState::Holding { .. } | kernel::VesselState::Approaching { .. },
                ) => AboardAccess::Holding,
                _ => AboardAccess::InFlight,
            }),
            vessel_class: Some(view.class_designation),
            plan: Some(Box::new(crate::service::vessel_plan(view.plan))),
            me: Some(me),
            crew,
            station_npcs,
            passers,
            port_shot: match port.vessel_state(character) {
                Some(kernel::VesselState::Moored { station }) => {
                    port.port_latest_shot(station).map(|shot| StationShot {
                        tick: shot.tick,
                        room: format!("port_{}_room", shot.module),
                        x_mm: shot.x_mm,
                        y_mm: shot.y_mm,
                    })
                }
                _ => None,
            },
            port_police: match port.vessel_state(character) {
                Some(kernel::VesselState::Moored { station }) => {
                    port.port_police(station).map(|incident| StationPolice {
                        room: format!("port_{}_room", incident.module),
                        warnings: incident.warnings,
                        observed: incident.observed,
                        addressed_to_me: incident.target == Some(character),
                        fired: incident.fired,
                        closed: incident.closed,
                        alert_tick: incident.alert_tick,
                        shots: incident.shots,
                        shot_tick: incident.shot_tick,
                        firing_officer: incident.firing_officer.and_then(|officer| {
                            port.police_seen(station)
                                .into_iter()
                                .find(|(_, id, _)| *id == officer)
                                .map(|(handle, _, _)| handle)
                        }),
                        target_pose: incident
                            .target
                            .and_then(|target| port.port_presence(target))
                            .filter(|presence| presence.present && presence.station == station)
                            .map(|presence| protocol::message::StationPoliceTarget {
                                room: format!("port_{}_room", presence.module),
                                x_mm: presence.x_mm,
                                y_mm: presence.y_mm,
                                armed: presence.armed,
                            }),
                        cuffed: incident.cuffed,
                        escort_post: incident.escort_post.map(|post| format!("port_{post}_room")),
                        detained: incident.detained,
                        wave: incident.wave,
                        wanted: incident.wanted,
                        bail_amount: port.police_bail_amount(station),
                        bail_decimals: port
                            .credit_unit()
                            .and_then(|(_, decimals)| u32::try_from(decimals).ok())
                            .unwrap_or(0),
                        arrest: port.police_gravity(station) > Some(kernel::Gravity::Harmless),
                        fine: incident.sanction.map(|sanction| sanction.amount),
                        owed: incident.sanction.map_or(0, |sanction| sanction.owed),
                    })
                }
                _ => None,
            },
            wanted: port
                .wanted_notices(character)
                .into_iter()
                .map(|(authority, name, bail)| WantedNotice {
                    authority: name,
                    bail,
                    decimals: port
                        .credit_unit()
                        .and_then(|(_, decimals)| u32::try_from(decimals).ok())
                        .unwrap_or(0),
                    here: matches!(
                        port.vessel_state(character),
                        Some(kernel::VesselState::Moored { station })
                            if port.police_authority(station) == authority
                    ),
                    navy: port.has_navy(authority),
                })
                .collect(),
            port_closed_until_ms: match port.vessel_state(character) {
                Some(kernel::VesselState::Moored { station }) => port
                    .port_closed_until(station, character)
                    .filter(|until| *until > tick)
                    .map(|until| until.saturating_mul(world.time.region_tick_ms)),
                _ => None,
            },
            doors: [true, false]
                .into_iter()
                .flat_map(|station| {
                    port.door_conditions(character, station)
                        .into_iter()
                        .map(move |door| DoorState {
                            station,
                            door: door.door,
                            broken: door.broken,
                            generation: door.generation,
                            worker_hp: door.worker_hp,
                            worker_active: door.worker_active,
                            repairing: door.repairing,
                            repair_by_me: door.repair_by_me,
                            repair_worker: door.repair_worker,
                            repair_due: door.repair_due,
                            resume_due: door.resume_due,
                        })
                })
                .collect(),
            contacts: port
                .contact_states(character, tick)
                .into_iter()
                .filter(|state| !state.targets_player() || state.target == character.0)
                .map(|state| protocol::message::ContactStatus {
                    kind: state.kind,
                    target: (!state.targets_player()).then_some(state.target),
                    target_is_me: state.targets_player(),
                    aux: state.aux,
                    until: state.until,
                    hits: state.hits,
                    broken: state.broken,
                    attacker_is_me: state.attacker == character.0,
                    last_tick: state.last_tick,
                })
                .collect(),
            trade_counters: match port.vessel_state(character) {
                Some(kernel::VesselState::Moored { station }) => port
                    .trade_factions_at(station, tick)
                    .into_iter()
                    .map(|faction| StationTradeCounter {
                        issuer: faction.issuer.0,
                        faction: faction.name,
                        kind: faction.kind,
                        contracts: faction.contracts.into_iter().map(|id| id.0).collect(),
                        counter: port.station_counter(station).map_or(0, |id| id.0),
                        hp: port
                            .station_counter(station)
                            .and_then(|counter| port.faction_clerk(counter, faction.issuer))
                            .map_or(0, |state| state.0),
                        corpse_visible: port
                            .station_counter(station)
                            .and_then(|counter| port.faction_clerk(counter, faction.issuer))
                            .and_then(|state| state.1)
                            .is_some_and(|death| {
                                tick < death.saturating_add(
                                    120_000u64.div_ceil(world.time.region_tick_ms.max(1)),
                                )
                            }),
                    })
                    .collect(),
                _ => Vec::new(),
            },
            docked_vessels,
            clerk,
            cargo: view
                .containers
                .into_iter()
                .map(|container| PilotContainer {
                    id: container.id.0,
                    quantity_kg: container.quantity,
                    capacity_kg: container.capacity,
                    good: container.good,
                    recipient: container.recipient,
                    contract: container.contract,
                    sender: container.sender,
                    destination: container.destination,
                    due_tick: container.due_tick,
                    slot: container.slot,
                    locked: container.locked,
                })
                .collect(),
            drop_zone: view
                .drop_zone
                .into_iter()
                .map(|container| PilotContainer {
                    id: container.id.0,
                    quantity_kg: container.quantity,
                    capacity_kg: container.capacity,
                    good: container.good,
                    recipient: container.recipient,
                    contract: container.contract,
                    sender: container.sender,
                    destination: container.destination,
                    due_tick: container.due_tick,
                    slot: container.slot,
                    locked: container.locked,
                })
                .collect(),
            market: view
                .market
                .into_iter()
                .map(|line| AboardMarketLine {
                    good: line.good,
                    stock_kg: line.stock,
                    price: line.price,
                })
                .collect(),
            ramp: view.ramp,
            handling: view
                .handling
                .into_iter()
                .map(|task| HandlingTask {
                    task: task.task,
                    actor: task.actor.0,
                    container: task.container.0,
                    direction: task.direction,
                    slot: task.slot,
                })
                .collect(),
            speech,
            quests,
            interception: port
                .interception_of(character, tick)
                .map(|view| interception(&**port, view, world.time.region_tick_ms)),
            armament: port
                .fittings_aboard(character)
                .map(|fittings| Armament {
                    cannon_power: fittings.cannon,
                    cannon_rate: fittings.cannon_rate,
                    torpedoes: fittings.torpedoes,
                })
                .filter(|armament| *armament != Armament::default()),
            fitting_until_ms: port
                .fitting_until(character, tick)
                .map(|until| until.saturating_mul(world.time.region_tick_ms)),
            players,
        })
    }

    fn on_hello(&mut self, text: &str) -> Reply {
        let fail = |reason: &str| Reply::refuse(reason, true);
        let Ok(hello) = serde_json::from_str::<Hello>(text) else {
            return fail(reason::MALFORMED);
        };
        if hello.versions.is_empty() || hello.formats.is_empty() {
            return fail(reason::MALFORMED);
        }
        // The negotiation comes before anything about the device.
        let Some(version) = hello
            .versions
            .iter()
            .copied()
            .filter(|v| SUPPORTED_VERSIONS.contains(v))
            .max()
        else {
            return fail(reason::UNSUPPORTED_VERSION);
        };
        let Some(format) = hello
            .formats
            .iter()
            .find(|f| SUPPORTED_FORMATS.contains(&f.as_str()))
            .cloned()
        else {
            return fail(reason::UNSUPPORTED_FORMAT);
        };
        let Ok(key) = device_key(&hello.device) else {
            return fail(reason::MALFORMED);
        };
        let Some(account) = self
            .server
            .enrolments
            .read()
            .expect("enrolments lock")
            .account_of(&encode_device_key(&key))
            .map(str::to_owned)
        else {
            return fail(reason::UNKNOWN_DEVICE);
        };
        let session = self.server.random_b64(16);
        let challenge = self.server.random_b64(32);
        let reply = Reply {
            send: Some(ServerMessage::HelloAccepted {
                version,
                format,
                session: session.clone(),
                challenge: challenge.clone(),
            }),
            close: false,
            verified: None,
        };
        self.state = State::AwaitingAuth(Box::new(Pending {
            version,
            session,
            challenge,
            issued_ms: self.server.clock.now_ms(),
            hello,
            account,
        }));
        reply
    }

    fn on_auth(&mut self, pending: Pending, text: &str) -> Reply {
        // Every refusal below closes the connection and leaves the state `Closed`.
        let fail = |reason: &str| Reply::refuse(reason, true);
        let Some((frame, body)) = parse_frame(text).and_then(|f| match f.message()? {
            Signed::AuthResponse(b) => Some((f, b)),
            _ => None,
        }) else {
            return fail(reason::MALFORMED);
        };
        if frame.session != pending.session || frame.counter != 0 {
            return fail(reason::MALFORMED);
        }
        let now = self.server.clock.now_ms();
        if body.challenge != pending.challenge
            || now.saturating_sub(pending.issued_ms) > self.server.challenge_ttl_ms
        {
            return fail(reason::BAD_CHALLENGE);
        }
        let Ok(key) = device_key(&pending.hello.device) else {
            return fail(reason::BAD_PROOF);
        };
        if body.device != pending.hello.device {
            return fail(reason::BAD_PROOF);
        }
        let message = Signed::AuthResponse(body.clone());
        if verify(
            &key,
            pending.version,
            &pending.session,
            0,
            &message,
            &frame.proof,
        )
        .is_err()
        {
            return fail(reason::BAD_PROOF);
        }
        // After the signature: a forger learns nothing about the offer.
        if !same_offer(&body, &pending.hello) {
            return fail(reason::OFFER_MISMATCH);
        }
        // After the signature: an account with no character cannot open a session.
        if let Some(world) = &self.server.world {
            let known = world
                .port
                .lock()
                .expect("world lock")
                .controlled_character(&pending.account)
                .is_some();
            if !known {
                return fail(reason::NO_CHARACTER);
            }
        }
        self.state = State::Open(Open {
            version: pending.version,
            session: pending.session,
            device: pending.hello.device,
            account: pending.account,
            last_counter: 0,
        });
        Reply {
            send: Some(ServerMessage::AuthAccepted {}),
            close: false,
            verified: None,
        }
    }

    fn on_frame(&mut self, mut open: Open, text: &str, logs: crate::logging::Logs) -> Reply {
        let mut reply = Self::check_frame(&mut open, text);
        self.state = State::Open(open);
        if let Some(Verified {
            account,
            message: Signed::Signal(body),
        }) = &reply.verified
        {
            return self.relay(account, body);
        }
        if let (Some(v), Some(world)) = (reply.verified.as_ref(), self.server.world.as_ref()) {
            let send = service::handle(world, &self.server.clock, &v.account, &v.message, logs);
            if matches!(&v.message, Signed::IntentSubmit(body) if body.intent.kind.starts_with("station."))
                && matches!(
                    &send,
                    ServerMessage::IntentResult {
                        outcome: protocol::message::Outcome::Accepted,
                        ..
                    }
                )
            {
                let tick = world
                    .time
                    .tick_at(self.server.clock.now_ms())
                    .max(world.reached.load(Ordering::SeqCst));
                self.server.reached_tick(tick);
            }
            reply = Reply {
                send: Some(send),
                close: false,
                verified: None,
            };
        }
        reply
    }

    /// Passes a signal on to the players at hand. It is never answered: nothing waits for it.
    fn relay(&self, account: &str, body: &SignalBody) -> Reply {
        if !body.payload.is_object()
            || body.payload.to_string().len() > crate::signals::LARGEST_PAYLOAD
        {
            return Reply::refuse(reason::MALFORMED, false);
        }
        if let Some(world) = self.server.world.as_ref() {
            let port = world.port.lock().expect("world lock");
            if let Some(emitted) = port
                .controlled_character(account)
                .and_then(|character| crate::signals::emitted(&**port, character, body))
            {
                // Nobody else is connected: nobody hears it.
                let _ = self.server.signals.send(emitted);
            }
        }
        Reply::default()
    }

    /// What the character of an open session perceives of a signal.
    pub fn hears(&self, signal: &Emitted) -> Option<ServerMessage> {
        let (State::Open(open), Some(world)) = (&self.state, self.server.world.as_ref()) else {
            return None;
        };
        let port = world.port.lock().expect("world lock");
        let character = port.controlled_character(&open.account)?;
        crate::signals::heard(&**port, character, signal)
    }

    /// Order: well-formed and right session, then counter, then signature, and only then the
    /// counter is updated. A forged frame cannot use up legitimate counters.
    fn check_frame(open: &mut Open, text: &str) -> Reply {
        let refuse = |reason: &str| Reply::refuse(reason, false);
        let Some(frame) = parse_frame(text) else {
            return refuse(reason::MALFORMED);
        };
        let Some(message) = frame.message() else {
            return refuse(reason::MALFORMED);
        };
        if frame.session != open.session || matches!(message, Signed::AuthResponse(_)) {
            return refuse(reason::MALFORMED);
        }
        if frame.counter <= open.last_counter {
            return refuse(reason::REPLAYED_COUNTER);
        }
        let Ok(key) = device_key(&open.device) else {
            return refuse(reason::BAD_PROOF);
        };
        if verify(
            &key,
            open.version,
            &open.session,
            frame.counter,
            &message,
            &frame.proof,
        )
        .is_err()
        {
            return refuse(reason::BAD_PROOF);
        }
        open.last_counter = frame.counter;
        Reply {
            send: None,
            close: false,
            verified: Some(Verified {
                account: open.account.clone(),
                message,
            }),
        }
    }
}

fn parse_frame(text: &str) -> Option<Frame> {
    serde_json::from_str(text).ok()
}

fn same_offer(body: &AuthBody, hello: &Hello) -> bool {
    body.versions == hello.versions && body.formats == hello.formats
}

/// The encounter, the damage and what the last attack left, in world time.
fn interception(
    port: &dyn WorldPort,
    view: kernel::InterceptionView,
    tick_ms: u64,
) -> Interception {
    let ms = |tick: u64| tick.saturating_mul(tick_ms);
    let decimals = port.credit_unit().map_or(0, |(_, decimals)| decimals);
    let navy = view.navy;
    let settled = |(state, due, paid)| SettledBounty {
        state,
        due,
        paid,
        decimals,
    };
    Interception {
        mute: view.mute,
        passive: view.passive,
        signature: view.signature,
        summons: view.summons.map(|(state, until)| Summons {
            state,
            until_ms: ms(until),
        }),
        fined: view.fined.map(settled),
        kept_out: view.kept_out,
        attack: view.encounter.zip(view.attacker).map(
            |(encounter, (vessel_class, registration))| Attack {
                vessel_class,
                registration,
                since_ms: ms(encounter.since),
                contact_ms: ms(view.contact.unwrap_or(encounter.since)),
                until_ms: ms(encounter.until),
                armor: view.fittings.armor,
                navy: navy.map(|(state, fires)| NavyHail {
                    state,
                    fires_ms: ms(fires),
                    customs: encounter.customs,
                }),
                fires_ms: encounter.fires.map(ms),
            },
        ),
        damage: view.damage.map(|(damage, repaired)| SystemDamage {
            propulsion: damage.propulsion,
            turret: damage.turret,
            radar: damage.radar,
            repaired_ms: ms(repaired),
        }),
        aftermath: view.aftermath.map(|aftermath| Aftermath {
            ended_ms: ms(aftermath.ended),
            outcome: aftermath.outcome.name().into(),
            bounty: aftermath.bounty.map(settled),
            bail: aftermath
                .navy
                .clone()
                .zip(aftermath.bail)
                .map(|(state, (due, paid))| settled((state, due, paid))),
            navy: aftermath.navy,
            customs: aftermath.customs,
            wounded: aftermath.wounded,
            self_wounded: aftermath.self_wounded,
            lost: aftermath
                .lost
                .into_iter()
                .map(|(good, quantity)| GoodsAmount {
                    good_designation: port.good_designation(good).unwrap_or_default(),
                    unit: port.good_unit(good).unwrap_or_default(),
                    quantity,
                })
                .collect(),
        }),
        inspection: view.inspection.map(|found| Inspection {
            ended_ms: ms(found.tick),
            fine: found
                .fine
                .map(|(due, paid)| settled((found.state.clone(), due, paid))),
            state: found.state,
            seized: found.seized,
            closed_until_ms: found.closed_until.map(ms),
        }),
    }
}

/// The other played characters the character deals with, `None` when there is none.
fn players_at_hand(
    port: &dyn WorldPort,
    character: kernel::EntityId,
    members: &[kernel::CrewMemberView],
) -> Option<Players> {
    let players = Players {
        guest: port.is_crew_guest(character),
        invitation: port
            .crew_invitation(character)
            .map(|invitation| CrewInvitation {
                captain: invitation.captain,
                vessel: invitation.vessel,
            }),
        port: port
            .players_in_port(character)
            .into_iter()
            .map(|player| PlayerInPort {
                name: player.name,
                module: player.presence.module,
                x_mm: player.presence.x_mm,
                y_mm: player.presence.y_mm,
                armed: player.presence.armed,
            })
            .collect(),
        crew: members
            .iter()
            .zip(1..)
            .filter(|(member, _)| member.id != character && port.is_played(member.id))
            .map(|(_, handle)| handle)
            .collect(),
    };
    (players != Players::default()).then_some(players)
}

fn need(band: kernel::NeedBand) -> Need {
    match band {
        kernel::NeedBand::Fine => Need::Fine,
        kernel::NeedBand::Uneasy => Need::Uneasy,
        kernel::NeedBand::Critical => Need::Critical,
    }
}

/// A room; `None` off any vessel.
fn whereabouts(at: kernel::RoomOf) -> Option<Whereabouts> {
    match at {
        kernel::RoomOf::InRoom { room, .. } => Some(Whereabouts {
            cuffed: false,
            room: Some(room),
            hp: None,
            affiliation: None,
            affiliation_type: None,
            outfit: None,
            outfit_type: None,
            uniforms: Vec::new(),
            services: Vec::new(),
            items: Vec::new(),
            functions: Vec::new(),
            carried: Vec::new(),
            floor: Vec::new(),
            floor_module: None,
            hunger: Need::Fine,
            tiredness: Need::Fine,
            asleep: false,
            rested: false,
            wounded: false,
            can_recover: false,
            gauges: None,
        }),
        kernel::RoomOf::NotAboard => None,
    }
}

/// A flight, as the client reads it.
fn pilot_flight(f: kernel::PilotFlight) -> PilotFlight {
    let legs = f.legs.iter().map(|leg| protocol::message::PilotLeg {
        start_ms: leg.start_ms,
        position_mm: leg.position_mm.into(),
        velocity_um_s: leg.velocity_um_s.into(),
        thrust_nm_s2: leg.thrust_nm_s2.into(),
    });
    PilotFlight {
        legs: legs.collect(),
        from: f.from,
        to: f.to,
        departure_ms: f.departure_ms,
        switch_at_ms: f.switch_at_ms,
        arrival_ms: f.arrival_ms,
        runs_dry: f.runs_dry,
        arrival_x_m: f.arrival.x_m,
        arrival_y_m: f.arrival.y_m,
        from_body: f.from_body,
        to_body: f.to_body,
        end_ms: f.end_ms,
        departure_x_m: f.departure.x_m,
        departure_y_m: f.departure.y_m,
        departure_fuel_kg: f.departure_fuel,
        end_fuel_kg: f.end_fuel,
        clearance: f.clearance,
        braking: f.braking,
        emerged: f.emerged,
        assisted: f.assisted,
        manual: f.manual.map(pilot_thrust),
        ground_profile_id: f.ground_profile_id,
        ground_clearance_percent: i64::try_from(f.ground_clearance_percent).ok(),
        braking_distance_m: i64::try_from(f.braking_distance_m).ok(),
        final_distance_m: i64::try_from(f.final_distance_m).ok(),
        held_thrust_tenths: i64::try_from(f.held_thrust_tenths).ok(),
        ground_profile_snapshot: Some(protocol::message::GroundProfileSnapshot {
            id: f.ground_profile_snapshot.id,
            ground_clearance_percent: f
                .ground_profile_snapshot
                .ground_clearance_percent
                .to_string(),
            rise_duration_ms: f.ground_profile_snapshot.rise_duration_ms,
            departure_climb_ratio: f.ground_profile_snapshot.departure_climb_ratio.to_string(),
            arrival_descent_ratio: f.ground_profile_snapshot.arrival_descent_ratio.to_string(),
            held_thrust_tenths: f.ground_profile_snapshot.held_thrust_tenths.to_string(),
            fold_share: f.ground_profile_snapshot.fold_share,
            longest_fold_ms: f.ground_profile_snapshot.longest_fold_ms,
            braking_distance_nm: f.ground_profile_snapshot.braking_distance_nm.to_string(),
            final_distance_nm: f.ground_profile_snapshot.final_distance_nm.to_string(),
            final_entry_speed_um_s: f.ground_profile_snapshot.final_entry_speed_um_s.to_string(),
            final_step_count: f.ground_profile_snapshot.final_step_count.to_string(),
        }),
        route_decisions: None,
    }
}

fn route_decision(value: kernel::NavigationRouteDecision) -> protocol::message::RouteDecision {
    protocol::message::RouteDecision {
        source: value.source.into(),
        branch: value.branch.into(),
        first_segment_index: value.first_segment_index,
        last_segment_index: value.last_segment_index,
        acceleration_mm_s2: value.acceleration_mm_s2,
        ground_clearance_percent: value.ground_clearance_percent.to_string(),
        profile_id: value.profile_id,
    }
}

fn refuel(view: kernel::RefuelView, decimals: i64) -> protocol::message::Refuel {
    use kernel::RefuelView::{Coming, Filling, Offered};
    let (status, name, ends_ms, offer) = match view {
        Offered {
            arrives_ms,
            fuel,
            price,
        } => ("offered", None, Some(arrives_ms), Some((fuel, price))),
        Coming { name, arrives_ms } => ("coming", Some(name), arrives_ms, None),
        Filling { name, until_ms } => ("filling", Some(name), Some(until_ms), None),
    };
    protocol::message::Refuel {
        status: status.into(),
        name,
        ends_ms,
        fuel_kg: offer.map(|(fuel, _)| fuel),
        price: offer.map(|(_, price)| price),
        price_decimals: offer.map(|_| decimals),
    }
}

fn pilot_orbit(orbit: kernel::PilotOrbit) -> protocol::message::PilotOrbit {
    protocol::message::PilotOrbit {
        body: orbit.body,
        altitude_m: orbit.altitude_m,
        start_ms: orbit.start_ms,
        x_m: orbit.x_m,
        y_m: orbit.y_m,
        mean_motion_ndeg_per_day: orbit.mean_motion_ndeg_per_day,
    }
}

fn pilot_thrust(manual: kernel::ManualThrust) -> protocol::message::PilotThrust {
    protocol::message::PilotThrust {
        setpoint: manual.setpoint,
        backward: manual.backward,
        braking_ms: manual.braking_ms,
        warned: manual.warned,
        missed: manual.missed,
        aim_x_m: manual.aim.x_m,
        aim_y_m: manual.aim.y_m,
        aim_velocity_mm_s: manual.aim_velocity_mm_s,
    }
}

fn pilot_destination(to: kernel::PilotDestination) -> protocol::message::PilotDestination {
    protocol::message::PilotDestination {
        name: to.name,
        length_m: to.length_m,
        obstacle: to.obstacle,
    }
}

fn pilot_circle(circle: kernel::PilotCircle) -> protocol::message::PilotCircle {
    protocol::message::PilotCircle {
        registration: circle.registration,
        name: circle.name,
        start_ms: circle.start_ms,
        centre_x_m: circle.centre.x_m,
        centre_y_m: circle.centre.y_m,
        centre_velocity_x_mm_s: circle.centre_velocity_mm_s.0,
        centre_velocity_y_mm_s: circle.centre_velocity_mm_s.1,
        radius_m: circle.radius_m,
        mean_motion_ndeg_per_day: circle.mean_motion_ndeg_per_day,
        lap_ms: circle.lap_ms,
        acceleration_mm_s2: circle.acceleration_mm_s2,
        dry_ms: circle.dry_ms,
    }
}

fn vessel_link(link: kernel::VesselLink) -> protocol::message::VesselLink {
    protocol::message::VesselLink {
        registration: link.registration,
        name: link.name,
        distance_m: link.distance_m,
        status: link.status.key().into(),
        fuel_kg: link.fuel,
        room_kg: link.room,
    }
}
