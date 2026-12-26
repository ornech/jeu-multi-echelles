//! The rescue services (specs/noyau/service-de-depannage.md): which vessel answers which call,
//! the facts a mission writes, and the bill. It writes existing facts, which keep their own
//! checks. Integers only; no value of the world.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};

use serde::Serialize;

use crate::creation::{Entities, EntityKind};
use crate::credit::{self, Credit};
use crate::distress::{self, Distress};
use crate::fact::{EntityId, Fact, FactPayload};
use crate::flight::{self, Answer, Approach, Flight, Order, Pair};
use crate::market::{ComponentFact, as_pairs};
use crate::presence::Presence;
use crate::rule::{DeclaredFact, TypeRef};
use crate::space::Space;
use crate::supply::Supply;
use crate::time::TickDuration;

const SERVICE_DECLARED: &str = "rescue.service.declared";
const MISSION_STARTED: &str = "rescue.mission.started";
/// A player asks for the tank of its vessel to be filled in flight.
pub(crate) const REFUEL_REQUESTED: &str = "vessel.refuel.requested";
const VERSION: u32 = 1;
/// How the facts and the data name the two responses: a convention between them.
const TRANSFER: i64 = 1;
const TOW: i64 = 2;
/// What a mission answers to a player who asked for fuel: no distress nature calls for it.
const REFUEL: i64 = 3;
/// The time a rescuer stays alongside to fill a tank: optional in the declaration.
const REFUELLING_DURATION: &str = "refuelling_duration";
const TICK_MS: i64 = TickDuration::REGION_DEFAULT_MS as i64;

/// Why a response, a service or a mission fact was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RescueError {
    UnknownNature,
    ResponseExists,
    BadResponse,
    UnknownVessel,
    ServiceExists,
    HasSupplyService,
    UnknownStation,
    UnattachedStation,
    NoAccount,
    BadValue,
    /// The type definition of the fact lacks a field the component needs.
    MissingField,
}

impl RescueError {
    /// Refusal code of section 3.9.
    pub fn code(self) -> &'static str {
        match self {
            Self::UnknownNature => "rescue_unknown_nature",
            Self::ResponseExists => "rescue_response_exists",
            Self::BadResponse => "rescue_bad_response",
            Self::UnknownVessel => "rescue_unknown_vessel",
            Self::ServiceExists => "rescue_service_exists",
            Self::HasSupplyService => "rescue_has_supply_service",
            Self::UnknownStation => "rescue_unknown_station",
            Self::UnattachedStation => "rescue_unattached_station",
            Self::NoAccount => "rescue_no_account",
            Self::BadValue => "rescue_bad_value",
            Self::MissingField => "champs_non_conformes",
        }
    }
}

/// A moment at which the component has something to do, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Moment {
    tick: u64,
    /// The identifier of the fact that brought it.
    cause: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
struct Service {
    base: EntityId,
    acceleration_mm_s2: i64,
    /// Thousandths of credit per kilogram.
    fuel_price: i64,
    /// Per mille.
    margin: i64,
    /// How long it stays alongside to fill a tank; at once without a duration.
    #[serde(skip_serializing_if = "Option::is_none")]
    refuelling_ms: Option<i64>,
}

impl Service {
    fn order(self) -> Order {
        Order {
            base: self.base,
            acceleration_mm_s2: self.acceleration_mm_s2,
            margin: self.margin,
            // The first tick at which the time is over.
            refuelling_ticks: self.refuelling_ms.map_or(0, |ms| {
                u64::try_from(ms.max(0).div_euclid(TICK_MS) + i64::from(ms.rem_euclid(TICK_MS) > 0))
                    .unwrap_or(0)
            }),
        }
    }
}

/// Where a vessel of a mission on its way back is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
enum Berth {
    Away,
    /// It has docked at the base: what the mission then owes it is written at that tick.
    Docked(Moment),
    Served,
}

impl Berth {
    fn docked(&self) -> Option<&Moment> {
        match self {
            Self::Docked(at) => Some(at),
            _ => None,
        }
    }
}

/// How far a mission has got. Each stage but the waiting ones carries what it owes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
enum Stage {
    /// The rescuer is to leave.
    Leaving(Moment),
    Outbound,
    /// The rescuer is alongside: the way back is to be flown.
    OnSite(Moment),
    /// The target needs no help any more: the rescuer is to go home.
    Recalled(Moment),
    Returning {
        /// Once home: its call is lifted, then the bill made.
        target: Berth,
        /// Once home: its tank is filled.
        rescuer: Berth,
        billed: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Mission {
    target: EntityId,
    answer: Answer,
    stage: Stage,
    /// Fuel the rescuer burned to join the target, then on its way back; fuel it gave.
    burned: [i64; 2],
    delivered: i64,
}

impl Mission {
    /// Whether what happens to the vessel helped still matters: one whose tank is filled, or that
    /// is served, goes where its pilot wants.
    fn concerns(&self, vessel: EntityId) -> bool {
        self.target == vessel
            && match &self.stage {
                Stage::Recalled(_)
                | Stage::Returning {
                    target: Berth::Served,
                    ..
                } => false,
                Stage::Returning { .. } => self.answer != Answer::Refuel,
                _ => true,
            }
    }
}

/// A vessel kept off the ground: its call is lifted and, brought back by a tug, it is billed the
/// fuel of the tug.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Saved {
    at: Moment,
    destination: EntityId,
    fuel: i64,
}

/// How far the refuelling a player asked for has got.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refuelling {
    /// The rescuer is to leave, or on its way.
    Coming { rescuer: EntityId },
    /// It is alongside until this tick, and fills the tank.
    Filling { rescuer: EntityId, until: u64 },
}

/// What filling a tank in flight would be, asked now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RefuelQuote {
    pub arrives_ms: i64,
    pub fuel: i64,
    /// Thousandths of credit, for the fuel given.
    pub price: i64,
}

/// What the component reads outside itself.
pub(crate) struct Around<'a> {
    pub(crate) entities: &'a Entities,
    pub(crate) space: &'a Space,
    pub(crate) credit: &'a Credit,
    pub(crate) supply: &'a Supply,
    pub(crate) distress: &'a Distress,
    pub(crate) flight: &'a Flight,
    pub(crate) presence: &'a Presence,
    pub(crate) flying: flight::Around<'a>,
}

/// The rescue services of a region.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Rescue {
    /// Owner of each vessel.
    #[serde(serialize_with = "as_pairs")]
    owners: BTreeMap<EntityId, EntityId>,
    /// Response to each distress nature that has one, by nature code.
    #[serde(serialize_with = "as_pairs")]
    responses: BTreeMap<i64, Answer>,
    /// Natures defined, to check the responses.
    natures: BTreeSet<i64>,
    #[serde(serialize_with = "as_pairs")]
    services: BTreeMap<EntityId, Service>,
    /// By rescuer.
    #[serde(serialize_with = "as_pairs")]
    missions: BTreeMap<EntityId, Mission>,
    /// The calls waiting are to be examined.
    review: Option<Moment>,
    /// The vessels of players that ask for fuel and have no mission yet.
    #[serde(
        serialize_with = "as_pairs",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    requests: BTreeMap<EntityId, Moment>,
    #[serde(
        serialize_with = "as_pairs",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    saved: BTreeMap<EntityId, Saved>,
    /// What the last look saw: the calling vessels that can be joined, and whether each is in
    /// flight; the rescuers that are free.
    #[serde(serialize_with = "as_pairs")]
    callers: BTreeMap<EntityId, bool>,
    free: BTreeSet<EntityId>,
}

fn field(fact: &DeclaredFact, name: &str) -> Result<i64, RescueError> {
    fact.fields
        .get(name)
        .copied()
        .ok_or(RescueError::MissingField)
}

fn entity(value: i64) -> Option<EntityId> {
    u64::try_from(value).ok().map(EntityId)
}

fn integer(id: EntityId) -> i64 {
    // An identifier read from a fact field fits.
    i64::try_from(id.0).unwrap_or(i64::MAX)
}

fn answer(value: i64) -> Option<Answer> {
    match value {
        TRANSFER => Some(Answer::Transfer),
        TOW => Some(Answer::Tow),
        _ => None,
    }
}

/// The answer of a mission, as its fact names it.
fn mission_answer(value: i64) -> Option<Answer> {
    match value {
        REFUEL => Some(Answer::Refuel),
        _ => answer(value),
    }
}

fn component_fact(at: &Moment, name: &str, fields: &[(&str, i64)]) -> ComponentFact {
    ComponentFact {
        tick: at.tick,
        cause: at.cause.clone(),
        fact: DeclaredFact {
            fact: TypeRef {
                name: name.into(),
                version: VERSION,
            },
            fields: fields
                .iter()
                .map(|&(name, value)| (String::from(name), value))
                .collect(),
        },
    }
}

impl Rescue {
    /// The response of a nature, as the loader submits it.
    pub fn response(nature: i64, response: i64, reason: &str) -> FactPayload {
        FactPayload::RescueResponseDefined {
            nature,
            response,
            reason: reason.to_string(),
        }
    }

    /// The service of a rescuer, to submit as a source fact.
    pub fn declaration(
        vessel: i64,
        base: i64,
        acceleration: i64,
        fuel_price: i64,
        margin: i64,
        refuelling_ms: Option<i64>,
    ) -> FactPayload {
        let fields = [
            ("vessel_id", vessel),
            ("base", base),
            ("acceleration", acceleration),
            ("fuel_price", fuel_price),
            ("fuel_margin", margin),
        ]
        .into_iter()
        .chain(refuelling_ms.map(|duration| (REFUELLING_DURATION, duration)));
        FactPayload::Declared(DeclaredFact {
            fact: TypeRef {
                name: SERVICE_DECLARED.into(),
                version: VERSION,
            },
            fields: fields
                .map(|(name, value)| (String::from(name), value))
                .collect(),
        })
    }

    /// The fact types of the component, which a world with a rescue service must define.
    pub fn fact_types() -> [TypeRef; 3] {
        [SERVICE_DECLARED, MISSION_STARTED, REFUEL_REQUESTED].map(|name| TypeRef {
            name: name.into(),
            version: VERSION,
        })
    }

    pub(crate) fn is_declaration(fact: &TypeRef) -> bool {
        fact.name == SERVICE_DECLARED && fact.version == VERSION
    }

    pub(crate) fn is_rescue_type(fact: &TypeRef) -> bool {
        Self::fact_types().iter().any(|t| t.name == fact.name)
    }

    /// A fact only the component writes: it cannot be injected.
    pub(crate) fn is_component_type(fact: &TypeRef) -> bool {
        fact.name == MISSION_STARTED
    }

    /// Owner (character or organisation) of a registered vessel.
    pub(crate) fn owner_of(&self, vessel: EntityId) -> Option<EntityId> {
        self.owners.get(&vessel).copied()
    }

    /// A world without response nor service holds nothing to hash: its snapshot does not
    /// change (DE-I6).
    pub(crate) fn is_unused(&self) -> bool {
        self.services.is_empty() && self.responses.is_empty()
    }

    /// Whether a vessel is a rescuer: it waits for calls and carries no freight.
    pub(crate) fn serves(&self, vessel: EntityId) -> bool {
        self.services.contains_key(&vessel)
    }

    /// The refuelling under way of a vessel that asked for it, until its tank is filled.
    pub(crate) fn refuelling(&self, vessel: EntityId) -> Option<Refuelling> {
        self.missions
            .iter()
            .filter(|(_, mission)| mission.answer == Answer::Refuel && mission.concerns(vessel))
            .map(|(&rescuer, mission)| match &mission.stage {
                Stage::OnSite(at) => Refuelling::Filling {
                    rescuer,
                    until: at.tick,
                },
                _ => Refuelling::Coming { rescuer },
            })
            .next()
    }

    /// What filling the tank of a vessel in flight would be, asked at `tick`; none without a
    /// rescuer able to do it.
    pub(crate) fn refuel_quote(
        &self,
        vessel: EntityId,
        tick: u64,
        around: &Around,
    ) -> Option<RefuelQuote> {
        if !self.may_be_helped(vessel) {
            return None;
        }
        // Those a request of the same tick is about to take are no longer free.
        let mut taken = BTreeSet::new();
        for &asking in self.requests.keys() {
            if let Some((rescuer, ..)) = self.closest(asking, Answer::Refuel, tick, around, |id| {
                taken.contains(&id)
            }) {
                taken.insert(rescuer);
            }
        }
        let (_, service, approach) = self.closest(vessel, Answer::Refuel, tick, around, |id| {
            taken.contains(&id)
        })?;
        Some(RefuelQuote {
            arrives_ms: approach.end_ms,
            fuel: approach.transfer,
            price: approach.transfer.checked_mul(service.fuel_price)?,
        })
    }

    /// Neither a rescuer, nor a vessel a mission or a request already concerns.
    fn may_be_helped(&self, vessel: EntityId) -> bool {
        !self.serves(vessel)
            && !self.requests.contains_key(&vessel)
            && self.missions.values().all(|m| !m.concerns(vessel))
    }

    /// Whether a response not yet recorded is accepted.
    pub(crate) fn check_definition(&self, payload: &FactPayload) -> Result<(), RescueError> {
        let FactPayload::RescueResponseDefined {
            nature, response, ..
        } = payload
        else {
            return Ok(());
        };
        if !self.natures.contains(nature) {
            return Err(RescueError::UnknownNature);
        }
        if self.responses.contains_key(nature) {
            return Err(RescueError::ResponseExists);
        }
        answer(*response).map(drop).ok_or(RescueError::BadResponse)
    }

    /// Whether the declaration of a service not yet recorded is accepted.
    pub(crate) fn check(&self, fact: &DeclaredFact, around: &Around) -> Result<(), RescueError> {
        if fact.fact.name == REFUEL_REQUESTED {
            return field(fact, "vessel_id")
                .map(entity)?
                .filter(|&vessel| {
                    self.may_be_helped(vessel) && around.flight.joinable(vessel).is_some()
                })
                .map(drop)
                .ok_or(RescueError::UnknownVessel);
        }
        if !Self::is_declaration(&fact.fact) {
            return Ok(());
        }
        let known = around.entities.known();
        let of_kind = |value: i64, kind| entity(value).filter(|id| known.get(id) == Some(&kind));
        let vessel = of_kind(field(fact, "vessel_id")?, EntityKind::Vessel)
            .ok_or(RescueError::UnknownVessel)?;
        if self.services.contains_key(&vessel) {
            return Err(RescueError::ServiceExists);
        }
        if around.supply.serves(vessel) {
            return Err(RescueError::HasSupplyService);
        }
        let base =
            of_kind(field(fact, "base")?, EntityKind::Place).ok_or(RescueError::UnknownStation)?;
        if !around.space.is_attached(base) {
            return Err(RescueError::UnattachedStation);
        }
        let paid = self
            .owners
            .get(&vessel)
            .is_some_and(|owner| around.credit.balance(*owner).is_some());
        if !paid {
            return Err(RescueError::NoAccount);
        }
        if field(fact, "acceleration")? <= 0
            || field(fact, "fuel_price")? < 0
            || field(fact, "fuel_margin")? < 0
            || fact
                .fields
                .get(REFUELLING_DURATION)
                .is_some_and(|ms| *ms < 0)
        {
            return Err(RescueError::BadValue);
        }
        Ok(())
    }

    /// Takes into account a recorded fact, once the other components have.
    pub(crate) fn follow(&mut self, fact: &Fact, around: &Around) {
        // What was owed at an earlier tick and wrote nothing is over.
        self.expire(fact.tick());
        match fact.payload() {
            FactPayload::VesselRegistrationCompleted { vessel, owner, .. } => {
                let (crate::fact::Owner::Character(owner)
                | crate::fact::Owner::Organisation(owner)) = *owner;
                self.owners.insert(*vessel, owner);
            }
            payload if crate::shipyard::Shipyard::sale(payload).is_some() => {
                if let Some(sale) = crate::shipyard::Shipyard::sale(payload)
                    && let Some(traded) = sale.traded
                {
                    self.owners.insert(traded, sale.station);
                }
            }
            FactPayload::DistressNatureDefined { code, .. } => {
                self.natures.insert(*code);
            }
            FactPayload::RescueResponseDefined {
                nature, response, ..
            } => {
                if let Some(answer) = answer(*response) {
                    self.responses.insert(*nature, answer);
                }
            }
            FactPayload::Declared(declared)
                if declared.fact.version == VERSION
                    || Flight::is_current_docking(&declared.fact) =>
            {
                self.follow_declared(fact, declared, around);
                self.close(around);
                self.look(fact, around);
            }
            _ => {}
        }
    }

    /// The rescuers moored at their base without a mission.
    fn free_rescuers<'a>(
        &'a self,
        around: &'a Around,
    ) -> impl Iterator<Item = (EntityId, Service)> + 'a {
        self.services
            .iter()
            .filter(|(rescuer, service)| {
                !self.missions.contains_key(rescuer)
                    && around.entities.moored_at(**rescuer) == Some(service.base)
            })
            .map(|(&rescuer, &service)| (rescuer, service))
    }

    /// The calls waiting are to be examined when a calling vessel changes state or a rescuer
    /// becomes free (section 3.3).
    fn look(&mut self, fact: &Fact, around: &Around) {
        if self.services.is_empty() {
            return;
        }
        let callers: BTreeMap<EntityId, bool> = around
            .distress
            .calls()
            .filter_map(|call| Some((call.vessel, around.flight.joinable(call.vessel)?)))
            .collect();
        let free: BTreeSet<EntityId> = self.free_rescuers(around).map(|(id, _)| id).collect();
        let changed = callers
            .iter()
            .any(|(vessel, flying)| self.callers.get(vessel) != Some(flying));
        if changed || !free.is_subset(&self.free) {
            self.review = Some(Moment {
                tick: fact.tick(),
                cause: fact.id().to_string(),
            });
        }
        self.callers = callers;
        self.free = free;
    }

    fn expire(&mut self, tick: u64) {
        let over = |moment: &Moment| moment.tick < tick;
        if self.review.as_ref().is_some_and(over) {
            self.review = None;
        }
        self.requests.retain(|_, at| !over(at));
        self.saved.retain(|_, saved| !over(&saved.at));
        // A mission whose next flight could not be written ends there.
        self.missions.retain(|_, mission| {
            !matches!(
                &mission.stage,
                Stage::Leaving(at) | Stage::OnSite(at) | Stage::Recalled(at) if over(at)
            )
        });
        for mission in self.missions.values_mut() {
            if let Stage::Returning {
                target, rescuer, ..
            } = &mut mission.stage
            {
                for berth in [target, rescuer] {
                    if berth.docked().is_some_and(over) {
                        *berth = Berth::Served;
                    }
                }
            }
        }
    }

    fn follow_declared(&mut self, fact: &Fact, declared: &DeclaredFact, around: &Around) {
        let read = |name| field(declared, name).ok();
        let named = |name| read(name).and_then(entity);
        let now = || Moment {
            tick: fact.tick(),
            cause: fact.id().to_string(),
        };
        let name = declared.fact.name.as_str();
        match name {
            SERVICE_DECLARED => {
                let (Some(vessel), Some(base), Some(acceleration), Some(price), Some(margin)) = (
                    named("vessel_id"),
                    named("base"),
                    read("acceleration"),
                    read("fuel_price"),
                    read("fuel_margin"),
                ) else {
                    return;
                };
                let service = Service {
                    base,
                    acceleration_mm_s2: acceleration,
                    fuel_price: price,
                    margin,
                    refuelling_ms: read(REFUELLING_DURATION),
                };
                self.services.insert(vessel, service);
            }
            MISSION_STARTED => {
                let (Some(rescuer), Some(target), Some(answer)) = (
                    named("vessel_id"),
                    named("target"),
                    read("response").and_then(mission_answer),
                ) else {
                    return;
                };
                let mission = Mission {
                    target,
                    answer,
                    stage: Stage::Leaving(now()),
                    burned: [0; 2],
                    delivered: 0,
                };
                self.requests.remove(&target);
                self.missions.insert(rescuer, mission);
            }
            REFUEL_REQUESTED => {
                if let Some(vessel) = named("vessel_id") {
                    self.requests.insert(vessel, now());
                }
            }
            distress::DECLARED => self.review = Some(now()),
            credit::BILL_ISSUED => {
                self.saved
                    .retain(|_, saved| fact.causation() != Some(saved.at.cause.as_str()));
                for mission in self.missions.values_mut() {
                    if let Stage::Returning { target, billed, .. } = &mut mission.stage
                        && target
                            .docked()
                            .is_some_and(|at| fact.causation() == Some(at.cause.as_str()))
                    {
                        *billed = true;
                    }
                }
            }
            _ if Flight::is_flight_name(name) => {
                self.follow_flight(fact, declared, around);
            }
            _ => {}
        }
    }

    fn follow_flight(&mut self, fact: &Fact, declared: &DeclaredFact, around: &Around) {
        let named: [Option<EntityId>; 4] = ["vessel_id", "receiver", "towed", "target"]
            .map(|name| field(declared, name).ok().and_then(entity));
        let involved = |vessel: EntityId| named.contains(&Some(vessel));
        let now = Moment {
            tick: fact.tick(),
            cause: fact.id().to_string(),
        };
        let name = declared.fact.name.as_str();
        // A fact no cause carries was injected: with a vessel run dry, it ends the mission.
        if fact.causation().is_none() || name == flight::FLIGHT_EXHAUSTED {
            let before = self.missions.len();
            self.missions.retain(|&rescuer, mission| {
                let helped = involved(mission.target) && mission.concerns(mission.target);
                // The other players may join or fuel a vessel that waits for a tanker.
                let harmless = mission.answer == Answer::Refuel
                    && matches!(
                        name,
                        flight::FUEL_TRANSFERRED | flight::RENDEZVOUS_PROGRAMMED
                    );
                !involved(rescuer) && (!helped || harmless)
            });
            if self.missions.len() < before {
                self.review = Some(now);
            }
            return;
        }
        let Some(vessel) = named[0] else {
            return;
        };
        if name == flight::GROUND_AVOIDED {
            self.save(vessel, declared, &now);
            return;
        }
        for (&rescuer, mission) in &mut self.missions {
            let of_rescuer = vessel == rescuer;
            if !of_rescuer && !mission.concerns(vessel) {
                continue;
            }
            let flown = || around.flight.planned_burn(rescuer).unwrap_or(0);
            match (&mut mission.stage, name) {
                (Stage::Leaving(_), flight::RENDEZVOUS_PROGRAMMED) if of_rescuer => {
                    mission.stage = Stage::Outbound;
                }
                (Stage::Outbound, flight::RENDEZVOUS_COMPLETED) if of_rescuer => {
                    mission.burned[0] = field(declared, "burned").unwrap_or(0);
                    // A tank takes time to fill: the rescuer stays alongside meanwhile.
                    let stay = match mission.answer {
                        Answer::Refuel => self
                            .services
                            .get(&rescuer)
                            .map_or(0, |service| service.order().refuelling_ticks),
                        Answer::Transfer | Answer::Tow => 0,
                    };
                    mission.stage = Stage::OnSite(Moment {
                        tick: now.tick.saturating_add(stay),
                        cause: now.cause.clone(),
                    });
                }
                (Stage::OnSite(_), flight::FUEL_TRANSFERRED) => {
                    mission.delivered = field(declared, "quantity").unwrap_or(0);
                }
                (Stage::Recalled(_), flight::RESUMPTION_PROGRAMMED) => {
                    mission.stage = Stage::Returning {
                        target: Berth::Served,
                        rescuer: Berth::Away,
                        billed: true,
                    };
                }
                (Stage::OnSite(_), flight::RESUMPTION_PROGRAMMED) if of_rescuer => {
                    mission.burned[1] = flown();
                    if mission.answer == Answer::Refuel {
                        // The vessel helped stays where it is; what its owner owes is due now.
                        mission.stage = Stage::Returning {
                            target: Berth::Docked(now.clone()),
                            rescuer: Berth::Away,
                            billed: false,
                        };
                    }
                }
                (Stage::OnSite(_), flight::RESUMPTION_PROGRAMMED | flight::TOW_PROGRAMMED) => {
                    if name == flight::TOW_PROGRAMMED {
                        mission.burned[1] = flown();
                    }
                    mission.stage = Stage::Returning {
                        target: Berth::Away,
                        rescuer: Berth::Away,
                        billed: false,
                    };
                }
                (
                    Stage::Returning {
                        target,
                        rescuer: home,
                        ..
                    },
                    flight::DOCKING_COMPLETED,
                ) => {
                    let berth = if of_rescuer { home } else { target };
                    *berth = Berth::Docked(now.clone());
                }
                _ => {}
            }
        }
    }

    /// A vessel kept off the ground goes to a station: whoever was coming to help it goes home.
    fn save(&mut self, vessel: EntityId, avoidance: &DeclaredFact, now: &Moment) {
        let read = |name| field(avoidance, name).ok();
        self.missions.retain(|_, mission| {
            !mission.concerns(vessel) || !matches!(mission.stage, Stage::Leaving(_))
        });
        for mission in self.missions.values_mut() {
            if mission.concerns(vessel) {
                mission.stage = Stage::Recalled(now.clone());
            }
        }
        self.requests.remove(&vessel);
        if let (Some(destination), Some(assisted), Some(fuel)) = (
            read("destination").and_then(entity),
            read("assisted"),
            read("fuel_kg"),
        ) {
            let saved = Saved {
                at: now.clone(),
                destination,
                fuel: if assisted == 0 { 0 } else { fuel },
            };
            self.saved.insert(vessel, saved);
        }
    }

    /// The next fact owed about a vessel kept off the ground.
    fn step_of_saved(
        &self,
        vessel: EntityId,
        saved: &Saved,
        around: &Around,
    ) -> Option<ComponentFact> {
        if around.distress.calls().any(|call| call.vessel == vessel) {
            let fields = [("vessel_id", integer(vessel))];
            return Some(component_fact(&saved.at, distress::CANCELLED, &fields));
        }
        // The tug is that of the service of the station, or else of the first one.
        let (rescuer, service) = self
            .services
            .iter()
            .find(|(_, service)| service.base == saved.destination)
            .or_else(|| self.services.first_key_value())?;
        let bill = self.bill_of(vessel, *rescuer, saved.fuel, service, around)?;
        Some(component_fact(&saved.at, credit::BILL_ISSUED, &bill))
    }

    /// Ends the missions that have nothing left to do: both vessels home, the call lifted, the
    /// bill made and the tank full.
    fn close(&mut self, around: &Around) {
        let over: Option<EntityId> = self.missions.iter().find_map(|(&rescuer, mission)| {
            let home = matches!(
                &mission.stage,
                Stage::Returning { target, rescuer, .. }
                    if *target != Berth::Away && *rescuer != Berth::Away
            );
            (home && self.step(rescuer, mission, around).is_none()).then_some(rescuer)
        });
        if let Some(rescuer) = over {
            self.missions.remove(&rescuer);
        }
    }

    /// The next fact a mission owes, if any.
    fn step(&self, rescuer: EntityId, mission: &Mission, around: &Around) -> Option<ComponentFact> {
        let service = *self.services.get(&rescuer)?;
        let target = mission.target;
        let (id, other) = (integer(rescuer), integer(target));
        let base = integer(service.base);
        let pair = Pair { rescuer, target };
        match &mission.stage {
            Stage::Leaving(at) => {
                if around.flight.is_flying(target) {
                    let fields = [("vessel_id", other)];
                    return Some(component_fact(at, flight::ENGINE_CUT, &fields));
                }
                let approach = around.flight.mission(
                    pair,
                    mission.answer,
                    service.order(),
                    at.tick,
                    &around.flying,
                )?;
                let fields = [
                    ("vessel_id", id),
                    ("target", other),
                    ("acceleration", approach.acceleration_mm_s2),
                ];
                Some(component_fact(at, flight::RENDEZVOUS_PROGRAMMED, &fields))
            }
            Stage::Outbound => None,
            Stage::OnSite(at) => {
                // Once the rescuer has left, only the target is to fly.
                if !around.flight.is_alongside(rescuer, target) {
                    return Self::departure(at, service, target, around);
                }
                let back = around.flight.mission_return(
                    pair,
                    mission.answer,
                    service.order(),
                    at.tick,
                    &around.flying,
                )?;
                let (name, fields): (&str, &[(&str, i64)]) = match mission.answer {
                    Answer::Tow => (
                        flight::TOW_PROGRAMMED,
                        &[
                            ("vessel_id", id),
                            ("towed", other),
                            ("destination", base),
                            ("acceleration", back.rescuer_mm_s2),
                        ],
                    ),
                    // One transfer only: lighter, the rescuer could always give a little more.
                    Answer::Transfer | Answer::Refuel
                        if back.transfer > 0
                            && (mission.answer == Answer::Transfer || mission.delivered == 0) =>
                    {
                        (
                            flight::FUEL_TRANSFERRED,
                            &[
                                ("vessel_id", id),
                                ("receiver", other),
                                ("quantity", back.transfer),
                            ],
                        )
                    }
                    Answer::Transfer | Answer::Refuel => (
                        flight::RESUMPTION_PROGRAMMED,
                        &[
                            ("vessel_id", id),
                            ("destination", base),
                            ("acceleration", back.rescuer_mm_s2),
                        ],
                    ),
                };
                Some(component_fact(at, name, fields))
            }
            Stage::Recalled(at) => {
                if around.flight.is_flying(rescuer) {
                    return Some(component_fact(at, flight::ENGINE_CUT, &[("vessel_id", id)]));
                }
                Self::departure(at, service, rescuer, around)
            }
            Stage::Returning {
                target: home,
                rescuer: berth,
                billed,
            } => {
                let lift = home.docked().and_then(|at| {
                    // Fuel answers only the calls for fuel.
                    let answered = |nature| {
                        mission.answer != Answer::Refuel
                            || self.responses.get(&nature) == Some(&Answer::Transfer)
                    };
                    if around
                        .distress
                        .calls()
                        .any(|call| call.vessel == target && answered(call.nature))
                    {
                        let fields = [("vessel_id", other)];
                        return Some(component_fact(at, distress::CANCELLED, &fields));
                    }
                    let fields = self.bill(rescuer, mission, around)?;
                    (!billed).then(|| component_fact(at, credit::BILL_ISSUED, &fields))
                });
                let refill = berth.docked().and_then(|at| {
                    let room = around.flight.room(rescuer, &around.flying).ok()?;
                    let fields = [("vessel_id", id), ("station", base), ("quantity", room)];
                    (room > 0).then(|| component_fact(at, flight::REFUEL_COMPLETED, &fields))
                });
                // The earlier first; at one tick, the target first.
                [lift, refill]
                    .into_iter()
                    .flatten()
                    .min_by_key(|step| step.tick)
            }
        }
    }

    /// The flight of a vessel to the base of the service, at the acceleration its mass allows.
    fn departure(
        at: &Moment,
        service: Service,
        vessel: EntityId,
        around: &Around,
    ) -> Option<ComponentFact> {
        let allowed = around
            .flight
            .acceleration_cap(vessel, around.flying.cargo)
            .ok()?;
        let fields = [
            ("vessel_id", integer(vessel)),
            ("destination", integer(service.base)),
            ("acceleration", service.acceleration_mm_s2.min(allowed)),
        ];
        Some(component_fact(at, flight::RESUMPTION_PROGRAMMED, &fields))
    }

    /// The bill of a mission (section 3.7); none when none is due.
    fn bill(
        &self,
        rescuer: EntityId,
        mission: &Mission,
        around: &Around,
    ) -> Option<[(&'static str, i64); 3]> {
        // A call for help pays the trip of the rescuer; a fuel request, only what it receives.
        let trip = match mission.answer {
            Answer::Refuel => 0,
            _ => mission.burned[0].checked_add(mission.burned[1])?,
        };
        let fuel = trip.checked_add(mission.delivered)?;
        let service = self.services.get(&rescuer)?;
        self.bill_of(mission.target, rescuer, fuel, service, around)
    }

    /// What the owner of a vessel owes that of its rescuer for some fuel.
    fn bill_of(
        &self,
        target: EntityId,
        rescuer: EntityId,
        fuel: i64,
        service: &Service,
        around: &Around,
    ) -> Option<[(&'static str, i64); 3]> {
        let debtor = *self.owners.get(&target)?;
        let creditor = *self.owners.get(&rescuer)?;
        around.credit.balance(debtor)?;
        let amount = fuel.checked_mul(service.fuel_price)?;
        (debtor != creditor && amount > 0).then_some([
            ("debtor", integer(debtor)),
            ("creditor", integer(creditor)),
            ("amount", amount),
        ])
    }

    /// The next fact the services owe at `tick` or before, among those the other components
    /// accept: those of the missions, by tick then rescuer, then the answer to a call.
    pub(crate) fn next_due(
        &self,
        tick: u64,
        around: &Around,
        accepts: impl Fn(&DeclaredFact, u64) -> bool,
    ) -> Option<ComponentFact> {
        let saved = self
            .saved
            .iter()
            .filter_map(|(&vessel, saved)| self.step_of_saved(vessel, saved, around))
            .filter(|step| step.tick <= tick && accepts(&step.fact, step.tick))
            .min_by_key(|step| step.tick);
        let missions = self
            .missions
            .iter()
            .filter_map(|(&rescuer, mission)| self.step(rescuer, mission, around))
            .filter(|step| step.tick <= tick && accepts(&step.fact, step.tick))
            .min_by_key(|step| step.tick);
        let review = self
            .review
            .as_ref()
            .filter(|at| at.tick <= tick)
            .and_then(|at| self.assignment(at, around));
        let request = self
            .requests
            .iter()
            .filter(|(_, at)| at.tick <= tick)
            .find_map(|(&vessel, at)| self.start(vessel, Answer::Refuel, at, around));
        // At one tick, a vessel just saved first, then a mission under way before a new one, and a request before the calls.
        [saved, missions, request, review]
            .into_iter()
            .flatten()
            .min_by_key(|step| step.tick)
    }

    /// The mission of the first call waiting that a free rescuer can answer: that whose
    /// rendezvous ends first (sections 3.3 and 3.4).
    fn assignment(&self, at: &Moment, around: &Around) -> Option<ComponentFact> {
        let mut waiting: alloc::vec::Vec<_> = around
            .distress
            .calls()
            .filter(|call| !self.services.contains_key(&call.vessel))
            .filter(|call| self.missions.values().all(|m| !m.concerns(call.vessel)))
            // A player asks for help itself: nobody flies its vessel home for it.
            .filter(|call| {
                !around
                    .presence
                    .commanded_vessels()
                    .any(|v| v == call.vessel)
            })
            .filter(|call| around.flight.joinable(call.vessel).is_some())
            .filter_map(|call| Some((call, *self.responses.get(&call.nature)?)))
            .collect();
        waiting.sort_by_key(|(call, _)| (call.since_ms, call.vessel));
        waiting
            .into_iter()
            .find_map(|(call, answer)| self.start(call.vessel, answer, at, around))
    }

    /// The mission of the free rescuer that would join a vessel first.
    fn start(
        &self,
        target: EntityId,
        answer: Answer,
        at: &Moment,
        around: &Around,
    ) -> Option<ComponentFact> {
        let (rescuer, ..) = self.closest(target, answer, at.tick, around, |_| false)?;
        let response = match answer {
            Answer::Transfer => TRANSFER,
            Answer::Tow => TOW,
            Answer::Refuel => REFUEL,
        };
        let fields = [
            ("vessel_id", integer(rescuer)),
            ("target", integer(target)),
            ("response", response),
        ];
        Some(component_fact(at, MISSION_STARTED, &fields))
    }

    /// The free and able rescuer whose rendezvous with a vessel would end first.
    fn closest(
        &self,
        target: EntityId,
        answer: Answer,
        tick: u64,
        around: &Around,
        taken: impl Fn(EntityId) -> bool,
    ) -> Option<(EntityId, Service, Approach)> {
        self.free_rescuers(around)
            .filter(|&(rescuer, _)| !taken(rescuer))
            .filter_map(|(rescuer, service)| {
                let pair = Pair { rescuer, target };
                let approach =
                    around
                        .flight
                        .mission(pair, answer, service.order(), tick, &around.flying)?;
                Some((rescuer, service, approach))
            })
            .min_by_key(|(rescuer, _, approach)| (approach.end_ms, *rescuer))
    }
}
