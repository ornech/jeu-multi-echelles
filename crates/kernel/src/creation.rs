//! Validator of creation facts (MCD-26) and creation-derived queries.
//!
//! The entities are deduced from the creation facts alone, one at a time as they are
//! recorded: one source of truth (the log).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

use crate::cargo::Cargo;
use crate::catalog::Catalog;
use crate::fact::{EntityId, FactPayload, Owner};
use crate::fact_log::FactLogError;
use crate::market::as_pairs;
use crate::population::Population;

/// Kind of an entity known to the validator.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityKind {
    Place,
    Character,
    Vessel,
    System,
    Component,
    Logbook,
    Robot,
    InterfacePort,
    CargoContainer,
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
    /// The robot cites a model version that is not defined.
    UnknownModelVersion,
    /// A component cites an equipment model that is not defined.
    UnknownEquipmentModel,
    /// The systems do not follow the recipe of the vessel type.
    RecipeMismatch,
    /// The holder already holds a logbook (MCD-22).
    HolderAlreadyHoldsLogbook,
    /// The vessel already holds an original (MCD-23).
    VesselAlreadyHoldsOriginal,
    /// The cited place is already constituted by another vessel (CONSTITUER_LIEU, place 0,1).
    PlaceAlreadyConstituted,
    /// The account identifier is empty.
    EmptyAccount,
    /// The account already controls a character (one character per account).
    AccountAlreadyControls,
    /// The character is already controlled by an account (one account per character).
    CharacterAlreadyControlled,
    Log(FactLogError),
}

type Known = BTreeMap<EntityId, EntityKind>;

/// What the creation facts give, entity by entity. When several facts answer a question, the
/// first one recorded decides, except for the berth and the installed version, which later
/// facts replace. A link with its position also orders two refusals.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Entities {
    #[serde(serialize_with = "as_pairs")]
    known: Known,
    /// Place of a character or a robot.
    #[serde(serialize_with = "as_pairs")]
    locations: BTreeMap<EntityId, EntityId>,
    /// Proper noun of a place.
    #[serde(serialize_with = "as_pairs")]
    place_names: BTreeMap<EntityId, String>,
    /// Proper noun of a character or a vessel.
    #[serde(serialize_with = "as_pairs")]
    names: BTreeMap<EntityId, String>,
    /// Berth of the vessels that have not left it.
    #[serde(serialize_with = "as_pairs")]
    berths: BTreeMap<EntityId, EntityId>,
    /// Places a vessel registration constitutes.
    constituted: BTreeSet<EntityId>,
    /// Place each vessel constitutes.
    #[serde(serialize_with = "as_pairs")]
    vessel_places: BTreeMap<EntityId, EntityId>,
    /// Logbook whose original is in each vessel.
    #[serde(serialize_with = "as_pairs")]
    vessel_logbooks: BTreeMap<EntityId, (usize, EntityId)>,
    /// Vessel holding the original of each logbook.
    #[serde(serialize_with = "as_pairs")]
    originals: BTreeMap<EntityId, EntityId>,
    /// Rights holder of each logbook.
    #[serde(serialize_with = "as_pairs")]
    holders: BTreeMap<EntityId, EntityId>,
    /// Logbook each rights holder holds.
    #[serde(serialize_with = "as_pairs")]
    held: BTreeMap<EntityId, (usize, EntityId)>,
    /// Robot serving each logbook.
    #[serde(serialize_with = "as_pairs")]
    robots: BTreeMap<EntityId, EntityId>,
    /// Logbook each robot serves.
    #[serde(serialize_with = "as_pairs")]
    served: BTreeMap<EntityId, EntityId>,
    /// Model version installed on each robot.
    #[serde(serialize_with = "as_pairs")]
    versions: BTreeMap<EntityId, String>,
    /// Character each account controls.
    accounts: BTreeMap<String, (usize, EntityId)>,
    /// Characters an account controls, with the assignment.
    #[serde(serialize_with = "as_pairs")]
    controlled: BTreeMap<EntityId, usize>,
}

impl Entities {
    /// Takes into account the fact recorded at `position`.
    pub(crate) fn apply(&mut self, position: usize, payload: &FactPayload) {
        match payload {
            FactPayload::PlaceCreationCompleted { place, name, .. } => {
                self.known.insert(*place, EntityKind::Place);
                if let Some(name) = name {
                    self.place_names
                        .entry(*place)
                        .or_insert_with(|| name.clone());
                }
            }
            FactPayload::CharacterCreationCompleted {
                character,
                name,
                place,
                ..
            } => {
                self.known.insert(*character, EntityKind::Character);
                self.locations.entry(*character).or_insert(*place);
                self.names.entry(*character).or_insert_with(|| name.clone());
            }
            FactPayload::VesselRegistrationCompleted {
                vessel,
                name,
                place,
                moored_at,
                systems,
                ..
            } => {
                // Its place is cited, not created: it is already known.
                self.known.insert(*vessel, EntityKind::Vessel);
                for s in systems {
                    self.known.insert(s.system, EntityKind::System);
                    for c in &s.components {
                        self.known.insert(c.component, EntityKind::Component);
                    }
                }
                self.names.entry(*vessel).or_insert_with(|| name.clone());
                self.place_names
                    .entry(*place)
                    .or_insert_with(|| name.clone());
                self.berths.insert(*vessel, *moored_at);
                self.constituted.insert(*place);
                self.vessel_places.entry(*vessel).or_insert(*place);
            }
            FactPayload::VesselDepartureOccurred { vessel, .. } => {
                self.berths.remove(vessel);
            }
            FactPayload::LogbookCreationCompleted {
                logbook,
                rights_holder,
                original_vessel,
                ..
            } => {
                self.known.insert(*logbook, EntityKind::Logbook);
                self.vessel_logbooks
                    .entry(*original_vessel)
                    .or_insert((position, *logbook));
                self.originals.entry(*logbook).or_insert(*original_vessel);
                self.holders.entry(*logbook).or_insert(*rights_holder);
                self.held
                    .entry(*rights_holder)
                    .or_insert((position, *logbook));
            }
            FactPayload::RobotCreationCompleted {
                robot,
                logbook,
                place,
                interface_port,
                model_version,
                ..
            } => {
                self.known.insert(*robot, EntityKind::Robot);
                self.known
                    .insert(*interface_port, EntityKind::InterfacePort);
                self.locations.entry(*robot).or_insert(*place);
                self.robots.entry(*logbook).or_insert(*robot);
                self.served.entry(*robot).or_insert(*logbook);
                self.versions.insert(*robot, model_version.clone());
            }
            FactPayload::RobotModelVersionInstalled {
                robot,
                model_version,
            } => {
                self.versions.insert(*robot, model_version.clone());
            }
            FactPayload::CharacterControlAssigned {
                character, account, ..
            } => {
                self.accounts
                    .entry(account.clone())
                    .or_insert((position, *character));
                self.controlled.entry(*character).or_insert(position);
            }
            FactPayload::Declared(declared) => {
                if let Some(container) = Cargo::declared_container(declared) {
                    self.known.insert(container, EntityKind::CargoContainer);
                }
            }
            _ => {}
        }
    }

    /// Every entity created so far, by kind.
    pub(crate) fn known(&self) -> &Known {
        &self.known
    }

    /// Place of a character or a robot: the one its creation fact gave.
    pub(crate) fn location_of(&self, entity: EntityId) -> Option<EntityId> {
        self.locations.get(&entity).copied()
    }

    /// Proper noun of a place: the name of its creation fact, or else the name of the vessel
    /// that constitutes it (a vessel's place bears the vessel's name: one source).
    pub(crate) fn place_name(&self, place: EntityId) -> Option<&str> {
        self.place_names.get(&place).map(String::as_str)
    }

    /// Proper noun of a citable entity (character, vessel or place): its creation fact's name,
    /// or else the name of the vessel that constitutes the place. `None` for any other entity.
    pub(crate) fn name_of(&self, entity: EntityId) -> Option<&str> {
        self.names
            .get(&entity)
            .map(String::as_str)
            .or_else(|| self.place_name(entity))
    }

    /// Berth of a vessel: the one of its registration or of its last docking, until it
    /// departs.
    pub(crate) fn moored_at(&self, vessel: EntityId) -> Option<EntityId> {
        self.berths.get(&vessel).copied()
    }

    /// Moves a vessel: to the berth of a station, or away from any.
    pub(crate) fn set_berth(&mut self, vessel: EntityId, berth: Option<EntityId>) {
        match berth {
            Some(station) => self.berths.insert(vessel, station),
            None => self.berths.remove(&vessel),
        };
    }

    /// Logbook whose original is placed in `vessel` (PLACER_ORIGINAL).
    pub(crate) fn logbook_of_vessel(&self, vessel: EntityId) -> Option<EntityId> {
        self.vessel_logbooks
            .get(&vessel)
            .map(|(_, logbook)| *logbook)
    }

    /// Logbook of which `reader` holds the rights, if any (first one created).
    pub(crate) fn logbook_held_by(&self, reader: EntityId) -> Option<EntityId> {
        self.held.get(&reader).map(|(_, logbook)| *logbook)
    }

    /// Robot that serves the logbook whose original is in `vessel`: vessel ->
    /// logbook (logbook creation fact) -> robot (robot creation fact).
    pub(crate) fn serving_robot(&self, vessel: EntityId) -> Option<EntityId> {
        self.robots.get(&self.logbook_of_vessel(vessel)?).copied()
    }

    /// Rights holder to whom `robot` is loyal: robot -> logbook served ->
    /// rights holder. Deduced; no loyalty fact exists (MCD-21).
    pub(crate) fn loyal_to(&self, robot: EntityId) -> Option<EntityId> {
        self.rights_holder_of(*self.served.get(&robot)?)
    }

    /// Rights holder of a logbook (`logbook.creation.completed`).
    pub(crate) fn rights_holder_of(&self, logbook: EntityId) -> Option<EntityId> {
        self.holders.get(&logbook).copied()
    }

    /// Place of the vessel that holds the original of a logbook. The interface
    /// of the vessel is deduced from it (MCD-16): no interface fact exists.
    pub(crate) fn original_place(&self, logbook: EntityId) -> Option<EntityId> {
        self.vessel_places
            .get(self.originals.get(&logbook)?)
            .copied()
    }

    /// Model version installed on a robot: the one of its creation fact, then the
    /// last `robot.model_version.installed` fact.
    pub(crate) fn installed_version_of(&self, robot: EntityId) -> Option<&str> {
        self.versions.get(&robot).map(String::as_str)
    }

    /// The character an account controls.
    pub(crate) fn controlled_by(&self, account: &str) -> Option<EntityId> {
        self.accounts.get(account).map(|(_, character)| *character)
    }
}

/// Of two links already taken, the refusal of the one recorded first; the first of the two
/// when one fact took both.
fn already_taken(
    first: Option<usize>,
    second: Option<usize>,
    errors: [CreationError; 2],
) -> Result<(), CreationError> {
    let [of_first, of_second] = errors;
    match (first, second) {
        (Some(a), Some(b)) if b < a => Err(of_second),
        (Some(_), _) => Err(of_first),
        (None, Some(_)) => Err(of_second),
        (None, None) => Ok(()),
    }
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

fn check_reason(catalog: &Catalog, reason: &str) -> Result<(), CreationError> {
    if catalog.has_reason(reason) {
        Ok(())
    } else {
        Err(CreationError::UnknownReason)
    }
}

/// Accepts the fact only if all its mandatory links designate existing
/// entities of the right kind and its constraints hold.
pub(crate) fn validate(
    entities: &Entities,
    population: &Population,
    catalog: &Catalog,
    payload: &FactPayload,
) -> Result<(), CreationError> {
    let known = entities.known();
    match payload {
        FactPayload::PlaceCreationCompleted {
            place,
            enclosing_place,
            name: _,
            reason,
        } => {
            check_reason(catalog, reason)?;
            fresh(known, *place)?;
            if let Some(outer) = enclosing_place {
                require(known, *outer, EntityKind::Place, "enclosing_place")?;
            }
            Ok(())
        }
        FactPayload::CharacterCreationCompleted {
            character,
            place,
            reason,
            ..
        } => {
            check_reason(catalog, reason)?;
            fresh(known, *character)?;
            require(known, *place, EntityKind::Place, "place")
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
            check_reason(catalog, reason)?;
            match owner {
                Owner::Character(c) => require(known, *c, EntityKind::Character, "owner")?,
                Owner::Organisation(o) => {
                    if !population.declares_organization(*o) {
                        return Err(CreationError::UnknownEntity { link: "owner" });
                    }
                }
            }
            require(known, *moored_at, EntityKind::Place, "moored_at")?;
            require(known, *place, EntityKind::Place, "place")?;
            if entities.constituted.contains(place) {
                return Err(CreationError::PlaceAlreadyConstituted);
            }
            let planned = catalog
                .vessel_type(vessel_type)
                .ok_or(CreationError::UnknownVesselType)?;
            // Identifiers of the new entities: all distinct, none used.
            let mut ids = BTreeSet::new();
            let mut all = alloc::vec![*vessel];
            for s in systems {
                all.push(s.system);
                all.extend(s.components.iter().map(|c| c.component));
            }
            for id in all {
                fresh(known, id)?;
                if !ids.insert(id) {
                    // A component in two systems (MCD-10), or a repeated id.
                    return Err(CreationError::IdentifierTaken(id));
                }
            }
            // The systems follow the planned systems of the vessel type:
            // categories in order; components unfolded model by model, each
            // with its equipment model and the initial state of that model.
            if systems.len() != planned.len() {
                return Err(CreationError::RecipeMismatch);
            }
            for (s, p) in systems.iter().zip(planned) {
                let mut expected = Vec::new();
                for item in &p.equipment {
                    let model = catalog
                        .equipment_model(&item.equipment_model)
                        .ok_or(CreationError::UnknownEquipmentModel)?;
                    for _ in 0..item.quantity {
                        expected.push((&item.equipment_model, &model.initial_state));
                    }
                }
                let same = s.category == p.category
                    && s.components.len() == expected.len()
                    && s.components
                        .iter()
                        .zip(expected)
                        .all(|(c, (m, st))| &c.equipment_model == m && &c.state == st);
                if !same {
                    return Err(CreationError::RecipeMismatch);
                }
            }
            Ok(())
        }
        FactPayload::CharacterControlAssigned {
            character,
            account,
            reason,
        } => {
            check_reason(catalog, reason)?;
            if account.is_empty() {
                return Err(CreationError::EmptyAccount);
            }
            require(known, *character, EntityKind::Character, "character")?;
            already_taken(
                entities
                    .accounts
                    .get(account)
                    .map(|(position, _)| *position),
                entities.controlled.get(character).copied(),
                [
                    CreationError::AccountAlreadyControls,
                    CreationError::CharacterAlreadyControlled,
                ],
            )
        }
        FactPayload::LogbookCreationCompleted {
            logbook,
            rights_holder,
            original_vessel,
            reason,
        } => {
            check_reason(catalog, reason)?;
            fresh(known, *logbook)?;
            require(
                known,
                *rights_holder,
                EntityKind::Character,
                "rights_holder",
            )?;
            require(
                known,
                *original_vessel,
                EntityKind::Vessel,
                "original_vessel",
            )?;
            already_taken(
                entities
                    .held
                    .get(rights_holder)
                    .map(|(position, _)| *position),
                entities
                    .vessel_logbooks
                    .get(original_vessel)
                    .map(|(position, _)| *position),
                [
                    CreationError::HolderAlreadyHoldsLogbook,
                    CreationError::VesselAlreadyHoldsOriginal,
                ],
            )
        }
        FactPayload::RobotCreationCompleted {
            robot,
            logbook,
            place,
            interface_port,
            interface_type,
            model_version,
            reason,
        } => {
            check_reason(catalog, reason)?;
            if !catalog.has_interface_type(interface_type) {
                return Err(CreationError::UnknownInterfaceType);
            }
            if catalog.version(model_version).is_none() {
                return Err(CreationError::UnknownModelVersion);
            }
            fresh(known, *robot)?;
            fresh(known, *interface_port)?;
            if robot == interface_port {
                return Err(CreationError::IdentifierTaken(*robot));
            }
            require(known, *logbook, EntityKind::Logbook, "logbook")?;
            require(known, *place, EntityKind::Place, "place")
        }
        _ => Err(CreationError::NotACreationFact),
    }
}
