//! The catalogue of the world, deduced from the definition facts of the log.
//!
//! No world data lives in this crate: reasons, interface types, entry
//! categories and claimable types, equipment models, vessel types, robot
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
use crate::fact::{ClaimableType, FactPayload, PlannedSystem, ProtocolLine};
use crate::fact_log::FactLogError;
use crate::flight::FlightError;
use crate::ledger::{LedgerDirection, LedgerRegistry};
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
    /// A vessel type cites an equipment model that is not defined.
    UnknownEquipmentModel,
    /// The category of an equipment model differs from the one of the planned
    /// system that carries it (C10).
    CategoryMismatch,
    /// A category cited (planned system, protocol line, model) is not defined.
    UnknownCategory,
    /// A vessel type with no planned system, or an equipment quantity of 0.
    EmptyPlan,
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
    /// A flight limit was refused.
    Flight(FlightError),
    /// A distress nature was refused.
    Distress(DistressError),
    /// A response to a distress nature was refused.
    Rescue(RescueError),
    Log(FactLogError),
}

/// An equipment model of the catalogue.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct EquipmentModel {
    pub category: String,
    pub initial_state: String,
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
    equipment: BTreeMap<String, EquipmentModel>,
    vessel_types: BTreeMap<String, Vec<PlannedSystem>>,
    robot_models: BTreeSet<String>,
    versions: BTreeMap<String, ModelVersion>,
    asteroids: BTreeMap<String, Asteroid>,
    drill_models: BTreeMap<String, DrillModel>,
    mine_models: BTreeMap<String, MineModel>,
    /// Parts sources, with their initial stock in lots.
    parts_sources: BTreeMap<String, u64>,
    /// Reasons of creation and destruction of quantities.
    ledger_reasons: BTreeMap<String, LedgerDirection>,
    /// Class codes of the goods.
    goods: BTreeSet<i64>,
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
        self.goods.contains(&good)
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
            FactPayload::MarketGoodDefined { good, .. } => {
                self.goods.insert(*good);
            }
            FactPayload::LogbookEntryCategoryDefined {
                category,
                claimable,
                ..
            } => {
                self.categories.insert(category.clone(), claimable.clone());
            }
            FactPayload::EquipmentModelDefined {
                equipment_model,
                system_category,
                initial_state,
                ..
            } => {
                self.equipment.insert(
                    equipment_model.clone(),
                    EquipmentModel {
                        category: system_category.clone(),
                        initial_state: initial_state.clone(),
                    },
                );
            }
            FactPayload::VesselTypeDefined {
                vessel_type,
                planned_systems,
                ..
            } => {
                self.vessel_types
                    .insert(vessel_type.clone(), planned_systems.clone());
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

    pub(crate) fn equipment_model(&self, id: &str) -> Option<&EquipmentModel> {
        self.equipment.get(id)
    }

    pub(crate) fn vessel_type(&self, id: &str) -> Option<&Vec<PlannedSystem>> {
        self.vessel_types.get(id)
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
        FactPayload::EquipmentModelDefined {
            equipment_model,
            reason,
            ..
        } => {
            check_reason(reason)?;
            fresh(catalog.equipment.contains_key(equipment_model))
        }
        FactPayload::VesselTypeDefined {
            vessel_type,
            planned_systems,
            reason,
            ..
        } => {
            check_reason(reason)?;
            fresh(catalog.vessel_types.contains_key(vessel_type))?;
            if planned_systems.is_empty() {
                return Err(DefinitionError::EmptyPlan);
            }
            for system in planned_systems {
                for item in &system.equipment {
                    let model = catalog
                        .equipment_model(&item.equipment_model)
                        .ok_or(DefinitionError::UnknownEquipmentModel)?;
                    if model.category != system.category {
                        return Err(DefinitionError::CategoryMismatch);
                    }
                    if item.quantity == 0 {
                        return Err(DefinitionError::EmptyPlan);
                    }
                }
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
