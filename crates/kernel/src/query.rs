//! Queries: pure reads of what the facts give; they write no fact and return views, never raw facts
//! (`specs/noyau/squelette-protocole.md`; A15). They take `&Kernel`, so they cannot write.

use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use serde::Serialize;

use crate::cargo::{Cargo, CargoError};
use crate::catalog::Catalog;
use crate::creation::{Entities, EntityKind};
use crate::delivery::{ContractSchedule, ContractStatus, DeliveryContract, DeliveryContracts};
use crate::fact::{ClaimValue, EntityId, EntryContent, Fact, FactPayload, MessageParams};
use crate::live::FactKey;
use crate::market::Market;
use crate::population::Population;
use crate::presence::Presence;

/// Why a query returned no view. An identifier (`domain.cause`), never a text (A12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueryRefusal {
    /// The reader does not hold the rights of the logbook, or the logbook does not exist
    /// (the same refusal for both: no existence oracle).
    ReaderNotRightsHolder,
    /// The reader holds the rights but is not where the original is.
    OriginalUnreachable,
    /// The character does not exist.
    UnknownCharacter,
    /// The requested place does not exist.
    UnknownPlace,
    /// The place has no name (neither its own nor a vessel's): the data loader forbids it, so
    /// this only answers a log written by other means.
    PlaceUnnamed,
    /// An entity cited by an entry has no name: the data loader forbids it, so this only
    /// answers a log written by other means.
    EntityUnnamed,
    /// The place of the character is not the place of a vessel: the character is not aboard.
    NotAboard,
    /// A datum of the vessel is missing: model, sort or category absent from the catalogue, or
    /// a required property incomplete. The data loader forbids it, so this only answers a log
    /// written by other means.
    VesselIncomplete,
    /// The character holds no account: there is no balance to read. The reader is always the
    /// character itself, so the refusal reveals nothing about anyone else.
    NoAccount,
    /// The character is not authorized to inspect the private cabin's personal storage.
    PersonalStorageUnavailable,
}

impl QueryRefusal {
    pub fn reason(&self) -> &'static str {
        match self {
            QueryRefusal::ReaderNotRightsHolder => "logbook.reader_not_rights_holder",
            QueryRefusal::OriginalUnreachable => "logbook.original_unreachable",
            QueryRefusal::UnknownCharacter => "character.unknown",
            QueryRefusal::UnknownPlace => "place.unknown",
            QueryRefusal::PlaceUnnamed => "place.unnamed",
            QueryRefusal::EntityUnnamed => "entity.unnamed",
            QueryRefusal::NotAboard => "vessel.not_aboard",
            QueryRefusal::VesselIncomplete => "vessel.incomplete",
            QueryRefusal::NoAccount => "balance.no_account",
            QueryRefusal::PersonalStorageUnavailable => "personal_storage.not_authorized",
        }
    }
}

/// An entity as the reader sees it: its identifier and its proper noun (world data, not
/// translated: A12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedEntity {
    pub id: EntityId,
    pub name: String,
}

/// A vessel occupying one numbered dock of a place; used for the visible port projection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DockedVesselView {
    pub vessel: EntityId,
    pub dock: u32,
    pub name: String,
    pub registration: String,
    pub vessel_class: String,
    /// Length and width of its class hull, in metres.
    pub hull: [u64; 2],
}

/// A vessel on sale at a shipyard counter.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct VesselOfferView {
    pub offer: u64,
    pub shop: String,
    pub vessel_class: String,
    /// Length and width of its class hull, in metres.
    pub hull: [u64; 2],
    pub price_credits: u64,
}

/// An onboard system a shipyard can fit aboard the vessel of the reader.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EquipmentOfferView {
    pub offer: u64,
    pub shop: String,
    pub designation: String,
    /// Parts fitted, one for each slot.
    pub parts: u64,
    /// For all the parts, the former ones deducted.
    pub price_credits: u64,
    pub fitting_ticks: u32,
    pub changes: Vec<PropertyChange>,
}

/// A property of a vessel that new parts change.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PropertyChange {
    pub designation: String,
    pub unit: String,
    pub before: i64,
    pub after: i64,
}

/// A faction represented at this port, whether or not it currently has a contract.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TradeFactionView {
    pub issuer: EntityId,
    pub name: String,
    pub kind: String,
    pub contracts: Vec<EntityId>,
}

/// Author of an entry as the reader sees it: a named character, or "a robot" without identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuthorView {
    Character(NamedEntity),
    Robot,
}

/// A parameter of a claim in a view: an entity with its name, or a text left as text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParamView {
    Entity(NamedEntity),
    Text(String),
}

/// A claim as the reader sees it: its type and its parameters by name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimView {
    pub claim_type: String,
    pub params: BTreeMap<String, ParamView>,
}

/// Answer to "where am I": the place identifier and its proper noun, nothing else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PositionView {
    pub place: EntityId,
    /// Proper noun of the place (world data, not translated); every place has one.
    pub name: String,
}

/// Read-only macroscopic state visible at the character's current place.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MacroscopicProjection {
    pub tick: u64,
    pub place: EntityId,
    pub market: Vec<MacroscopicMarketLine>,
    pub population: Vec<MacroscopicCohort>,
    pub residents: i64,
    pub authority: Option<String>,
    pub delivery: Vec<MacroscopicDelivery>,
    pub situations: Vec<ActionableSituation>,
}

/// A deterministic, local opportunity derived from a real available contract.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ActionableSituation {
    pub situation: EntityId,
    pub place: EntityId,
    pub parties: Vec<EntityId>,
    pub objective: SituationObjective,
    pub actions: Vec<SituationAction>,
    pub constraints: Vec<SituationConstraint>,
    pub consequences: Vec<SituationConsequence>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum SituationObjective {
    DeliverCargo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum SituationAction {
    AcceptDeliveryContract,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum SituationConstraint {
    VesselAndContainerRequired,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum SituationConsequence {
    ContractAccepted,
    DeliveryFlowPossible,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MacroscopicMarketLine {
    pub good: i64,
    pub stock: i64,
    pub price: i64,
    pub production: i64,
    pub reference_demand: i64,
    pub applied_produced: i64,
    pub applied_consumed: i64,
    pub period_ms: i64,
    pub next_deadline_ms: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MacroscopicCohort {
    pub cohort: EntityId,
    pub category: i64,
    pub headcount: i64,
    pub children: i64,
    pub privation: Option<i64>,
    pub unrest: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MacroscopicDelivery {
    pub contract: EntityId,
    pub destination: EntityId,
    pub good: i64,
    pub quantity: i64,
    pub payment: i64,
    pub status: ContractStatus,
    pub vessel: Option<EntityId>,
    pub schedule: Option<ContractSchedule>,
}

impl MacroscopicDelivery {
    fn from(contract: &DeliveryContract, schedule: Option<ContractSchedule>) -> Self {
        Self {
            contract: contract.contract,
            destination: contract.destination,
            good: contract.good,
            quantity: contract.quantity,
            payment: contract.payment,
            status: contract.status,
            vessel: contract.vessel,
            schedule,
        }
    }
}

/// Builds the projection from existing component state only. The character's
/// current place is the perception boundary; no other place is queried.
pub(crate) fn macroscopic_projection(
    entities: &Entities,
    market: &Market,
    population_state: &Population,
    delivery: &DeliveryContracts,
    character: EntityId,
    tick: u64,
) -> Result<MacroscopicProjection, QueryRefusal> {
    if entities.known().get(&character) != Some(&EntityKind::Character) {
        return Err(QueryRefusal::UnknownCharacter);
    }
    let place = entities
        .location_of(character)
        .ok_or(QueryRefusal::UnknownCharacter)?;
    macroscopic_projection_at_place(entities, market, population_state, delivery, place, tick)
}

/// Builds the privileged read-only projection for a named place.
pub(crate) fn macroscopic_projection_at_place(
    entities: &Entities,
    market: &Market,
    population_state: &Population,
    delivery: &DeliveryContracts,
    place: EntityId,
    tick: u64,
) -> Result<MacroscopicProjection, QueryRefusal> {
    if entities.known().get(&place) != Some(&EntityKind::Place) {
        return Err(QueryRefusal::UnknownPlace);
    }
    let station = i64::try_from(place.0).map_err(|_| QueryRefusal::UnknownCharacter)?;

    let market = market
        .lines_of(station)
        .map(|(good, line)| MacroscopicMarketLine {
            good,
            stock: line.stock,
            price: line.price,
            production: line.production,
            reference_demand: line.reference_demand,
            applied_produced: line.last_produced,
            applied_consumed: line.last_consumed,
            period_ms: line.period_ms,
            next_deadline_ms: line.next_deadline_ms,
        })
        .collect();

    let population = population_state
        .cohorts()
        .filter(|(_, cohort)| cohort.station == place)
        .map(|(cohort_id, cohort)| MacroscopicCohort {
            cohort: cohort_id,
            category: cohort.category,
            headcount: cohort.headcount,
            children: cohort.children,
            privation: population_state.privation(cohort_id),
            unrest: population_state.unrest(cohort_id),
        })
        .collect::<Vec<_>>();
    let residents = population
        .iter()
        .map(|cohort| cohort.headcount.saturating_add(cohort.children))
        .sum();
    let authority = population_state.authority(place).map(ToString::to_string);
    let local_contracts = delivery.local_contracts(place).collect::<Vec<_>>();
    let delivery = local_contracts
        .iter()
        .map(|contract| {
            MacroscopicDelivery::from(contract, delivery.schedule_of(contract.contract))
        })
        .collect();
    let situations = local_contracts
        .iter()
        .filter(|contract| contract.status == ContractStatus::Available)
        .map(|contract| ActionableSituation {
            situation: contract.contract,
            place: contract.offer_station,
            parties: vec![contract.offer_station, contract.destination],
            objective: SituationObjective::DeliverCargo,
            actions: vec![SituationAction::AcceptDeliveryContract],
            constraints: vec![SituationConstraint::VesselAndContainerRequired],
            consequences: vec![
                SituationConsequence::ContractAccepted,
                SituationConsequence::DeliveryFlowPossible,
            ],
        })
        .collect();

    Ok(MacroscopicProjection {
        tick,
        place,
        market,
        population,
        residents,
        authority,
        delivery,
        situations,
    })
}

/// Content of an entry as the reader sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContentView {
    Claim(ClaimView),
    Message {
        message_id: String,
        params: MessageParams,
    },
}

/// One entry: its rank in the logbook (from 0), not a fact identifier; no cause, no producer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryView {
    pub index: u64,
    pub category: String,
    pub tick: u64,
    pub author: AuthorView,
    pub content: ContentView,
}

/// The entries of a logbook, in recording order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogbookView {
    pub entries: Vec<EntryView>,
}

/// Reads a logbook: rights first, then place. Without `logbook`, the one `reader` holds.
/// Without rights holder status, the refusal is the same whether the logbook exists or not.
pub(crate) fn read_logbook<'a>(
    entities: &Entities,
    entries: impl Fn(EntityId) -> &'a [FactKey],
    fact: impl Fn(FactKey) -> &'a Fact,
    reader: EntityId,
    logbook: Option<EntityId>,
) -> Result<LogbookView, QueryRefusal> {
    let Some(logbook) = logbook.or_else(|| entities.logbook_held_by(reader)) else {
        return Err(QueryRefusal::ReaderNotRightsHolder);
    };
    if entities.rights_holder_of(logbook) != Some(reader) {
        return Err(QueryRefusal::ReaderNotRightsHolder);
    }
    let here = entities.location_of(reader);
    if here.is_none() || here != entities.original_place(logbook) {
        return Err(QueryRefusal::OriginalUnreachable);
    }
    let named = |id: EntityId| {
        entities
            .name_of(id)
            .map(|name| NamedEntity {
                id,
                name: name.to_string(),
            })
            .ok_or(QueryRefusal::EntityUnnamed)
    };
    let mut views = Vec::new();
    for (index, position) in entries(logbook).iter().enumerate() {
        let fact = fact(*position);
        let FactPayload::LogbookEntryRecorded {
            category,
            author,
            content,
            ..
        } = fact.payload()
        else {
            continue;
        };
        let (author, content) = match content {
            EntryContent::Character { claim } => {
                let mut params = BTreeMap::new();
                for (key, value) in &claim.params {
                    let view = match value {
                        ClaimValue::Entity(id) => ParamView::Entity(named(*id)?),
                        ClaimValue::Text(t) => ParamView::Text(t.clone()),
                    };
                    params.insert(key.clone(), view);
                }
                (
                    AuthorView::Character(named(*author)?),
                    ContentView::Claim(ClaimView {
                        claim_type: claim.claim_type.clone(),
                        params,
                    }),
                )
            }
            EntryContent::Robot { message_id, params } => (
                AuthorView::Robot,
                ContentView::Message {
                    message_id: message_id.clone(),
                    params: params.clone(),
                },
            ),
        };
        views.push(EntryView {
            index: index as u64,
            category: category.clone(),
            tick: fact.tick(),
            author,
            content,
        });
    }
    Ok(LogbookView { entries: views })
}

/// Place of a character, from its creation fact (no movement fact exists yet).
pub(crate) fn where_am_i(
    entities: &Entities,
    character: EntityId,
) -> Result<PositionView, QueryRefusal> {
    if entities.known().get(&character) != Some(&EntityKind::Character) {
        return Err(QueryRefusal::UnknownCharacter);
    }
    let place = entities
        .location_of(character)
        .ok_or(QueryRefusal::UnknownCharacter)?;
    let name = entities
        .place_name(place)
        .ok_or(QueryRefusal::PlaceUnnamed)?
        .to_string();
    Ok(PositionView { place, name })
}

/// A property as the sheet of the vessel shows it: its identifier, its label key, its unit,
/// the value its class declares when it declares one, and the value of the vessel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VesselPropertyView {
    pub property: String,
    pub designation: String,
    pub unit: String,
    pub class_value: Option<i64>,
    pub value: i64,
}

/// An onboard system aboard the vessel, counted by model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VesselSystemView {
    pub onboard_system: String,
    pub designation: String,
    pub count: u32,
}

/// The onboard systems of one category, in the order of the categories of the class.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VesselCategoryView {
    pub category: String,
    pub systems: Vec<VesselSystemView>,
}

/// A module aboard the vessel, counted by model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VesselModuleView {
    pub module: String,
    pub designation: String,
    pub count: u32,
}

/// A screen the vessel gives access to, and where it is consulted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VesselScreenView {
    pub screen: String,
    pub designation: String,
    /// `"bridge"`, or the identifier of the module whose place holds the screen.
    pub place: String,
}

/// A piece of the deck plan as the view gives it: a module bay carries the module filling it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VesselPieceView {
    pub piece: String,
    pub kind: String,
    pub module: Option<String>,
    pub category: Option<String>,
}

/// The pieces of the vessel's class that depend on the state of the world, its module bays
/// filled (IJ4, IJ5). No geometry: the client owns the shape of the deck
/// (`specs/noyau/graphe-de-pont.md`, PG-I1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VesselPlanView {
    pub pieces: Vec<VesselPieceView>,
}

/// The sheet of a vessel: its class, its declared and computed properties, its onboard
/// systems by category, its modules, its screens and its deck plan. No hold content
/// (MB1, VV3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VesselView {
    pub vessel: EntityId,
    /// Proper noun of the vessel (world data, not translated).
    pub name: String,
    pub vessel_class: String,
    pub class_designation: String,
    pub module_places: u32,
    pub properties: Vec<VesselPropertyView>,
    pub categories: Vec<VesselCategoryView>,
    pub modules: Vec<VesselModuleView>,
    pub screens: Vec<VesselScreenView>,
    pub plan: VesselPlanView,
    pub crew: Vec<CrewMemberView>,
    /// The installed containers and the lines of the market at the vessel's berth.
    pub containers: Vec<VesselCargoView>,
    /// The containers the character carries on the drop zone of the berth station
    /// (specs/noyau/conteneurs.md, R17): no slot, never locked.
    pub drop_zone: Vec<VesselCargoView>,
    pub market: Vec<VesselMarketLineView>,
    /// State of the cargo ramp (0 closed, 1 opening, 2 open, 3 closing).
    pub ramp: i64,
    /// The handling tasks running on the vessel (specs/noyau/manutention-et-chargement.md, R13).
    pub handling: Vec<VesselTaskView>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VesselTaskView {
    pub task: i64,
    pub actor: EntityId,
    pub container: EntityId,
    /// 0: loading, 1: unloading.
    pub direction: i64,
    pub slot: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VesselCargoView {
    pub id: EntityId,
    pub quantity: i64,
    pub capacity: i64,
    pub good: Option<i64>,
    pub recipient: Option<String>,
    /// The label of a container carried for an accepted contract (`specs/noyau/mfd-cargo.md`, R2).
    pub contract: Option<u64>,
    pub sender: Option<String>,
    pub destination: Option<String>,
    pub due_tick: Option<u64>,
    /// The numbered floor slot the container stands on (0 when it is on no slot).
    pub slot: i64,
    pub locked: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VesselMarketLineView {
    pub good: i64,
    pub stock: i64,
    pub price: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrewMemberView {
    pub id: EntityId,
    pub name: String,
    pub role: Option<String>,
}

/// The sheet of the vessel whose place is the place of the character. Nothing is written: the
/// values are computed at each read (specs/noyau/classes-et-prereglages.md, section 3.7).
pub(crate) fn vessel_view(
    entities: &Entities,
    catalog: &Catalog,
    cargo: &Cargo,
    market: &Market,
    delivery: &DeliveryContracts,
    presence: &Presence,
    character: EntityId,
) -> Result<VesselView, QueryRefusal> {
    if entities.known().get(&character) != Some(&EntityKind::Character) {
        return Err(QueryRefusal::UnknownCharacter);
    }
    let place = entities
        .location_of(character)
        .ok_or(QueryRefusal::UnknownCharacter)?;
    let vessel = entities.vessel_at(place).ok_or(QueryRefusal::NotAboard)?;
    let name = entities
        .name_of(vessel)
        .ok_or(QueryRefusal::VesselIncomplete)?
        .to_string();
    let vessel_class = cargo
        .class_of(vessel)
        .ok_or(QueryRefusal::VesselIncomplete)?;
    let class = catalog
        .vessel_class(vessel_class)
        .ok_or(QueryRefusal::VesselIncomplete)?;

    let mut properties = Vec::new();
    for (property, designation, unit) in cargo.properties() {
        let value = match cargo.vessel_property(vessel, property) {
            Ok(value) => value,
            // Neither the class nor any part declares the property: it is omitted.
            Err(CargoError::PropertyAbsent) => continue,
            Err(_) => return Err(QueryRefusal::VesselIncomplete),
        };
        properties.push(VesselPropertyView {
            property: property.to_string(),
            designation: designation.to_string(),
            unit: unit.to_string(),
            class_value: cargo.class_value(vessel_class, property),
            value,
        });
    }

    let mut by_category: BTreeMap<&str, Vec<VesselSystemView>> = BTreeMap::new();
    // Screens by (place order, place, screen name): the bridge first (IB1), then the modules
    // by identifier (IB4); within a place, by screen name.
    let mut screens: BTreeMap<(u8, String, String), String> = BTreeMap::new();
    for (model, count) in cargo.component_counts(vessel) {
        let system = catalog
            .onboard_system(model)
            .ok_or(QueryRefusal::VesselIncomplete)?;
        let category = class
            .category_of(&system.sort)
            .ok_or(QueryRefusal::VesselIncomplete)?;
        if let Some(screen) = &system.screen {
            screens.insert(
                (0, "bridge".to_string(), screen.name.clone()),
                screen.designation.clone(),
            );
        }
        by_category
            .entry(category)
            .or_default()
            .push(VesselSystemView {
                onboard_system: model.to_string(),
                designation: system.designation.clone(),
                count,
            });
    }
    let categories: Vec<VesselCategoryView> = class
        .categories
        .iter()
        .filter_map(|category| {
            by_category
                .remove(category.as_str())
                .map(|systems| VesselCategoryView {
                    category: category.clone(),
                    systems,
                })
        })
        .collect();

    let mut modules = Vec::new();
    // One unit per module place, by module identifier: the bays fill in that order (IJ5).
    let mut filling: Vec<String> = Vec::new();
    for (model, count) in cargo.module_counts(vessel) {
        let module = catalog
            .module(model)
            .ok_or(QueryRefusal::VesselIncomplete)?;
        if let Some(screen) = &module.screen {
            screens.insert(
                (1, model.to_string(), screen.name.clone()),
                screen.designation.clone(),
            );
        }
        for _ in 0..count {
            filling.push(model.to_string());
        }
        modules.push(VesselModuleView {
            module: model.to_string(),
            designation: module.designation.clone(),
            count,
        });
    }

    let screens = screens
        .into_iter()
        .map(|((_, place, screen), designation)| VesselScreenView {
            screen,
            designation,
            place,
        })
        .collect();

    // The plan of the class: a system room stays when its category has a system aboard; a bay
    // takes the next module, by place identifier;
    let present: BTreeSet<&str> = categories.iter().map(|c| c.category.as_str()).collect();
    let mut kept: Vec<&crate::fact::DeckPiece> = class
        .plan
        .pieces
        .iter()
        .filter(|piece| {
            piece.kind != "system_room"
                || piece
                    .category
                    .as_deref()
                    .is_some_and(|category| present.contains(category))
        })
        .collect();
    kept.sort_by(|a, b| a.piece.cmp(&b.piece));
    let mut filling = filling.into_iter();
    let mut pieces = Vec::new();
    for piece in kept {
        let module = if piece.kind == "module_bay" {
            filling.next()
        } else {
            None
        };
        pieces.push(VesselPieceView {
            piece: piece.piece.clone(),
            kind: piece.kind.clone(),
            module,
            category: piece.category.clone(),
        });
    }
    let plan = VesselPlanView { pieces };

    let crew = entities
        .crew_of(vessel)
        .filter(|(id, _)| entities.location_of(**id) == Some(place))
        .filter_map(|(id, role)| {
            Some(CrewMemberView {
                id: *id,
                name: entities.name_of(*id)?.to_string(),
                role: role.clone(),
            })
        })
        .collect();
    let containers = cargo
        .containers_of(vessel)
        .into_iter()
        .filter_map(|id| {
            let container = cargo.container(id)?;
            let content = container.content();
            Some(VesselCargoView {
                id,
                quantity: content.map_or(0, |content| content.quantity),
                capacity: cargo.capacity_of(id)?,
                good: content.map(|content| content.good),
                recipient: content
                    .and_then(|content| entities.name_of(content.owner).map(str::to_owned)),
                contract: delivery.label_of(id).map(|label| label.contract.0),
                sender: delivery
                    .label_of(id)
                    .and_then(|label| entities.name_of(label.sender).map(str::to_owned)),
                destination: delivery
                    .label_of(id)
                    .and_then(|label| entities.name_of(label.destination).map(str::to_owned)),
                due_tick: delivery.label_of(id).and_then(|label| label.due_at),
                slot: cargo.slot_of(id).unwrap_or(0),
                locked: cargo.is_locked(id),
            })
        })
        .collect();
    // The whole crew loads what waits for the vessel: the goods of the contracts of its captain,
    // and those the character answers for itself.
    let mut carriers = vec![character];
    carriers.extend(
        presence
            .commander_of(vessel)
            .filter(|captain| *captain != character),
    );
    let drop_zone = entities
        .moored_at(vessel)
        .into_iter()
        .flat_map(|station| {
            carriers
                .iter()
                .flat_map(move |carrier| cargo.staged_for(*carrier, station))
        })
        .filter_map(|id| {
            let container = cargo.container(id)?;
            let content = container.content();
            Some(VesselCargoView {
                id,
                quantity: content.map_or(0, |content| content.quantity),
                capacity: cargo.format()?.capacity,
                good: content.map(|content| content.good),
                recipient: content
                    .and_then(|content| entities.name_of(content.owner).map(str::to_owned)),
                contract: delivery.label_of(id).map(|label| label.contract.0),
                sender: delivery
                    .label_of(id)
                    .and_then(|label| entities.name_of(label.sender).map(str::to_owned)),
                destination: delivery
                    .label_of(id)
                    .and_then(|label| entities.name_of(label.destination).map(str::to_owned)),
                due_tick: delivery.label_of(id).and_then(|label| label.due_at),
                slot: 0,
                locked: false,
            })
        })
        .collect();
    let market = entities
        .moored_at(vessel)
        .and_then(|place| i64::try_from(place.0).ok())
        .into_iter()
        .flat_map(|place| {
            market
                .lines_of(place)
                .map(|(good, line)| VesselMarketLineView {
                    good,
                    stock: line.stock,
                    price: line.price,
                })
        })
        .collect();
    Ok(VesselView {
        vessel,
        name,
        vessel_class: vessel_class.to_string(),
        class_designation: class.designation.clone(),
        module_places: class.module_places,
        properties,
        categories,
        modules,
        screens,
        plan,
        crew,
        containers,
        drop_zone,
        market,
        ramp: cargo.ramp_state(vessel),
        handling: cargo
            .tasks_of(vessel)
            .map(|(task, value)| VesselTaskView {
                task,
                actor: value.actor,
                container: value.container,
                direction: value.direction,
                slot: value.slot,
            })
            .collect(),
    })
}
