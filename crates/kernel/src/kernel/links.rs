//! What the vessels of the played characters do for each other in flight
//! (`docs/decisions/2026-12-24-equipage-de-joueurs.md`): they know where the others are, one joins
//! another that drifts, and gives it fuel once alongside.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::Kernel;
use crate::fact::{EntityId, Fact, FactPayload};
use crate::flight::{self, Flight, FlightError, VesselState};
use crate::intent::{DepartureRefusal, Intent, IntentBody, IntentRejection, ManualCommand};
use crate::rescue::{REFUEL_REQUESTED, Refuelling};
use crate::rule::DeclaredFact;
use crate::space::SpaceError;
use crate::time::TickDuration;
use crate::{Emitter, SubmitError};

const TICK_MS: i64 = TickDuration::REGION_DEFAULT_MS as i64;

/// How a linked vessel stands towards the one of the reader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkStatus {
    /// At a berth, or waiting for one.
    InPort,
    /// Without thrust: it can be joined.
    Adrift,
    Underway,
    /// On its way to the vessel of the reader.
    Joining,
    /// The reader joined it, and can give it fuel.
    Alongside,
    /// One goes around the other under thrust.
    Circling,
    /// Held together too, but the reader did not join it.
    Joined,
}

impl LinkStatus {
    pub fn key(self) -> &'static str {
        match self {
            LinkStatus::InPort => "in_port",
            LinkStatus::Adrift => "adrift",
            LinkStatus::Underway => "underway",
            LinkStatus::Joining => "joining",
            LinkStatus::Alongside => "alongside",
            LinkStatus::Circling => "circling",
            LinkStatus::Joined => "joined",
        }
    }
}

/// The vessel of another player, around the same central body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VesselLink {
    pub registration: String,
    pub name: String,
    pub distance_m: i64,
    pub status: LinkStatus,
    pub fuel: i64,
    /// What its tank can still take.
    pub room: i64,
}

/// The refuelling in flight of a vessel (`specs/noyau/service-de-depannage.md`, section 3.11).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefuelView {
    /// What it would be, asked now: the price is in thousandths of credit.
    Offered {
        arrives_ms: i64,
        fuel: i64,
        price: i64,
    },
    /// The tanker is on its way.
    Coming {
        name: String,
        arrives_ms: Option<i64>,
    },
    /// It is alongside and fills the tank until then.
    Filling { name: String, until_ms: i64 },
}

/// Why a command of the thrust is refused (specs/noyau/pilotage-auto-manuel.md, section 5).
fn thrust_refused(error: FlightError) -> IntentRejection {
    IntentRejection::SystemControl(match error {
        FlightError::NotFlying => "thrust.not_flying",
        FlightError::BadSetpoint => "thrust.value_out_of_range",
        FlightError::InManoeuvre => "thrust.in_manoeuvre",
        FlightError::NoFeasiblePlan => "autopilot.no_feasible_plan",
        _ => return refused(DepartureRefusal::Refused),
    })
}

fn refused(refusal: DepartureRefusal) -> IntentRejection {
    IntentRejection::Departure(refusal)
}

fn field(id: EntityId) -> Result<i64, IntentRejection> {
    i64::try_from(id.0).map_err(|_| refused(DepartureRefusal::Refused))
}

fn declared<const N: usize>(name: &str, fields: [(&str, i64); N]) -> DeclaredFact {
    DeclaredFact {
        fact: crate::rule::TypeRef {
            name: name.to_string(),
            version: 1,
        },
        fields: fields
            .into_iter()
            .map(|(name, value)| (name.to_string(), value))
            .collect(),
    }
}

impl Kernel {
    /// The central body `vessel` stands around, by its label key.
    fn frame_of(&self, vessel: EntityId) -> Option<&str> {
        let state = self.log.state();
        let place = match self.vessel_state(vessel) {
            Ok(
                VesselState::Moored { station }
                | VesselState::Approaching { station }
                | VesselState::Holding { station },
            ) => station,
            Ok(VesselState::InFlight { origin, .. }) => origin,
            // A vessel in a jump is nowhere.
            Ok(VesselState::Jumping { .. }) | Err(_) => return None,
            Ok(_) => state.flight.drifts_from(vessel)?,
        };
        state
            .space
            .central_designation((place, self.kind_of(place)))
    }

    /// Whether two vessels reach each other by radio: around the same central body.
    fn in_radio_reach(&self, vessel: EntityId, other: EntityId) -> bool {
        self.frame_of(vessel)
            .is_some_and(|frame| self.frame_of(other) == Some(frame))
    }

    /// The name of `other`, when `vessel` hears it by radio.
    pub fn heard_by_radio(&self, vessel: EntityId, other: EntityId) -> Option<&str> {
        self.in_radio_reach(vessel, other)
            .then(|| self.entities().name_of(other))
            .flatten()
    }

    fn link_status(&self, own: EntityId, other: EntityId) -> LinkStatus {
        let joined = |vessel| match self.vessel_state(vessel) {
            Ok(VesselState::Alongside { target }) => target,
            _ => vessel,
        };
        if joined(own) == other {
            return LinkStatus::Alongside;
        }
        if joined(own) == joined(other) {
            return LinkStatus::Joined;
        }
        let around = |vessel, centre| matches!(self.vessel_state(vessel), Ok(VesselState::Circling { target }) if target == centre);
        if around(own, other) || around(other, own) {
            return LinkStatus::Circling;
        }
        match self.vessel_state(other) {
            Ok(VesselState::Moored { .. } | VesselState::Holding { .. }) => LinkStatus::InPort,
            Ok(VesselState::Adrift) => LinkStatus::Adrift,
            Ok(VesselState::InFlight { destination, .. }) if destination == own => {
                LinkStatus::Joining
            }
            _ => LinkStatus::Underway,
        }
    }

    /// The vessels the other players command, as `vessel` knows them; nearest first.
    pub(super) fn links_of(&self, vessel: EntityId, time_ms: i64) -> Vec<VesselLink> {
        let state = self.log.state();
        let around = state.around_flight();
        let Ok(from) = state.flight.position(vessel, time_ms, &around) else {
            return Vec::new();
        };
        let mut links: Vec<VesselLink> = state
            .presence
            .commanded_vessels()
            .filter(|&other| other != vessel && self.in_radio_reach(vessel, other))
            // A mute vessel is known only by those already close to it.
            .filter(|&other| {
                !state.interceptions.is_silent(other)
                    || matches!(
                        self.link_status(vessel, other),
                        LinkStatus::Joining
                            | LinkStatus::Alongside
                            | LinkStatus::Circling
                            | LinkStatus::Joined
                    )
            })
            .filter_map(|other| {
                let at = state.flight.position(other, time_ms, &around).ok()?;
                let engines = state.flight.propulsion(other, time_ms, &around).ok()?;
                let (dx, dy) = (
                    i128::from(at.x_m) - i128::from(from.x_m),
                    i128::from(at.y_m) - i128::from(from.y_m),
                );
                Some(VesselLink {
                    registration: state.radar.registration_of(other)?.into(),
                    name: state.entities.name_of(other)?.into(),
                    distance_m: i64::try_from((dx * dx + dy * dy).isqrt()).ok()?,
                    status: self.link_status(vessel, other),
                    fuel: engines.fuel,
                    room: engines.tank_capacity - engines.fuel,
                })
            })
            .collect();
        links.sort_by(|a, b| (a.distance_m, &a.registration).cmp(&(b.distance_m, &b.registration)));
        links
    }

    /// The vessel at the console of the author, and the one another player commands under this
    /// registration.
    fn linked_pair(
        &self,
        intent: &Intent,
        registration: &str,
    ) -> Result<(EntityId, EntityId), IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let vessel = self
            .viewing_vessel(intent.character)
            .ok_or(refused(DepartureRefusal::NotAtConsole))?;
        let state = self.log.state();
        let target = state
            .presence
            .commanded_vessels()
            .find(|&other| {
                other != vessel && state.radar.registration_of(other) == Some(registration)
            })
            .ok_or(refused(DepartureRefusal::UnknownDestination))?;
        if !self.in_radio_reach(vessel, target) {
            return Err(refused(DepartureRefusal::OutOfReach));
        }
        Ok((vessel, target))
    }

    /// The vessel at the console of the author, and the one to join: any the radar shows with its
    /// registration, or that of another player around the same central body.
    fn pair_to_join(
        &self,
        tick: u64,
        intent: &Intent,
        registration: &str,
    ) -> Result<(EntityId, EntityId), IntentRejection> {
        let linked = self.linked_pair(intent, registration);
        if linked.is_ok() {
            return linked;
        }
        let state = self.log.state();
        let detected = self.viewing_vessel(intent.character).and_then(|vessel| {
            let time_ms = i64::try_from(tick).ok()?.checked_mul(TICK_MS)?;
            let target = state.flight.underway().find(|&other| {
                other != vessel && state.radar.registration_of(other) == Some(registration)
            })?;
            (!state.interceptions.is_silent(target) && self.sees(vessel, target, time_ms, tick))
                .then_some((vessel, target))
        });
        match linked {
            Err(IntentRejection::Departure(
                DepartureRefusal::UnknownDestination | DepartureRefusal::OutOfReach,
            )) => detected.ok_or(refused(DepartureRefusal::NotDetected)),
            refusal => refusal,
        }
    }

    /// Whether the transponder of a vessel is on: pirates never let theirs send.
    pub(super) fn names_itself(&self, vessel: EntityId) -> bool {
        let interceptions = &self.log.state().interceptions;
        !interceptions.is_silent(vessel) && interceptions.band_of(vessel).is_none()
    }

    /// Whether the radar of `vessel` reaches `other`; one that only listens needs its transponder.
    pub(super) fn sees(&self, vessel: EntityId, other: EntityId, time_ms: i64, tick: u64) -> bool {
        let state = self.log.state();
        let blind =
            matches!(state.interceptions.damage(vessel, tick), Some((damage, _)) if damage.radar);
        let around = state.around_flight();
        let position = |of| state.flight.position(of, time_ms, &around).ok();
        !blind
            && (!state.interceptions.is_passive(vessel) || self.names_itself(other))
            && state.flight.is_underway(vessel)
            && position(vessel)
                .zip(position(other))
                .is_some_and(|(from, at)| state.radar.reaches(from, at))
    }

    /// The pilot leaves to join a vessel (specs/noyau/rendez-vous.md, sections 3.4 and 3.4 bis).
    pub(super) fn order_join(
        &mut self,
        tick: u64,
        intent: &Intent,
        registration: &str,
        acceleration: i64,
    ) -> Result<&Fact, IntentRejection> {
        let (vessel, target) = self.pair_to_join(tick, intent, registration)?;
        self.propulsion_works(vessel, tick)?;
        let mut leaves = true;
        match self.vessel_state(vessel) {
            Ok(
                VesselState::Moored { .. }
                | VesselState::Holding { .. }
                | VesselState::Orbiting { .. }
                | VesselState::Adrift,
            ) => {}
            Ok(
                VesselState::InFlight { .. }
                | VesselState::Approaching { .. }
                | VesselState::Circling { .. },
            ) => leaves = false,
            Ok(VesselState::Alongside { target: joined }) if joined != target => {}
            Ok(_) => return Err(refused(DepartureRefusal::InFlight)),
            Err(_) => return Err(refused(DepartureRefusal::Refused)),
        }
        if self.leaves_a_player_ashore(vessel, intent.character) {
            return Err(refused(DepartureRefusal::PlayerAshore));
        }
        let state = self.log.state();
        if state.cargo.ramp_state(vessel) != crate::cargo::RAMP_CLOSED {
            return Err(refused(DepartureRefusal::RampOpen));
        }
        let allowed = state
            .flight
            .acceleration_cap(vessel, &state.cargo)
            .map_err(|_| refused(DepartureRefusal::Refused))?;
        if !(1..=allowed).contains(&acceleration) {
            return Err(refused(DepartureRefusal::BadAcceleration));
        }
        let leaving = declared(
            flight::RENDEZVOUS_PROGRAMMED,
            [
                ("vessel_id", field(vessel)?),
                ("target", field(target)?),
                ("acceleration", acceleration),
                ("pursuit", 1),
            ],
        );
        self.record_between(tick, intent, leaving)?;
        if !leaves {
            return self.intent_fact(intent);
        }
        self.damage_unsecured(tick, vessel)
            .map_err(IntentRejection::Log)?;
        self.store_departed_containers(tick, vessel)
            .map_err(IntentRejection::Log)?;
        self.intent_fact(intent)
    }

    /// The pilot goes around the vessel it joined: `[radius_m, lap_s]`, then the sense
    /// (specs/noyau/rendez-vous.md, section 3.4 ter).
    pub(super) fn order_circle(
        &mut self,
        tick: u64,
        intent: &Intent,
        [radius_m, lap_s]: [i64; 2],
        retrograde: bool,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let vessel = self
            .viewing_vessel(intent.character)
            .ok_or(refused(DepartureRefusal::NotAtConsole))?;
        self.propulsion_works(vessel, tick)?;
        let circling = declared(
            flight::CIRCLING_PROGRAMMED,
            [
                ("vessel_id", field(vessel)?),
                ("radius_m", radius_m),
                ("lap_s", lap_s),
                ("retrograde", i64::from(retrograde)),
            ],
        );
        self.record_between(tick, intent, circling)?;
        self.intent_fact(intent)
    }

    /// The pilot commands the thrust, or gives the flight back to the engine
    /// (specs/noyau/pilotage-auto-manuel.md, section 4).
    pub(super) fn command_thrust(
        &mut self,
        tick: u64,
        intent: &Intent,
        manual: Option<ManualCommand>,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let vessel = self
            .viewing_vessel(intent.character)
            .ok_or(IntentRejection::SystemControl("thrust.not_pilot"))?;
        self.propulsion_works(vessel, tick)?;
        let state = self.log.state();
        let command = match manual {
            Some(manual) => Flight::thrust_command(vessel, manual.setpoint, manual.backward),
            None => state
                .flight
                .auto_command(vessel, &state.around_flight(), tick)
                .map_err(thrust_refused)?,
        };
        let by = (intent.character, intent.intent_id.clone());
        self.record_source_by(tick, Emitter::IntentValidator, command, Some(by))
            .map_err(|error| match error {
                SubmitError::Log(error) => IntentRejection::Log(error),
                SubmitError::Flight(error) => thrust_refused(error),
                _ => refused(DepartureRefusal::Refused),
            })?;
        self.intent_fact(intent)
    }

    /// The pilot gives fuel to the vessel it joined; it is a gift, no bill follows.
    pub(super) fn give_fuel(
        &mut self,
        tick: u64,
        intent: &Intent,
        registration: &str,
        quantity: i64,
    ) -> Result<&Fact, IntentRejection> {
        let (vessel, receiver) = self.linked_pair(intent, registration)?;
        let given = declared(
            flight::FUEL_TRANSFERRED,
            [
                ("vessel_id", field(vessel)?),
                ("receiver", field(receiver)?),
                ("quantity", quantity),
            ],
        );
        self.record_between(tick, intent, given)?;
        self.intent_fact(intent)
    }

    /// The captain asks for a tanker (`specs/noyau/service-de-depannage.md`, section 3.11).
    pub(super) fn request_refuel(
        &mut self,
        tick: u64,
        intent: &Intent,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let vessel = self
            .viewing_vessel(intent.character)
            .ok_or(refused(DepartureRefusal::NotAtConsole))?;
        let state = self.log.state();
        if state.rescue.refuelling(vessel).is_some() {
            return Err(refused(DepartureRefusal::Refuelling));
        }
        if state.flight.joinable(vessel).is_none() {
            return Err(refused(DepartureRefusal::NotInFlight));
        }
        if state.flight.is_full(vessel, tick, &state.around_flight()) {
            return Err(refused(DepartureRefusal::FullTank));
        }
        if state.refuel_quote(vessel, tick).is_none() {
            return Err(refused(DepartureRefusal::NoTanker));
        }
        let asked = declared(REFUEL_REQUESTED, [("vessel_id", field(vessel)?)]);
        self.record_between(tick, intent, asked)?;
        self.intent_fact(intent)
    }

    /// The refuelling under way of a vessel, or the one it may ask for.
    pub(super) fn refuel_of(&self, vessel: EntityId, time_ms: i64) -> Option<RefuelView> {
        let state = self.log.state();
        let named = |rescuer| state.entities.name_of(rescuer).map(String::from);
        match state.rescue.refuelling(vessel) {
            Some(Refuelling::Coming { rescuer }) => Some(RefuelView::Coming {
                name: named(rescuer)?,
                arrives_ms: state.flight.arrives_ms(rescuer),
            }),
            Some(Refuelling::Filling { rescuer, until }) => Some(RefuelView::Filling {
                name: named(rescuer)?,
                until_ms: i64::try_from(until).ok()?.checked_mul(TICK_MS)?,
            }),
            None => {
                let tick = u64::try_from(time_ms.div_euclid(TICK_MS)).ok()?;
                state
                    .refuel_quote(vessel, tick)
                    .map(|quote| RefuelView::Offered {
                        arrives_ms: quote.arrives_ms,
                        fuel: quote.fuel,
                        price: quote.price,
                    })
            }
        }
    }

    fn record_between(
        &mut self,
        tick: u64,
        intent: &Intent,
        fact: DeclaredFact,
    ) -> Result<(), IntentRejection> {
        let by = (intent.character, intent.intent_id.clone());
        self.record_source_by(tick, Emitter::IntentValidator, fact, Some(by))
            .map(drop)
            .map_err(|error| match error {
                super::SubmitError::Log(error) => IntentRejection::Log(error),
                super::SubmitError::Flight(error) => refused(match error {
                    FlightError::TargetNotAdrift => DepartureRefusal::TargetNotAdrift,
                    FlightError::NotAlongside => DepartureRefusal::NotAlongside,
                    FlightError::Awaited => DepartureRefusal::Awaited,
                    FlightError::BadQuantity => DepartureRefusal::BadQuantity,
                    FlightError::EmptyTank => DepartureRefusal::EmptyTank,
                    FlightError::NotAdrift => DepartureRefusal::InFlight,
                    FlightError::FuelTooLow => DepartureRefusal::FuelTooLow,
                    FlightError::BadOrbit => DepartureRefusal::BadOrbit,
                    FlightError::BadAcceleration | FlightError::AccelerationTooHigh => {
                        DepartureRefusal::BadAcceleration
                    }
                    FlightError::Space(SpaceError::DifferentCenter) => DepartureRefusal::OutOfReach,
                    _ => DepartureRefusal::Refused,
                }),
                _ => refused(DepartureRefusal::Refused),
            })
    }

    /// Whether a fact is what an intent between two vessels wrote.
    pub(super) fn records_between(&self, payload: &FactPayload, body: &IntentBody) -> bool {
        let FactPayload::Declared(fact) = payload else {
            return false;
        };
        let value = |name: &str| fact.fields.get(name).copied();
        let registered = |name: &str, registration: &str| {
            value(name)
                .and_then(|id| u64::try_from(id).ok())
                .and_then(|id| self.log.state().radar.registration_of(EntityId(id)))
                == Some(registration)
        };
        match body {
            IntentBody::VesselJoin {
                registration,
                acceleration_mm_s2,
            } => {
                fact.fact.name == flight::RENDEZVOUS_PROGRAMMED
                    && registered("target", registration)
                    && value("acceleration") == Some(*acceleration_mm_s2)
            }
            IntentBody::FuelGive {
                registration,
                quantity,
            } => {
                fact.fact.name == flight::FUEL_TRANSFERRED
                    && registered("receiver", registration)
                    && value("quantity") == Some(*quantity)
            }
            IntentBody::VesselCircle {
                radius_m,
                lap_s,
                retrograde,
            } => {
                fact.fact.name == flight::CIRCLING_PROGRAMMED
                    && value("radius_m") == Some(*radius_m)
                    && value("lap_s") == Some(*lap_s)
                    && value("retrograde") == Some(i64::from(*retrograde))
            }
            IntentBody::ThrustCommand { manual } => {
                fact.fact.name == flight::THRUST_CHANGED
                    && value("setpoint") == manual.map(|manual| manual.setpoint)
                    && value("backward") == manual.map(|manual| i64::from(manual.backward))
            }
            IntentBody::RefuelRequest => fact.fact.name == REFUEL_REQUESTED,
            _ => false,
        }
    }
}
