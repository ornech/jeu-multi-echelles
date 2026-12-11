//! Supply services (specs/noyau/service-de-ravitaillement.md): a carrier flies between two
//! stations, buys what one lacks and the other has in excess, and unloads it. The component
//! computes what the rules read and carries out what they decide: it moves goods, credits and
//! vessels only through the facts of their components, which keep their checks. Integers only;
//! no value of the world.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::cmp::Reverse;

use serde::Serialize;

use crate::cargo::{CONTAINER_UNLOADED, Cargo};
use crate::creation::{Entities, EntityKind};
use crate::credit::{CONTAINER_PURCHASED, Credit};
use crate::fact::{EntityId, Fact, FactPayload};
use crate::flight::{self, DESTINATION_PROGRAMMED, DOCKING_COMPLETED, Flight, REFUEL_COMPLETED};
use crate::market::{ComponentFact, Market, PERIOD_DUE, as_pairs};
use crate::population::Population;
use crate::rule::{DeclaredFact, TypeRef};
use crate::space::Space;
use crate::time::TickDuration;

const SERVICE_DECLARED: &str = "supply.service.declared";
const CALL_DUE: &str = "supply.call.due";
const CALL_ASSESSED: &str = "supply.call.assessed";
const CONTAINER_DUE: &str = "supply.container.due";
const CONTAINER_ASSESSED: &str = "supply.container.assessed";
const VERSION: u32 = 1;
const TICK_MS: i64 = TickDuration::REGION_DEFAULT_MS as i64;
const PER_MILLE: i128 = 1_000;
/// What stands for a quantity without limit: a rule can still add a capacity to it.
const UNBOUNDED: i64 = i64::MAX / 2;

/// Why the declaration of a service was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SupplyError {
    UnknownVessel,
    ServiceExists,
    NoContainer,
    UnknownStation,
    SameStation,
    UnattachedStation,
    NoAccount,
    BadValue,
    /// The type definition of the fact lacks a field the component needs.
    MissingField,
}

impl SupplyError {
    /// Refusal code of section 3.9.
    pub fn code(self) -> &'static str {
        match self {
            Self::UnknownVessel => "supply_unknown_vessel",
            Self::ServiceExists => "supply_service_exists",
            Self::NoContainer => "supply_no_container",
            Self::UnknownStation => "supply_unknown_station",
            Self::SameStation => "supply_same_station",
            Self::UnattachedStation => "supply_unattached_station",
            Self::NoAccount => "supply_no_account",
            Self::BadValue => "supply_bad_value",
            Self::MissingField => "champs_non_conformes",
        }
    }
}

/// A moment the service acts at, and the fact that makes it act.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Moment {
    tick: u64,
    cause: String,
}

/// A purchase decided and not yet written.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Order {
    container: i64,
    seller: i64,
    buyer: i64,
    good: i64,
}

/// What a carrier is doing.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
enum Activity {
    #[default]
    Idle,
    /// A call waits for the answer of its rule.
    Calling { due: String },
    /// A container is being loaded; `cause` is the decision that started it.
    Loading(Moment),
    /// A container waits for the quantity its rule gives.
    Filling {
        due: String,
        order: Order,
        cause: String,
    },
    Buying {
        at: Moment,
        order: Order,
        quantity: i64,
    },
    /// The carrier refuels, then leaves for its other station.
    Departing(Moment),
    /// A container is being unloaded; `cause` is the docking.
    Unloading(Moment),
}

/// The order in which what is owed at a tick is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Rank {
    /// A purchase or a departure already decided.
    Action,
    /// The end of a loading or of an unloading.
    Operation,
    Call,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Service {
    stations: [EntityId; 2],
    acceleration: i64,
    handling_ms: i64,
    /// Tick of the last call: one per tick at most.
    called: Option<u64>,
    /// What calls the carrier at a tick, if it is free then.
    trigger: Option<Moment>,
    activity: Activity,
}

impl Service {
    fn other(&self, station: EntityId) -> Option<EntityId> {
        match self.stations {
            [first, second] if first == station => Some(second),
            [first, second] if second == station => Some(first),
            _ => None,
        }
    }

    /// When the carrier has something to do, and in which rank.
    fn owed(&self) -> impl Iterator<Item = (u64, Rank)> {
        let activity = match &self.activity {
            Activity::Buying { at, .. } | Activity::Departing(at) => Some((at.tick, Rank::Action)),
            Activity::Loading(end) | Activity::Unloading(end) => Some((end.tick, Rank::Operation)),
            Activity::Idle | Activity::Calling { .. } | Activity::Filling { .. } => None,
        };
        let call = self.trigger.as_ref().map(|t| (t.tick, Rank::Call));
        activity.into_iter().chain(call)
    }

    /// The tick an operation started at `tick` ends at.
    fn end_of_operation(&self, tick: u64) -> u64 {
        // A declared duration is positive; it is rounded up to a whole tick.
        let ticks = (self.handling_ms - 1).div_euclid(TICK_MS) + 1;
        tick.saturating_add(ticks.unsigned_abs())
    }
}

/// What the component reads outside itself.
pub(crate) struct Around<'a> {
    pub(crate) entities: &'a Entities,
    pub(crate) market: &'a Market,
    pub(crate) population: &'a Population,
    pub(crate) cargo: &'a Cargo,
    pub(crate) credit: &'a Credit,
    pub(crate) space: &'a Space,
    pub(crate) flight: &'a Flight,
    pub(crate) flying: flight::Around<'a>,
}

/// What a station lacks of a good the other holds in excess.
struct Offer {
    good: i64,
    shortage: i64,
    surplus: i64,
    price: i64,
    /// Shortage per mille of the normal reserve of the buyer.
    share: i128,
}

impl Offer {
    fn affordable(&self, money: i64) -> i64 {
        money
            .checked_div(self.price)
            .map_or(UNBOUNDED, |quantity| quantity.min(UNBOUNDED))
    }
}

impl Around<'_> {
    /// The normal reserve of a good in a station: the reference demand a deadline would take
    /// now, over the coverage of the line.
    fn reserve(&self, station: i64, good: i64) -> Option<(i64, i64)> {
        let line = self.market.line(station, good)?;
        let demand = self
            .population
            .reference_demand(station, good)
            .unwrap_or(line.reference_demand);
        Some((demand.saturating_mul(line.coverage), line.stock))
    }

    /// What can go from `seller` to `buyer`, the good lacking most in proportion first, then
    /// the lowest code.
    fn offers(&self, seller: EntityId, buyer: EntityId) -> Vec<Offer> {
        let (Ok(from), Ok(to)) = (i64::try_from(seller.0), i64::try_from(buyer.0)) else {
            return Vec::new();
        };
        let mut offers: Vec<Offer> = self
            .market
            .lines_of(from)
            .filter(|(good, _)| self.cargo.carries(*good))
            .filter_map(|(good, line)| {
                let (wanted, stock) = self.reserve(to, good)?;
                let held = self.cargo.owned(buyer, good);
                let shortage = wanted.saturating_sub(stock).saturating_sub(held).max(0);
                let (kept, stock) = self.reserve(from, good)?;
                let surplus = stock.saturating_sub(kept).max(0);
                let share = (i128::from(shortage) * PER_MILLE)
                    .checked_div(i128::from(wanted))
                    .unwrap_or(0);
                (shortage > 0 && surplus > 0).then_some(Offer {
                    good,
                    shortage,
                    surplus,
                    price: line.price,
                    share,
                })
            })
            .collect();
        offers.sort_by_key(|offer| (Reverse(offer.share), offer.good));
        offers
    }

    /// What can be loaded at `seller` for `buyer`, all goods together, each paid with the
    /// money the previous ones leave.
    fn loadable(&self, seller: EntityId, buyer: EntityId) -> i64 {
        let mut money = self.credit.balance(buyer).unwrap_or(0);
        let mut total = 0i64;
        for offer in self.offers(seller, buyer) {
            let quantity = offer
                .shortage
                .min(offer.surplus)
                .min(offer.affordable(money));
            // No more than affordable: the amount fits the money left.
            money -= quantity.saturating_mul(offer.price);
            total = total.saturating_add(quantity);
        }
        total
    }

    /// The empty container of the carrier to fill next, with the good to put in it.
    fn next_fill(&self, vessel: EntityId, seller: EntityId, buyer: EntityId) -> Option<Fill> {
        let container = self.cargo.containers_of(vessel).into_iter().find(|id| {
            self.cargo
                .container(*id)
                .is_some_and(|held| held.content().is_none())
        })?;
        let money = self.credit.balance(buyer)?;
        let offer = self
            .offers(seller, buyer)
            .into_iter()
            .find(|offer| offer.affordable(money) > 0)?;
        Some(Fill {
            container,
            capacity: self.cargo.capacity_of(container)?,
            affordable: offer.affordable(money),
            offer,
        })
    }

    /// The first container of the carrier holding goods of `station`.
    fn first_of(&self, vessel: EntityId, station: EntityId) -> Option<(EntityId, i64, i64)> {
        self.cargo.containers_of(vessel).into_iter().find_map(|id| {
            let content = self.cargo.container(id)?.content()?;
            (content.owner == station).then_some((id, content.good, content.quantity))
        })
    }

    fn loaded(&self, vessel: EntityId) -> bool {
        self.cargo.load_of(vessel).is_ok_and(|load| load > 0)
    }
}

struct Fill {
    container: EntityId,
    capacity: i64,
    affordable: i64,
    offer: Offer,
}

/// The services of a region, by carrier.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Supply {
    #[serde(serialize_with = "as_pairs")]
    services: BTreeMap<EntityId, Service>,
    /// Index: what each carrier has to do, by tick, rank, then carrier.
    #[serde(skip)]
    due: BTreeSet<(u64, Rank, EntityId)>,
}

fn field(fact: &DeclaredFact, name: &str) -> Result<i64, SupplyError> {
    fact.fields
        .get(name)
        .copied()
        .ok_or(SupplyError::MissingField)
}

/// The entity an integer field names; none for a negative number.
fn entity(value: i64) -> Option<EntityId> {
    u64::try_from(value).ok().map(EntityId)
}

fn integer(id: EntityId) -> i64 {
    // An identifier read from a fact field fits.
    i64::try_from(id.0).unwrap_or(i64::MAX)
}

fn component_fact(tick: u64, cause: &str, name: &str, fields: &[(&str, i64)]) -> ComponentFact {
    ComponentFact {
        tick,
        cause: cause.to_string(),
        fact: DeclaredFact {
            fact: TypeRef {
                name: name.to_string(),
                version: VERSION,
            },
            fields: fields
                .iter()
                .map(|(field, value)| (field.to_string(), *value))
                .collect(),
        },
    }
}

impl Supply {
    /// The declaration of a service at the start of the world, to submit as a source fact.
    pub fn declaration(
        vessel: i64,
        stations: [i64; 2],
        acceleration: i64,
        handling_ms: i64,
    ) -> FactPayload {
        let fields = [
            ("vessel_id", vessel),
            ("first_station", stations[0]),
            ("second_station", stations[1]),
            ("acceleration", acceleration),
            ("handling_ms", handling_ms),
        ];
        FactPayload::Declared(DeclaredFact {
            fact: TypeRef {
                name: SERVICE_DECLARED.into(),
                version: VERSION,
            },
            fields: fields
                .into_iter()
                .map(|(name, value)| (String::from(name), value))
                .collect(),
        })
    }

    /// The fact types of the component, which a world with a service must define.
    pub fn fact_types() -> [TypeRef; 5] {
        [
            SERVICE_DECLARED,
            CALL_DUE,
            CALL_ASSESSED,
            CONTAINER_DUE,
            CONTAINER_ASSESSED,
        ]
        .map(|name| TypeRef {
            name: name.into(),
            version: VERSION,
        })
    }

    pub(crate) fn is_declaration(fact: &TypeRef) -> bool {
        fact.name == SERVICE_DECLARED && fact.version == VERSION
    }

    /// A fact only the component writes: it cannot be injected.
    pub(crate) fn is_component_type(fact: &TypeRef) -> bool {
        fact.name == CALL_DUE || fact.name == CONTAINER_DUE
    }

    /// A world without service holds nothing to hash: its snapshot does not change (RS-I8).
    pub(crate) fn is_unused(&self) -> bool {
        self.services.is_empty()
    }

    /// Whether a vessel is the carrier of a service.
    pub(crate) fn serves(&self, vessel: EntityId) -> bool {
        self.services.contains_key(&vessel)
    }

    /// Whether the declaration of a service not yet recorded is accepted.
    pub(crate) fn check(&self, fact: &DeclaredFact, around: &Around) -> Result<(), SupplyError> {
        if !Self::is_declaration(&fact.fact) {
            return Ok(());
        }
        let known = around.entities.known();
        let of_kind = |value: i64, kind| entity(value).filter(|id| known.get(id) == Some(&kind));
        let vessel = of_kind(field(fact, "vessel_id")?, EntityKind::Vessel)
            .ok_or(SupplyError::UnknownVessel)?;
        if self.services.contains_key(&vessel) {
            return Err(SupplyError::ServiceExists);
        }
        if around.cargo.containers_of(vessel).is_empty() {
            return Err(SupplyError::NoContainer);
        }
        let station = |name| {
            of_kind(field(fact, name)?, EntityKind::Place).ok_or(SupplyError::UnknownStation)
        };
        let stations = [station("first_station")?, station("second_station")?];
        if stations[0] == stations[1] {
            return Err(SupplyError::SameStation);
        }
        if !stations.iter().all(|id| around.space.is_attached(*id)) {
            return Err(SupplyError::UnattachedStation);
        }
        if !stations
            .iter()
            .all(|id| around.credit.balance(*id).is_some())
        {
            return Err(SupplyError::NoAccount);
        }
        if field(fact, "acceleration")? <= 0 || field(fact, "handling_ms")? <= 0 {
            return Err(SupplyError::BadValue);
        }
        Ok(())
    }

    /// The next fact the services owe at `tick` or before, among those the other components
    /// accept. By tick, then actions, ends of operations and calls, then carrier.
    pub(crate) fn next_due(
        &self,
        tick: u64,
        around: &Around,
        accepts: impl Fn(&DeclaredFact, u64) -> bool,
    ) -> Option<ComponentFact> {
        self.due
            .iter()
            .take_while(|(at, ..)| *at <= tick)
            .find_map(|&(at, rank, vessel)| {
                self.step(at, rank, vessel, around)
                    .filter(|step| accepts(&step.fact, step.tick))
            })
    }

    /// The fact a carrier owes for what it has to do at `tick`; none when there is nothing to
    /// write: an operation without object, a call to a busy carrier.
    fn step(
        &self,
        tick: u64,
        rank: Rank,
        vessel: EntityId,
        around: &Around,
    ) -> Option<ComponentFact> {
        let service = self.services.get(&vessel)?;
        let berth = around
            .entities
            .moored_at(vessel)
            .filter(|station| service.other(*station).is_some())?;
        let other = service.other(berth)?;
        match (rank, &service.activity) {
            (
                Rank::Action,
                Activity::Buying {
                    at,
                    order,
                    quantity,
                },
            ) => {
                let line = around.market.line(order.seller, order.good)?;
                let fields = [
                    ("container", order.container),
                    ("seller", order.seller),
                    ("buyer", order.buyer),
                    ("good", order.good),
                    ("quantity", *quantity),
                    ("unit_price", line.price),
                ];
                Some(component_fact(
                    tick,
                    &at.cause,
                    CONTAINER_PURCHASED,
                    &fields,
                ))
            }
            (Rank::Action, Activity::Departing(at)) => {
                self.departure(service, vessel, [berth, other], at, around)
            }
            (Rank::Operation, Activity::Loading(end)) => {
                let Some(fill) = around.next_fill(vessel, berth, other) else {
                    // Nothing left to load: the carrier leaves with what it has, or waits.
                    return around
                        .loaded(vessel)
                        .then(|| self.departure(service, vessel, [berth, other], end, around))
                        .flatten();
                };
                let fields = [
                    ("vessel_id", integer(vessel)),
                    ("seller", integer(berth)),
                    ("buyer", integer(other)),
                    ("container", integer(fill.container)),
                    ("good", fill.offer.good),
                    ("shortage", fill.offer.shortage),
                    ("surplus", fill.offer.surplus),
                    ("capacity", fill.capacity),
                    ("affordable", fill.affordable),
                ];
                Some(component_fact(tick, &end.cause, CONTAINER_DUE, &fields))
            }
            (Rank::Operation, Activity::Unloading(end)) => {
                let (container, good, quantity) = around.first_of(vessel, berth)?;
                let fields = [
                    ("container", integer(container)),
                    ("station", integer(berth)),
                    ("good", good),
                    ("quantity", quantity),
                ];
                Some(component_fact(
                    tick,
                    &end.cause,
                    CONTAINER_UNLOADED,
                    &fields,
                ))
            }
            (Rank::Call, activity) => {
                let busy = match activity {
                    Activity::Loading(end) | Activity::Unloading(end) => end.tick > tick,
                    _ => false,
                };
                let trigger = service.trigger.as_ref()?;
                if busy || around.loaded(vessel) {
                    return None;
                }
                let fields = [
                    ("vessel_id", integer(vessel)),
                    ("station", integer(berth)),
                    ("other_station", integer(other)),
                    ("loadable_here", around.loadable(berth, other)),
                    ("loadable_there", around.loadable(other, berth)),
                ];
                Some(component_fact(tick, &trigger.cause, CALL_DUE, &fields))
            }
            _ => None,
        }
    }

    /// The next fact of a departure: the refuelling while the tank has room, then the
    /// destination, at the acceleration of the service or the one the mass allows.
    fn departure(
        &self,
        service: &Service,
        vessel: EntityId,
        [berth, other]: [EntityId; 2],
        at: &Moment,
        around: &Around,
    ) -> Option<ComponentFact> {
        let room = around.flight.room(vessel, &around.flying).ok()?;
        if room > 0 {
            let fields = [
                ("vessel_id", integer(vessel)),
                ("station", integer(berth)),
                ("quantity", room),
            ];
            return Some(component_fact(
                at.tick,
                &at.cause,
                REFUEL_COMPLETED,
                &fields,
            ));
        }
        let allowed = around
            .flight
            .allowed_acceleration(vessel, &around.flying)
            .ok()?;
        let fields = [
            ("vessel_id", integer(vessel)),
            ("destination", integer(other)),
            ("acceleration", service.acceleration.min(allowed)),
        ];
        Some(component_fact(
            at.tick,
            &at.cause,
            DESTINATION_PROGRAMMED,
            &fields,
        ))
    }

    /// Takes into account a recorded fact, once the other components have.
    pub(crate) fn follow(&mut self, fact: &Fact, around: &Around) {
        // What was owed at an earlier tick and wrote nothing is over.
        self.expire(fact.tick());
        if let FactPayload::Declared(declared) = fact.payload()
            && (declared.fact.version == VERSION || Flight::is_current_docking(&declared.fact))
        {
            self.follow_declared(fact, declared, around);
        }
    }

    fn expire(&mut self, tick: u64) {
        while let Some(&(at, rank, vessel)) = self.due.first()
            && at < tick
        {
            self.change(vessel, |service| match rank {
                Rank::Call => service.trigger = None,
                Rank::Action | Rank::Operation => service.activity = Activity::Idle,
            });
            // A carrier without service has no entry to keep.
            self.due.remove(&(at, rank, vessel));
        }
    }

    /// Changes a service and its entries of the index.
    fn change(&mut self, vessel: EntityId, change: impl FnOnce(&mut Service)) {
        let Some(service) = self.services.get_mut(&vessel) else {
            return;
        };
        for (tick, rank) in service.owed() {
            self.due.remove(&(tick, rank, vessel));
        }
        change(service);
        for (tick, rank) in service.owed() {
            self.due.insert((tick, rank, vessel));
        }
    }

    /// Calls the carrier at `tick`, unless it was already.
    fn call(&mut self, vessel: EntityId, tick: u64, cause: &str) {
        self.change(vessel, |service| {
            if service.called != Some(tick) && service.trigger.is_none() {
                service.trigger = Some(Moment {
                    tick,
                    cause: cause.to_string(),
                });
            }
        });
    }

    fn follow_declared(&mut self, fact: &Fact, declared: &DeclaredFact, around: &Around) {
        let read = |name| field(declared, name).ok();
        let vessel = read("vessel_id").and_then(entity);
        let (tick, id) = (fact.tick(), fact.id());
        match declared.fact.name.as_str() {
            SERVICE_DECLARED => {
                let stations = [read("first_station"), read("second_station")]
                    .map(|station| station.and_then(entity));
                let (Some(vessel), [Some(first), Some(second)]) = (vessel, stations) else {
                    return;
                };
                let (Some(acceleration), Some(handling_ms)) =
                    (read("acceleration"), read("handling_ms"))
                else {
                    return;
                };
                let service = Service {
                    stations: [first, second],
                    acceleration,
                    handling_ms,
                    called: None,
                    trigger: None,
                    activity: Activity::Idle,
                };
                self.services.insert(vessel, service);
            }
            PERIOD_DUE => {
                let Some(station) = read("station").and_then(entity) else {
                    return;
                };
                let served: Vec<EntityId> = self
                    .services
                    .iter()
                    .filter(|(_, service)| service.other(station).is_some())
                    .map(|(vessel, _)| *vessel)
                    .collect();
                for vessel in served {
                    self.call(vessel, tick, id);
                }
            }
            DOCKING_COMPLETED => {
                let (Some(vessel), Some(station)) = (vessel, read("station").and_then(entity))
                else {
                    return;
                };
                let served = self.services.get(&vessel);
                if served.is_none_or(|service| service.other(station).is_none()) {
                    return;
                }
                if around.first_of(vessel, station).is_some() {
                    self.change(vessel, |service| {
                        service.activity = Activity::Unloading(Moment {
                            tick: service.end_of_operation(tick),
                            cause: id.to_string(),
                        });
                    });
                } else {
                    self.call(vessel, tick, id);
                }
            }
            // A fact without cause comes from a scenario: it abandons the operation.
            DESTINATION_PROGRAMMED => {
                if let Some(vessel) = vessel {
                    self.change(vessel, |service| service.activity = Activity::Idle);
                }
            }
            CONTAINER_UNLOADED => {
                let container = read("container").and_then(entity);
                let Some(vessel) = container.and_then(|c| around.cargo.carrier_of(c)) else {
                    return;
                };
                self.follow_unloading(vessel, fact, declared, around);
            }
            CONTAINER_PURCHASED => {
                let Some(cause) = fact.causation() else {
                    return;
                };
                let buyer =
                    self.services
                        .iter()
                        .find_map(|(vessel, service)| match &service.activity {
                            Activity::Buying { at, .. } if at.cause == cause => Some(*vessel),
                            _ => None,
                        });
                if let Some(vessel) = buyer {
                    self.proceed(vessel, tick, cause, around);
                }
            }
            CALL_DUE => {
                if let Some(vessel) = vessel {
                    self.change(vessel, |service| {
                        service.called = Some(tick);
                        service.trigger = None;
                        service.activity = Activity::Calling {
                            due: id.to_string(),
                        };
                    });
                }
            }
            CALL_ASSESSED => {
                let called = self.awaiting(fact.causation(), |activity| match activity {
                    Activity::Calling { due } => Some(due),
                    _ => None,
                });
                let Some(vessel) = called else {
                    return;
                };
                let (load, relocate) = (read("load"), read("relocate"));
                self.change(vessel, |service| {
                    let at = |tick| Moment {
                        tick,
                        cause: id.to_string(),
                    };
                    service.activity = if load.is_some_and(|load| load > 0) {
                        Activity::Loading(at(service.end_of_operation(tick)))
                    } else if relocate.is_some_and(|relocate| relocate > 0) {
                        Activity::Departing(at(tick))
                    } else {
                        Activity::Idle
                    };
                });
            }
            CONTAINER_DUE => {
                let Some(vessel) = vessel else {
                    return;
                };
                let (Some(container), Some(seller), Some(buyer), Some(good)) = (
                    read("container"),
                    read("seller"),
                    read("buyer"),
                    read("good"),
                ) else {
                    return;
                };
                let order = Order {
                    container,
                    seller,
                    buyer,
                    good,
                };
                // The decision that started the loading stays the cause of a departure.
                let cause = fact.causation().unwrap_or(id).to_string();
                self.change(vessel, |service| {
                    service.activity = Activity::Filling {
                        due: id.to_string(),
                        order,
                        cause,
                    };
                });
            }
            CONTAINER_ASSESSED => {
                let filling = self.awaiting(fact.causation(), |activity| match activity {
                    Activity::Filling { due, .. } => Some(due),
                    _ => None,
                });
                let Some(vessel) = filling else {
                    return;
                };
                match read("quantity") {
                    Some(quantity) if quantity > 0 => self.change(vessel, |service| {
                        if let Activity::Filling { order, .. } =
                            core::mem::take(&mut service.activity)
                        {
                            let at = Moment {
                                tick,
                                cause: id.to_string(),
                            };
                            service.activity = Activity::Buying {
                                at,
                                order,
                                quantity,
                            };
                        }
                    }),
                    _ => self.proceed(vessel, tick, id, around),
                }
            }
            _ => {}
        }
    }

    /// The carrier whose awaited fact is `cause`.
    fn awaiting(
        &self,
        cause: Option<&str>,
        due: impl Fn(&Activity) -> Option<&String>,
    ) -> Option<EntityId> {
        let cause = cause?;
        self.services
            .iter()
            .find_map(|(vessel, service)| (due(&service.activity)? == cause).then_some(*vessel))
    }

    /// After a container is dealt with: the next one is loaded if there is something to put in
    /// it; else the carrier leaves with what it has, or waits.
    fn proceed(&mut self, vessel: EntityId, tick: u64, cause: &str, around: &Around) {
        let Some(service) = self.services.get(&vessel) else {
            return;
        };
        let route = around
            .entities
            .moored_at(vessel)
            .and_then(|berth| Some((berth, service.other(berth)?)));
        let more =
            route.is_some_and(|(berth, other)| around.next_fill(vessel, berth, other).is_some());
        let loaded = around.loaded(vessel);
        self.change(vessel, |service| {
            let at = |tick| Moment {
                tick,
                cause: cause.to_string(),
            };
            service.activity = if more {
                Activity::Loading(at(service.end_of_operation(tick)))
            } else if loaded {
                Activity::Departing(at(tick))
            } else {
                Activity::Idle
            };
        });
    }

    /// An unloading of the carrier: the next container of the station follows, then the
    /// carrier is free. One without cause comes from a scenario: it abandons the operation.
    fn follow_unloading(
        &mut self,
        vessel: EntityId,
        fact: &Fact,
        declared: &DeclaredFact,
        around: &Around,
    ) {
        if !self.services.contains_key(&vessel) {
            return;
        }
        let Some(cause) = fact.causation() else {
            self.change(vessel, |service| service.activity = Activity::Idle);
            return;
        };
        let Some(station) = field(declared, "station").ok().and_then(entity) else {
            return;
        };
        let tick = fact.tick();
        let more = around.first_of(vessel, station).is_some();
        self.change(vessel, |service| {
            service.activity = if more {
                Activity::Unloading(Moment {
                    tick: service.end_of_operation(tick),
                    cause: cause.to_string(),
                })
            } else {
                Activity::Idle
            };
        });
        if !more {
            self.call(vessel, tick, fact.id());
        }
    }
}
