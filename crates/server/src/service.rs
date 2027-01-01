//! Translation between verified protocol messages and the kernel (S2).
//!
//! The account is resolved to a character at every message and stays here: nothing built in this
//! file carries it. Answers are views or refusals reduced to their reason. The kernel's log is
//! the only memory of intents: this layer keeps none.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use kernel::{Claim, EntityId, Intent};
use protocol::message::{
    Author, BasketLineReview, CharacterAuthor, ClaimContent, Content, CrewMember, DeliveryContract,
    Entry, MessageContent, OfferTerms, Outcome, PricePoint, PriceReading, QueryBody, RobotMarker,
    ServerMessage, Signed, SubmitBody, VesselCategory, VesselModule, VesselPiece, VesselPlan,
    VesselProperty, VesselScreen, VesselSystem, ViewContent, reason,
};
use serde::Deserialize;
use tokio::sync::Notify;

use crate::clock::Clock;
use crate::logging::{Category, Level, Logs};
use crate::persistence::Store;
use crate::place_layouts::PlaceLayouts;
use crate::world_port::{PortStatus, WorldPort, WorldTime, nearest_offers};

type RouteDiagnosticCache = BTreeMap<(u64, i64), Option<Vec<kernel::NavigationRouteDecision>>>;

/// The world and the conversion of server time into world time.
pub(crate) struct World {
    // One lock for the whole world: the consultation of an intent and its submission happen
    // under the same guard, so two sessions cannot both find an identifier unknown.
    pub(crate) port: Mutex<Box<dyn WorldPort>>,
    /// Wake the physical deadline timer when a command changes the next deadline.
    pub(crate) interactive_changed: Notify,
    /// Ephemeral, local-only diagnostic. No route trace enters the persisted world.
    pub(crate) route_diagnostics_enabled: AtomicBool,
    pub(crate) route_cache: Mutex<RouteDiagnosticCache>,
    pub(crate) layouts: Option<PlaceLayouts>,
    /// What the client shows of each catalogue object.
    pub(crate) items: world::item_looks::ItemLooks,
    pub(crate) time: WorldTime,
    /// The bodies of the sky, read once from the definitions (specs/noyau/vue-pilote.md, 3.2).
    pub(crate) sky: Vec<protocol::message::SkyBody>,
    /// The stations with a dock, read once (specs/noyau/ordre-de-depart.md, 3.3).
    pub(crate) docks: Vec<protocol::message::SkyDock>,
    /// The bodies to orbit, read once (specs/noyau/mise-en-orbite.md, section 3.1).
    pub(crate) orbits: Vec<protocol::message::SkyOrbit>,
    /// The encounters each vessel where a player stands remembers
    /// (specs/noyau/paroles-de-l-equipage.md, section 3.4): lost when the server stops.
    pub(crate) speech: crate::speech::Memories,
    /// The tick the advance task has advanced the world to (`specs/noyau/avance-du-monde.md`),
    /// written under the world lock.
    pub(crate) reached: AtomicU64,
    pub(crate) attendance: crate::attendance::Attendance,
    pub(crate) persistence: Option<Store>,
    pub(crate) persistence_failure: Mutex<Option<String>>,
}

impl World {
    /// Fetches the fixed geometry, generating and recording it only for the first visit.
    pub(crate) fn layout_for_place(
        &self,
        port: &mut dyn WorldPort,
        tick: u64,
        place: EntityId,
    ) -> Result<Option<String>, String> {
        if let Some(error) = self.persistence_error() {
            return Err(error);
        }
        if let Some(layout) = port.place_layout(place) {
            return Ok(Some(layout));
        }
        let Some(generator) = &self.layouts else {
            return Ok(None);
        };
        let Some(layout) = generator.layout(place)? else {
            return Ok(None);
        };
        port.materialize_place_layout(
            tick,
            place,
            places::GENERATOR_VERSION.to_owned(),
            layout.clone(),
        )?;
        self.persist(port, None)?;
        Ok(Some(layout))
    }

    pub(crate) fn persist(
        &self,
        port: &dyn WorldPort,
        clean_tick: Option<u64>,
    ) -> Result<(), String> {
        if let Some(store) = &self.persistence {
            let log = port.fact_log().ok_or("world.persistence_no_factlog")?;
            store.save(log, clean_tick).inspect_err(|error| {
                *self.persistence_failure.lock().expect("persistence lock") = Some(error.clone());
            })?;
        }
        Ok(())
    }

    pub(crate) fn persistence_error(&self) -> Option<String> {
        self.persistence_failure
            .lock()
            .expect("persistence lock")
            .clone()
    }
}

/// Payload of `character.room.move` v1 (`specs/noyau/presence-a-bord.md`, section 3.7). No
/// `character` field: the walker is the session's.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MovePayload {
    room: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProjectileHitPayload {
    member: u64,
}

/// Payload of `personal_item.transfer`: the item is named by its identifier, or, for the
/// uniform of a corpse, by the crew number (`corpse`) or station handle (`station_corpse`) of
/// the dead; `target` is `carried`, `locker`, `floor` or `give`, with `to`, the crew number of
/// the receiver.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PersonalItemTransferPayload {
    #[serde(default)]
    item: Option<u64>,
    #[serde(default)]
    corpse: Option<u64>,
    #[serde(default)]
    station_corpse: Option<u64>,
    target: String,
    #[serde(default)]
    to: Option<u64>,
}

/// Payload of `personal_item.equip`: an item identifier, or a uniform handle of `me.uniforms`
/// (0 for civilian clothing); neither means unequip.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PersonalItemEquipPayload {
    #[serde(default)]
    item: Option<u64>,
    #[serde(default)]
    uniform: Option<u64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct QuestPayload {
    quest: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DoorPayload {
    station: bool,
    first: String,
    second: String,
    side: u8,
    generation: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ClerkHitPayload {
    counter: u64,
    #[serde(default)]
    issuer: Option<u64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StationCharacterHitPayload {
    handle: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ContactPayload {
    kind: u8,
    target: u64,
    #[serde(default)]
    aux: u64,
    station: bool,
    room: String,
    #[serde(default)]
    shot: bool,
    #[serde(default)]
    counter: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ContactRepairPayload {
    target: u64,
    station: bool,
    room: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PoliceEscortPayload {
    module: u32,
    x_mm: i64,
    y_mm: i64,
    arrived: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StationShotPayload {
    module: u32,
    x_mm: i64,
    y_mm: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StationPresencePayload {
    module: u32,
    x_mm: i64,
    y_mm: i64,
    armed: bool,
    present: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StationPasserHitPayload {
    slot: u32,
    x_mm: i64,
    y_mm: i64,
}

/// Payload of `crew.order.give` v1 (`specs/noyau/ordres-a-l-equipage.md`, section 3.2). No
/// `character` field: the commander is the session's. `intercom` lifts the condition of the
/// same room (section 3.10).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CrewOrderPayload {
    member: u64,
    kind: String,
    room: Option<String>,
    direction: Option<HandleDirectionPayload>,
    container: Option<ContainerPayload>,
    #[serde(default)]
    intercom: bool,
}

/// The direction of a `handle` order.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum HandleDirectionPayload {
    Load,
    Unload,
}

/// A container named by its identifier, or `"all"`.
#[derive(Deserialize)]
#[serde(untagged)]
enum ContainerPayload {
    One(u64),
    All(AllContainers),
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum AllContainers {
    All,
}

impl CrewOrderPayload {
    fn command(self) -> Option<kernel::CrewCommand> {
        use kernel::CrewCommand;
        if self.member == 0 {
            return None;
        }
        if self.kind == "handle" {
            let (Some(direction), Some(container), None) =
                (self.direction, self.container, &self.room)
            else {
                return None;
            };
            let direction = match direction {
                HandleDirectionPayload::Load => kernel::HandleDirection::Load,
                HandleDirectionPayload::Unload => kernel::HandleDirection::Unload,
            };
            let container = match container {
                ContainerPayload::One(0) => return None,
                ContainerPayload::One(id) => Some(kernel::EntityId(id)),
                ContainerPayload::All(AllContainers::All) => None,
            };
            return Some(CrewCommand::Handle {
                direction,
                container,
            });
        }
        if self.direction.is_some() || self.container.is_some() {
            return None;
        }
        match (self.kind.as_str(), self.room) {
            ("work", Some(room)) if !room.is_empty() => Some(CrewCommand::Work { room }),
            ("watch", None) => Some(CrewCommand::Watch),
            ("pause", None) => Some(CrewCommand::Pause),
            ("follow", None) => Some(CrewCommand::Follow),
            ("release", None) => Some(CrewCommand::Release),
            _ => None,
        }
    }
}

/// Payload of `vessel.departure.order` v1 (`specs/noyau/ordre-de-depart.md`, section 3.1). No
/// `character` field: the one who orders is the session's.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct JumpPayload {
    destination: String,
    #[serde(default = "full_overdrive")]
    overdrive_pct: i64,
    /// The orbit to take around a body without establishment (specs/noyau/mise-en-orbite.md).
    #[serde(default)]
    altitude_m: Option<i64>,
    #[serde(default)]
    retrograde: bool,
}

/// The overdrive of a jump order that names none: overdrive 1.
fn full_overdrive() -> i64 {
    100
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DeparturePayload {
    destination: String,
    acceleration_mm_s2: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ClearancePayload {
    destination: String,
    acceleration_mm_s2: i64,
    distance_m: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CargoLoadPayload {
    container: u64,
    good: i64,
    quantity: i64,
    #[serde(default)]
    executor: Option<u64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HandlingBeginPayload {
    container: u64,
    direction: i64,
    #[serde(default)]
    executor: Option<u64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HandlingTransferPayload {
    container: u64,
    direction: i64,
    #[serde(default)]
    slot: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HandlingPlacePayload {
    task: i64,
    slot: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HandlingTaskPayload {
    task: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RampCommandPayload {
    open: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ContainerUnlockPayload {
    container: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CargoUnloadPayload {
    container: u64,
    quantity: i64,
    #[serde(default)]
    executor: Option<u64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DeliveryContractAcceptPayload {
    contract: u64,
    vessel: u64,
    #[serde(default)]
    container: Option<u64>,
    #[serde(default)]
    quantity: Option<i64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CounterEnterPayload {
    #[serde(default)]
    issuer: Option<u64>,
    counter: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BasketLinePayload {
    contract: u64,
    #[serde(default)]
    container: Option<u64>,
    #[serde(default)]
    quantity: Option<i64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BasketSubmitPayload {
    vessel: u64,
    lines: Vec<BasketLinePayload>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DeliveryDocumentsPayload {
    contract: u64,
    destination: u64,
    good: i64,
    quantity: i64,
    container: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DeliveryInspectionPayload {
    contract: u64,
}

/// `vessel.thrust` v1.
#[derive(Deserialize)]
#[serde(tag = "mode", rename_all = "lowercase", deny_unknown_fields)]
enum ThrustPayload {
    Auto {},
    Manual {
        setpoint: i64,
        #[serde(default)]
        backward: bool,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SystemActivatePayload {
    subject: String,
    operation: String,
}

/// Payload of `logbook.entry.add` v1. No `character` field: the author is the session's.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AddPayload {
    /// Absent: the logbook the character holds (same deduction as the read).
    logbook: Option<u64>,
    category: String,
    claim: Claim,
}

/// Identifier chosen by the client: 1 to 64 characters of `A-Z a-z 0-9 _ -`.
fn valid_client_id(id: &str) -> bool {
    (1..=64).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn refusal(request: u64, why: &str) -> ServerMessage {
    ServerMessage::Refusal {
        request: Some(request),
        reason: why.to_owned(),
    }
}

/// Answers one verified message. The guard is taken once and held to the end.
pub(crate) fn handle(
    world: &World,
    clock: &Arc<dyn Clock>,
    account: &str,
    message: &Signed,
    logs: Logs,
) -> ServerMessage {
    let mut port = world.port.lock().expect("world lock");
    let request = match message {
        Signed::IntentSubmit(b) => b.request,
        Signed::Query(query) => {
            let (request, view) = match query {
                QueryBody::Position { request } => (*request, "position"),
                QueryBody::Logbook { request, .. } => (*request, "logbook"),
                QueryBody::Vessel { request } => (*request, "vessel"),
                QueryBody::DeliveryContracts { request } => (*request, "delivery_contracts"),
                QueryBody::MarketPrices { request } => (*request, "market_prices"),
                QueryBody::Balance { request } => (*request, "balance"),
                QueryBody::PersonalItems { request } => (*request, "personal_items"),
            };
            logs.write(
                Category::Query,
                Level::Debug,
                format_args!("Requête {request} vérifiée ({view})",),
            );
            request
        }
        Signed::AuthResponse(_) | Signed::Signal(_) => {
            return ServerMessage::Refusal {
                request: None,
                reason: reason::MALFORMED.to_owned(),
            };
        }
    };
    let Some(character) = port.controlled_character(account) else {
        return refusal(request, reason::NO_CHARACTER);
    };
    match message {
        Signed::IntentSubmit(body) => {
            logs.write(
                Category::IntentReceived,
                Level::Info,
                format_args!(
                    "Intention vérifiée, requête {request}, personnage {}",
                    character.0,
                ),
            );
            let previous = if logs.enabled(Category::FactEmitted, Level::Info) {
                port.fact_log().map(|log| log.len())
            } else {
                None
            };
            let reached = world.reached.load(Ordering::SeqCst);
            let clock_ms = clock.now_ms();
            let intent_tick = world.time.tick_at(clock_ms).max(reached);
            let Some(world_ms) = world
                .time
                .simulation_ms(clock_ms)
                .and_then(|ms| i64::try_from(ms).ok())
            else {
                return refusal(request, "world.time_overflow");
            };
            // Catch up business ticks before recording any sub-tick physical transition.
            if intent_tick > reached {
                if let Err(error) = port.advance_to(intent_tick) {
                    return refusal(request, &error);
                }
                if let Err(error) = port.advance_port_police(intent_tick, world.time) {
                    return refusal(request, &error);
                }
                world.settle(&mut **port, intent_tick);
                world.reached.store(intent_tick, Ordering::SeqCst);
            }
            if let Err(error) = port.advance_interactive_to(world_ms) {
                return refusal(request, &error);
            }
            let answer = submit(&mut **port, world.time, intent_tick, character, body, logs);
            if world.persist(&**port, None).is_err() {
                return refusal(request, "world.persistence_io");
            }
            // An intent can advance the kernel past the advance task's current slice.
            // Publish that reached tick while holding the same world lock so the next
            // slice cannot try to advance behind the newly recorded facts.
            if matches!(
                answer,
                ServerMessage::IntentResult {
                    outcome: Outcome::Accepted,
                    ..
                }
            ) && intent_tick > reached
            {
                world.reached.store(intent_tick, Ordering::SeqCst);
            }
            if let Some((previous, log)) = previous.zip(port.fact_log()) {
                for fact in log.iter().skip(previous) {
                    logs.write(
                        Category::FactEmitted,
                        Level::Info,
                        format_args!("{}", fact.fact_type()),
                    );
                    logs.write(
                        Category::FactEmitted,
                        Level::Debug,
                        format_args!(
                            "Requête {request}, tick {}, séquence {}",
                            fact.tick(),
                            fact.sequence(),
                        ),
                    );
                }
            }
            if let ServerMessage::Refusal { reason, .. } = &answer {
                logs.write(
                    Category::IntentReceived,
                    Level::Error,
                    format_args!("Intention de la requête {request} refusée ({reason})",),
                );
            }
            world.interactive_changed.notify_one();
            answer
        }
        Signed::Query(QueryBody::Position { request }) => match port.where_am_i(character) {
            Ok(view) => ServerMessage::View {
                request: *request,
                content: ViewContent::Position {
                    place: view.place.0,
                    name: view.name,
                },
            },
            Err(e) => refusal(*request, e.reason()),
        },
        Signed::Query(QueryBody::Logbook { request, logbook }) => {
            match port.read_logbook(character, logbook.map(EntityId)) {
                Ok(view) => ServerMessage::View {
                    request: *request,
                    content: ViewContent::Logbook {
                        entries: view.entries.into_iter().map(entry).collect(),
                    },
                },
                Err(e) => refusal(*request, e.reason()),
            }
        }
        Signed::Query(QueryBody::Vessel { request }) => match port.vessel_view(character) {
            Ok(view) => ServerMessage::View {
                request: *request,
                content: ViewContent::Vessel {
                    vessel: view.vessel.0,
                    name: view.name,
                    vessel_class: view.vessel_class,
                    class_designation: view.class_designation,
                    module_places: view.module_places,
                    crew: view
                        .crew
                        .into_iter()
                        .map(|member| CrewMember {
                            id: member.id.0,
                            name: member.name,
                            role: member.role,
                        })
                        .collect(),
                    properties: view.properties.into_iter().map(vessel_property).collect(),
                    categories: view.categories.into_iter().map(vessel_category).collect(),
                    modules: view.modules.into_iter().map(vessel_module).collect(),
                    screens: view
                        .screens
                        .into_iter()
                        .map(|screen| VesselScreen {
                            screen: screen.screen,
                            designation: screen.designation,
                            r#where: screen.place,
                        })
                        .collect(),
                    plan: Box::new(vessel_plan(view.plan)),
                },
            },
            Err(e) => refusal(*request, e.reason()),
        },
        Signed::Query(QueryBody::DeliveryContracts { request }) => {
            match port.delivery_contracts_for_character(character) {
                Ok(contracts) => {
                    let reached = world.reached.load(Ordering::SeqCst);
                    let tick = world.time.tick_at(clock.now_ms()).max(reached);
                    let time_ms = i64::try_from(tick.saturating_mul(world.time.region_tick_ms))
                        .unwrap_or(i64::MAX);
                    let station = port
                        .delivery_station_for_character(character)
                        .map_or(0, |station| station.0);
                    logs.write(
                        Category::Query,
                        Level::Debug,
                        format_args!(
                            "Contrats livraison : personnage {}, station {}, nombre {}",
                            character.0,
                            station,
                            contracts.len()
                        ),
                    );
                    ServerMessage::View {
                        request: *request,
                        content: ViewContent::DeliveryContracts {
                            station,
                            counter: port.station_counter(EntityId(station)).map(|c| c.0),
                            tick,
                            payment_decimals: port
                                .credit_unit()
                                .map_or(0, |(_designation, decimals)| decimals),
                            commission_rate: port.counter_commission_rate(
                                character,
                                EntityId(station),
                                tick,
                            ),
                            elsewhere: nearest_offers(&**port, EntityId(station), time_ms),
                            contracts: contracts
                                .into_iter()
                                .map(|contract| {
                                    delivery_contract(&**port, character, contract, tick, time_ms)
                                })
                                .collect(),
                        },
                    }
                }
                Err(e) => refusal(*request, e.reason()),
            }
        }
        Signed::Query(QueryBody::MarketPrices { request }) => {
            match port.delivery_station_for_character(character) {
                Ok(station) => {
                    let reached = world.reached.load(Ordering::SeqCst);
                    let tick = world.time.tick_at(clock.now_ms()).max(reached);
                    let prices = port
                        .known_prices(character)
                        .into_iter()
                        .map(|(place, good, reading)| PriceReading {
                            station: place.0,
                            station_name: port.place_name(place).unwrap_or_default(),
                            good,
                            good_designation: port.good_designation(good).unwrap_or_default(),
                            unit: port.good_unit(good).unwrap_or_default(),
                            price: reading.price,
                            read_at: reading.tick,
                            series: port
                                .price_readings(character, place, good)
                                .into_iter()
                                .map(|point| PricePoint {
                                    tick: point.tick,
                                    price: point.price,
                                })
                                .collect(),
                        })
                        .collect();
                    ServerMessage::View {
                        request: *request,
                        content: ViewContent::MarketPrices {
                            station: station.0,
                            tick,
                            payment_decimals: port
                                .credit_unit()
                                .map_or(0, |(_designation, decimals)| decimals),
                            prices,
                        },
                    }
                }
                Err(e) => refusal(*request, e.reason()),
            }
        }
        Signed::Query(QueryBody::Balance { request }) => match port.balance_view(character) {
            Ok((balance, available)) => {
                let reached = world.reached.load(Ordering::SeqCst);
                ServerMessage::View {
                    request: *request,
                    content: ViewContent::Balance {
                        tick: world.time.tick_at(clock.now_ms()).max(reached),
                        payment_decimals: port
                            .credit_unit()
                            .map_or(0, |(_designation, decimals)| decimals),
                        balance,
                        available,
                        fines: port.fines_owed(character),
                    },
                }
            }
            Err(e) => refusal(*request, e.reason()),
        },
        Signed::Query(QueryBody::PersonalItems { request }) => {
            match port.personal_storage_view(character) {
                Ok(items) => ServerMessage::View {
                    request: *request,
                    content: ViewContent::PersonalItems {
                        carried_capacity: port.personal_item_limits().map(|limits| limits.carried),
                        locker_capacity: port.personal_item_limits().map(|limits| limits.locker),
                        equipped: port
                            .personal_storage_equipped(character)
                            .ok()
                            .flatten()
                            .map(|item| item.0),
                        items: items
                            .into_iter()
                            .filter_map(|item| {
                                let location = match item.location {
                                    kernel::ItemLocation::Carried(holder) => {
                                        protocol::message::PersonalItemLocation::Carried(holder.0)
                                    }
                                    kernel::ItemLocation::Locker(holder) => {
                                        protocol::message::PersonalItemLocation::Locker(holder.0)
                                    }
                                    kernel::ItemLocation::Floor { .. }
                                    | kernel::ItemLocation::StationFloor { .. } => return None,
                                };
                                Some((item, location))
                            })
                            .map(|(item, location)| {
                                let look = world.items.of(item.item_type.0);
                                protocol::message::PersonalItemEntry {
                                    id: item.id.0,
                                    item_type: item.item_type.0,
                                    location,
                                    quantity: item.quantity,
                                    equipable: port.personal_item_equipable(item.item_type),
                                    designation: look.designation,
                                    sprite: look.sprite,
                                    functions: look.functions,
                                    uses: look
                                        .uses
                                        .into_iter()
                                        .map(|(name, params)| protocol::message::ItemUse {
                                            name,
                                            params,
                                        })
                                        .collect(),
                                    owned: item.owner == character,
                                }
                            })
                            .collect(),
                    },
                },
                Err(error) => refusal(*request, error.reason()),
            }
        }
        Signed::AuthResponse(_) | Signed::Signal(_) => unreachable!("handled above"),
    }
}

/// The executor an order names: no number, or zero, means the session's character acts itself;
/// otherwise the crew number is resolved on the vessel. `None` for a number that names no
/// member of the crew.
fn executor_of(
    port: &dyn WorldPort,
    character: EntityId,
    number: Option<u64>,
) -> Option<Option<EntityId>> {
    match number.filter(|number| *number > 0) {
        None => Some(None),
        Some(number) => crew_member(port, character, number).map(Some),
    }
}

/// The crew member a cargo order names, from its crew number: the rank from 1 in the crew of
/// the character's vessel sorted by identifier
/// (`specs/noyau/ordres-a-l-equipage.md`, section 3.2), as the message `aboard` gives it
/// (`specs/noyau/marche-de-l-equipage.md`, 3.1; the client never holds entity identifiers of
/// the crew). `None` for a number that names no member of the vessel, or the character itself.
fn crew_member(port: &dyn WorldPort, character: EntityId, number: u64) -> Option<EntityId> {
    let mut team = port.vessel_view(character).ok()?.crew;
    team.sort_by_key(|member| member.id);
    let at = usize::try_from(number).ok()?.checked_sub(1)?;
    team.get(at)
        .map(|member| member.id)
        .filter(|id| *id != character)
}

/// The request a quest intent names by its handle in the message `aboard`.
fn quest_request(port: &dyn WorldPort, character: EntityId, body: &SubmitBody) -> Option<u64> {
    let QuestPayload { quest } = serde_json::from_value(body.intent.payload.clone()).ok()?;
    // The handle depends on the requests only, not on how the items look.
    perceived_quests(port, &world::item_looks::ItemLooks::default(), character)
        .into_iter()
        .find(|(_, perceived)| perceived.handle == quest)
        .map(|(id, _)| id.0)
}

/// The requests of the inhabitants the character perceives, sorted by request, as the message
/// `aboard` lists them: the open requests of the hall the character stands in (QC-R6) and the
/// quests it accepted (`specs/noyau/quete-du-colis-personnel.md`, section 4). Their rank from 1
/// is the handle the client names a request with.
pub(crate) fn perceived_quests(
    port: &dyn WorldPort,
    items: &world::item_looks::ItemLooks,
    character: EntityId,
) -> Vec<(EntityId, protocol::message::AboardQuest)> {
    let Some(quests) = port.quests() else {
        return Vec::new();
    };
    let name = |id: EntityId| quests.inhabitant_name(id).unwrap_or_default();
    let decimals = port.credit_unit().map_or(0, |(_, decimals)| decimals);
    let whole = |sum: i64| {
        let unit = 10_i64.pow(u32::try_from(decimals).unwrap_or_default());
        u64::try_from(sum / unit).unwrap_or_default()
    };
    quests
        .requests()
        .filter_map(|(id, request)| {
            let template = quests.template(request.template)?;
            let (stage, due) = match (request.stage, request.accepted) {
                (kernel::QuestStage::Offered, _)
                    if port.in_station_port(character, request.station) =>
                {
                    ("offered", None)
                }
                (kernel::QuestStage::Accepted, Some((holder, due))) if holder == character => {
                    ("accepted", Some(due))
                }
                (kernel::QuestStage::Answered, Some((holder, due))) if holder == character => {
                    ("answered", Some(due))
                }
                _ => return None,
            };
            let (person, station) = request.meeting();
            // A band is met in space, and secret goods go through the docks: nobody awaits them.
            let here = due.is_none()
                || (request.hunt.is_none()
                    && request.smuggled.is_none()
                    && port.in_station_port(character, station)
                    && port.crew_dead_at(person).is_none());
            let place = |station| port.place_name(station).unwrap_or_default();
            let terms = port.quest_terms(character, id);
            let designation = |item: kernel::ItemTypeId| items.of(item.0).designation;
            let (reward, reward_credits) = match terms.reward {
                Some(kernel::QuestReward::Item(item)) => (Some(designation(item)), None),
                Some(kernel::QuestReward::Sum(credits)) => (None, Some(credits)),
                None => (
                    None,
                    request.smuggled.as_ref().map(|goods| whole(goods.payment)),
                ),
            };
            let [target_band, target_place, asking_state] = terms
                .target
                .map_or([const { None }; 3], |names| names.map(Some));
            let destination = request
                .smuggled
                .as_ref()
                .map_or(request.recipient_station, |goods| goods.destination);
            let smuggled =
                (request.smuggled.as_ref()).map(|goods| protocol::message::GoodsAmount {
                    good_designation: port.good_designation(goods.good).unwrap_or_default(),
                    unit: port.good_unit(goods.good).unwrap_or_default(),
                    quantity: goods.quantity,
                });
            Some((
                id,
                protocol::message::AboardQuest {
                    handle: 0,
                    stage: stage.to_string(),
                    text: template.texts.get(stage).cloned().unwrap_or_default(),
                    requester: name(request.requester),
                    recipient: name(request.recipient),
                    recipient_station: place(destination),
                    requester_station: place(request.station),
                    item: terms.wanted.map(designation),
                    target_band,
                    target_place,
                    asking_state,
                    smuggled,
                    reward,
                    reward_credits,
                    ready: terms.ready,
                    delay_ms: template
                        .delay_ticks
                        .saturating_mul(kernel::TickDuration::REGION_DEFAULT_MS),
                    due,
                    here,
                },
            ))
        })
        .enumerate()
        .map(|(rank, (id, mut quest))| {
            quest.handle = rank as u64 + 1;
            (id, quest)
        })
        .collect()
}

/// One line of the offers view (R7), its terms computed at the snapshot's tick.
fn delivery_contract(
    port: &dyn WorldPort,
    character: EntityId,
    contract: kernel::DeliveryContract,
    tick: u64,
    time_ms: i64,
) -> DeliveryContract {
    let open = contract.status == kernel::ContractStatus::Available;
    let (received, due_at) = port.delivery_progress(contract.contract);
    let quote = open
        .then(|| port.offer_quote(character, contract.contract, tick))
        .flatten();
    DeliveryContract {
        issuer: port.delivery_issuer(contract.contract).map(|id| id.0),
        reserved: port.is_contract_reserved(character, contract.contract),
        received: (received > 0).then_some(received),
        due_at,
        origin: contract.offer_station.0,
        origin_name: port.place_name(contract.offer_station).unwrap_or_default(),
        destination_counter: port.station_counter(contract.destination).map(|id| id.0),
        terms: quote.as_ref().map(|quote| OfferTerms {
            remainder: quote.remainder,
            deposit: quote.deposit,
            trip_expense: quote.trip_expense,
            crew_share: quote.crew_share,
            due_at: quote.due_at,
            penalty_rate: quote.penalty_rate,
            late_period: quote.late_period,
            max_late_periods: quote.max_late_periods,
        }),
        acceptance_deadline: port
            .delivery_schedule(contract.contract)
            .map(|schedule| schedule.acceptance_deadline),
        distance: port.distance_between(contract.offer_station, contract.destination, time_ms),
        contract: contract.contract.0,
        destination: contract.destination.0,
        destination_name: port.place_name(contract.destination).unwrap_or_default(),
        good: contract.good,
        good_designation: port.good_designation(contract.good).unwrap_or_default(),
        unit: port.good_unit(contract.good).unwrap_or_default(),
        quantity: contract.quantity,
        // An open offer pays what its remainder would bring, as its other terms.
        payment: quote.map_or(contract.payment, |quote| quote.payment),
        vessel: contract.vessel.map(|id| id.0),
        container: contract.container.map(|id| id.0),
        status: match contract.status {
            kernel::ContractStatus::Available => "available",
            kernel::ContractStatus::Accepted => "accepted",
            kernel::ContractStatus::Allotted => "allotted",
            kernel::ContractStatus::Defaulted => "defaulted",
            kernel::ContractStatus::Completed => "completed",
            kernel::ContractStatus::Failed => "failed",
            kernel::ContractStatus::Seized => "seized",
            kernel::ContractStatus::Expired => "expired",
        }
        .to_owned(),
    }
}

fn submit(
    port: &mut dyn WorldPort,
    time: WorldTime,
    intent_tick: u64,
    character: EntityId,
    body: &SubmitBody,
    logs: Logs,
) -> ServerMessage {
    let request = body.request;
    let malformed = || refusal(request, reason::MALFORMED);
    if body.intent.type_version != 1 || !valid_client_id(&body.intent_id) {
        return malformed();
    }
    let intent_body = match body.intent.kind.as_str() {
        "logbook.entry.add" => match logbook_entry(port, character, body) {
            Ok(intent_body) => intent_body,
            Err(refused) => return *refused,
        },
        "character.room.move" => {
            match serde_json::from_value::<MovePayload>(body.intent.payload.clone()) {
                Ok(MovePayload { room }) if !room.is_empty() => {
                    kernel::IntentBody::RoomMove { room }
                }
                _ => return malformed(),
            }
        }
        "character.projectile.hit.report" => {
            match serde_json::from_value::<ProjectileHitPayload>(body.intent.payload.clone()) {
                Ok(ProjectileHitPayload { member }) if member > 0 => {
                    kernel::IntentBody::ProjectileHit { member }
                }
                _ => return malformed(),
            }
        }
        "station.character.hit.report" => {
            match serde_json::from_value::<StationCharacterHitPayload>(body.intent.payload.clone())
            {
                Ok(StationCharacterHitPayload { handle }) if handle > 0 => {
                    kernel::IntentBody::StationCharacterHit { handle }
                }
                _ => return malformed(),
            }
        }
        "contact.report" => {
            match serde_json::from_value::<ContactPayload>(body.intent.payload.clone()) {
                Ok(ContactPayload {
                    kind,
                    target,
                    aux,
                    station,
                    room,
                    shot,
                    counter,
                }) => kernel::IntentBody::Contact {
                    kind,
                    target,
                    aux,
                    station,
                    room,
                    shot,
                    counter,
                },
                _ => return malformed(),
            }
        }
        "contact.repair" => {
            match serde_json::from_value::<ContactRepairPayload>(body.intent.payload.clone()) {
                Ok(payload) => kernel::IntentBody::ContactRepair {
                    target: payload.target,
                    station: payload.station,
                    room: payload.room,
                },
                _ => return malformed(),
            }
        }
        "station.police.contact.report" => {
            match serde_json::from_value::<StationCharacterHitPayload>(body.intent.payload.clone())
            {
                Ok(StationCharacterHitPayload { handle }) if handle > 0 => {
                    kernel::IntentBody::StationPoliceContact { officer: handle }
                }
                _ => return malformed(),
            }
        }
        "station.police.escort.report" => {
            match serde_json::from_value::<PoliceEscortPayload>(body.intent.payload.clone()) {
                Ok(PoliceEscortPayload {
                    module,
                    x_mm,
                    y_mm,
                    arrived,
                }) if x_mm >= 0 && y_mm >= 0 => kernel::IntentBody::StationPoliceEscort {
                    module,
                    x_mm,
                    y_mm,
                    arrived,
                },
                _ => return malformed(),
            }
        }
        "station.canteen.meal.order" => {
            #[derive(serde::Deserialize)]
            #[serde(deny_unknown_fields)]
            struct MealPayload {
                module: u32,
            }
            match serde_json::from_value::<MealPayload>(body.intent.payload.clone()) {
                Ok(MealPayload { module }) => kernel::IntentBody::CanteenMealOrder { module },
                _ => return malformed(),
            }
        }
        "character.meal.eat" => {
            #[derive(serde::Deserialize)]
            #[serde(deny_unknown_fields)]
            struct EatPayload {
                coffee: bool,
            }
            match serde_json::from_value::<EatPayload>(body.intent.payload.clone()) {
                Ok(EatPayload { coffee }) => kernel::IntentBody::MealEaten { coffee },
                _ => return malformed(),
            }
        }
        "character.rest.change" => {
            #[derive(serde::Deserialize)]
            #[serde(deny_unknown_fields)]
            struct RestPayload {
                asleep: bool,
            }
            match serde_json::from_value::<RestPayload>(body.intent.payload.clone()) {
                Ok(RestPayload { asleep }) => kernel::IntentBody::Rest {
                    rest: if asleep {
                        kernel::Rest::Asleep
                    } else {
                        kernel::Rest::Awake
                    },
                },
                _ => return malformed(),
            }
        }
        "character.recover" => {
            #[derive(serde::Deserialize)]
            #[serde(deny_unknown_fields)]
            struct RecoverPayload {}
            match serde_json::from_value::<RecoverPayload>(body.intent.payload.clone()) {
                Ok(RecoverPayload {}) => kernel::IntentBody::Recover,
                _ => return malformed(),
            }
        }
        "station.clinic.care.order" => {
            #[derive(serde::Deserialize)]
            #[serde(deny_unknown_fields)]
            struct CarePayload {
                module: u32,
            }
            match serde_json::from_value::<CarePayload>(body.intent.payload.clone()) {
                Ok(CarePayload { module }) => kernel::IntentBody::ClinicCareOrder { module },
                _ => return malformed(),
            }
        }
        "station.shop.item.order" => {
            #[derive(serde::Deserialize)]
            #[serde(deny_unknown_fields)]
            struct ShopPayload {
                module: u32,
                offer: u64,
            }
            match serde_json::from_value::<ShopPayload>(body.intent.payload.clone()) {
                Ok(ShopPayload { module, offer }) => {
                    kernel::IntentBody::ShopItemOrder { module, offer }
                }
                _ => return malformed(),
            }
        }
        "station.shop.vessel.order" => {
            #[derive(serde::Deserialize)]
            #[serde(deny_unknown_fields)]
            struct VesselPayload {
                module: u32,
                offer: u64,
                trade_in: bool,
            }
            match serde_json::from_value::<VesselPayload>(body.intent.payload.clone()) {
                Ok(VesselPayload {
                    module,
                    offer,
                    trade_in,
                }) => kernel::IntentBody::VesselOrder {
                    module,
                    offer,
                    trade_in,
                },
                _ => return malformed(),
            }
        }
        "station.shop.equipment.order" => {
            #[derive(serde::Deserialize)]
            #[serde(deny_unknown_fields)]
            struct EquipmentPayload {
                module: u32,
                offer: u64,
            }
            match serde_json::from_value::<EquipmentPayload>(body.intent.payload.clone()) {
                Ok(EquipmentPayload { module, offer }) => {
                    kernel::IntentBody::EquipmentOrder { module, offer }
                }
                _ => return malformed(),
            }
        }
        "station.shop.vessel.command" => {
            #[derive(serde::Deserialize)]
            #[serde(deny_unknown_fields)]
            struct CommandPayload {
                module: u32,
                vessel: u64,
            }
            match serde_json::from_value::<CommandPayload>(body.intent.payload.clone()) {
                Ok(CommandPayload { module, vessel }) => kernel::IntentBody::VesselCommand {
                    module,
                    vessel: kernel::EntityId(vessel),
                },
                _ => return malformed(),
            }
        }
        "station.police.bail.pay" => {
            if body
                .intent
                .payload
                .as_object()
                .is_none_or(|value| !value.is_empty())
            {
                return malformed();
            }
            kernel::IntentBody::StationPoliceBail
        }
        kind @ ("door.hit"
        | "door.repair"
        | "door.cancel"
        | "door.worker-arrived"
        | "door.worker-flee"
        | "door.worker-hit"
        | "door.worker-home") => {
            match serde_json::from_value::<DoorPayload>(body.intent.payload.clone()) {
                Ok(DoorPayload {
                    station,
                    first,
                    second,
                    side,
                    generation,
                }) if side <= 1 && !first.is_empty() && !second.is_empty() => {
                    let Some(action) = kernel::DoorAction::parse(&kind["door.".len()..]) else {
                        return malformed();
                    };
                    kernel::IntentBody::Door {
                        station,
                        first,
                        second,
                        side,
                        generation,
                        action,
                    }
                }
                _ => return malformed(),
            }
        }
        "station.shot.fire" => {
            match serde_json::from_value::<StationShotPayload>(body.intent.payload.clone()) {
                Ok(StationShotPayload { module, x_mm, y_mm }) if x_mm >= 0 && y_mm >= 0 => {
                    kernel::IntentBody::StationShotFired { module, x_mm, y_mm }
                }
                _ => return malformed(),
            }
        }
        "station.presence.report" => {
            match serde_json::from_value::<StationPresencePayload>(body.intent.payload.clone()) {
                Ok(StationPresencePayload {
                    module,
                    x_mm,
                    y_mm,
                    armed,
                    present,
                }) if x_mm >= 0 && y_mm >= 0 => kernel::IntentBody::StationPresence {
                    module,
                    x_mm,
                    y_mm,
                    armed,
                    present,
                },
                _ => return malformed(),
            }
        }
        "crew.invite" => {
            #[derive(serde::Deserialize)]
            #[serde(deny_unknown_fields)]
            struct InvitePayload {
                name: String,
            }
            let Ok(InvitePayload { name }) =
                serde_json::from_value::<InvitePayload>(body.intent.payload.clone())
            else {
                return malformed();
            };
            // The client knows the others by name only.
            match port
                .players_in_port(character)
                .into_iter()
                .find(|player| player.name == name)
            {
                Some(player) => kernel::IntentBody::CrewInvite {
                    character: player.character,
                },
                None => return refusal(request, "crew.not_in_port"),
            }
        }
        "crew.invite.answer" => {
            #[derive(serde::Deserialize)]
            #[serde(deny_unknown_fields)]
            struct AnswerPayload {
                accepted: bool,
            }
            match serde_json::from_value(body.intent.payload.clone()) {
                Ok(AnswerPayload { accepted }) => kernel::IntentBody::CrewInviteAnswer { accepted },
                _ => return malformed(),
            }
        }
        "crew.leave" => {
            if body
                .intent
                .payload
                .as_object()
                .is_none_or(|value| !value.is_empty())
            {
                return malformed();
            }
            kernel::IntentBody::CrewLeave
        }
        "crew.dismiss" => {
            #[derive(serde::Deserialize)]
            #[serde(deny_unknown_fields)]
            struct DismissPayload {
                member: u64,
            }
            match serde_json::from_value(body.intent.payload.clone()) {
                Ok(DismissPayload { member }) => kernel::IntentBody::CrewDismiss { member },
                _ => return malformed(),
            }
        }
        "station.passer.hit.report" => {
            match serde_json::from_value::<StationPasserHitPayload>(body.intent.payload.clone()) {
                Ok(StationPasserHitPayload { slot, x_mm, y_mm }) if x_mm >= 0 && y_mm >= 0 => {
                    kernel::IntentBody::StationPasserHit { slot, x_mm, y_mm }
                }
                _ => return malformed(),
            }
        }
        "personal_item.transfer" => {
            let Ok(payload) =
                serde_json::from_value::<PersonalItemTransferPayload>(body.intent.payload.clone())
            else {
                return malformed();
            };
            let item = match (payload.item, payload.corpse, payload.station_corpse) {
                (Some(item), None, None) if item > 0 => Some(kernel::ItemId(item)),
                (None, Some(member), None) if member > 0 => {
                    port.crew_uniform_item(character, member)
                }
                (None, None, Some(handle)) if handle > 0 => {
                    port.station_uniform_item(character, handle)
                }
                _ => None,
            };
            let destination = match (payload.target.as_str(), payload.to) {
                ("carried", None) => Some(kernel::ItemLocation::Carried(character)),
                ("locker", None) => Some(kernel::ItemLocation::Locker(character)),
                ("floor", None) => port.floor_of(character),
                ("give", Some(member)) => {
                    crew_member(port, character, member).map(kernel::ItemLocation::Carried)
                }
                _ => None,
            };
            match (item, destination) {
                (Some(item), Some(destination)) => {
                    kernel::IntentBody::PersonalItemTransfer { item, destination }
                }
                _ => return malformed(),
            }
        }
        "personal_item.equip" => {
            match serde_json::from_value::<PersonalItemEquipPayload>(body.intent.payload.clone()) {
                Ok(PersonalItemEquipPayload {
                    item: Some(item),
                    uniform: None,
                }) if item > 0 => kernel::IntentBody::PersonalItemEquip {
                    item: Some(kernel::ItemId(item)),
                },
                Ok(PersonalItemEquipPayload {
                    item: None,
                    uniform: Some(handle),
                }) => match port.uniform_choice(character, handle) {
                    Some(item) => kernel::IntentBody::PersonalItemEquip { item },
                    None => return malformed(),
                },
                Ok(PersonalItemEquipPayload {
                    item: None,
                    uniform: None,
                }) => kernel::IntentBody::PersonalItemEquip { item: None },
                _ => return malformed(),
            }
        }
        "quest.accept" => match quest_request(port, character, body) {
            Some(request) => kernel::IntentBody::QuestAccept { request },
            None => return malformed(),
        },
        "quest.deliver" => match quest_request(port, character, body) {
            Some(request) => kernel::IntentBody::QuestDeliver { request },
            None => return malformed(),
        },
        "commerce.clerk.hit.report" => {
            match serde_json::from_value::<ClerkHitPayload>(body.intent.payload.clone()) {
                Ok(ClerkHitPayload { counter, issuer }) if counter > 0 => match issuer {
                    Some(issuer) if issuer > 0 => kernel::IntentBody::FactionClerkHit {
                        counter: EntityId(counter),
                        issuer: EntityId(issuer),
                    },
                    None => kernel::IntentBody::ClerkHit {
                        counter: EntityId(counter),
                    },
                    _ => return malformed(),
                },
                _ => return malformed(),
            }
        }
        "crew.order.give" => {
            match serde_json::from_value::<CrewOrderPayload>(body.intent.payload.clone()) {
                Ok(payload) => {
                    let member = payload.member;
                    let by_intercom = payload.intercom;
                    match payload.command() {
                        Some(command) => kernel::IntentBody::CrewOrder {
                            member,
                            command,
                            by_intercom,
                        },
                        None => return malformed(),
                    }
                }
                _ => return malformed(),
            }
        }
        "vessel.departure.order" => {
            match serde_json::from_value::<DeparturePayload>(body.intent.payload.clone()) {
                Ok(DeparturePayload {
                    destination,
                    acceleration_mm_s2,
                }) if !destination.is_empty() && acceleration_mm_s2 > 0 => {
                    kernel::IntentBody::DepartureOrder {
                        destination,
                        acceleration_mm_s2,
                    }
                }
                _ => return malformed(),
            }
        }
        "vessel.nav.reset" => kernel::IntentBody::NavReset,
        "vessel.transponder.set" | "vessel.radar.set" => {
            #[derive(serde::Deserialize)]
            #[serde(deny_unknown_fields)]
            struct SwitchPayload {
                on: bool,
            }
            match serde_json::from_value(body.intent.payload.clone()) {
                Ok(SwitchPayload { on }) if body.intent.kind == "vessel.radar.set" => {
                    kernel::IntentBody::RadarSet { on }
                }
                Ok(SwitchPayload { on }) => kernel::IntentBody::TransponderSet { on },
                Err(_) => return malformed(),
            }
        }
        "vessel.torpedo.launch" => kernel::IntentBody::TorpedoLaunch,
        "vessel.refuel.request" => kernel::IntentBody::RefuelRequest,
        "vessel.join" => {
            #[derive(serde::Deserialize)]
            #[serde(deny_unknown_fields)]
            struct JoinPayload {
                registration: String,
                acceleration_mm_s2: i64,
            }
            match serde_json::from_value(body.intent.payload.clone()) {
                Ok(JoinPayload {
                    registration,
                    acceleration_mm_s2,
                }) => kernel::IntentBody::VesselJoin {
                    registration,
                    acceleration_mm_s2,
                },
                Err(_) => return malformed(),
            }
        }
        "vessel.circle" => {
            #[derive(serde::Deserialize)]
            #[serde(deny_unknown_fields)]
            struct CirclePayload {
                radius_m: i64,
                lap_s: i64,
                #[serde(default)]
                retrograde: bool,
            }
            match serde_json::from_value(body.intent.payload.clone()) {
                Ok(CirclePayload {
                    radius_m,
                    lap_s,
                    retrograde,
                }) => kernel::IntentBody::VesselCircle {
                    radius_m,
                    lap_s,
                    retrograde,
                },
                Err(_) => return malformed(),
            }
        }
        "vessel.fuel.give" => {
            #[derive(serde::Deserialize)]
            #[serde(deny_unknown_fields)]
            struct GivePayload {
                registration: String,
                quantity_kg: i64,
            }
            match serde_json::from_value(body.intent.payload.clone()) {
                Ok(GivePayload {
                    registration,
                    quantity_kg,
                }) => kernel::IntentBody::FuelGive {
                    registration,
                    quantity: quantity_kg,
                },
                Err(_) => return malformed(),
            }
        }
        "vessel.interception.resolve" => {
            #[derive(serde::Deserialize)]
            #[serde(deny_unknown_fields)]
            struct ResolvePayload {
                outcome: String,
                damaged: Vec<String>,
            }
            let Ok(ResolvePayload { outcome, damaged }) =
                serde_json::from_value(body.intent.payload.clone())
            else {
                return malformed();
            };
            let Some(outcome) = kernel::Outcome::from_name(&outcome) else {
                return malformed();
            };
            let mut damage = kernel::Damage::default();
            for system in &damaged {
                match system.as_str() {
                    "propulsion" => damage.propulsion = true,
                    "turret" => damage.turret = true,
                    "radar" => damage.radar = true,
                    _ => return malformed(),
                }
            }
            kernel::IntentBody::InterceptionResolve { outcome, damage }
        }
        "vessel.clearance.order" => {
            match serde_json::from_value::<ClearancePayload>(body.intent.payload.clone()) {
                Ok(ClearancePayload {
                    destination,
                    acceleration_mm_s2,
                    distance_m,
                }) if !destination.is_empty() && acceleration_mm_s2 > 0 && distance_m > 0 => {
                    kernel::IntentBody::ClearanceOrder {
                        destination,
                        acceleration_mm_s2,
                        distance_m,
                    }
                }
                _ => return malformed(),
            }
        }
        "vessel.jump.order" => {
            match serde_json::from_value::<JumpPayload>(body.intent.payload.clone()) {
                Ok(JumpPayload {
                    destination,
                    overdrive_pct,
                    altitude_m,
                    retrograde,
                }) if !destination.is_empty() => kernel::IntentBody::JumpOrder {
                    destination,
                    overdrive_pct,
                    orbit: altitude_m.map(|altitude_m| kernel::OrbitOrder {
                        altitude_m,
                        retrograde,
                    }),
                },
                _ => return malformed(),
            }
        }
        "cargo.container.load" => {
            match serde_json::from_value::<CargoLoadPayload>(body.intent.payload.clone()) {
                Ok(payload)
                    if payload.container > 0 && payload.good >= 0 && payload.quantity > 0 =>
                {
                    let Some(executor) = executor_of(port, character, payload.executor) else {
                        return malformed();
                    };
                    kernel::IntentBody::CargoLoad {
                        container: EntityId(payload.container),
                        good: payload.good,
                        quantity: payload.quantity,
                        executor,
                    }
                }
                _ => return malformed(),
            }
        }
        "cargo.container.unload" => {
            match serde_json::from_value::<CargoUnloadPayload>(body.intent.payload.clone()) {
                Ok(payload) if payload.container > 0 && payload.quantity > 0 => {
                    let Some(executor) = executor_of(port, character, payload.executor) else {
                        return malformed();
                    };
                    kernel::IntentBody::CargoUnload {
                        container: EntityId(payload.container),
                        quantity: payload.quantity,
                        executor,
                    }
                }
                _ => return malformed(),
            }
        }
        "handling.begin" => {
            match serde_json::from_value::<HandlingBeginPayload>(body.intent.payload.clone()) {
                Ok(payload)
                    if payload.container > 0
                        && (payload.direction == 0 || payload.direction == 1) =>
                {
                    let Some(executor) = executor_of(port, character, payload.executor) else {
                        return malformed();
                    };
                    kernel::IntentBody::HandlingBegin {
                        container: EntityId(payload.container),
                        direction: payload.direction,
                        executor,
                    }
                }
                _ => return malformed(),
            }
        }
        "handling.transfer" => {
            match serde_json::from_value::<HandlingTransferPayload>(body.intent.payload.clone()) {
                Ok(payload)
                    if payload.container > 0
                        && (payload.direction == 0 || payload.direction == 1) =>
                {
                    kernel::IntentBody::HandlingTransfer {
                        container: EntityId(payload.container),
                        direction: payload.direction,
                        slot: payload.slot,
                    }
                }
                _ => return malformed(),
            }
        }
        "handling.place" => {
            match serde_json::from_value::<HandlingPlacePayload>(body.intent.payload.clone()) {
                Ok(payload) => kernel::IntentBody::HandlingPlace {
                    task: payload.task,
                    slot: payload.slot,
                },
                _ => return malformed(),
            }
        }
        "handling.complete" | "handling.cancel" => {
            match serde_json::from_value::<HandlingTaskPayload>(body.intent.payload.clone()) {
                Ok(payload) if body.intent.kind == "handling.complete" => {
                    kernel::IntentBody::HandlingComplete { task: payload.task }
                }
                Ok(payload) => kernel::IntentBody::HandlingCancel { task: payload.task },
                _ => return malformed(),
            }
        }
        "ramp.command" => {
            match serde_json::from_value::<RampCommandPayload>(body.intent.payload.clone()) {
                Ok(payload) => kernel::IntentBody::RampCommand { open: payload.open },
                _ => return malformed(),
            }
        }
        "container.unlock" => {
            match serde_json::from_value::<ContainerUnlockPayload>(body.intent.payload.clone()) {
                Ok(payload) if payload.container > 0 => kernel::IntentBody::ContainerUnlock {
                    container: EntityId(payload.container),
                },
                _ => return malformed(),
            }
        }
        "delivery.contract.accept" => {
            match serde_json::from_value::<DeliveryContractAcceptPayload>(
                body.intent.payload.clone(),
            ) {
                Ok(payload)
                    if payload.contract > 0
                        && payload.vessel > 0
                        && payload.container.is_none_or(|container| container > 0)
                        && payload.quantity.is_none_or(|quantity| quantity > 0) =>
                {
                    kernel::IntentBody::DeliveryContractAccept {
                        contract: EntityId(payload.contract),
                        vessel: EntityId(payload.vessel),
                        container: payload.container.map(EntityId),
                        quantity: payload.quantity,
                    }
                }
                _ => return malformed(),
            }
        }
        "commerce.counter.enter" => {
            match serde_json::from_value::<CounterEnterPayload>(body.intent.payload.clone()) {
                Ok(payload) if payload.counter > 0 && payload.issuer.is_none_or(|id| id > 0) => {
                    kernel::IntentBody::CounterEnter {
                        issuer: payload.issuer.map(EntityId),
                        counter: EntityId(payload.counter),
                    }
                }
                _ => return malformed(),
            }
        }
        "commerce.counter.leave" => kernel::IntentBody::CounterLeave,
        "commerce.terminal.open" => kernel::IntentBody::TerminalOpen,
        "cargo.container.restage" => kernel::IntentBody::ContainersRestage,
        "delivery.basket.submit" => {
            match serde_json::from_value::<BasketSubmitPayload>(body.intent.payload.clone()) {
                Ok(payload)
                    if payload.vessel > 0
                        && payload.lines.iter().all(|line| {
                            line.contract > 0
                                && line.container.is_none_or(|container| container > 0)
                                && line.quantity.is_none_or(|quantity| quantity > 0)
                        }) =>
                {
                    kernel::IntentBody::BasketSubmit {
                        vessel: EntityId(payload.vessel),
                        lines: payload
                            .lines
                            .into_iter()
                            .map(|line| kernel::BasketLine {
                                contract: EntityId(line.contract),
                                container: line.container.map(EntityId),
                                quantity: line.quantity,
                            })
                            .collect(),
                    }
                }
                _ => return malformed(),
            }
        }
        "delivery.documents.present" => {
            match serde_json::from_value::<DeliveryDocumentsPayload>(body.intent.payload.clone()) {
                Ok(payload)
                    if payload.contract > 0
                        && payload.destination > 0
                        && payload.good >= 0
                        && payload.quantity >= 0
                        && payload.container > 0 =>
                {
                    kernel::IntentBody::DeliveryDocumentsPresent {
                        contract: EntityId(payload.contract),
                        destination: EntityId(payload.destination),
                        good: payload.good,
                        quantity: payload.quantity,
                        container: EntityId(payload.container),
                    }
                }
                _ => return malformed(),
            }
        }
        "delivery.inspection.request" => {
            match serde_json::from_value::<DeliveryInspectionPayload>(body.intent.payload.clone()) {
                Ok(payload) if payload.contract > 0 => {
                    kernel::IntentBody::DeliveryInspectionRequest {
                        contract: EntityId(payload.contract),
                    }
                }
                _ => return malformed(),
            }
        }
        "delivery.cargo.seize" => {
            match serde_json::from_value::<DeliveryInspectionPayload>(body.intent.payload.clone()) {
                Ok(payload) if payload.contract > 0 => kernel::IntentBody::DeliveryCargoSeize {
                    contract: EntityId(payload.contract),
                },
                _ => return malformed(),
            }
        }
        "delivery.contract.close_partial" => {
            match serde_json::from_value::<DeliveryInspectionPayload>(body.intent.payload.clone()) {
                Ok(payload) if payload.contract > 0 => {
                    kernel::IntentBody::DeliveryContractClosePartial {
                        contract: EntityId(payload.contract),
                    }
                }
                _ => return malformed(),
            }
        }
        "vessel.thrust" => match serde_json::from_value(body.intent.payload.clone()) {
            Ok(ThrustPayload::Auto {}) => kernel::IntentBody::ThrustCommand { manual: None },
            Ok(ThrustPayload::Manual { setpoint, backward }) => kernel::IntentBody::ThrustCommand {
                manual: Some(kernel::ManualCommand { setpoint, backward }),
            },
            Err(_) => return malformed(),
        },
        "system.control.activate" => {
            match serde_json::from_value::<SystemActivatePayload>(body.intent.payload.clone()) {
                Ok(payload) if !payload.subject.is_empty() && !payload.operation.is_empty() => {
                    kernel::IntentBody::SystemControlActivate {
                        subject: payload.subject,
                        operation: payload.operation,
                    }
                }
                _ => return malformed(),
            }
        }
        _ => return malformed(),
    };
    let intent = Intent {
        intent_id: format!("{}:{}", character.0, body.intent_id),
        character,
        session_character: character,
        body: intent_body,
    };
    let accepted = ServerMessage::IntentResult {
        request,
        outcome: Outcome::Accepted,
        reason: None,
    };
    match port.intent_status(&intent) {
        PortStatus::Same => {
            logs.write(
                Category::IntentReceived,
                Level::Info,
                format_args!("Intention de la requête {request} déjà traitée",),
            );
            accepted
        }
        PortStatus::Different => refusal(request, reason::INTENT_ID_REUSED),
        PortStatus::Unknown => {
            // The tick is read inside the guard, at the moment of writing; never before the tick
            // the advance task reached (specs/noyau/avance-du-monde.md, section 3.3).
            let tick = intent_tick;
            match port.submit_intent(tick, &intent) {
                Ok(()) => {
                    if let Err(error) = port.advance_port_police(tick, time) {
                        logs.write(
                            Category::World,
                            Level::Error,
                            format_args!("Port police could not advance: {error}"),
                        );
                    }
                    accepted
                }
                Err(kernel::IntentRejection::Basket(reviews)) => ServerMessage::BasketRevised {
                    request,
                    lines: reviews.into_iter().map(basket_line_review).collect(),
                },
                Err(e) => ServerMessage::IntentResult {
                    request,
                    outcome: Outcome::Rejected,
                    reason: Some(e.reason().to_owned()),
                },
            }
        }
    }
}

/// A line of a refused basket for the client: its verdict as a stable key.
fn basket_line_review(review: kernel::LineReview) -> BasketLineReview {
    let (verdict, available) = match review.verdict {
        kernel::LineVerdict::Accepted => ("accepted", None),
        kernel::LineVerdict::Unavailable => ("unavailable", None),
        kernel::LineVerdict::WrongContainer => ("wrong_container", None),
        kernel::LineVerdict::Reduced { available } => ("reduced", Some(available)),
        kernel::LineVerdict::Capacity { available } => ("capacity", Some(available)),
        kernel::LineVerdict::Deposit => ("deposit", None),
    };
    BasketLineReview {
        contract: review.line.contract.0,
        container: review.line.container.map(|container| container.0),
        quantity: review.line.quantity,
        verdict: verdict.to_owned(),
        available,
    }
}

/// The body of a `logbook.entry.add` v1 intent, or the refusal to send.
fn logbook_entry(
    port: &dyn WorldPort,
    character: EntityId,
    body: &SubmitBody,
) -> Result<kernel::IntentBody, Box<ServerMessage>> {
    let request = body.request;
    let malformed = || refusal(request, reason::MALFORMED);
    let Ok(payload) = serde_json::from_value::<AddPayload>(body.intent.payload.clone()) else {
        return Err(Box::new(malformed()));
    };
    // The kernel identifier is prefixed by the character, not the account: a character that
    // changes hands keeps its history (S11 f).
    let Some(logbook) = payload
        .logbook
        .map(EntityId)
        .or_else(|| port.logbook_held_by(character))
    else {
        // No logbook held: the refusal of a foreign logbook, so no oracle.
        return Err(Box::new(ServerMessage::IntentResult {
            request,
            outcome: Outcome::Rejected,
            reason: Some(
                kernel::IntentRejection::AuthorNotRightsHolder
                    .reason()
                    .to_owned(),
            ),
        }));
    };
    Ok(kernel::IntentBody::LogbookEntryAdd {
        logbook,
        category: payload.category,
        claim: payload.claim,
    })
}

/// An entry of the kernel view as the protocol sends it: no fact, no cause, no account.
fn entry(e: kernel::EntryView) -> Entry {
    Entry {
        index: e.index,
        category: e.category,
        tick: e.tick,
        author: match e.author {
            kernel::AuthorView::Character(c) => Author::Character(CharacterAuthor {
                character: c.id.0,
                name: c.name,
            }),
            kernel::AuthorView::Robot => Author::Robot(RobotMarker::Robot),
        },
        content: match e.content {
            kernel::ContentView::Claim(c) => Content::Claim(ClaimContent {
                claim: protocol::message::Claim {
                    kind: c.claim_type,
                    params: serde_json::Value::Object(
                        c.params.into_iter().map(|(k, v)| (k, param(v))).collect(),
                    ),
                },
            }),
            kernel::ContentView::Message { message_id, params } => {
                Content::Message(MessageContent {
                    message_id,
                    params: serde_json::to_value(params).expect("message parameters"),
                })
            }
        },
    }
}

/// A claim parameter on the wire: `{"id", "name"}` for an entity, a string for a text.
fn param(v: kernel::ParamView) -> serde_json::Value {
    match v {
        kernel::ParamView::Entity(e) => serde_json::json!({"id": e.id.0, "name": e.name}),
        kernel::ParamView::Text(t) => serde_json::Value::String(t),
    }
}

fn vessel_property(p: kernel::VesselPropertyView) -> VesselProperty {
    VesselProperty {
        property: p.property,
        designation: p.designation,
        unit: p.unit,
        class_value: p.class_value,
        value: p.value,
    }
}

fn vessel_category(c: kernel::VesselCategoryView) -> VesselCategory {
    VesselCategory {
        category: c.category,
        systems: c
            .systems
            .into_iter()
            .map(|s| VesselSystem {
                onboard_system: s.onboard_system,
                designation: s.designation,
                count: s.count,
            })
            .collect(),
    }
}

fn vessel_module(m: kernel::VesselModuleView) -> VesselModule {
    VesselModule {
        module: m.module,
        designation: m.designation,
        count: m.count,
    }
}

/// The state-dependent pieces of a vessel view, as the protocol carries them.
pub(crate) fn vessel_plan(plan: kernel::VesselPlanView) -> VesselPlan {
    VesselPlan {
        pieces: plan
            .pieces
            .into_iter()
            .map(|piece| VesselPiece {
                piece: piece.piece,
                kind: piece.kind,
                module: piece.module,
                category: piece.category,
            })
            .collect(),
    }
}
