//! The catalogue of the world, deduced from the definition facts of the log.
//!
//! No world data lives in this crate: reasons, interface types, entry
//! categories and claimable types, vessel modules, vessel classes, robot
//! models and their versions all enter the log as definition facts
//! (`docs/decisions/2026-11-22-aucune-donnee-du-monde-dans-le-code.md`).
//! As for the entities (`creation::Entities`), nothing is stored beside the log:
//! replaying the log alone gives the catalogue again.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;
use serde::Serialize;

use crate::cargo::CargoError;
use crate::creation::{Entities, EntityKind};
use crate::credit::CreditError;
use crate::distress::DistressError;
use crate::fact::{
    ClaimableType, DeckPlan, FactPayload, PresetCategory, ProtocolLine, Screen, SystemSlot,
};
use crate::fact_log::FactLogError;
use crate::flight::FlightError;
use crate::ledger::{LedgerDirection, LedgerRegistry};
use crate::population::PopulationError;
use crate::rescue::RescueError;
use crate::space::SpaceError;

/// Reason carried by the facts that define the creation reasons themselves:
/// the only bootstrap exception (point 6 of the decision). It is a logical
/// constant of the validator, not a world datum: no reason is needed before
/// the first reason exists. Question D3 of the decision stays open.
pub const BOOTSTRAP_REASON: &str = "bootstrap";

/// Why a definition fact was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DefinitionError {
    NotADefinitionFact,
    /// `defined` for an identifier that is already defined.
    AlreadyDefined,
    /// A ledger reason is defined twice.
    LedgerReasonExists,
    /// A good code is defined twice.
    GoodExists,
    /// The reason of the fact is not a defined creation reason (or, for a
    /// reason definition, is not the bootstrap reason).
    UnknownReason,
    /// A vessel class or a preset cites a vessel class that is not defined.
    UnknownVesselClass,
    /// A class, a preset or a registration cites an onboard system that is not defined.
    UnknownOnboardSystem,
    PropulsionEngineExists,
    UnknownPropulsionEngine,
    PropulsionLevelExists,
    PropulsionSetpointOutOfRange,
    PropulsionGroupExists,
    UnknownPropulsionGroup,
    PropulsionGroupLevelExists,
    PropulsionGroupMemberExists,
    /// A preset cites a module that is not defined.
    UnknownModule,
    /// A slot of a class cites a category the class does not have.
    CategoryAbsent,
    /// A slot of a class gives a sort a category other than the one the sort has, or a
    /// preset puts an onboard system in another category than the one of its sort.
    CategoryMismatch,
    /// A category cited (protocol line, model) is not defined.
    UnknownCategory,
    /// An onboard system of a preset has a quantity of 0.
    EmptyPlan,
    /// A preset exceeds the slots of one of the sorts of its class.
    PresetSlotsExceeded,
    /// A preset cites an onboard system of a category its class does not have.
    PresetCategoryAbsent,
    /// A preset exceeds the module places of its class.
    PresetPlacesExceeded,
    /// A version cites a robot model that is not defined.
    UnknownRobotModel,
    /// `installed` for an entity that is not a robot.
    UnknownRobot,
    /// `installed` cites a version that is not defined.
    UnknownModelVersion,
    /// `installed` cites a version of another robot model than the robot's.
    ModelMismatch,
    /// A mine model cites a drill model that is not defined.
    UnknownDrillModel,
    /// A duration of ordinary facts that is not positive.
    RetentionBadDuration,
    /// The duration of ordinary facts is defined twice.
    RetentionDurationExists,
    /// A kept sort of facts is defined twice.
    RetentionKindExists,
    /// A kept sort names a fact type the kernel does not know.
    RetentionUnknownType,
    /// A body definition was refused.
    Space(SpaceError),
    /// A property definition or declaration was refused.
    Cargo(CargoError),
    /// A unit definition was refused.
    Credit(CreditError),
    /// A flight limit or the flight convention was refused.
    Flight(FlightError),
    /// The population convention was refused.
    Population(PopulationError),
    /// A distress nature was refused.
    Distress(DistressError),
    /// A response to a distress nature was refused.
    Rescue(RescueError),
    /// A personal item type definition was refused.
    PersonalItem(crate::personal_items::PersonalItemError),
    /// A quest template definition was refused.
    Quest(crate::quest::QuestError),
    /// The definition of a vessel sold by a shipyard was refused.
    Shipyard(crate::shipyard::ShipyardError),
    Log(FactLogError),
}

/// A preset of the catalogue: the class it configures and what it fits aboard.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Preset {
    pub vessel_class: String,
    pub systems: Vec<PresetCategory>,
    pub modules: Vec<String>,
}

/// An onboard system of the catalogue: its label key, its sort, its initial state and the
/// screen it gives access to, when it declares one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct OnboardSystem {
    pub designation: String,
    pub sort: String,
    pub initial_state: String,
    pub screen: Option<Screen>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct PropulsionLevel {
    pub order: u32,
    pub setpoint: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct PropulsionEngine {
    pub designation: String,
    pub levels: BTreeMap<String, PropulsionLevel>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct PropulsionGroup {
    pub designation: String,
    pub members: BTreeSet<String>,
    pub levels: BTreeMap<String, PropulsionLevel>,
}

/// A module of the catalogue (a space): its label key, its initial state and the screen it
/// gives access to on site, when it declares one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Module {
    pub designation: String,
    pub initial_state: String,
    pub screen: Option<Screen>,
}

/// A vessel class: its label key, its present categories, the sorts it offers with their
/// slots, its module places, and its deck plan.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct VesselClass {
    pub designation: String,
    pub categories: Vec<String>,
    pub slots: Vec<SystemSlot>,
    pub module_places: u32,
    pub plan: DeckPlan,
    /// Whether its vessels can occupy a dock (specs/noyau/attente-et-docks.md).
    #[serde(skip_serializing_if = "is_dockable")]
    pub dockable: bool,
}

/// A class can dock unless its definition says otherwise: such a class is serialised as before
/// the docks were counted.
fn is_dockable(dockable: &bool) -> bool {
    *dockable
}

impl VesselClass {
    /// The slots a sort has in this class; none when the class does not offer it.
    pub(crate) fn slots_of(&self, sort: &str) -> u32 {
        self.slots
            .iter()
            .find(|slot| slot.sort == sort)
            .map_or(0, |slot| slot.count)
    }

    /// The category the class gives to a sort; `None` when it does not offer the sort.
    pub(crate) fn category_of(&self, sort: &str) -> Option<&str> {
        self.slots
            .iter()
            .find(|slot| slot.sort == sort)
            .map(|slot| slot.category.as_str())
    }
}

/// A robot model version: its model and its whole protocol.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct ModelVersion {
    pub robot_model: String,
    pub protocol: Vec<ProtocolLine>,
}

/// A drill model of the catalogue (integer units: g/h, ms, lots).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct DrillModel {
    pub yield_g_per_h: u64,
    pub base_mtbf_ms: u64,
    pub reliability_factor: u64,
    pub repair_ms: u64,
    pub parts_per_repair: u64,
}

/// A mine model: its drill model and the stock capacity in days of production.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct MineModel {
    pub drill_model: String,
    pub stock_days: u64,
}

/// An asteroid of the catalogue: its class and its finite reserve, in grams.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Asteroid {
    pub spectral_class: String,
    pub reserve_g: u64,
}

/// Everything the definition facts of a log define.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Catalog {
    /// Creation reasons, with whether genesis admits them.
    reasons: BTreeMap<String, bool>,
    interface_types: BTreeSet<String>,
    categories: BTreeMap<String, Vec<ClaimableType>>,
    onboard_systems: BTreeMap<String, OnboardSystem>,
    propulsion_engines: BTreeMap<String, PropulsionEngine>,
    propulsion_groups: BTreeMap<String, PropulsionGroup>,
    modules: BTreeMap<String, Module>,
    vessel_classes: BTreeMap<String, VesselClass>,
    /// Presets, with the class each one configures and what it fits aboard.
    presets: BTreeMap<String, Preset>,
    robot_models: BTreeSet<String>,
    versions: BTreeMap<String, ModelVersion>,
    asteroids: BTreeMap<String, Asteroid>,
    drill_models: BTreeMap<String, DrillModel>,
    mine_models: BTreeMap<String, MineModel>,
    /// Parts sources, with their initial stock in lots.
    parts_sources: BTreeMap<String, u64>,
    /// Reasons of creation and destruction of quantities.
    ledger_reasons: BTreeMap<String, LedgerDirection>,
    /// Class codes of the goods, with the freight per kilogram of each.
    #[serde(serialize_with = "pairs")]
    goods: BTreeMap<i64, i64>,
}

/// A map with integer keys as a list of pairs: the canonical form admits no other.
fn pairs<S: serde::Serializer>(map: &BTreeMap<i64, i64>, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(map.iter())
}

impl Catalog {
    /// The ledger registry the defined reasons give.
    pub(crate) fn ledger_registry(&self) -> LedgerRegistry {
        self.ledger_reasons
            .keys()
            .fold(LedgerRegistry::new(), |registry, reason| {
                registry.with_reason(reason)
            })
    }

    /// Whether a ledger reason creates or destroys; `None` when it is not defined.
    pub(crate) fn ledger_direction(&self, reason: &str) -> Option<LedgerDirection> {
        self.ledger_reasons.get(reason).copied()
    }

    pub(crate) fn has_good(&self, good: i64) -> bool {
        self.goods.contains_key(&good)
    }

    /// Freight per kilogram of a good, in thousandths of a credit.
    pub(crate) fn freight_tariff(&self, good: i64) -> Option<i64> {
        self.goods.get(&good).copied()
    }

    /// Takes into account a recorded fact: only definition facts change the catalogue.
    pub(crate) fn apply(&mut self, payload: &FactPayload) {
        match payload {
            FactPayload::WorldCreationReasonDefined {
                creation_reason,
                genesis_admitted,
                ..
            } => {
                self.reasons
                    .insert(creation_reason.clone(), *genesis_admitted);
            }
            FactPayload::InterfaceTypeDefined { interface_type, .. } => {
                self.interface_types.insert(interface_type.clone());
            }
            FactPayload::LedgerReasonDefined {
                ledger_reason,
                direction,
                ..
            } => {
                self.ledger_reasons
                    .insert(ledger_reason.clone(), *direction);
            }
            FactPayload::MarketGoodDefined {
                good,
                freight_tariff,
                ..
            } => {
                self.goods.insert(*good, *freight_tariff);
            }
            FactPayload::LogbookEntryCategoryDefined {
                category,
                claimable,
                ..
            } => {
                self.categories.insert(category.clone(), claimable.clone());
            }
            FactPayload::VesselSystemDefined {
                onboard_system,
                designation,
                sort,
                initial_state,
                screen,
                ..
            } => {
                self.onboard_systems.insert(
                    onboard_system.clone(),
                    OnboardSystem {
                        designation: designation.clone(),
                        sort: sort.clone(),
                        initial_state: initial_state.clone(),
                        screen: screen.clone(),
                    },
                );
            }
            FactPayload::PropulsionEngineDefined {
                engine,
                designation,
                ..
            } => {
                self.propulsion_engines.insert(
                    engine.clone(),
                    PropulsionEngine {
                        designation: designation.clone(),
                        levels: BTreeMap::new(),
                    },
                );
            }
            FactPayload::PropulsionLevelDefined {
                engine,
                level,
                order,
                setpoint,
                ..
            } => {
                if let Some(engine) = self.propulsion_engines.get_mut(engine) {
                    engine.levels.insert(
                        level.clone(),
                        PropulsionLevel {
                            order: *order,
                            setpoint: *setpoint,
                        },
                    );
                }
            }
            FactPayload::PropulsionGroupDefined {
                group, designation, ..
            } => {
                self.propulsion_groups.insert(
                    group.clone(),
                    PropulsionGroup {
                        designation: designation.clone(),
                        members: BTreeSet::new(),
                        levels: BTreeMap::new(),
                    },
                );
            }
            FactPayload::PropulsionGroupLevelDefined {
                group,
                level,
                order,
                setpoint,
                ..
            } => {
                if let Some(group) = self.propulsion_groups.get_mut(group) {
                    group.levels.insert(
                        level.clone(),
                        PropulsionLevel {
                            order: *order,
                            setpoint: *setpoint,
                        },
                    );
                }
            }
            FactPayload::PropulsionGroupMemberDefined { group, engine, .. } => {
                if let Some(group) = self.propulsion_groups.get_mut(group) {
                    group.members.insert(engine.clone());
                }
            }
            FactPayload::VesselModuleDefined {
                module,
                designation,
                initial_state,
                screen,
                ..
            } => {
                self.modules.insert(
                    module.clone(),
                    Module {
                        designation: designation.clone(),
                        initial_state: initial_state.clone(),
                        screen: screen.clone(),
                    },
                );
            }
            FactPayload::VesselClassDefined {
                vessel_class,
                designation,
                categories,
                slots,
                module_places,
                plan,
                dockable,
                ..
            } => {
                self.vessel_classes.insert(
                    vessel_class.clone(),
                    VesselClass {
                        designation: designation.clone(),
                        categories: categories.clone(),
                        slots: slots.clone(),
                        module_places: *module_places,
                        plan: plan.clone(),
                        dockable: dockable.unwrap_or(true),
                    },
                );
            }
            FactPayload::VesselPresetDefined {
                vessel_preset,
                vessel_class,
                systems,
                modules,
                ..
            } => {
                self.presets.insert(
                    vessel_preset.clone(),
                    Preset {
                        vessel_class: vessel_class.clone(),
                        systems: systems.clone(),
                        modules: modules.clone(),
                    },
                );
            }
            FactPayload::RobotModelDefined { robot_model, .. } => {
                self.robot_models.insert(robot_model.clone());
            }
            FactPayload::AsteroidDefined {
                asteroid,
                spectral_class,
                reserve_g,
                ..
            } => {
                self.asteroids.insert(
                    asteroid.clone(),
                    Asteroid {
                        spectral_class: spectral_class.clone(),
                        reserve_g: *reserve_g,
                    },
                );
            }
            FactPayload::DrillModelDefined {
                drill_model,
                yield_g_per_h,
                base_mtbf_ms,
                reliability_factor,
                repair_ms,
                parts_per_repair,
                ..
            } => {
                self.drill_models.insert(
                    drill_model.clone(),
                    DrillModel {
                        yield_g_per_h: *yield_g_per_h,
                        base_mtbf_ms: *base_mtbf_ms,
                        reliability_factor: *reliability_factor,
                        repair_ms: *repair_ms,
                        parts_per_repair: *parts_per_repair,
                    },
                );
            }
            FactPayload::MineModelDefined {
                mine_model,
                drill_model,
                stock_days,
                ..
            } => {
                self.mine_models.insert(
                    mine_model.clone(),
                    MineModel {
                        drill_model: drill_model.clone(),
                        stock_days: *stock_days,
                    },
                );
            }
            FactPayload::PartsSourceDefined {
                parts_source,
                initial_lots,
                ..
            } => {
                self.parts_sources
                    .insert(parts_source.clone(), *initial_lots);
            }
            FactPayload::RobotModelVersionDefined {
                robot_model,
                model_version,
                protocol,
                ..
            } => {
                self.versions.insert(
                    model_version.clone(),
                    ModelVersion {
                        robot_model: robot_model.clone(),
                        protocol: protocol.clone(),
                    },
                );
            }
            _ => {}
        }
    }

    pub(crate) fn has_reason(&self, reason: &str) -> bool {
        self.reasons.contains_key(reason)
    }

    /// Whether `reason` is defined and admitted for the facts of a genesis.
    pub(crate) fn reason_admitted_at_genesis(&self, reason: &str) -> bool {
        self.reasons.get(reason).copied().unwrap_or(false)
    }

    pub(crate) fn has_interface_type(&self, interface_type: &str) -> bool {
        self.interface_types.contains(interface_type)
    }

    pub(crate) fn has_category(&self, category: &str) -> bool {
        self.categories.contains_key(category)
    }

    /// The claimable type `fact_type` of `category`, if the category exists and
    /// lists it.
    pub(crate) fn claimable(&self, category: &str, fact_type: &str) -> Option<&ClaimableType> {
        self.categories
            .get(category)?
            .iter()
            .find(|c| c.fact_type == fact_type)
    }

    pub(crate) fn onboard_system(&self, id: &str) -> Option<&OnboardSystem> {
        self.onboard_systems.get(id)
    }

    pub(crate) fn module(&self, id: &str) -> Option<&Module> {
        self.modules.get(id)
    }

    pub(crate) fn vessel_class(&self, id: &str) -> Option<&VesselClass> {
        self.vessel_classes.get(id)
    }

    pub(crate) fn preset(&self, id: &str) -> Option<&Preset> {
        self.presets.get(id)
    }

    pub(crate) fn has_preset(&self, id: &str) -> bool {
        self.presets.contains_key(id)
    }

    pub(crate) fn asteroid(&self, id: &str) -> Option<&Asteroid> {
        self.asteroids.get(id)
    }

    pub(crate) fn drill_model(&self, id: &str) -> Option<&DrillModel> {
        self.drill_models.get(id)
    }

    pub(crate) fn mine_model(&self, id: &str) -> Option<&MineModel> {
        self.mine_models.get(id)
    }

    pub(crate) fn parts_source(&self, id: &str) -> Option<u64> {
        self.parts_sources.get(id).copied()
    }

    pub(crate) fn version(&self, id: &str) -> Option<&ModelVersion> {
        self.versions.get(id)
    }

    pub(crate) fn propulsion_engine(&self, id: &str) -> Option<&PropulsionEngine> {
        self.propulsion_engines.get(id)
    }

    pub(crate) fn propulsion_group(&self, id: &str) -> Option<&PropulsionGroup> {
        self.propulsion_groups.get(id)
    }
}

/// Accepts a definition fact only if it is new and what it cites is defined.
pub(crate) fn validate(
    catalog: &Catalog,
    entities: &Entities,
    payload: &FactPayload,
) -> Result<(), DefinitionError> {
    let check_reason = |reason: &str| {
        if catalog.has_reason(reason) {
            Ok(())
        } else {
            Err(DefinitionError::UnknownReason)
        }
    };
    let fresh = |taken: bool| {
        if taken {
            Err(DefinitionError::AlreadyDefined)
        } else {
            Ok(())
        }
    };
    match payload {
        FactPayload::WorldCreationReasonDefined {
            creation_reason,
            reason,
            ..
        } => {
            if reason != BOOTSTRAP_REASON {
                return Err(DefinitionError::UnknownReason);
            }
            fresh(catalog.has_reason(creation_reason))
        }
        FactPayload::InterfaceTypeDefined {
            interface_type,
            reason,
            ..
        } => {
            check_reason(reason)?;
            fresh(catalog.has_interface_type(interface_type))
        }
        FactPayload::LedgerReasonDefined {
            ledger_reason,
            reason,
            ..
        } => {
            check_reason(reason)?;
            if catalog.ledger_reasons.contains_key(ledger_reason) {
                return Err(DefinitionError::LedgerReasonExists);
            }
            Ok(())
        }
        FactPayload::MarketGoodDefined { good, reason, .. } => {
            check_reason(reason)?;
            if catalog.has_good(*good) {
                return Err(DefinitionError::GoodExists);
            }
            Ok(())
        }
        FactPayload::LogbookEntryCategoryDefined {
            category, reason, ..
        } => {
            check_reason(reason)?;
            fresh(catalog.has_category(category))
        }
        FactPayload::VesselModuleDefined { module, reason, .. } => {
            check_reason(reason)?;
            fresh(catalog.modules.contains_key(module))
        }
        FactPayload::VesselSystemDefined {
            onboard_system,
            reason,
            ..
        } => {
            check_reason(reason)?;
            fresh(catalog.onboard_systems.contains_key(onboard_system))
        }
        FactPayload::PropulsionEngineDefined { engine, reason, .. } => {
            check_reason(reason)?;
            if catalog.propulsion_engines.contains_key(engine) {
                return Err(DefinitionError::PropulsionEngineExists);
            }
            Ok(())
        }
        FactPayload::PropulsionLevelDefined {
            engine,
            level,
            setpoint,
            reason,
            ..
        } => {
            check_reason(reason)?;
            let Some(engine_definition) = catalog.propulsion_engines.get(engine) else {
                return Err(DefinitionError::UnknownPropulsionEngine);
            };
            if engine_definition.levels.contains_key(level) {
                return Err(DefinitionError::PropulsionLevelExists);
            }
            if !(0..=crate::propulsion::SETPOINT_MAX).contains(setpoint) {
                return Err(DefinitionError::PropulsionSetpointOutOfRange);
            }
            Ok(())
        }
        FactPayload::PropulsionGroupDefined { group, reason, .. } => {
            check_reason(reason)?;
            if catalog.propulsion_groups.contains_key(group) {
                return Err(DefinitionError::PropulsionGroupExists);
            }
            Ok(())
        }
        FactPayload::PropulsionGroupLevelDefined {
            group,
            level,
            setpoint,
            reason,
            ..
        } => {
            check_reason(reason)?;
            let Some(group_definition) = catalog.propulsion_groups.get(group) else {
                return Err(DefinitionError::UnknownPropulsionGroup);
            };
            if group_definition.levels.contains_key(level) {
                return Err(DefinitionError::PropulsionGroupLevelExists);
            }
            if !(0..=crate::propulsion::SETPOINT_MAX).contains(setpoint) {
                return Err(DefinitionError::PropulsionSetpointOutOfRange);
            }
            Ok(())
        }
        FactPayload::PropulsionGroupMemberDefined {
            group,
            engine,
            reason,
        } => {
            check_reason(reason)?;
            let Some(group_definition) = catalog.propulsion_groups.get(group) else {
                return Err(DefinitionError::UnknownPropulsionGroup);
            };
            if !catalog.propulsion_engines.contains_key(engine) {
                return Err(DefinitionError::UnknownPropulsionEngine);
            }
            if group_definition.members.contains(engine) {
                return Err(DefinitionError::PropulsionGroupMemberExists);
            }
            Ok(())
        }
        FactPayload::VesselClassDefined {
            vessel_class,
            categories,
            slots,
            module_places: _,
            reason,
            ..
        } => {
            check_reason(reason)?;
            fresh(catalog.vessel_classes.contains_key(vessel_class))?;
            for slot in slots {
                if !categories.contains(&slot.category) {
                    return Err(DefinitionError::CategoryAbsent);
                }
                if slot.count == 0 {
                    return Err(DefinitionError::EmptyPlan);
                }
            }
            Ok(())
        }
        FactPayload::VesselClassPropertyDeclared {
            vessel_class,
            reason,
            ..
        } => {
            check_reason(reason)?;
            if catalog.vessel_class(vessel_class).is_none() {
                return Err(DefinitionError::UnknownVesselClass);
            }
            Ok(())
        }
        FactPayload::VesselPresetDefined {
            vessel_preset,
            vessel_class,
            systems,
            modules,
            reason,
            ..
        } => {
            check_reason(reason)?;
            fresh(catalog.has_preset(vessel_preset))?;
            let class = catalog
                .vessel_class(vessel_class)
                .ok_or(DefinitionError::UnknownVesselClass)?;
            let mut totals: BTreeMap<&str, u32> = BTreeMap::new();
            for group in systems {
                if !class.categories.contains(&group.category) {
                    return Err(DefinitionError::PresetCategoryAbsent);
                }
                for item in &group.onboard_systems {
                    let system = catalog
                        .onboard_system(&item.onboard_system)
                        .ok_or(DefinitionError::UnknownOnboardSystem)?;
                    if let Some(category) = class.category_of(&system.sort)
                        && category != group.category
                    {
                        return Err(DefinitionError::CategoryMismatch);
                    }
                    if item.quantity == 0 {
                        return Err(DefinitionError::EmptyPlan);
                    }
                    let total = totals.entry(system.sort.as_str()).or_default();
                    *total = total.saturating_add(item.quantity);
                }
            }
            for (sort, total) in totals {
                if total > class.slots_of(sort) {
                    return Err(DefinitionError::PresetSlotsExceeded);
                }
            }
            if modules
                .iter()
                .any(|module| catalog.module(module).is_none())
            {
                return Err(DefinitionError::UnknownModule);
            }
            if u32::try_from(modules.len()).unwrap_or(u32::MAX) > class.module_places {
                return Err(DefinitionError::PresetPlacesExceeded);
            }
            Ok(())
        }
        FactPayload::RobotModelDefined {
            robot_model,
            reason,
            ..
        } => {
            check_reason(reason)?;
            fresh(catalog.robot_models.contains(robot_model))
        }
        FactPayload::AsteroidDefined {
            asteroid, reason, ..
        } => {
            check_reason(reason)?;
            fresh(catalog.asteroids.contains_key(asteroid))
        }
        FactPayload::DrillModelDefined {
            drill_model,
            reason,
            ..
        } => {
            check_reason(reason)?;
            fresh(catalog.drill_models.contains_key(drill_model))
        }
        FactPayload::MineModelDefined {
            mine_model,
            drill_model,
            reason,
            ..
        } => {
            check_reason(reason)?;
            fresh(catalog.mine_models.contains_key(mine_model))?;
            if !catalog.drill_models.contains_key(drill_model) {
                return Err(DefinitionError::UnknownDrillModel);
            }
            Ok(())
        }
        FactPayload::PartsSourceDefined {
            parts_source,
            reason,
            ..
        } => {
            check_reason(reason)?;
            fresh(catalog.parts_sources.contains_key(parts_source))
        }
        FactPayload::RobotModelVersionDefined {
            robot_model,
            model_version,
            protocol,
            reason,
            ..
        } => {
            check_reason(reason)?;
            fresh(catalog.versions.contains_key(model_version))?;
            if !catalog.robot_models.contains(robot_model) {
                return Err(DefinitionError::UnknownRobotModel);
            }
            if protocol.iter().any(|l| !catalog.has_category(&l.category)) {
                return Err(DefinitionError::UnknownCategory);
            }
            Ok(())
        }
        FactPayload::RobotModelVersionInstalled {
            robot,
            model_version,
        } => {
            if entities.known().get(robot) != Some(&EntityKind::Robot) {
                return Err(DefinitionError::UnknownRobot);
            }
            let new = catalog
                .version(model_version)
                .ok_or(DefinitionError::UnknownModelVersion)?;
            let current = entities
                .installed_version_of(*robot)
                .and_then(|v| catalog.version(v))
                .ok_or(DefinitionError::UnknownModelVersion)?;
            if new.robot_model != current.robot_model {
                return Err(DefinitionError::ModelMismatch);
            }
            Ok(())
        }
        _ => Err(DefinitionError::NotADefinitionFact),
    }
}
