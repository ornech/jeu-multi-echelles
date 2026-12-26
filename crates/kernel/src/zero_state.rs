//! The zero state of a world (`specs/noyau/genese-du-monde-de-depart.md`, section 2, point 4;
//! `docs/decisions/2026-12-03-etat-zero-du-monde.md`): the objects of the starting world enter
//! the live state at tick 0, as one block, without any fact. Each object is described in the
//! form of the fact that would have created it; it passes the structural checks of that fact
//! (identifiers unused, references known, catalogue defined), then changes the state as the fact
//! would have, and nothing is written in the FactLog. A checkpoint then carries the fingerprint.

use alloc::collections::BTreeSet;

use crate::cargo::{Cargo, CargoError};
use crate::creation::{self, CreationError, DockError, EntityKind};
use crate::credit::{Credit, CreditError};
use crate::delivery::DeliveryContracts;
use crate::fact::{EntityId, FactPayload};
use crate::flight::{Flight, FlightError};
use crate::kernel_snapshot::RetentionError;
use crate::live::{CreditRefusal, LiveState};
use crate::market::{Market, MarketError};
use crate::personal_items::{PersonalItemError, from_zero_state_payload};
use crate::population::PopulationError;
use crate::rescue::{Rescue, RescueError};
use crate::rule::DeclaredFact;
use crate::space::SpaceError;
use crate::supply::{Supply, SupplyError};

/// Why the zero state of a world was refused: nothing of it entered the kernel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ZeroStateError {
    /// The kernel already holds a world: a zero state is imported once, first.
    AlreadyInitialized,
    /// The object at `index` was refused.
    Object {
        index: usize,
        cause: ZeroObjectError,
    },
    /// The checkpoint of the zero state could not be recorded.
    Checkpoint(RetentionError),
}

impl ZeroStateError {
    /// The code of the refusals named by the scenarios of the genesis.
    pub fn code(&self) -> Option<&'static str> {
        match self {
            Self::AlreadyInitialized => Some("genesis.already_initialized"),
            _ => None,
        }
    }
}

/// Why one object of the zero state was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ZeroObjectError {
    /// The description is of no object a zero state holds.
    NotAnObject,
    Creation(CreationError),
    Population(PopulationError),
    Space(SpaceError),
    Flight(FlightError),
    /// A vessel at a dock whose class cannot dock.
    Dock(DockError),
    /// A holding names no place, or a vessel that is not registered.
    UnknownHolding,
    Market(MarketError),
    Cargo(CargoError),
    Credit(CreditError),
    Supply(SupplyError),
    Rescue(RescueError),
    PersonalItem(PersonalItemError),
}

/// Whether `payload` describes an object a zero state holds in the form of a declared fact:
/// a tank filling or a holding, a market line, an account, a container, a supply or a
/// rescue service (`specs/noyau/ravitaillement-du-monde-de-depart.md`, section 4).
pub fn is_zero_state_declaration(payload: &FactPayload) -> bool {
    matches!(payload, FactPayload::PersonalItemInstanceDeclared { .. })
        || Flight::is_zero_state_object(payload)
        || matches!(payload, FactPayload::Declared(fact) if is_declared_object(fact))
}

fn is_declared_object(fact: &DeclaredFact) -> bool {
    Market::is_declaration(&fact.fact)
        || DeliveryContracts::is_declaration(&fact.fact)
        || Credit::is_declaration(&fact.fact)
        || Cargo::is_declaration(&fact.fact)
        || Supply::is_declaration(&fact.fact)
        || Rescue::is_declaration(&fact.fact)
}

/// The checks of a market line, an account, a container or a service, as at the
/// genesis of the reference world: a line names a created place and a defined good.
fn check_declared(state: &LiveState, fact: &DeclaredFact) -> Result<(), ZeroObjectError> {
    if Market::is_declaration(&fact.fact) {
        let (station, good) = Market::declared_line(fact).map_err(ZeroObjectError::Market)?;
        let station = u64::try_from(station).ok().map(EntityId);
        if station.and_then(|id| state.entities.known().get(&id).copied())
            != Some(EntityKind::Place)
        {
            return Err(ZeroObjectError::Market(MarketError::UnknownStation));
        }
        if !state.catalog.has_good(good) {
            return Err(ZeroObjectError::Market(MarketError::UnknownGood));
        }
        state
            .market
            .excerpt(core::slice::from_ref(fact), None)
            .check(fact, None, 0, &state.catalog.ledger_registry())
            .map_err(ZeroObjectError::Market)?;
    }
    state.check_cargo(fact).map_err(ZeroObjectError::Cargo)?;
    state.check_credit(fact).map_err(|refusal| match refusal {
        CreditRefusal::Credit(error) => ZeroObjectError::Credit(error),
        CreditRefusal::Cargo(error) => ZeroObjectError::Cargo(error),
    })?;
    state.check_supply(fact).map_err(ZeroObjectError::Supply)?;
    state.check_rescue(fact).map_err(ZeroObjectError::Rescue)
}

/// The vessels `objects` describe as holding: they occupy no dock.
pub(crate) fn holding_vessels(objects: &[FactPayload]) -> BTreeSet<EntityId> {
    objects
        .iter()
        .filter_map(Flight::holding_of)
        .map(|(vessel, _)| vessel)
        .collect()
}

/// Checks `object` against `state`, which holds the objects before it.
pub(crate) fn check(
    state: &mut LiveState,
    object: &FactPayload,
    holding: &BTreeSet<EntityId>,
) -> Result<(), ZeroObjectError> {
    match object {
        FactPayload::PlaceCreationCompleted { .. }
        | FactPayload::CharacterCreationCompleted { .. }
        | FactPayload::VesselCrewMemberAssigned { .. }
        | FactPayload::CharacterInitialAffiliationAssigned { .. }
        // The Logbook of a played character (specs/noyau/genese-du-monde-de-depart.md).
        | FactPayload::LogbookCreationCompleted { .. }
        // The account that controls a character (specs/noyau/serveur-sur-le-monde-de-depart.md).
        | FactPayload::CharacterControlAssigned { .. } => {
            creation::validate(&state.entities, &state.population, &state.catalog, object)
                .map_err(ZeroObjectError::Creation)
        }
        FactPayload::VesselRegistrationCompleted {
            vessel,
            vessel_class,
            ..
        } => {
            let holds = holding.contains(vessel);
            creation::validate_with(
                &state.entities,
                &state.population,
                &state.catalog,
                object,
                !holds,
            )
            .map_err(ZeroObjectError::Creation)?;
            let dockable = state
                .catalog
                .vessel_class(vessel_class)
                .is_some_and(|class| class.dockable);
            if !holds && !dockable {
                return Err(ZeroObjectError::Dock(DockError::ClassNotDockable));
            }
            Ok(())
        }
        FactPayload::PlaceBodyDeclared { place, .. } => {
            let kind = state.entities.known().get(place).copied();
            state
                .space
                .check_attachment(object, kind)
                .map_err(ZeroObjectError::Space)
        }
        FactPayload::PersonalItemInstanceDeclared { .. } => {
            let instance = from_zero_state_payload(object).expect("matched personal item");
            state
                .personal_items
                .check_instance(&instance)
                .map_err(ZeroObjectError::PersonalItem)?;
            let character = |id| state.entities.known().get(&id) == Some(&EntityKind::Character);
            if !character(instance.owner) {
                return Err(ZeroObjectError::PersonalItem(PersonalItemError::OwnerUnknown));
            }
            if instance.location.holder().is_some_and(|holder| !character(holder)) {
                return Err(ZeroObjectError::PersonalItem(PersonalItemError::HolderUnknown));
            }
            Ok(())
        }
        FactPayload::OrganizationDeclared { .. }
        | FactPayload::PlaceAuthorityDeclared { .. }
        | FactPayload::CohortDeclared { .. }
        | FactPayload::CohortChildrenDeclared { .. }
        | FactPayload::PopulationCategoryDefined { .. }
        | FactPayload::PopulationConsumptionDefined { .. }
        | FactPayload::PopulationWeightDefined { .. }
        | FactPayload::PopulationDepartureDefined { .. }
        | FactPayload::PopulationDemographyDefined { .. } => state
            .check_population(object)
            .map_err(ZeroObjectError::Population),
        FactPayload::Declared(fact) if is_declared_object(fact) => check_declared(state, fact),
        FactPayload::Declared(fact) if Flight::is_tank_filling(&fact.fact) => {
            state.check_flight(fact, 0, false).map_err(ZeroObjectError::Flight)
        }
        FactPayload::Declared(_) => match Flight::holding_of(object) {
            Some((vessel, Some(station)))
                if state.entities.known().get(&vessel) == Some(&EntityKind::Vessel)
                    && state.entities.known().get(&station) == Some(&EntityKind::Place) =>
            {
                Ok(())
            }
            Some(_) => Err(ZeroObjectError::UnknownHolding),
            None => Err(ZeroObjectError::NotAnObject),
        },
        _ => Err(ZeroObjectError::NotAnObject),
    }
}
