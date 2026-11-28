//! Fuel and flights of the vessels (specs/noyau/vol-et-carburant.md). Fuel is held by the
//! conservation ledger. A flight is computed from the fact that starts it; the engine writes how
//! it ends. Integers only; no value of the world.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};

use serde::Serialize;

use crate::cargo::{Cargo, CargoError};
use crate::catalog::Catalog;
use crate::creation::{Entities, EntityKind};
use crate::fact::{EntityId, Fact, FactPayload};
use crate::ledger::{Ledger, LedgerDirection, LedgerRegistry};
use crate::market::{ComponentFact, as_pairs};
use crate::rule::{DeclaredFact, TypeRef};
use crate::space::{OrbitalPoint, Space, SpaceError};
use crate::time::TickDuration;

const TANK_FILLED: &str = "vessel.tank.filled";
pub(crate) const REFUEL_COMPLETED: &str = "vessel.refuel.completed";
pub(crate) const DESTINATION_PROGRAMMED: &str = "vessel.destination.programmed";
const FLIGHT_ARRIVED: &str = "vessel.flight.arrived";
const FLIGHT_EXHAUSTED: &str = "vessel.flight.exhausted";
pub(crate) const DOCKING_COMPLETED: &str = "vessel.docking.completed";
const VERSION: u32 = 1;

/// The unit of the tanks, the reasons that move fuel and the properties read on a vessel: a
/// convention between the data and the code, the only data identifiers the component names
/// (FL-I7).
const UNIT: &str = "fuel";
const INITIAL_REASON: &str = "fuel.initial";
const REFUEL_REASON: &str = "fuel.refuel";
const BURN_REASON: &str = "fuel.burn";
const MASS: &str = "mass";
const THRUST: &str = "thrust";
const EXHAUST_VELOCITY: &str = "exhaust_velocity";
const FUEL_CAPACITY: &str = "fuel_capacity";
const CONTAINER_CAPACITY: &str = "container_capacity";

const TICK_MS: i64 = TickDuration::REGION_DEFAULT_MS as i64;
/// Fraction bits of the exponential.
const FRACTION: u32 = 62;
const ONE: u128 = 1 << FRACTION;
/// round(ln 2 * 2^62).
const LN_2: u128 = 3_196_577_161_300_663_915;
/// Metres per mm/s^2 and ms^2, doubled: a t^2 / 2.
const HALF_SQUARE_TO_M: i128 = 2_000_000_000;

/// Why a definition, a query or a flight fact was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlightError {
    LimitExists,
    BadLimit,
    UnknownVessel,
    UnitUndefined,
    UnknownReason,
    TankExists,
    BadQuantity,
    NotMoored,
    NotMooredHere,
    LimitUndefined,
    BadAcceleration,
    AccelerationTooHigh,
    UnitMismatch,
    BadTime,
    /// A refusal of the trip estimate or of a place.
    Space(SpaceError),
    /// A refusal of a vessel property.
    Property(CargoError),
    Overflow,
    /// The type definition of the fact lacks a field the component needs.
    MissingField,
}

impl FlightError {
    /// Refusal code of section 3.9.
    pub fn code(self) -> &'static str {
        match self {
            Self::LimitExists => "flight_limit_exists",
            Self::BadLimit => "flight_bad_limit",
            Self::UnknownVessel => "flight_unknown_vessel",
            Self::UnitUndefined => "flight_unit_undefined",
            Self::UnknownReason => "unknown_reason",
            Self::TankExists => "flight_tank_exists",
            Self::BadQuantity => "flight_bad_quantity",
            Self::NotMoored => "flight_not_moored",
            Self::NotMooredHere => "flight_not_moored_here",
            Self::LimitUndefined => "flight_limit_undefined",
            Self::BadAcceleration => "flight_bad_acceleration",
            Self::AccelerationTooHigh => "flight_acceleration_too_high",
            Self::UnitMismatch => "flight_unit_mismatch",
            Self::BadTime => "flight_bad_time",
            Self::Space(error) => error.code(),
            Self::Property(error) => error.code(),
            Self::Overflow => "depassement",
            Self::MissingField => "champs_non_conformes",
        }
    }
}

impl From<SpaceError> for FlightError {
    fn from(error: SpaceError) -> Self {
        Self::Space(error)
    }
}

impl From<CargoError> for FlightError {
    fn from(error: CargoError) -> Self {
        Self::Property(error)
    }
}

/// Where a vessel stands (section 3.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VesselState {
    Moored {
        station: EntityId,
    },
    InFlight {
        origin: EntityId,
        destination: EntityId,
    },
    Approaching {
        station: EntityId,
    },
    Adrift,
}

/// A flight under way: what its departure fixed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Trip {
    /// The programming fact, cause of the end of the flight.
    cause: String,
    origin: EntityId,
    destination: EntityId,
    departure_ms: i64,
    /// Duration of the whole trip, were the tank large enough.
    duration_ms: i64,
    length_m: i64,
    acceleration_mm_s2: i64,
    /// Mass at departure, fuel included.
    mass: i64,
    exhaust_m_s: i64,
    fuel: i64,
    /// The origin at departure and the destination on arrival, as (x, y) in metres.
    from: (i64, i64),
    to: (i64, i64),
    /// When the vessel arrives, or runs dry.
    end_ms: i64,
    runs_dry: bool,
}

/// A vessel without fuel, on a straight line at the speed it had.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
struct Drift {
    dry_ms: i64,
    x_m: i64,
    y_m: i64,
    velocity_x_mm_s: i64,
    velocity_y_mm_s: i64,
}

/// What a vessel that is not moored is doing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
enum Course {
    Flying(Trip),
    /// Arrived, until the engine docks it in the same tick. The arrival fact is the cause.
    Approaching {
        station: EntityId,
        cause: String,
        tick: u64,
    },
    Adrift(Drift),
}

/// What the checks of a flight fact read outside the component.
pub(crate) struct Around<'a> {
    pub(crate) entities: &'a Entities,
    pub(crate) catalog: &'a Catalog,
    pub(crate) cargo: &'a Cargo,
    pub(crate) space: &'a Space,
}

/// The tanks and flights of a region.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Flight {
    max_acceleration_mm_s2: Option<i64>,
    /// `None` until the unit of the tanks is defined.
    ledger: Option<Ledger>,
    /// Vessels whose tank was filled at the start.
    filled: BTreeSet<EntityId>,
    #[serde(serialize_with = "as_pairs")]
    destinations: BTreeMap<EntityId, EntityId>,
    /// Vessels that left their berth.
    #[serde(serialize_with = "as_pairs")]
    courses: BTreeMap<EntityId, Course>,
    /// When each vessel entered its current state; 0 for one that never moved.
    #[serde(serialize_with = "as_pairs")]
    since: BTreeMap<EntityId, i64>,
    /// Index: the tick at which the engine writes the next fact of a vessel.
    #[serde(skip)]
    due: BTreeSet<(u64, EntityId)>,
}

fn field(fact: &DeclaredFact, name: &str) -> Result<i64, FlightError> {
    fact.fields
        .get(name)
        .copied()
        .ok_or(FlightError::MissingField)
}

/// The entity an integer field names; none for a negative number.
fn entity(value: i64) -> Option<EntityId> {
    u64::try_from(value).ok().map(EntityId)
}

fn integer(id: EntityId) -> i64 {
    // An identifier read from a fact field fits.
    i64::try_from(id.0).unwrap_or(i64::MAX)
}

impl Flight {
    /// The unit of the tanks, which the data must define.
    pub const TANK_UNIT: &str = UNIT;
    /// The property that bounds the tanks, by a convention between the data and the code.
    pub const TANK_CAPACITY: &str = FUEL_CAPACITY;

    /// The filling of a tank at the start of the world, to submit as a source fact.
    pub fn tank_filling(vessel: i64, quantity: i64) -> FactPayload {
        let fields = [("vessel_id", vessel), ("quantity", quantity)];
        FactPayload::Declared(DeclaredFact {
            fact: TypeRef {
                name: TANK_FILLED.into(),
                version: VERSION,
            },
            fields: fields
                .into_iter()
                .map(|(name, value)| (String::from(name), value))
                .collect(),
        })
    }

    /// The fact types of the component, which a world with flights must define.
    pub fn fact_types() -> [TypeRef; 6] {
        [
            TANK_FILLED,
            REFUEL_COMPLETED,
            DESTINATION_PROGRAMMED,
            FLIGHT_ARRIVED,
            FLIGHT_EXHAUSTED,
            DOCKING_COMPLETED,
        ]
        .map(|name| TypeRef {
            name: name.into(),
            version: VERSION,
        })
    }

    pub(crate) fn is_flight_type(fact: &TypeRef) -> bool {
        Self::fact_types().iter().any(|t| t.name == fact.name)
    }

    /// A fact only the component writes: it cannot be injected.
    pub(crate) fn is_component_type(fact: &TypeRef) -> bool {
        [FLIGHT_ARRIVED, FLIGHT_EXHAUSTED, DOCKING_COMPLETED].contains(&fact.name.as_str())
    }

    /// The only flight fact a genesis admits.
    pub(crate) fn is_tank_filling(fact: &TypeRef) -> bool {
        fact.name == TANK_FILLED && fact.version == VERSION
    }

    /// A world without flight limit nor fuel unit holds nothing to hash: its snapshot does
    /// not change (FL-I8).
    pub(crate) fn is_unused(&self) -> bool {
        self.max_acceleration_mm_s2.is_none() && self.ledger.is_none()
    }

    /// Whether a flight limit not yet recorded is accepted.
    pub(crate) fn check_definition(&self, payload: &FactPayload) -> Result<(), FlightError> {
        let FactPayload::FlightLimitDefined {
            max_acceleration, ..
        } = payload
        else {
            return Ok(());
        };
        if self.max_acceleration_mm_s2.is_some() {
            return Err(FlightError::LimitExists);
        }
        if *max_acceleration <= 0 {
            return Err(FlightError::BadLimit);
        }
        Ok(())
    }

    /// Whether a source fact of the flight, recorded at `tick`, is accepted.
    pub(crate) fn check(
        &self,
        fact: &DeclaredFact,
        around: &Around,
        tick: u64,
    ) -> Result<(), FlightError> {
        if fact.fact.version != VERSION {
            return Ok(());
        }
        match fact.fact.name.as_str() {
            TANK_FILLED => self.check_filling(fact, around),
            REFUEL_COMPLETED => self.check_refuel(fact, around),
            DESTINATION_PROGRAMMED => self.plan(fact, around, tick, "").map(drop),
            _ => Ok(()),
        }
    }

    fn vessel(value: i64, around: &Around) -> Result<EntityId, FlightError> {
        entity(value)
            .filter(|id| around.entities.known().get(id) == Some(&EntityKind::Vessel))
            .ok_or(FlightError::UnknownVessel)
    }

    /// The vessel, the unit and the reason of a fact that puts fuel in a tank.
    fn filled_vessel(
        &self,
        fact: &DeclaredFact,
        around: &Around,
        reason: &str,
    ) -> Result<EntityId, FlightError> {
        let vessel = Self::vessel(field(fact, "vessel_id")?, around)?;
        if self.ledger.is_none() {
            return Err(FlightError::UnitUndefined);
        }
        if around.catalog.ledger_direction(reason) != Some(LedgerDirection::Creation) {
            return Err(FlightError::UnknownReason);
        }
        Ok(vessel)
    }

    fn check_filling(&self, fact: &DeclaredFact, around: &Around) -> Result<(), FlightError> {
        let vessel = self.filled_vessel(fact, around, INITIAL_REASON)?;
        if self.filled.contains(&vessel) {
            return Err(FlightError::TankExists);
        }
        let quantity = field(fact, "quantity")?;
        self.check_room(vessel, quantity, 0, around)
    }

    fn check_refuel(&self, fact: &DeclaredFact, around: &Around) -> Result<(), FlightError> {
        let vessel = self.filled_vessel(fact, around, REFUEL_REASON)?;
        let berth = around.entities.moored_at(vessel);
        if berth.is_none() || berth != entity(field(fact, "station")?) {
            return Err(FlightError::NotMooredHere);
        }
        let quantity = field(fact, "quantity")?;
        self.check_room(vessel, quantity, 1, around)
    }

    /// Whether a tank can receive `quantity`, at least `least`.
    fn check_room(
        &self,
        vessel: EntityId,
        quantity: i64,
        least: i64,
        around: &Around,
    ) -> Result<(), FlightError> {
        let capacity = around.cargo.vessel_property(vessel, FUEL_CAPACITY)?;
        if quantity < least || quantity > capacity - self.tank(vessel) {
            return Err(FlightError::BadQuantity);
        }
        // The sum of all tanks stays an integer a tank can hold.
        let total = self
            .ledger
            .as_ref()
            .and_then(|ledger| ledger.total(UNIT).ok())
            .unwrap_or(0)
            .checked_add(u128::from(quantity.unsigned_abs()));
        match total {
            Some(total) if total <= u128::from(i64::MAX.unsigned_abs()) => Ok(()),
            _ => Err(FlightError::Overflow),
        }
    }

    /// The mass of a vessel, load and fuel included, and the acceleration its thrust gives
    /// that mass.
    fn thrust_over_mass(
        &self,
        vessel: EntityId,
        around: &Around,
    ) -> Result<(i64, i64), FlightError> {
        let cargo = around.cargo;
        let dry_mass = cargo.vessel_property(vessel, MASS)?;
        let capacity_unit = cargo.property_unit(CONTAINER_CAPACITY);
        if capacity_unit.is_some() && capacity_unit != cargo.property_unit(MASS) {
            return Err(FlightError::UnitMismatch);
        }
        let mass = dry_mass
            .checked_add(cargo.load_of(vessel)?)
            .and_then(|mass| mass.checked_add(self.tank(vessel)))
            .ok_or(FlightError::Overflow)?;
        let thrust = cargo.vessel_property(vessel, THRUST)?;
        // Thrust in newtons over mass in kilograms, in mm/s^2, rounded down.
        let pushed = (i128::from(thrust) * 1_000)
            .checked_div(i128::from(mass))
            .ok_or(FlightError::Overflow)?;
        // An acceleration no integer holds is above any limit.
        Ok((mass, i64::try_from(pushed).unwrap_or(i64::MAX)))
    }

    /// The highest acceleration a vessel can be programmed at as it is (section 3.4).
    pub(crate) fn allowed_acceleration(
        &self,
        vessel: EntityId,
        around: &Around,
    ) -> Result<i64, FlightError> {
        let limit = self
            .max_acceleration_mm_s2
            .ok_or(FlightError::LimitUndefined)?;
        Ok(self.thrust_over_mass(vessel, around)?.1.min(limit))
    }

    /// What the tank of a vessel can still receive.
    pub(crate) fn room(&self, vessel: EntityId, around: &Around) -> Result<i64, FlightError> {
        let capacity = around.cargo.vessel_property(vessel, FUEL_CAPACITY)?;
        Ok(capacity - self.tank(vessel))
    }

    /// What a programming fact does: the flight it starts, none for a vessel without fuel,
    /// which only keeps its destination.
    fn plan(
        &self,
        fact: &DeclaredFact,
        around: &Around,
        tick: u64,
        cause: &str,
    ) -> Result<Option<Trip>, FlightError> {
        let vessel = Self::vessel(field(fact, "vessel_id")?, around)?;
        if around.catalog.ledger_direction(BURN_REASON) != Some(LedgerDirection::Destruction) {
            return Err(FlightError::UnknownReason);
        }
        let berth = match self.courses.get(&vessel) {
            None => Some(
                around
                    .entities
                    .moored_at(vessel)
                    .ok_or(FlightError::NotMoored)?,
            ),
            Some(Course::Adrift(_)) => None,
            Some(_) => return Err(FlightError::NotMoored),
        };
        let limit = self
            .max_acceleration_mm_s2
            .ok_or(FlightError::LimitUndefined)?;
        let acceleration = field(fact, "acceleration")?;
        if acceleration <= 0 {
            return Err(FlightError::BadAcceleration);
        }
        let (mass, pushed) = self.thrust_over_mass(vessel, around)?;
        if acceleration > pushed.min(limit) {
            return Err(FlightError::AccelerationTooHigh);
        }
        let fuel = self.tank(vessel);
        let exhaust_m_s = around.cargo.vessel_property(vessel, EXHAUST_VELOCITY)?;
        let destination = entity(field(fact, "destination")?)
            .ok_or(FlightError::Space(SpaceError::UnknownPlace))?;
        let place = |id: EntityId| (id, around.entities.known().get(&id).copied());
        let departure_ms = i64::try_from(tick)
            .ok()
            .and_then(|tick| tick.checked_mul(TICK_MS))
            .ok_or(FlightError::Overflow)?;
        let Some(origin) = berth else {
            // Adrift: no origin, so no trip to estimate.
            around.space.position(place(destination), departure_ms)?;
            return Ok(None);
        };
        let estimate = around.space.estimate(
            place(origin),
            place(destination),
            departure_ms,
            acceleration,
        )?;
        if fuel == 0 {
            return Ok(None);
        }
        let from = around.space.position(place(origin), departure_ms)?;
        let to = around
            .space
            .position(place(destination), estimate.arrival_ms)?;
        let burn = Burn {
            mass,
            acceleration_mm_s2: acceleration,
            exhaust_m_s,
        };
        let runs_dry = burn.exceeds(estimate.duration_ms, fuel)?;
        let flown_ms = if runs_dry {
            burn.dry_after(estimate.duration_ms, fuel)?
        } else {
            estimate.duration_ms
        };
        let trip = Trip {
            cause: cause.to_string(),
            origin,
            destination,
            departure_ms,
            duration_ms: estimate.duration_ms,
            length_m: estimate.length_m,
            acceleration_mm_s2: acceleration,
            mass,
            exhaust_m_s,
            fuel,
            from: (from.x_m, from.y_m),
            to: (to.x_m, to.y_m),
            end_ms: departure_ms
                .checked_add(flown_ms)
                .ok_or(FlightError::Overflow)?,
            runs_dry,
        };
        // What the engine will write at the end is computed now: a result out of an integer
        // refuses the programming, never the deadline.
        if runs_dry {
            trip.at(trip.end_ms)?;
        }
        trip.burned(trip.end_ms)?;
        Ok(Some(trip))
    }

    /// Takes into account a recorded fact. Returns the berth it changes: the vessel and where
    /// it is now moored, `None` when it leaves.
    pub(crate) fn follow(
        &mut self,
        fact: &Fact,
        around: &Around,
    ) -> Option<(EntityId, Option<EntityId>)> {
        match fact.payload() {
            FactPayload::FlightLimitDefined {
                max_acceleration, ..
            } => self.max_acceleration_mm_s2 = Some(*max_acceleration),
            FactPayload::LedgerUnitDefined { unit, .. } if unit == UNIT => {
                let registry = [INITIAL_REASON, REFUEL_REASON, BURN_REASON]
                    .into_iter()
                    .fold(LedgerRegistry::new(), LedgerRegistry::with_reason);
                // A granularity of 1 is never refused.
                self.ledger = registry.with_unit(UNIT, 1).ok().map(Ledger::new);
            }
            FactPayload::Declared(declared) if declared.fact.version == VERSION => {
                return self.follow_flight(fact, declared, around);
            }
            _ => {}
        }
        None
    }

    /// Takes into account a recorded flight fact, which was accepted or written by the
    /// component: it names what it needs, and the ledger cannot refuse it.
    fn follow_flight(
        &mut self,
        fact: &Fact,
        declared: &DeclaredFact,
        around: &Around,
    ) -> Option<(EntityId, Option<EntityId>)> {
        if !Self::is_flight_type(&declared.fact) {
            return None;
        }
        let read = |name| field(declared, name).ok();
        let vessel = read("vessel_id").and_then(entity)?;
        let tick = fact.tick();
        match declared.fact.name.as_str() {
            TANK_FILLED => {
                self.filled.insert(vessel);
                self.create(vessel, read("quantity")?, INITIAL_REASON);
            }
            REFUEL_COMPLETED => self.create(vessel, read("quantity")?, REFUEL_REASON),
            DESTINATION_PROGRAMMED => {
                let trip = self.plan(declared, around, tick, fact.id()).ok()?;
                let destination = read("destination").and_then(entity)?;
                self.destinations.insert(vessel, destination);
                let trip = trip?;
                // The end is written at the first tick that reaches it, after the departure's.
                let reached = u64::try_from((trip.end_ms - 1).div_euclid(TICK_MS) + 1).ok()?;
                self.due
                    .insert((reached.max(tick.saturating_add(1)), vessel));
                self.since.insert(vessel, trip.departure_ms);
                self.courses.insert(vessel, Course::Flying(trip));
                return Some((vessel, None));
            }
            FLIGHT_ARRIVED => {
                self.destroy(vessel, read("burned")?);
                let Some(Course::Flying(trip)) = self.courses.get(&vessel) else {
                    return None;
                };
                let approach = Course::Approaching {
                    station: trip.destination,
                    cause: fact.id().to_string(),
                    tick,
                };
                self.courses.insert(vessel, approach);
                self.destinations.remove(&vessel);
                self.since.insert(vessel, read("arrived_at")?);
            }
            FLIGHT_EXHAUSTED => {
                self.destroy(vessel, read("burned")?);
                let drift = Drift {
                    dry_ms: read("dry_at")?,
                    x_m: read("x")?,
                    y_m: read("y")?,
                    velocity_x_mm_s: read("velocity_x")?,
                    velocity_y_mm_s: read("velocity_y")?,
                };
                self.due.retain(|&(_, due)| due != vessel);
                self.since.insert(vessel, drift.dry_ms);
                self.courses.insert(vessel, Course::Adrift(drift));
            }
            DOCKING_COMPLETED => {
                let station = read("station").and_then(entity)?;
                self.due.retain(|&(_, due)| due != vessel);
                let docked_ms = i64::try_from(tick).ok()?.checked_mul(TICK_MS)?;
                self.since.insert(vessel, docked_ms);
                self.courses.remove(&vessel);
                return Some((vessel, Some(station)));
            }
            _ => {}
        }
        None
    }

    fn create(&mut self, vessel: EntityId, quantity: i64, reason: &str) {
        let quantity = quantity.unsigned_abs();
        if let Some(ledger) = self.ledger.as_mut()
            && quantity > 0
        {
            ledger
                .create(UNIT, vessel, quantity, reason)
                .expect("only accepted facts are recorded");
        }
    }

    fn destroy(&mut self, vessel: EntityId, quantity: i64) {
        let quantity = quantity.unsigned_abs();
        if let Some(ledger) = self.ledger.as_mut()
            && quantity > 0
        {
            ledger
                .destroy(UNIT, vessel, quantity, BURN_REASON)
                .expect("a flight burns no more than its tank");
        }
    }

    /// What the tank holds according to the recorded facts.
    fn tank(&self, vessel: EntityId) -> i64 {
        let held = self
            .ledger
            .as_ref()
            .map_or(0, |ledger| ledger.balance(UNIT, vessel));
        // No tank exceeds the sum of the fillings, which fits.
        i64::try_from(held).unwrap_or(i64::MAX)
    }

    /// The next fact the engine owes a vessel at `tick` or before: how its flight ends, or
    /// its docking. By tick, then by vessel.
    pub(crate) fn next_due(&self, tick: u64) -> Option<ComponentFact> {
        let (at, vessel) = self.due.first().copied().filter(|&(at, _)| at <= tick)?;
        let owed = self.owed(at, vessel);
        Some(owed.expect("a programmed flight was computed up to its end"))
    }

    fn owed(&self, tick: u64, vessel: EntityId) -> Result<ComponentFact, FlightError> {
        let id = integer(vessel);
        let (name, cause, fields) = match self.courses.get(&vessel) {
            Some(Course::Flying(trip)) if trip.runs_dry => {
                let (point, velocity) = trip.at(trip.end_ms)?;
                let fields = alloc::vec![
                    ("vessel_id", id),
                    ("dry_at", trip.end_ms),
                    ("burned", trip.fuel),
                    ("x", point.x_m),
                    ("y", point.y_m),
                    ("velocity_x", velocity.0),
                    ("velocity_y", velocity.1),
                ];
                (FLIGHT_EXHAUSTED, &trip.cause, fields)
            }
            Some(Course::Flying(trip)) => {
                let fields = alloc::vec![
                    ("vessel_id", id),
                    ("station", integer(trip.destination)),
                    ("arrived_at", trip.end_ms),
                    ("burned", trip.burned(trip.end_ms)?),
                ];
                (FLIGHT_ARRIVED, &trip.cause, fields)
            }
            Some(Course::Approaching { station, cause, .. }) => {
                let fields = alloc::vec![("vessel_id", id), ("station", integer(*station))];
                (DOCKING_COMPLETED, cause, fields)
            }
            // Only a flight and an approach are due.
            _ => return Err(FlightError::NotMoored),
        };
        let fields = fields
            .into_iter()
            .map(|(name, value)| (String::from(name), value))
            .collect();
        Ok(ComponentFact {
            tick,
            cause: cause.clone(),
            fact: DeclaredFact {
                fact: TypeRef {
                    name: name.into(),
                    version: VERSION,
                },
                fields,
            },
        })
    }

    pub(crate) fn state(
        &self,
        vessel: EntityId,
        around: &Around,
    ) -> Result<VesselState, FlightError> {
        let vessel = Self::vessel(integer(vessel), around)?;
        Ok(match self.courses.get(&vessel) {
            Some(Course::Flying(trip)) => VesselState::InFlight {
                origin: trip.origin,
                destination: trip.destination,
            },
            Some(Course::Approaching { station, .. }) => {
                VesselState::Approaching { station: *station }
            }
            Some(Course::Adrift(_)) => VesselState::Adrift,
            None => VesselState::Moored {
                station: around
                    .entities
                    .moored_at(vessel)
                    .ok_or(FlightError::NotMoored)?,
            },
        })
    }

    pub(crate) fn destination(
        &self,
        vessel: EntityId,
        around: &Around,
    ) -> Result<Option<EntityId>, FlightError> {
        let vessel = Self::vessel(integer(vessel), around)?;
        Ok(self.destinations.get(&vessel).copied())
    }

    /// A vessel at a time it can be asked about: not before it entered its current state.
    fn asked(
        &self,
        vessel: EntityId,
        time_ms: i64,
        around: &Around,
    ) -> Result<EntityId, FlightError> {
        let vessel = Self::vessel(integer(vessel), around)?;
        if time_ms < self.since.get(&vessel).copied().unwrap_or(0) {
            return Err(FlightError::BadTime);
        }
        Ok(vessel)
    }

    /// Fuel on board at `time_ms`.
    pub(crate) fn fuel(
        &self,
        vessel: EntityId,
        time_ms: i64,
        around: &Around,
    ) -> Result<i64, FlightError> {
        let vessel = self.asked(vessel, time_ms, around)?;
        Ok(match self.courses.get(&vessel) {
            Some(Course::Flying(trip)) => {
                self.tank(vessel) - trip.burned(time_ms.min(trip.end_ms))?
            }
            _ => self.tank(vessel),
        })
    }

    /// Where a vessel stands at `time_ms`, in the common plane.
    pub(crate) fn position(
        &self,
        vessel: EntityId,
        time_ms: i64,
        around: &Around,
    ) -> Result<OrbitalPoint, FlightError> {
        let vessel = self.asked(vessel, time_ms, around)?;
        let station = match self.courses.get(&vessel) {
            Some(Course::Flying(trip)) => return Ok(trip.at(time_ms.min(trip.end_ms))?.0),
            Some(Course::Adrift(drift)) => return drift.at(time_ms),
            Some(Course::Approaching { station, .. }) => *station,
            None => around
                .entities
                .moored_at(vessel)
                .ok_or(FlightError::NotMoored)?,
        };
        let place = (station, around.entities.known().get(&station).copied());
        Ok(around.space.position(place, time_ms)?)
    }
}

/// The consumption of a flight under constant acceleration.
struct Burn {
    mass: i64,
    acceleration_mm_s2: i64,
    exhaust_m_s: i64,
}

impl Burn {
    /// mass * (1 - exp(-a t / (v * 10^6))), in units of 2^-62 kilogram.
    fn exact(&self, flown_ms: i64) -> Result<u128, FlightError> {
        let product = u128::from(self.acceleration_mm_s2.unsigned_abs())
            * u128::from(flown_ms.unsigned_abs());
        let divisor = u128::from(self.exhaust_m_s.unsigned_abs()) * 1_000_000;
        let whole = product.checked_div(divisor).ok_or(FlightError::Overflow)?;
        let share = if whole >= 64 {
            // exp(-64) is below the precision kept.
            ONE
        } else {
            let rest = (product % divisor)
                .checked_mul(ONE)
                .ok_or(FlightError::Overflow)?
                / divisor;
            ONE - exp_minus(whole * ONE + rest)
        };
        Ok(u128::from(self.mass.unsigned_abs()) * share)
    }

    fn exceeds(&self, flown_ms: i64, fuel: i64) -> Result<bool, FlightError> {
        Ok(self.exact(flown_ms)? > u128::from(fuel.unsigned_abs()) * ONE)
    }

    /// The first millisecond at which a positive `fuel` is burned, within a flight that burns
    /// more than it.
    fn dry_after(&self, duration_ms: i64, fuel: i64) -> Result<i64, FlightError> {
        let wanted = u128::from(fuel.unsigned_abs()) * ONE;
        let (mut before, mut reached) = (0, duration_ms);
        while reached - before > 1 {
            let middle = before + (reached - before) / 2;
            if self.exact(middle)? >= wanted {
                reached = middle;
            } else {
                before = middle;
            }
        }
        Ok(reached)
    }
}

/// exp(-x), x and the result in units of 2^-62.
fn exp_minus(x: u128) -> u128 {
    let halvings = x / LN_2;
    let rest = x % LN_2;
    let mut term = ONE;
    let (mut added, mut removed) = (0u128, 0u128);
    let mut order: u128 = 0;
    // Below ln 2 each term is smaller than the one before: it reaches 0.
    while term != 0 {
        if order.is_multiple_of(2) {
            added += term;
        } else {
            removed += term;
        }
        order += 1;
        term = ((term * rest) >> FRACTION) / order;
    }
    let value = added - removed;
    if halvings >= 128 {
        0
    } else {
        value >> halvings
    }
}

impl Trip {
    /// Whole kilograms burned at a time of the flight, rounded up, within the tank.
    fn burned(&self, time_ms: i64) -> Result<i64, FlightError> {
        if self.runs_dry && time_ms >= self.end_ms {
            return Ok(self.fuel);
        }
        let burn = Burn {
            mass: self.mass,
            acceleration_mm_s2: self.acceleration_mm_s2,
            exhaust_m_s: self.exhaust_m_s,
        };
        let kilograms = burn.exact(time_ms - self.departure_ms)?.div_ceil(ONE);
        Ok(i64::try_from(kilograms)
            .map_err(|_| FlightError::Overflow)?
            .min(self.fuel))
    }

    /// Position, and velocity as (x, y) in mm/s, at a time of the flight (section 3.6).
    fn at(&self, time_ms: i64) -> Result<(OrbitalPoint, (i64, i64)), FlightError> {
        let flown = i128::from(time_ms - self.departure_ms);
        let duration = i128::from(self.duration_ms);
        let acceleration = i128::from(self.acceleration_mm_s2);
        let length = i128::from(self.length_m);
        let left = (duration - flown).max(0);
        // Thrust in the first half, braking in the second.
        let along = |span: i128| {
            span.checked_mul(span)
                .and_then(|square| square.checked_mul(acceleration))
                .map(|product| product / HALF_SQUARE_TO_M)
                .ok_or(FlightError::Overflow)
        };
        let travelled = if flown * 2 <= duration {
            along(flown)?
        } else {
            length - along(left)?
        }
        .clamp(0, length);
        let speed = acceleration * flown.min(left) / 1_000;
        let dx = i128::from(self.to.0) - i128::from(self.from.0);
        let dy = i128::from(self.to.1) - i128::from(self.from.1);
        let span = dx
            .checked_mul(dx)
            .zip(dy.checked_mul(dy))
            .and_then(|(x, y)| x.checked_add(y))
            .ok_or(FlightError::Overflow)?
            .isqrt();
        let narrow = |value: i128| i64::try_from(value).map_err(|_| FlightError::Overflow);
        let place = |start: i64, delta: i128| {
            let offset = (delta * travelled).checked_div(length).unwrap_or(0);
            narrow(i128::from(start) + offset)
        };
        let component = |delta: i128| narrow((speed * delta).checked_div(span).unwrap_or(0));
        Ok((
            OrbitalPoint {
                x_m: place(self.from.0, dx)?,
                y_m: place(self.from.1, dy)?,
            },
            (component(dx)?, component(dy)?),
        ))
    }
}

impl Drift {
    fn at(&self, time_ms: i64) -> Result<OrbitalPoint, FlightError> {
        let elapsed = i128::from(time_ms - self.dry_ms);
        // mm/s times ms is a micrometre.
        let place = |start: i64, velocity: i64| {
            let metres = i128::from(start) + i128::from(velocity) * elapsed / 1_000_000;
            i64::try_from(metres).map_err(|_| FlightError::Overflow)
        };
        Ok(OrbitalPoint {
            x_m: place(self.x_m, self.velocity_x_mm_s)?,
            y_m: place(self.y_m, self.velocity_y_mm_s)?,
        })
    }
}
