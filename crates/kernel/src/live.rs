//! The fact log of a kernel with its live state (`specs/noyau/etat-en-memoire.md`): all the
//! kernel deduces from the facts, brought up to date at each fact recorded, without reading
//! the log again.
//!
//! The log is private to this module: the only way to write is to append through [`LiveLog`],
//! which follows each new fact (EM-I3). Nothing here is stored or sent: the log stays the only
//! source (EM-I4), and following its facts from the first one gives the same state (EM-I2).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::sync::Arc;
use alloc::vec::Vec;

use serde::Serialize;

use crate::cargo::{self, Cargo, CargoError};
use crate::catalog::{Catalog, DefinitionError};
use crate::contact::Contacts;
use crate::creation::{Entities, EntityKind};
use crate::credit::{Credit, CreditError};
use crate::crew_health::CrewHealth;
use crate::customs::{self, Customs};
use crate::delivery::{AutonomousCandidate, DeliveryContracts};
use crate::distress::{Distress, DistressError};
use crate::fact::{EntityId, Fact, FactPayload, Payload, Producer};
use crate::fact_log::{FactLog, FactLogError};
use crate::flight::{self, Flight, FlightError, VesselState};
use crate::industry::{self, Industry, IndustryError};
use crate::interception::{self, InterceptionDue, Interceptions, Outcome};
use crate::journal::{Hash, verify_chain_from};
use crate::kernel_snapshot::{
    Deletion, KernelSnapshot, KernelState, RetentionError, UnstoredFacts, VerifiedSnapshot,
};
use crate::market::{ComponentFact, Market};
use crate::needs::Needs;
use crate::personal_items::PersonalItems;
use crate::population::{Population, PopulationError, Surroundings};
use crate::port_incident::PortIncidents;
use crate::presence::Presence;
use crate::quest::{QuestDue, Quests};
use crate::radar::Radar;
use crate::relation::Relations;
use crate::reputation::Reputation;
use crate::rescue::{self, RefuelQuote, Rescue, RescueError};
use crate::retention::Retention;
use crate::rule::{DeclaredFact, RuleDefinition, Rulebook};
use crate::shipyard::Shipyard;
use crate::snapshot::{Snapshot, SnapshotError, checkpoint_position, load_anchored};
use crate::space::Space;
use crate::supply::{self, Supply, SupplyError};
use crate::time::{TickDuration, WorldTime};

const TICK_MS: i64 = TickDuration::REGION_DEFAULT_MS as i64;

/// Which component refused a credit fact: a purchase is also a loading.
pub(crate) enum CreditRefusal {
    Credit(CreditError),
    Cargo(CargoError),
}

impl From<CreditError> for CreditRefusal {
    fn from(error: CreditError) -> Self {
        Self::Credit(error)
    }
}

impl From<CargoError> for CreditRefusal {
    fn from(error: CargoError) -> Self {
        Self::Cargo(error)
    }
}

/// Where a fact stands in the log, whatever facts around it are deleted: its tick and its
/// order number in the tick.
pub(crate) type FactKey = (u64, u32);

fn key_of(fact: &Fact) -> FactKey {
    (fact.tick(), fact.sequence())
}

/// The facts among `old`, about to be deleted, that neither stay nor are kept by a series. A
/// checkpoint changes no state: it holds nothing to keep.
fn unstored(old: &[Fact], retention: &Retention, rules: &Rulebook) -> Vec<UnstoredFacts> {
    let mut by_type: BTreeMap<&str, UnstoredFacts> = BTreeMap::new();
    for fact in old {
        if retention.keeps(fact) || fact.payload().as_checkpoint().is_some() || rules.stores(fact) {
            continue;
        }
        let name = fact.payload().fact_type();
        let facts = by_type.entry(name).or_insert_with(|| UnstoredFacts {
            fact_type: name.to_string(),
            count: 0,
            first_tick: fact.tick(),
            last_tick: fact.tick(),
        });
        facts.count += 1;
        // The log is in tick order.
        facts.last_tick = fact.tick();
    }
    by_type.into_values().collect()
}

/// What a fact does to the encounter of a vessel with a navy.
#[derive(Clone, Copy)]
struct Stopped {
    /// The fact is not the end of the encounter.
    ongoing: bool,
    /// Who kept the customs of which State from the cargo.
    evaded: Option<(EntityId, EntityId)>,
}

/// What the facts of a log give. The rules are kept apart, in [`LiveLog`]: a fact enters them
/// only once its own rules have read the tables.
#[derive(Clone, Debug, Default, Serialize)]
pub(crate) struct LiveState {
    pub(crate) catalog: Catalog,
    pub(crate) entities: Entities,
    /// Effective plans, imported with the zero state or reconstructed from later facts.
    #[serde(
        skip_serializing_if = "BTreeMap::is_empty",
        serialize_with = "crate::market::as_pairs"
    )]
    pub(crate) place_layouts: BTreeMap<EntityId, (String, String)>,
    /// The effective plans, read once: every view and check of a station looks into them.
    #[serde(skip)]
    pub(crate) place_plans: BTreeMap<EntityId, Arc<serde_json::Value>>,
    /// Derived from the effective plans.
    #[serde(skip)]
    pub(crate) dock_sizes: flight::DockSizes,
    pub(crate) market: Market,
    pub(crate) industry: Industry,
    pub(crate) population: Population,
    pub(crate) retention: Retention,
    #[serde(skip_serializing_if = "Space::is_empty")]
    pub(crate) space: Space,
    #[serde(skip_serializing_if = "Cargo::is_unused")]
    pub(crate) cargo: Cargo,
    #[serde(skip_serializing_if = "DeliveryContracts::is_unused")]
    pub(crate) delivery: DeliveryContracts,
    #[serde(skip_serializing_if = "Credit::is_unused")]
    pub(crate) credit: Credit,
    #[serde(skip_serializing_if = "CrewHealth::is_unused")]
    pub(crate) crew_health: CrewHealth,
    #[serde(skip_serializing_if = "Needs::is_unused")]
    pub(crate) needs: Needs,
    #[serde(skip_serializing_if = "PortIncidents::is_unused")]
    pub(crate) port_incidents: PortIncidents,
    #[serde(skip_serializing_if = "crate::door_maintenance::Doors::is_unused")]
    pub(crate) doors: crate::door_maintenance::Doors,
    #[serde(skip_serializing_if = "Contacts::is_unused")]
    pub(crate) contacts: Contacts,
    #[serde(default, skip_serializing_if = "PersonalItems::is_empty")]
    pub(crate) personal_items: PersonalItems,
    #[serde(skip_serializing_if = "Shipyard::is_unused")]
    pub(crate) shipyard: Shipyard,
    #[serde(skip_serializing_if = "crate::crew_guest::Guests::is_unused")]
    pub(crate) guests: crate::crew_guest::Guests,
    #[serde(skip_serializing_if = "Quests::is_unused")]
    pub(crate) quests: Quests,
    #[serde(skip_serializing_if = "Interceptions::is_unused")]
    pub(crate) interceptions: Interceptions,
    #[serde(skip_serializing_if = "Customs::is_unused")]
    pub(crate) customs: Customs,
    #[serde(skip_serializing_if = "Reputation::is_unused")]
    pub(crate) reputation: Reputation,
    #[serde(skip_serializing_if = "Flight::is_unused")]
    pub(crate) flight: Flight,
    #[serde(skip_serializing_if = "Supply::is_unused")]
    pub(crate) supply: Supply,
    #[serde(skip_serializing_if = "Distress::is_unused")]
    pub(crate) distress: Distress,
    #[serde(skip_serializing_if = "Rescue::is_unused")]
    pub(crate) rescue: Rescue,
    pub(crate) relations: Relations,
    #[serde(skip_serializing_if = "Presence::is_unused")]
    pub(crate) presence: Presence,
    #[serde(skip_serializing_if = "Radar::is_unused")]
    pub(crate) radar: Radar,
    /// Number of facts taken into account, checkpoints apart: the rank of a new one, which
    /// orders two refusals.
    recorded: usize,
    /// The first fact each intention produced.
    #[serde(skip)]
    intents: BTreeMap<String, FactKey>,
    /// The entries of each logbook, in recording order.
    #[serde(skip)]
    logbooks: BTreeMap<EntityId, Vec<FactKey>>,
    /// Stations changed since their population checks last passed (section 3.4). A cache of
    /// what is left to check: every other station passes them once the deadlines reached are
    /// run, as they are before any write.
    #[serde(skip)]
    unsettled: BTreeSet<EntityId>,
}

impl LiveState {
    /// Keeps the plan of `place` read, with what is derived from it.
    pub(crate) fn read_place_plan(&mut self, place: EntityId, layout_json: &str) {
        let plan = serde_json::from_str::<serde_json::Value>(layout_json).ok();
        flight::read_dock_sizes(&mut self.dock_sizes, place, plan.as_ref());
        if let Some(plan) = plan {
            self.place_plans.insert(place, Arc::new(plan));
        }
    }

    /// Gives the routine the seed of its draws, from the header of the FactLog.
    pub(crate) fn set_seed(&mut self, seed: u64) {
        self.presence.routine.set_seed(seed);
    }

    /// Takes into account the next recorded fact.
    pub(crate) fn follow(&mut self, fact: &Fact) {
        // A checkpoint changes nothing, so that a snapshot need not count its own.
        if fact.payload().as_checkpoint().is_some() {
            return;
        }
        let hit_room = match fact.payload() {
            FactPayload::Declared(hit) if hit.fact.name == "character.projectile.hit" => hit
                .fields
                .get("target")
                .and_then(|id| u64::try_from(*id).ok())
                .and_then(|id| {
                    match self.presence.room_of(
                        EntityId(id),
                        fact.tick(),
                        &self.catalog,
                        |vessel| self.cargo.class_of(vessel),
                    ) {
                        crate::presence::RoomOf::InRoom { vessel, room } => Some((vessel, room)),
                        crate::presence::RoomOf::NotAboard => None,
                    }
                }),
            _ => None,
        };
        self.index(fact);
        self.retention.follow(fact);
        self.catalog.apply(fact.payload());
        self.entities.apply(self.recorded, fact.payload());
        if let FactPayload::PlaceLayoutMaterialized {
            place,
            generator_version,
            layout_json,
        } = fact.payload()
        {
            if !self.place_layouts.contains_key(place) {
                self.read_place_plan(*place, layout_json);
                self.place_layouts
                    .insert(*place, (generator_version.clone(), layout_json.clone()));
            }
            self.contacts
                .load_policy(core::iter::once(layout_json.as_str()));
        }
        self.recorded += 1;
        self.market.follow(fact);
        self.industry.follow(fact);
        self.population.follow(fact);
        self.space.follow(fact.payload());
        self.cargo.follow_at(fact.tick(), fact.payload());
        self.delivery.follow(
            fact.payload(),
            matches!(
                fact.produced_by.as_ref(),
                Some(crate::fact::Producer::Intent(_))
            ),
        );
        self.credit.follow(fact);
        self.crew_health.follow(fact, hit_room);
        self.needs.follow(fact);
        self.port_incidents.follow(fact);
        self.doors.follow(fact);
        self.contacts.follow(fact);
        self.personal_items.follow(fact);
        if let Some(fitting) = self.shipyard.fitting(fact.payload()) {
            self.cargo.fit(&fitting, &self.catalog);
        }
        if let Some((vessel, torpedoes)) = self.interceptions.torpedo_spent(fact) {
            self.cargo.spend(vessel, torpedoes);
        }
        self.shipyard.follow(fact);
        self.guests.follow(fact);
        self.quests.follow(fact);
        let around = flight::Around {
            entities: &self.entities,
            catalog: &self.catalog,
            cargo: &self.cargo,
            space: &self.space,
            dock_sizes: &self.dock_sizes,
            interceptions: &self.interceptions,
        };
        // The place a departure leaves is known only until the flight follows it.
        let exposed = self.interceptions.exposed(fact).and_then(|exposure| {
            let place = exposure
                .place
                .or_else(|| self.flight.origin(exposure.vessel, &around))?;
            Some((exposure, place))
        });
        if let Some((vessel, berth)) = self.flight.follow(fact, &around) {
            self.entities.set_berth(vessel, berth);
        }
        let stopped = self.stopped_by_navy(fact);
        self.interceptions.follow(fact);
        self.follow_rendezvous(fact);
        // What the crew does to a navy is no deed against pirates.
        if stopped.is_none_or(|navy| navy.ongoing) {
            self.reputation
                .follow(fact, &self.delivery, &self.cargo, &self.quests);
        }
        if let Some((culprit, state)) = stopped.and_then(|navy| navy.evaded) {
            self.reputation.smuggled(culprit, state);
        }
        self.follow_customs(fact);
        if let Some((hunter, place)) = self.quests.hunt_fulfilled_by(fact)
            && let Some(state) = self.interceptions.state_of(place)
        {
            self.reputation.hunt_fulfilled(hunter, state);
        }
        if let FactPayload::Declared(lost) = fact.payload()
            && lost.fact.name == crate::cargo::CONTAINER_DAMAGED
            && let (Some(container), Some(good), Some(quantity)) = (
                lost.fields.get("container"),
                lost.fields.get("good"),
                lost.fields.get("quantity"),
            )
            && let Some(vessel) = u64::try_from(*container)
                .ok()
                .and_then(|container| self.cargo.carrier_of(EntityId(container)))
        {
            self.interceptions
                .follow_loss(vessel, *good, *quantity, fact.tick());
        }
        if let Some((exposure, place)) = exposed
            && self.is_played_aboard(exposure.vessel, fact.tick())
        {
            let vessel = exposure.vessel;
            let hunted = |place| {
                let hunts = self.hunts_aboard(vessel, place, fact.tick());
                hunts.first().map(|(_, _, hunt)| hunt.band)
            };
            // The band hunted at the end of a flight is met there, not at its departure.
            let (place, hunted, arrival) = self
                .flight
                .arrival(vessel)
                .and_then(|(to, at)| Some((to, Some(hunted(to)?), Some(at))))
                .unwrap_or_else(|| (place, hunted(place), None));
            let wanted = self
                .interceptions
                .state_of(place)
                .is_some_and(|state| !self.wanted_aboard(vessel, state, fact.tick()).is_empty());
            self.interceptions
                .watch(exposure, place, (hunted, arrival), wanted, fact.tick());
        }
        let around = supply::Around {
            entities: &self.entities,
            market: &self.market,
            population: &self.population,
            cargo: &self.cargo,
            credit: &self.credit,
            space: &self.space,
            flight: &self.flight,
            flying: flight::Around {
                entities: &self.entities,
                catalog: &self.catalog,
                cargo: &self.cargo,
                space: &self.space,
                dock_sizes: &self.dock_sizes,
                interceptions: &self.interceptions,
            },
        };
        self.supply.follow(fact, &around);
        self.distress.follow(fact);
        let around = rescue::Around {
            entities: &self.entities,
            space: &self.space,
            credit: &self.credit,
            supply: &self.supply,
            distress: &self.distress,
            flight: &self.flight,
            presence: &self.presence,
            flying: flight::Around {
                entities: &self.entities,
                catalog: &self.catalog,
                cargo: &self.cargo,
                space: &self.space,
                dock_sizes: &self.dock_sizes,
                interceptions: &self.interceptions,
            },
        };
        self.rescue.follow(fact, &around);
        self.relations.follow(fact);
        let cargo = &self.cargo;
        self.presence
            .follow(fact, &self.catalog, |vessel| cargo.class_of(vessel));
        self.radar.follow(fact);
        self.unsettled
            .extend(self.population.stations_changed_by(fact.payload()));
        // A vessel of the zero state that holds occupies no dock.
        if fact.is_of_zero_state()
            && let Some((vessel, _)) = Flight::holding_of(fact.payload())
        {
            self.entities.set_berth(vessel, None);
        }
    }

    /// Takes into account an object of the zero state of a world: what the fact that would
    /// have created it changes, with no fact recorded (`specs/noyau/genese-du-monde-de-depart.md`,
    /// section 2, point 4). A vessel that holds occupies no dock.
    pub(crate) fn absorb(&mut self, payload: FactPayload) {
        self.follow(&Fact::of_zero_state(payload));
    }

    /// The indexes of the facts a kernel hands back.
    fn index(&mut self, fact: &Fact) {
        if let Some(intent) = fact.produced_by() {
            self.intents
                .entry(intent.to_string())
                .or_insert(key_of(fact));
        }
        if let FactPayload::LogbookEntryRecorded { logbook, .. } = fact.payload() {
            self.logbooks
                .entry(*logbook)
                .or_default()
                .push(key_of(fact));
        }
    }

    /// Test support: changes a part of the state a snapshot holds.
    #[cfg(feature = "test-support")]
    pub(crate) fn damage(&mut self) {
        self.recorded += 1;
    }

    pub(crate) fn intent(&self, id: &str) -> Option<FactKey> {
        self.intents.get(id).copied()
    }

    pub(crate) fn entries_of(&self, logbook: EntityId) -> &[FactKey] {
        self.logbooks.get(&logbook).map_or(&[], Vec::as_slice)
    }

    /// Whether the cargo component accepts a fact not yet recorded.
    pub(crate) fn check_cargo(&self, fact: &DeclaredFact) -> Result<(), CargoError> {
        self.cargo.check(fact, &self.around_cargo())
    }

    /// Whether the account of a station can be opened, or a purchase made: the parties, then
    /// the loading at the seller, then the payment (specs/noyau/credits-et-achats.md, 3.6).
    pub(crate) fn check_credit(&self, fact: &DeclaredFact) -> Result<(), CreditRefusal> {
        if Credit::is_declaration(&fact.fact) {
            self.credit
                .check_declaration(fact, &self.entities, &self.population)?;
        } else if Credit::is_purchase(&fact.fact) {
            self.credit.check_parties(fact)?;
            self.cargo
                .check_loading(fact, &self.around_cargo(), "seller")?;
            self.credit.check_payment(fact, &self.market)?;
        } else if Credit::is_bill(&fact.fact) {
            self.credit.check_bill(fact)?;
        }
        Ok(())
    }

    /// Whether the flight component accepts a source fact to record at `tick`, `ordered` by a
    /// character or not.
    pub(crate) fn check_flight(
        &self,
        fact: &DeclaredFact,
        tick: u64,
        ordered: bool,
    ) -> Result<(), FlightError> {
        self.flight
            .check(fact, &self.around_flight(), tick, ordered)
    }

    /// Whether the supply component accepts the declaration of a service not yet recorded.
    pub(crate) fn check_supply(&self, fact: &DeclaredFact) -> Result<(), SupplyError> {
        self.supply.check(fact, &self.around_supply())
    }

    pub(crate) fn check_industry(&self, fact: &DeclaredFact) -> Result<(), IndustryError> {
        self.industry.check(fact)
    }

    /// Whether the distress component accepts a source fact not yet recorded.
    pub(crate) fn check_distress(&self, fact: &DeclaredFact) -> Result<(), DistressError> {
        self.distress.check(fact, &self.entities)
    }

    /// Whether the rescue component accepts the declaration of a service not yet recorded.
    pub(crate) fn check_rescue(&self, fact: &DeclaredFact) -> Result<(), RescueError> {
        self.rescue.check(fact, &self.around_rescue())
    }

    /// The next fact the flights owe at `tick` or before.
    pub(crate) fn flight_due(&self, tick: u64) -> Option<ComponentFact> {
        self.flight.next_due(tick, &self.around_flight())
    }

    /// The next fact the rescue services owe at `tick` or before.
    pub(crate) fn rescue_due(&self, tick: u64) -> Option<ComponentFact> {
        let accepts = |fact: &DeclaredFact, at| self.accepts(fact, at);
        self.rescue.next_due(tick, &self.around_rescue(), accepts)
    }

    /// What filling the tank of a vessel in flight would be, asked at `tick`.
    pub(crate) fn refuel_quote(&self, vessel: EntityId, tick: u64) -> Option<RefuelQuote> {
        self.rescue
            .refuel_quote(vessel, tick, &self.around_rescue())
    }

    /// The next autonomous delivery contract expiration at `tick` or before.
    pub(crate) fn delivery_due(&self, tick: u64) -> Option<ComponentFact> {
        self.delivery.next_due(tick)
    }

    /// What the quests owe the world at `tick` or before
    /// (`specs/noyau/quete-du-colis-personnel.md`, QC-R3, QC-R15, QC-R16).
    pub(crate) fn quest_due(&self, tick: u64) -> Option<QuestDue> {
        self.quests.next_due(tick)
    }

    /// What the encounters owe the world at `tick` or before (`specs/noyau/interception.md`).
    pub(crate) fn interception_due(&self, tick: u64) -> Option<InterceptionDue> {
        self.interceptions.next_due(tick)
    }

    /// How `fact` ends the encounter of a vessel with a navy, not yet followed.
    fn stopped_by_navy(&self, fact: &Fact) -> Option<Stopped> {
        let FactPayload::Declared(declared) = fact.payload() else {
            return None;
        };
        let ended = declared.fact.name == interception::ENDED;
        if !ended && declared.fact.name != flight::JUMP_STARTED {
            return None;
        }
        let vessel = u64::try_from(*declared.fields.get("vessel_id")?).ok()?;
        let vessel = EntityId(vessel);
        let open = self.interceptions.encounter(vessel)?;
        let state = open.navy?;
        let outcome = declared.fields.get("outcome").copied();
        let boarded = outcome
            .and_then(Outcome::from_code)
            .is_some_and(Outcome::is_looted);
        // Whoever jumps away or drives a patrol off has kept the customs from its cargo.
        let culprit = fact
            .executor()
            .or_else(|| self.presence.commander_of(vessel))
            .filter(|_| open.customs && !boarded);
        Some(Stopped {
            ongoing: !ended,
            evaded: culprit.map(|culprit| (culprit, state)),
        })
    }

    /// A vessel at its berth awaits the customs when it brings goods from another State, and an
    /// inspection costs the carriers at fault their reputation.
    fn follow_customs(&mut self, fact: &Fact) {
        self.customs.follow(fact);
        let FactPayload::Declared(declared) = fact.payload() else {
            return;
        };
        let entity = |name: &str| {
            let id = declared.fields.get(name)?;
            u64::try_from(*id).ok().map(EntityId)
        };
        match declared.fact.name.as_str() {
            flight::DOCKING_COMPLETED => {
                if let (Some(vessel), Some(place)) = (entity("vessel_id"), entity("station"))
                    && let Some(state) = self.interceptions.state_of(place)
                    && self.is_inspectable(vessel, state, fact.tick())
                {
                    self.customs.expect(vessel, place, state, fact.tick());
                }
            }
            customs::INSPECTED => {
                if let (Some(carrier), Some(state)) = (entity("character"), entity("organization"))
                {
                    self.reputation.smuggled(carrier, state);
                }
            }
            _ => {}
        }
    }

    /// Whether the customs of `state` have something to look for aboard `vessel`: a State that
    /// forbids some goods, a player aboard, goods from another State, and no inspection just made.
    pub(crate) fn is_inspectable(&self, vessel: EntityId, state: EntityId, tick: u64) -> bool {
        self.customs.prohibited(state).next().is_some()
            && !self.customs.has_cleared(vessel, state, tick)
            && self.is_played_aboard(vessel, tick)
            && self
                .cargo
                .containers_of(vessel)
                .into_iter()
                .any(|container| {
                    let laden = self
                        .cargo
                        .container(container)
                        .is_some_and(|container| container.content().is_some());
                    laden
                        && self
                            .delivery
                            .accepted_for_container(container)
                            .and_then(|part| self.interceptions.state_of(part.offer_station))
                            .is_some_and(|origin| origin != state)
                })
    }

    /// The parts of contracts whose goods travel aboard `vessel` without papers to a State that
    /// forbids them, each with its containers.
    pub(crate) fn smuggled_aboard(
        &self,
        vessel: EntityId,
        state: EntityId,
    ) -> BTreeMap<EntityId, Vec<EntityId>> {
        let mut parts: BTreeMap<EntityId, Vec<EntityId>> = BTreeMap::new();
        for container in self.cargo.containers_of(vessel) {
            if let Some(part) = self.delivery.accepted_for_container(container)
                && self.customs.forbids(state, part.good)
                && self.quests.smuggled_by(part.contract).is_some()
            {
                parts.entry(part.contract).or_default().push(container);
            }
        }
        parts
    }

    /// Whether the State of `to` forbids to bring `good` in from the State of `from`.
    pub(crate) fn is_prohibited(&self, from: EntityId, to: EntityId, good: i64) -> bool {
        let state_of = |station| self.interceptions.state_of(station);
        state_of(to).is_some_and(|state| {
            self.customs.forbids(state, good)
                && state_of(from).is_some_and(|origin| origin != state)
        })
    }

    /// The chance, out of a thousand, that a patrol of the customs stops `vessel`.
    pub(crate) fn patrol_chance(&self, vessel: EntityId, tick: u64) -> u32 {
        let Some(policy) = self.customs.policy() else {
            return 0;
        };
        self.interceptions
            .patrolled_arrival(vessel)
            .filter(|state| self.is_inspectable(vessel, *state, tick))
            .map_or(0, |_| policy.patrol)
    }

    /// Whether the customs of `state` distrust someone aboard `vessel`.
    pub(crate) fn is_suspect(&self, vessel: EntityId, state: EntityId, tick: u64) -> bool {
        self.customs.policy().is_some_and(|policy| {
            self.played_aboard(vessel, tick)
                .any(|character| self.reputation.points(character, state) <= policy.threshold)
        })
    }

    /// A played vessel that has just joined another, still there, meets it when it is one of the
    /// pirates.
    fn follow_rendezvous(&mut self, fact: &Fact) {
        let FactPayload::Declared(declared) = fact.payload() else {
            return;
        };
        if declared.fact.name != flight::RENDEZVOUS_COMPLETED {
            return;
        }
        let entity = |name: &str| {
            let id = declared.fields.get(name)?;
            u64::try_from(*id).ok().map(EntityId)
        };
        let (Some(vessel), Some(target)) = (entity("vessel_id"), entity("target")) else {
            return;
        };
        let tick = fact.tick();
        let around = self.around_flight();
        // The instant of the rendezvous, which falls within the minute of its tick.
        let at_ms = declared
            .fields
            .get("event_ms")
            .copied()
            .or_else(|| i64::try_from(tick).ok()?.checked_mul(flight::TICK_MS));
        let position = |of| self.flight.position(of, at_ms?, &around).ok();
        let beside = self.flight.is_underway(target)
            && position(vessel)
                .zip(position(target))
                .is_some_and(|(from, at)| self.radar.reaches(from, at));
        if !beside || !self.is_played_aboard(vessel, tick) {
            return;
        }
        if let Some(place) = self.flight.near(vessel) {
            self.interceptions.join(vessel, target, place, tick);
        }
    }

    /// Whether a present player stands aboard `vessel`.
    pub(crate) fn is_played_aboard(&self, vessel: EntityId, tick: u64) -> bool {
        self.played_aboard(vessel, tick).next().is_some()
    }

    /// The characters of the players aboard `vessel` that `authority` wants, with their bail.
    pub(crate) fn wanted_aboard(
        &self,
        vessel: EntityId,
        authority: EntityId,
        tick: u64,
    ) -> Vec<(EntityId, i64)> {
        self.played_aboard(vessel, tick)
            .filter_map(|character| {
                let bail = self.port_incidents.wanted_by(authority, character)?;
                Some((character, bail))
            })
            .collect()
    }

    /// The hunting contracts the players aboard `vessel` hold around `place`: request, holder and
    /// what it hunts.
    pub(crate) fn hunts_aboard(
        &self,
        vessel: EntityId,
        place: EntityId,
        tick: u64,
    ) -> Vec<(EntityId, EntityId, crate::quest::Hunt)> {
        self.played_aboard(vessel, tick)
            .flat_map(|holder| {
                let hunts = self.quests.hunts(holder, place);
                hunts.map(move |(request, hunt)| (request, holder, hunt))
            })
            .collect()
    }

    fn played_aboard(&self, vessel: EntityId, tick: u64) -> impl Iterator<Item = EntityId> + '_ {
        self.needs.present().filter(move |character| {
            let room = self.presence.room_of(*character, tick, &self.catalog, |aboard| {
                self.cargo.class_of(aboard)
            });
            matches!(room, crate::presence::RoomOf::InRoom { vessel: aboard, .. } if aboard == vessel)
        })
    }

    fn around_rescue(&self) -> rescue::Around<'_> {
        rescue::Around {
            entities: &self.entities,
            space: &self.space,
            credit: &self.credit,
            supply: &self.supply,
            distress: &self.distress,
            flight: &self.flight,
            presence: &self.presence,
            flying: self.around_flight(),
        }
    }

    /// The next fact the supply services owe at `tick` or before.
    pub(crate) fn supply_due(&self, tick: u64) -> Option<ComponentFact> {
        let accepts = |fact: &DeclaredFact, at| self.accepts(fact, at);
        self.supply.next_due(tick, &self.around_supply(), accepts)
    }

    /// The next container whose preparation ends at `tick` or before.
    pub(crate) fn cargo_due(&self, tick: u64) -> Option<ComponentFact> {
        self.cargo.next_fact_due(tick)
    }

    pub(crate) fn job_due(&self, tick: u64) -> Option<u64> {
        self.cargo.job_due_tick(tick)
    }

    pub(crate) fn industry_due(&self, tick: u64) -> Option<industry::ComponentFact> {
        self.industry.next_due(tick, &self.market)
    }

    /// Whether the component a fact belongs to accepts it, as for a source fact.
    fn accepts(&self, fact: &DeclaredFact, tick: u64) -> bool {
        if Credit::is_purchase(&fact.fact) || Credit::is_bill(&fact.fact) {
            self.check_credit(fact).is_ok()
        } else if Distress::is_distress_type(&fact.fact) {
            self.check_distress(fact).is_ok()
        } else if Flight::is_flight_type(&fact.fact) {
            self.check_flight(fact, tick, false).is_ok()
        } else {
            // The cargo component judges its own facts and lets the others pass.
            self.check_cargo(fact).is_ok()
        }
    }

    fn around_supply(&self) -> supply::Around<'_> {
        supply::Around {
            entities: &self.entities,
            market: &self.market,
            population: &self.population,
            cargo: &self.cargo,
            credit: &self.credit,
            space: &self.space,
            flight: &self.flight,
            flying: self.around_flight(),
        }
    }

    /// What the flight component reads outside itself.
    pub(crate) fn around_flight(&self) -> flight::Around<'_> {
        flight::Around {
            entities: &self.entities,
            catalog: &self.catalog,
            cargo: &self.cargo,
            space: &self.space,
            dock_sizes: &self.dock_sizes,
            interceptions: &self.interceptions,
        }
    }

    /// Freight per kilogram of a good between two stations: the tariff of their zones, or the
    /// tariff of the good where no zone is declared.
    pub(crate) fn freight_tariff(&self, from: EntityId, to: EntityId, good: i64) -> Option<i64> {
        self.delivery
            .zone_tariff(from, to)
            .map(|zone| zone.per_kilogram)
            .or_else(|| self.catalog.freight_tariff(good))
    }

    /// What a station holds of a good.
    pub(crate) fn stock(&self, station: EntityId, good: i64) -> i64 {
        i64::try_from(station.0)
            .ok()
            .and_then(|station| self.market.line(station, good))
            .map_or(0, |line| line.stock)
    }

    /// What the accepted parts of a station are still to load of a good: their carrier is
    /// named, its container is empty. Packed parts have already left the stock.
    pub(crate) fn promised(&self, station: EntityId, good: i64) -> i64 {
        self.delivery
            .accepted_contracts()
            .filter(|part| part.offer_station == station && part.good == good)
            .filter(|part| {
                part.container
                    .and_then(|container| self.cargo.container(container))
                    .is_some_and(|container| container.content().is_none())
            })
            .fold(0, |sum, part| sum.saturating_add(part.quantity))
    }

    /// What a station holds of a good and has promised to no carrier.
    pub(crate) fn unpromised_stock(&self, station: EntityId, good: i64) -> i64 {
        self.stock(station, good)
            .saturating_sub(self.promised(station, good))
    }

    /// The empty containers of the crewed vessels moored at a station.
    pub(crate) fn available_carriers(&self, offer_station: EntityId) -> Vec<AutonomousCandidate> {
        let around = self.around_flight();
        self.entities
            .known()
            .iter()
            .filter_map(|(vessel, kind)| (*kind == EntityKind::Vessel).then_some(*vessel))
            .filter(|vessel| {
                !self.supply.serves(*vessel)
                    && !self.rescue.serves(*vessel)
                    && matches!(
                        self.flight.state(*vessel, &around),
                        Ok(VesselState::Moored { station }) if station == offer_station
                    )
            })
            .flat_map(|vessel| {
                let character = self
                    .entities
                    .crew_of(vessel)
                    .next()
                    .map(|(character, _)| *character);
                self.cargo
                    .containers_of(vessel)
                    .into_iter()
                    .filter_map(move |container| {
                        self.cargo
                            .container(container)
                            .filter(|container| container.content().is_none())
                            .and_then(|_| {
                                character.map(|character| AutonomousCandidate {
                                    character,
                                    vessel,
                                    container,
                                })
                            })
                    })
            })
            .collect::<Vec<_>>()
    }

    fn around_cargo(&self) -> cargo::Around<'_> {
        cargo::Around {
            entities: &self.entities,
            market: &self.market,
            population: &self.population,
        }
    }

    /// Whether the population component accepts a fact not yet recorded.
    pub(crate) fn check_population(
        &mut self,
        payload: &FactPayload,
    ) -> Result<(), PopulationError> {
        let around = Surroundings {
            market: &self.market,
            catalog: &self.catalog,
            entities: self.entities.known(),
        };
        self.population.check(payload, &around, &mut self.unsettled)
    }
}

/// The fact log of one region and what it gives.
#[derive(Clone, Debug)]
pub(crate) struct LiveLog {
    facts: FactLog,
    state: LiveState,
    /// Number of facts the state holds.
    followed: usize,
    rules: Rulebook,
    /// Number of facts the rules hold.
    booked: usize,
    #[cfg(feature = "test-support")]
    probe: probe::Probe,
}

impl LiveLog {
    pub(crate) fn new(region: &str) -> Self {
        Self::with_header(region, crate::journal::JournalHeader::UNSEEDED)
    }

    pub(crate) fn with_header(region: &str, header: crate::journal::JournalHeader) -> Self {
        let facts = FactLog::with_header(region, header);
        let mut state = LiveState::default();
        state.set_seed(facts.header().seed);
        LiveLog {
            facts,
            state,
            followed: 0,
            rules: Rulebook::default(),
            booked: 0,
            #[cfg(feature = "test-support")]
            probe: probe::Probe::default(),
        }
    }

    /// The log itself, for callers outside the kernel. The kernel does not read it back.
    /// Whether the log holds a checkpoint: a world already started, or already restored.
    pub(crate) fn has_checkpoint(&self) -> bool {
        self.facts
            .facts()
            .iter()
            .any(|f| f.payload().as_checkpoint().is_some())
    }

    /// Replaces the state by the one the zero state of the world gives, before its checkpoint.
    pub(crate) fn set_zero_state(&mut self, mut state: LiveState) {
        state.set_seed(self.seed());
        #[cfg(feature = "test-support")]
        self.probe.set_base(&state, self.facts.len());
        self.state = state;
    }

    /// Changes how characters are called, nothing of the world: no fact, no state hash.
    pub(crate) fn set_naming_accounts(&mut self, accounts: BTreeSet<String>) {
        self.state.entities.set_naming_accounts(accounts);
    }

    pub(crate) fn as_fact_log(&self) -> &FactLog {
        &self.facts
    }

    /// The seed of the counter-based draws, from the journal header.
    pub(crate) fn seed(&self) -> u64 {
        self.facts.header().seed
    }

    pub(crate) fn state(&self) -> &LiveState {
        &self.state
    }

    pub(crate) fn state_mut(&mut self) -> &mut LiveState {
        &mut self.state
    }

    pub(crate) fn len(&self) -> usize {
        self.facts.len()
    }

    pub(crate) fn last_tick(&self) -> Option<u64> {
        self.facts.facts().last().map(Fact::tick)
    }

    /// The earliest tick a fact can still be written at: a checkpoint closes its own.
    pub(crate) fn first_open_tick(&self) -> u64 {
        self.facts.facts().last().map_or(0, |last| {
            let closed = last.payload().as_checkpoint().is_some();
            last.tick().saturating_add(u64::from(closed))
        })
    }

    /// A recorded fact a write of the test support hands back.
    #[cfg(feature = "test-support")]
    pub(crate) fn fact(&self, position: usize) -> &Fact {
        self.probe.count_read();
        &self.facts.facts()[position]
    }

    /// A fact an index of the state designates, which the kernel hands to its caller.
    pub(crate) fn indexed(&self, (tick, sequence): FactKey) -> &Fact {
        #[cfg(feature = "test-support")]
        self.probe.count_read();
        self.facts
            .find(tick, sequence)
            .expect("an index designates a fact of the log")
    }

    /// The rules recorded by the facts before `position`, which never goes backwards.
    pub(crate) fn rules_before(&mut self, position: usize) -> &Rulebook {
        debug_assert!(position >= self.booked, "the rules only move forward");
        for fact in &self.facts.facts()[self.booked..position] {
            self.rules.record(fact);
        }
        self.booked = position;
        &self.rules
    }

    pub(crate) fn check_population(
        &mut self,
        payload: &FactPayload,
    ) -> Result<(), PopulationError> {
        self.state.check_population(payload)
    }

    /// Whether a retention definition not yet recorded is accepted.
    pub(crate) fn check_retention(&mut self, payload: &FactPayload) -> Result<(), DefinitionError> {
        self.rules_before(self.len());
        self.state
            .retention
            .validate(&self.state.catalog, &self.rules, payload)
    }

    pub(crate) fn append(
        &mut self,
        tick: u64,
        executor: Option<EntityId>,
        payload: FactPayload,
    ) -> Result<&Fact, FactLogError> {
        self.write(|facts| facts.append(tick, executor, payload).map(drop))?;
        Ok(self.last())
    }

    pub(crate) fn append_caused_by(
        &mut self,
        tick: u64,
        executor: Option<EntityId>,
        causation: Option<String>,
        payload: FactPayload,
    ) -> Result<&Fact, FactLogError> {
        self.write(|facts| {
            facts
                .append_caused_by(tick, executor, causation, payload)
                .map(drop)
        })?;
        Ok(self.last())
    }

    pub(crate) fn append_produced_by(
        &mut self,
        tick: u64,
        executor: Option<EntityId>,
        intent: String,
        payload: FactPayload,
    ) -> Result<&Fact, FactLogError> {
        self.write(|facts| {
            facts
                .append_produced_by(tick, executor, intent, payload)
                .map(drop)
        })?;
        Ok(self.last())
    }

    /// Appends all the facts or none, and returns them.
    pub(crate) fn append_all(
        &mut self,
        tick: u64,
        executor: Option<EntityId>,
        causation: Option<String>,
        produced_by: Option<Producer>,
        payloads: Vec<FactPayload>,
    ) -> Result<Vec<Fact>, FactLogError> {
        let before = self.len();
        self.write(|facts| {
            facts
                .append_all(tick, executor, causation, produced_by, payloads)
                .map(drop)
        })?;
        Ok(self.facts.facts()[before..].to_vec())
    }

    /// The last fact, which the kernel has just recorded.
    pub(crate) fn last(&self) -> &Fact {
        self.facts.facts().last().expect("a fact was just recorded")
    }

    /// Records the checkpoint of `tick` and returns the snapshot bound to it.
    pub(crate) fn snapshot(&mut self, tick: u64) -> Result<KernelSnapshot, RetentionError> {
        self.rules_before(self.len());
        let mut state = KernelState {
            state: self.state.clone(),
            rules: self.rules.clone(),
        };
        // The log gives them back.
        state.state.intents.clear();
        state.state.logbooks.clear();
        let time = WorldTime(
            i64::try_from(tick)
                .unwrap_or(i64::MAX)
                .saturating_mul(TICK_MS),
        );
        let mut taken = Err(SnapshotError::CheckpointMissing);
        self.write(|facts| {
            taken = Snapshot::take(facts, tick, time, &state);
            Ok(())
        })
        .map_err(|error| RetentionError::Snapshot(SnapshotError::Log(error)))?;
        taken.map(KernelSnapshot).map_err(RetentionError::Snapshot)
    }

    /// Verifies that `snapshot` and the log give back the state (section 3.6).
    pub(crate) fn verify(
        &self,
        snapshot: &KernelSnapshot,
    ) -> Result<VerifiedSnapshot, RetentionError> {
        authenticate(snapshot, &self.facts, self.facts.head())?;
        Ok(VerifiedSnapshot {
            checkpoint_id: snapshot.checkpoint_id().to_string(),
            region_tick: snapshot.region_tick(),
            state_hash: snapshot.state_hash(),
        })
    }

    /// Removes the ordinary facts older than the duration of the world before the checkpoint
    /// of `snapshot`, and returns how many (section 3.7).
    pub(crate) fn delete_old_facts(
        &mut self,
        snapshot: &VerifiedSnapshot,
    ) -> Result<Deletion, RetentionError> {
        if self.state.retention.duration_ms().is_none() {
            return Err(RetentionError::Undefined);
        }
        let facts = self.facts.facts();
        let index = checkpoint_position(snapshot.region_tick, &snapshot.checkpoint_id, facts)
            .map_err(RetentionError::Snapshot)?;
        let carried = facts[index].payload().as_checkpoint();
        if carried.is_none_or(|c| c.state_hash != snapshot.state_hash.to_hex()) {
            return Err(RetentionError::Snapshot(SnapshotError::StateHashMismatch));
        }
        let retention = &self.state.retention;
        // A duration is positive: the checkpoint is never old.
        let boundary =
            facts.partition_point(|fact| retention.outlived(fact.tick(), snapshot.region_tick));
        self.rules_before(self.len());
        let retention = &self.state.retention;
        let unstored = unstored(&self.facts.facts()[..boundary], retention, &self.rules);
        let removed = self
            .facts
            .remove_before(boundary, |fact| retention.keeps(fact));
        if removed > 0 {
            self.followed = self.len();
            self.booked = self.len();
            // An entry of an ordinary sort leaves the logbook with its fact.
            for entries in self.state.logbooks.values_mut() {
                entries.retain(|&(tick, sequence)| self.facts.find(tick, sequence).is_some());
            }
        }
        Ok(Deletion { removed, unstored })
    }

    /// The first series of `rules`, recorded at `tick`, that asks for facts that may have been
    /// deleted (specs/noyau/series-des-regles.md, section 3.8): its name and its rule key.
    pub(crate) fn destroyed_past(
        &mut self,
        rules: &[RuleDefinition],
        tick: u64,
    ) -> Option<(String, String)> {
        self.rules_before(self.len());
        rules.iter().find_map(|rule| {
            self.rules
                .missing_past(rule, tick)
                .find(|(declaration, ticks)| {
                    self.state
                        .retention
                        .may_have_destroyed(&declaration.fact, ticks, tick)
                })
                .map(|(declaration, _)| (declaration.name.clone(), rule.key.clone()))
        })
    }

    /// The log of a kernel started again from `snapshot` (section 3.8).
    pub(crate) fn restore(
        snapshot: &KernelSnapshot,
        facts: FactLog,
        expected_head: Hash,
    ) -> Result<LiveLog, RetentionError> {
        let KernelState { mut state, rules } = authenticate(snapshot, &facts, expected_head)?;
        state.intents.clear();
        state.logbooks.clear();
        state.set_seed(facts.header().seed);
        for fact in facts.facts() {
            state.index(fact);
        }
        let len = facts.len();
        #[cfg(feature = "test-support")]
        let mut probe = probe::Probe::default();
        #[cfg(feature = "test-support")]
        probe.set_base(&state, len);
        Ok(LiveLog {
            facts,
            state,
            followed: len,
            rules,
            booked: len,
            #[cfg(feature = "test-support")]
            probe,
        })
    }

    /// The single way to write: the state follows what the log accepted.
    fn write(
        &mut self,
        append: impl FnOnce(&mut FactLog) -> Result<(), FactLogError>,
    ) -> Result<(), FactLogError> {
        #[cfg(feature = "test-support")]
        self.probe.allow_write()?;
        let written = append(&mut self.facts);
        for position in self.followed..self.facts.len() {
            self.state.follow(&self.facts.facts()[position]);
        }
        self.followed = self.facts.len();
        written
    }
}

/// The state `snapshot` and `log` give at `expected_head`, once the three conditions of
/// section 3.6 hold: the state is the one of the checkpoint, the kept facts before it are
/// those of the state, and the continuous part of the log is chained up to the head.
fn authenticate(
    snapshot: &KernelSnapshot,
    log: &FactLog,
    expected_head: Hash,
) -> Result<KernelState, RetentionError> {
    let refused = RetentionError::Snapshot;
    let loaded = load_anchored(&snapshot.0, log, expected_head).map_err(refused)?;
    let facts = log.facts();
    let index = checkpoint_position(snapshot.region_tick(), snapshot.checkpoint_id(), facts)
        .map_err(refused)?;
    let retention = &snapshot.0.state().state.retention;
    let part = log
        .continuous_part()
        .map_err(|brk| refused(SnapshotError::Chain(brk)))?;
    let (from, start) = match part {
        Some(from) => {
            let from = from.min(index);
            (from, facts[from].prev_hash())
        }
        None => (0, log.header().hash()),
    };
    verify_chain_from(start, &facts[from..index], facts[index].prev_hash())
        .map_err(|brk| refused(SnapshotError::Chain(brk.shifted(from))))?;
    if !facts[..from].iter().all(|fact| retention.keeps(fact))
        || retention.memory_of(facts[..index].iter()) != retention.memory()
    {
        return Err(refused(SnapshotError::MemoryMismatch));
    }
    Ok(loaded.state)
}

/// Test support of section 5 of the specification: counts the facts read back, compares the
/// live state with a replay and makes a write fail.
#[cfg(feature = "test-support")]
mod probe {
    use alloc::boxed::Box;
    use core::sync::atomic::{AtomicUsize, Ordering};

    use super::{LiveLog, LiveState};
    use crate::fact_log::{FactLog, FactLogError};
    use crate::rule::Rulebook;

    #[derive(Debug, Default)]
    pub(super) struct Probe {
        reads: AtomicUsize,
        /// Writes still allowed; `None`: all of them.
        writes_left: Option<usize>,
        /// Where a replay starts: the state no fact gives (zero state or restored snapshot)
        /// and the number of facts it holds; `None`: the empty state before any fact.
        base: Option<(Box<LiveState>, usize)>,
    }

    impl Clone for Probe {
        fn clone(&self) -> Self {
            Probe {
                reads: AtomicUsize::new(self.reads.load(Ordering::Relaxed)),
                writes_left: self.writes_left,
                base: self.base.clone(),
            }
        }
    }

    impl Probe {
        pub(super) fn set_base(&mut self, state: &LiveState, followed: usize) {
            self.base = Some((Box::new(state.clone()), followed));
        }

        pub(super) fn count_read(&self) {
            self.reads.fetch_add(1, Ordering::Relaxed);
        }

        pub(super) fn allow_write(&mut self) -> Result<(), FactLogError> {
            match &mut self.writes_left {
                Some(0) => Err(FactLogError::SequenceOverflow),
                Some(left) => {
                    *left -= 1;
                    Ok(())
                }
                None => Ok(()),
            }
        }
    }

    impl LiveLog {
        pub(crate) fn reread_facts(&self) -> usize {
            self.probe.reads.load(Ordering::Relaxed)
        }

        /// Lets a test damage the log.
        pub(crate) fn fact_log_mut(&mut self) -> &mut FactLog {
            &mut self.facts
        }

        pub(crate) fn fail_writes_after(&mut self, writes: Option<usize>) {
            self.probe.writes_left = writes;
        }

        /// Replaces the state and the rules by those a replay of the log gives.
        pub(crate) fn rebuild_live_state(&mut self) {
            self.state = self.replayed();
            self.rules = Rulebook::from_facts(self.facts.iter());
            self.booked = self.len();
        }

        fn replayed(&self) -> LiveState {
            let (mut state, from) = match &self.probe.base {
                Some((base, followed)) => (LiveState::clone(base), *followed),
                None => {
                    let mut state = LiveState::default();
                    state.set_seed(self.seed());
                    (state, 0)
                }
            };
            for fact in self.facts.iter().skip(from) {
                state.follow(fact);
            }
            state
        }

        /// The first part of the live state that differs from a replay of the log, or from
        /// what it indexes.
        pub(crate) fn check_live_state(&self) -> Result<(), &'static str> {
            let replayed = self.replayed();
            let live = &self.state;
            // The rules lag behind until a rule reads them: brought up to date on a copy.
            let mut rules = self.rules.clone();
            for fact in &self.facts.facts()[self.booked..] {
                rules.record(fact);
            }
            let checks = [
                ("followed", self.followed == self.len()),
                ("catalog", live.catalog == replayed.catalog),
                ("entities", live.entities == replayed.entities),
                ("market", live.market == replayed.market),
                ("population", live.population == replayed.population),
                ("space", live.space == replayed.space),
                ("containers", live.cargo == replayed.cargo),
                ("accounts", live.credit == replayed.credit),
                ("flights", live.flight == replayed.flight),
                ("services", live.supply == replayed.supply),
                ("distress", live.distress == replayed.distress),
                ("rescue", live.rescue == replayed.rescue),
                ("intents", live.intents == replayed.intents),
                ("logbooks", live.logbooks == replayed.logbooks),
                ("rules", rules == Rulebook::from_facts(self.facts.iter())),
                ("market indexes", live.market.indexes_hold()),
                ("population indexes", live.population.indexes_hold()),
                (
                    "settled stations",
                    live.population.settled_stations_pass(&live.unsettled),
                ),
            ];
            match checks.iter().find(|(_, holds)| !holds) {
                Some((part, _)) => Err(part),
                None => Ok(()),
            }
        }
    }
}
