//! The zero state of a world (`specs/noyau/genese-du-monde-de-depart.md`, section 2, point 4;
//! `docs/decisions/2026-12-03-etat-zero-du-monde.md`): the objects of the starting world enter
//! the live state at tick 0, as one block, without any fact. Each object is described in the
//! form of the fact that would have created it; it passes the structural checks of that fact
//! (identifiers unused, references known, catalogue defined), then changes the state as the fact
//! would have, and nothing is written in the FactLog. A checkpoint then carries the fingerprint.

use alloc::collections::BTreeSet;

use crate::creation::{self, CreationError, DockError, EntityKind};
use crate::fact::{EntityId, FactPayload};
use crate::flight::{Flight, FlightError};
use crate::kernel_snapshot::RetentionError;
use crate::live::LiveState;
use crate::population::PopulationError;
use crate::space::SpaceError;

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
        FactPayload::Declared(fact) if Flight::is_tank_filling(&fact.fact) => {
            state.check_flight(fact, 0).map_err(ZeroObjectError::Flight)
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
