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
    UnknownVesselClass,
    /// The robot cites a model version that is not defined.
    UnknownModelVersion,
    /// A component cites an onboard system that is not defined.
    UnknownOnboardSystem,
    /// An installed module cites a module that is not defined.
    UnknownModule,
    /// The systems do not follow the recipe of the vessel class.
    RecipeMismatch,
    /// A sort carries more components than its class offers slots.
    SlotsExceeded,
    /// More modules are installed than the class has module places.
    PlacesExceeded,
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
    /// An initial affiliation was already recorded for the character.
    InitialAffiliationExists,
    /// The initial profession is empty.
    EmptyProfession,
    /// The dock of a place or of a moored vessel is refused.
    Dock(DockError),
    Log(FactLogError),
}

/// Why a dock count, a dock or a docking is refused (specs/noyau/attente-et-docks.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DockError {
    /// The dock is occupied by another vessel (AD-T06).
    DockOccupied,
    /// The number exceeds the docks of the place, or a counted place gets no number.
    UnknownDock,
    /// The class of the vessel cannot occupy a dock (AD-T03).
    ClassNotDockable,
    /// The vessel's footprint exceeds the capacity painted at this dock.
    FootprintTooLarge,
    /// An establishment has at least one dock.
    NoDock,
}

impl DockError {
    pub fn code(self) -> &'static str {
        match self {
            Self::DockOccupied => "docking.dock_occupied",
            Self::UnknownDock => "docking.unknown_dock",
            Self::ClassNotDockable => "docking.class_not_dockable",
            Self::FootprintTooLarge => "docking.footprint_too_large",
            Self::NoDock => "docking.no_dock",
        }
    }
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
    /// Number of docks of the places whose docks are counted.
    #[serde(
        serialize_with = "as_pairs",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    docks: BTreeMap<EntityId, u32>,
    /// Dock occupied by each moored vessel that has a numbered one.
    #[serde(
        serialize_with = "as_pairs",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    dock_numbers: BTreeMap<EntityId, u32>,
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
    /// Accounts whose characters bear their name: told by the server, no part of the world.
    #[serde(skip)]
    naming_accounts: BTreeSet<String>,
    /// Members of each crew, with their role; nested pairs, a canonical map having text keys.
    #[serde(
        serialize_with = "crew_pairs",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    crew: BTreeMap<EntityId, BTreeMap<EntityId, Option<String>>>,
    #[serde(
        serialize_with = "as_pairs",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    initial_affiliations: BTreeMap<EntityId, (EntityId, String)>,
}

/// The crews as pairs of a vessel and the pairs of its members and their roles.
fn crew_pairs<S: serde::Serializer>(
    crews: &BTreeMap<EntityId, BTreeMap<EntityId, Option<String>>>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(
        crews
            .iter()
            .map(|(vessel, members)| (vessel, members.iter().collect::<alloc::vec::Vec<_>>())),
    )
}

impl Entities {
    /// Takes into account the fact recorded at `position`.
    pub(crate) fn apply(&mut self, position: usize, payload: &FactPayload) {
        match payload {
            FactPayload::PlaceCreationCompleted {
                place, name, docks, ..
            } => {
                self.known.insert(*place, EntityKind::Place);
                if let Some(docks) = docks {
                    self.docks.entry(*place).or_insert(*docks);
                }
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
                dock,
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
                self.set_berth(*vessel, Some((*moored_at, *dock)));
                self.constituted.insert(*place);
                self.vessel_places.entry(*vessel).or_insert(*place);
            }
            FactPayload::VesselDepartureOccurred { vessel, .. } => {
                self.set_berth(*vessel, None);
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
            FactPayload::VesselCrewMemberAssigned {
                vessel,
                character,
                role,
                ..
            } => {
                self.leave_crews(*character, *vessel);
                self.crew
                    .entry(*vessel)
                    .or_default()
                    .insert(*character, role.clone());
            }
            FactPayload::CharacterInitialAffiliationAssigned {
                character,
                organization,
                profession,
                ..
            } => {
                self.initial_affiliations
                    .entry(*character)
                    .or_insert_with(|| (*organization, profession.clone()));
            }
            FactPayload::Declared(declared) => {
                if let Some(container) = Cargo::declared_container(declared) {
                    self.known.insert(container, EntityKind::CargoContainer);
                }
                // The shipyard moves the vessel it takes back off the numbered docks.
                if let Some(sale) = crate::shipyard::Shipyard::sale(payload)
                    && let Some(traded) = sale.traded
                {
                    self.set_berth(traded, Some((sale.station, None)));
                }
            }
            _ => {}
        }
    }

    /// Every entity created so far, by kind.
    pub(crate) fn known(&self) -> &Known {
        &self.known
    }

    pub(crate) fn crew_of(
        &self,
        vessel: EntityId,
    ) -> impl Iterator<Item = (&EntityId, &Option<String>)> {
        self.crew.get(&vessel).into_iter().flatten()
    }

    /// Place of a character or a robot: the one its creation fact gave.
    pub(crate) fn location_of(&self, entity: EntityId) -> Option<EntityId> {
        self.locations.get(&entity).copied()
    }

    pub(crate) fn initial_affiliation_of(&self, character: EntityId) -> Option<(EntityId, &str)> {
        self.initial_affiliations
            .get(&character)
            .map(|(organization, profession)| (*organization, profession.as_str()))
    }

    /// Proper noun of a place: the name of its creation fact, or else the name of the vessel
    /// that constitutes it (a vessel's place bears the vessel's name: one source).
    pub(crate) fn place_name(&self, place: EntityId) -> Option<&str> {
        self.place_names.get(&place).map(String::as_str)
    }

    /// All named stations and bases, excluding places constituted by vessels.
    pub(crate) fn stations(&self) -> impl Iterator<Item = (EntityId, &str)> + '_ {
        self.known
            .iter()
            .filter(|(_, kind)| **kind == EntityKind::Place)
            .filter(|(id, _)| self.vessel_at(**id).is_none())
            .filter_map(|(id, _)| self.place_name(*id).map(|name| (*id, name)))
    }

    /// Proper noun of a citable entity (character, vessel or place): its creation fact's name,
    /// or else the name of the vessel that constitutes the place. `None` for any other entity.
    /// The character of a naming account bears the name of that account.
    pub(crate) fn name_of(&self, entity: EntityId) -> Option<&str> {
        self.connection_name(entity)
            .or_else(|| self.names.get(&entity).map(String::as_str))
            .or_else(|| self.place_name(entity))
    }

    /// Berth of a vessel: the one of its registration or of its last docking, until it
    /// departs.
    pub(crate) fn moored_at(&self, vessel: EntityId) -> Option<EntityId> {
        self.berths.get(&vessel).copied()
    }

    /// The vessel whose registration constitutes `place`. The data loader admits only one
    /// (CONSTITUER_LIEU, place 0,1), so a parcours suffices.
    pub(crate) fn vessel_at(&self, place: EntityId) -> Option<EntityId> {
        self.vessel_places
            .iter()
            .find(|(_, constituted)| **constituted == place)
            .map(|(vessel, _)| *vessel)
    }

    pub(crate) fn vessel_place(&self, vessel: EntityId) -> Option<EntityId> {
        self.vessel_places.get(&vessel).copied()
    }

    /// A character joining the crew of `vessel` leaves the others, and the one it was aboard;
    /// the logbook it holds and the robot serving it follow it there.
    fn leave_crews(&mut self, character: EntityId, vessel: EntityId) {
        let former: Vec<EntityId> = self
            .crew
            .iter()
            .filter(|(other, crew)| **other != vessel && crew.contains_key(&character))
            .map(|(other, _)| *other)
            .collect();
        for left in former {
            if let Some(crew) = self.crew.get_mut(&left) {
                crew.remove(&character);
            }
            if let Some(place) = self.vessel_places.get(&vessel)
                && self.locations.get(&character) == self.vessel_places.get(&left)
            {
                self.locations.insert(character, *place);
            }
            let held = self.logbook_held_by(character);
            if held.is_none() || self.logbook_of_vessel(left) != held {
                continue;
            }
            if let Some(entry) = self.vessel_logbooks.remove(&left) {
                self.originals.insert(entry.1, vessel);
                if let (Some(robot), Some(place)) =
                    (self.robots.get(&entry.1), self.vessel_places.get(&vessel))
                {
                    self.locations.insert(*robot, *place);
                }
                self.vessel_logbooks.insert(vessel, entry);
            }
        }
    }

    /// Moves a vessel: to the berth of a station, at a numbered dock or not, or away from
    /// any.
    pub(crate) fn set_berth(&mut self, vessel: EntityId, berth: Option<(EntityId, Option<u32>)>) {
        self.dock_numbers.remove(&vessel);
        match berth {
            Some((station, dock)) => {
                self.berths.insert(vessel, station);
                if let Some(dock) = dock {
                    self.dock_numbers.insert(vessel, dock);
                }
            }
            None => {
                self.berths.remove(&vessel);
            }
        }
    }

    /// The places with at least one dock, by identifier (specs/noyau/ordre-de-depart.md).
    pub(crate) fn docked_places(&self) -> impl Iterator<Item = EntityId> + '_ {
        self.docks
            .iter()
            .filter(|(_, count)| **count > 0)
            .map(|(place, _)| *place)
    }

    /// Number of docks of a place, when they are counted.
    pub(crate) fn docks_of(&self, place: EntityId) -> Option<u32> {
        self.docks.get(&place).copied()
    }

    /// Dock a moored vessel occupies, when it is numbered.
    pub(crate) fn dock_of(&self, vessel: EntityId) -> Option<u32> {
        self.dock_numbers.get(&vessel).copied()
    }

    /// Whether a vessel at `station` occupies `dock`.
    fn occupied(&self, station: EntityId, dock: u32) -> bool {
        self.dock_numbers
            .iter()
            .any(|(vessel, number)| *number == dock && self.moored_at(*vessel) == Some(station))
    }

    /// The smallest dock free at `station`: within its count, or with no bound when its
    /// docks are not counted (AD-T01).
    pub(crate) fn free_dock(&self, station: EntityId) -> Option<u32> {
        let last = self.docks_of(station).unwrap_or(u32::MAX);
        (1..=last).find(|dock| !self.occupied(station, *dock))
    }

    /// Whether a vessel of a class that can dock or not may occupy `dock` at `station`
    /// (AD-T03, AD-T06). A place whose docks are not counted admits a vessel without a number.
    pub(crate) fn check_dock(
        &self,
        station: EntityId,
        dock: Option<u32>,
        dockable: bool,
    ) -> Result<(), DockError> {
        if !dockable {
            return Err(DockError::ClassNotDockable);
        }
        let Some(dock) = dock else {
            return match self.docks_of(station) {
                Some(_) => Err(DockError::UnknownDock),
                None => Ok(()),
            };
        };
        if dock == 0 || self.docks_of(station).is_some_and(|count| dock > count) {
            return Err(DockError::UnknownDock);
        }
        if self.occupied(station, dock) {
            return Err(DockError::DockOccupied);
        }
        Ok(())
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

    pub(crate) fn set_naming_accounts(&mut self, accounts: BTreeSet<String>) {
        self.naming_accounts = accounts;
    }

    fn connection_name(&self, character: EntityId) -> Option<&str> {
        self.controlled.get(&character)?;
        self.naming_accounts
            .iter()
            .find(|account| self.controlled_by(account) == Some(character))
            .map(String::as_str)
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
    validate_with(entities, population, catalog, payload, true)
}

/// [`validate`], with the dock of a vessel checked or not: a vessel of the zero state that
/// holds near its station occupies no dock there.
pub(crate) fn validate_with(
    entities: &Entities,
    population: &Population,
    catalog: &Catalog,
    payload: &FactPayload,
    docks_checked: bool,
) -> Result<(), CreationError> {
    let known = entities.known();
    match payload {
        FactPayload::PlaceCreationCompleted {
            place,
            enclosing_place,
            name: _,
            reason,
            docks,
        } => {
            check_reason(catalog, reason)?;
            fresh(known, *place)?;
            if *docks == Some(0) {
                return Err(CreationError::Dock(DockError::NoDock));
            }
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
            vessel_class,
            place,
            moored_at,
            dock,
            categories,
            systems,
            modules,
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
            let class = catalog
                .vessel_class(vessel_class)
                .ok_or(CreationError::UnknownVesselClass)?;
            // Where a vessel created during play is born is not specified: only the docks are
            // checked here (AD-T06), not its class.
            if docks_checked {
                entities
                    .check_dock(*moored_at, *dock, true)
                    .map_err(CreationError::Dock)?;
            }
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
            // The categories are those of the class, present ones, in their order.
            if categories != &class.categories {
                return Err(CreationError::RecipeMismatch);
            }
            // Each component sits in the category of the sort of its onboard system and
            // takes that system's initial state; each sort stays within its slots.
            let mut per_sort: BTreeMap<&str, u32> = BTreeMap::new();
            for s in systems {
                if !class.categories.contains(&s.category) {
                    return Err(CreationError::RecipeMismatch);
                }
                for c in &s.components {
                    let system = catalog
                        .onboard_system(&c.onboard_system)
                        .ok_or(CreationError::UnknownOnboardSystem)?;
                    if c.state != system.initial_state {
                        return Err(CreationError::RecipeMismatch);
                    }
                    let category = class
                        .category_of(&system.sort)
                        .ok_or(CreationError::SlotsExceeded)?;
                    if category != s.category {
                        return Err(CreationError::RecipeMismatch);
                    }
                    let total = per_sort.entry(system.sort.as_str()).or_default();
                    *total = total.saturating_add(1);
                }
            }
            for (sort, total) in per_sort {
                if total > class.slots_of(sort) {
                    return Err(CreationError::SlotsExceeded);
                }
            }
            // Each module takes its initial state and occupies a module place.
            for m in modules {
                let module = catalog
                    .module(&m.module)
                    .ok_or(CreationError::UnknownModule)?;
                if m.state != module.initial_state {
                    return Err(CreationError::RecipeMismatch);
                }
            }
            if u32::try_from(modules.len()).unwrap_or(u32::MAX) > class.module_places {
                return Err(CreationError::PlacesExceeded);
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
        FactPayload::VesselCrewMemberAssigned {
            vessel,
            character,
            reason,
            ..
        } => {
            check_reason(catalog, reason)?;
            require(known, *vessel, EntityKind::Vessel, stringify!(vessel))?;
            require(known, *character, EntityKind::Character, "character")
        }
        FactPayload::CharacterInitialAffiliationAssigned {
            character,
            organization,
            profession,
            reason,
        } => {
            check_reason(catalog, reason)?;
            require(known, *character, EntityKind::Character, "character")?;
            if !population.declares_organization(*organization) {
                return Err(CreationError::UnknownEntity {
                    link: "organization",
                });
            }
            if profession.trim().is_empty() {
                return Err(CreationError::EmptyProfession);
            }
            if entities.initial_affiliations.contains_key(character) {
                return Err(CreationError::InitialAffiliationExists);
            }
            Ok(())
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
