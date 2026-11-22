//! Validator of creation facts (MCD-26) and creation-derived queries.
//!
//! The entities known are rebuilt from the creation facts of the log: no
//! separate state, one source of truth (the log).

use alloc::collections::{BTreeMap, BTreeSet};

use crate::fact::{EntityId, FactPayload, Owner};
use crate::fact_log::{FactLog, FactLogError};
use crate::registry::{CREATION_REASONS, INTERFACE_TYPES, VESSEL_RECIPES};

/// Kind of an entity known to the validator.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum EntityKind {
    Place,
    Character,
    Vessel,
    System,
    Component,
    Logbook,
    Robot,
    InterfacePort,
}

/// Why a creation fact was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CreationError {
    NotACreationFact,
    /// A mandatory link designates no entity (`link` names the field).
    UnknownEntity {
        link: &'static str,
    },
    /// A mandatory link designates an entity of the wrong kind.
    WrongKind {
        link: &'static str,
        expected: EntityKind,
    },
    /// The identifier of the created entity is already used.
    IdentifierTaken(EntityId),
    UnknownReason,
    UnknownInterfaceType,
    UnknownVesselType,
    /// The systems do not follow the recipe of the vessel type.
    RecipeMismatch,
    /// The holder already holds a logbook (MCD-22).
    HolderAlreadyHoldsLogbook,
    /// The vessel already holds an original (MCD-23).
    VesselAlreadyHoldsOriginal,
    Log(FactLogError),
}

type Known = BTreeMap<EntityId, EntityKind>;

/// Every entity created so far, by kind.
pub(crate) fn known(log: &FactLog) -> Known {
    let mut map = Known::new();
    for fact in log.iter() {
        match fact.payload() {
            FactPayload::PlaceCreationCompleted { place, .. } => {
                map.insert(*place, EntityKind::Place);
            }
            FactPayload::CharacterCreationCompleted { character, .. } => {
                map.insert(*character, EntityKind::Character);
            }
            FactPayload::VesselRegistrationCompleted {
                vessel,
                place,
                systems,
                ..
            } => {
                map.insert(*vessel, EntityKind::Vessel);
                map.insert(*place, EntityKind::Place);
                for s in systems {
                    map.insert(s.system, EntityKind::System);
                    for c in &s.components {
                        map.insert(c.component, EntityKind::Component);
                    }
                }
            }
            FactPayload::LogbookCreationCompleted { logbook, .. } => {
                map.insert(*logbook, EntityKind::Logbook);
            }
            FactPayload::RobotCreationCompleted {
                robot,
                interface_port,
                ..
            } => {
                map.insert(*robot, EntityKind::Robot);
                map.insert(*interface_port, EntityKind::InterfacePort);
            }
            _ => {}
        }
    }
    map
}

fn require(
    known: &Known,
    id: EntityId,
    expected: EntityKind,
    link: &'static str,
) -> Result<(), CreationError> {
    match known.get(&id) {
        None => Err(CreationError::UnknownEntity { link }),
        Some(kind) if *kind != expected => Err(CreationError::WrongKind { link, expected }),
        Some(_) => Ok(()),
    }
}

fn fresh(known: &Known, id: EntityId) -> Result<(), CreationError> {
    if known.contains_key(&id) {
        Err(CreationError::IdentifierTaken(id))
    } else {
        Ok(())
    }
}

fn check_reason(reason: &str) -> Result<(), CreationError> {
    if CREATION_REASONS.contains(&reason) {
        Ok(())
    } else {
        Err(CreationError::UnknownReason)
    }
}

/// Accepts the fact only if all its mandatory links designate existing
/// entities of the right kind and its constraints hold.
pub(crate) fn validate(log: &FactLog, payload: &FactPayload) -> Result<(), CreationError> {
    let known = known(log);
    match payload {
        FactPayload::PlaceCreationCompleted {
            place,
            enclosing_place,
            reason,
        } => {
            check_reason(reason)?;
            fresh(&known, *place)?;
            if let Some(outer) = enclosing_place {
                require(&known, *outer, EntityKind::Place, "enclosing_place")?;
            }
            Ok(())
        }
        FactPayload::CharacterCreationCompleted {
            character,
            place,
            reason,
        } => {
            check_reason(reason)?;
            fresh(&known, *character)?;
            require(&known, *place, EntityKind::Place, "place")
        }
        FactPayload::VesselRegistrationCompleted {
            vessel,
            owner,
            vessel_type,
            place,
            moored_at,
            systems,
            reason,
            ..
        } => {
            check_reason(reason)?;
            match owner {
                Owner::Character(c) => require(&known, *c, EntityKind::Character, "owner")?,
                // No organisation creation fact in the slice: none exists.
                Owner::Organisation(_) => {
                    return Err(CreationError::UnknownEntity { link: "owner" });
                }
            }
            require(&known, *moored_at, EntityKind::Place, "moored_at")?;
            let recipe = VESSEL_RECIPES
                .iter()
                .find(|r| r.vessel_type == vessel_type)
                .ok_or(CreationError::UnknownVesselType)?;
            // Identifiers of the new entities: all distinct, none used.
            let mut ids = BTreeSet::new();
            let mut all = alloc::vec![*vessel, *place];
            for s in systems {
                all.push(s.system);
                all.extend(s.components.iter().map(|c| c.component));
            }
            for id in all {
                fresh(&known, id)?;
                if !ids.insert(id) {
                    // A component in two systems (MCD-10), or a repeated id.
                    return Err(CreationError::IdentifierTaken(id));
                }
            }
            // The systems follow the recipe: categories in order, number of
            // components and initial state of each.
            if systems.len() != recipe.systems.len() {
                return Err(CreationError::RecipeMismatch);
            }
            for (s, r) in systems.iter().zip(recipe.systems) {
                let same = s.category == r.category
                    && s.components.len() == r.components.len()
                    && s.components
                        .iter()
                        .zip(r.components)
                        .all(|(c, rc)| c.state == rc.initial_state);
                if !same {
                    return Err(CreationError::RecipeMismatch);
                }
            }
            Ok(())
        }
        FactPayload::LogbookCreationCompleted {
            logbook,
            rights_holder,
            original_vessel,
            reason,
        } => {
            check_reason(reason)?;
            fresh(&known, *logbook)?;
            require(
                &known,
                *rights_holder,
                EntityKind::Character,
                "rights_holder",
            )?;
            require(
                &known,
                *original_vessel,
                EntityKind::Vessel,
                "original_vessel",
            )?;
            for fact in log.iter() {
                if let FactPayload::LogbookCreationCompleted {
                    rights_holder: h,
                    original_vessel: v,
                    ..
                } = fact.payload()
                {
                    if h == rights_holder {
                        return Err(CreationError::HolderAlreadyHoldsLogbook);
                    }
                    if v == original_vessel {
                        return Err(CreationError::VesselAlreadyHoldsOriginal);
                    }
                }
            }
            Ok(())
        }
        FactPayload::RobotCreationCompleted {
            robot,
            logbook,
            place,
            interface_port,
            interface_type,
            reason,
        } => {
            check_reason(reason)?;
            if !INTERFACE_TYPES.contains(&interface_type.as_str()) {
                return Err(CreationError::UnknownInterfaceType);
            }
            fresh(&known, *robot)?;
            fresh(&known, *interface_port)?;
            if robot == interface_port {
                return Err(CreationError::IdentifierTaken(*robot));
            }
            require(&known, *logbook, EntityKind::Logbook, "logbook")?;
            require(&known, *place, EntityKind::Place, "place")
        }
        _ => Err(CreationError::NotACreationFact),
    }
}

/// Place of a character or a robot: the one its creation fact gave.
pub(crate) fn location_of(log: &FactLog, entity: EntityId) -> Option<EntityId> {
    log.iter().find_map(|fact| match fact.payload() {
        FactPayload::CharacterCreationCompleted {
            character, place, ..
        } if *character == entity => Some(*place),
        FactPayload::RobotCreationCompleted { robot, place, .. } if *robot == entity => {
            Some(*place)
        }
        _ => None,
    })
}

/// Berth of a vessel: the one of its registration, until it departs.
pub(crate) fn moored_at(log: &FactLog, vessel: EntityId) -> Option<EntityId> {
    let mut berth = None;
    for fact in log.iter() {
        match fact.payload() {
            FactPayload::VesselRegistrationCompleted {
                vessel: v,
                moored_at,
                ..
            } if *v == vessel => {
                berth = Some(*moored_at);
            }
            FactPayload::VesselDepartureOccurred { vessel: v, .. } if *v == vessel => {
                berth = None;
            }
            _ => {}
        }
    }
    berth
}

/// Logbook whose original is placed in `vessel` (PLACER_ORIGINAL).
pub(crate) fn logbook_of_vessel(log: &FactLog, vessel: EntityId) -> Option<EntityId> {
    log.iter().find_map(|fact| match fact.payload() {
        FactPayload::LogbookCreationCompleted {
            logbook,
            original_vessel,
            ..
        } if *original_vessel == vessel => Some(*logbook),
        _ => None,
    })
}

/// Robot that serves the logbook whose original is in `vessel`: vessel ->
/// logbook (logbook creation fact) -> robot (robot creation fact). No
/// parallel state: the chain is read from the log each time.
pub(crate) fn serving_robot(log: &FactLog, vessel: EntityId) -> Option<EntityId> {
    let served = logbook_of_vessel(log, vessel)?;
    log.iter().find_map(|fact| match fact.payload() {
        FactPayload::RobotCreationCompleted { robot, logbook, .. } if *logbook == served => {
            Some(*robot)
        }
        _ => None,
    })
}

/// Rights holder to whom `robot` is loyal: robot -> logbook served ->
/// rights holder. Deduced; no loyalty fact exists (MCD-21).
pub(crate) fn loyal_to(log: &FactLog, robot: EntityId) -> Option<EntityId> {
    let served = log.iter().find_map(|fact| match fact.payload() {
        FactPayload::RobotCreationCompleted {
            robot: r, logbook, ..
        } if *r == robot => Some(*logbook),
        _ => None,
    })?;
    log.iter().find_map(|fact| match fact.payload() {
        FactPayload::LogbookCreationCompleted {
            logbook,
            rights_holder,
            ..
        } if *logbook == served => Some(*rights_holder),
        _ => None,
    })
}

/// Rights holder of a logbook (`logbook.creation.completed`).
pub(crate) fn rights_holder_of(log: &FactLog, logbook: EntityId) -> Option<EntityId> {
    log.iter().find_map(|fact| match fact.payload() {
        FactPayload::LogbookCreationCompleted {
            logbook: l,
            rights_holder,
            ..
        } if *l == logbook => Some(*rights_holder),
        _ => None,
    })
}

/// Place of the vessel that holds the original of a logbook. The interface
/// of the vessel is deduced from it (MCD-16): no interface fact exists.
pub(crate) fn original_place(log: &FactLog, logbook: EntityId) -> Option<EntityId> {
    let vessel = log.iter().find_map(|fact| match fact.payload() {
        FactPayload::LogbookCreationCompleted {
            logbook: l,
            original_vessel,
            ..
        } if *l == logbook => Some(*original_vessel),
        _ => None,
    })?;
    log.iter().find_map(|fact| match fact.payload() {
        FactPayload::VesselRegistrationCompleted {
            vessel: v, place, ..
        } if *v == vessel => Some(*place),
        _ => None,
    })
}
