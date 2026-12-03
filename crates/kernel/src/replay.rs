//! The state of a region rebuilt from its facts, for a reader that follows them one by one
//! (`specs/noyau/carte-tableau-de-bord.md`, TB-I3). It checks and writes nothing.

use serde::Serialize;

use crate::EntityId;
use crate::cargo::{CargoContainer, CargoError};
use crate::fact::Fact;
use crate::flight::{FlightError, FlightProgress, VesselState};
use crate::live::LiveState;
use crate::snapshot::{ApplyError, RegionState};

/// What a kernel knows after the facts applied to it, in the order of its log. Its queries
/// answer as those of the kernel do.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Replay(LiveState);

impl RegionState for Replay {
    fn apply(&mut self, fact: &Fact) -> Result<(), ApplyError> {
        self.0.follow(fact);
        Ok(())
    }
}

impl Replay {
    /// Initial organization and profession of a character, when recorded.
    pub fn initial_affiliation_of(&self, character: EntityId) -> Option<(EntityId, &str)> {
        self.0.entities.initial_affiliation_of(character)
    }

    /// Query: where a vessel stands.
    pub fn vessel_state(&self, vessel: EntityId) -> Result<VesselState, FlightError> {
        self.0.flight.state(vessel, &self.0.around_flight())
    }

    /// Query: the fuel on board at a time of the current state of a vessel.
    pub fn fuel_on_board(&self, vessel: EntityId, time_ms: i64) -> Result<i64, FlightError> {
        self.0.flight.fuel(vessel, time_ms, &self.0.around_flight())
    }

    /// Query: the progress of the flight of a vessel at a time of its current state.
    pub fn flight_progress(
        &self,
        vessel: EntityId,
        time_ms: i64,
    ) -> Result<Option<FlightProgress>, FlightError> {
        self.0
            .flight
            .progress(vessel, time_ms, &self.0.around_flight())
    }

    /// Query: the value of a property for a vessel.
    pub fn vessel_property(&self, vessel: EntityId, property: &str) -> Result<i64, CargoError> {
        self.0.cargo.vessel_property(vessel, property)
    }

    /// Query: the property that bounds the tanks, as the flight convention names it.
    pub fn tank_capacity_property(&self) -> Option<&str> {
        self.0.flight.tank_capacity_property()
    }

    /// Query: the properties that bound a hold, the number of containers then their
    /// capacity, as the cargo convention names them.
    pub fn container_properties(&self) -> (Option<&str>, Option<&str>) {
        (
            self.0.cargo.container_slots_property(),
            self.0.cargo.container_capacity_property(),
        )
    }

    /// Query: a declared cargo container.
    pub fn cargo_container(&self, container: EntityId) -> Option<&CargoContainer> {
        self.0.cargo.container(container)
    }

    /// Query: the containers a component carries, by ascending identifier.
    pub fn containers_in(&self, hold: EntityId) -> impl Iterator<Item = EntityId> {
        self.0.cargo.containers_in(hold)
    }
}
