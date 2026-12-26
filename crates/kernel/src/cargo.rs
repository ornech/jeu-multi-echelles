//! Properties of vessel classes, onboard systems and modules, and cargo containers
//! (specs/noyau/cargaison.md). A vessel is worth what its class, its onboard systems and its
//! modules declare, computed at each read and never stored; goods move between the stock of a
//! market line and numbered containers, which a hold module carries. No value of the world.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

mod handling;
pub use handling::Task as HandlingTask;
pub(crate) use handling::{
    CLOSED as RAMP_CLOSED, CONTAINER_DAMAGED, DEPARTURE_REQUESTED, RAMP_MOVED, VESSEL_FIELD,
};

use crate::catalog::Catalog;
use crate::creation::Entities;
use crate::credit::CONTAINER_PURCHASED;

use crate::delivery::CONTRACT_COMPLETED;
use crate::fact::{EntityId, FactPayload, PropertyValue};
use crate::market::{Market, MarketLine, as_pairs};
use crate::population::Population;
use crate::rule::{DeclaredFact, TypeRef};

pub(crate) const CONTAINER_DECLARED: &str = "cargo.container.declared";
pub(crate) const CONTAINER_LOADED: &str = "cargo.container.loaded";
pub(crate) const CONTAINER_UNLOADED: &str = "cargo.container.unloaded";
pub(crate) const CONTAINER_PACKED: &str = "cargo.container.packed";
pub(crate) const PREPARATION_STARTED: &str = "cargo.container.preparation.started";
pub(crate) const CONTAINER_STAGED: &str = "cargo.container.staged";
pub(crate) const CONTAINER_STORED: &str = "cargo.container.stored";
pub(crate) const CONTAINERS_AVAILABLE: &str = "logistics.containers.available";
const VERSION: u32 = 1;

/// The two properties that bound a hold, as the catalogue names them
/// (`cargo.convention.defined`): the component names none (CG-I8). Without them no component
/// is a hold.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct CargoConvention {
    slots: String,
    capacity: String,
}

/// How the property of a whole is deduced from those of its parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Aggregation {
    Sum,
    Minimum,
    Maximum,
}

/// Why a definition, a query or a cargo fact was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CargoError {
    PropertyExists,
    UnknownProperty,
    /// The catalogue already defines the convention of the cargo.
    ConventionExists,
    /// The standard container format is already defined.
    FormatExists,
    /// The standard container format has a capacity or a preparation that is not positive.
    BadFormat,
    /// The handling convention is already defined.
    HandlingExists,
    /// The handling convention has a duration not positive or a thousandth out of range.
    BadHandling,
    UnknownModel,
    ValueExists,
    BadValue,
    UnknownVessel,
    PropertyAbsent,
    PropertyIncomplete,
    ContainerExists,
    UnknownHold,
    NotAHold,
    HoldFull,
    UnknownContainer,
    NotDocked,
    UnknownLine,
    ContainerNotEmpty,
    BadQuantity,
    UnitMismatch,
    StockInsufficient,
    ContentMismatch,
    NotOwner,
    Overflow,
    /// A container is not in the storage of its station.
    NotInStorage,
    /// A container is not on the drop zone of its station.
    NotOnDropZone,
    /// A line goes beyond the capacity of the container.
    ContainerFull,
    /// A line has another owner, destination or carrier than the container.
    MixedDestination,
    /// The character has no container in the storage of the station.
    NothingStored,
    /// The type definition of the fact lacks a field the component needs.
    MissingField,
    /// The character is not in the place of the ramp.
    RampNotReachable,
    /// The ramp is moving.
    RampMoving,
    HandlingSlotInvalid,
    HandlingEquipmentBusy,
    HandlingContainerBusy,
    HandlingSlotBusy,
    HandlingNoExoskeleton,
    HandlingTaskUnknown,
    ContainerNotLocked,
}

impl CargoError {
    /// Refusal code of sections 3.3 and 3.5.
    pub fn code(self) -> &'static str {
        match self {
            Self::PropertyExists => "property_exists",
            Self::ConventionExists => "cargo_convention_exists",
            Self::FormatExists => "cargo_format_exists",
            Self::BadFormat => "cargo_bad_format",
            Self::HandlingExists => "handling_exists",
            Self::BadHandling => "handling_bad_convention",
            Self::UnknownProperty => "property_unknown",
            Self::UnknownModel => "property_unknown_model",
            Self::ValueExists => "property_value_exists",
            Self::BadValue => "property_bad_value",
            Self::UnknownVessel => "property_unknown_vessel",
            Self::PropertyAbsent => "vessel_property_absent",
            Self::PropertyIncomplete => "vessel_property_incomplete",
            Self::ContainerExists => "cargo_container_exists",
            Self::UnknownHold => "cargo_unknown_hold",
            Self::NotAHold => "cargo_not_a_hold",
            Self::HoldFull => "cargo_hold_full",
            Self::UnknownContainer => "cargo_unknown_container",
            Self::NotDocked => "cargo_not_docked",
            Self::UnknownLine => "market_unknown_line",
            Self::ContainerNotEmpty => "cargo_container_not_empty",
            Self::BadQuantity => "cargo_bad_quantity",
            Self::UnitMismatch => "cargo_unit_mismatch",
            Self::StockInsufficient => "cargo_stock_insufficient",
            Self::ContentMismatch => "cargo_content_mismatch",
            Self::NotOwner => "cargo_not_owner",
            Self::Overflow => "depassement",
            Self::NotInStorage => "cargo_not_in_storage",
            Self::NotOnDropZone => "cargo_not_on_drop_zone",
            Self::ContainerFull => "cargo_container_full",
            Self::MixedDestination => "cargo_mixed_destination",
            Self::NothingStored => "cargo_nothing_stored",
            Self::MissingField => "champs_non_conformes",
            Self::RampNotReachable => "ramp_not_reachable",
            Self::RampMoving => "ramp_moving",
            Self::HandlingSlotInvalid => "handling_slot_invalid",
            Self::HandlingEquipmentBusy => "handling_equipment_busy",
            Self::HandlingContainerBusy => "handling_container_busy",
            Self::HandlingSlotBusy => "handling_slot_busy",
            Self::HandlingNoExoskeleton => "handling_no_exoskeleton",
            Self::HandlingTaskUnknown => "handling_task_unknown",
            Self::ContainerNotLocked => "container_not_locked",
        }
    }
}

/// What a container holds: one good, in the indivisible unit of that good, which belongs to a
/// station (specs/noyau/credits-et-achats.md, section 3.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CargoContent {
    pub good: i64,
    pub quantity: i64,
    /// The only station that may receive it.
    pub owner: EntityId,
}

/// Where a container is: in the storage of a station, on its drop zone, or in a hold module.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum ContainerPlace {
    Hold(EntityId),
    Storage(EntityId),
    DropZone(EntityId),
}

/// One line of a container: a good, a quantity, and the contract part it serves, if any.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ContainerLine {
    pub good: i64,
    pub quantity: i64,
    pub part: Option<EntityId>,
}

/// A numbered container, in one place at a time (specs/noyau/conteneurs.md, R1-R2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CargoContainer {
    pub place: ContainerPlace,
    /// The station that owns the goods; `None` while the container is empty.
    pub owner: Option<EntityId>,
    pub lines: Vec<ContainerLine>,
    /// The counter that receives the goods of a contract container.
    pub destination: Option<EntityId>,
    /// The character who carries a contract container.
    pub carrier: Option<EntityId>,
    /// The tick at which the preparation ends, while the container is in preparation.
    pub ready_at: Option<u64>,
}

impl CargoContainer {
    /// The hold module of a container aboard a vessel.
    pub fn hold(&self) -> Option<EntityId> {
        match self.place {
            ContainerPlace::Hold(hold) => Some(hold),
            _ => None,
        }
    }

    /// The single good a hold container carries: `None` when empty.
    pub fn content(&self) -> Option<CargoContent> {
        let (line, owner) = (self.lines.first()?, self.owner?);
        Some(CargoContent {
            good: line.good,
            quantity: self.lines.iter().map(|l| l.quantity).sum(),
            owner,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Property {
    designation: String,
    unit: String,
    aggregation: Aggregation,
    required: bool,
}

/// An installed part of a vessel: an onboard system component, or a module (a space).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Installed {
    vessel: EntityId,
    /// Onboard system or module of the catalogue this part is.
    model: String,
    /// A module (a space) or a component of an onboard system.
    kind: PartKind,
    containers: BTreeSet<EntityId>,
}

/// Which sort of installed part a component or module is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
enum PartKind {
    Component,
    Module,
}

/// What the checks of a cargo fact read outside the component.
pub(crate) struct Around<'a> {
    pub(crate) entities: &'a Entities,
    pub(crate) market: &'a Market,
    pub(crate) population: &'a Population,
}

/// The properties and containers of a region.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Cargo {
    properties: BTreeMap<String, Property>,
    /// Declared values of onboard systems and modules, by model then property.
    values: BTreeMap<String, BTreeMap<String, i64>>,
    /// Declared values of vessel classes, by class then property.
    class_values: BTreeMap<String, BTreeMap<String, i64>>,
    #[serde(serialize_with = "as_pairs")]
    good_units: BTreeMap<i64, String>,
    /// Catalogue key of each good's designation, translated by the client (A12).
    #[serde(serialize_with = "as_pairs")]
    good_designations: BTreeMap<i64, String>,
    /// The installed parts of each vessel: components and modules.
    #[serde(serialize_with = "as_pairs")]
    vessels: BTreeMap<EntityId, BTreeSet<EntityId>>,
    /// Class of each registered vessel.
    #[serde(serialize_with = "as_pairs")]
    vessel_classes: BTreeMap<EntityId, String>,
    #[serde(serialize_with = "as_pairs")]
    parts: BTreeMap<EntityId, Installed>,
    #[serde(serialize_with = "as_pairs")]
    containers: BTreeMap<EntityId, CargoContainer>,
    /// `None` until the convention of the cargo is defined.
    #[serde(skip_serializing_if = "Option::is_none")]
    convention: Option<CargoConvention>,
    /// `None` until the standard container format is defined.
    #[serde(skip_serializing_if = "Option::is_none")]
    format: Option<ContainerFormat>,
    /// `None` until the handling convention is defined.
    #[serde(skip_serializing_if = "Option::is_none")]
    handling: Option<HandlingConvention>,
    /// Ramps, tasks, slots and locks of the vessels.
    stowage: handling::Handling,
}

/// The handling convention: the exoskeleton model, durations and damage at departure.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HandlingConvention {
    pub exoskeleton: String,
    pub ramp_travel: i64,
    pub task_duration: i64,
    pub damage_probability: i64,
    pub damage_fraction: i64,
    /// Ticks a crew member takes to reach the ramp before trying a handling order.
    pub crew_travel: i64,
}

/// The standard container: what it holds, in which unit, and how long it takes to prepare.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ContainerFormat {
    pub capacity: i64,
    pub unit: String,
    /// Ticks between the start of a preparation and the container being ready.
    pub preparation: i64,
}

fn field(fact: &DeclaredFact, name: &str) -> Result<i64, CargoError> {
    fact.fields
        .get(name)
        .copied()
        .ok_or(CargoError::MissingField)
}

/// The entity an integer field names; none for a negative number.
fn entity(value: i64) -> Option<EntityId> {
    u64::try_from(value).ok().map(EntityId)
}

impl Cargo {
    /// The class property of the number of containers aboard, as the convention names it.
    pub fn container_slots_property(&self) -> Option<&str> {
        self.convention.as_ref().map(|c| c.slots.as_str())
    }

    /// The module property of the capacity of a container, as the convention names it.
    pub fn container_capacity_property(&self) -> Option<&str> {
        self.convention.as_ref().map(|c| c.capacity.as_str())
    }

    /// The declared value of the container capacity of a model.
    fn capacity(&self, model: &str) -> Option<i64> {
        self.value(model, self.container_capacity_property()?)
    }

    /// Whether a cargo convention not yet recorded is accepted: its two properties are
    /// defined.
    pub(crate) fn check_convention(&self, payload: &FactPayload) -> Result<(), CargoError> {
        let FactPayload::CargoConventionDefined {
            slots_property,
            capacity_property,
            ..
        } = payload
        else {
            return Ok(());
        };
        if self.convention.is_some() {
            return Err(CargoError::ConventionExists);
        }
        if [slots_property, capacity_property]
            .iter()
            .any(|property| !self.properties.contains_key(*property))
        {
            return Err(CargoError::UnknownProperty);
        }
        Ok(())
    }

    /// The standard container format, once defined.
    pub fn format(&self) -> Option<&ContainerFormat> {
        self.format.as_ref()
    }

    /// The handling convention, once defined.
    pub fn handling(&self) -> Option<&HandlingConvention> {
        self.handling.as_ref()
    }

    /// Whether a handling convention not yet recorded is accepted: a single one, with positive
    /// durations and probabilities in thousandths.
    pub(crate) fn check_handling(&self, payload: &FactPayload) -> Result<(), CargoError> {
        let FactPayload::HandlingConventionDefined {
            ramp_travel,
            task_duration,
            damage_probability,
            damage_fraction,
            crew_travel,
            ..
        } = payload
        else {
            return Ok(());
        };
        if self.handling.is_some() {
            return Err(CargoError::HandlingExists);
        }
        let thousandths = 0..=1000;
        if *ramp_travel <= 0
            || *task_duration <= 0
            || !thousandths.contains(damage_probability)
            || !thousandths.contains(damage_fraction)
            || crew_travel.is_some_and(|ticks| ticks <= 0)
        {
            return Err(CargoError::BadHandling);
        }
        Ok(())
    }

    /// Whether a container format not yet recorded is accepted: a single one, with a positive
    /// capacity and preparation.
    pub(crate) fn check_format(&self, payload: &FactPayload) -> Result<(), CargoError> {
        let FactPayload::CargoContainerFormatDefined {
            capacity,
            preparation,
            ..
        } = payload
        else {
            return Ok(());
        };
        if self.format.is_some() {
            return Err(CargoError::FormatExists);
        }
        if *capacity <= 0 || *preparation <= 0 {
            return Err(CargoError::BadFormat);
        }
        Ok(())
    }

    /// The fact types of the component, which a world with containers must define.
    pub fn fact_types() -> [TypeRef; 18] {
        [
            CONTAINER_DECLARED,
            CONTAINER_LOADED,
            CONTAINER_UNLOADED,
            CONTAINER_PACKED,
            PREPARATION_STARTED,
            CONTAINER_STAGED,
            CONTAINER_STORED,
            CONTAINERS_AVAILABLE,
            handling::RAMP_MOVED,
            handling::TASK_STARTED,
            handling::TASK_COMPLETED,
            handling::TASK_CANCELLED,
            handling::CONTAINER_PLACED,
            handling::CONTAINER_REMOVED,
            handling::CONTAINER_LOCKED,
            handling::CONTAINER_UNLOCKED,
            handling::CONTAINER_DAMAGED,
            handling::DEPARTURE_REQUESTED,
        ]
        .map(|name| TypeRef {
            name: name.into(),
            version: VERSION,
        })
    }

    /// The declaration of an empty container in a hold module, to submit as a source fact.
    pub fn declaration(container: i64, hold_module: i64) -> FactPayload {
        let fields = [("container", container), ("hold_module", hold_module)];
        FactPayload::Declared(DeclaredFact {
            fact: TypeRef {
                name: CONTAINER_DECLARED.into(),
                version: VERSION,
            },
            fields: fields
                .into_iter()
                .map(|(name, value)| (String::from(name), value))
                .collect(),
        })
    }

    pub(crate) fn is_cargo_type(fact: &TypeRef) -> bool {
        Self::fact_types().iter().any(|t| t.name == fact.name)
    }

    pub(crate) fn is_declaration(fact: &TypeRef) -> bool {
        fact.name == CONTAINER_DECLARED && fact.version == VERSION
    }

    /// The entity a recorded container declaration creates.
    pub(crate) fn declared_container(fact: &DeclaredFact) -> Option<EntityId> {
        Self::is_declaration(&fact.fact)
            .then(|| fact.fields.get("container").copied().and_then(entity))
            .flatten()
    }

    /// A world that defines no property holds nothing to hash: its snapshot does not change
    /// (CG-I7). Containers need a hold, so none exists without properties.
    pub(crate) fn is_unused(&self) -> bool {
        self.properties.is_empty()
    }

    /// Whether a definition not yet recorded is accepted.
    pub(crate) fn check_definition(
        &self,
        payload: &FactPayload,
        catalog: &Catalog,
    ) -> Result<(), CargoError> {
        match payload {
            FactPayload::PropertyDefined { property, .. } => {
                if self.properties.contains_key(property) {
                    return Err(CargoError::PropertyExists);
                }
            }
            FactPayload::VesselSystemDefined { properties, .. }
            | FactPayload::VesselModuleDefined { properties, .. } => {
                self.check_values(properties)?;
            }
            FactPayload::VesselClassPropertyDeclared {
                vessel_class,
                property,
                value,
                ..
            } => {
                if !self.properties.contains_key(property) {
                    return Err(CargoError::UnknownProperty);
                }
                if catalog.vessel_class(vessel_class).is_none() {
                    return Err(CargoError::UnknownModel);
                }
                if self.class_value(vessel_class, property).is_some() {
                    return Err(CargoError::ValueExists);
                }
                if *value < 0 {
                    return Err(CargoError::BadValue);
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// The values a definition of an onboard system or of a module declares: each property
    /// is defined, positive and declared once.
    fn check_values(&self, values: &[PropertyValue]) -> Result<(), CargoError> {
        let mut seen = BTreeSet::new();
        for entry in values {
            if !self.properties.contains_key(&entry.property) {
                return Err(CargoError::UnknownProperty);
            }
            if entry.value <= 0 {
                return Err(CargoError::BadValue);
            }
            if !seen.insert(entry.property.as_str()) {
                return Err(CargoError::ValueExists);
            }
        }
        Ok(())
    }

    /// Whether a cargo fact not yet recorded is accepted.
    pub(crate) fn check(&self, fact: &DeclaredFact, around: &Around) -> Result<(), CargoError> {
        if fact.fact.version != VERSION {
            return Ok(());
        }
        match fact.fact.name.as_str() {
            CONTAINER_DECLARED => self.check_declaration(fact, around),
            CONTAINER_LOADED => self.check_loading(fact, around, "station"),
            CONTAINER_UNLOADED => self.check_unloading(fact, around),
            _ => Ok(()),
        }
    }

    fn check_declaration(&self, fact: &DeclaredFact, around: &Around) -> Result<(), CargoError> {
        let container = entity(field(fact, "container")?).ok_or(CargoError::Overflow)?;
        if around.entities.known().contains_key(&container) || around.population.holds(container) {
            return Err(CargoError::ContainerExists);
        }
        let hold = entity(field(fact, "hold_module")?)
            .and_then(|id| self.parts.get(&id))
            .ok_or(CargoError::UnknownHold)?;
        // A hold is a module whose sheet declares a container capacity.
        if hold.kind != PartKind::Module || self.capacity(&hold.model).is_none() {
            return Err(CargoError::NotAHold);
        }
        // The class of the vessel admits a number of containers aboard, all holds together.
        let slots = self
            .vessel_classes
            .get(&hold.vessel)
            .zip(self.container_slots_property())
            .and_then(|(class, slots)| self.class_value(class, slots))
            .unwrap_or(0);
        let aboard = self
            .vessels
            .get(&hold.vessel)
            .into_iter()
            .flatten()
            .filter_map(|id| self.parts.get(id))
            .map(|part| part.containers.len())
            .sum::<usize>();
        if i64::try_from(aboard).unwrap_or(i64::MAX) >= slots {
            return Err(CargoError::HoldFull);
        }
        Ok(())
    }

    /// The container a movement names and the line it moves goods with: the vessel of the hold
    /// is berthed at the station the field `at` names, which has a line for the good.
    fn movement<'a>(
        &'a self,
        fact: &DeclaredFact,
        around: &Around<'a>,
        at: &str,
    ) -> Result<(&'a CargoContainer, &'a Installed, &'a MarketLine), CargoError> {
        let container = entity(field(fact, "container")?)
            .and_then(|id| self.containers.get(&id))
            .ok_or(CargoError::UnknownContainer)?;
        let hold = self
            .parts
            .get(&container.hold().ok_or(CargoError::UnknownHold)?)
            .ok_or(CargoError::UnknownHold)?;
        let (station, good) = (field(fact, at)?, field(fact, "good")?);
        let berth = around.entities.moored_at(hold.vessel);
        if berth.is_none() || berth != entity(station) {
            return Err(CargoError::NotDocked);
        }
        let line = around
            .market
            .line(station, good)
            .ok_or(CargoError::UnknownLine)?;
        Ok((container, hold, line))
    }

    /// Whether a container can be filled at the station the field `at` names: the station of a
    /// loading, the seller of a purchase.
    pub(crate) fn check_loading(
        &self,
        fact: &DeclaredFact,
        around: &Around,
        at: &str,
    ) -> Result<(), CargoError> {
        let (container, hold, line) = self.movement(fact, around, at)?;
        if !container.lines.is_empty() {
            return Err(CargoError::ContainerNotEmpty);
        }
        let capacity = self
            .capacity(&hold.model)
            .filter(|_| hold.kind == PartKind::Module)
            .ok_or(CargoError::NotAHold)?;
        let quantity = field(fact, "quantity")?;
        if quantity <= 0 || quantity > capacity {
            return Err(CargoError::BadQuantity);
        }
        let capacity_unit = self
            .container_capacity_property()
            .and_then(|property| self.properties.get(property))
            .map(|p| &p.unit);
        if self.good_units.get(&field(fact, "good")?) != capacity_unit {
            return Err(CargoError::UnitMismatch);
        }
        if quantity > line.stock {
            return Err(CargoError::StockInsufficient);
        }
        Ok(())
    }

    fn check_unloading(&self, fact: &DeclaredFact, around: &Around) -> Result<(), CargoError> {
        let (container, _, line) = self.movement(fact, around, "station")?;
        let (good, quantity) = (field(fact, "good")?, field(fact, "quantity")?);
        let content = container
            .content()
            .filter(|content| content.good == good && quantity > 0 && quantity <= content.quantity)
            .ok_or(CargoError::ContentMismatch)?;
        if entity(field(fact, "station")?) != Some(content.owner) {
            return Err(CargoError::NotOwner);
        }
        line.stock
            .checked_add(quantity)
            .map(drop)
            .ok_or(CargoError::Overflow)
    }

    /// Takes into account a recorded fact.
    pub(crate) fn follow(&mut self, payload: &FactPayload) {
        match payload {
            FactPayload::CargoContainerFormatDefined {
                capacity,
                unit,
                preparation,
                ..
            } => {
                self.format = Some(ContainerFormat {
                    capacity: *capacity,
                    unit: unit.clone(),
                    preparation: *preparation,
                });
            }
            FactPayload::HandlingConventionDefined {
                exoskeleton,
                ramp_travel,
                task_duration,
                damage_probability,
                damage_fraction,
                crew_travel,
                ..
            } => {
                self.handling = Some(HandlingConvention {
                    crew_travel: crew_travel.unwrap_or(*task_duration),
                    exoskeleton: exoskeleton.clone(),
                    ramp_travel: *ramp_travel,
                    task_duration: *task_duration,
                    damage_probability: *damage_probability,
                    damage_fraction: *damage_fraction,
                });
            }
            FactPayload::CargoConventionDefined {
                slots_property,
                capacity_property,
                ..
            } => {
                self.convention = Some(CargoConvention {
                    slots: slots_property.clone(),
                    capacity: capacity_property.clone(),
                });
            }
            FactPayload::PropertyDefined {
                property,
                designation,
                unit,
                aggregation,
                required,
                ..
            } => {
                let definition = Property {
                    designation: designation.clone(),
                    unit: unit.clone(),
                    aggregation: *aggregation,
                    required: *required,
                };
                self.properties.insert(property.clone(), definition);
            }
            FactPayload::VesselSystemDefined {
                onboard_system,
                properties,
                ..
            }
            | FactPayload::VesselModuleDefined {
                module: onboard_system,
                properties,
                ..
            } => {
                let values = self.values.entry(onboard_system.clone()).or_default();
                for entry in properties {
                    values.insert(entry.property.clone(), entry.value);
                }
            }
            FactPayload::VesselClassPropertyDeclared {
                vessel_class,
                property,
                value,
                ..
            } => {
                self.class_values
                    .entry(vessel_class.clone())
                    .or_default()
                    .insert(property.clone(), *value);
            }
            FactPayload::MarketGoodDefined {
                good,
                designation,
                unit,
                ..
            } => {
                self.good_units.insert(*good, unit.clone());
                self.good_designations.insert(*good, designation.clone());
            }
            FactPayload::VesselRegistrationCompleted {
                vessel,
                vessel_class,
                systems,
                modules,
                ..
            } => {
                self.vessel_classes.insert(*vessel, vessel_class.clone());
                let installed = self.vessels.entry(*vessel).or_default();
                let mut specs = Vec::new();
                for system in systems {
                    for spec in &system.components {
                        specs.push((
                            spec.component,
                            spec.onboard_system.clone(),
                            PartKind::Component,
                        ));
                    }
                }
                for spec in modules {
                    specs.push((spec.installed_module, spec.module.clone(), PartKind::Module));
                }
                for (id, model, kind) in specs {
                    installed.insert(id);
                    self.parts.insert(
                        id,
                        Installed {
                            vessel: *vessel,
                            model,
                            kind,
                            containers: BTreeSet::new(),
                        },
                    );
                }
            }
            FactPayload::Declared(declared) if declared.fact.version == VERSION => {
                self.follow_cargo(declared);
            }
            _ => {}
        }
    }

    /// Takes into account a recorded cargo fact, which was accepted: it names what it needs.
    fn follow_cargo(&mut self, fact: &DeclaredFact) {
        let name = fact.fact.name.as_str();
        let id = |name| field(fact, name).ok().and_then(entity);
        if name == CONTAINER_DECLARED {
            let (Some(container), Some(hold)) = (id("container"), id("hold_module")) else {
                return;
            };
            let Some(part) = self.parts.get_mut(&hold) else {
                return;
            };
            part.containers.insert(container);
            let empty = CargoContainer {
                place: ContainerPlace::Hold(hold),
                owner: None,
                lines: Vec::new(),
                destination: None,
                carrier: None,
                ready_at: None,
            };
            self.containers.insert(container, empty);
        } else if name == CONTAINER_PACKED {
            let (Some(container), Some(station)) = (id("container"), id("station")) else {
                return;
            };
            let (Ok(good), Ok(quantity)) = (field(fact, "good"), field(fact, "quantity")) else {
                return;
            };
            let entry = self.containers.entry(container).or_insert(CargoContainer {
                place: ContainerPlace::Storage(station),
                owner: None,
                lines: Vec::new(),
                destination: None,
                carrier: None,
                ready_at: None,
            });
            entry.owner = id("owner");
            entry.destination = id("destination");
            entry.carrier = id("carrier");
            entry.lines.push(ContainerLine {
                good,
                quantity,
                part: id("part"),
            });
        } else if matches!(
            name,
            PREPARATION_STARTED | CONTAINER_STAGED | CONTAINER_STORED
        ) {
            let Some(container) = id("container").and_then(|id| self.containers.get_mut(&id))
            else {
                return;
            };
            let Some(station) = id("station") else {
                return;
            };
            match name {
                PREPARATION_STARTED => {
                    container.ready_at = field(fact, "ready_at")
                        .ok()
                        .and_then(|t| u64::try_from(t).ok())
                }
                CONTAINER_STAGED => {
                    container.place = ContainerPlace::DropZone(station);
                    container.ready_at = None;
                }
                _ => container.place = ContainerPlace::Storage(station),
            }
        } else if let Some(container) = id("container").and_then(|id| self.containers.get_mut(&id))
        {
            // A loading leaves the goods to its station (or to the destination of its contract), a purchase gives them to the buyer.
            let owner = match name {
                CONTAINER_LOADED => id("owner").or(id("station")),
                CONTAINER_PURCHASED => id("buyer"),
                CONTAINER_UNLOADED | CONTRACT_COMPLETED => None,
                _ => return,
            };
            let (Ok(good), Ok(quantity)) = (field(fact, "good"), field(fact, "quantity")) else {
                return;
            };
            let remaining = match name {
                CONTAINER_UNLOADED | CONTRACT_COMPLETED => container
                    .content()
                    .and_then(|content| content.quantity.checked_sub(quantity))
                    .filter(|remaining| *remaining > 0)
                    .zip(container.lines.first().map(|line| line.good)),
                _ => Some((quantity, good)),
            };
            match (name, remaining) {
                (CONTAINER_UNLOADED | CONTRACT_COMPLETED, Some((left, kept))) => {
                    container.lines = alloc::vec![ContainerLine {
                        good: kept,
                        quantity: left,
                        part: None,
                    }];
                }
                (CONTAINER_UNLOADED | CONTRACT_COMPLETED, None) => {
                    container.lines.clear();
                    container.owner = None;
                }
                _ => {
                    container.lines = alloc::vec![ContainerLine {
                        good,
                        quantity,
                        part: None,
                    }];
                    container.owner = owner;
                }
            }
        }
    }

    fn value(&self, model: &str, property: &str) -> Option<i64> {
        self.values.get(model)?.get(property).copied()
    }

    pub(crate) fn class_value(&self, class: &str, property: &str) -> Option<i64> {
        self.class_values.get(class)?.get(property).copied()
    }

    /// The class of a registered vessel.
    pub(crate) fn class_of(&self, vessel: EntityId) -> Option<&str> {
        self.vessel_classes.get(&vessel).map(String::as_str)
    }

    /// The value of a property for a vessel: its aggregation over the values of its class, of
    /// its onboard systems and of its modules. The state of a part is ignored (provisional).
    pub(crate) fn vessel_property(
        &self,
        vessel: EntityId,
        property: &str,
    ) -> Result<i64, CargoError> {
        let definition = self
            .properties
            .get(property)
            .ok_or(CargoError::UnknownProperty)?;
        let parts = self.vessels.get(&vessel).ok_or(CargoError::UnknownVessel)?;
        let from_parts = || {
            parts.iter().map(|id| {
                let part = self.parts.get(id)?;
                self.value(&part.model, property)
            })
        };
        let class_value = self
            .vessel_classes
            .get(&vessel)
            .and_then(|class| self.class_value(class, property));
        let mut values = class_value.into_iter().chain(from_parts().flatten());
        let first = values.next().ok_or(CargoError::PropertyAbsent)?;
        // A required property is required of the onboard systems and the modules, not of the class.
        if definition.required && from_parts().any(|value| value.is_none()) {
            return Err(CargoError::PropertyIncomplete);
        }
        values.try_fold(first, |total, value| match definition.aggregation {
            Aggregation::Sum => total.checked_add(value).ok_or(CargoError::Overflow),
            Aggregation::Minimum => Ok(total.min(value)),
            Aggregation::Maximum => Ok(total.max(value)),
        })
    }

    /// The onboard systems of one sort aboard a vessel, one for each part.
    pub(crate) fn parts_of_sort<'a>(
        &'a self,
        vessel: EntityId,
        sort: &'a str,
        catalog: &'a Catalog,
    ) -> impl Iterator<Item = (EntityId, &'a str)> {
        let parts = self.vessels.get(&vessel).into_iter().flatten();
        parts.filter_map(move |id| {
            let part = self.parts.get(id)?;
            let system = catalog.onboard_system(&part.model)?;
            (part.kind == PartKind::Component && system.sort == sort)
                .then_some((*id, part.model.as_str()))
        })
    }

    /// Puts an onboard system in place of every part of its sort, or in every slot of a sort the
    /// vessel had none of. One sold by the unit is added to those there.
    pub(crate) fn fit(&mut self, fitting: &crate::shipyard::Fitting, catalog: &Catalog) {
        let vessel = fitting.vessel;
        let Some(system) = catalog.onboard_system(&fitting.onboard_system) else {
            return;
        };
        let mut parts: Vec<EntityId> = self
            .parts_of_sort(vessel, &system.sort, catalog)
            .map(|(id, _)| id)
            .collect();
        if fitting.by_unit {
            parts = alloc::vec![fitting.first_part];
        } else if parts.is_empty() {
            let slots = self
                .class_of(vessel)
                .and_then(|class| catalog.vessel_class(class))
                .map_or(0, |class| class.slots_of(&system.sort));
            parts.extend((0..u64::from(slots)).map(|rank| EntityId(fitting.first_part.0 + rank)));
        }
        for part in parts {
            self.vessels.entry(vessel).or_default().insert(part);
            self.parts.insert(
                part,
                Installed {
                    vessel,
                    model: fitting.onboard_system.clone(),
                    kind: PartKind::Component,
                    containers: BTreeSet::new(),
                },
            );
        }
    }

    /// Takes away one part of a vessel that has `property`, spent.
    pub(crate) fn spend(&mut self, vessel: EntityId, property: &str) {
        let Some(parts) = self.vessels.get(&vessel) else {
            return;
        };
        let spent = parts.iter().copied().find(|id| {
            let part = self.parts.get(id);
            part.is_some_and(|part| self.value(&part.model, property).is_some())
        });
        if let Some(part) = spent {
            self.parts.remove(&part);
            if let Some(parts) = self.vessels.get_mut(&vessel) {
                parts.remove(&part);
            }
        }
    }

    /// What the parts of the models `fitted` change once they stand in for those of `former`: the
    /// label and the unit of each property whose value differs, before and after.
    pub(crate) fn changes(
        &self,
        former: &[&str],
        fitted: &[&str],
    ) -> Vec<crate::query::PropertyChange> {
        self.properties
            .iter()
            .filter_map(|(id, property)| {
                let whole = |models: &[&str]| {
                    let values = models.iter().filter_map(|model| self.value(model, id));
                    match property.aggregation {
                        Aggregation::Sum => Some(values.fold(0, i64::saturating_add)),
                        Aggregation::Minimum => values.min(),
                        Aggregation::Maximum => values.max(),
                    }
                    .unwrap_or(0)
                };
                let before = whole(former);
                let after = whole(fitted);
                (before != after).then(|| crate::query::PropertyChange {
                    designation: property.designation.clone(),
                    unit: property.unit.clone(),
                    before,
                    after,
                })
            })
            .collect()
    }

    /// The unit a property is expressed in, if it is defined.
    pub(crate) fn property_unit(&self, property: &str) -> Option<&str> {
        self.properties.get(property).map(|p| p.unit.as_str())
    }

    /// The properties of the catalogue, by ascending identifier: identifier, label key and
    /// unit.
    pub(crate) fn properties(&self) -> impl Iterator<Item = (&str, &str, &str)> {
        self.properties
            .iter()
            .map(|(id, p)| (id.as_str(), p.designation.as_str(), p.unit.as_str()))
    }

    /// How many components of each onboard system are installed aboard a vessel, by model.
    pub(crate) fn component_counts(&self, vessel: EntityId) -> BTreeMap<&str, u32> {
        self.part_counts(vessel, PartKind::Component)
    }

    /// How many modules of each model are installed aboard a vessel, by model.
    pub(crate) fn module_counts(&self, vessel: EntityId) -> BTreeMap<&str, u32> {
        self.part_counts(vessel, PartKind::Module)
    }

    fn part_counts(&self, vessel: EntityId, kind: PartKind) -> BTreeMap<&str, u32> {
        let mut counts: BTreeMap<&str, u32> = BTreeMap::new();
        let parts = self.vessels.get(&vessel).into_iter().flatten();
        for part in parts.filter_map(|id| self.parts.get(id)) {
            if part.kind == kind {
                let count = counts.entry(part.model.as_str()).or_default();
                *count = count.saturating_add(1);
            }
        }
        counts
    }

    /// The quantity the containers of a vessel carry, goods of all holds together.
    pub(crate) fn load_of(&self, vessel: EntityId) -> Result<i64, CargoError> {
        self.vessels
            .get(&vessel)
            .into_iter()
            .flatten()
            .filter_map(|part| self.parts.get(part))
            .flat_map(|part| &part.containers)
            .filter_map(|container| self.containers.get(container)?.content())
            .try_fold(0i64, |total, content| {
                total
                    .checked_add(content.quantity)
                    .ok_or(CargoError::Overflow)
            })
    }

    /// The containers of all the holds of a vessel, by ascending identifier.
    /// Whether a container holds goods.
    pub(crate) fn is_laden(&self, container: EntityId) -> bool {
        self.containers
            .get(&container)
            .is_some_and(|container| container.lines.iter().any(|line| line.quantity > 0))
    }

    pub(crate) fn containers_of(&self, vessel: EntityId) -> BTreeSet<EntityId> {
        self.vessels
            .get(&vessel)
            .into_iter()
            .flatten()
            .flat_map(|part| self.containers_in(*part))
            .collect()
    }

    /// The first empty container of a vessel, by ascending identifier.
    pub(crate) fn empty_container_of(&self, vessel: EntityId) -> Option<EntityId> {
        self.vessels
            .get(&vessel)?
            .iter()
            .flat_map(|part| self.containers_in(*part))
            .filter(|container| {
                self.containers
                    .get(container)
                    .is_some_and(|container| container.content().is_none())
            })
            .min()
    }

    /// The vessel whose hold carries a container.
    pub(crate) fn carrier_of(&self, container: EntityId) -> Option<EntityId> {
        let hold = self.containers.get(&container)?.hold()?;
        Some(self.parts.get(&hold)?.vessel)
    }

    /// The capacity of a container, as the module of its hold declares it.
    pub(crate) fn capacity_of(&self, container: EntityId) -> Option<i64> {
        let hold = self.containers.get(&container)?.hold()?;
        self.capacity(&self.parts.get(&hold)?.model)
    }

    /// Whether containers can receive a good: it is counted in the unit of their capacity.
    pub(crate) fn carries(&self, good: i64) -> bool {
        self.good_units
            .get(&good)
            .zip(
                self.container_capacity_property()
                    .and_then(|property| self.property_unit(property)),
            )
            .is_some_and(|(unit, capacity)| unit == capacity)
    }

    /// Catalogue key of a good's designation, for the views that show a contract's good (A12).
    pub(crate) fn good_designation(&self, good: i64) -> Option<&str> {
        self.good_designations.get(&good).map(String::as_str)
    }

    /// Catalogue key of a good's unit, for the views that show a quantity.
    pub(crate) fn good_unit(&self, good: i64) -> Option<&str> {
        self.good_units.get(&good).map(String::as_str)
    }

    /// The quantity of a good that containers hold for a station.
    pub(crate) fn owned(&self, owner: EntityId, good: i64) -> i64 {
        self.containers
            .values()
            .filter_map(|container| container.content())
            .filter(|content| (content.owner, content.good) == (owner, good))
            .fold(0, |total, content| total.saturating_add(content.quantity))
    }

    pub(crate) fn container(&self, id: EntityId) -> Option<&CargoContainer> {
        self.containers.get(&id)
    }

    /// The containers a hold module carries, by ascending identifier.
    pub(crate) fn container_ids(&self) -> impl Iterator<Item = EntityId> {
        self.containers.keys().copied()
    }

    pub(crate) fn containers_in(&self, hold: EntityId) -> impl Iterator<Item = EntityId> {
        self.parts
            .get(&hold)
            .into_iter()
            .flat_map(|part| part.containers.iter().copied())
    }
}

/// What a part of a contract hands to the logistics of its offer station (R11-R13).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Consignment {
    pub(crate) station: EntityId,
    pub(crate) owner: EntityId,
    pub(crate) destination: EntityId,
    pub(crate) carrier: EntityId,
    pub(crate) good: i64,
    pub(crate) quantity: i64,
}

impl Cargo {
    /// The containers that take a consignment, in order: the most recent admissible container
    /// is completed, then full containers are opened, then a last partial one. `first_new` is
    /// the identifier of the first container opened, the next ones follow it. A `sealed` container
    /// takes nothing more.
    pub(crate) fn plan_packing(
        &self,
        consignment: &Consignment,
        first_new: EntityId,
        sealed: impl Fn(EntityId) -> bool,
    ) -> Result<Vec<(EntityId, i64)>, CargoError> {
        let format = self.format.as_ref().ok_or(CargoError::BadFormat)?;
        if self.good_units.get(&consignment.good) != Some(&format.unit) {
            return Err(CargoError::UnitMismatch);
        }
        if consignment.quantity <= 0 {
            return Err(CargoError::BadQuantity);
        }
        let mut left = consignment.quantity;
        let mut plan = Vec::new();
        let admissible = self.containers.iter().rev().find(|(id, container)| {
            container.place == ContainerPlace::Storage(consignment.station)
                && container.owner == Some(consignment.owner)
                && container.destination == Some(consignment.destination)
                && container.carrier == Some(consignment.carrier)
                && !sealed(**id)
        });
        if let Some((id, container)) = admissible {
            let held = container
                .lines
                .iter()
                .fold(0i64, |total, line| total.saturating_add(line.quantity));
            let room = format.capacity.saturating_sub(held);
            if room > 0 {
                let taken = room.min(left);
                plan.push((*id, taken));
                left -= taken;
            }
        }
        let mut next = first_new.0;
        while left > 0 {
            let taken = format.capacity.min(left);
            plan.push((EntityId(next), taken));
            next = next.checked_add(1).ok_or(CargoError::Overflow)?;
            left -= taken;
        }
        Ok(plan)
    }

    /// The identifier after the highest container known to the state.
    pub(crate) fn next_container_id(&self, known: Option<EntityId>) -> Option<EntityId> {
        let highest = self.containers.keys().next_back().copied().max(known);
        highest.map_or(Some(EntityId(1)), |id| id.0.checked_add(1).map(EntityId))
    }

    /// Whether a fact name is one of the handling facts an intention may produce.
    pub(crate) fn is_handling_fact(name: &str) -> bool {
        [
            handling::RAMP_MOVED,
            handling::TASK_STARTED,
            handling::TASK_COMPLETED,
            handling::TASK_CANCELLED,
            handling::CONTAINER_PLACED,
            handling::CONTAINER_REMOVED,
            handling::CONTAINER_UNLOCKED,
            handling::DEPARTURE_REQUESTED,
        ]
        .contains(&name)
    }

    /// The next fact due in the cargo component: a container staged, a ramp that ends its
    /// movement or a container that locks itself.
    pub(crate) fn next_fact_due(&self, tick: u64) -> Option<crate::market::ComponentFact> {
        [self.next_due(tick), self.handling_due(tick)]
            .into_iter()
            .flatten()
            .min_by_key(|fact| fact.tick)
    }

    /// Takes into account a recorded fact at `tick`.
    pub(crate) fn follow_at(&mut self, tick: u64, payload: &FactPayload) {
        if let FactPayload::Declared(declared) = payload
            && declared.fact.version == VERSION
        {
            self.follow_handling(tick, declared);
        }
        self.follow_job(tick, payload);
        self.follow(payload);
    }

    /// Test support: installs a part of `model` aboard `vessel`.
    #[cfg(feature = "test-support")]
    pub(crate) fn install_part_for_test(&mut self, vessel: EntityId, part: EntityId, model: &str) {
        self.vessels.entry(vessel).or_default().insert(part);
        self.parts.insert(
            part,
            Installed {
                vessel,
                model: model.into(),
                kind: PartKind::Component,
                containers: BTreeSet::new(),
            },
        );
    }

    /// Test support: removes every part of `model` from `vessel`.
    #[cfg(feature = "test-support")]
    pub(crate) fn remove_parts_for_test(&mut self, vessel: EntityId, model: &str) {
        let gone: Vec<EntityId> = self
            .vessels
            .get(&vessel)
            .into_iter()
            .flatten()
            .copied()
            .filter(|p| self.parts.get(p).is_some_and(|i| i.model == model))
            .collect();
        for part in gone {
            self.parts.remove(&part);
            if let Some(set) = self.vessels.get_mut(&vessel) {
                set.remove(&part);
            }
        }
    }

    /// The next container whose preparation ends at `tick` or before: it reaches the drop zone.
    pub(crate) fn next_due(&self, tick: u64) -> Option<crate::market::ComponentFact> {
        let (id, container, ready_at) = self
            .containers
            .iter()
            .filter_map(|(id, container)| Some((*id, container, container.ready_at?)))
            .filter(|(_, container, ready_at)| {
                *ready_at <= tick && matches!(container.place, ContainerPlace::Storage(_))
            })
            .min_by_key(|(id, _, ready_at)| (*ready_at, *id))?;
        let ContainerPlace::Storage(station) = container.place else {
            return None;
        };
        Some(crate::market::ComponentFact {
            tick: ready_at,
            cause: alloc::format!("container:{}:staged", id.0),
            fact: crate::rule::DeclaredFact {
                fact: crate::rule::TypeRef {
                    name: CONTAINER_STAGED.into(),
                    version: 1,
                },
                fields: [
                    ("container".into(), id.0 as i64),
                    ("station".into(), station.0 as i64),
                ]
                .into_iter()
                .collect(),
            },
        })
    }

    /// The containers of a carrier on a drop zone, with their station, by identifier.
    pub(crate) fn dropped_by(&self, carrier: EntityId) -> Vec<(EntityId, EntityId)> {
        self.containers
            .iter()
            .filter(|(_, c)| c.carrier == Some(carrier))
            .filter_map(|(id, c)| match c.place {
                ContainerPlace::DropZone(station) => Some((*id, station)),
                _ => None,
            })
            .collect()
    }

    /// The containers of a carrier in storage at a station and not in preparation.
    pub(crate) fn stored_for(&self, carrier: EntityId, station: EntityId) -> Vec<EntityId> {
        self.containers
            .iter()
            .filter(|(_, c)| {
                c.carrier == Some(carrier)
                    && c.place == ContainerPlace::Storage(station)
                    && c.ready_at.is_none()
            })
            .map(|(id, _)| *id)
            .collect()
    }

    /// The character who carries a contract container.
    pub(crate) fn carrier_of_container(&self, container: EntityId) -> Option<EntityId> {
        self.containers.get(&container)?.carrier
    }

    /// The containers of a carrier on the drop zone of a station, and those still in preparation.
    pub(crate) fn staging_of(&self, carrier: EntityId, station: EntityId) -> (i64, i64) {
        let mut staged = 0;
        let mut preparing = 0;
        for container in self
            .containers
            .values()
            .filter(|c| c.carrier == Some(carrier))
        {
            match container.place {
                ContainerPlace::DropZone(s) if s == station => staged += 1,
                ContainerPlace::Storage(s) if s == station && container.ready_at.is_some() => {
                    preparing += 1
                }
                _ => {}
            }
        }
        (staged, preparing)
    }

    /// The running handling tasks of a vessel, in identifier order.
    pub(crate) fn tasks_of(
        &self,
        vessel: EntityId,
    ) -> impl Iterator<Item = (i64, handling::Task)> + '_ {
        self.stowage
            .tasks()
            .iter()
            .filter(move |(_, task)| task.vessel == vessel)
            .map(|(id, task)| (*id, *task))
    }

    /// The contract containers a carrier has on the drop zone of a station (R17).
    pub(crate) fn staged_for(
        &self,
        carrier: EntityId,
        station: EntityId,
    ) -> impl Iterator<Item = EntityId> + '_ {
        self.containers
            .iter()
            .filter(move |(_, c)| {
                c.carrier == Some(carrier) && c.place == ContainerPlace::DropZone(station)
            })
            .map(|(id, _)| *id)
    }

    /// The tick at which a container is ready, when its preparation has started.
    pub(crate) fn ready_at_of(&self, container: EntityId) -> Option<u64> {
        self.containers.get(&container).and_then(|c| c.ready_at)
    }

    /// The tick at which the last container in preparation at `station` is ready.
    pub(crate) fn last_ready_at(&self, station: EntityId) -> Option<u64> {
        self.containers
            .values()
            .filter(|container| container.place == ContainerPlace::Storage(station))
            .filter_map(|container| container.ready_at)
            .max()
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;
    use alloc::vec;

    use super::*;
    use crate::canonical::to_canonical_bytes;
    use crate::fact::{ComponentSpec, Owner, PropertyValue, SystemSpec};

    /// CG-T02, CG-I4: no byte of the hashed state carries the total of a property.
    #[test]
    fn cg_t02_no_byte_of_the_state_carries_a_total() {
        // Two values whose sum is written nowhere else.
        let (first, second) = (4_111_111, 5_222_222);
        let total = (first + second).to_string();
        let mut cargo = Cargo::default();
        cargo.follow(&FactPayload::PropertyDefined {
            property: "p".to_string(),
            designation: "property.p".to_string(),
            unit: "unit.u".to_string(),
            aggregation: Aggregation::Sum,
            required: false,
            reason: "r".to_string(),
        });
        for (model, value) in [("a", first), ("b", second)] {
            cargo.follow(&FactPayload::VesselSystemDefined {
                onboard_system: model.to_string(),
                designation: model.to_string(),
                sort: model.to_string(),
                initial_state: "s".to_string(),
                properties: vec![PropertyValue {
                    property: "p".to_string(),
                    value,
                }],
                screen: None,
                reason: "r".to_string(),
            });
        }
        let components = [(3, "a"), (4, "b")].map(|(id, model)| ComponentSpec {
            component: EntityId(id),
            onboard_system: model.to_string(),
            state: "s".to_string(),
        });
        cargo.follow(&FactPayload::VesselRegistrationCompleted {
            vessel: EntityId(1),
            owner: Owner::Character(EntityId(9)),
            vessel_class: "t".to_string(),
            place: EntityId(7),
            moored_at: EntityId(8),
            permanent_identity: "i".to_string(),
            name: "n".to_string(),
            flag: "f".to_string(),
            categories: vec!["c".to_string()],
            systems: vec![SystemSpec {
                system: EntityId(2),
                category: "c".to_string(),
                components: components.to_vec(),
            }],
            modules: Vec::new(),
            reason: "r".to_string(),
            dock: None,
        });
        let before = cargo.clone();
        assert_eq!(cargo.vessel_property(EntityId(1), "p"), Ok(first + second));
        assert_eq!(cargo, before);
        let bytes = to_canonical_bytes(&cargo).expect("canonical");
        let text = core::str::from_utf8(&bytes).expect("UTF-8");
        assert!(text.contains(&first.to_string()), "the values are there");
        assert!(!text.contains(&total), "{text}");
    }
}
