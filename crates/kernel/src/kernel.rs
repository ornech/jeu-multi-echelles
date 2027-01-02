//! Entry point of the kernel: records facts of the world; a robot reacts to
//! them by its protocol (`docs/decisions/2026-11-22-consignation-reactive-du-robot.md`).

mod arrivals;
mod contact;
mod crew_guests;
mod doors;
mod links;

pub use arrivals::ArrivalError;
pub use crew_guests::{InvitationView, PortPlayer};
pub use links::{LinkStatus, RefuelView, VesselLink};

use alloc::borrow::ToOwned;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use crate::cargo::{Cargo, CargoContainer, CargoError};
use crate::catalog::{self, BOOTSTRAP_REASON, Catalog, DefinitionError};
use crate::creation::{self, CreationError, Entities, EntityKind};
use crate::credit::{Credit, CreditError, Debt};
use crate::crew_order::CrewState;
use crate::customs::{Customs, Offence};
use crate::delivery::{
    AutonomousCandidate, AutonomousDraftInput, ContractStatus, DeliveryContracts, DeliveryError,
    InspectionResult, InspectionState, Manifest,
};
use crate::distress::{DistressCall, DistressError};
use crate::entry::{self, EntryError};
use crate::fact::{
    CrewOrderEnd, CrewOrderKind, EntityId, EntryContent, Fact, FactPayload, MessageParams, Producer,
};
use crate::fact_log::{FactLog, FactLogError};
use crate::flight::{
    self, Flight, FlightError, FlightProgress, JumpOrder, OrbitOrder, VesselState,
};
use crate::industry::{Industry, IndustryError};
use crate::intent::{self, CrewCommand, DepartureRefusal, Intent, IntentBody, IntentRejection};
use crate::interception::{
    AftermathView, Damage, InspectionView, InterceptionDue, InterceptionPolicy, InterceptionView,
    Interceptions, Outcome,
};
use crate::journal::Hash;
use crate::kernel_snapshot::{Deletion, KernelSnapshot, RetentionError, VerifiedSnapshot};
use crate::ledger::LedgerRegistry;
use crate::live::{CreditRefusal, LiveLog};
use crate::market::{ComponentFact, Market, MarketError};
use crate::pilot::{
    PilotCircle, PilotContainer, PilotDestination, PilotEstablishment, PilotFlight, PilotImage,
    PilotJump, PilotOrbit, PilotVessel, PilotView, PropulsionEngineView, PropulsionLevelView,
};
use crate::population::{Population, PopulationError};
use crate::port_incident::{Gravity, PortPolice, Struck};
use crate::presence::{Presence, RoomOf};
use crate::protocol::ParamSource;
use crate::query::{
    self, LogbookView, MacroscopicProjection, PositionView, QueryRefusal, VesselView,
};
use crate::quest::{Openings, QuestDue, QuestRequest, QuestReward, QuestStage, Quests, Smuggled};
use crate::radar::{RadarImage, Seen};
use crate::relation::{RelationError, Relations};
use crate::rescue::{Rescue, RescueError};
use crate::rng::{Context, ContextKind, DrawKey, DrawType, bounded};
use crate::route::GroundKinematicProfile;
use crate::routine::RoutineAt;
#[cfg(feature = "test-support")]
use crate::rule::TypeRef;
use crate::rule::{
    AdmissionCause, AdmissionError, AdmissionNotice, DeclaredFact, Emitter, EvalError,
    FactTypeDefinition, RuleDefinition, admit,
};
use crate::space::{ObstacleName, OrbitalPoint, SpaceError, TravelEstimate};
use crate::speech::{self, Line, Occasion, SpeechMemory, Utterance};
use crate::supply::{Supply, SupplyError};
use crate::time::TickDuration;
use crate::zero_state::{self, ZeroStateError};
use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::collections::VecDeque;

/// Why a write produced no fact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SubmitError {
    /// This fact type is not emitted by the world engine (`x-emitters`).
    EmitterNotAllowed,
    /// The fact log refused the write (for example a tick going backwards).
    Log(FactLogError),
    /// A creation fact was refused by the validator.
    Creation(CreationError),
    /// A logbook entry was refused by the validator (MCD-19).
    Entry(EntryError),
    /// A definition fact of the catalogue was refused by the validator.
    Definition(DefinitionError),
    /// A batch of fact types and rules was refused: nothing of it is recorded.
    Admission(AdmissionError),
    /// The fact type, in this version, has no recorded definition.
    UndefinedFactType,
    /// The fields of the fact are not exactly those of its type definition.
    FieldsMismatch,
    /// The station market refused the fact.
    Market(MarketError),
    /// The industrial component refused the fact.
    Industry(IndustryError),
    /// The population refused the fact.
    Population(PopulationError),
    /// The attachment of a place to a body was refused.
    Space(SpaceError),
    /// The cargo component refused the fact.
    Cargo(CargoError),
    /// The credit component refused the fact.
    Credit(CreditError),
    /// The flight component refused the fact.
    Flight(FlightError),
    /// The supply component refused the fact.
    Supply(SupplyError),
    /// The distress component refused the fact.
    Distress(DistressError),
    /// The rescue component refused the fact.
    Rescue(RescueError),
    /// The organization relation component refused the fact.
    Relation(RelationError),
    /// The requested materialization does not name a place.
    PlaceUnknown,
    /// A place keeps its first materialized plan forever.
    PlaceAlreadyMaterialized,
}

/// A recorded source fact, and what failed on it, on the facts it led to, and on the
/// deadlines reached since the last report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Injection {
    pub fact_id: String,
    pub errors: Vec<EvalError>,
    pub refusals: Vec<MarketError>,
}

/// What failed while facts led to other facts: rules, and facts of rules the market refused.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reactions {
    pub errors: Vec<EvalError>,
    pub refusals: Vec<MarketError>,
}

/// Why a genesis was refused. `index` is the position of the fact in the
/// list given to [`Kernel::from_genesis`]; no text (A12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GenesisError {
    /// The log already holds facts: a genesis only starts an empty log.
    LogNotEmpty,
    /// The fact is of no family a genesis admits: definition, creation, fact type, rule,
    /// market line declaration, population declaration, place attachment or container
    /// declaration.
    NotAGenesisFact { index: usize },
    /// A creation reason is defined with a reason other than the bootstrap one.
    ReasonNotBootstrap { index: usize },
    /// The fact carries a creation reason that the catalogue does not admit
    /// for a genesis (or that it does not define).
    ReasonNotAdmitted { index: usize },
    /// A definition fact was refused by the validator.
    Definition {
        index: usize,
        cause: DefinitionError,
    },
    /// A creation fact was refused by the validator.
    Creation { index: usize, cause: CreationError },
    /// A batch of types and rules (`index`: its first fact), a market line, a population
    /// declaration, a place attachment or a container was refused.
    Submission { index: usize, cause: SubmitError },
}

impl GenesisError {
    /// Code of the refusals `specs/noyau/marche-au-lancement.md`, the market, the
    /// population, the orbital positions and the cargo name.
    pub fn code(&self) -> Option<&'static str> {
        match self {
            Self::Definition {
                cause: DefinitionError::LedgerReasonExists,
                ..
            } => Some("ledger_reason_exists"),
            Self::Definition {
                cause: DefinitionError::GoodExists,
                ..
            } => Some("market_good_exists"),
            Self::Definition {
                cause: DefinitionError::UnknownReason,
                ..
            } => Some("unknown_reason"),
            Self::Definition {
                cause: DefinitionError::RetentionBadDuration,
                ..
            } => Some("retention_bad_duration"),
            Self::Definition {
                cause: DefinitionError::RetentionDurationExists,
                ..
            } => Some("retention_duration_exists"),
            Self::Definition {
                cause: DefinitionError::RetentionKindExists,
                ..
            } => Some("retention_kind_exists"),
            Self::Definition {
                cause: DefinitionError::RetentionUnknownType,
                ..
            } => Some("retention_unknown_type"),
            Self::Definition {
                cause: DefinitionError::CategoryAbsent,
                ..
            } => Some("vessel_class_category_absent"),
            Self::Definition {
                cause: DefinitionError::PresetSlotsExceeded,
                ..
            } => Some("vessel_preset_slots_exceeded"),
            Self::Definition {
                cause: DefinitionError::PresetCategoryAbsent,
                ..
            } => Some("vessel_preset_category_absent"),
            Self::Definition {
                cause: DefinitionError::PresetPlacesExceeded,
                ..
            } => Some("vessel_preset_places_exceeded"),
            Self::Creation {
                cause: CreationError::SlotsExceeded,
                ..
            } => Some("vessel_slots_exceeded"),
            Self::Creation {
                cause: CreationError::PlacesExceeded,
                ..
            } => Some("vessel_places_exceeded"),
            Self::Definition {
                cause: DefinitionError::Space(error),
                ..
            }
            | Self::Submission {
                cause: SubmitError::Space(error),
                ..
            } => Some(error.code()),
            Self::Definition {
                cause: DefinitionError::Cargo(error),
                ..
            }
            | Self::Submission {
                cause: SubmitError::Cargo(error),
                ..
            } => Some(error.code()),
            Self::Definition {
                cause: DefinitionError::Credit(error),
                ..
            }
            | Self::Submission {
                cause: SubmitError::Credit(error),
                ..
            } => Some(error.code()),
            Self::Definition {
                cause: DefinitionError::Flight(error),
                ..
            }
            | Self::Submission {
                cause: SubmitError::Flight(error),
                ..
            } => Some(error.code()),
            Self::Submission {
                cause: SubmitError::Supply(error),
                ..
            } => Some(error.code()),
            Self::Definition {
                cause: DefinitionError::Distress(error),
                ..
            }
            | Self::Submission {
                cause: SubmitError::Distress(error),
                ..
            } => Some(error.code()),
            Self::Definition {
                cause: DefinitionError::Rescue(error),
                ..
            }
            | Self::Submission {
                cause: SubmitError::Rescue(error),
                ..
            } => Some(error.code()),
            Self::Submission {
                cause: SubmitError::Market(error),
                ..
            } => Some(error.code()),
            Self::Definition {
                cause: DefinitionError::Population(error),
                ..
            }
            | Self::Submission {
                cause: SubmitError::Population(error),
                ..
            } => Some(error.code()),
            _ => None,
        }
    }
}

/// Result of [`Kernel::intent_status`].
#[derive(Debug)]
pub enum IntentStatus<'a> {
    /// No fact of the log was produced by this identifier.
    Unknown,
    /// A fact was produced by this identifier, with the same content.
    Same(&'a Fact),
    /// A fact was produced by this identifier, with another content.
    Different(&'a Fact),
}

/// A run of fact types and rules of a genesis, admitted together.
#[derive(Default)]
struct Batch {
    /// Position of its first fact; `None` while the run is empty.
    first: Option<usize>,
    types: Vec<FactTypeDefinition>,
    rules: Vec<RuleDefinition>,
}

/// Fact log of one region, what it gives, and the robots that react to its facts.
#[derive(Clone, Debug)]
pub struct Kernel {
    log: LiveLog,
    /// Failures not yet reported to a caller.
    unreported: Reactions,
    /// The last tick the world was advanced to: the tick of the derived readings.
    reached: u64,
    /// The instant of the world given to `advance_interactive_to` since the last `advance_to`.
    instant_ms: Option<i64>,
    /// Time scale of the last advance, used to turn real durations into ticks (not a fact).
    door_clock: (u64, u64),
}

/// Why a jump is refused, for the pilot (specs/noyau/saut-et-emergence.md, rule 1).
fn jump_refusal(error: &FlightError) -> DepartureRefusal {
    match error {
        FlightError::TooClose => DepartureRefusal::TooClose,
        FlightError::UnsafeEmergence => DepartureRefusal::UnsafeEmergence,
        FlightError::TooFast => DepartureRefusal::TooFast,
        FlightError::ReserveTooLow => DepartureRefusal::ReserveTooLow,
        FlightError::FuelTooLow => DepartureRefusal::FuelTooLow,
        FlightError::Awaited => DepartureRefusal::Awaited,
        FlightError::NotAdrift => DepartureRefusal::InFlight,
        FlightError::NotMoored => DepartureRefusal::SamePlace,
        FlightError::Space(SpaceError::DifferentCenter) => DepartureRefusal::OutOfReach,
        FlightError::BadOrbit => DepartureRefusal::BadOrbit,
        _ => DepartureRefusal::Refused,
    }
}

/// Why a counter of a port serves nothing: each trade words it with its own refusal keys.
enum CounterRefusal {
    NotPresent,
    Unavailable,
    InsufficientFunds,
    Log(FactLogError),
}

fn shipyard_refusal(refusal: CounterRefusal) -> IntentRejection {
    match refusal {
        CounterRefusal::NotPresent => IntentRejection::Shipyard("shipyard.not_present"),
        CounterRefusal::Unavailable => IntentRejection::Shipyard("shipyard.unavailable"),
        CounterRefusal::InsufficientFunds => {
            IntentRejection::Shipyard("shipyard.insufficient_funds")
        }
        CounterRefusal::Log(error) => IntentRejection::Log(error),
    }
}

/// The rules of the characters and of the conflict a zero state comes with; each is absent from
/// a world that does without it.
#[derive(Clone, Debug, Default)]
pub struct Policies {
    pub crew_max_hp: Option<core::num::NonZeroU32>,
    pub needs: Option<crate::needs::NeedsPolicy>,
    pub interception: Option<InterceptionPolicy>,
    pub reputation: Option<crate::reputation::ReputationPolicy>,
    pub guests: Option<crate::crew_guest::GuestPolicy>,
    pub customs: Option<crate::customs::CustomsPolicy>,
}

impl Kernel {
    pub fn new(region: &str) -> Self {
        Kernel {
            log: LiveLog::new(region),
            unreported: Reactions::default(),
            reached: 0,
            instant_ms: None,
            door_clock: (0, 0),
        }
    }

    /// Applies a local, non-world navigation profile to future route calculations.
    pub fn set_ground_profile(
        &mut self,
        id: String,
        clearance_percent: i128,
        profile: GroundKinematicProfile,
    ) {
        self.log
            .state_mut()
            .space
            .set_ground_profile(id, clearance_percent, profile);
    }

    /// Applies a non-persistent departure experiment to this in-memory kernel clone.
    pub fn set_departure_calibration(
        &mut self,
        calibration: Option<crate::route::DepartureCalibration>,
    ) {
        self.log
            .state_mut()
            .space
            .set_departure_calibration(calibration);
    }

    /// Diagnostic recovery on an isolated local save, before the server starts advancing.
    pub fn reschedule_overdue_flights(&mut self, reached: u64) -> Vec<(u64, u64, u64, u64)> {
        self.log.state_mut().flight.reschedule_overdue(reached)
    }

    /// Test support: a new kernel whose log starts with `header`, its seed among others.
    #[cfg(feature = "test-support")]
    pub fn with_header(region: &str, header: crate::journal::JournalHeader) -> Self {
        Kernel {
            log: LiveLog::with_header(region, header),
            unreported: Reactions::default(),
            reached: 0,
            instant_ms: None,
            door_clock: (0, 0),
        }
    }

    /// Production entry point for the first facts of a world: a new kernel
    /// whose log starts with `facts`, all at tick 0. Only definition facts,
    /// creation facts, fact types, rules, market line declarations, population declarations,
    /// place attachments and container declarations are admitted; a creation reason is defined
    /// only with the bootstrap reason;
    /// each fact goes through its usual validator, consecutive types and rules
    /// as one batch. On the first refusal no kernel is returned (nothing is
    /// kept).
    pub fn from_genesis(region: &str, facts: Vec<FactPayload>) -> Result<Kernel, GenesisError> {
        let mut kernel = Kernel::new(region);
        kernel.apply_genesis(facts)?;
        Ok(kernel)
    }

    /// Imports the zero state of the world (`specs/noyau/genese-du-monde-de-depart.md`,
    /// section 2, point 4): `objects` describe the objects of the starting world, each in the
    /// form of the fact that would have created it, in an order where every object follows
    /// what it cites. They enter the live state as one block, with no fact recorded, once each
    /// passed its structural checks; then the checkpoint of tick 0 carries the fingerprint of the
    /// state. The snapshot returned is the zero state, which a replay starts from. A refusal
    /// leaves the kernel as it was.
    pub fn import_zero_state(
        &mut self,
        objects: Vec<FactPayload>,
    ) -> Result<KernelSnapshot, ZeroStateError> {
        self.import_zero_state_with_health(objects, None)
    }

    /// Imports a zero state with a health parameter supplied by world data.
    pub fn import_zero_state_with_health(
        &mut self,
        objects: Vec<FactPayload>,
        crew_max_hp: Option<core::num::NonZeroU32>,
    ) -> Result<KernelSnapshot, ZeroStateError> {
        let policies = Policies {
            crew_max_hp,
            ..Policies::default()
        };
        self.import_zero_state_with_layouts(objects, policies, Vec::new())
    }

    /// Includes generated port capacities in the immutable zero state before tick 0 closes.
    pub fn import_zero_state_with_layouts(
        &mut self,
        objects: Vec<FactPayload>,
        policies: Policies,
        layouts: Vec<(EntityId, String, String)>,
    ) -> Result<KernelSnapshot, ZeroStateError> {
        if self.log.has_checkpoint() || !self.entities().known().is_empty() {
            return Err(ZeroStateError::AlreadyInitialized);
        }
        let holding = zero_state::holding_vessels(&objects);
        let mut state = self.log.state().clone();
        state
            .crew_health
            .set_max_hp(policies.crew_max_hp.map(core::num::NonZeroU32::get));
        state.needs.set_policy(policies.needs);
        state.interceptions.set_policy(policies.interception);
        state.reputation.set_policy(policies.reputation);
        state.guests.set_policy(policies.guests);
        state.customs.set_policy(policies.customs);
        for (index, object) in objects.into_iter().enumerate() {
            zero_state::check(&mut state, &object, &holding)
                .map_err(|cause| ZeroStateError::Object { index, cause })?;
            state.absorb(object);
        }
        for (place, version, json) in layouts {
            state.read_place_plan(place, &json);
            state.place_layouts.insert(place, (version, json));
        }
        state
            .doors
            .load_policy(state.place_layouts.values().map(|(_, json)| json.as_str()));
        state
            .contacts
            .load_policy(state.place_layouts.values().map(|(_, json)| json.as_str()));
        self.log.set_zero_state(state);
        self.snapshot(0).map_err(ZeroStateError::Checkpoint)
    }

    /// Adds one object to the imported zero state, before the world advances. Test support only:
    /// the checkpoint of tick 0 is not taken again.
    #[cfg(feature = "test-support")]
    pub fn add_zero_object(&mut self, object: FactPayload) -> Result<(), ZeroStateError> {
        let holding = zero_state::holding_vessels(core::slice::from_ref(&object));
        let mut state = self.log.state().clone();
        zero_state::check(&mut state, &object, &holding)
            .map_err(|cause| ZeroStateError::Object { index: 0, cause })?;
        state.absorb(object);
        self.log.set_zero_state(state);
        Ok(())
    }

    fn apply_genesis(&mut self, facts: Vec<FactPayload>) -> Result<(), GenesisError> {
        if self.log.len() != 0 {
            return Err(GenesisError::LogNotEmpty);
        }
        // Types and rules wait for the end of their run: they are admitted together.
        let mut batch = Batch::default();
        for (index, payload) in facts.into_iter().enumerate() {
            match payload {
                FactPayload::FactTypeDefined(definition) => {
                    batch.first.get_or_insert(index);
                    batch.types.push(*definition);
                }
                FactPayload::RuleDefined(rule) => {
                    batch.first.get_or_insert(index);
                    batch.rules.push(*rule);
                }
                other => {
                    self.apply_batch(core::mem::take(&mut batch))?;
                    self.apply_genesis_fact(index, other)?;
                }
            }
        }
        self.apply_batch(batch)
    }

    fn apply_batch(&mut self, batch: Batch) -> Result<(), GenesisError> {
        let Some(index) = batch.first else {
            return Ok(());
        };
        self.admit_and_record(0, batch.types, batch.rules)
            .map(drop)
            .map_err(|cause| GenesisError::Submission { index, cause })
    }

    fn apply_genesis_fact(
        &mut self,
        index: usize,
        payload: FactPayload,
    ) -> Result<(), GenesisError> {
        if let FactPayload::WorldCreationReasonDefined { reason, .. } = &payload
            && reason != BOOTSTRAP_REASON
        {
            return Err(GenesisError::ReasonNotBootstrap { index });
        }
        if let Some(reason) = payload.creation_reason()
            && !self.catalog().reason_admitted_at_genesis(reason)
        {
            return Err(GenesisError::ReasonNotAdmitted { index });
        }
        if payload.is_space_declaration() {
            self.record_space(0, payload)
                .map_err(|cause| GenesisError::Submission { index, cause })?;
        } else if payload.is_population_declaration() {
            self.record_population(0, payload)
                .map_err(|cause| GenesisError::Submission { index, cause })?;
        } else if payload.is_definition() {
            self.record_definition(0, payload)
                .map_err(|cause| GenesisError::Definition { index, cause })?;
        } else if payload.is_creation() {
            self.record_creation(0, payload)
                .map_err(|cause| GenesisError::Creation { index, cause })?;
        } else {
            match payload {
                FactPayload::Declared(line) if Market::is_declaration(&line.fact) => self
                    .open_starting_line(line)
                    .map_err(|cause| GenesisError::Submission { index, cause })?,
                FactPayload::Declared(fact)
                    if Cargo::is_declaration(&fact.fact)
                        || crate::delivery::DeliveryContracts::is_declaration(&fact.fact)
                        || fact.fact.name == "relation.attitude.declared"
                        || Credit::is_declaration(&fact.fact)
                        || Flight::is_tank_filling(&fact.fact)
                        || Supply::is_declaration(&fact.fact)
                        || Industry::is_declaration(&fact.fact)
                        || Rescue::is_declaration(&fact.fact) =>
                {
                    self.record_source(0, Emitter::WorldEngine, fact)
                        .map(drop)
                        .map_err(|cause| GenesisError::Submission { index, cause })?
                }
                _ => return Err(GenesisError::NotAGenesisFact { index }),
            }
        }
        Ok(())
    }

    /// A line of the starting state: its station is a created place and its good is defined,
    /// then it passes the checks of any source fact.
    fn open_starting_line(&mut self, line: DeclaredFact) -> Result<(), SubmitError> {
        let (station, good) = Market::declared_line(&line).map_err(SubmitError::Market)?;
        let station = u64::try_from(station).ok().map(EntityId);
        let known = self.entities().known();
        if station.and_then(|id| known.get(&id).copied()) != Some(EntityKind::Place) {
            return Err(SubmitError::Market(MarketError::UnknownStation));
        }
        if !self.catalog().has_good(good) {
            return Err(SubmitError::Market(MarketError::UnknownGood));
        }
        self.record_source(0, Emitter::WorldEngine, line).map(drop)
    }

    /// Records a source fact of a declared type at `tick`, written by `emitter`, then applies
    /// the rules to it and to the facts they produce. Returns its identifier.
    fn record_source(
        &mut self,
        tick: u64,
        emitter: Emitter,
        source: DeclaredFact,
    ) -> Result<String, SubmitError> {
        self.record_source_by(tick, emitter, source, None)
    }

    /// `record_source`, for a fact an intention produces: `by` is its author and the intention.
    fn record_source_by(
        &mut self,
        tick: u64,
        emitter: Emitter,
        source: DeclaredFact,
        by: Option<(EntityId, String)>,
    ) -> Result<String, SubmitError> {
        let position = self.log.len();
        let book = self.log.rules_before(position);
        let definition = book
            .definition(&source.fact)
            .ok_or(SubmitError::UndefinedFactType)?;
        if !definition.emitters.contains(&emitter)
            || Market::is_component_type(&source.fact)
            || Population::is_component_type(&source.fact)
            || (Flight::is_component_type(&source.fact)
                && !Flight::is_current_docking(&source.fact))
            || Supply::is_component_type(&source.fact)
            || Industry::is_component_type(&source.fact)
            || Rescue::is_component_type(&source.fact)
            || DeliveryContracts::is_component_type(&source.fact)
            || Quests::is_component_type(&source.fact)
            || Interceptions::is_component_type(&source.fact)
            || Customs::is_component_type(&source.fact)
        {
            return Err(SubmitError::EmitterNotAllowed);
        }
        let complete = definition
            .fields
            .keys()
            .all(|key| source.fields.contains_key(key) || definition.optional.contains(key));
        if !complete
            || !source
                .fields
                .keys()
                .all(|key| definition.fields.contains_key(key))
        {
            return Err(SubmitError::FieldsMismatch);
        }
        // Only the engine docks a vessel: a docking submitted is judged as the engine would
        // judge it (one that breaks the docks, AD-T06), then refused.
        if Flight::is_current_docking(&source.fact) {
            self.log
                .state()
                .check_flight(&source, tick, false)
                .map_err(SubmitError::Flight)?;
            return Err(SubmitError::EmitterNotAllowed);
        }
        let registry = self.catalog().ledger_registry();
        // The line the fact names, if any: enough to judge it.
        self.market()
            .excerpt(core::slice::from_ref(&source), None)
            .check(&source, None, tick, &registry)
            .map_err(SubmitError::Market)?;
        self.log
            .state()
            .check_cargo(&source)
            .map_err(SubmitError::Cargo)?;
        self.log
            .state()
            .check_credit(&source)
            .map_err(|refusal| match refusal {
                CreditRefusal::Credit(error) => SubmitError::Credit(error),
                CreditRefusal::Cargo(error) => SubmitError::Cargo(error),
            })?;
        self.log
            .state()
            .check_flight(&source, tick, by.is_some())
            .map_err(SubmitError::Flight)?;
        self.log
            .state()
            .check_supply(&source)
            .map_err(SubmitError::Supply)?;
        self.log
            .state()
            .check_industry(&source)
            .map_err(SubmitError::Industry)?;
        self.log
            .state()
            .check_distress(&source)
            .map_err(SubmitError::Distress)?;
        self.log
            .state()
            .check_rescue(&source)
            .map_err(SubmitError::Rescue)?;
        if let Err(error) = self.log.state().relations.check(&source) {
            return Err(SubmitError::Relation(error));
        }
        let payload = FactPayload::Declared(source);
        let fact = match by {
            Some((author, intent)) => {
                self.log
                    .append_produced_by(tick, Some(author), intent, payload)
            }
            None => self.log.append(tick, None, payload),
        }
        .map_err(SubmitError::Log)?
        .clone();
        let fact_id = fact.id().to_string();
        let consigned = fact.clone();
        self.apply_rules(&registry, position, fact)
            .map_err(SubmitError::Log)?;
        self.consign(&consigned).map_err(SubmitError::Log)?;
        Ok(fact_id)
    }

    /// Records a population fact at `tick`, emitted by the world engine, once the component
    /// accepts it (specs/noyau/cohortes.md, section 3.4).
    fn record_population(
        &mut self,
        tick: u64,
        payload: FactPayload,
    ) -> Result<String, SubmitError> {
        self.log
            .check_population(&payload)
            .map_err(SubmitError::Population)?;
        let fact = self
            .log
            .append(tick, None, payload)
            .map_err(SubmitError::Log)?;
        Ok(fact.id().to_string())
    }

    /// Records the attachment of a place to a body at `tick`, emitted by the world engine
    /// (specs/noyau/positions-orbitales.md, section 3.3).
    fn record_space(&mut self, tick: u64, payload: FactPayload) -> Result<String, SubmitError> {
        let place = match &payload {
            FactPayload::PlaceBodyDeclared { place, .. } => self.kind_of(*place),
            _ => None,
        };
        self.log
            .state()
            .space
            .check_attachment(&payload, place)
            .map_err(SubmitError::Space)?;
        let fact = self
            .log
            .append(tick, None, payload)
            .map_err(SubmitError::Log)?;
        Ok(fact.id().to_string())
    }

    fn kind_of(&self, entity: EntityId) -> Option<EntityKind> {
        self.entities().known().get(&entity).copied()
    }

    pub(crate) fn catalog(&self) -> &Catalog {
        &self.log.state().catalog
    }

    fn entities(&self) -> &Entities {
        &self.log.state().entities
    }

    fn market(&self) -> &Market {
        &self.log.state().market
    }

    /// The cohorts of the stations and their headcounts.
    pub fn population(&self) -> &Population {
        &self.log.state().population
    }

    /// The small quests: templates, requests and materialized inhabitants.
    pub fn quests(&self) -> &Quests {
        &self.log.state().quests
    }

    pub fn fact_log(&self) -> &FactLog {
        self.log.as_fact_log()
    }

    /// Test support: lets a test damage the log of a kernel.
    #[cfg(feature = "test-support")]
    pub fn fact_log_mut(&mut self) -> &mut FactLog {
        self.log.fact_log_mut()
    }

    /// Takes the snapshot of the kernel at `tick`, whose checkpoint closes the tick
    /// (specs/noyau/suppression-des-faits.md, section 3.5). The time is first advanced to
    /// `tick` by the caller, which receives the reactions.
    pub fn snapshot(&mut self, tick: u64) -> Result<KernelSnapshot, RetentionError> {
        if self.market().next_due(tick, self.population()).is_some()
            || self.flight_due(tick).is_some()
        {
            return Err(RetentionError::DeadlinesPending);
        }
        if self.unreported != Reactions::default() {
            return Err(RetentionError::ReactionsPending);
        }
        self.log.snapshot(tick)
    }

    /// Verifies that `snapshot` gives back its state (section 3.6).
    pub fn verify_snapshot(
        &self,
        snapshot: &KernelSnapshot,
    ) -> Result<VerifiedSnapshot, RetentionError> {
        self.log.verify(snapshot)
    }

    /// Removes the old ordinary facts a verified snapshot covers, and returns how many
    /// (section 3.7).
    pub fn delete_old_facts(
        &mut self,
        snapshot: &VerifiedSnapshot,
    ) -> Result<Deletion, RetentionError> {
        self.log.delete_old_facts(snapshot)
    }

    /// A kernel started again from a snapshot, the log and its head (section 3.8).
    pub fn restore(
        snapshot: &KernelSnapshot,
        log: FactLog,
        expected_head: Hash,
    ) -> Result<Kernel, RetentionError> {
        Ok(Kernel {
            log: LiveLog::restore(snapshot, log, expected_head)?,
            unreported: Reactions::default(),
            reached: 0,
            instant_ms: None,
            door_clock: (0, 0),
        })
    }

    /// Crate-private: only `from_genesis` and the test-support entry point
    /// write creation facts. Records a creation fact at `tick`, emitted by the world engine. The
    /// fact enters the log only if it carries all its mandatory links and
    /// they designate existing entities of the right kind (MCD-26).
    pub(crate) fn record_creation(
        &mut self,
        tick: u64,
        payload: FactPayload,
    ) -> Result<&Fact, CreationError> {
        creation::validate(self.entities(), self.population(), self.catalog(), &payload)?;
        self.log
            .append(tick, None, payload)
            .map_err(CreationError::Log)
    }

    /// Records a definition fact of the catalogue at `tick`, emitted by the
    /// world engine. It enters the log only if it is new and what it cites is
    /// defined; the live catalogue then holds it.
    pub(crate) fn record_definition(
        &mut self,
        tick: u64,
        payload: FactPayload,
    ) -> Result<&Fact, DefinitionError> {
        match payload {
            FactPayload::RetentionDurationDefined { .. }
            | FactPayload::RetentionKindDefined { .. } => self.log.check_retention(&payload)?,
            FactPayload::SpaceBodyDefined { ref reason, .. } => {
                if !self.catalog().has_reason(reason) {
                    return Err(DefinitionError::UnknownReason);
                }
                self.log
                    .state()
                    .space
                    .check_body(&payload)
                    .map_err(DefinitionError::Space)?;
            }
            FactPayload::PropertyDefined { ref reason, .. } => {
                if !self.catalog().has_reason(reason) {
                    return Err(DefinitionError::UnknownReason);
                }
                self.log
                    .state()
                    .cargo
                    .check_definition(&payload, self.catalog())
                    .map_err(DefinitionError::Cargo)?;
            }
            FactPayload::VesselSystemDefined { .. }
            | FactPayload::PropulsionEngineDefined { .. }
            | FactPayload::PropulsionLevelDefined { .. }
            | FactPayload::PropulsionGroupDefined { .. }
            | FactPayload::PropulsionGroupLevelDefined { .. }
            | FactPayload::PropulsionGroupMemberDefined { .. }
            | FactPayload::VesselModuleDefined { .. }
            | FactPayload::VesselClassPropertyDeclared { .. } => {
                catalog::validate(self.catalog(), self.entities(), &payload)?;
                self.log
                    .state()
                    .cargo
                    .check_definition(&payload, self.catalog())
                    .map_err(DefinitionError::Cargo)?;
            }
            FactPayload::LedgerUnitDefined { ref reason, .. } => {
                if !self.catalog().has_reason(reason) {
                    return Err(DefinitionError::UnknownReason);
                }
                self.log
                    .state()
                    .credit
                    .check_definition(&payload)
                    .map_err(DefinitionError::Credit)?;
            }
            FactPayload::FlightLimitDefined { ref reason, .. } => {
                if !self.catalog().has_reason(reason) {
                    return Err(DefinitionError::UnknownReason);
                }
                self.log
                    .state()
                    .flight
                    .check_definition(&payload)
                    .map_err(DefinitionError::Flight)?;
            }
            FactPayload::FlightConventionDefined { ref reason, .. } => {
                if !self.catalog().has_reason(reason) {
                    return Err(DefinitionError::UnknownReason);
                }
                let state = self.log.state();
                state
                    .flight
                    .check_convention(&payload, &state.catalog, &state.credit)
                    .map_err(DefinitionError::Flight)?;
            }
            FactPayload::CreditConventionDefined { ref reason, .. } => {
                if !self.catalog().has_reason(reason) {
                    return Err(DefinitionError::UnknownReason);
                }
                self.log
                    .state()
                    .credit
                    .check_convention(&payload, self.catalog())
                    .map_err(DefinitionError::Credit)?;
            }
            FactPayload::CargoContainerFormatDefined { ref reason, .. } => {
                if !self.catalog().has_reason(reason) {
                    return Err(DefinitionError::UnknownReason);
                }
                self.log
                    .state()
                    .cargo
                    .check_format(&payload)
                    .map_err(DefinitionError::Cargo)?;
            }
            FactPayload::HandlingConventionDefined { ref reason, .. } => {
                if !self.catalog().has_reason(reason) {
                    return Err(DefinitionError::UnknownReason);
                }
                self.log
                    .state()
                    .cargo
                    .check_handling(&payload)
                    .map_err(DefinitionError::Cargo)?;
            }
            FactPayload::CargoConventionDefined { ref reason, .. } => {
                if !self.catalog().has_reason(reason) {
                    return Err(DefinitionError::UnknownReason);
                }
                self.log
                    .state()
                    .cargo
                    .check_convention(&payload)
                    .map_err(DefinitionError::Cargo)?;
            }
            FactPayload::PopulationConventionDefined { ref reason, .. } => {
                if !self.catalog().has_reason(reason) {
                    return Err(DefinitionError::UnknownReason);
                }
                self.log
                    .state()
                    .population
                    .check_convention(&payload, self.catalog())
                    .map_err(DefinitionError::Population)?;
            }
            FactPayload::DistressNatureDefined { ref reason, .. } => {
                if !self.catalog().has_reason(reason) {
                    return Err(DefinitionError::UnknownReason);
                }
                self.log
                    .state()
                    .distress
                    .check_definition(&payload)
                    .map_err(DefinitionError::Distress)?;
            }
            FactPayload::RescueResponseDefined { ref reason, .. } => {
                if !self.catalog().has_reason(reason) {
                    return Err(DefinitionError::UnknownReason);
                }
                self.log
                    .state()
                    .rescue
                    .check_definition(&payload)
                    .map_err(DefinitionError::Rescue)?;
            }
            FactPayload::PersonalItemTypeDefined { item_type, .. } => {
                self.log
                    .state()
                    .personal_items
                    .check_type_definition(item_type)
                    .map_err(DefinitionError::PersonalItem)?;
            }
            FactPayload::PersonalItemCapabilityDefined {
                item_type,
                ref capability,
            } => {
                self.log
                    .state()
                    .personal_items
                    .check_capability_definition(item_type, capability)
                    .map_err(DefinitionError::PersonalItem)?;
            }
            FactPayload::InhabitantNamesDefined {
                ref given_names,
                ref family_names,
            } => {
                if given_names.is_empty()
                    || family_names.is_empty()
                    || given_names
                        .iter()
                        .chain(family_names)
                        .any(|n| n.trim().is_empty())
                {
                    return Err(DefinitionError::Quest(crate::quest::QuestError::NoName));
                }
            }
            FactPayload::PersonalItemLimitsDefined { carried, locker } => {
                self.personal_items()
                    .check_limits_definition(carried, locker)
                    .map_err(DefinitionError::PersonalItem)?;
            }
            FactPayload::VesselOfferDefined {
                offer,
                ref shop,
                ref vessel_preset,
                ref name,
                ref flag,
                price_credits,
                ref reason,
            } => {
                let sold = crate::shipyard::VesselOffer {
                    shop: shop.clone(),
                    vessel_preset: vessel_preset.clone(),
                    name: name.clone(),
                    flag: flag.clone(),
                    price_credits,
                    reason: reason.clone(),
                };
                self.shipyard()
                    .check_offer_definition(offer, &sold, self.catalog())
                    .map_err(DefinitionError::Shipyard)?;
            }
            FactPayload::EquipmentOfferDefined {
                offer,
                ref shop,
                ref onboard_system,
                price_credits,
                fitting_ticks,
                by_unit,
            } => {
                let sold = crate::shipyard::EquipmentOffer {
                    shop: shop.clone(),
                    onboard_system: onboard_system.clone(),
                    price_credits,
                    fitting_ticks,
                    by_unit,
                };
                self.shipyard()
                    .check_equipment_definition(offer, &sold, self.catalog())
                    .map_err(DefinitionError::Shipyard)?;
            }
            FactPayload::PersonalItemOfferDefined {
                offer,
                item_type,
                ref shop,
                price_credits,
            } => {
                self.personal_items()
                    .check_offer_definition(offer, item_type, shop, price_credits)
                    .map_err(DefinitionError::PersonalItem)?;
            }
            FactPayload::QuestTemplateDefined { .. } => {
                let state = self.log.state();
                state
                    .quests
                    .check_template(&payload, |item| state.personal_items.type_exists(item))
                    .map_err(DefinitionError::Quest)?;
            }
            FactPayload::PresenceConventionDefined { ref reason, .. }
            | FactPayload::RadarConventionDefined { ref reason, .. }
            | FactPayload::CrewRoutineDefined { ref reason, .. }
            | FactPayload::CrewSpeechDefined { ref reason, .. } => {
                if !self.catalog().has_reason(reason) {
                    return Err(DefinitionError::UnknownReason);
                }
            }
            _ => catalog::validate(self.catalog(), self.entities(), &payload)?,
        }
        self.log
            .append(tick, None, payload)
            .map_err(DefinitionError::Log)
    }

    /// Place where a character or a robot is, from the creation facts.
    pub fn location_of(&self, entity: EntityId) -> Option<EntityId> {
        self.entities().location_of(entity)
    }

    /// Individual characters physically based at a place (not crew aboard a vessel).
    pub fn characters_at(&self, place: EntityId) -> Vec<(EntityId, String)> {
        self.entities()
            .known()
            .iter()
            .filter(|(_, kind)| **kind == EntityKind::Character)
            .filter(|(id, _)| self.location_of(**id) == Some(place))
            .filter_map(|(id, _)| {
                self.entities()
                    .name_of(*id)
                    .map(|name| (*id, name.to_owned()))
            })
            .collect()
    }

    /// Current directed organization relations, read without writing a fact.
    pub fn relations(&self) -> &Relations {
        &self.log.state().relations
    }

    /// Read-only macroscopic projection bounded by the character's current place.
    pub fn macroscopic_projection(
        &self,
        character: EntityId,
    ) -> Result<MacroscopicProjection, QueryRefusal> {
        query::macroscopic_projection(
            &self.log.state().entities,
            &self.log.state().market,
            &self.log.state().population,
            &self.log.state().delivery,
            character,
            self.now(),
        )
    }

    /// All named stations and bases available to the privileged local observatory; the empty
    /// place at the centre of a body to orbit is none.
    pub fn stations(&self) -> Vec<(EntityId, String)> {
        let around = self.log.state().around_flight();
        self.entities()
            .stations()
            .filter(|(id, _)| Flight::orbit_altitudes(*id, &around).is_none())
            .map(|(id, name)| (id, name.to_owned()))
            .collect()
    }

    /// Read-only macroscopic projection for a place, without a character
    /// perception boundary.
    pub fn macroscopic_projection_at_place(
        &self,
        place: EntityId,
    ) -> Result<MacroscopicProjection, QueryRefusal> {
        query::macroscopic_projection_at_place(
            &self.log.state().entities,
            &self.log.state().market,
            &self.log.state().population,
            &self.log.state().delivery,
            place,
            self.now(),
        )
    }

    /// Initial organization and profession of a character, when recorded.
    pub fn initial_affiliation_of(&self, character: EntityId) -> Option<(EntityId, &str)> {
        self.entities().initial_affiliation_of(character)
    }

    /// The character's own organization as a display name and organization type.
    pub fn initial_affiliation_display_of(&self, character: EntityId) -> Option<(String, String)> {
        let (organization, _) = self.initial_affiliation_of(character)?;
        let (name, kind) = self.population().organization_appearance(organization)?;
        Some((name.to_string(), kind.to_string()))
    }

    /// Logbook whose original is placed in `vessel`, deduced from the
    /// creation facts.
    pub fn logbook_of_vessel(&self, vessel: EntityId) -> Option<EntityId> {
        self.entities().logbook_of_vessel(vessel)
    }

    /// Records an entry written by a character or a robot. Test support only:
    /// the intention validator does not exist yet, so no production path.
    /// The entry enters the log only if it respects MCD-19; the log offers no
    /// way to modify or delete it afterwards (MCD-20).
    #[cfg(feature = "test-support")]
    pub fn record_entry(&mut self, tick: u64, payload: FactPayload) -> Result<&Fact, SubmitError> {
        self.reach(tick).map_err(SubmitError::Log)?;
        entry::validate(self.entities(), self.catalog(), &payload).map_err(SubmitError::Entry)?;
        let author = match &payload {
            FactPayload::LogbookEntryRecorded { author, .. } => Some(*author),
            _ => None,
        };
        self.log
            .append(tick, author, payload)
            .map_err(SubmitError::Log)
    }

    /// The character an account controls, from the assignment facts. Pure: writes nothing.
    pub fn controlled_character(&self, account: &str) -> Option<EntityId> {
        self.entities().controlled_by(account)
    }

    /// Contracts offered by a station, without exposing contracts from elsewhere.
    pub fn local_delivery_contracts(
        &self,
        station: EntityId,
    ) -> Vec<crate::delivery::DeliveryContract> {
        self.log
            .state()
            .delivery
            .local_contracts(station)
            .copied()
            .collect()
    }

    pub fn trade_factions_at(
        &self,
        station: EntityId,
        tick: u64,
    ) -> Vec<crate::query::TradeFactionView> {
        let state = self.log.state();
        let mut contracts = Vec::new();
        for contract in state.delivery.contracts() {
            if contract.offer_station != station && contract.destination != station {
                continue;
            }
            let active = match contract.status {
                ContractStatus::Available => state
                    .delivery
                    .schedule_of(contract.contract)
                    .is_none_or(|schedule| tick <= schedule.expires_at),
                ContractStatus::Accepted => true,
                _ => false,
            };
            if !active {
                continue;
            }
            contracts.push(contract.contract);
        }
        let authority = state
            .population
            .authority(station)
            .and_then(|name| state.population.organization_id(name));
        let Some(authority) = authority else {
            return Vec::new();
        };
        let mut candidates: Vec<(i64, EntityId)> = state
            .population
            .organization_ids()
            .filter_map(|issuer| {
                if issuer == authority {
                    return Some((0, issuer));
                }
                let attitude = state.relations.attitude(authority, issuer)?;
                (0..=2).contains(&attitude).then_some((attitude, issuer))
            })
            .collect();
        candidates.sort_unstable();
        candidates
            .into_iter()
            .take(8)
            .filter_map(|(_, issuer)| {
                let (name, kind) = state.population.organization_appearance(issuer)?;
                Some(crate::query::TradeFactionView {
                    issuer,
                    name: name.into(),
                    kind: kind.into(),
                    contracts: contracts.clone(),
                })
            })
            .collect()
    }

    /// Contracts are readable from the station shop, never while the character is aboard.
    pub fn delivery_contracts_for_character(
        &self,
        character: EntityId,
    ) -> Result<Vec<crate::delivery::DeliveryContract>, QueryRefusal> {
        let station = self.where_am_i(character)?.place;
        Ok(self.local_delivery_contracts(station))
    }

    pub fn visible_delivery_contracts(
        &self,
        character: EntityId,
    ) -> Result<Vec<crate::delivery::DeliveryContract>, QueryRefusal> {
        let station = self.delivery_station_for_character(character)?;
        let delivery = &self.log.state().delivery;
        let at_counter = delivery
            .commerce()
            .is_at_station_counter(character, station);
        Ok(delivery
            .contracts()
            .filter(|contract| {
                contract.offer_station == station
                    || contract.destination == station
                    || contract.accepted_by == Some(character)
            })
            .filter(|contract| at_counter || contract.accepted_by == Some(character))
            .copied()
            .collect())
    }

    /// The stations where an offer still waits for a carrier, by ascending identifier.
    pub fn stations_with_offers(&self) -> BTreeSet<EntityId> {
        let delivery = &self.log.state().delivery;
        delivery
            .contracts()
            .filter(|contract| delivery.remainder(contract.contract) > 0)
            .map(|contract| contract.offer_station)
            .collect()
    }

    /// Whether the client of an open contract keeps it for carriers it trusts more than
    /// `character`.
    pub fn is_contract_reserved(&self, character: EntityId, contract: EntityId) -> bool {
        let state = self.log.state();
        state.delivery.contract(contract).is_some_and(|item| {
            item.status == ContractStatus::Available
                && state.reputation.refuses(
                    character,
                    state.delivery.issuer_of(contract),
                    item.payment,
                )
        })
    }

    /// The counter of a station, where its offers are taken and its terminal stands.
    pub fn station_counter(&self, station: EntityId) -> Option<EntityId> {
        self.log.state().delivery.commerce().counter_of(station)
    }

    pub fn clerk_hp(&self, counter: EntityId) -> Option<u32> {
        self.log.state().delivery.clerk_hp(counter)
    }

    pub fn clerk_dead_at(&self, counter: EntityId) -> Option<u64> {
        self.log.state().delivery.clerk_dead_at(counter)
    }

    pub fn faction_clerk(&self, counter: EntityId, issuer: EntityId) -> Option<(u32, Option<u64>)> {
        self.log
            .state()
            .delivery
            .commerce()
            .faction_clerk(counter, issuer)
    }

    /// The counter the character stands at, if any.
    pub fn counter_of_character(&self, character: EntityId) -> Option<EntityId> {
        self.log
            .state()
            .delivery
            .commerce()
            .counter_present(character)
    }

    /// The prices the character read, oldest first: only their own readings (A15).
    pub fn price_readings(
        &self,
        character: EntityId,
        station: EntityId,
        good: i64,
    ) -> Vec<crate::commerce::Reading> {
        self.log
            .state()
            .delivery
            .commerce()
            .series(character, station, good)
            .to_vec()
    }

    /// The prices of the other stations as the character last read them, each with its tick:
    /// a station the character never read is absent (R10), and no true market line is read
    /// here (A15).
    pub fn remote_prices(
        &self,
        character: EntityId,
        here: EntityId,
    ) -> Vec<(EntityId, i64, crate::commerce::Reading)> {
        let mut prices = self.known_prices(character);
        prices.retain(|(station, _, _)| *station != here);
        prices
    }

    /// The last price the character read for each station and good, each with its tick:
    /// only their own readings (A15).
    pub fn known_prices(
        &self,
        character: EntityId,
    ) -> Vec<(EntityId, i64, crate::commerce::Reading)> {
        self.log.state().delivery.commerce().latest(character)
    }

    pub fn delivery_contract(
        &self,
        contract: EntityId,
    ) -> Option<crate::delivery::DeliveryContract> {
        self.log.state().delivery.contract(contract).copied()
    }

    /// Proper noun of a place, for the views that name a station (world data, not translated).
    pub fn place_name(&self, place: EntityId) -> Option<&str> {
        self.entities().place_name(place)
    }

    /// Named places available to read-only diagnostic tools.
    pub fn named_places(&self) -> Vec<(EntityId, String)> {
        self.entities()
            .stations()
            .map(|(id, name)| (id, name.to_owned()))
            .collect()
    }

    /// Named places and their parent body for local navigation diagnostics.
    pub fn named_places_with_bodies(&self) -> Vec<(EntityId, String, String)> {
        self.entities()
            .stations()
            .filter_map(|(id, name)| {
                self.log
                    .state()
                    .space
                    .body_designation((id, self.kind_of(id)))
                    .map(|body| (id, name.to_owned(), body.to_owned()))
            })
            .collect()
    }

    /// Catalogue key of a good's designation, translated by the client (A12).
    pub fn good_designation(&self, good: i64) -> Option<&str> {
        self.log.state().cargo.good_designation(good)
    }

    /// Catalogue key of a good's unit, translated by the client (A12).
    pub fn good_unit(&self, good: i64) -> Option<&str> {
        self.log.state().cargo.good_unit(good)
    }

    /// Catalogue key of the unit the accounts use, and its display scale (world data, A12).
    pub fn credit_unit(&self) -> Option<(&str, i64)> {
        self.log.state().credit.account_unit()
    }

    /// Quantity unloaded at the destination for a contract, and the tick it is due.
    pub fn delivery_progress(&self, contract: EntityId) -> (i64, Option<u64>) {
        let delivery = &self.log.state().delivery;
        (delivery.received(contract), delivery.due_of(contract))
    }

    pub fn delivery_issuer(&self, contract: EntityId) -> Option<EntityId> {
        self.log.state().delivery.issuer_of(contract)
    }

    pub fn delivery_schedule(
        &self,
        contract: EntityId,
    ) -> Option<crate::delivery::ContractSchedule> {
        self.log.state().delivery.schedule_of(contract)
    }

    /// Station whose shop the character can perceive, resolving a moored or
    /// holding vessel to its berth rather than exposing the vessel entity.
    pub fn delivery_station_for_character(
        &self,
        character: EntityId,
    ) -> Result<EntityId, QueryRefusal> {
        let location = self
            .entities()
            .location_of(character)
            .ok_or(QueryRefusal::UnknownCharacter)?;
        let vessel = self.entities().vessel_at(location).unwrap_or(location);
        Ok(match self.vessel_state(vessel) {
            Ok(VesselState::Moored { station } | VesselState::Holding { station }) => station,
            _ => location,
        })
    }

    /// Status of an intention identifier in the fact log
    /// (`specs/noyau/intention-statut.md`). Pure: nothing is written. The log is the only
    /// memory of intentions, so a caller that resubmits after a lost answer is recognised
    /// even across sessions and restarts. The tick is not compared.
    pub fn intent_status(&self, intent: &Intent) -> IntentStatus<'_> {
        let Some(key) = self.log.state().intent(&intent.intent_id) else {
            return IntentStatus::Unknown;
        };
        let fact = self.log.indexed(key);
        let same = match &intent.body {
            IntentBody::LogbookEntryAdd {
                logbook,
                category,
                claim,
            } => {
                fact.payload()
                    == &FactPayload::LogbookEntryRecorded {
                        logbook: *logbook,
                        category: category.clone(),
                        author: intent.character,
                        content: EntryContent::Character {
                            claim: claim.clone(),
                        },
                    }
            }
            // The room says it all.
            IntentBody::RoomMove { room } => matches!(
                fact.payload(),
                FactPayload::CharacterRoomChanged { character, to, .. }
                    if *character == intent.character && to == room
            ),
            IntentBody::ProjectileHit { member } => match fact.payload() {
                FactPayload::Declared(hit) if hit.fact.name == "character.projectile.hit" => {
                    let vessel = hit
                        .fields
                        .get(crate::cargo::VESSEL_FIELD)
                        .and_then(|id| u64::try_from(*id).ok());
                    vessel.is_some_and(|id| {
                        hit.fields.get("attacker")
                            == Some(&i64::try_from(intent.character.0).unwrap_or(i64::MAX))
                            && hit.fields.get("target")
                                == self
                                    .projectile_target(EntityId(id), *member)
                                    .and_then(|target| i64::try_from(target.0).ok())
                                    .as_ref()
                    })
                }
                _ => false,
            },
            IntentBody::StationCharacterHit { handle } => matches!(fact.payload(),
                FactPayload::Declared(hit)
                    if hit.fact.name == "character.projectile.hit"
                        && hit.fields.get("attacker") == i64::try_from(intent.character.0).ok().as_ref()
                        && hit.fields.get("target") == hit.fields.get("place")
                            .and_then(|place| u64::try_from(*place).ok())
                            .and_then(|place| self.station_character_target(EntityId(place), *handle))
                            .and_then(|target| i64::try_from(target.0).ok()).as_ref()),
            IntentBody::Contact {
                kind,
                target,
                aux,
                counter,
                ..
            } => matches!(fact.payload(),
                FactPayload::Declared(hit) if hit.fact.name == "contact.resulted"
                    && (*counter || hit.fields.get("attacker") == i64::try_from(intent.character.0).ok().as_ref())
                    && hit.fields.get("kind") == Some(&i64::from(if *counter { crate::contact::PLAYER } else { *kind }))
                    && hit.fields.get("target") == i64::try_from(if *counter { intent.character.0 } else { *target }).ok().as_ref()
                    && hit.fields.get("aux") == Some(&i64::try_from(if *counter { 0 } else { *aux }).unwrap_or(i64::MAX))
                    && (!*counter || (hit.fields.get("source_kind") == Some(&i64::from(*kind))
                        && hit.fields.get("source_target") == i64::try_from(*target).ok().as_ref()
                        && hit.fields.get("source_aux") == i64::try_from(*aux).ok().as_ref()))),
            IntentBody::ContactRepair { target, .. } => matches!(fact.payload(),
                FactPayload::Declared(changed) if changed.fact.name == "contact.repaired"
                    && changed.fields.get("target") == i64::try_from(*target).ok().as_ref()
                    && changed.fields.get("actor") == i64::try_from(intent.character.0).ok().as_ref()),
            IntentBody::StationPoliceContact { officer } => matches!(fact.payload(),
                FactPayload::Declared(contact) if contact.fact.name == "station.police.cuffed"
                    && contact.fields.get("target") == i64::try_from(intent.character.0).ok().as_ref()
                    && self.docked_station_of(intent.character)
                        .and_then(|station| self.station_character_target(station, *officer))
                        .and_then(|id| i64::try_from(id.0).ok()).as_ref() == contact.fields.get("officer")),
            IntentBody::StationPoliceEscort {
                module,
                x_mm,
                y_mm,
                arrived,
            } => matches!(fact.payload(),
                FactPayload::Declared(progress) if progress.fact.name == "station.police.escort.progressed"
                    && progress.fields.get("target") == i64::try_from(intent.character.0).ok().as_ref()
                    && progress.fields.get("module") == Some(&i64::from(*module))
                    && progress.fields.get("x_mm") == Some(x_mm)
                    && progress.fields.get("y_mm") == Some(y_mm)
                    && progress.fields.get("arrived") == Some(&i64::from(*arrived))),
            IntentBody::Door {
                station,
                first,
                second,
                side,
                generation: _,
                action,
            } => matches!(fact.payload(),
                FactPayload::Declared(changed) if changed.fact.name == action.event()
                    && changed.fields.get(crate::door_maintenance::DOOR_FIELD) == Some(&(crate::door_maintenance::door_key(first, second) as i64))
                    && changed.fields.get("station") == Some(&i64::from(*station))
                    && changed.fields.get("side") == Some(&i64::from(*side))
                    && changed.fields.get("operation") == Some(&action.code())
                    && changed.fields.get("actor") == i64::try_from(intent.character.0).ok().as_ref()),
            IntentBody::CanteenMealOrder { module } => matches!(fact.payload(),
                FactPayload::Declared(paid) if paid.fact.name == "station.canteen.meal.purchased"
                    && paid.fields.get("character") == i64::try_from(intent.character.0).ok().as_ref()
                    && paid.fields.get("module") == Some(&i64::from(*module))),
            IntentBody::MealEaten { coffee } => matches!(fact.payload(),
                FactPayload::Declared(eaten) if eaten.fact.name == crate::needs::MEAL_EATEN
                    && eaten.fields.get("character") == i64::try_from(intent.character.0).ok().as_ref()
                    && eaten.fields.get("coffee") == Some(&i64::from(*coffee))),
            IntentBody::Rest { rest } => matches!(fact.payload(),
                FactPayload::Declared(changed) if changed.fact.name == crate::needs::REST_CHANGED
                    && changed.fields.get("character") == i64::try_from(intent.character.0).ok().as_ref()
                    && changed.fields.get("rest") == Some(&rest.code())),
            IntentBody::Recover => matches!(fact.payload(),
                FactPayload::Declared(stood) if stood.fact.name == crate::needs::RECOVERED
                    && stood.fields.get("character") == i64::try_from(intent.character.0).ok().as_ref()),
            IntentBody::ClinicCareOrder { module } => matches!(fact.payload(),
                FactPayload::Declared(paid) if paid.fact.name == "station.clinic.care.purchased"
                    && paid.fields.get("character") == i64::try_from(intent.character.0).ok().as_ref()
                    && paid.fields.get("module") == Some(&i64::from(*module))),
            IntentBody::ShopItemOrder { module, offer } => matches!(fact.payload(),
                FactPayload::Declared(paid) if paid.fact.name == crate::personal_items::ITEM_PURCHASED
                    && paid.fields.get("character") == i64::try_from(intent.character.0).ok().as_ref()
                    && paid.fields.get("module") == Some(&i64::from(*module))
                    && paid.fields.get("offer") == i64::try_from(*offer).ok().as_ref()),
            IntentBody::VesselOrder {
                module,
                offer,
                trade_in,
            } => matches!(fact.payload(),
                FactPayload::Declared(paid) if paid.fact.name == crate::shipyard::VESSEL_PURCHASED
                    && paid.fields.get("character") == i64::try_from(intent.character.0).ok().as_ref()
                    && paid.fields.get("module") == Some(&i64::from(*module))
                    && paid.fields.get("offer") == i64::try_from(*offer).ok().as_ref()
                    && paid.fields.get("traded_vessel").is_some_and(|id| (*id != 0) == *trade_in)),
            IntentBody::EquipmentOrder { module, offer } => matches!(fact.payload(),
                FactPayload::Declared(paid) if paid.fact.name == crate::shipyard::EQUIPMENT_PURCHASED
                    && paid.fields.get("character") == i64::try_from(intent.character.0).ok().as_ref()
                    && paid.fields.get("module") == Some(&i64::from(*module))
                    && paid.fields.get("offer") == i64::try_from(*offer).ok().as_ref()),
            IntentBody::CrewInvite { .. }
            | IntentBody::CrewInviteAnswer { .. }
            | IntentBody::CrewLeave
            | IntentBody::CrewDismiss { .. } => crate::crew_guest::records(fact.payload(), intent),
            IntentBody::VesselCommand { vessel, .. } => matches!(fact.payload(),
                FactPayload::VesselCrewMemberAssigned { vessel: commanded, character, .. }
                    if commanded == vessel && *character == intent.character),
            IntentBody::StationPoliceBail => matches!(fact.payload(),
                FactPayload::Declared(paid) if ["station.police.bail.paid", "station.police.sanctioned"]
                        .contains(&paid.fact.name.as_str())
                    && paid.fields.get("target") == i64::try_from(intent.character.0).ok().as_ref()),
            IntentBody::StationShotFired { module, x_mm, y_mm } => matches!(fact.payload(),
                FactPayload::Declared(shot)
                    if shot.fact.name == "station.shot.fired"
                        && shot.fields.get("shooter") == i64::try_from(intent.character.0).ok().as_ref()
                        && shot.fields.get("module") == Some(&i64::from(*module))
                        && shot.fields.get("x_mm") == Some(x_mm)
                        && shot.fields.get("y_mm") == Some(y_mm)),
            IntentBody::StationPresence {
                module,
                x_mm,
                y_mm,
                armed,
                present,
            } => matches!(fact.payload(),
                FactPayload::Declared(position)
                    if position.fact.name == "station.presence.reported"
                        && position.fields.get("character") == i64::try_from(intent.character.0).ok().as_ref()
                        && position.fields.get("module") == Some(&i64::from(*module))
                        && position.fields.get("x_mm") == Some(x_mm)
                        && position.fields.get("y_mm") == Some(y_mm)
                        && position.fields.get("armed") == Some(&(if *armed {1} else {0}))
                        && position.fields.get("present") == Some(&(if *present {1} else {0}))),
            IntentBody::StationPasserHit { slot, x_mm, y_mm } => matches!(fact.payload(),
                FactPayload::Declared(hit)
                    if hit.fact.name == "station.passer.killed"
                        && hit.fields.get("attacker") == i64::try_from(intent.character.0).ok().as_ref()
                        && hit.fields.get("slot") == Some(&i64::from(*slot))
                        && hit.fields.get("x_mm") == Some(x_mm)
                        && hit.fields.get("y_mm") == Some(y_mm)),
            IntentBody::QuestAccept { request } => matches!(fact.payload(),
                FactPayload::Declared(accepted)
                    if accepted.fact.name == crate::quest::ACCEPTED
                        && accepted.fields.get("request") == i64::try_from(*request).ok().as_ref()
                        && accepted.fields.get("character")
                            == i64::try_from(intent.character.0).ok().as_ref()),
            IntentBody::QuestDeliver { request } => matches!(fact.payload(),
                FactPayload::Declared(delivered)
                    if [crate::quest::DELIVERED, crate::quest::REPLY_ENTRUSTED]
                        .contains(&delivered.fact.name.as_str())
                        && delivered.fields.get("request") == i64::try_from(*request).ok().as_ref()
                        && delivered.fields.get("character")
                            == i64::try_from(intent.character.0).ok().as_ref()),
            IntentBody::FactionClerkHit { counter, issuer } => matches!(fact.payload(),
                FactPayload::Declared(hit) if hit.fact.name == crate::commerce::CLERK_HIT
                    && hit.fields.get("counter") == i64::try_from(counter.0).ok().as_ref()
                    && hit.fields.get("issuer") == i64::try_from(issuer.0).ok().as_ref()
                    && hit.fields.get("attacker") == i64::try_from(intent.character.0).ok().as_ref()),
            IntentBody::ClerkHit { counter } => matches!(fact.payload(),
                FactPayload::Declared(hit)
                    if hit.fact.name == crate::commerce::CLERK_HIT
                        && !hit.fields.contains_key("issuer")
                        && hit.fields.get("attacker") == i64::try_from(intent.character.0).ok().as_ref()
                        && hit.fields.get("counter") == i64::try_from(counter.0).ok().as_ref()),
            // The member is named by its number: the order and its giver say it all.
            IntentBody::CrewOrder { command, .. } => match (command, fact.payload()) {
                (
                    CrewCommand::Release,
                    FactPayload::CrewOrderEnded {
                        reason: CrewOrderEnd::Released,
                        ..
                    },
                ) => true,
                (
                    _,
                    FactPayload::CrewOrderAccepted {
                        kind, ordered_by, ..
                    },
                ) => {
                    *ordered_by == intent.character
                        && Some(*kind)
                            == match command {
                                CrewCommand::Work { .. } => Some(CrewOrderKind::Work),
                                CrewCommand::Watch => Some(CrewOrderKind::Watch),
                                CrewCommand::Pause => Some(CrewOrderKind::Pause),
                                CrewCommand::Follow => Some(CrewOrderKind::Follow),
                                CrewCommand::Release => None,
                                CrewCommand::Handle { .. } => Some(CrewOrderKind::Handle),
                            }
                }
                _ => false,
            },
            IntentBody::DepartureOrder {
                destination,
                acceleration_mm_s2,
            } => match fact.payload() {
                FactPayload::Declared(declared) => {
                    let field = |name: &str| declared.fields.get(name).copied();
                    (declared.fact.name == crate::cargo::RAMP_MOVED
                        || declared.fact.name == crate::cargo::DEPARTURE_REQUESTED)
                        || (declared.fact.name == flight::DESTINATION_PROGRAMMED
                            || declared.fact.name == flight::RESUMPTION_PROGRAMMED)
                            && field("acceleration") == Some(*acceleration_mm_s2)
                            && field("destination")
                                .and_then(|id| u64::try_from(id).ok())
                                .and_then(|id| self.entities().place_name(EntityId(id)))
                                == Some(destination.as_str())
                }
                _ => false,
            },
            IntentBody::InterceptionResolve { .. } => matches!(
                fact.payload(),
                FactPayload::Declared(declared)
                    if declared.fact.name == crate::interception::ENDED
            ),
            body @ (IntentBody::VesselJoin { .. }
            | IntentBody::VesselCircle { .. }
            | IntentBody::ThrustCommand { .. }
            | IntentBody::FuelGive { .. }
            | IntentBody::RefuelRequest) => self.records_between(fact.payload(), body),
            IntentBody::TorpedoLaunch => matches!(
                fact.payload(),
                FactPayload::Declared(declared)
                    if declared.fact.name == crate::interception::TORPEDO
            ),
            IntentBody::TransponderSet { .. } | IntentBody::RadarSet { .. } => matches!(
                fact.payload(),
                FactPayload::Declared(declared)
                    if declared.fact.name == crate::interception::TRANSPONDER
            ),
            IntentBody::NavReset => matches!(
                fact.payload(),
                FactPayload::Declared(declared) if declared.fact.name == flight::ENGINE_CUT
            ),
            IntentBody::ClearanceOrder {
                destination,
                acceleration_mm_s2,
                distance_m,
            } => match fact.payload() {
                FactPayload::Declared(declared) => {
                    let field = |name: &str| declared.fields.get(name).copied();
                    declared.fact.name == flight::CLEARANCE_PROGRAMMED
                        && field("acceleration") == Some(*acceleration_mm_s2)
                        // The kernel turns it aside, or drops it when nothing holds the vessel.
                        && field("distance").is_some_and(|m| m <= 0 || m == *distance_m)
                        && field("destination")
                            .and_then(|id| u64::try_from(id).ok())
                            .and_then(|id| self.entities().place_name(EntityId(id)))
                            == Some(destination.as_str())
                }
                _ => false,
            },
            IntentBody::JumpOrder {
                destination,
                overdrive_pct,
                orbit,
            } => match fact.payload() {
                FactPayload::Declared(declared) => {
                    [flight::JUMP_STARTED, flight::JUMP_PROGRAMMED]
                        .contains(&declared.fact.name.as_str())
                        && declared.fields.get("overdrive_pct").copied() == Some(*overdrive_pct)
                        && flight::orbit_of(declared) == *orbit
                        && declared
                            .fields
                            .get("destination")
                            .and_then(|id| u64::try_from(*id).ok())
                            .and_then(|id| self.entities().place_name(EntityId(id)))
                            == Some(destination.as_str())
                }
                _ => false,
            },
            IntentBody::CargoLoad {
                container,
                good,
                quantity,
                executor,
            } => matches!(
                fact.payload(),
                FactPayload::Declared(declared)
                    if declared.fact.name == crate::cargo::CONTAINER_LOADED
                        && declared.fields.get("container") == Some(&i64::try_from(container.0).unwrap_or(i64::MAX))
                        && declared.fields.get("good") == Some(good)
                        && declared.fields.get("quantity") == Some(quantity)
                        && declared.fields.contains_key("station")
                        && fact.executor() == Some(executor.unwrap_or(intent.character))
            ),
            IntentBody::CargoUnload {
                container,
                quantity,
                executor,
            } => matches!(
                fact.payload(),
                FactPayload::Declared(declared)
                    if declared.fact.name == crate::cargo::CONTAINER_UNLOADED
                        && declared.fields.get("container") == Some(&i64::try_from(container.0).unwrap_or(i64::MAX))
                        && declared.fields.get("quantity") == Some(quantity)
                        && declared.fields.contains_key("station")
                        && fact.executor() == Some(executor.unwrap_or(intent.character))
            ),
            IntentBody::DeliveryContractAccept {
                contract,
                vessel,
                container,
                quantity,
            } => matches!(
                fact.payload(),
                FactPayload::Declared(declared)
                    if ((declared.fact.name == crate::delivery::CONTRACT_ACCEPTED
                        && quantity.is_none()
                        && declared.fields.get("contract")
                            == Some(&i64::try_from(contract.0).unwrap_or(i64::MAX)))
                        || (declared.fact.name == crate::delivery::PART_ACCEPTED
                            && quantity.is_none_or(|q| declared.fields.get("quantity") == Some(&q))
                            && declared.fields.get("offer")
                                == Some(&i64::try_from(contract.0).unwrap_or(i64::MAX))))
                        && declared.fields.get("character")
                            == Some(&i64::try_from(intent.character.0).unwrap_or(i64::MAX))
                        && declared.fields.get("ship")
                            == Some(&i64::try_from(vessel.0).unwrap_or(i64::MAX))
                        && match container {
                            Some(container) => declared.fields.get("container")
                                == Some(&i64::try_from(container.0).unwrap_or(i64::MAX)),
                            None => !declared.fields.contains_key("container"),
                        }
                        && fact.executor() == Some(intent.character)
            ),
            IntentBody::CounterEnter { counter, issuer } => matches!(
                fact.payload(),
                FactPayload::Declared(declared)
                    if declared.fact.name == crate::commerce::COUNTER_ENTERED
                        && declared.fields.get("issuer").copied() == issuer.map(|id| id.0 as i64)
                        && declared.fields.get("counter") == Some(&i64::try_from(counter.0).unwrap_or(i64::MAX))
                        && declared.fields.get("character") == Some(&i64::try_from(intent.character.0).unwrap_or(i64::MAX))
            ),
            IntentBody::CounterLeave => matches!(
                fact.payload(),
                FactPayload::Declared(declared)
                    if declared.fact.name == crate::commerce::COUNTER_LEFT
                        && declared.fields.get("character") == Some(&i64::try_from(intent.character.0).unwrap_or(i64::MAX))
            ),
            IntentBody::TerminalOpen => matches!(
                fact.payload(),
                FactPayload::Declared(declared)
                    if declared.fact.name == crate::commerce::PRICE_OBSERVED
                        && declared.fields.get("observer") == Some(&i64::try_from(intent.character.0).unwrap_or(i64::MAX))
            ),
            IntentBody::ContainersRestage => matches!(
                fact.payload(),
                FactPayload::Declared(declared)
                    if declared.fact.name == crate::cargo::PREPARATION_STARTED
                        && declared.fields.get("container").is_some_and(|container| {
                            u64::try_from(*container).ok().is_some_and(|container| {
                                self.log.state().cargo.carrier_of_container(EntityId(container))
                                    == Some(intent.character)
                            })
                        })
            ),
            IntentBody::HandlingBegin { .. }
            | IntentBody::HandlingTransfer { .. }
            | IntentBody::HandlingPlace { .. }
            | IntentBody::HandlingComplete { .. }
            | IntentBody::HandlingCancel { .. }
            | IntentBody::RampCommand { .. }
            | IntentBody::ContainerUnlock { .. } => matches!(
                fact.payload(),
                FactPayload::Declared(declared)
                    if Cargo::is_handling_fact(&declared.fact.name)
            ),
            IntentBody::BasketSubmit { vessel, .. } => matches!(
                fact.payload(),
                FactPayload::Declared(declared)
                    if (declared.fact.name == crate::delivery::PART_ACCEPTED
                        || declared.fact.name == crate::delivery::CONTRACT_ACCEPTED)
                        && declared.fields.get("character") == Some(&i64::try_from(intent.character.0).unwrap_or(i64::MAX))
                        && declared.fields.get("ship") == Some(&i64::try_from(vessel.0).unwrap_or(i64::MAX))
            ),
            IntentBody::DeliveryDocumentsPresent {
                contract,
                destination,
                good,
                quantity,
                container,
            } => matches!(
                fact.payload(),
                FactPayload::Declared(declared)
                    if declared.fact.name == crate::delivery::DOCUMENTS_PRESENTED
                        && declared.fields.get("contract")
                            == Some(&i64::try_from(contract.0).unwrap_or(i64::MAX))
                        && declared.fields.get("destination")
                            == Some(&i64::try_from(destination.0).unwrap_or(i64::MAX))
                        && declared.fields.get("good") == Some(good)
                        && declared.fields.get("quantity") == Some(quantity)
                        && declared.fields.get("container")
                            == Some(&i64::try_from(container.0).unwrap_or(i64::MAX))
                        && fact.executor() == Some(intent.character)
            ),
            IntentBody::DeliveryInspectionRequest { contract } => matches!(
                fact.payload(),
                FactPayload::Declared(declared)
                    if declared.fact.name == crate::delivery::INSPECTION_REQUESTED
                        && declared.fields.get("contract")
                            == Some(&i64::try_from(contract.0).unwrap_or(i64::MAX))
                        && fact.executor() == Some(intent.character)
            ),
            IntentBody::DeliveryCargoSeize { contract } => matches!(
                fact.payload(),
                FactPayload::Declared(declared)
                    if declared.fact.name == crate::delivery::CARGO_SEIZED
                        && declared.fields.get("contract")
                            == Some(&i64::try_from(contract.0).unwrap_or(i64::MAX))
                        && fact.executor() == Some(intent.character)
            ),
            IntentBody::DeliveryContractClosePartial { contract } => matches!(
                fact.payload(),
                FactPayload::Declared(declared)
                    if declared.fact.name == crate::delivery::CONTRACT_COMPLETED
                        && declared.fields.get("contract")
                            == Some(&i64::try_from(contract.0).unwrap_or(i64::MAX))
                        && fact.executor() == Some(intent.character)
            ),
            IntentBody::SystemControlActivate { .. } => false,
            IntentBody::PersonalItemTransfer { item, destination } => match fact.payload() {
                FactPayload::PersonalItemTransferred {
                    item: fact_item,
                    to,
                    ..
                } => fact_item == item && to == destination,
                FactPayload::Declared(taken) if taken.fact.name == "character.uniform.taken" => {
                    let id = |id: EntityId| i64::try_from(id.0).ok();
                    *destination == crate::personal_items::ItemLocation::Carried(intent.character)
                        && taken.fields.get("taker").copied() == id(intent.character)
                        && crate::personal_items::initial_uniform_owner(*item)
                            .is_some_and(|victim| taken.fields.get("victim").copied() == id(victim))
                }
                _ => false,
            },
            IntentBody::PersonalItemEquip { item } => matches!(
                fact.payload(),
                FactPayload::PersonalItemEquipmentChanged { wearer, current, .. }
                    if *wearer == intent.character && current == item
            ),
        };
        if same {
            IntentStatus::Same(fact)
        } else {
            IntentStatus::Different(fact)
        }
    }

    /// Submits an authenticated intention at `tick`. Accepted, it produces a
    /// fact emitted by the intent validator, whose executor is the acting character
    /// and whose `produced_by` is the intention; refused, it produces no
    /// fact and returns the reason.
    pub fn submit_intent(&mut self, tick: u64, intent: &Intent) -> Result<&Fact, IntentRejection> {
        // The deadlines reached at this tick run before the intention.
        self.reach(tick).map_err(IntentRejection::Log)?;
        match &intent.body {
            // The player leaving or coming back is a fact of its own, whatever the character
            // undergoes.
            IntentBody::Rest { rest } if *rest != crate::needs::Rest::Asleep => {
                return self.change_rest(tick, intent, *rest);
            }
            IntentBody::Recover => return self.recover(tick, intent),
            _ => {}
        }
        if self.crew_hp(intent.character) == Some(0) {
            return Err(IntentRejection::Projectile("character.dead"));
        }
        if self
            .needs_of(intent.character, tick)
            .is_some_and(|needs| needs.rest == crate::needs::Rest::Asleep)
            && !matches!(
                &intent.body,
                IntentBody::StationPresence { .. }
                    | IntentBody::StationPoliceContact { .. }
                    | IntentBody::StationPoliceEscort { .. }
                    | IntentBody::Rest { .. }
            )
        {
            return Err(IntentRejection::Needs("character.asleep"));
        }
        if self.log.state().contacts.states.values().any(|state| {
            state.kind == crate::contact::PLAYER
                && state.target == intent.character.0
                && state.until > tick
        }) && !matches!(
            &intent.body,
            IntentBody::StationPresence { .. } | IntentBody::StationPoliceContact { .. }
        ) {
            return Err(IntentRejection::Projectile("character.knocked_out"));
        }
        if self.character_cuffed(intent.character)
            && !matches!(
                &intent.body,
                IntentBody::StationPresence { .. }
                    | IntentBody::StationPoliceEscort { .. }
                    | IntentBody::StationPoliceBail
            )
        {
            return Err(IntentRejection::Projectile("police.handcuffed"));
        }
        if intent.body.is_port_service()
            && self
                .delivery_station_for_character(intent.character)
                .is_ok_and(|station| self.wanted_at(station, intent.character).is_some())
        {
            return Err(IntentRejection::Projectile("police.wanted"));
        }
        if intent.body.is_for_the_captain() && self.is_crew_guest(intent.character) {
            return Err(IntentRejection::Crew(
                crate::intent::CrewRefusal::CaptainOnly,
            ));
        }
        let (logbook, category, claim) = match &intent.body {
            IntentBody::LogbookEntryAdd {
                logbook,
                category,
                claim,
            } => (logbook, category, claim),
            IntentBody::RoomMove { room } => return self.move_to(tick, intent, room),
            IntentBody::PersonalItemTransfer { item, destination } => {
                return self.transfer_personal_item(tick, intent, *item, destination);
            }
            IntentBody::PersonalItemEquip { item } => {
                return self.equip_personal_item(tick, intent, *item);
            }
            IntentBody::ProjectileHit { member } => {
                return self.report_projectile_hit(tick, intent, *member);
            }
            IntentBody::StationCharacterHit { handle } => {
                return self.report_station_character_hit(tick, intent, *handle);
            }
            IntentBody::Contact {
                kind,
                target,
                aux,
                station,
                room,
                shot,
                counter,
            } => {
                return self.report_contact(
                    tick, intent, *kind, *target, *aux, *station, room, *shot, *counter,
                );
            }
            IntentBody::ContactRepair {
                target,
                station,
                room,
            } => {
                return self.report_contact_repair(tick, intent, *target, *station, room);
            }
            IntentBody::StationPoliceContact { officer } => {
                return self.report_police_contact(tick, intent, *officer);
            }
            IntentBody::StationPoliceEscort {
                module,
                x_mm,
                y_mm,
                arrived,
            } => {
                return self.report_police_escort(tick, intent, *module, *x_mm, *y_mm, *arrived);
            }
            IntentBody::StationPoliceBail => return self.pay_police_bail(tick, intent),
            IntentBody::CanteenMealOrder { module } => {
                return self.order_canteen_meal(tick, intent, *module);
            }
            IntentBody::MealEaten { coffee } => return self.eat_aboard(tick, intent, *coffee),
            IntentBody::Rest { rest } => return self.change_rest(tick, intent, *rest),
            IntentBody::Recover => return self.recover(tick, intent),
            IntentBody::ClinicCareOrder { module } => {
                return self.order_clinic_care(tick, intent, *module);
            }
            IntentBody::ShopItemOrder { module, offer } => {
                return self.order_shop_item(tick, intent, *module, *offer);
            }
            IntentBody::VesselOrder {
                module,
                offer,
                trade_in,
            } => {
                return self.order_vessel(tick, intent, *module, *offer, *trade_in);
            }
            IntentBody::EquipmentOrder { module, offer } => {
                return self.order_equipment(tick, intent, *module, *offer);
            }
            IntentBody::CrewInvite { character } => {
                return self.invite_crew(tick, intent, *character);
            }
            IntentBody::CrewInviteAnswer { accepted } => {
                return self.answer_invitation(tick, intent, *accepted);
            }
            IntentBody::CrewLeave => return self.leave_crew(tick, intent),
            IntentBody::CrewDismiss { member } => {
                return self.dismiss_crew(tick, intent, *member);
            }
            IntentBody::VesselCommand { module, vessel } => {
                return self.command_vessel(tick, intent, *module, *vessel);
            }
            IntentBody::Door {
                station,
                first,
                second,
                side,
                generation,
                action,
            } => {
                return self.report_door_action(
                    tick,
                    intent,
                    *station,
                    first,
                    second,
                    *side,
                    *generation,
                    *action,
                );
            }
            IntentBody::StationShotFired { module, x_mm, y_mm } => {
                return self.report_station_shot(tick, intent, *module, *x_mm, *y_mm);
            }
            IntentBody::StationPresence {
                module,
                x_mm,
                y_mm,
                armed,
                present,
            } => {
                return self.report_station_presence(
                    tick,
                    intent,
                    *module,
                    (*x_mm, *y_mm),
                    *armed,
                    *present,
                );
            }
            IntentBody::StationPasserHit { slot, x_mm, y_mm } => {
                return self.report_station_passer_hit(tick, intent, *slot, *x_mm, *y_mm);
            }
            IntentBody::QuestAccept { request } => {
                return self.accept_quest(tick, intent, *request);
            }
            IntentBody::QuestDeliver { request } => {
                return self.deliver_quest(tick, intent, *request);
            }
            IntentBody::ClerkHit { counter } => {
                return self.report_clerk_hit(tick, intent, *counter, None);
            }
            IntentBody::FactionClerkHit { counter, issuer } => {
                return self.report_clerk_hit(tick, intent, *counter, Some(*issuer));
            }
            IntentBody::CrewOrder {
                member,
                command,
                by_intercom,
            } => {
                return self.order_crew(tick, intent, *member, command, *by_intercom);
            }
            IntentBody::DepartureOrder {
                destination,
                acceleration_mm_s2,
            } => return self.order_departure(tick, intent, destination, *acceleration_mm_s2),
            IntentBody::NavReset => return self.reset_nav(tick, intent),
            IntentBody::TransponderSet { on } => {
                let was_on = |state: &Interceptions, vessel| !state.is_silent(vessel);
                return self.switch(tick, intent, *on, was_on, Interceptions::transponder_set);
            }
            IntentBody::RadarSet { on } => {
                let was_on = |state: &Interceptions, vessel| !state.is_passive(vessel);
                return self.switch(tick, intent, *on, was_on, Interceptions::radar_set);
            }
            IntentBody::VesselJoin {
                registration,
                acceleration_mm_s2,
            } => return self.order_join(tick, intent, registration, *acceleration_mm_s2),
            IntentBody::VesselCircle {
                radius_m,
                lap_s,
                retrograde,
            } => return self.order_circle(tick, intent, [*radius_m, *lap_s], *retrograde),
            IntentBody::ThrustCommand { manual } => {
                return self.command_thrust(tick, intent, *manual);
            }
            IntentBody::RefuelRequest => return self.request_refuel(tick, intent),
            IntentBody::FuelGive {
                registration,
                quantity,
            } => return self.give_fuel(tick, intent, registration, *quantity),
            IntentBody::TorpedoLaunch => return self.launch_torpedo(tick, intent),
            IntentBody::InterceptionResolve { outcome, damage } => {
                return self.resolve_interception(tick, intent, *outcome, *damage);
            }
            IntentBody::JumpOrder {
                destination,
                overdrive_pct,
                orbit,
            } => {
                return self.order_jump(tick, intent, destination, (*overdrive_pct, *orbit));
            }
            IntentBody::ClearanceOrder {
                destination,
                acceleration_mm_s2,
                distance_m,
            } => {
                return self.order_clearance(
                    tick,
                    intent,
                    destination,
                    *acceleration_mm_s2,
                    *distance_m,
                );
            }
            IntentBody::CargoLoad {
                container,
                good,
                quantity,
                executor,
            } => return self.cargo_load(tick, intent, *container, *good, *quantity, *executor),
            IntentBody::CargoUnload {
                container,
                quantity,
                executor,
            } => return self.cargo_unload(tick, intent, *container, *quantity, *executor),
            IntentBody::DeliveryContractAccept {
                contract,
                vessel,
                container,
                quantity,
            } => {
                return self.delivery_contract_accept(
                    tick, intent, *contract, *vessel, *container, *quantity,
                );
            }
            IntentBody::CounterEnter { counter, issuer } => {
                return self.counter_enter(tick, intent, *counter, *issuer);
            }
            IntentBody::CounterLeave => return self.counter_leave(tick, intent),
            IntentBody::TerminalOpen => return self.terminal_open(tick, intent),
            IntentBody::ContainersRestage => return self.containers_restage(tick, intent),
            IntentBody::HandlingBegin {
                container,
                direction,
                executor,
            } => return self.handling_begin(tick, intent, *container, *direction, *executor),
            IntentBody::HandlingTransfer {
                container,
                direction,
                slot,
            } => return self.handling_transfer(tick, intent, *container, *direction, *slot),
            IntentBody::HandlingPlace { task, slot } => {
                return self.handling_place(tick, intent, *task, *slot);
            }
            IntentBody::HandlingComplete { task } => {
                return self.handling_end(tick, intent, *task, false);
            }
            IntentBody::HandlingCancel { task } => {
                return self.handling_end(tick, intent, *task, true);
            }
            IntentBody::RampCommand { open } => return self.ramp_command(tick, intent, *open),
            IntentBody::ContainerUnlock { container } => {
                return self.container_unlock(tick, intent, *container);
            }
            IntentBody::BasketSubmit { vessel, lines } => {
                return self.basket_submit(tick, intent, *vessel, lines);
            }
            IntentBody::DeliveryDocumentsPresent {
                contract,
                destination,
                good,
                quantity,
                container,
            } => {
                return self.delivery_documents_present(
                    tick,
                    intent,
                    Manifest {
                        contract: *contract,
                        destination: *destination,
                        good: *good,
                        quantity: *quantity,
                        container: *container,
                    },
                );
            }
            IntentBody::DeliveryInspectionRequest { contract } => {
                return self.delivery_inspection_request(tick, intent, *contract);
            }
            IntentBody::DeliveryCargoSeize { contract } => {
                return self.delivery_cargo_seize(tick, intent, *contract);
            }
            IntentBody::DeliveryContractClosePartial { contract } => {
                return self.delivery_contract_close_partial(tick, intent, *contract);
            }
            IntentBody::SystemControlActivate { .. } => {
                return Err(IntentRejection::SystemControl(
                    "system.operation_unsupported",
                ));
            }
        };
        intent::validate(
            self.entities(),
            self.catalog(),
            intent,
            *logbook,
            category,
            claim,
        )?;
        let payload = FactPayload::LogbookEntryRecorded {
            logbook: *logbook,
            category: category.clone(),
            author: intent.character,
            content: EntryContent::Character {
                claim: claim.clone(),
            },
        };
        debug_assert!(payload.is_emitted_by_intent_validator());
        self.log
            .append_produced_by(
                tick,
                Some(intent.character),
                intent.intent_id.clone(),
                payload,
            )
            .map_err(IntentRejection::Log)
    }

    /// A move aboard (`specs/noyau/presence-a-bord.md`, section 3.3): the start of a walk,
    /// produced by the intention.
    /// Whether the character stands in the private cabin of a vessel it commands, where its
    /// locker is.
    fn at_own_locker(&self, character: EntityId) -> bool {
        let RoomOf::InRoom { vessel, room } = self.room_of(character) else {
            return false;
        };
        let state = self.log.state();
        state
            .cargo
            .class_of(vessel)
            .and_then(|class| state.catalog.vessel_class(class))
            .is_some_and(|class| {
                class
                    .plan
                    .pieces
                    .iter()
                    .any(|piece| piece.piece == room && piece.private_to_captain)
            })
            && state.presence.commands_vessel(character, vessel)
    }

    /// Moves a personal item: take it from the floor or a corpse, put it down, give it to a
    /// living character in the same room, or stow it in the commander's locker.
    fn transfer_personal_item(
        &mut self,
        tick: u64,
        intent: &Intent,
        item: crate::personal_items::ItemId,
        destination: &crate::personal_items::ItemLocation,
    ) -> Result<&Fact, IntentRejection> {
        use crate::personal_items::ItemLocation;

        let refuse = IntentRejection::PersonalItem;
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let me = intent.character;
        let RoomOf::InRoom { vessel, room } = self.room_of(me) else {
            return Err(refuse("personal_item.not_aboard"));
        };
        if self.personal_items().instance(item).is_none()
            && let Some(victim) = crate::personal_items::initial_uniform_owner(item)
        {
            if *destination != ItemLocation::Carried(me) {
                return Err(refuse("personal_item.invalid_destination"));
            }
            return self.take_corpse_uniform(tick, intent, vessel, &room, victim);
        }
        let Some(instance) = self.personal_items().instance(item).cloned() else {
            return Err(refuse("personal_item.unknown_item"));
        };
        if let Some(holder) = instance.location.holder()
            && self.personal_items().equipped(holder) == Some(Some(item))
        {
            return Err(refuse("personal_item.item_equipped"));
        }
        let here = RoomOf::InRoom {
            vessel,
            room: room.clone(),
        };
        let floor = self.floor_of(me);
        let mut owner = instance.owner;
        match (&instance.location, destination) {
            // Put down, or take from the floor the character stands on.
            (
                ItemLocation::Carried(holder),
                ItemLocation::Floor { .. } | ItemLocation::StationFloor { .. },
            ) if *holder == me && floor.as_ref() == Some(destination) => {}
            (
                ItemLocation::Floor { .. } | ItemLocation::StationFloor { .. },
                ItemLocation::Carried(taker),
            ) if *taker == me && floor.as_ref() == Some(&instance.location) => {}
            (
                ItemLocation::Floor { .. } | ItemLocation::StationFloor { .. },
                ItemLocation::Carried(taker),
            ) if *taker == me => {
                return Err(refuse("personal_item.not_reachable"));
            }
            // Give to a living character in the same room: a gift of one's own item changes
            // its owner, an item carried for someone else keeps it.
            (ItemLocation::Carried(holder), ItemLocation::Carried(receiver))
                if *holder == me && *receiver != me =>
            {
                if self.room_of(*receiver) != here || self.crew_dead_at(*receiver).is_some() {
                    return Err(refuse("personal_item.receiver_unavailable"));
                }
                if owner == me {
                    owner = *receiver;
                }
            }
            // Take from a corpse in the same room.
            (ItemLocation::Carried(holder), ItemLocation::Carried(taker))
                if *taker == me && *holder != me =>
            {
                if self.room_of(*holder) != here || self.crew_dead_at(*holder).is_none() {
                    return Err(refuse("personal_item.not_reachable"));
                }
            }
            // The commander's locker, in its private cabin.
            (ItemLocation::Carried(holder), ItemLocation::Locker(locker))
            | (ItemLocation::Locker(locker), ItemLocation::Carried(holder))
                if *holder == me && *locker == me =>
            {
                if !self.at_own_locker(me) {
                    return Err(refuse("personal_storage.not_authorized"));
                }
            }
            // The commander stows only what it holds.
            (_, ItemLocation::Locker(locker)) if *locker == me => {
                return Err(refuse("personal_storage.not_owner"));
            }
            _ => return Err(refuse("personal_item.invalid_destination")),
        }
        if !self.personal_items().has_room(destination) {
            return Err(refuse(match destination {
                ItemLocation::Locker(_) => "personal_storage.full",
                ItemLocation::Carried(holder) if *holder != me => "personal_item.receiver_full",
                _ => "personal_item.hands_full",
            }));
        }
        let fact = FactPayload::PersonalItemTransferred {
            item,
            owner,
            from: instance.location,
            to: destination.clone(),
            quantity: instance.quantity,
        };
        self.log
            .append_produced_by(tick, Some(me), intent.intent_id.clone(), fact)
            .map_err(IntentRejection::Log)
    }

    /// Takes the initial uniform of a recent corpse, in the same room or in the port where
    /// the vessel is moored. The fact keeps its original form so that older logs replay.
    fn take_corpse_uniform(
        &mut self,
        tick: u64,
        intent: &Intent,
        vessel: EntityId,
        room: &str,
        victim: EntityId,
    ) -> Result<&Fact, IntentRejection> {
        let refuse = IntentRejection::PersonalItem;
        let same_room = self.room_of(victim)
            == (RoomOf::InRoom {
                vessel,
                room: room.into(),
            });
        let place = match self.vessel_state(vessel) {
            Ok(VesselState::Moored { station })
                if !same_room && self.station_people(station).contains(&victim) =>
            {
                station
            }
            _ if same_room => self
                .entities()
                .vessel_place(vessel)
                .ok_or(refuse("personal_item.not_aboard"))?,
            _ => return Err(refuse("personal_item.not_reachable")),
        };
        let death = self
            .crew_dead_at(victim)
            .ok_or(refuse("personal_item.not_reachable"))?;
        if tick.saturating_sub(death) >= 120_000u64.div_ceil(TickDuration::REGION_DEFAULT_MS) {
            return Err(refuse("uniform.corpse_expired"));
        }
        if self.personal_items().legacy_uniform_taken(victim) {
            return Err(refuse("uniform.already_taken"));
        }
        let hands = crate::personal_items::ItemLocation::Carried(intent.character);
        if !self.personal_items().has_room(&hands) {
            return Err(refuse("personal_item.hands_full"));
        }
        let (uniform, _) = self
            .initial_affiliation_of(victim)
            .ok_or(refuse("personal_item.unknown_item"))?;
        let id = |id: EntityId| i64::try_from(id.0).unwrap_or(i64::MAX);
        let payload = FactPayload::Declared(crate::rule::DeclaredFact {
            fact: crate::rule::TypeRef {
                name: "character.uniform.taken".into(),
                version: 1,
            },
            fields: [
                ("taker".into(), id(intent.character)),
                ("victim".into(), id(victim)),
                ("uniform".into(), id(uniform)),
                (crate::cargo::VESSEL_FIELD.into(), id(vessel)),
                ("place".into(), id(place)),
            ]
            .into_iter()
            .collect(),
        });
        self.log
            .append_produced_by(
                tick,
                Some(intent.character),
                intent.intent_id.clone(),
                payload,
            )
            .map_err(IntentRejection::Log)
    }

    /// Equips a carried item, the character's own initial uniform, or civilian clothing
    /// (`None`), anywhere aboard.
    fn equip_personal_item(
        &mut self,
        tick: u64,
        intent: &Intent,
        item: Option<crate::personal_items::ItemId>,
    ) -> Result<&Fact, IntentRejection> {
        let refuse = IntentRejection::PersonalItem;
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let me = intent.character;
        if !matches!(self.room_of(me), RoomOf::InRoom { .. }) {
            return Err(refuse("personal_item.not_aboard"));
        }
        if let Some(item) = item {
            let own_initial = item == crate::personal_items::initial_uniform_item(me)
                && self.personal_items().instance(item).is_none()
                && self.initial_affiliation_of(me).is_some();
            if !own_initial {
                let instance = self
                    .personal_items()
                    .instance(item)
                    .ok_or(refuse("personal_item.unknown_item"))?;
                if !self.personal_items().carries(me, item) {
                    return Err(refuse("personal_item.not_carried"));
                }
                if !self
                    .personal_items()
                    .type_definition(instance.item_type)
                    .is_some_and(|definition| definition.equipable)
                {
                    return Err(refuse("personal_item.not_equipable"));
                }
            }
        }
        let previous = self.personal_items().equipped(me).flatten();
        let fact = FactPayload::PersonalItemEquipmentChanged {
            wearer: me,
            previous,
            current: item,
        };
        self.log
            .append_produced_by(tick, Some(me), intent.intent_id.clone(), fact)
            .map_err(IntentRejection::Log)
    }

    fn move_to(
        &mut self,
        tick: u64,
        intent: &Intent,
        room: &str,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let state = self.log.state();
        if let RoomOf::InRoom {
            vessel,
            room: ref current,
        } = self.room_of(intent.character)
            && self.vessel_door_broken(vessel, current, room)
        {
            return Err(IntentRejection::Projectile("door.needs_repair"));
        }
        let payload = state
            .presence
            .walk(intent.character, room, tick, &state.catalog, |vessel| {
                state.cargo.class_of(vessel)
            })
            .map_err(IntentRejection::Move)?;
        debug_assert!(payload.is_emitted_by_intent_validator());
        self.log
            .append_produced_by(
                tick,
                Some(intent.character),
                intent.intent_id.clone(),
                payload,
            )
            .map_err(IntentRejection::Log)
    }

    fn projectile_target(&self, vessel: EntityId, member: u64) -> Option<EntityId> {
        let index = usize::try_from(member.checked_sub(1)?).ok()?;
        self.entities()
            .crew_of(vessel)
            .nth(index)
            .map(|(id, _)| *id)
    }

    fn station_character_target(&self, station: EntityId, handle: u64) -> Option<EntityId> {
        let index = usize::try_from(handle.checked_sub(1)?).ok()?;
        if let Some(drawn) = index.checked_sub(DRAWN_OFFICER_HANDLES) {
            let officers = self.log.state().port_incidents.officers_of(station);
            return officers.get(drawn).copied();
        }
        self.station_people(station).get(index).copied()
    }

    /// The characters of a station, then the inhabitants a quest materialized there
    /// (`specs/noyau/quete-du-colis-personnel.md`, QC-R6, QC-R14), in handle order.
    fn station_people(&self, station: EntityId) -> Vec<EntityId> {
        let mut inhabitants: Vec<EntityId> = self
            .log
            .state()
            .quests
            .inhabitants()
            .filter(|(_, at)| *at == station)
            .map(|(id, _)| id)
            .collect();
        inhabitants.sort_unstable();
        inhabitants.dedup();
        self.characters_at(station)
            .iter()
            .map(|(id, _)| *id)
            .chain(inhabitants)
            .chain(
                self.log
                    .state()
                    .port_incidents
                    .officers_of(station)
                    .iter()
                    .copied(),
            )
            .collect()
    }

    /// The officers of a station with their handles: those of the starting world, then those
    /// drawn from its inhabitants, whose handles never move when a quest inhabitant leaves.
    fn police_officers(&self, station: EntityId) -> Vec<(u64, EntityId)> {
        let own = self
            .characters_at(station)
            .into_iter()
            .map(|(id, _)| id)
            .enumerate();
        let drawn = self
            .log
            .state()
            .port_incidents
            .officers_of(station)
            .iter()
            .enumerate()
            .map(|(index, id)| (DRAWN_OFFICER_HANDLES + index, *id));
        own.chain(drawn)
            .map(|(index, id)| (index as u64 + 1, id))
            .collect()
    }

    /// The living officers who answer in the port: the reinforcements called for the open
    /// incident, or the two of the patrol.
    fn police_on_duty(&self, station: EntityId) -> Vec<(u64, EntityId)> {
        let incidents = &self.log.state().port_incidents;
        let open = incidents.police_at(station).filter(|police| !police.closed);
        let deployed = incidents.deployed_at(station);
        let mut officers = self.police_officers(station);
        if open.is_some_and(|police| police.wave > 0) {
            officers.retain(|(_, id)| deployed.contains(id));
        } else {
            // Whoever dies during the incident is not replaced by an officer off duty.
            officers.retain(|(_, id)| {
                self.crew_dead_at(*id)
                    .is_none_or(|death| open.is_some_and(|police| death >= police.alert_tick))
            });
            officers.truncate(PATROL);
        }
        officers.retain(|(_, id)| self.crew_hp(*id) != Some(0));
        officers
    }

    /// The officers seen in the port, with handle and name: those on duty and the dead.
    pub fn police_seen(&self, station: EntityId) -> Vec<(u64, EntityId, String)> {
        let on_duty = self.police_on_duty(station);
        self.police_officers(station)
            .into_iter()
            .filter(|(handle, id)| {
                self.crew_hp(*id) == Some(0) || on_duty.iter().any(|(duty, _)| duty == handle)
            })
            .map(|(handle, id)| {
                let name = self.entities().name_of(id).map(ToString::to_string);
                let name = name.or_else(|| self.log.state().quests.inhabitant_name(id));
                (handle, id, name.unwrap_or_default())
            })
            .collect()
    }

    /// How many officers a station can still send: one per given number of inhabitants, less
    /// those lost since the last relief.
    fn police_strength(&self, tick: u64, station: EntityId) -> usize {
        let layout = self.place_plan(station);
        let share = layout.and_then(|layout| layout["police_inhabitants_per_officer"].as_u64());
        let inhabitants: u64 = self
            .log
            .state()
            .population
            .cohorts()
            .filter(|(_, cohort)| cohort.station == station)
            .filter_map(|(_, cohort)| u64::try_from(cohort.headcount).ok())
            .sum();
        let whole = share
            .filter(|share| *share > 0)
            .map_or(0, |share| inhabitants / share);
        let whole = usize::try_from(whole).unwrap_or(usize::MAX).max(PATROL);
        whole.saturating_sub(self.police_losses(tick, station))
    }

    /// The officers of a station who died and are not relieved yet.
    fn police_losses(&self, tick: u64, station: EntityId) -> usize {
        let relief = self
            .place_plan(station)
            .and_then(|layout| layout["police_relief_world_ms"].as_u64())
            .map_or(u64::MAX, |relief| relief / WORLD_TICK_MS);
        self.police_officers(station)
            .into_iter()
            .filter_map(|(_, id)| self.crew_dead_at(id))
            .filter(|death| tick < death.saturating_add(relief))
            .count()
    }

    /// The authority whose officers guard a station: every place under it shares its notices.
    pub fn police_authority(&self, station: EntityId) -> EntityId {
        self.station_organization(station).unwrap_or(station)
    }

    /// The bail the authority of the station wants from the character.
    pub fn wanted_at(&self, station: EntityId, character: EntityId) -> Option<i64> {
        self.log
            .state()
            .port_incidents
            .wanted_by(self.police_authority(station), character)
    }

    /// Whether a State has a navy after the characters it wants.
    pub fn has_navy(&self, state: EntityId) -> bool {
        self.log.state().interceptions.has_navy(state)
    }

    /// The authorities that want the character, with their name and the bail.
    pub fn wanted_notices(&self, character: EntityId) -> Vec<(EntityId, String, i64)> {
        let state = self.log.state();
        state
            .port_incidents
            .wanted()
            .filter(|(_, target, _)| *target == character)
            .map(|(authority, _, bail)| {
                let name = state
                    .population
                    .organization_name(authority)
                    .or_else(|| self.entities().name_of(authority))
                    .unwrap_or_default();
                (authority, name.to_string(), bail)
            })
            .collect()
    }

    /// Whether the character walks inside the port of a station, in any of its rooms: a
    /// requester, or a recipient, waits in a public room of the port (QC-R6, QC-R11).
    pub fn in_station_port(&self, character: EntityId, station: EntityId) -> bool {
        self.docked_station_of(character) == Some(station)
            && self
                .port_presence(character)
                .is_some_and(|presence| presence.present && presence.station == station)
    }

    /// Accepts an open request of a quest (`specs/noyau/quete-du-colis-personnel.md`,
    /// QC-R9, QC-R10).
    fn accept_quest(
        &mut self,
        tick: u64,
        intent: &Intent,
        request: u64,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let quests = &self.log.state().quests;
        let item = quests
            .request(EntityId(request))
            .ok_or(IntentRejection::Quest("quest.unknown_request"))?;
        if item.stage != QuestStage::Offered || tick >= item.valid_until {
            return Err(IntentRejection::Quest("quest.not_open"));
        }
        let template = quests
            .template(item.template)
            .ok_or(IntentRejection::Quest("quest.unknown_request"))?;
        let (requester, station) = (item.requester, item.station);
        let smuggled = item.smuggled;
        let (parcel_type, delay) = (template.parcel_type, template.delay_ticks);
        if !self.in_station_port(intent.character, station) {
            return Err(IntentRejection::Quest("quest.not_in_hall"));
        }
        if self.crew_dead_at(requester).is_some() {
            return Err(IntentRejection::Quest("quest.requester_absent"));
        }
        let hands = crate::personal_items::ItemLocation::Carried(intent.character);
        if parcel_type.is_some() && !self.personal_items().has_room(&hands) {
            return Err(IntentRejection::PersonalItem("personal_item.hands_full"));
        }
        if let Some(goods) = smuggled {
            return self.accept_smuggling(
                tick,
                intent,
                (request, requester, station),
                goods,
                delay,
            );
        }
        let parcel = parcel_type.map(|kind| {
            [
                ("parcel", QuestRequest::parcel(EntityId(request))),
                ("parcel_type", kind.0),
            ]
        });
        let payload = FactPayload::Declared(crate::quest::declared(
            crate::quest::ACCEPTED,
            [
                ("request", request),
                ("character", intent.character.0),
                ("requester", requester.0),
                ("due", tick.saturating_add(delay)),
            ]
            .into_iter()
            .chain(parcel.into_iter().flatten()),
        ));
        debug_assert!(payload.is_emitted_by_intent_validator());
        self.log
            .append_produced_by(
                tick,
                Some(intent.character),
                intent.intent_id.clone(),
                payload,
            )
            .map_err(IntentRejection::Log)
    }

    /// Accepts to carry goods without papers: the request and a contract only its carrier knows,
    /// whose containers are prepared at once.
    fn accept_smuggling(
        &mut self,
        tick: u64,
        intent: &Intent,
        (request, requester, station): (u64, EntityId, EntityId),
        goods: Smuggled,
        delay: u64,
    ) -> Result<&Fact, IntentRejection> {
        let character = intent.character;
        let vessel = self
            .entities()
            .location_of(character)
            .and_then(|place| self.entities().vessel_at(place))
            .filter(|vessel| self.entities().moored_at(*vessel) == Some(station))
            .ok_or(IntentRejection::Quest("quest.no_vessel"))?;
        let state = self.log.state();
        if state.unpromised_stock(station, goods.good) < goods.quantity {
            return Err(IntentRejection::Quest("quest.goods_gone"));
        }
        let overflow = IntentRejection::Delivery(DeliveryError::Overflow);
        let offer = state.delivery.next_generated_id().ok_or(overflow)?;
        let part = EntityId(offer.0 + 1);
        let due = tick.saturating_add(delay);
        let amount = |value: i64| value.unsigned_abs();
        let accepted = crate::quest::declared(
            crate::quest::ACCEPTED,
            [
                ("request", request),
                ("character", character.0),
                ("requester", requester.0),
                ("due", due),
                ("contract", part.0),
            ],
        );
        let contract = crate::quest::declared(
            crate::delivery::CONTRACT_DECLARED,
            [
                ("contract", offer.0),
                ("offer_station", station.0),
                ("destination", goods.destination.0),
                ("good", amount(goods.good)),
                ("quantity", amount(goods.quantity)),
                ("payment", amount(goods.payment)),
            ],
        );
        let mut taken = crate::quest::declared(
            crate::delivery::PART_ACCEPTED,
            [
                ("offer", offer.0),
                ("part", part.0),
                ("character", character.0),
                ("ship", vessel.0),
                ("quantity", amount(goods.quantity)),
                ("payment", amount(goods.payment)),
                ("deposit", 0),
                ("beneficiary", character.0),
                ("due_at", due),
            ],
        );
        taken.fact.version = crate::delivery::PART_ACCEPTED_V2;
        self.append_with_rules(
            tick,
            Some(character),
            Some(crate::fact::Producer::Intent(intent.intent_id.clone())),
            [accepted, contract, taken.clone()]
                .map(FactPayload::Declared)
                .into(),
        )
        .map_err(IntentRejection::Log)?;
        self.pack_part(tick, offer, &taken)?;
        self.intent_fact(intent)
    }

    /// The goods the State of `station` forbids to bring in from another State.
    pub fn prohibited_goods(&self, station: EntityId) -> Vec<i64> {
        let state = self.log.state();
        state
            .interceptions
            .state_of(station)
            .into_iter()
            .flat_map(|authority| state.customs.prohibited(authority))
            .collect()
    }

    /// What a quest gives once done, known as soon as it is offered.
    pub fn quest_reward(&self, request: EntityId) -> Option<QuestReward> {
        self.log.state().quests.reward(self.log.seed(), request)
    }

    /// The item type the requester of a quest asks for, if it does not entrust a parcel.
    pub fn quest_wanted(&self, request: EntityId) -> Option<crate::ItemTypeId> {
        self.log
            .state()
            .quests
            .wanted_type(self.log.seed(), request)
    }

    /// The names of the band a quest asks to drive away, of the place it is reported near and of
    /// the State that asks for it.
    pub fn quest_target(&self, request: EntityId) -> Option<[String; 3]> {
        let state = self.log.state();
        let hunt = state.quests.request(request)?.hunt?;
        let band = state.population.organization_name(hunt.band)?;
        let asking = state.interceptions.state_of(hunt.place)?;
        let asking = state.population.organization_name(asking)?;
        Some([
            band.into(),
            self.place_name(hunt.place)?.into(),
            asking.into(),
        ])
    }

    /// The item the character has to hand over to go on with a quest, among those it carries:
    /// the parcel, then its reply, or any item of the type asked for.
    pub fn quest_item(&self, character: EntityId, request: EntityId) -> Option<crate::ItemId> {
        let quests = &self.log.state().quests;
        let stage = quests.request(request)?.stage;
        let carried = crate::personal_items::ItemLocation::Carried(character);
        if let Some(wanted) = self.quest_wanted(request) {
            return self
                .personal_items()
                .instances()
                .find(|item| item.item_type == wanted && item.location == carried)
                .map(|item| item.id);
        }
        let expected = match stage {
            QuestStage::Accepted => QuestRequest::parcel(request),
            QuestStage::Answered => QuestRequest::reply(request),
            _ => return None,
        };
        self.personal_items()
            .instance(crate::ItemId(expected))
            .filter(|item| item.location == carried)
            .map(|item| item.id)
    }

    /// `credits` whole credits, at the scale of the unit of the accounts.
    fn credit_amount(&self, credits: u64) -> Option<i64> {
        let decimals = u32::try_from(self.credit_unit()?.1).ok()?;
        i64::try_from(credits)
            .ok()?
            .checked_mul(10_i64.checked_pow(decimals)?)
            .filter(|amount| *amount > 0)
    }

    /// Hands over what an accepted quest asks for: the parcel to its recipient, who may send a
    /// reply back, the reply or the item asked for to the requester
    /// (`specs/noyau/quete-du-colis-personnel.md`, QC-R11 to QC-R14).
    fn deliver_quest(
        &mut self,
        tick: u64,
        intent: &Intent,
        request: u64,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let id = EntityId(request);
        let item = self
            .log
            .state()
            .quests
            .request(id)
            .ok_or(IntentRejection::Quest("quest.unknown_request"))?;
        let Some((character, due)) = (item.accepted)
            .filter(|_| matches!(item.stage, QuestStage::Accepted | QuestStage::Answered))
        else {
            return Err(IntentRejection::Quest("quest.not_accepted"));
        };
        if character != intent.character {
            return Err(IntentRejection::Quest("quest.not_accepted"));
        }
        if tick >= due {
            return Err(IntentRejection::Quest("quest.overdue"));
        }
        let (stage, template) = (item.stage, item.template);
        let (recipient, station) = item.meeting();
        if !self.in_station_port(intent.character, station) {
            return Err(IntentRejection::Quest("quest.not_in_hall"));
        }
        if self.crew_dead_at(recipient).is_some() {
            return Err(IntentRejection::Quest("quest.recipient_absent"));
        }
        let handed = self
            .quest_item(intent.character, id)
            .ok_or(IntentRejection::Quest("quest.parcel_not_carried"))?;
        let quests = &self.log.state().quests;
        let given = [
            ("request", request),
            ("character", intent.character.0),
            ("parcel", handed.0),
            ("recipient", recipient.0),
        ];
        let reply = (quests.template(template))
            .and_then(|template| template.reply_type)
            .filter(|_| stage == QuestStage::Accepted);
        let mut bill = None;
        let fact = if let Some(reply) = reply {
            let entrusted = [("reply", QuestRequest::reply(id)), ("reply_type", reply.0)];
            crate::quest::declared(
                crate::quest::REPLY_ENTRUSTED,
                given.into_iter().chain(entrusted),
            )
        } else {
            let reward = self
                .quest_reward(id)
                .ok_or(IntentRejection::Quest("quest.no_reward"))?;
            let gained = match reward {
                QuestReward::Item(kind) => [
                    ("reward", QuestRequest::reward(id)),
                    ("reward_type", kind.0),
                ]
                .to_vec(),
                QuestReward::Sum(credits) => {
                    let amount = self
                        .credit_amount(credits)
                        .ok_or(IntentRejection::Quest("quest.no_reward"))?;
                    // The inhabitants hold no account of their own: the station keeps their
                    // money, and owes the character what it cannot pay at once.
                    let sum = crate::rule::DeclaredFact {
                        fact: crate::rule::TypeRef {
                            name: crate::credit::BILL_ISSUED.into(),
                            version: 1,
                        },
                        fields: [
                            ("debtor".into(), station.0 as i64),
                            ("creditor".into(), intent.character.0 as i64),
                            ("amount".into(), amount),
                        ]
                        .into_iter()
                        .collect(),
                    };
                    self.log
                        .state()
                        .credit
                        .check_bill(&sum)
                        .map_err(|_| IntentRejection::Quest("quest.no_reward"))?;
                    bill = Some(FactPayload::Declared(sum));
                    [("amount", amount.unsigned_abs())].to_vec()
                }
            };
            crate::quest::declared(crate::quest::DELIVERED, given.into_iter().chain(gained))
        };
        let payload = FactPayload::Declared(fact);
        debug_assert!(payload.is_emitted_by_intent_validator());
        let facts = core::iter::once(payload).chain(bill).collect();
        self.append_with_rules(
            tick,
            Some(intent.character),
            Some(crate::fact::Producer::Intent(intent.intent_id.clone())),
            facts,
        )
        .map_err(IntentRejection::Log)?;
        self.intent_fact(intent)
    }

    fn docked_station_of(&self, character: EntityId) -> Option<EntityId> {
        let RoomOf::InRoom { vessel, .. } = self.room_of(character) else {
            return None;
        };
        match self.vessel_state(vessel).ok()? {
            VesselState::Moored { station } => Some(station),
            _ => None,
        }
    }

    fn port_module_size(&self, station: EntityId, module: u32) -> Option<(i64, i64)> {
        let layout = self.place_plan(station)?;
        let placed = layout["modules"]
            .as_array()?
            .iter()
            .find(|placed| placed["id"].as_u64() == Some(u64::from(module)))?;
        let rect = placed["rect"].as_array()?;
        Some((rect.get(2)?.as_i64()?, rect.get(3)?.as_i64()?))
    }

    fn port_hall_passers(&self, station: EntityId) -> Option<u32> {
        let layout = self.place_plan(station)?;
        u32::try_from(layout["hall_passers"].as_u64()?).ok()
    }

    pub fn port_hall_passer_count(&self, station: EntityId) -> u32 {
        self.port_hall_passers(station).unwrap_or(0)
    }

    /// The recorded public reception; older orbital plans used the hub by default.
    pub fn port_public_hall(&self, station: EntityId) -> u32 {
        let Some(layout) = self.place_plan(station) else {
            return 0;
        };
        if let Some(hall) = layout["public_hall"]
            .as_u64()
            .and_then(|id| u32::try_from(id).ok())
        {
            return hall;
        }
        if layout["on_ground"].as_bool() == Some(true) {
            return 0;
        }
        layout["modules"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|module| module["function"] == "moyeu")
            .and_then(|module| module["id"].as_u64())
            .and_then(|id| u32::try_from(id).ok())
            .unwrap_or(0)
    }

    pub fn port_passer_slots(&self, station: EntityId) -> Vec<(u32, u32)> {
        let public_hall = self.port_public_hall(station);
        let Some(layout) = self.place_plan(station) else {
            return Vec::new();
        };
        layout["passer_slots"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|entry| {
                Some((
                    u32::try_from(entry["slot"].as_u64()?).ok()?,
                    match u32::try_from(entry["module"].as_u64()?).ok()? {
                        0 => public_hall,
                        module => module,
                    },
                ))
            })
            .collect()
    }

    pub fn port_victims(&self, station: EntityId) -> Vec<crate::port_incident::PortVictim> {
        self.log
            .state()
            .port_incidents
            .victims_at(station)
            .collect()
    }

    pub fn port_latest_shot(&self, station: EntityId) -> Option<crate::port_incident::PortShot> {
        self.log.state().port_incidents.shot_at(station)
    }

    pub fn port_police(&self, station: EntityId) -> Option<crate::port_incident::PortPolice> {
        self.port_police_policy(station)?;
        self.log.state().port_incidents.police_at(station)
    }

    pub fn port_presence(&self, character: EntityId) -> Option<crate::port_incident::PortPresence> {
        self.log.state().port_incidents.presence(character)
    }

    /// How serious the acts of the target of the incident are (`specs/noyau/
    /// incidents-du-port-et-passants-anonymes.md`, IP-T10 to IP-T13).
    pub fn police_gravity(&self, station: EntityId) -> Option<Gravity> {
        let incidents = &self.log.state().port_incidents;
        let police = incidents.police_at(station)?;
        let officers = self.police_officers(station);
        let gravity = incidents
            .struck_at(station)
            .map(|struck| {
                let officer = matches!(struck, Struck::Character(target)
                    if officers.iter().any(|(_, officer)| *officer == target));
                if officer || self.is_struck_dead(struck) {
                    Gravity::Fatal
                } else {
                    Gravity::Serious
                }
            })
            .max();
        Some(if police.killed > 0 || police.wanted {
            Gravity::Fatal
        } else if police.fired {
            gravity.unwrap_or(Gravity::Serious).max(Gravity::Serious)
        } else {
            gravity.unwrap_or(Gravity::Harmless)
        })
    }

    fn is_struck_dead(&self, struck: Struck) -> bool {
        let hp = match struck {
            Struck::Character(target) => self.crew_hp(target),
            Struck::Clerk { counter, issuer } => issuer
                .and_then(|issuer| self.faction_clerk(counter, issuer))
                .map(|state| state.0)
                .or_else(|| self.clerk_hp(counter)),
        };
        hp == Some(0)
    }

    /// The tick until which the port of `station` is closed to the character.
    pub fn port_closed_until(&self, station: EntityId, character: EntityId) -> Option<u64> {
        let state = self.log.state();
        let customs = state
            .interceptions
            .state_of(station)
            .and_then(|authority| state.customs.closed_until(authority, character));
        state
            .port_incidents
            .banned_until(station, character)
            .max(customs)
    }

    /// What the character still owes for its fines, in thousandths of a credit.
    pub fn fines_owed(&self, character: EntityId) -> i64 {
        self.log
            .state()
            .port_incidents
            .fines()
            .filter(|(_, debtor, _)| *debtor == character)
            .fold(0, |total, (_, _, owed)| total.saturating_add(owed))
    }

    pub fn character_cuffed(&self, character: EntityId) -> bool {
        self.log
            .state()
            .port_incidents
            .police_incidents()
            .any(|police| police.cuffed && police.target == Some(character))
    }

    fn port_police_policy(&self, station: EntityId) -> Option<(u64, u64, u32)> {
        let layout = self.place_plan(station)?;
        let modules = layout["modules"].as_array()?;
        if !modules.iter().any(|module| {
            module["function"] == "poste de police" || module["function"] == "commissariat"
        }) || self.characters_at(station).is_empty()
        {
            return None;
        }
        Some((
            layout["police_arrival_real_ms"].as_u64()?,
            layout["police_warning_interval_real_ms"].as_u64()?,
            u32::try_from(layout["police_warning_count"].as_u64()?).ok()?,
        ))
    }

    fn append_police_event(
        &mut self,
        tick: u64,
        name: &str,
        fields: &[(&str, i64)],
    ) -> Result<(), FactLogError> {
        let at = tick.max(self.log.last_tick().unwrap_or(tick));
        self.log.append_caused_by(
            at,
            None,
            None,
            FactPayload::Declared(crate::rule::DeclaredFact {
                fact: crate::rule::TypeRef {
                    name: name.into(),
                    version: 1,
                },
                fields: fields
                    .iter()
                    .map(|(key, value)| ((*key).into(), *value))
                    .collect(),
            }),
        )?;
        Ok(())
    }

    /// Resolves port police perception at real-time deadlines supplied by the server clock.
    /// The kernel never reads that clock; every outcome is an ordered, replayable fact.
    pub fn advance_port_police(
        &mut self,
        tick: u64,
        k: u64,
        region_tick_ms: u64,
    ) -> Result<(), FactLogError> {
        self.advance_door_maintenance(tick, k, region_tick_ms)?;
        self.collect_fines(tick)?;
        let incidents: Vec<_> = self.log.state().port_incidents.police_incidents().collect();
        for incident in incidents {
            let Some((arrival_ms, interval_ms, warning_count)) =
                self.port_police_policy(incident.station)
            else {
                continue;
            };
            let ticks = |real_ms: u64| {
                real_ms
                    .saturating_mul(k)
                    .div_ceil(region_tick_ms.max(1))
                    .max(1)
            };
            let arrival = incident.alert_tick.saturating_add(ticks(arrival_ms));
            let interval = ticks(interval_ms);
            let station_id = i64::try_from(incident.station.0).unwrap_or(i64::MAX);
            loop {
                let current = self
                    .log
                    .state()
                    .port_incidents
                    .police_at(incident.station)
                    .unwrap_or(incident);
                // Reinforcements first walk to their target.
                let acts = u64::from(current.warnings) + u64::from(current.wave_shots);
                let due = current.wave_tick.map_or_else(
                    || {
                        incident
                            .alert_tick
                            .saturating_add(acts.saturating_mul(interval))
                    },
                    |came| came.saturating_add((acts + 1).saturating_mul(interval)),
                );
                let warning_count = self
                    .police_reinforcement(incident.station, current.wave)
                    .map_or(warning_count, |(_, warnings)| warnings);
                // No warning is due to someone who put the weapon away before the officers came.
                let threatened = current.target.is_some_and(|target| {
                    let incidents = &self.log.state().port_incidents;
                    incidents.presence(target).is_some_and(|p| p.armed)
                });
                if current.observed.is_none()
                    && tick >= arrival
                    && (arrival <= due || current.closed || current.fired || !threatened)
                {
                    let victims = self
                        .log
                        .state()
                        .port_incidents
                        .victims_at(incident.station)
                        .filter(|victim| {
                            victim.module == incident.module && victim.dead_at <= arrival
                        })
                        .count();
                    self.append_police_event(
                        arrival,
                        "station.police.reported",
                        &[
                            ("station", station_id),
                            ("module", i64::from(incident.module)),
                            ("victims", i64::try_from(victims).unwrap_or(i64::MAX)),
                        ],
                    )?;
                    continue;
                }
                if current.closed {
                    break;
                }
                if self.settle_harmless_shots(tick, &current)? {
                    break;
                }
                if self.police_on_duty(incident.station).is_empty()
                    && current.target.is_some_and(|target| {
                        self.port_presence(target)
                            .is_some_and(|p| p.station == incident.station && p.present)
                            && self.crew_hp(target) != Some(0)
                    })
                {
                    if self.reinforce(tick, &current, ticks(arrival_ms))? {
                        continue;
                    }
                    break;
                }
                if tick < due {
                    break;
                }
                let Some(character) = current.target else {
                    break;
                };
                let presence = self.log.state().port_incidents.presence(character);
                let visible = presence.is_some_and(|p| p.station == incident.station && p.present)
                    && self.crew_hp(character) != Some(0);
                if !visible {
                    self.lose_target(tick, &current, character)?;
                    break;
                }
                // Officers can master the shooter regardless of weapon state.
                if current.cuffed
                    || self.contact_active(
                        incident.station,
                        crate::contact::PLAYER,
                        character.0,
                        0,
                        tick,
                    )
                    || !presence.is_some_and(|p| p.armed)
                {
                    break;
                }
                let Some((_, officer)) = self.police_on_duty(incident.station).into_iter().next()
                else {
                    break;
                };
                // The patrol fires once and closes in; reinforcements fire until the weapon is
                // put away.
                if current.fired && current.wave == 0 {
                    break;
                }
                if current.warnings < warning_count {
                    self.append_police_event(
                        due,
                        "station.police.warned",
                        &[
                            ("station", station_id),
                            ("target", i64::try_from(character.0).unwrap_or(i64::MAX)),
                            ("number", i64::from(current.warnings + 1)),
                        ],
                    )?;
                    continue;
                }
                let RoomOf::InRoom { vessel, .. } = self.room_of(character) else {
                    break;
                };
                if self.docked_station_of(character) != Some(incident.station)
                    || self.crew_hp(character) == Some(0)
                {
                    break;
                }
                self.append_police_event(
                    due,
                    "station.police.fired",
                    &[
                        ("officer", i64::try_from(officer.0).unwrap_or(i64::MAX)),
                        ("station", station_id),
                        ("target", i64::try_from(character.0).unwrap_or(i64::MAX)),
                    ],
                )?;
                self.append_police_event(
                    due,
                    "character.projectile.hit",
                    &[
                        ("attacker", i64::try_from(officer.0).unwrap_or(i64::MAX)),
                        ("target", i64::try_from(character.0).unwrap_or(i64::MAX)),
                        (
                            crate::cargo::VESSEL_FIELD,
                            i64::try_from(vessel.0).unwrap_or(i64::MAX),
                        ),
                        ("place", station_id),
                    ],
                )?;
            }
        }
        self.relieve_officers(tick)?;
        self.stop_wanted(tick)
    }

    /// The size and the warnings of the given reinforcements of a station; the last ones
    /// described stand for all those after them.
    fn police_reinforcement(&self, station: EntityId, wave: u32) -> Option<(usize, u32)> {
        let layout = self.place_plan(station)?;
        let waves = layout["police_reinforcements"].as_array()?;
        let last = waves.len().checked_sub(1)?;
        let index = usize::try_from(wave.checked_sub(1)?).ok()?;
        let wave = &waves[index.min(last)];
        Some((
            usize::try_from(wave["officers"].as_u64()?).ok()?,
            u32::try_from(wave["warnings"].as_u64()?).ok()?,
        ))
    }

    /// Sends the next reinforcements once no officer is left standing in front of the target.
    /// A station without any left barricades itself and has the target wanted.
    fn reinforce(
        &mut self,
        tick: u64,
        incident: &PortPolice,
        delay: u64,
    ) -> Result<bool, FactLogError> {
        let station = incident.station;
        let last_loss = self
            .police_officers(station)
            .into_iter()
            .filter_map(|(_, id)| self.crew_dead_at(id))
            .max()
            .unwrap_or(0)
            .max(incident.alert_tick);
        if tick < last_loss.saturating_add(delay) {
            return Ok(false);
        }
        let wave = incident.wave + 1;
        let size = self
            .police_reinforcement(station, wave)
            .map_or(0, |(officers, _)| officers)
            .min(self.police_strength(tick, station));
        let mut sent: Vec<(EntityId, bool)> = self
            .police_officers(station)
            .into_iter()
            .map(|(_, id)| (id, false))
            .filter(|(id, _)| self.crew_hp(*id) != Some(0))
            .take(size)
            .collect();
        let missing = size - sent.len();
        sent.extend(
            self.draw_officers(tick, station, missing)?
                .into_iter()
                .map(|officer| (officer, true)),
        );
        if sent.is_empty() {
            if let Some(target) = incident.target {
                self.lose_target(tick, incident, target)?;
            }
            return Ok(false);
        }
        for (officer, drawn) in sent {
            self.deploy_officer(tick, station, officer, wave, drawn)?;
        }
        Ok(true)
    }

    fn deploy_officer(
        &mut self,
        tick: u64,
        station: EntityId,
        officer: EntityId,
        wave: u32,
        drawn: bool,
    ) -> Result<(), FactLogError> {
        self.append_police_event(
            tick,
            "station.police.deployed",
            &[
                ("station", i64::try_from(station.0).unwrap_or(i64::MAX)),
                ("officer", i64::try_from(officer.0).unwrap_or(i64::MAX)),
                ("wave", i64::from(wave)),
                ("drawn", i64::from(drawn)),
            ],
        )
    }

    /// Takes new officers out of the most numerous cohort of the station.
    fn draw_officers(
        &mut self,
        tick: u64,
        station: EntityId,
        count: usize,
    ) -> Result<Vec<EntityId>, FactLogError> {
        let first = self.log.state().port_incidents.officers_drawn() as u64;
        let Ok(context) =
            crate::rng::Context::new(crate::rng::ContextKind::Region, station.0 & ((1 << 56) - 1))
        else {
            return Ok(Vec::new());
        };
        let mut drawn = Vec::new();
        for index in 0..count as u64 {
            let cohort = self
                .log
                .state()
                .population
                .cohorts()
                .filter(|(_, cohort)| cohort.station == station && cohort.headcount > 0)
                .max_by_key(|(id, cohort)| (cohort.headcount, core::cmp::Reverse(*id)))
                .map(|(id, _)| id);
            let Some(cohort) = cohort else {
                break;
            };
            let officer = DRAWN_OFFICERS | (first + index);
            let key = crate::rng::DrawKey {
                seed: self.log.seed(),
                entity: EntityId(officer),
                context,
                local_tick: tick,
                draw_type: crate::rng::DrawType::Quest,
            };
            let name_seed = crate::rng::draw(&key, 0).map_or(officer, |raw| raw >> 1);
            let id = |value: u64| i64::try_from(value).unwrap_or(i64::MAX);
            self.append_police_event(
                tick,
                crate::quest::MATERIALIZED,
                &[
                    ("individual", id(officer)),
                    ("cohort", id(cohort.0)),
                    ("station", id(station.0)),
                    ("name_seed", id(name_seed)),
                ],
            )?;
            drawn.push(EntityId(officer));
        }
        Ok(drawn)
    }

    /// Ends the incident of a target the officers cannot reach any more. Flight saves nobody:
    /// the fine is due and the port closed all the same, and after a death the target is
    /// wanted in every place of the same authority until the bail is paid.
    fn lose_target(
        &mut self,
        tick: u64,
        incident: &PortPolice,
        target: EntityId,
    ) -> Result<(), FactLogError> {
        let station = incident.station;
        let gravity = self
            .police_gravity(station)
            .filter(|_| self.crew_hp(target) != Some(0));
        if gravity == Some(Gravity::Serious) {
            let mut facts = Vec::new();
            if incident.sanction.is_none() {
                let amount = self
                    .police_amount(station, "police_violence_fine_credits")
                    .unwrap_or(0);
                facts = self.fine(station, target, amount);
            }
            facts.push(self.expulsion(tick, station, target));
            return self.append_with_rules(tick, None, None, facts);
        }
        if gravity == Some(Gravity::Fatal)
            && let Some(amount) = self.police_bail_amount(station)
            && self.wanted_at(station, target) != Some(amount)
        {
            let authority = self.police_authority(station);
            let notice = police_fact(
                "station.police.wanted.issued",
                station,
                target,
                &[
                    ("authority", i64::try_from(authority.0).unwrap_or(i64::MAX)),
                    ("amount", amount),
                ],
            );
            self.append_with_rules(tick, None, None, vec![FactPayload::Declared(notice)])?;
        }
        self.append_police_event(
            tick,
            "station.police.cleared",
            &[("station", i64::try_from(station.0).unwrap_or(i64::MAX))],
        )
    }

    /// The port of the station closes to the character for the time the place defines.
    fn expulsion(&self, tick: u64, station: EntityId, target: EntityId) -> FactPayload {
        let closed_ticks = self
            .place_plan(station)
            .and_then(|layout| layout["police_expulsion_world_ms"].as_u64())
            .unwrap_or(0)
            / WORLD_TICK_MS;
        let until = i64::try_from(tick.saturating_add(closed_ticks)).unwrap_or(i64::MAX);
        FactPayload::Declared(police_fact(
            "station.police.expelled",
            station,
            target,
            &[("until", until)],
        ))
    }

    /// New officers take the post of the dead, the time given by the place after each loss.
    fn relieve_officers(&mut self, tick: u64) -> Result<(), FactLogError> {
        let stations: Vec<EntityId> = self
            .log
            .state()
            .port_incidents
            .police_incidents()
            .filter(|incident| incident.closed)
            .map(|incident| incident.station)
            .collect();
        for station in stations {
            let present = self.police_on_duty(station).len() + self.police_losses(tick, station);
            let missing = PATROL.saturating_sub(present);
            for officer in self.draw_officers(tick, station, missing)? {
                self.deploy_officer(tick, station, officer, 0, true)?;
            }
        }
        Ok(())
    }

    /// The officers of a port go and stop the wanted persons who walk in it.
    fn stop_wanted(&mut self, tick: u64) -> Result<(), FactLogError> {
        let wanted: Vec<EntityId> = self
            .log
            .state()
            .port_incidents
            .wanted()
            .map(|(_, target, _)| target)
            .collect();
        for target in wanted {
            let Some(presence) = self.port_presence(target).filter(|p| p.present) else {
                continue;
            };
            let station = presence.station;
            if self.crew_hp(target) == Some(0)
                || self.wanted_at(station, target).is_none()
                || self.docked_station_of(target) != Some(station)
                || self
                    .port_police(station)
                    .is_some_and(|police| !police.closed)
                || self.port_police_policy(station).is_none()
                || (self.police_on_duty(station).is_empty()
                    && self.police_strength(tick, station) == 0)
            {
                continue;
            }
            let spotted = police_fact(
                "station.police.wanted.spotted",
                station,
                target,
                &[("module", i64::from(presence.module))],
            );
            self.append_with_rules(tick, None, None, vec![FactPayload::Declared(spotted)])?;
        }
        Ok(())
    }

    /// The notice of the station's authority falls once its bail is paid, or owed.
    fn settled_notice(&self, station: EntityId, target: EntityId) -> Option<FactPayload> {
        self.wanted_at(station, target)?;
        let authority = self.police_authority(station);
        Some(FactPayload::Declared(police_fact(
            "station.police.wanted.settled",
            station,
            target,
            &[("authority", i64::try_from(authority.0).unwrap_or(i64::MAX))],
        )))
    }

    /// Once the officers are there and the weapon is put away, shots without a victim end with
    /// a reminder of the law, or with a fine for whoever they already know.
    fn settle_harmless_shots(
        &mut self,
        tick: u64,
        incident: &PortPolice,
    ) -> Result<bool, FactLogError> {
        let station = incident.station;
        let Some(target) = incident.target else {
            return Ok(false);
        };
        let incidents = &self.log.state().port_incidents;
        // A hit is reported until the tick after its shot.
        let hits_known = incidents
            .shot_at(station)
            .is_none_or(|shot| tick > shot.tick.saturating_add(1));
        let put_away = incidents
            .presence(target)
            .is_some_and(|p| p.station == station && p.present && !p.armed);
        if incident.observed.is_none()
            || !hits_known
            || !put_away
            || self.crew_hp(target) == Some(0)
            || self.police_gravity(station) != Some(Gravity::Harmless)
        {
            return Ok(false);
        }
        let amount = if incident.persisted || incidents.is_known(station, target) {
            self.police_amount(station, "police_repeat_fine_credits")
                .unwrap_or(0)
        } else {
            0
        };
        let facts = self.fine(station, target, amount);
        self.append_with_rules(tick, None, None, facts)?;
        Ok(true)
    }

    /// The facts of a fine: what was decided, then the bill of what the character can pay at
    /// once. The rest is owed to the station.
    fn fine(&self, station: EntityId, target: EntityId, amount: i64) -> Vec<FactPayload> {
        let paid = self
            .credit_available(target)
            .map_or(0, |available| available.clamp(0, amount));
        let bill = (paid > 0).then(|| police_bill(station, target, paid));
        // Without an account to bill, nothing is paid and everything stays owed.
        let bill = bill.filter(|bill| self.log.state().credit.check_bill(bill).is_ok());
        let owed = amount - bill.as_ref().map_or(0, |_| paid);
        let decided = police_fact(
            "station.police.sanctioned",
            station,
            target,
            &[("amount", amount), ("owed", owed)],
        );
        core::iter::once(decided)
            .chain(bill)
            .map(FactPayload::Declared)
            .collect()
    }

    /// Takes each unpaid fine as soon as the offender can pay it whole.
    fn collect_fines(&mut self, tick: u64) -> Result<(), FactLogError> {
        let owed: Vec<_> = self.log.state().port_incidents.fines().collect();
        for (station, target, amount) in owed {
            if self
                .credit_available(target)
                .is_none_or(|available| available < amount)
            {
                continue;
            }
            let bill = police_bill(station, target, amount);
            if self.log.state().credit.check_bill(&bill).is_err() {
                continue;
            }
            let collected = police_fact(
                "station.police.fine.collected",
                station,
                target,
                &[("amount", amount)],
            );
            let facts = [collected, bill].map(FactPayload::Declared).into();
            self.append_with_rules(tick, None, None, facts)?;
        }
        Ok(())
    }

    /// Records facts as one operation, then what the rules draw from them.
    fn append_with_rules(
        &mut self,
        tick: u64,
        actor: Option<EntityId>,
        producer: Option<crate::fact::Producer>,
        facts: Vec<FactPayload>,
    ) -> Result<(), FactLogError> {
        let at = tick.max(self.log.last_tick().unwrap_or(tick));
        let first = self.log.len();
        let recorded = self.log.append_all(at, actor, None, producer, facts)?;
        let registry = self.catalog().ledger_registry();
        for (position, fact) in (first..).zip(recorded) {
            self.apply_rules(&registry, position, fact)?;
        }
        Ok(())
    }

    fn port_modules_reachable(&self, station: EntityId, first: u32, second: u32) -> bool {
        let Some(layout) = self.place_plan(station) else {
            return false;
        };
        let Some(modules) = layout["modules"].as_array() else {
            return false;
        };
        let mut pending = vec![first];
        let mut seen = Vec::new();
        while let Some(current) = pending.pop() {
            if seen.contains(&current) {
                continue;
            }
            seen.push(current);
            if current == second {
                return true;
            }
            if let Some(module) = modules
                .iter()
                .find(|module| module["id"].as_u64() == Some(u64::from(current)))
            {
                for joint in module["joints"].as_array().into_iter().flatten() {
                    if let Some(peer) = joint["peer"].as_u64().and_then(|id| u32::try_from(id).ok())
                    {
                        pending.push(peer);
                    }
                }
            }
            if let Some(pair) = layout["lift"].as_array().filter(|pair| pair.len() == 2) {
                let a = pair[0].as_u64();
                let b = pair[1].as_u64();
                let peer = if a == Some(u64::from(current)) {
                    b
                } else if b == Some(u64::from(current)) {
                    a
                } else {
                    None
                };
                if let Some(peer) = peer.and_then(|id| u32::try_from(id).ok()) {
                    pending.push(peer);
                }
            }
        }
        false
    }

    fn port_modules_connected(&self, station: EntityId, first: u32, second: u32) -> bool {
        let Some(layout) = self.place_plan(station) else {
            return false;
        };
        if let Some(pair) = layout["lift"].as_array().filter(|pair| pair.len() == 2) {
            let a = pair[0].as_u64();
            let b = pair[1].as_u64();
            if (a == Some(u64::from(first)) && b == Some(u64::from(second)))
                || (b == Some(u64::from(first)) && a == Some(u64::from(second)))
            {
                return true;
            }
        }
        layout["modules"].as_array().is_some_and(|modules| {
            modules.iter().any(|placed| {
                placed["id"].as_u64() == Some(u64::from(first))
                    && placed["joints"].as_array().is_some_and(|joints| {
                        joints
                            .iter()
                            .any(|joint| joint["peer"].as_u64() == Some(u64::from(second)))
                    })
            })
        })
    }

    /// A physical door joint, excluding lifts and folded noncontiguous ring seams.
    fn physical_port_neighbors(layout: &serde_json::Value, from: u32) -> Vec<u32> {
        let Some(modules) = layout["modules"].as_array() else {
            return Vec::new();
        };
        let Some(module) = modules
            .iter()
            .find(|m| m["id"].as_u64() == Some(u64::from(from)))
        else {
            return Vec::new();
        };
        let rect = |m: &serde_json::Value| -> Option<[i64; 4]> {
            Some([
                m["rect"][0].as_i64()?,
                m["rect"][1].as_i64()?,
                m["rect"][2].as_i64()?,
                m["rect"][3].as_i64()?,
            ])
        };
        let Some(a) = rect(module) else {
            return Vec::new();
        };
        module["joints"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|j| {
                let id = u32::try_from(j["peer"].as_u64()?).ok()?;
                let peer = modules
                    .iter()
                    .find(|m| m["id"].as_u64() == Some(u64::from(id)))?;
                let b = rect(peer)?;
                let touching = ((a[0] + a[2] == b[0] || b[0] + b[2] == a[0])
                    && a[1] < b[1] + b[3]
                    && b[1] < a[1] + a[3])
                    || ((a[1] + a[3] == b[1] || b[1] + b[3] == a[1])
                        && a[0] < b[0] + b[2]
                        && b[0] < a[0] + a[2]);
                touching.then_some(id)
            })
            .collect()
    }

    fn local_police_post(&self, station: EntityId, from: u32) -> Option<u32> {
        let layout = self.place_plan(station)?;
        let public = self.port_public_hall(station);
        let mut pending = alloc::collections::VecDeque::from([from]);
        let mut seen = Vec::new();
        let mut reception_post = None;
        while let Some(current) = pending.pop_front() {
            if seen.contains(&current) {
                continue;
            }
            seen.push(current);
            let module = layout["modules"]
                .as_array()?
                .iter()
                .find(|m| m["id"].as_u64() == Some(u64::from(current)))?;
            if module["function"] == "commissariat" || module["function"] == "poste de police" {
                return Some(current);
            }
            if current == public
                && layout["hall_services"]
                    .as_array()
                    .is_some_and(|s| s.iter().any(|v| v == "police"))
            {
                reception_post = Some(current);
            }
            pending.extend(Self::physical_port_neighbors(layout, current));
        }
        reception_post
    }

    /// What the target of the incident pays to go free: one bail per person killed, and what
    /// the authority of the station already wanted.
    pub fn police_bail_amount(&self, station: EntityId) -> Option<i64> {
        let bail = self.police_amount(station, "police_bail_credits")?;
        let incidents = &self.log.state().port_incidents;
        let Some(police) = incidents.police_at(station).filter(|police| !police.closed) else {
            return Some(bail);
        };
        let struck = incidents
            .struck_at(station)
            .filter(|struck| self.is_struck_dead(*struck))
            .count();
        let killed = i64::from(police.killed) + i64::try_from(struck).unwrap_or(i64::MAX);
        let wanted = police
            .target
            .and_then(|target| self.wanted_at(station, target));
        // A shot at an officer is worth one bail, even without a death.
        let counted = if police.wanted { killed } else { killed.max(1) };
        Some(
            bail.saturating_mul(counted)
                .saturating_add(wanted.unwrap_or(0)),
        )
    }

    /// Amount in the credit unit's indivisible integers; the whole-credit price is world data.
    fn police_amount(&self, station: EntityId, key: &str) -> Option<i64> {
        let layout = self.place_plan(station)?;
        let decimals = u32::try_from(self.credit_unit()?.1).ok()?;
        layout[key]
            .as_i64()?
            .checked_mul(10_i64.checked_pow(decimals)?)
            .filter(|amount| *amount > 0)
    }

    fn report_police_escort(
        &mut self,
        tick: u64,
        intent: &Intent,
        module: u32,
        x_mm: i64,
        y_mm: i64,
        arrived: bool,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let station = self
            .docked_station_of(intent.character)
            .ok_or(IntentRejection::Projectile("projectile.not_at_station"))?;
        let police = self
            .port_police(station)
            .filter(|p| p.cuffed && !p.closed && !p.detained && p.target == Some(intent.character))
            .ok_or(IntentRejection::Projectile("police.no_escort"))?;
        let previous = self
            .port_presence(intent.character)
            .filter(|p| p.present && p.station == station)
            .ok_or(IntentRejection::Projectile("police.no_escort"))?;
        let (width, height) = self
            .port_module_size(station, module)
            .ok_or(IntentRejection::Projectile("projectile.unknown_room"))?;
        if !(0..width).contains(&x_mm) || !(0..height).contains(&y_mm) {
            return Err(IntentRejection::Projectile("projectile.invalid_position"));
        }
        let layout = self
            .place_plan(station)
            .ok_or(IntentRejection::Projectile("projectile.unknown_room"))?;
        // The way to the vessel may take the lift, the way to the local post never does.
        if previous.module != module
            && !Self::physical_port_neighbors(layout, previous.module).contains(&module)
            && (police.escort_post.is_some()
                || !self.port_modules_connected(station, previous.module, module))
        {
            return Err(IntentRejection::Projectile("projectile.invalid_route"));
        }
        if arrived
            && !police.escort_post.map_or_else(
                || Self::is_dock_module(layout, module),
                |post| post == module,
            )
        {
            return Err(IntentRejection::Projectile("police.not_at_post"));
        }
        let mut facts = vec![FactPayload::Declared(police_fact(
            "station.police.escort.progressed",
            station,
            intent.character,
            &[
                ("module", i64::from(module)),
                ("x_mm", x_mm),
                ("y_mm", y_mm),
                ("arrived", i64::from(arrived)),
            ],
        ))];
        if arrived && police.escort_post.is_none() {
            facts.push(self.expulsion(tick, station, intent.character));
        }
        self.append_with_rules(
            tick,
            Some(intent.character),
            Some(crate::fact::Producer::Intent(intent.intent_id.clone())),
            facts,
        )
        .map_err(IntentRejection::Log)?;
        self.intent_fact(intent)
    }

    /// Whether the module is one of those a vessel docks at.
    fn is_dock_module(layout: &serde_json::Value, module: u32) -> bool {
        layout["modules"].as_array().is_some_and(|modules| {
            modules.iter().any(|placed| {
                placed["id"].as_u64() == Some(u64::from(module)) && placed["role"] == "berth"
            })
        })
    }

    /// The station whose port module the character stands in, provided the module has this
    /// function or gathers a kiosk that has it, with the layout of that port.
    fn port_counter(
        &self,
        character: EntityId,
        module: u32,
        function: &str,
    ) -> Result<(EntityId, serde_json::Value), CounterRefusal> {
        let station = self
            .docked_station_of(character)
            .ok_or(CounterRefusal::NotPresent)?;
        self.port_presence(character)
            .filter(|p| p.present && p.station == station && p.module == module)
            .ok_or(CounterRefusal::NotPresent)?;
        let layout = self
            .place_plan(station)
            .ok_or(CounterRefusal::Unavailable)?;
        // A shop is either a module of its own or one of the kiosks a market place gathers.
        let holds = |places: &serde_json::Value| {
            places
                .as_array()
                .is_some_and(|places| places.iter().any(|place| place.as_str() == Some(function)))
        };
        if !layout["modules"].as_array().is_some_and(|modules| {
            modules.iter().any(|entry| {
                entry["id"].as_u64() == Some(u64::from(module))
                    && (entry["function"].as_str() == Some(function) || holds(&entry["places"]))
            })
        }) {
            return Err(CounterRefusal::Unavailable);
        }
        Ok((station, layout.clone()))
    }

    /// Atomically records a receipt and its payment to the station's own account.
    /// `receipt` lists the fields proper to the good; the common ones are added here.
    /// `delivered` are the facts which hand the good over.
    /// With `within_means`, the character pays what the balance allows, down to nothing.
    fn pay_port_counter(
        &mut self,
        tick: u64,
        intent: &Intent,
        (station, module): (EntityId, u32),
        (price_credits, within_means): (i64, bool),
        (receipt, details): (&str, &[(&str, i64)]),
        delivered: Vec<FactPayload>,
    ) -> Result<(), CounterRefusal> {
        let price = u64::try_from(price_credits)
            .ok()
            .and_then(|credits| self.credit_amount(credits))
            .ok_or(CounterRefusal::Unavailable)?;
        let available = self.credit_available(intent.character).unwrap_or(0).max(0);
        if available < price && !within_means {
            return Err(CounterRefusal::InsufficientFunds);
        }
        let amount = price.min(available);
        let bill = crate::rule::DeclaredFact {
            fact: crate::rule::TypeRef {
                name: crate::credit::BILL_ISSUED.into(),
                version: 1,
            },
            fields: [
                ("debtor".into(), intent.character.0 as i64),
                ("creditor".into(), station.0 as i64),
                ("amount".into(), amount),
            ]
            .into_iter()
            .collect(),
        };
        if amount > 0 {
            self.log
                .state()
                .credit
                .check_bill(&bill)
                .map_err(|_| CounterRefusal::Unavailable)?;
        }
        let receipt = FactPayload::Declared(crate::rule::DeclaredFact {
            fact: crate::rule::TypeRef {
                name: receipt.into(),
                version: 1,
            },
            fields: [
                ("station", station.0 as i64),
                ("character", intent.character.0 as i64),
                ("module", i64::from(module)),
                ("creditor", station.0 as i64),
                ("amount", amount),
            ]
            .iter()
            .chain(details)
            .map(|(field, value)| ((*field).into(), *value))
            .collect(),
        });
        let mut facts = vec![receipt];
        if amount > 0 {
            facts.push(FactPayload::Declared(bill));
        }
        facts.extend(delivered);
        let first = self.log.len();
        let recorded = self
            .log
            .append_all(
                tick,
                Some(intent.character),
                None,
                Some(crate::fact::Producer::Intent(intent.intent_id.clone())),
                facts,
            )
            .map_err(CounterRefusal::Log)?;
        let registry = self.catalog().ledger_registry();
        for (position, fact) in (first..).zip(recorded) {
            self.apply_rules(&registry, position, fact)
                .map_err(CounterRefusal::Log)?;
        }
        Ok(())
    }

    /// A meal handed over and paid. Food consumption is accounted for by the station cohort,
    /// never by this operation.
    fn order_canteen_meal(
        &mut self,
        tick: u64,
        intent: &Intent,
        module: u32,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let refuse = |refusal| match refusal {
            CounterRefusal::NotPresent => IntentRejection::Projectile("canteen.not_present"),
            CounterRefusal::Unavailable => IntentRejection::Projectile("canteen.unavailable"),
            CounterRefusal::InsufficientFunds => {
                IntentRejection::Projectile("canteen.insufficient_funds")
            }
            CounterRefusal::Log(error) => IntentRejection::Log(error),
        };
        let (station, layout) = self
            .port_counter(intent.character, module, "cantine")
            .map_err(refuse)?;
        let price = layout["canteen_price_credits"].as_i64().unwrap_or(0);
        self.pay_port_counter(
            tick,
            intent,
            (station, module),
            (price, false),
            ("station.canteen.meal.purchased", &[]),
            Vec::new(),
        )
        .map_err(refuse)?;
        self.intent_fact(intent)
    }

    /// A meal or a coffee taken aboard: free, and without effect on the stocks.
    fn eat_aboard(
        &mut self,
        tick: u64,
        intent: &Intent,
        coffee: bool,
    ) -> Result<&Fact, IntentRejection> {
        if !matches!(self.room_at(intent.character, tick), RoomOf::InRoom { .. }) {
            return Err(IntentRejection::Needs("meal.not_aboard"));
        }
        self.record_need(
            tick,
            intent,
            crate::needs::MEAL_EATEN,
            &[("coffee", i64::from(coffee))],
        )
    }

    /// The end of a rest carries the points it gave back.
    fn change_rest(
        &mut self,
        tick: u64,
        intent: &Intent,
        rest: crate::needs::Rest,
    ) -> Result<&Fact, IntentRejection> {
        let healed = if self.crew_hp(intent.character) == Some(0) {
            0
        } else {
            self.log.state().needs.healed_by(intent.character, tick)
        };
        self.record_need(
            tick,
            intent,
            crate::needs::REST_CHANGED,
            &[("rest", rest.code()), ("healed", i64::from(healed))],
        )
    }

    fn recover(&mut self, tick: u64, intent: &Intent) -> Result<&Fact, IntentRejection> {
        match self.recovers_at(intent.character) {
            Some(from) if tick >= from => {
                self.record_need(tick, intent, crate::needs::RECOVERED, &[])
            }
            Some(_) => Err(IntentRejection::Needs("character.still_down")),
            None => Err(IntentRejection::Needs("character.not_down")),
        }
    }

    fn record_need(
        &mut self,
        tick: u64,
        intent: &Intent,
        name: &str,
        details: &[(&str, i64)],
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        if self.needs_of(intent.character, tick).is_none() {
            return Err(IntentRejection::Needs("character.not_played"));
        }
        let fact = FactPayload::Declared(crate::rule::DeclaredFact {
            fact: crate::rule::TypeRef {
                name: name.into(),
                version: 1,
            },
            fields: [("character", intent.character.0 as i64)]
                .iter()
                .chain(details)
                .map(|(field, value)| ((*field).into(), *value))
                .collect(),
        });
        self.log
            .append_all(
                tick,
                Some(intent.character),
                None,
                Some(crate::fact::Producer::Intent(intent.intent_id.clone())),
                vec![fact],
            )
            .map_err(IntentRejection::Log)?;
        self.intent_fact(intent)
    }

    /// Care given on a bed of the clinic. A character short of credits is treated all the same
    /// and pays what they have.
    fn order_clinic_care(
        &mut self,
        tick: u64,
        intent: &Intent,
        module: u32,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let refuse = |refusal| match refusal {
            CounterRefusal::NotPresent => IntentRejection::Projectile("clinic.not_present"),
            CounterRefusal::Unavailable | CounterRefusal::InsufficientFunds => {
                IntentRejection::Projectile("clinic.unavailable")
            }
            CounterRefusal::Log(error) => IntentRejection::Log(error),
        };
        let (station, layout) = self
            .port_counter(intent.character, module, "clinique")
            .map_err(refuse)?;
        let price = layout["clinic_price_credits"].as_i64().unwrap_or(0);
        self.pay_port_counter(
            tick,
            intent,
            (station, module),
            (price, true),
            ("station.clinic.care.purchased", &[]),
            Vec::new(),
        )
        .map_err(refuse)?;
        self.intent_fact(intent)
    }

    /// The vessel `character` commands or serves aboard, when it owns it and it lies at
    /// `station`.
    fn own_vessel_at(
        &self,
        character: EntityId,
        station: EntityId,
    ) -> Result<EntityId, IntentRejection> {
        let refuse = |reason| Err(IntentRejection::Shipyard(reason));
        let state = self.log.state();
        let Some(vessel) = state.presence.routine.vessel_of(character) else {
            return refuse("shipyard.no_vessel");
        };
        if state.rescue.owner_of(vessel) != Some(character) {
            return refuse("shipyard.not_owner");
        }
        if self.vessel_state(vessel) != Ok(VesselState::Moored { station }) {
            return refuse("shipyard.vessel_away");
        }
        Ok(vessel)
    }

    /// The character's own vessel at `station` with nothing nor nobody else left aboard: what a
    /// shipyard takes back.
    fn vessel_to_trade(
        &self,
        character: EntityId,
        station: EntityId,
    ) -> Result<EntityId, IntentRejection> {
        let refuse = |reason| Err(IntentRejection::Shipyard(reason));
        let vessel = self.own_vessel_at(character, station)?;
        let state = self.log.state();
        if state
            .entities
            .crew_of(vessel)
            .any(|(member, _)| *member != character)
        {
            return refuse("shipyard.crew_aboard");
        }
        if !state.cargo.containers_of(vessel).is_empty() {
            return refuse("shipyard.cargo_aboard");
        }
        if state.personal_items.lies_aboard(vessel) {
            return refuse("shipyard.items_aboard");
        }
        Ok(vessel)
    }

    /// What a shipyard gives for a vessel: half of what one of its class sells for new.
    fn trade_in_credits(&self, vessel: EntityId) -> Result<u64, IntentRejection> {
        let state = self.log.state();
        let class = state.cargo.class_of(vessel);
        self.shipyard()
            .offers()
            .find(|(_, offer)| {
                let preset = state.catalog.preset(&offer.vessel_preset);
                preset.map(|preset| preset.vessel_class.as_str()) == class
            })
            .map(|(_, offer)| offer.price_credits / 2)
            .ok_or(IntentRejection::Shipyard("shipyard.class_not_taken"))
    }

    /// The part `character` plays in its present crew, which it keeps aboard another vessel.
    fn crew_role(&self, character: EntityId) -> Option<String> {
        let state = self.log.state();
        let vessel = state.presence.routine.vessel_of(character)?;
        state
            .entities
            .crew_of(vessel)
            .find(|(member, _)| **member == character)
            .and_then(|(_, role)| role.clone())
    }

    /// A vessel bought at the shipyard the character stands in: it waits at a free dock of
    /// the port, its buyer in command.
    fn order_vessel(
        &mut self,
        tick: u64,
        intent: &Intent,
        module: u32,
        offer: u64,
        trade_in: bool,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let sold = self
            .shipyard()
            .offer(offer)
            .cloned()
            .ok_or(IntentRejection::Shipyard("shipyard.unknown_offer"))?;
        let (station, _) = self
            .port_counter(intent.character, module, &sold.shop)
            .map_err(shipyard_refusal)?;
        self.no_guest_left_behind(intent.character)?;
        let traded = if trade_in {
            Some(self.vessel_to_trade(intent.character, station)?)
        } else {
            None
        };
        let unavailable = || IntentRejection::Shipyard("shipyard.unavailable");
        let role = self.crew_role(intent.character);
        let state = self.log.state();
        let class_id = &state
            .catalog
            .preset(&sold.vessel_preset)
            .ok_or_else(unavailable)?
            .vessel_class;
        let hull = state
            .catalog
            .vessel_class(class_id)
            .ok_or_else(unavailable)?
            .plan
            .hull;
        let dock = crate::flight::delivery_dock(hull, station, traded, &state.around_flight())
            .ok_or(IntentRejection::Shipyard("shipyard.no_free_dock"))?;
        let fuel = state
            .flight
            .tank_capacity_property()
            .and_then(|property| state.cargo.class_value(class_id, property));
        let vessel = state.shipyard.next_vessel();
        let delivered = state
            .shipyard
            .build(
                &sold,
                &state.catalog,
                crate::shipyard::Delivery {
                    station,
                    dock: Some(dock),
                    buyer: intent.character,
                    role,
                    fuel,
                },
            )
            .ok_or_else(unavailable)?;
        let code = |value: u64| i64::try_from(value).unwrap_or(i64::MAX);
        let price = match traded {
            Some(former) => sold
                .price_credits
                .checked_sub(self.trade_in_credits(former)?)
                .filter(|price| *price > 0)
                .ok_or(IntentRejection::Shipyard("shipyard.trade_in_above_price"))?,
            None => sold.price_credits,
        };
        self.pay_port_counter(
            tick,
            intent,
            (station, module),
            (code(price), false),
            (
                crate::shipyard::VESSEL_PURCHASED,
                &[
                    ("offer", code(offer)),
                    ("vessel_id", code(vessel.0)),
                    ("traded_vessel", traded.map_or(0, |vessel| code(vessel.0))),
                ],
            ),
            delivered,
        )
        .map_err(shipyard_refusal)?;
        self.intent_fact(intent)
    }

    /// What fitting an onboard system aboard `vessel` costs: the parts it takes, the former ones
    /// it replaces and the price left once the shipyard has taken those at half their new price.
    fn equipment_deal(
        &self,
        vessel: EntityId,
        offer: &crate::shipyard::EquipmentOffer,
    ) -> Result<(usize, Vec<&str>, u64), IntentRejection> {
        let refuse = |reason| Err(IntentRejection::Shipyard(reason));
        let state = self.log.state();
        let Some(system) = state.catalog.onboard_system(&offer.onboard_system) else {
            return refuse("shipyard.unavailable");
        };
        let former: Vec<&str> = state
            .cargo
            .parts_of_sort(vessel, &system.sort, &state.catalog)
            .map(|(_, model)| model)
            .collect();
        let slots = state
            .cargo
            .class_of(vessel)
            .and_then(|class| state.catalog.vessel_class(class))
            .map_or(0, |class| class.slots_of(&system.sort));
        if offer.by_unit {
            return if former.len() < slots as usize {
                Ok((1, former, offer.price_credits))
            } else if slots == 0 {
                refuse("shipyard.no_slot")
            } else {
                refuse("shipyard.no_free_slot")
            };
        }
        let parts = if former.is_empty() {
            slots as usize
        } else {
            former.len()
        };
        if parts == 0 {
            return refuse("shipyard.no_slot");
        }
        if former.iter().all(|model| *model == offer.onboard_system) && !former.is_empty() {
            return refuse("shipyard.already_fitted");
        }
        let taken = former
            .iter()
            .map(|model| state.shipyard.part_trade_in(model))
            .fold(0, u64::saturating_add);
        match offer
            .price_credits
            .saturating_mul(parts as u64)
            .checked_sub(taken)
        {
            Some(price) if price > 0 => Ok((parts, former, price)),
            _ => refuse("shipyard.trade_in_above_price"),
        }
    }

    /// An onboard system fitted by the shipyard the character stands in, aboard its own vessel,
    /// which stays at its berth until the work is over.
    fn order_equipment(
        &mut self,
        tick: u64,
        intent: &Intent,
        module: u32,
        offer: u64,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let sold = self
            .shipyard()
            .equipment_offer(offer)
            .cloned()
            .ok_or(IntentRejection::Shipyard("shipyard.unknown_offer"))?;
        let (station, _) = self
            .port_counter(intent.character, module, &sold.shop)
            .map_err(shipyard_refusal)?;
        let vessel = self.own_vessel_at(intent.character, station)?;
        if self.shipyard().fitting_until(vessel, tick).is_some() {
            return Err(IntentRejection::Shipyard("shipyard.work_under_way"));
        }
        let (_, _, price) = self.equipment_deal(vessel, &sold)?;
        let code = |value: u64| i64::try_from(value).unwrap_or(i64::MAX);
        self.pay_port_counter(
            tick,
            intent,
            (station, module),
            (code(price), false),
            (
                crate::shipyard::EQUIPMENT_PURCHASED,
                &[
                    ("offer", code(offer)),
                    ("vessel_id", code(vessel.0)),
                    ("until", code(tick + u64::from(sold.fitting_ticks))),
                ],
            ),
            Vec::new(),
        )
        .map_err(shipyard_refusal)?;
        // A larger tank is handed over full, as after every call.
        let state = self.log.state();
        if let Some(fact) = state
            .flight
            .refuelling(vessel, station, &state.around_flight())
        {
            let registry = self.catalog().ledger_registry();
            self.record_component_and_apply(
                &registry,
                ComponentFact {
                    tick,
                    cause: format!("vessel:{}:refuel", vessel.0),
                    fact,
                },
            )
            .map_err(IntentRejection::Log)?;
        }
        self.intent_fact(intent)
    }

    /// Another vessel the character owns at this port, whose command it takes at the
    /// shipyard.
    fn command_vessel(
        &mut self,
        tick: u64,
        intent: &Intent,
        module: u32,
        vessel: EntityId,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let mut refusal = CounterRefusal::Unavailable;
        let mut yard = None;
        for (_, offer) in self.shipyard().offers() {
            match self.port_counter(intent.character, module, &offer.shop) {
                Ok((station, _)) => yard = Some((station, offer.reason.clone())),
                Err(error) => refusal = error,
            }
        }
        let (station, reason) = yard.ok_or_else(|| shipyard_refusal(refusal))?;
        let state = self.log.state();
        if state.rescue.owner_of(vessel) != Some(intent.character) {
            return Err(IntentRejection::Shipyard("shipyard.not_owner"));
        }
        if state.presence.routine.vessel_of(intent.character) == Some(vessel) {
            return Err(IntentRejection::Shipyard("shipyard.already_commanded"));
        }
        if self.vessel_state(vessel) != Ok(VesselState::Moored { station }) {
            return Err(IntentRejection::Shipyard("shipyard.vessel_away"));
        }
        self.no_guest_left_behind(intent.character)?;
        let role = self.crew_role(intent.character);
        self.log
            .append_produced_by(
                tick,
                Some(intent.character),
                intent.intent_id.clone(),
                FactPayload::VesselCrewMemberAssigned {
                    vessel,
                    character: intent.character,
                    role,
                    reason,
                },
            )
            .map_err(IntentRejection::Log)
    }

    /// A personal item bought in the shop the character stands in: it goes straight to the
    /// character's hands, so there must be room for it.
    fn order_shop_item(
        &mut self,
        tick: u64,
        intent: &Intent,
        module: u32,
        offer: u64,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let refuse = |refusal| match refusal {
            CounterRefusal::NotPresent => IntentRejection::PersonalItem("shop.not_present"),
            CounterRefusal::Unavailable => IntentRejection::PersonalItem("shop.unavailable"),
            CounterRefusal::InsufficientFunds => {
                IntentRejection::PersonalItem("shop.insufficient_funds")
            }
            CounterRefusal::Log(error) => IntentRejection::Log(error),
        };
        let sold = self
            .personal_items()
            .offer(offer)
            .cloned()
            .ok_or(IntentRejection::PersonalItem("shop.unknown_offer"))?;
        let (station, _) = self
            .port_counter(intent.character, module, &sold.shop)
            .map_err(refuse)?;
        let hands = crate::personal_items::ItemLocation::Carried(intent.character);
        if !self.personal_items().has_room(&hands) {
            return Err(IntentRejection::PersonalItem("personal_item.hands_full"));
        }
        let item = self.personal_items().next_purchase();
        let code = |value: u64| i64::try_from(value).unwrap_or(i64::MAX);
        self.pay_port_counter(
            tick,
            intent,
            (station, module),
            (code(sold.price_credits), false),
            (
                crate::personal_items::ITEM_PURCHASED,
                &[
                    ("offer", code(offer)),
                    ("item", code(item.0)),
                    ("item_type", code(sold.item_type.0)),
                ],
            ),
            Vec::new(),
        )
        .map_err(refuse)?;
        self.intent_fact(intent)
    }

    fn pay_police_bail(&mut self, tick: u64, intent: &Intent) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let station = self
            .docked_station_of(intent.character)
            .ok_or(IntentRejection::Projectile("projectile.not_at_station"))?;
        self.port_police(station)
            .filter(|p| p.cuffed && p.detained && !p.closed && p.target == Some(intent.character))
            .ok_or(IntentRejection::Projectile("police.not_at_post"))?;
        let amount = self
            .police_bail_amount(station)
            .ok_or(IntentRejection::Projectile("police.bail_unavailable"))?;
        // Whoever cannot pay the whole gives what it holds, owes the rest and is walked to its
        // vessel: nobody stays locked up for want of money.
        let settled = self.settled_notice(station, intent.character);
        let mut facts = if self
            .credit_available(intent.character)
            .is_none_or(|available| available < amount)
        {
            self.fine(station, intent.character, amount)
        } else {
            let bill = police_bill(station, intent.character, amount);
            self.log
                .state()
                .credit
                .check_bill(&bill)
                .map_err(|_| IntentRejection::Projectile("police.bail_unavailable"))?;
            let release = police_fact(
                "station.police.bail.paid",
                station,
                intent.character,
                &[("amount", amount)],
            );
            // The release identifies retries; the existing bill primitive transfers the credits
            // without creating money.
            Vec::from([release, bill].map(FactPayload::Declared))
        };
        facts.extend(settled);
        self.append_with_rules(
            tick,
            Some(intent.character),
            Some(crate::fact::Producer::Intent(intent.intent_id.clone())),
            facts,
        )
        .map_err(IntentRejection::Log)?;
        self.intent_fact(intent)
    }

    fn report_police_contact(
        &mut self,
        tick: u64,
        intent: &Intent,
        officer: u64,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let station = self
            .docked_station_of(intent.character)
            .ok_or(IntentRejection::Projectile("projectile.not_at_station"))?;
        let incident = self
            .port_police(station)
            .filter(|incident| {
                !incident.closed && !incident.cuffed && incident.target == Some(intent.character)
            })
            .ok_or(IntentRejection::Projectile("police.no_intervention"))?;
        let presence = self
            .port_presence(intent.character)
            .filter(|p| p.station == station && p.present)
            .ok_or(IntentRejection::Projectile("police.no_intervention"))?;
        let agent = self
            .station_character_target(station, officer)
            .ok_or(IntentRejection::Projectile("projectile.unknown_target"))?;
        if self.crew_hp(agent) == Some(0) {
            return Err(IntentRejection::Projectile("projectile.target_dead"));
        }
        if self.contact_active(station, crate::contact::STATION_STAFF, officer, 0, tick) {
            return Err(IntentRejection::Projectile("contact.knocked_out"));
        }
        if !self.contact_active(station, crate::contact::PLAYER, intent.character.0, 0, tick) {
            return Err(IntentRejection::Projectile("police.target_not_mastered"));
        }
        if self.port_module_size(station, presence.module).is_none() || incident.closed {
            return Err(IntentRejection::Projectile("projectile.unknown_room"));
        }
        let officer = ("officer", i64::try_from(agent.0).unwrap_or(i64::MAX));
        let cuffed = |fields: &[(&str, i64)]| {
            FactPayload::Declared(police_fact(
                "station.police.cuffed",
                station,
                intent.character,
                fields,
            ))
        };
        let facts = match self.police_gravity(station) {
            Some(Gravity::Fatal) => {
                let post = self
                    .local_police_post(station, presence.module)
                    .ok_or(IntentRejection::Projectile("police.no_local_post"))?;
                vec![cuffed(&[officer, ("post", i64::from(post))])]
            }
            // Fined, then walked to the vessel.
            Some(Gravity::Serious) => {
                let amount = self
                    .police_amount(station, "police_violence_fine_credits")
                    .unwrap_or(0);
                let mut facts = vec![cuffed(&[officer])];
                facts.extend(self.fine(station, intent.character, amount));
                facts
            }
            Some(Gravity::Harmless) | None => {
                return Err(IntentRejection::Projectile("police.no_intervention"));
            }
        };
        self.append_with_rules(
            tick,
            Some(intent.character),
            Some(crate::fact::Producer::Intent(intent.intent_id.clone())),
            facts,
        )
        .map_err(IntentRejection::Log)?;
        self.intent_fact(intent)
    }

    fn report_station_presence(
        &mut self,
        tick: u64,
        intent: &Intent,
        module: u32,
        (x_mm, y_mm): (i64, i64),
        armed: bool,
        present: bool,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let station = self
            .docked_station_of(intent.character)
            .ok_or(IntentRejection::Projectile("projectile.not_at_station"))?;
        let (width, height) = self
            .port_module_size(station, module)
            .ok_or(IntentRejection::Projectile("projectile.unknown_room"))?;
        if !(0..width).contains(&x_mm) || !(0..height).contains(&y_mm) {
            return Err(IntentRejection::Projectile("projectile.invalid_position"));
        }
        if present
            && self
                .port_closed_until(station, intent.character)
                .is_some_and(|until| tick < until)
        {
            return Err(IntentRejection::Projectile("police.expelled"));
        }
        if self.character_cuffed(intent.character)
            && self.port_presence(intent.character).is_none_or(|p| {
                p.station != station
                    || p.module != module
                    || p.x_mm != x_mm
                    || p.y_mm != y_mm
                    || armed
                    || !present
            })
        {
            return Err(IntentRejection::Projectile("police.handcuffed"));
        }
        if let Some(previous) = self.log.state().port_incidents.presence(intent.character)
            && previous.station == station
            && previous.module != module
            && previous.present
            && present
            && !self.port_modules_connected(station, previous.module, module)
        {
            return Err(IntentRejection::Projectile("projectile.invalid_route"));
        }
        let id = |id: EntityId| i64::try_from(id.0).unwrap_or(i64::MAX);
        self.log
            .append_produced_by(
                tick,
                Some(intent.character),
                intent.intent_id.clone(),
                FactPayload::Declared(crate::rule::DeclaredFact {
                    fact: crate::rule::TypeRef {
                        name: "station.presence.reported".into(),
                        version: 1,
                    },
                    fields: [
                        ("character".into(), id(intent.character)),
                        ("station".into(), id(station)),
                        ("module".into(), i64::from(module)),
                        ("x_mm".into(), x_mm),
                        ("y_mm".into(), y_mm),
                        ("armed".into(), i64::from(armed)),
                        ("present".into(), i64::from(present)),
                    ]
                    .into_iter()
                    .collect(),
                }),
            )
            .map_err(IntentRejection::Log)
    }

    fn report_station_shot(
        &mut self,
        tick: u64,
        intent: &Intent,
        module: u32,
        x_mm: i64,
        y_mm: i64,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let station = self
            .docked_station_of(intent.character)
            .ok_or(IntentRejection::Projectile("projectile.not_at_station"))?;
        let (width, height) = self
            .port_module_size(station, module)
            .ok_or(IntentRejection::Projectile("projectile.unknown_room"))?;
        if !(0..width).contains(&x_mm) || !(0..height).contains(&y_mm) {
            return Err(IntentRejection::Projectile("projectile.invalid_position"));
        }
        let presence = self
            .log
            .state()
            .port_incidents
            .presence(intent.character)
            .ok_or(IntentRejection::Projectile("projectile.position_unknown"))?;
        if presence.station != station
            || presence.module != module
            || !presence.armed
            || !presence.present
            || tick.saturating_sub(presence.tick) > 1
            || (presence.x_mm - x_mm).abs() > 2000
            || (presence.y_mm - y_mm).abs() > 2000
        {
            return Err(IntentRejection::Projectile("projectile.invalid_origin"));
        }
        let id = |id: EntityId| i64::try_from(id.0).unwrap_or(i64::MAX);
        self.log
            .append_produced_by(
                tick,
                Some(intent.character),
                intent.intent_id.clone(),
                FactPayload::Declared(crate::rule::DeclaredFact {
                    fact: crate::rule::TypeRef {
                        name: "station.shot.fired".into(),
                        version: 1,
                    },
                    fields: [
                        ("shooter".into(), id(intent.character)),
                        ("station".into(), id(station)),
                        ("module".into(), i64::from(module)),
                        ("x_mm".into(), x_mm),
                        ("y_mm".into(), y_mm),
                    ]
                    .into_iter()
                    .collect(),
                }),
            )
            .map_err(IntentRejection::Log)
    }

    fn report_station_passer_hit(
        &mut self,
        tick: u64,
        intent: &Intent,
        slot: u32,
        x_mm: i64,
        y_mm: i64,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let station = self
            .docked_station_of(intent.character)
            .ok_or(IntentRejection::Projectile("projectile.not_at_station"))?;
        let home_module = self
            .port_passer_slots(station)
            .into_iter()
            .find(|(number, _)| *number == slot)
            .map(|(_, module)| module)
            .ok_or(IntentRejection::Projectile("projectile.invalid_target"))?;
        let shot = self
            .log
            .state()
            .port_incidents
            .shot_at(station)
            .ok_or(IntentRejection::Projectile("projectile.no_shot"))?;
        let module = shot.module;
        if !self.port_modules_reachable(station, home_module, module) {
            return Err(IntentRejection::Projectile("projectile.invalid_target"));
        }
        let (width, height) = self
            .port_module_size(station, module)
            .ok_or(IntentRejection::Projectile("projectile.unknown_room"))?;
        if !(0..width).contains(&x_mm) || !(0..height).contains(&y_mm) {
            return Err(IntentRejection::Projectile("projectile.invalid_target"));
        }
        if self
            .log
            .state()
            .port_incidents
            .victim(station, slot)
            .is_some()
        {
            return Err(IntentRejection::Projectile("projectile.target_dead"));
        }
        if shot.shooter != intent.character || tick.saturating_sub(shot.tick) > 1 {
            return Err(IntentRejection::Projectile("projectile.no_shot"));
        }
        let dx = i128::from(shot.x_mm) - i128::from(x_mm);
        let dy = i128::from(shot.y_mm) - i128::from(y_mm);
        if dx * dx + dy * dy > 8_000_i128.pow(2) {
            return Err(IntentRejection::Projectile("projectile.out_of_range"));
        }
        let population = &self.log.state().population;
        let (cohort, ledger_reason) = population
            .cohorts()
            .find(|(_, cohort)| cohort.station == station && cohort.headcount > 0)
            .and_then(|(id, _)| Some((id, population.death_reason(id)?.to_owned())))
            .ok_or(IntentRejection::Projectile("projectile.no_population"))?;
        let id = |id: EntityId| i64::try_from(id.0).unwrap_or(i64::MAX);
        let killed = self
            .log
            .append_produced_by(
                tick,
                Some(intent.character),
                intent.intent_id.clone(),
                FactPayload::Declared(crate::rule::DeclaredFact {
                    fact: crate::rule::TypeRef {
                        name: "station.passer.killed".into(),
                        version: 1,
                    },
                    fields: [
                        ("attacker".into(), id(intent.character)),
                        ("station".into(), id(station)),
                        ("slot".into(), i64::from(slot)),
                        ("module".into(), i64::from(module)),
                        ("x_mm".into(), x_mm),
                        ("y_mm".into(), y_mm),
                    ]
                    .into_iter()
                    .collect(),
                }),
            )
            .map_err(IntentRejection::Log)?;
        let key = (killed.tick(), killed.sequence());
        let cause = killed.id().to_owned();
        self.log
            .append_caused_by(
                tick,
                None,
                Some(cause),
                FactPayload::CohortMembersLeft {
                    cohort,
                    count: 1,
                    ledger_reason,
                },
            )
            .map_err(IntentRejection::Log)?;
        Ok(self.log.indexed(key))
    }

    fn report_projectile_hit(
        &mut self,
        tick: u64,
        intent: &Intent,
        member: u64,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let RoomOf::InRoom { vessel, room } = self.room_of(intent.character) else {
            return Err(IntentRejection::Projectile("projectile.not_aboard"));
        };
        let damage = self.carried_shot_damage(intent.character)?;
        let target = self
            .projectile_target(vessel, member)
            .ok_or(IntentRejection::Projectile("projectile.unknown_target"))?;
        if target == intent.character {
            return Err(IntentRejection::Projectile("projectile.self_target"));
        }
        if self.crew_hp(target) == Some(0) {
            return Err(IntentRejection::Projectile("projectile.target_dead"));
        }
        if self.room_of(target) != (RoomOf::InRoom { vessel, room }) {
            return Err(IntentRejection::Projectile("projectile.target_elsewhere"));
        }
        let place = self
            .entities()
            .vessel_place(vessel)
            .ok_or(IntentRejection::Projectile("projectile.not_aboard"))?;
        let id = |id: EntityId| i64::try_from(id.0).unwrap_or(i64::MAX);
        let payload = FactPayload::Declared(crate::rule::DeclaredFact {
            fact: crate::rule::TypeRef {
                name: "character.projectile.hit".into(),
                version: 1,
            },
            fields: [
                ("attacker".into(), id(intent.character)),
                ("target".into(), id(target)),
                (crate::cargo::VESSEL_FIELD.into(), id(vessel)),
                ("place".into(), id(place)),
                ("hp_loss".into(), damage),
            ]
            .into_iter()
            .collect(),
        });
        self.log
            .append_produced_by(
                tick,
                Some(intent.character),
                intent.intent_id.clone(),
                payload,
            )
            .map_err(IntentRejection::Log)
    }

    /// Damage of the strongest weapon `shooter` carries; no weapon, no hit
    /// (`specs/noyau/capacites-des-objets.md`, rule 3).
    fn carried_shot_damage(&self, shooter: EntityId) -> Result<i64, IntentRejection> {
        self.log
            .state()
            .personal_items
            .shot_damage(shooter)
            .map(i64::from)
            .ok_or(IntentRejection::Projectile("projectile.no_weapon"))
    }

    fn report_station_character_hit(
        &mut self,
        tick: u64,
        intent: &Intent,
        handle: u64,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let RoomOf::InRoom { vessel, .. } = self.room_of(intent.character) else {
            return Err(IntentRejection::Projectile("projectile.not_aboard"));
        };
        let Ok(VesselState::Moored { station }) = self.vessel_state(vessel) else {
            return Err(IntentRejection::Projectile("projectile.not_at_station"));
        };
        let damage = self.carried_shot_damage(intent.character)?;
        let target = self
            .station_character_target(station, handle)
            .ok_or(IntentRejection::Projectile("projectile.unknown_target"))?;
        if self.crew_hp(target) == Some(0) {
            return Err(IntentRejection::Projectile("projectile.target_dead"));
        }
        let id = |id: EntityId| i64::try_from(id.0).unwrap_or(i64::MAX);
        self.log
            .append_produced_by(
                tick,
                Some(intent.character),
                intent.intent_id.clone(),
                FactPayload::Declared(crate::rule::DeclaredFact {
                    fact: crate::rule::TypeRef {
                        name: "character.projectile.hit".into(),
                        version: 1,
                    },
                    fields: [
                        ("attacker".into(), id(intent.character)),
                        ("target".into(), id(target)),
                        (crate::cargo::VESSEL_FIELD.into(), id(vessel)),
                        ("place".into(), id(station)),
                        ("hp_loss".into(), damage),
                    ]
                    .into_iter()
                    .collect(),
                }),
            )
            .map_err(IntentRejection::Log)
    }

    fn report_clerk_hit(
        &mut self,
        tick: u64,
        intent: &Intent,
        counter: EntityId,
        issuer: Option<EntityId>,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let RoomOf::InRoom { vessel, .. } = self.room_of(intent.character) else {
            return Err(IntentRejection::Projectile("projectile.not_aboard"));
        };
        let Ok(VesselState::Moored { station }) = self.vessel_state(vessel) else {
            return Err(IntentRejection::Projectile("projectile.not_at_counter"));
        };
        if self.station_counter(station) != Some(counter) {
            return Err(IntentRejection::Projectile("projectile.unknown_target"));
        }
        if let Some(issuer) = issuer
            && !self
                .trade_factions_at(station, tick)
                .iter()
                .any(|faction| faction.issuer == issuer)
        {
            return Err(IntentRejection::Projectile("projectile.unknown_target"));
        }
        let hp = issuer
            .and_then(|issuer| self.faction_clerk(counter, issuer).map(|state| state.0))
            .or_else(|| self.clerk_hp(counter));
        if hp == Some(0) {
            return Err(IntentRejection::Projectile("projectile.target_dead"));
        }
        let id = |entity: EntityId| i64::try_from(entity.0).unwrap_or(i64::MAX);
        let mut fields = [
            ("attacker".into(), id(intent.character)),
            ("counter".into(), id(counter)),
            ("station".into(), id(station)),
            ("tick".into(), i64::try_from(tick).unwrap_or(i64::MAX)),
        ]
        .into_iter()
        .collect::<BTreeMap<_, _>>();
        if let Some(issuer) = issuer {
            fields.insert("issuer".into(), id(issuer));
        }
        self.log
            .append_produced_by(
                tick,
                Some(intent.character),
                intent.intent_id.clone(),
                FactPayload::Declared(crate::rule::DeclaredFact {
                    fact: crate::rule::TypeRef {
                        name: crate::commerce::CLERK_HIT.into(),
                        version: 1,
                    },
                    fields,
                }),
            )
            .map_err(IntentRejection::Log)
    }

    /// An order of the commander to a crew member (`specs/noyau/ordres-a-l-equipage.md`,
    /// section 3.3): what it supersedes, its own fact, produced by the intention, then what
    /// follows from it, caused by that fact.
    fn order_crew(
        &mut self,
        tick: u64,
        intent: &Intent,
        member: u64,
        command: &CrewCommand,
        by_intercom: bool,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        if let RoomOf::InRoom { vessel, .. } = self.room_of(intent.character)
            && let Some(target) = self.projectile_target(vessel, member)
            && self.crew_hp(target) == Some(0)
        {
            return Err(IntentRejection::Projectile("crew.target_dead"));
        }
        let state = self.log.state();
        let facts = state.presence.order(
            intent.character,
            member,
            command,
            by_intercom,
            tick,
            &state.catalog,
            |vessel| state.cargo.class_of(vessel),
        )?;
        let log = |e| IntentRejection::Log(e);
        for payload in facts.before {
            self.log
                .append_caused_by(tick, Some(intent.character), None, payload)
                .map_err(log)?;
        }
        debug_assert!(facts.main.is_emitted_by_intent_validator());
        let main = self
            .log
            .append_produced_by(
                tick,
                Some(intent.character),
                intent.intent_id.clone(),
                facts.main,
            )
            .map_err(log)?;
        let key = (main.tick(), main.sequence());
        let main = main.id().to_string();
        for payload in facts.after {
            self.log
                .append_caused_by(tick, None, Some(main.clone()), payload)
                .map_err(log)?;
        }
        Ok(self.log.indexed(key))
    }

    /// Whether a player of the vessel, other than `pilot`, walks in the station it is docked at.
    fn leaves_a_player_ashore(&self, vessel: EntityId, pilot: EntityId) -> bool {
        let Ok(VesselState::Moored { station }) = self.vessel_state(vessel) else {
            return false;
        };
        self.log
            .state()
            .port_incidents
            .presences_at(station)
            .any(|(character, _)| {
                character != pilot
                    && matches!(self.room_of(character),
                        RoomOf::InRoom { vessel: own, .. } if own == vessel)
            })
    }

    /// A departure order from the pilot console (specs/noyau/ordre-de-depart.md, section 3.2):
    /// refused in the order of the specification, accepted it writes the programming of the
    /// flight, authored by the character.
    fn order_departure(
        &mut self,
        tick: u64,
        intent: &Intent,
        destination: &str,
        acceleration: i64,
    ) -> Result<&Fact, IntentRejection> {
        let refused = |refusal| IntentRejection::Departure(refusal);
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let vessel = self
            .viewing_vessel(intent.character)
            .ok_or(refused(DepartureRefusal::NotAtConsole))?;
        self.propulsion_works(vessel, tick)?;
        let mut named = self
            .docks()
            .into_iter()
            .filter(|(_, name, _)| name == destination);
        let station = match (named.next(), named.next()) {
            (Some((station, _, _)), None) => station,
            _ => return Err(refused(DepartureRefusal::UnknownDestination)),
        };
        let state = self.log.state();
        let around = state.around_flight();
        match state.flight.state(vessel, &around) {
            Ok(VesselState::Moored { station: here } | VesselState::Holding { station: here })
                if here == station =>
            {
                return Err(refused(DepartureRefusal::SamePlace));
            }
            Ok(
                VesselState::Moored { .. }
                | VesselState::Holding { .. }
                | VesselState::Adrift
                | VesselState::Orbiting { .. }
                | VesselState::Alongside { .. },
            ) => {}
            Ok(_) => return Err(refused(DepartureRefusal::InFlight)),
            Err(_) => return Err(refused(DepartureRefusal::Refused)),
        }
        if self.leaves_a_player_ashore(vessel, intent.character) {
            return Err(refused(DepartureRefusal::PlayerAshore));
        }
        let allowed = state
            .flight
            .acceleration_cap(vessel, &state.cargo)
            .map_err(|_| refused(DepartureRefusal::Refused))?;
        if !(1..=allowed).contains(&acceleration) {
            return Err(refused(DepartureRefusal::BadAcceleration));
        }
        let entity =
            |id: EntityId| i64::try_from(id.0).map_err(|_| refused(DepartureRefusal::Refused));
        // From a drift the flight is a resumption (specs/noyau/reprise-et-remorquage.md, 3.3).
        let adrift = matches!(
            state.flight.state(vessel, &around),
            Ok(VesselState::Adrift | VesselState::Orbiting { .. } | VesselState::Alongside { .. })
        );
        let programming = DeclaredFact {
            fact: crate::rule::TypeRef {
                name: String::from(if adrift {
                    flight::RESUMPTION_PROGRAMMED
                } else {
                    flight::DESTINATION_PROGRAMMED
                }),
                version: 1,
            },
            fields: [
                (String::from("acceleration"), acceleration),
                (String::from("destination"), entity(station)?),
                (String::from("vessel_id"), entity(vessel)?),
            ]
            .into_iter()
            .collect(),
        };
        let ramp = state.cargo.ramp_state(vessel);
        if ramp != crate::cargo::RAMP_CLOSED {
            // The ramp closes first; the vessel leaves when it is closed.
            let mut facts = Vec::new();
            match state.cargo.plan_ramp(vessel, false) {
                Ok(Some(closing)) => facts.push(closing),
                Ok(None) => {}
                Err(_) => return Err(refused(DepartureRefusal::Refused)),
            }
            facts.push(DeclaredFact {
                fact: crate::rule::TypeRef {
                    name: String::from(crate::cargo::DEPARTURE_REQUESTED),
                    version: 1,
                },
                fields: [
                    (String::from("acceleration"), acceleration),
                    (String::from("destination"), entity(station)?),
                    (String::from(crate::cargo::VESSEL_FIELD), entity(vessel)?),
                ]
                .into_iter()
                .collect(),
            });
            return self
                .record_handling(tick, intent, facts)
                .map_err(|error| match error {
                    IntentRejection::Cargo(_) => refused(DepartureRefusal::Refused),
                    other => other,
                });
        }
        let by = (intent.character, intent.intent_id.clone());
        self.record_source_by(tick, Emitter::IntentValidator, programming, Some(by))
            .map_err(|error| match error {
                SubmitError::Log(error) => IntentRejection::Log(error),
                SubmitError::Flight(FlightError::Space(SpaceError::DifferentCenter)) => {
                    refused(DepartureRefusal::OutOfReach)
                }
                SubmitError::Flight(FlightError::Awaited) => refused(DepartureRefusal::Awaited),
                _ => refused(DepartureRefusal::Refused),
            })?;
        self.damage_unsecured(tick, vessel)
            .map_err(IntentRejection::Log)?;
        self.store_departed_containers(tick, vessel)
            .map_err(IntentRejection::Log)?;
        let key = self
            .log
            .state()
            .intent(&intent.intent_id)
            .ok_or(refused(DepartureRefusal::Refused))?;
        Ok(self.log.indexed(key))
    }

    /// Switches what the vessel shows of itself, its transponder or its radar, from the bridge.
    fn switch(
        &mut self,
        tick: u64,
        intent: &Intent,
        on: bool,
        is_on: impl Fn(&Interceptions, EntityId) -> bool,
        set: impl Fn(EntityId, bool) -> DeclaredFact,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let vessel = self
            .viewing_vessel(intent.character)
            .ok_or(IntentRejection::Departure(DepartureRefusal::NotAtConsole))?;
        if is_on(&self.log.state().interceptions, vessel) == on {
            return Err(IntentRejection::Departure(DepartureRefusal::Refused));
        }
        let fact = FactPayload::Declared(set(vessel, on));
        self.append_with_rules(
            tick,
            Some(intent.character),
            Some(crate::fact::Producer::Intent(intent.intent_id.clone())),
            vec![fact],
        )
        .map_err(IntentRejection::Log)?;
        self.intent_fact(intent)
    }

    /// A nav reset from the pilot console: a vessel in flight cuts its thrust and drifts where it
    /// is, so a new departure order can program another destination.
    fn reset_nav(&mut self, tick: u64, intent: &Intent) -> Result<&Fact, IntentRejection> {
        let refused = |refusal| IntentRejection::Departure(refusal);
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let vessel = self
            .viewing_vessel(intent.character)
            .ok_or(refused(DepartureRefusal::NotAtConsole))?;
        let vessel_id = i64::try_from(vessel.0).map_err(|_| refused(DepartureRefusal::Refused))?;
        let cut = DeclaredFact {
            fact: crate::rule::TypeRef {
                name: String::from(flight::ENGINE_CUT),
                version: 1,
            },
            fields: [(String::from("vessel_id"), vessel_id)]
                .into_iter()
                .collect(),
        };
        let by = (intent.character, intent.intent_id.clone());
        self.record_source_by(tick, Emitter::IntentValidator, cut, Some(by))
            .map_err(|error| match error {
                SubmitError::Log(error) => IntentRejection::Log(error),
                SubmitError::Flight(FlightError::NotFlying) => {
                    refused(DepartureRefusal::NotInFlight)
                }
                _ => refused(DepartureRefusal::Refused),
            })?;
        let key = self
            .log
            .state()
            .intent(&intent.intent_id)
            .ok_or(refused(DepartureRefusal::Refused))?;
        Ok(self.log.indexed(key))
    }

    fn propulsion_works(&self, vessel: EntityId, tick: u64) -> Result<(), IntentRejection> {
        let state = self.log.state();
        if state.shipyard.fitting_until(vessel, tick).is_some() {
            return Err(IntentRejection::Departure(DepartureRefusal::AtShipyard));
        }
        // The tanker would find nobody where it goes.
        if state.rescue.refuelling(vessel).is_some() {
            return Err(IntentRejection::Departure(DepartureRefusal::Refuelling));
        }
        match state.interceptions.damage(vessel, tick) {
            Some((damage, _)) if damage.propulsion => Err(IntentRejection::Departure(
                DepartureRefusal::PropulsionDamaged,
            )),
            _ => Ok(()),
        }
    }

    /// Whether neither its state nor an attacker within firing range holds `vessel` back.
    fn free_to_jump(&self, vessel: EntityId, tick: u64) -> Result<(), IntentRejection> {
        self.propulsion_works(vessel, tick)?;
        if self.log.state().interceptions.may_jump(vessel, tick) {
            Ok(())
        } else {
            Err(IntentRejection::Interception("interception.in_range"))
        }
    }

    /// Why a jump of `vessel` to its destination would be refused at `time_ms`, for the lamp of the
    /// lever (specs/noyau/saut-et-emergence.md, rule 1 bis).
    fn jump_hold(&self, vessel: EntityId, time_ms: i64) -> Option<&'static str> {
        let tick = u64::try_from(time_ms / flight::TICK_MS).ok()?;
        let state = self.log.state();
        let around = state.around_flight();
        self.free_to_jump(vessel, tick)
            .and_then(|()| {
                let held = state.flight.jump_hold(vessel, &around, tick);
                if matches!(held, Ok(()) | Err(FlightError::TooFast))
                    && let Ok(Some(destination)) = state.flight.destination(vessel, &around)
                {
                    self.clear_line(vessel, destination, tick)?;
                }
                held.map_err(|error| IntentRejection::Departure(jump_refusal(&error)))
            })
            .err()
            .map(|refusal| refusal.reason())
    }

    /// Whether nothing stands between `vessel` and `destination` (rule 1).
    fn clear_line(
        &self,
        vessel: EntityId,
        destination: EntityId,
        tick: u64,
    ) -> Result<(), IntentRejection> {
        let state = self.log.state();
        match state
            .flight
            .obstacle(vessel, destination, &state.around_flight(), tick)
        {
            Ok(None) => Ok(()),
            Ok(Some(_)) => Err(IntentRejection::Departure(DepartureRefusal::Obstructed)),
            Err(error) => Err(IntentRejection::Departure(jump_refusal(&error))),
        }
    }

    /// Where the vessel under way is bound for, and what the jump there needs and meets
    /// (specs/noyau/saut-et-emergence.md, rule 1 bis).
    fn pilot_destination(&self, vessel: EntityId, time_ms: i64) -> Option<PilotDestination> {
        let tick = u64::try_from(time_ms / flight::TICK_MS).ok()?;
        let state = self.log.state();
        let around = state.around_flight();
        let destination = state.flight.destination(vessel, &around).ok()??;
        let length_m = state
            .flight
            .jump_length(vessel, destination, &around, tick)
            .ok()?;
        let obstacle = state
            .flight
            .obstacle(vessel, destination, &around, tick)
            .ok()?
            .and_then(|obstacle| match obstacle.what {
                ObstacleName::Body(designation) => Some(designation),
                ObstacleName::Place(place) => self.entities().place_name(place).map(String::from),
            });
        Some(PilotDestination {
            name: self.entities().place_name(destination)?.to_string(),
            length_m,
            obstacle,
        })
    }

    /// A clearance order (specs/noyau/saut-et-emergence.md, rule 1 bis): the vessel leaves its
    /// station towards the destination, or aside of what hides it, and stops at the clearance
    /// distance. Already in the open with a clear line, it only sets its course.
    fn order_clearance(
        &mut self,
        tick: u64,
        intent: &Intent,
        destination: &str,
        acceleration: i64,
        distance: i64,
    ) -> Result<&Fact, IntentRejection> {
        let refused = |refusal| IntentRejection::Departure(refusal);
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let vessel = self
            .viewing_vessel(intent.character)
            .ok_or(refused(DepartureRefusal::NotAtConsole))?;
        self.propulsion_works(vessel, tick)?;
        let station = self
            .jump_destination(destination)
            .ok_or(refused(DepartureRefusal::UnknownDestination))?;
        let state = self.log.state();
        let around = state.around_flight();
        match state.flight.state(vessel, &around) {
            Ok(VesselState::Moored { station: here } | VesselState::Holding { station: here })
                if here == station =>
            {
                return Err(refused(DepartureRefusal::SamePlace));
            }
            Ok(VesselState::Orbiting { place }) if place == station => {
                return Err(refused(DepartureRefusal::SamePlace));
            }
            Ok(
                VesselState::Moored { .. }
                | VesselState::Holding { .. }
                | VesselState::Adrift
                | VesselState::Orbiting { .. }
                | VesselState::Alongside { .. },
            ) => {}
            Ok(_) => return Err(refused(DepartureRefusal::InFlight)),
            Err(_) => return Err(refused(DepartureRefusal::Refused)),
        }
        if self.leaves_a_player_ashore(vessel, intent.character) {
            return Err(refused(DepartureRefusal::PlayerAshore));
        }
        let allowed = state
            .flight
            .acceleration_cap(vessel, &state.cargo)
            .map_err(|_| refused(DepartureRefusal::Refused))?;
        if !(1..=allowed).contains(&acceleration) {
            return Err(refused(DepartureRefusal::BadAcceleration));
        }
        if distance < flight::CLEARANCE_M {
            return Err(refused(DepartureRefusal::TooClose));
        }
        if state.cargo.ramp_state(vessel) != crate::cargo::RAMP_CLOSED {
            return Err(refused(DepartureRefusal::RampOpen));
        }
        let obstacle = state
            .flight
            .obstacle(vessel, station, &around, tick)
            .map_err(|error| refused(jump_refusal(&error)))?;
        let distance = match obstacle {
            Some(obstacle) => -obstacle.aside_m.max(flight::CLEARANCE_M),
            // In the open with a clear line, the vessel has nothing to clear.
            None if matches!(
                state.flight.jump_hold(vessel, &around, tick),
                Ok(()) | Err(FlightError::TooFast)
            ) =>
            {
                0
            }
            None => distance,
        };
        let entity =
            |id: EntityId| i64::try_from(id.0).map_err(|_| refused(DepartureRefusal::Refused));
        let clearance = DeclaredFact {
            fact: crate::rule::TypeRef {
                name: String::from(flight::CLEARANCE_PROGRAMMED),
                version: 1,
            },
            fields: [
                (String::from("acceleration"), acceleration),
                (String::from("destination"), entity(station)?),
                (String::from("distance"), distance),
                (String::from("vessel_id"), entity(vessel)?),
            ]
            .into_iter()
            .collect(),
        };
        let by = (intent.character, intent.intent_id.clone());
        self.record_source_by(tick, Emitter::IntentValidator, clearance, Some(by))
            .map_err(|error| match error {
                SubmitError::Log(error) => IntentRejection::Log(error),
                SubmitError::Flight(FlightError::Space(SpaceError::DifferentCenter)) => {
                    refused(DepartureRefusal::OutOfReach)
                }
                SubmitError::Flight(FlightError::Awaited) => refused(DepartureRefusal::Awaited),
                SubmitError::Flight(FlightError::EmptyTank) => refused(DepartureRefusal::EmptyTank),
                _ => refused(DepartureRefusal::Refused),
            })?;
        self.damage_unsecured(tick, vessel)
            .map_err(IntentRejection::Log)?;
        self.store_departed_containers(tick, vessel)
            .map_err(IntentRejection::Log)?;
        let key = self
            .log
            .state()
            .intent(&intent.intent_id)
            .ok_or(refused(DepartureRefusal::Refused))?;
        Ok(self.log.indexed(key))
    }

    /// A jump order (specs/noyau/saut-et-emergence.md): the vessel the character is at the
    /// console of leaves for the destination and emerges near it. Too fast, it brakes first and
    /// the engine writes the jump at the end of the braking (rule 2).
    fn order_jump(
        &mut self,
        tick: u64,
        intent: &Intent,
        destination: &str,
        (overdrive_pct, orbit): (i64, Option<OrbitOrder>),
    ) -> Result<&Fact, IntentRejection> {
        let refused = |refusal| IntentRejection::Departure(refusal);
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let vessel = self
            .viewing_vessel(intent.character)
            .ok_or(refused(DepartureRefusal::NotAtConsole))?;
        self.free_to_jump(vessel, tick)?;
        let station = self
            .jump_destination(destination)
            .ok_or(refused(DepartureRefusal::UnknownDestination))?;
        let state = self.log.state();
        let around = state.around_flight();
        let order = JumpOrder {
            destination: station,
            overdrive_pct,
            orbit,
        };
        let planned = state.flight.plan_jump(vessel, order, &around, tick);
        let entity = |id: u64| i64::try_from(id).map_err(|_| refused(DepartureRefusal::Refused));
        let (name, own) = match planned {
            Ok((emerges_at, _)) => (flight::JUMP_STARTED, ("emerges_at", entity(emerges_at)?)),
            Err(FlightError::TooFast) => {
                let acceleration = state
                    .flight
                    .acceleration_cap(vessel, &state.cargo)
                    .map_err(|_| refused(DepartureRefusal::Refused))?;
                (flight::JUMP_PROGRAMMED, ("acceleration", acceleration))
            }
            Err(error) => return Err(refused(jump_refusal(&error))),
        };
        self.clear_line(vessel, station, tick)?;
        let jump = DeclaredFact {
            fact: crate::rule::TypeRef {
                name: String::from(name),
                version: 1,
            },
            fields: [
                (String::from("destination"), entity(station.0)?),
                (String::from(own.0), own.1),
                (String::from("overdrive_pct"), overdrive_pct),
                (String::from("vessel_id"), entity(vessel.0)?),
            ]
            .into_iter()
            .chain(
                orbit
                    .into_iter()
                    .flat_map(OrbitOrder::fields)
                    .map(|(name, value)| (String::from(name), value)),
            )
            .collect(),
        };
        let by = (intent.character, intent.intent_id.clone());
        self.record_source_by(tick, Emitter::IntentValidator, jump, Some(by))
            .map_err(|error| match error {
                SubmitError::Log(error) => IntentRejection::Log(error),
                SubmitError::Flight(error) => refused(jump_refusal(&error)),
                _ => refused(DepartureRefusal::Refused),
            })?;
        let key = self
            .log
            .state()
            .intent(&intent.intent_id)
            .ok_or(refused(DepartureRefusal::Refused))?;
        Ok(self.log.indexed(key))
    }

    fn cargo_actor(
        &self,
        intent: &Intent,
        container: EntityId,
        executor: Option<EntityId>,
    ) -> Result<(EntityId, EntityId), IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let place = self
            .entities()
            .location_of(intent.character)
            .ok_or(IntentRejection::Cargo(CargoError::UnknownContainer))?;
        let vessel = self
            .entities()
            .vessel_at(place)
            .ok_or(IntentRejection::Cargo(CargoError::UnknownContainer))?;
        let state = self.log.state();
        if state.cargo.carrier_of(container) != Some(vessel) {
            return Err(IntentRejection::Cargo(CargoError::UnknownContainer));
        }
        let actor = executor.unwrap_or(intent.character);
        if actor != intent.character {
            let is_crew = self
                .entities()
                .crew_of(vessel)
                .any(|(member, _)| *member == actor);
            if !is_crew || self.entities().location_of(actor) != Some(place) {
                return Err(IntentRejection::Cargo(CargoError::NotDocked));
            }
        }
        let station = self
            .entities()
            .moored_at(vessel)
            .ok_or(IntentRejection::Cargo(CargoError::NotDocked))?;
        Ok((actor, station))
    }

    fn delivery_contract_accept(
        &mut self,
        tick: u64,
        intent: &Intent,
        contract: EntityId,
        vessel: EntityId,
        container: Option<EntityId>,
        quantity: Option<i64>,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let location = self
            .entities()
            .location_of(intent.character)
            .ok_or(IntentRejection::Delivery(DeliveryError::NotAtOfferStation))?;
        let station = self
            .delivery_station_for_character(intent.character)
            .map_err(|_| IntentRejection::Delivery(DeliveryError::NotAtOfferStation))?;
        if self.entities().vessel_at(location) != Some(vessel)
            || self.entities().moored_at(vessel) != Some(station)
        {
            return Err(IntentRejection::Delivery(DeliveryError::NotDocked));
        }
        if !self
            .log
            .state()
            .delivery
            .commerce()
            .is_at_station_counter(intent.character, station)
        {
            return Err(IntentRejection::Delivery(DeliveryError::NotAtCounter));
        }
        let item = self
            .log
            .state()
            .delivery
            .contract(contract)
            .copied()
            .ok_or(IntentRejection::Delivery(DeliveryError::UnknownContract))?;
        if item.offer_station != station {
            return Err(IntentRejection::Delivery(DeliveryError::NotAtOfferStation));
        }
        if item.status != ContractStatus::Available {
            return Err(IntentRejection::Delivery(
                DeliveryError::ContractUnavailable,
            ));
        }
        if self.is_contract_reserved(intent.character, contract) {
            return Err(IntentRejection::Delivery(
                DeliveryError::ReputationInsufficient,
            ));
        }
        if let Some(container) = container
            && self.log.state().cargo.carrier_of(container) != Some(vessel)
        {
            return Err(IntentRejection::Delivery(DeliveryError::NotDocked));
        }
        let source = if self.log.state().delivery.terms().is_some() {
            self.part_source(
                tick,
                contract,
                (intent.character, vessel, container),
                quantity,
                intent.character,
            )
            .map_err(IntentRejection::Delivery)?
        } else {
            if quantity.is_some() {
                return Err(IntentRejection::Delivery(
                    DeliveryError::InsufficientQuantity,
                ));
            }
            let Some(container) = container else {
                return Err(IntentRejection::Delivery(
                    DeliveryError::ContractUnavailable,
                ));
            };
            Self::whole_acceptance(contract, intent.character, vessel, container)
        };
        if container.is_none() {
            let wanted = source.fields.get("quantity").copied().unwrap_or(0);
            self.check_stock(&[(contract, wanted)])
                .map_err(IntentRejection::Cargo)?;
        }
        self.record_source_by(
            tick,
            Emitter::IntentValidator,
            source.clone(),
            Some((intent.character, intent.intent_id.clone())),
        )
        .map_err(|error| match error {
            SubmitError::Log(error) => IntentRejection::Log(error),
            _ => IntentRejection::Delivery(DeliveryError::ContractUnavailable),
        })?;
        self.assign_counter_commission(tick, intent, station, &source)?;
        if container.is_none() {
            self.pack_part(tick, contract, &source)?;
        }
        let key = self
            .log
            .state()
            .intent(&intent.intent_id)
            .ok_or(IntentRejection::Delivery(
                DeliveryError::ContractUnavailable,
            ))?;
        Ok(self.log.indexed(key))
    }

    /// The acceptance of a whole offer, when no contracting terms are defined.
    fn whole_acceptance(
        contract: EntityId,
        character: EntityId,
        vessel: EntityId,
        container: EntityId,
    ) -> DeclaredFact {
        DeclaredFact {
            fact: crate::rule::TypeRef {
                name: crate::delivery::CONTRACT_ACCEPTED.into(),
                version: 1,
            },
            fields: [
                (
                    "contract".into(),
                    i64::try_from(contract.0).unwrap_or(i64::MAX),
                ),
                (
                    "character".into(),
                    i64::try_from(character.0).unwrap_or(i64::MAX),
                ),
                ("ship".into(), i64::try_from(vessel.0).unwrap_or(i64::MAX)),
                (
                    "container".into(),
                    i64::try_from(container.0).unwrap_or(i64::MAX),
                ),
            ]
            .into_iter()
            .collect(),
        }
    }

    /// The payment and the deposit of `quantity` taken of an offer.
    fn part_price(
        &self,
        item: &crate::delivery::DeliveryContract,
        quantity: i64,
    ) -> Result<(i64, i64), DeliveryError> {
        let state = self.log.state();
        let payment = state
            .freight_tariff(item.offer_station, item.destination, item.good)
            .ok_or(DeliveryError::ContractUnavailable)?
            .checked_mul(quantity)
            .ok_or(DeliveryError::Overflow)?;
        let rate = state
            .population
            .authority(item.offer_station)
            .and_then(|name| state.population.organization_id(name))
            .map_or(0, |organization| state.delivery.deposit_rate(organization));
        let deposit = i64::try_from(i128::from(payment) * i128::from(rate) / 1000)
            .map_err(|_| DeliveryError::Overflow)?;
        Ok((payment, deposit))
    }

    /// What taking the whole remainder of an open offer at `tick` would bring and cost: the
    /// figures the commercial terminal shows next to the offer (R7) to `character`.
    pub fn offer_quote(
        &self,
        character: EntityId,
        offer: EntityId,
        tick: u64,
    ) -> Option<crate::delivery::OfferQuote> {
        let state = self.log.state();
        let terms = state.delivery.terms()?;
        let item = state.delivery.contract(offer).copied()?;
        let remainder = state.delivery.remainder(offer);
        if remainder <= 0 {
            return None;
        }
        let (payment, deposit) = self.part_price(&item, remainder).ok()?;
        let (trip_expense, crew_share) = state
            .delivery
            .zone_tariff(item.offer_station, item.destination)
            .map_or((0, 0), |zone| zone.expense_terms(remainder));
        let vessel = state.presence.routine.vessel_of(character);
        let crew_share = match self.paid_crew(vessel, character).is_empty() {
            true => 0,
            false => crew_share,
        };
        Some(crate::delivery::OfferQuote {
            trip_expense,
            crew_share,
            remainder,
            payment,
            deposit,
            due_at: tick.checked_add(terms.delivery_delay)?,
            penalty_rate: terms.penalty_rate,
            late_period: terms.late_period,
            max_late_periods: terms.max_late_periods,
        })
    }

    /// The part a carrier takes of a split offer (contracting spec, sections 3.1 to 3.3):
    /// its quantity, payment, deposit and due date. `carrier` is the character, the vessel and
    /// the container; `beneficiary` pays the deposit and receives the payment.
    fn part_source(
        &self,
        tick: u64,
        offer: EntityId,
        carrier: (EntityId, EntityId, Option<EntityId>),
        quantity: Option<i64>,
        beneficiary: EntityId,
    ) -> Result<DeclaredFact, DeliveryError> {
        let state = self.log.state();
        let terms = state
            .delivery
            .terms()
            .ok_or(DeliveryError::ContractUnavailable)?;
        let item = state
            .delivery
            .contract(offer)
            .copied()
            .ok_or(DeliveryError::UnknownContract)?;
        let remainder = state.delivery.remainder(offer);
        if remainder <= 0 {
            return Err(DeliveryError::ContractUnavailable);
        }
        let quantity = quantity.unwrap_or(remainder);
        if quantity <= 0
            || quantity > remainder
            || (quantity < terms.min_quantity && quantity != remainder)
        {
            return Err(DeliveryError::InsufficientQuantity);
        }
        let (payment, deposit) = self.part_price(&item, quantity)?;
        if deposit > 0
            && state
                .credit
                .available(beneficiary)
                .is_none_or(|available| available < deposit)
        {
            return Err(DeliveryError::InsufficientDeposit);
        }
        let due_at = tick
            .checked_add(terms.delivery_delay)
            .ok_or(DeliveryError::Overflow)?;
        let part = state
            .delivery
            .next_generated_id()
            .ok_or(DeliveryError::Overflow)?;
        let id = |entity: EntityId| i64::try_from(entity.0).unwrap_or(i64::MAX);
        let (character, vessel, container) = carrier;
        // Without a container the part is the second version of the fact: the engine packs it.
        let version = if container.is_some() {
            1
        } else {
            crate::delivery::PART_ACCEPTED_V2
        };
        Ok(DeclaredFact {
            fact: crate::rule::TypeRef {
                name: crate::delivery::PART_ACCEPTED.into(),
                version,
            },
            fields: [
                ("offer", id(offer)),
                ("part", id(part)),
                ("character", id(character)),
                ("ship", id(vessel)),
                ("quantity", quantity),
                ("payment", payment),
                ("deposit", deposit),
                ("beneficiary", id(beneficiary)),
                ("due_at", i64::try_from(due_at).unwrap_or(i64::MAX)),
            ]
            .into_iter()
            .chain(container.map(|container| ("container", id(container))))
            .map(|(name, value)| (name.into(), value))
            .collect(),
        })
    }

    /// Refuses a taking of goods that the offering stations do not hold in stock (CT-T11).
    /// `takings` are (offer, quantity) pairs; several takings of one good add up.
    fn check_stock(&self, takings: &[(EntityId, i64)]) -> Result<(), CargoError> {
        let state = self.log.state();
        let mut wanted: BTreeMap<(i64, i64), i64> = BTreeMap::new();
        for (offer, quantity) in takings {
            let item = state
                .delivery
                .contract(*offer)
                .ok_or(CargoError::StockInsufficient)?;
            let key = (
                i64::try_from(item.offer_station.0).unwrap_or(i64::MAX),
                item.good,
            );
            let total = wanted.entry(key).or_insert(0);
            *total = total.saturating_add(*quantity);
        }
        for ((station, good), total) in wanted {
            let stock = u64::try_from(station).map_or(0, |id| state.stock(EntityId(id), good));
            if stock < total {
                return Err(CargoError::StockInsufficient);
            }
        }
        Ok(())
    }

    /// Puts an accepted part into the containers of the offering station and starts their
    /// preparation (R12-R16). Each step is a fact of the engine, at the tick of the acceptance.
    fn pack_part(
        &mut self,
        tick: u64,
        offer: EntityId,
        source: &DeclaredFact,
    ) -> Result<(), IntentRejection> {
        let field = |name: &str| source.fields.get(name).copied().unwrap_or(0);
        let entity = |name: &str| EntityId(u64::try_from(field(name)).unwrap_or(0));
        let item = self
            .log
            .state()
            .delivery
            .contract(offer)
            .copied()
            .ok_or(IntentRejection::Delivery(DeliveryError::UnknownContract))?;
        let part = field("part");
        let state = self.log.state();
        let cargo = &state.cargo;
        let first_new = cargo
            .next_container_id(self.entities().known().keys().next_back().copied())
            .ok_or(IntentRejection::Cargo(CargoError::Overflow))?;
        // Goods without papers travel in containers of their own.
        let hides = |part: EntityId| state.quests.smuggled_by(part).is_some();
        let plan = match state.customs.policy().filter(|_| hides(entity("part"))) {
            Some(policy) => (first_new.0..)
                .take(usize::try_from(policy.smuggling.containers).unwrap_or(0))
                .map(|id| (EntityId(id), policy.smuggling.load))
                .collect(),
            None => cargo
                .plan_packing(item.good, field("quantity"), first_new)
                .map_err(IntentRejection::Cargo)?,
        };
        let preparation = cargo.format().map_or(0, |format| format.preparation);
        let registry = self.catalog().ledger_registry();
        let station = i64::try_from(item.offer_station.0).unwrap_or(i64::MAX);
        let id = |entity: EntityId| i64::try_from(entity.0).unwrap_or(i64::MAX);
        for (container, quantity) in &plan {
            let fact = DeclaredFact {
                fact: crate::rule::TypeRef {
                    name: crate::cargo::CONTAINER_PACKED.into(),
                    version: 1,
                },
                fields: [
                    ("container", id(*container)),
                    ("station", station),
                    ("part", part),
                    ("good", item.good),
                    ("quantity", *quantity),
                    ("owner", id(item.destination)),
                    ("destination", id(item.destination)),
                    ("carrier", field("character")),
                ]
                .into_iter()
                .map(|(name, value)| (name.into(), value))
                .collect(),
            };
            self.record_component_and_apply(
                &registry,
                ComponentFact {
                    tick,
                    cause: format!("part:{part}:packed"),
                    fact,
                },
            )
            .map_err(IntentRejection::Log)?;
        }
        // A contract part is one logistics batch: all of its new containers are delivered
        // together after one preparation delay, instead of being queued one after another.
        let queue_end = self
            .log
            .state()
            .cargo
            .last_ready_at(item.offer_station)
            .unwrap_or(0);
        let ready_at = tick
            .max(queue_end)
            .saturating_add(u64::try_from(preparation).unwrap_or(0));
        for (container, _) in &plan {
            let fact = DeclaredFact {
                fact: crate::rule::TypeRef {
                    name: crate::cargo::PREPARATION_STARTED.into(),
                    version: 1,
                },
                fields: [
                    ("container", id(*container)),
                    ("station", station),
                    ("ready_at", i64::try_from(ready_at).unwrap_or(i64::MAX)),
                ]
                .into_iter()
                .map(|(name, value)| (name.into(), value))
                .collect(),
            };
            self.record_component_and_apply(
                &registry,
                ComponentFact {
                    tick,
                    cause: format!("part:{part}:preparation"),
                    fact,
                },
            )
            .map_err(IntentRejection::Log)?;
        }
        Ok(())
    }

    /// The counter of the character's station, or the refusal that tells why there is none.
    fn counter_session(&self, intent: &Intent) -> Result<EntityId, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let station = self
            .delivery_station_for_character(intent.character)
            .map_err(|_| IntentRejection::Delivery(DeliveryError::NotAtOfferStation))?;
        Ok(station)
    }

    fn record_commerce(
        &mut self,
        tick: u64,
        intent: &Intent,
        fact: &str,
        fields: &[(&str, i64)],
    ) -> Result<(), IntentRejection> {
        let source = DeclaredFact {
            fact: crate::rule::TypeRef {
                name: fact.into(),
                version: 1,
            },
            fields: fields
                .iter()
                .map(|(name, value)| ((*name).into(), *value))
                .collect(),
        };
        self.record_source_by(
            tick,
            Emitter::IntentValidator,
            source,
            Some((intent.character, intent.intent_id.clone())),
        )
        .map(|_| ())
        .map_err(|error| match error {
            SubmitError::Log(error) => IntentRejection::Log(error),
            _ => IntentRejection::Delivery(DeliveryError::NotAtCounter),
        })
    }

    fn intent_fact(&self, intent: &Intent) -> Result<&Fact, IntentRejection> {
        let key = self
            .log
            .state()
            .intent(&intent.intent_id)
            .ok_or(IntentRejection::Delivery(DeliveryError::NotAtCounter))?;
        Ok(self.log.indexed(key))
    }

    fn counter_enter(
        &mut self,
        tick: u64,
        intent: &Intent,
        counter: EntityId,
        issuer: Option<EntityId>,
    ) -> Result<&Fact, IntentRejection> {
        let station = self.counter_session(intent)?;
        if issuer.is_some_and(|issuer| {
            !self
                .trade_factions_at(station, tick)
                .iter()
                .any(|f| f.issuer == issuer)
        }) {
            return Err(IntentRejection::Delivery(DeliveryError::NotAtCounter));
        }
        let commerce = self.log.state().delivery.commerce();
        if commerce.station_of(counter) != Some(station) {
            return Err(IntentRejection::Delivery(DeliveryError::NotAtOfferStation));
        }
        let id = |entity: EntityId| i64::try_from(entity.0).unwrap_or(i64::MAX);
        if let Some(issuer) =
            issuer.filter(|issuer| self.log.state().credit.balance(*issuer).is_none())
        {
            let FactPayload::Declared(opening) =
                crate::credit::Credit::owner_opening(id(issuer), 0)
            else {
                unreachable!()
            };
            self.record_source_by(tick, Emitter::WorldEngine, opening, None)
                .map_err(|error| match error {
                    SubmitError::Log(error) => IntentRejection::Log(error),
                    _ => IntentRejection::Delivery(DeliveryError::AccountMissing),
                })?;
        }
        let mut fields = alloc::vec![
            ("character", id(intent.character)),
            ("counter", id(counter))
        ];
        if let Some(issuer) = issuer {
            fields.push(("issuer", id(issuer)));
        }
        self.record_commerce(tick, intent, crate::commerce::COUNTER_ENTERED, &fields)?;
        self.intent_fact(intent)
    }

    fn counter_leave(&mut self, tick: u64, intent: &Intent) -> Result<&Fact, IntentRejection> {
        let station = self.counter_session(intent)?;
        let commerce = self.log.state().delivery.commerce();
        if !commerce.is_at_station_counter(intent.character, station) {
            return Err(IntentRejection::Delivery(DeliveryError::NotAtCounter));
        }
        let counter = commerce
            .counter_present(intent.character)
            .ok_or(IntentRejection::Delivery(DeliveryError::NotAtCounter))?;
        let id = |entity: EntityId| i64::try_from(entity.0).unwrap_or(i64::MAX);
        self.record_commerce(
            tick,
            intent,
            crate::commerce::COUNTER_LEFT,
            &[
                ("character", id(intent.character)),
                ("counter", id(counter)),
            ],
        )?;
        self.intent_fact(intent)
    }

    /// Opening the terminal reads the local prices: one observation per good of the station.
    /// R21: the preparation of every container of the character in storage at the station of
    /// their counter starts again, one after the other.
    /// The vessel the character is aboard, with the station it is moored at (if any).
    fn handling_scene(
        &self,
        intent: &Intent,
    ) -> Result<(EntityId, Option<EntityId>), IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let vessel = self
            .entities()
            .location_of(intent.character)
            .and_then(|place| self.entities().vessel_at(place))
            .ok_or(IntentRejection::Cargo(CargoError::RampNotReachable))?;
        Ok((vessel, self.entities().moored_at(vessel)))
    }

    /// Records the facts of one handling intention: the first is tied to the intention.
    fn record_handling(
        &mut self,
        tick: u64,
        intent: &Intent,
        facts: Vec<DeclaredFact>,
    ) -> Result<&Fact, IntentRejection> {
        let registry = self.catalog().ledger_registry();
        for (index, fact) in facts.into_iter().enumerate() {
            if index == 0 {
                self.record_source_by(
                    tick,
                    Emitter::IntentValidator,
                    fact,
                    Some((intent.character, intent.intent_id.clone())),
                )
                .map_err(|error| match error {
                    SubmitError::Log(error) => IntentRejection::Log(error),
                    _ => IntentRejection::Cargo(CargoError::HandlingTaskUnknown),
                })?;
            } else {
                self.record_component_and_apply(
                    &registry,
                    ComponentFact {
                        tick,
                        cause: format!("intent:{}:{index}", intent.intent_id),
                        fact,
                    },
                )
                .map_err(IntentRejection::Log)?;
            }
        }
        let key = self
            .log
            .state()
            .intent(&intent.intent_id)
            .ok_or(IntentRejection::Cargo(CargoError::HandlingTaskUnknown))?;
        Ok(self.log.indexed(key))
    }

    fn ramp_command(
        &mut self,
        tick: u64,
        intent: &Intent,
        open: bool,
    ) -> Result<&Fact, IntentRejection> {
        let (vessel, _) = self.handling_scene(intent)?;
        let fact = self
            .log
            .state()
            .cargo
            .plan_ramp(vessel, open)
            .map_err(IntentRejection::Cargo)?;
        match fact {
            Some(fact) => self.record_handling(tick, intent, vec![fact]),
            None => Err(IntentRejection::Cargo(CargoError::RampMoving)),
        }
    }

    fn handling_begin(
        &mut self,
        tick: u64,
        intent: &Intent,
        container: EntityId,
        direction: i64,
        executor: Option<EntityId>,
    ) -> Result<&Fact, IntentRejection> {
        let (vessel, _) = self.handling_scene(intent)?;
        let actor = executor.unwrap_or(intent.character);
        if actor != intent.character {
            let place = self.entities().location_of(intent.character);
            let is_crew = self
                .entities()
                .crew_of(vessel)
                .any(|(member, _)| *member == actor);
            if !is_crew || self.entities().location_of(actor) != place {
                return Err(IntentRejection::Cargo(CargoError::RampNotReachable));
            }
        }
        let fact = self
            .log
            .state()
            .cargo
            .plan_begin(vessel, actor, container, direction)
            .map_err(IntentRejection::Cargo)?;
        self.record_handling(tick, intent, vec![fact])
    }

    fn handling_transfer(
        &mut self,
        tick: u64,
        intent: &Intent,
        container: EntityId,
        direction: i64,
        slot: i64,
    ) -> Result<&Fact, IntentRejection> {
        let (vessel, station) = self.handling_scene(intent)?;
        let fact = self
            .log
            .state()
            .cargo
            .plan_transfer(vessel, container, direction, slot, station)
            .map_err(IntentRejection::Cargo)?;
        if direction == 1 {
            self.deliver_on_removal(tick, container, station);
        }
        self.record_handling(tick, intent, vec![fact])
    }

    fn handling_place(
        &mut self,
        tick: u64,
        intent: &Intent,
        task: i64,
        slot: i64,
    ) -> Result<&Fact, IntentRejection> {
        self.handling_scene(intent)?;
        let fact = self
            .log
            .state()
            .cargo
            .plan_place(task, slot)
            .map_err(IntentRejection::Cargo)?;
        self.record_handling(tick, intent, vec![fact])
    }

    fn handling_end(
        &mut self,
        tick: u64,
        intent: &Intent,
        task: i64,
        cancel: bool,
    ) -> Result<&Fact, IntentRejection> {
        let (_, station) = self.handling_scene(intent)?;
        let cargo = &self.log.state().cargo;
        let facts = if cancel {
            cargo.plan_cancel(task, station)
        } else {
            cargo.plan_complete(task, station)
        }
        .map_err(IntentRejection::Cargo)?;
        self.record_handling(tick, intent, facts)
    }

    fn container_unlock(
        &mut self,
        tick: u64,
        intent: &Intent,
        container: EntityId,
    ) -> Result<&Fact, IntentRejection> {
        let (vessel, _) = self.handling_scene(intent)?;
        let cargo = &self.log.state().cargo;
        if cargo.carrier_of(container) != Some(vessel) {
            return Err(IntentRejection::Cargo(CargoError::UnknownContainer));
        }
        let fact = cargo
            .plan_unlock(container)
            .map_err(IntentRejection::Cargo)?;
        self.record_handling(tick, intent, vec![fact])
    }

    fn containers_restage(&mut self, tick: u64, intent: &Intent) -> Result<&Fact, IntentRejection> {
        let station = self.counter_session(intent)?;
        let docked = self
            .entities()
            .location_of(intent.character)
            .and_then(|place| self.entities().vessel_at(place))
            .and_then(|vessel| self.entities().moored_at(vessel))
            .is_some();
        if !docked {
            return Err(IntentRejection::Cargo(CargoError::NotDocked));
        }
        if !self
            .log
            .state()
            .delivery
            .commerce()
            .is_at_station_counter(intent.character, station)
        {
            return Err(IntentRejection::Delivery(DeliveryError::NotAtCounter));
        }
        let stored = self.log.state().cargo.stored_for(intent.character, station);
        if stored.is_empty() {
            return Err(IntentRejection::Cargo(CargoError::NothingStored));
        }
        let preparation = self
            .log
            .state()
            .cargo
            .format()
            .map_or(0, |format| format.preparation);
        let registry = self.catalog().ledger_registry();
        let id = |entity: EntityId| i64::try_from(entity.0).unwrap_or(i64::MAX);
        for (index, container) in stored.into_iter().enumerate() {
            let queue_end = self.log.state().cargo.last_ready_at(station).unwrap_or(0);
            let ready_at = tick
                .max(queue_end)
                .saturating_add(u64::try_from(preparation).unwrap_or(0));
            let fact = DeclaredFact {
                fact: crate::rule::TypeRef {
                    name: crate::cargo::PREPARATION_STARTED.into(),
                    version: 1,
                },
                fields: [
                    ("container", id(container)),
                    ("station", id(station)),
                    ("ready_at", i64::try_from(ready_at).unwrap_or(i64::MAX)),
                ]
                .into_iter()
                .map(|(name, value)| (name.into(), value))
                .collect(),
            };
            if index == 0 {
                self.record_source_by(
                    tick,
                    Emitter::IntentValidator,
                    fact,
                    Some((intent.character, intent.intent_id.clone())),
                )
                .map_err(|error| match error {
                    SubmitError::Log(error) => IntentRejection::Log(error),
                    _ => IntentRejection::Cargo(CargoError::NothingStored),
                })?;
            } else {
                self.record_component_and_apply(
                    &registry,
                    ComponentFact {
                        tick,
                        cause: format!("container:{}:preparation", container.0),
                        fact,
                    },
                )
                .map_err(IntentRejection::Log)?;
            }
        }
        let key = self
            .log
            .state()
            .intent(&intent.intent_id)
            .ok_or(IntentRejection::Cargo(CargoError::NothingStored))?;
        Ok(self.log.indexed(key))
    }

    fn terminal_open(&mut self, tick: u64, intent: &Intent) -> Result<&Fact, IntentRejection> {
        let station = self.counter_session(intent)?;
        if !self
            .log
            .state()
            .delivery
            .commerce()
            .is_at_station_counter(intent.character, station)
        {
            return Err(IntentRejection::Delivery(DeliveryError::NotAtCounter));
        }
        let lines: Vec<(i64, i64)> = self
            .log
            .state()
            .market
            .lines_of(i64::try_from(station.0).unwrap_or(i64::MAX))
            .map(|(good, line)| (good, line.price))
            .collect();
        if lines.is_empty() {
            return Err(IntentRejection::Delivery(DeliveryError::NoMarket));
        }
        let id = |entity: EntityId| i64::try_from(entity.0).unwrap_or(i64::MAX);
        for (good, price) in lines {
            self.record_commerce(
                tick,
                intent,
                crate::commerce::PRICE_OBSERVED,
                &[
                    ("observer", id(intent.character)),
                    ("station", id(station)),
                    ("good", good),
                    ("tick", i64::try_from(tick).unwrap_or(i64::MAX)),
                    ("price", price),
                ],
            )?;
        }
        let key = self
            .log
            .state()
            .intent(&intent.intent_id)
            .ok_or(IntentRejection::Delivery(DeliveryError::NotAtCounter))?;
        Ok(self.log.indexed(key))
    }

    /// Verdict of each line of a basket, in order, as if the lines were taken one after the other.
    fn basket_review(
        &self,
        tick: u64,
        character: EntityId,
        station: EntityId,
        vessel: EntityId,
        lines: &[crate::commerce::BasketLine],
    ) -> Vec<crate::commerce::LineReview> {
        use crate::commerce::{LineReview, LineVerdict};
        let state = self.log.state();
        let has_terms = state.delivery.terms().is_some();
        let mut taken_offer: BTreeMap<EntityId, i64> = BTreeMap::new();
        let mut taken_stock: BTreeMap<(EntityId, i64), i64> = BTreeMap::new();
        let mut taken_container: BTreeMap<EntityId, i64> = BTreeMap::new();
        let mut deposits = 0_i64;
        let mut review = Vec::new();
        for line in lines {
            let verdict = (|| {
                let offer = state.delivery.contract(line.contract).copied();
                match offer {
                    Some(item)
                        if item.status == ContractStatus::Available
                            && item.offer_station == station
                            && !self.is_contract_reserved(character, line.contract) => {}
                    _ => return LineVerdict::Unavailable,
                }
                if let Some(container) = line.container
                    && state.cargo.carrier_of(container) != Some(vessel)
                {
                    return LineVerdict::WrongContainer;
                }
                let already = taken_offer.get(&line.contract).copied().unwrap_or(0);
                let left = state
                    .delivery
                    .remainder(line.contract)
                    .saturating_sub(already);
                if !has_terms {
                    if line.quantity.is_some() || already > 0 {
                        return LineVerdict::Reduced { available: 0 };
                    }
                    return LineVerdict::Accepted;
                }
                if left <= 0 {
                    return LineVerdict::Reduced { available: 0 };
                }
                let quantity = line.quantity.unwrap_or(left);
                if quantity <= 0 || quantity > left {
                    return LineVerdict::Reduced { available: left };
                }
                if line.container.is_none() {
                    let item = offer.unwrap();
                    let key = (item.offer_station, item.good);
                    let stock = state.stock(key.0, key.1);
                    let free = stock.saturating_sub(taken_stock.get(&key).copied().unwrap_or(0));
                    if quantity > free {
                        let available = if free < state.delivery.terms().unwrap().min_quantity
                            && free != left
                        {
                            0
                        } else {
                            free
                        };
                        return LineVerdict::Reduced { available };
                    }
                }
                if let Some(container) = line.container {
                    let committed: i64 = state
                        .delivery
                        .accepted_for_vessel(vessel)
                        .filter(|contract| contract.container == Some(container))
                        .map(|contract| contract.quantity)
                        .sum();
                    let in_batch = taken_container.get(&container).copied().unwrap_or(0);
                    let free = state
                        .cargo
                        .capacity_of(container)
                        .unwrap_or(0)
                        .saturating_sub(committed)
                        .saturating_sub(in_batch);
                    if quantity > free {
                        return LineVerdict::Capacity {
                            available: free.max(0),
                        };
                    }
                }
                match self.part_source(
                    tick,
                    line.contract,
                    (character, vessel, line.container),
                    Some(quantity),
                    character,
                ) {
                    Ok(source) => {
                        let deposit = source.fields.get("deposit").copied().unwrap_or(0);
                        let held = state.credit.available(character).unwrap_or(0);
                        if deposits.saturating_add(deposit) > held {
                            return LineVerdict::Deposit;
                        }
                        deposits = deposits.saturating_add(deposit);
                        *taken_offer.entry(line.contract).or_insert(0) += quantity;
                        if line.container.is_none() {
                            let item = offer.unwrap();
                            *taken_stock
                                .entry((item.offer_station, item.good))
                                .or_insert(0) += quantity;
                        }
                        if let Some(container) = line.container {
                            *taken_container.entry(container).or_insert(0) += quantity;
                        }
                        LineVerdict::Accepted
                    }
                    Err(DeliveryError::InsufficientDeposit) => LineVerdict::Deposit,
                    Err(DeliveryError::InsufficientQuantity) => {
                        LineVerdict::Reduced { available: left }
                    }
                    Err(_) => LineVerdict::Unavailable,
                }
            })();
            if !has_terms && verdict == LineVerdict::Accepted {
                *taken_offer.entry(line.contract).or_insert(0) += 1;
            }
            review.push(LineReview {
                line: *line,
                verdict,
            });
        }
        review
    }

    /// A basket is validated as one batch: one refused line refuses all and records nothing.
    /// Percentage the seller facing `character` keeps of a contract accepted at `station` at
    /// `tick`: the more factions trade there, the less. Nothing without a seller.
    pub fn counter_commission_rate(
        &self,
        character: EntityId,
        station: EntityId,
        tick: u64,
    ) -> i64 {
        if self
            .log
            .state()
            .delivery
            .commerce()
            .seller_for(character)
            .is_none()
        {
            return 0;
        }
        11 - self.trade_factions_at(station, tick).len().clamp(1, 8) as i64
    }

    fn assign_counter_commission(
        &mut self,
        tick: u64,
        intent: &Intent,
        station: EntityId,
        source: &DeclaredFact,
    ) -> Result<(), IntentRejection> {
        if let Some(issuer) = self
            .log
            .state()
            .delivery
            .commerce()
            .seller_for(intent.character)
        {
            let contract = source
                .fields
                .get("part")
                .or_else(|| source.fields.get("contract"))
                .copied()
                .unwrap();
            let rate = self.counter_commission_rate(intent.character, station, tick);
            let assignment = DeclaredFact {
                fact: crate::rule::TypeRef {
                    name: crate::commerce::COMMISSION_ASSIGNED.into(),
                    version: 1,
                },
                fields: [
                    ("contract".into(), contract),
                    ("issuer".into(), issuer.0 as i64),
                    ("rate".into(), rate),
                ]
                .into_iter()
                .collect(),
            };
            self.record_source_by(tick, Emitter::IntentValidator, assignment, None)
                .map_err(|error| match error {
                    SubmitError::Log(error) => IntentRejection::Log(error),
                    _ => IntentRejection::Delivery(DeliveryError::ContractUnavailable),
                })?;
        }
        Ok(())
    }

    fn basket_submit(
        &mut self,
        tick: u64,
        intent: &Intent,
        vessel: EntityId,
        lines: &[crate::commerce::BasketLine],
    ) -> Result<&Fact, IntentRejection> {
        let station = self.counter_session(intent)?;
        let location = self
            .entities()
            .location_of(intent.character)
            .ok_or(IntentRejection::Delivery(DeliveryError::NotAtOfferStation))?;
        if self.entities().vessel_at(location) != Some(vessel)
            || self.entities().moored_at(vessel) != Some(station)
        {
            return Err(IntentRejection::Delivery(DeliveryError::NotDocked));
        }
        if !self
            .log
            .state()
            .delivery
            .commerce()
            .is_at_station_counter(intent.character, station)
        {
            return Err(IntentRejection::Delivery(DeliveryError::NotAtCounter));
        }
        if lines.is_empty() {
            return Err(IntentRejection::Delivery(
                DeliveryError::ContractUnavailable,
            ));
        }
        let review = self.basket_review(tick, intent.character, station, vessel, lines);
        if review
            .iter()
            .any(|entry| entry.verdict != crate::commerce::LineVerdict::Accepted)
        {
            return Err(IntentRejection::Basket(review));
        }
        for line in lines {
            let source = if self.log.state().delivery.terms().is_some() {
                self.part_source(
                    tick,
                    line.contract,
                    (intent.character, vessel, line.container),
                    line.quantity,
                    intent.character,
                )
                .map_err(IntentRejection::Delivery)?
            } else {
                let container = line.container.ok_or(IntentRejection::Delivery(
                    DeliveryError::ContractUnavailable,
                ))?;
                Self::whole_acceptance(line.contract, intent.character, vessel, container)
            };
            self.record_source_by(
                tick,
                Emitter::IntentValidator,
                source.clone(),
                Some((intent.character, intent.intent_id.clone())),
            )
            .map_err(|error| match error {
                SubmitError::Log(error) => IntentRejection::Log(error),
                _ => IntentRejection::Delivery(DeliveryError::ContractUnavailable),
            })?;
            self.assign_counter_commission(tick, intent, station, &source)?;
            if line.container.is_none() {
                self.pack_part(tick, line.contract, &source)?;
            }
        }
        let key = self
            .log
            .state()
            .intent(&intent.intent_id)
            .ok_or(IntentRejection::Delivery(
                DeliveryError::ContractUnavailable,
            ))?;
        Ok(self.log.indexed(key))
    }

    fn delivery_documents_present(
        &mut self,
        tick: u64,
        intent: &Intent,
        manifest: Manifest,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        if manifest.good < 0 || manifest.quantity < 0 {
            return Err(IntentRejection::Delivery(
                DeliveryError::ContractUnavailable,
            ));
        }
        let station = self
            .delivery_station_for_character(intent.character)
            .map_err(|_| IntentRejection::Delivery(DeliveryError::WrongDestination))?;
        if station != manifest.destination {
            return Err(IntentRejection::Delivery(DeliveryError::WrongDestination));
        }
        let item = self
            .log
            .state()
            .delivery
            .contract(manifest.contract)
            .ok_or(IntentRejection::Delivery(DeliveryError::UnknownContract))?;
        if item.status != ContractStatus::Accepted {
            return Err(IntentRejection::Delivery(
                DeliveryError::ContractNotAccepted,
            ));
        }
        if item.accepted_by != Some(intent.character) || item.container != Some(manifest.container)
        {
            return Err(IntentRejection::Delivery(
                DeliveryError::ContractNotAccepted,
            ));
        }
        let source = DeclaredFact {
            fact: crate::rule::TypeRef {
                name: crate::delivery::DOCUMENTS_PRESENTED.into(),
                version: 1,
            },
            fields: [
                (
                    "contract".into(),
                    i64::try_from(manifest.contract.0).unwrap_or(i64::MAX),
                ),
                (
                    "destination".into(),
                    i64::try_from(manifest.destination.0).unwrap_or(i64::MAX),
                ),
                ("good".into(), manifest.good),
                ("quantity".into(), manifest.quantity),
                (
                    "container".into(),
                    i64::try_from(manifest.container.0).unwrap_or(i64::MAX),
                ),
            ]
            .into_iter()
            .collect(),
        };
        self.record_source_by(
            tick,
            Emitter::IntentValidator,
            source,
            Some((intent.character, intent.intent_id.clone())),
        )
        .map_err(|error| match error {
            SubmitError::Log(error) => IntentRejection::Log(error),
            _ => IntentRejection::Delivery(DeliveryError::ManifestMissing),
        })?;
        let key = self
            .log
            .state()
            .intent(&intent.intent_id)
            .ok_or(IntentRejection::Delivery(DeliveryError::ManifestMissing))?;
        Ok(self.log.indexed(key))
    }

    fn delivery_inspection_request(
        &mut self,
        tick: u64,
        intent: &Intent,
        contract: EntityId,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let item = self
            .log
            .state()
            .delivery
            .contract(contract)
            .copied()
            .ok_or(IntentRejection::Delivery(DeliveryError::UnknownContract))?;
        if item.status != ContractStatus::Accepted {
            return Err(IntentRejection::Delivery(
                DeliveryError::ContractNotAccepted,
            ));
        }
        let station = self
            .delivery_station_for_character(intent.character)
            .map_err(|_| IntentRejection::Delivery(DeliveryError::WrongDestination))?;
        if station != item.destination {
            return Err(IntentRejection::Delivery(DeliveryError::WrongDestination));
        }
        if self.log.state().delivery.manifest(contract).is_none() {
            return Err(IntentRejection::Delivery(DeliveryError::ManifestMissing));
        }
        let source = DeclaredFact {
            fact: crate::rule::TypeRef {
                name: crate::delivery::INSPECTION_REQUESTED.into(),
                version: 1,
            },
            fields: [(
                "contract".into(),
                i64::try_from(contract.0).unwrap_or(i64::MAX),
            )]
            .into_iter()
            .collect(),
        };
        self.record_source_by(
            tick,
            Emitter::IntentValidator,
            source,
            Some((intent.character, intent.intent_id.clone())),
        )
        .map_err(|error| match error {
            SubmitError::Log(error) => IntentRejection::Log(error),
            _ => IntentRejection::Delivery(DeliveryError::InspectionNotRequested),
        })?;
        let key = self
            .log
            .state()
            .intent(&intent.intent_id)
            .ok_or(IntentRejection::Delivery(
                DeliveryError::InspectionNotRequested,
            ))?;
        Ok(self.log.indexed(key))
    }

    fn delivery_cargo_seize(
        &mut self,
        tick: u64,
        intent: &Intent,
        contract: EntityId,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let item = self
            .log
            .state()
            .delivery
            .contract(contract)
            .copied()
            .ok_or(IntentRejection::Delivery(DeliveryError::UnknownContract))?;
        if item.status != ContractStatus::Accepted {
            return Err(IntentRejection::Delivery(
                DeliveryError::ContractNotAccepted,
            ));
        }
        let station = self
            .entities()
            .location_of(intent.character)
            .ok_or(IntentRejection::Delivery(DeliveryError::WrongDestination))?;
        if station != item.destination {
            return Err(IntentRejection::Delivery(DeliveryError::WrongDestination));
        }
        if !matches!(
            self.log.state().delivery.inspection(contract),
            Some(InspectionState::Completed(
                InspectionResult::QuantityOutsideTolerance | InspectionResult::GoodMismatch
            ))
        ) {
            return Err(IntentRejection::Delivery(
                DeliveryError::InspectionNotRequested,
            ));
        }
        let source = DeclaredFact {
            fact: crate::rule::TypeRef {
                name: crate::delivery::CARGO_SEIZED.into(),
                version: 1,
            },
            fields: [(
                "contract".into(),
                i64::try_from(contract.0).unwrap_or(i64::MAX),
            )]
            .into_iter()
            .collect(),
        };
        self.record_source_by(
            tick,
            Emitter::IntentValidator,
            source,
            Some((intent.character, intent.intent_id.clone())),
        )
        .map_err(|error| match error {
            SubmitError::Log(error) => IntentRejection::Log(error),
            _ => IntentRejection::Delivery(DeliveryError::InspectionNotRequested),
        })?;
        let key = self
            .log
            .state()
            .intent(&intent.intent_id)
            .ok_or(IntentRejection::Delivery(
                DeliveryError::InspectionNotRequested,
            ))?;
        Ok(self.log.indexed(key))
    }

    /// The partial closing of a delivery (`specs/noyau/reception-et-paiement.md`, R6): the
    /// character declares final what was received, which is paid in proportion.
    fn delivery_contract_close_partial(
        &mut self,
        tick: u64,
        intent: &Intent,
        contract: EntityId,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let station = self
            .delivery_station_for_character(intent.character)
            .map_err(|_| IntentRejection::Delivery(DeliveryError::WrongDestination))?;
        let item = self
            .log
            .state()
            .delivery
            .contract(contract)
            .copied()
            .ok_or(IntentRejection::Delivery(DeliveryError::UnknownContract))?;
        if item.destination != station {
            return Err(IntentRejection::Delivery(DeliveryError::WrongDestination));
        }
        if item.accepted_by != Some(intent.character) || item.status != ContractStatus::Accepted {
            return Err(IntentRejection::Delivery(
                DeliveryError::ContractNotAccepted,
            ));
        }
        let received = self.log.state().delivery.received(contract);
        if received <= 0 {
            return Err(IntentRejection::Delivery(
                DeliveryError::InsufficientQuantity,
            ));
        }
        self.finish_contract(
            tick,
            contract,
            received,
            Some((intent.character, intent.intent_id.clone())),
        )?;
        let key = self
            .log
            .state()
            .intent(&intent.intent_id)
            .ok_or(IntentRejection::Delivery(
                DeliveryError::ContractNotAccepted,
            ))?;
        Ok(self.log.indexed(key))
    }

    /// A container of an accepted contract taken out of the vessel at the destination hands
    /// its goods over in the same gesture: the unloading, then the reception and the payment.
    /// Anywhere else the removal only moves the container.
    fn deliver_on_removal(&mut self, tick: u64, container: EntityId, station: Option<EntityId>) {
        let state = self.log.state();
        let Some(item) = state.delivery.accepted_for_container(container).copied() else {
            return;
        };
        let Some(content) = state
            .cargo
            .container(container)
            .and_then(|container| container.content())
        else {
            return;
        };
        if station != Some(item.destination) {
            return;
        }
        let (good, quantity) = (content.good, content.quantity);
        let unloaded = DeclaredFact {
            fact: crate::rule::TypeRef {
                name: crate::cargo::CONTAINER_UNLOADED.into(),
                version: 1,
            },
            fields: [
                (
                    "container".into(),
                    i64::try_from(container.0).unwrap_or(i64::MAX),
                ),
                (
                    "station".into(),
                    i64::try_from(item.destination.0).unwrap_or(i64::MAX),
                ),
                ("good".into(), good),
                ("quantity".into(), quantity),
            ]
            .into_iter()
            .collect(),
        };
        if self
            .record_source_by(tick, Emitter::IntentValidator, unloaded, None)
            .is_ok()
        {
            self.receive_after_unload(tick, container);
        }
    }

    /// The reception that follows an unloading (`specs/noyau/reception-et-paiement.md`, R2 to
    /// R5): when the container of an accepted contract is unloaded at its destination and the
    /// whole quantity is there, the contract is closed and paid. Otherwise nothing happens and
    /// the contract stays active.
    fn receive_after_unload(&mut self, tick: u64, container: EntityId) {
        let state = self.log.state();
        let Some(item) = state.delivery.accepted_for_container(container).copied() else {
            return;
        };
        let received = state.delivery.received(item.contract);
        if received < item.quantity || state.delivery.manifest(item.contract).is_some() {
            return;
        }
        let manifest = DeclaredFact {
            fact: crate::rule::TypeRef {
                name: crate::delivery::DOCUMENTS_PRESENTED.into(),
                version: 1,
            },
            fields: [
                (
                    "contract".into(),
                    i64::try_from(item.contract.0).unwrap_or(i64::MAX),
                ),
                (
                    "destination".into(),
                    i64::try_from(item.destination.0).unwrap_or(i64::MAX),
                ),
                ("good".into(), item.good),
                ("quantity".into(), received),
                (
                    "container".into(),
                    i64::try_from(container.0).unwrap_or(i64::MAX),
                ),
            ]
            .into_iter()
            .collect(),
        };
        if self
            .record_source_by(tick, Emitter::IntentValidator, manifest, None)
            .is_err()
        {
            return;
        }
        // A refusal (irregular papers, inspection pending, no account) leaves the contract
        // active: the reception is never forced.
        let _ = self.finish_contract(tick, item.contract, received, None);
    }

    /// Those who serve aboard `vessel` beside `carrier`: the player who joined its crew, or `None`
    /// for anyone else.
    fn paid_crew(&self, vessel: Option<EntityId>, carrier: EntityId) -> Vec<Option<EntityId>> {
        let state = self.log.state();
        vessel
            .into_iter()
            .flat_map(|vessel| state.entities.crew_of(vessel))
            .map(|(member, _)| *member)
            .filter(|member| *member != carrier)
            .map(|member| state.guests.service(member).map(|_| member))
            .collect()
    }

    /// Records the closing of `contract` for `received` goods: completion, settlement of the
    /// deposit and the bill, the payment being proportional to what was received.
    fn finish_contract(
        &mut self,
        tick: u64,
        contract: EntityId,
        received: i64,
        by: Option<(EntityId, String)>,
    ) -> Result<(), IntentRejection> {
        let item = self
            .log
            .state()
            .delivery
            .contract(contract)
            .copied()
            .ok_or(IntentRejection::Delivery(DeliveryError::UnknownContract))?;
        let character = item.accepted_by.ok_or(IntentRejection::Delivery(
            DeliveryError::ContractNotAccepted,
        ))?;
        let station = item.destination;
        if item.status != ContractStatus::Accepted {
            return Err(IntentRejection::Delivery(
                DeliveryError::ContractNotAccepted,
            ));
        }
        if !matches!(
            self.log.state().delivery.inspection(contract),
            Some(
                InspectionState::NotRequested
                    | InspectionState::Completed(InspectionResult::Conforming)
            )
        ) {
            return Err(IntentRejection::Delivery(DeliveryError::InspectionRequired));
        }
        let settlement = self.log.state().delivery.settlement(contract, tick);
        // What travels without papers pays neither commission nor port fee.
        let declared = self.log.state().quests.smuggled_by(contract).is_none();
        let id = |id: EntityId| i64::try_from(id.0).unwrap_or(i64::MAX);
        // The goods already entered the stock with the unloading: the completion moves none.
        let completion = DeclaredFact {
            fact: crate::rule::TypeRef {
                name: crate::delivery::CONTRACT_COMPLETED.into(),
                version: 1,
            },
            fields: [
                ("contract".into(), id(contract)),
                ("destination".into(), id(station)),
                (
                    "container".into(),
                    id(item.container.unwrap_or(EntityId(0))),
                ),
                ("good".into(), item.good),
                ("quantity".into(), 0),
            ]
            .into_iter()
            .collect(),
        };
        // The proportional payment, rounded down, without any floating point.
        let due = if item.quantity > 0 && received < item.quantity {
            i64::try_from(
                i128::from(item.payment) * i128::from(received) / i128::from(item.quantity),
            )
            .unwrap_or(0)
        } else {
            item.payment
        };
        let bill = (due > 0).then(|| DeclaredFact {
            fact: crate::rule::TypeRef {
                name: crate::credit::BILL_ISSUED.into(),
                version: 1,
            },
            fields: [
                ("debtor".into(), id(station)),
                ("creditor".into(), id(character)),
                ("amount".into(), due),
            ]
            .into_iter()
            .collect(),
        });
        if let Some(bill) = &bill {
            // Checked before anything is recorded: the completion and its payment go together.
            self.log
                .state()
                .credit
                .check_bill(bill)
                .map_err(|_| IntentRejection::Delivery(DeliveryError::AccountMissing))?;
        }
        let commission = self
            .log
            .state()
            .delivery
            .commerce()
            .commission(contract, due)
            .filter(|(issuer, amount)| declared && *issuer != character && *amount > 0)
            .map(|(issuer, amount)| DeclaredFact {
                fact: crate::rule::TypeRef {
                    name: crate::credit::BILL_ISSUED.into(),
                    version: 1,
                },
                fields: [
                    ("debtor".into(), id(character)),
                    ("creditor".into(), id(issuer)),
                    ("amount".into(), amount),
                ]
                .into_iter()
                .collect(),
            });
        if let Some(commission) = &commission {
            self.log
                .state()
                .credit
                .check_bill(commission)
                .map_err(|_| IntentRejection::Delivery(DeliveryError::AccountMissing))?;
        }
        // Fuel and port fee, paid to the port of arrival out of what is left, then the crew.
        let paid_away = commission
            .as_ref()
            .and_then(|bill| bill.fields.get("amount"))
            .copied()
            .unwrap_or(0);
        let (trip, share) = self
            .log
            .state()
            .delivery
            .zone_tariff(item.offer_station, station)
            .filter(|_| declared)
            .map(|zone| zone.expenses((due - paid_away).max(0), received.min(item.quantity)))
            .unwrap_or((0, 0));
        // The crew shares equally: each player receives its part, the others spend theirs in the
        // port.
        let crew = self.paid_crew(item.vessel, character);
        let part = share / i64::try_from(crew.len().max(1)).unwrap_or(i64::MAX);
        let players: Vec<EntityId> = crew.iter().flatten().copied().collect();
        let paid = part * i64::try_from(players.len()).unwrap_or(0);
        let ashore = match players.len() < crew.len() {
            true => share - paid,
            false => 0,
        };
        let expenses: Vec<DeclaredFact> = [(station, trip), (station, ashore)]
            .into_iter()
            .chain(players.into_iter().map(|player| (player, part)))
            .filter(|(_, amount)| *amount > 0)
            .map(|(payee, amount)| DeclaredFact {
                fact: crate::rule::TypeRef {
                    name: crate::credit::BILL_ISSUED.into(),
                    version: 1,
                },
                fields: [
                    ("debtor".into(), id(character)),
                    ("creditor".into(), id(payee)),
                    ("amount".into(), amount),
                ]
                .into_iter()
                .collect(),
            })
            .collect();
        for expense in &expenses {
            self.log
                .state()
                .credit
                .check_bill(expense)
                .map_err(|_| IntentRejection::Delivery(DeliveryError::AccountMissing))?;
        }
        let refusal = |error: SubmitError| match error {
            SubmitError::Log(error) => IntentRejection::Log(error),
            _ => IntentRejection::Delivery(DeliveryError::ContractNotAccepted),
        };
        self.record_source_by(tick, Emitter::IntentValidator, completion, by)
            .map_err(refusal)?;
        // A part returns its deposit, less its penalty (contracting spec, section 3.4).
        if let Some(settlement) = settlement {
            self.record_source_by(tick, Emitter::IntentValidator, settlement, None)
                .map_err(refusal)?;
        }
        if let Some(bill) = bill {
            self.record_source_by(tick, Emitter::IntentValidator, bill, None)
                .map_err(refusal)?;
        }
        if let Some(commission) = commission {
            self.record_source_by(tick, Emitter::IntentValidator, commission, None)
                .map_err(refusal)?;
        }
        for expense in expenses {
            self.record_source_by(tick, Emitter::IntentValidator, expense, None)
                .map_err(refusal)?;
        }
        Ok(())
    }

    fn cargo_load(
        &mut self,
        tick: u64,
        intent: &Intent,
        container: EntityId,
        good: i64,
        quantity: i64,
        executor: Option<EntityId>,
    ) -> Result<&Fact, IntentRejection> {
        let (actor, station) = self.cargo_actor(intent, container, executor)?;
        // The goods of an accepted contract belong to its destination from the loading.
        let destination = self
            .log
            .state()
            .delivery
            .accepted_for_container(container)
            .map(|item| item.destination);
        let source = DeclaredFact {
            fact: crate::rule::TypeRef {
                name: crate::cargo::CONTAINER_LOADED.into(),
                version: 1,
            },
            fields: [
                (
                    "container".into(),
                    i64::try_from(container.0).unwrap_or(i64::MAX),
                ),
                (
                    "station".into(),
                    i64::try_from(station.0).unwrap_or(i64::MAX),
                ),
                ("good".into(), good),
                ("quantity".into(), quantity),
            ]
            .into_iter()
            .chain(
                destination
                    .map(|place| ("owner".into(), i64::try_from(place.0).unwrap_or(i64::MAX))),
            )
            .collect(),
        };
        self.record_source_by(
            tick,
            Emitter::IntentValidator,
            source,
            Some((actor, intent.intent_id.clone())),
        )
        .map_err(|error| match error {
            SubmitError::Cargo(error) => IntentRejection::Cargo(error),
            SubmitError::Log(error) => IntentRejection::Log(error),
            _ => IntentRejection::Cargo(CargoError::BadQuantity),
        })?;
        let key = self
            .log
            .state()
            .intent(&intent.intent_id)
            .ok_or(IntentRejection::Cargo(CargoError::BadQuantity))?;
        Ok(self.log.indexed(key))
    }

    fn cargo_unload(
        &mut self,
        tick: u64,
        intent: &Intent,
        container: EntityId,
        quantity: i64,
        executor: Option<EntityId>,
    ) -> Result<&Fact, IntentRejection> {
        let (actor, station) = self.cargo_actor(intent, container, executor)?;
        let good = self
            .log
            .state()
            .cargo
            .container(container)
            .and_then(|container| container.content())
            .ok_or(IntentRejection::Cargo(CargoError::ContentMismatch))?
            .good;
        let source = DeclaredFact {
            fact: crate::rule::TypeRef {
                name: crate::cargo::CONTAINER_UNLOADED.into(),
                version: 1,
            },
            fields: [
                (
                    "container".into(),
                    i64::try_from(container.0).unwrap_or(i64::MAX),
                ),
                (
                    "station".into(),
                    i64::try_from(station.0).unwrap_or(i64::MAX),
                ),
                ("good".into(), good),
                ("quantity".into(), quantity),
            ]
            .into_iter()
            .collect(),
        };
        self.record_source_by(
            tick,
            Emitter::IntentValidator,
            source,
            Some((actor, intent.intent_id.clone())),
        )
        .map_err(|error| match error {
            SubmitError::Cargo(error) => IntentRejection::Cargo(error),
            SubmitError::Log(error) => IntentRejection::Log(error),
            _ => IntentRejection::Cargo(CargoError::ContentMismatch),
        })?;
        self.receive_after_unload(tick, container);
        let key = self
            .log
            .state()
            .intent(&intent.intent_id)
            .ok_or(IntentRejection::Cargo(CargoError::ContentMismatch))?;
        Ok(self.log.indexed(key))
    }

    /// The places with at least one dock attached to a body: identifier, name and label key of
    /// the body, by name (specs/noyau/ordre-de-depart.md, section 3.3).
    pub fn docks(&self) -> Vec<(EntityId, String, String)> {
        let state = self.log.state();
        let mut found: Vec<(EntityId, String, String)> = self
            .entities()
            .docked_places()
            .filter_map(|place| {
                let name = self.entities().place_name(place)?;
                let body = state.space.body_designation((place, self.kind_of(place)))?;
                Some((place, String::from(name), String::from(body)))
            })
            .collect();
        found.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
        found
    }

    /// Where a place stands off the centre of its body: whether it keeps its direction from the
    /// central body instead of turning with its own, its distance in metres and its angle in
    /// nanodegrees. `None` for a place at the centre.
    pub fn stand(&self, place: EntityId) -> Option<(bool, i64, i64)> {
        self.log.state().space.stand(place)
    }

    /// The places a vessel can orbit: identifier, label key of the body, which names the place,
    /// lowest and highest altitude in metres, gravitational parameter in millionths of km³/s²
    /// (specs/noyau/mise-en-orbite.md, section 3.1).
    pub fn orbits(&self) -> Vec<(EntityId, String, [i64; 3])> {
        let state = self.log.state();
        let around = state.around_flight();
        state
            .space
            .attached_places()
            .filter_map(|place| {
                let (lowest_m, highest_m) = Flight::orbit_altitudes(place, &around)?;
                let (_, gm) = state.space.orbited(place)?;
                Some((
                    place,
                    String::from(self.entities().place_name(place)?),
                    [lowest_m, highest_m, gm],
                ))
            })
            .collect()
    }

    /// Where a jump named `destination` leads: a station with a dock or a body to orbit.
    fn jump_destination(&self, destination: &str) -> Option<EntityId> {
        let docks = self
            .docks()
            .into_iter()
            .map(|(place, name, _)| (place, name));
        let orbits = self
            .orbits()
            .into_iter()
            .map(|(place, name, _)| (place, name));
        let mut named = docks.chain(orbits).filter(|(_, name)| name == destination);
        match (named.next(), named.next()) {
            (Some((place, _)), None) => Some(place),
            _ => None,
        }
    }

    /// Where a character stands aboard (`specs/noyau/presence-a-bord.md`, section 3.6): the
    /// truth of the engine, never sent as such to a client.
    pub fn room_of(&self, character: EntityId) -> RoomOf {
        self.room_at(character, self.now())
    }

    /// Where a character stands aboard at `tick`: a crew member that follows its routine moves
    /// with the time (`specs/noyau/routine-de-l-equipage.md`, section 3.6).
    pub fn room_at(&self, character: EntityId, tick: u64) -> RoomOf {
        let state = self.log.state();
        if let Some((vessel, room)) = state.crew_health.dead_room(character) {
            return RoomOf::InRoom {
                vessel,
                room: room.into(),
            };
        }
        state
            .presence
            .room_of(character, tick, &state.catalog, |vessel| {
                state.cargo.class_of(vessel)
            })
    }

    /// Hit points and death tick of a crew member, derived from the accepted hit facts.
    pub fn crew_hp(&self, character: EntityId) -> Option<u32> {
        self.log.state().crew_health.hp(character)
    }

    pub fn crew_dead_at(&self, character: EntityId) -> Option<u64> {
        self.log.state().crew_health.dead_at(character)
    }

    /// Hunger, tiredness and rest of a played character; `None` for the others.
    pub fn needs_of(&self, character: EntityId, tick: u64) -> Option<crate::needs::NeedsView> {
        let state = self.log.state();
        let health = &state.crew_health;
        state.needs.view(
            character,
            tick,
            health.hp(character).unwrap_or(0),
            health.wounds(character),
        )
    }

    /// The played characters whose player is there.
    pub fn present_characters(&self) -> Vec<EntityId> {
        self.log.state().needs.present().collect()
    }

    /// The tick from which an incapacitated played character may stand again.
    pub fn recovers_at(&self, character: EntityId) -> Option<u64> {
        let state = self.log.state();
        state.needs.view(character, 0, 0, 0)?;
        let down = state.needs.policy()?.down;
        Some(
            state
                .crew_health
                .dead_at(character)?
                .saturating_add(u64::from(down)),
        )
    }

    /// Organizations whose uniform this character owns, ordered by entity identifier.
    /// The uniforms a character can wear, one per organisation, ordered by organisation: those
    /// it carries, and its initial uniform while nobody has taken it.
    pub fn uniform_items(
        &self,
        character: EntityId,
    ) -> Vec<(EntityId, crate::personal_items::ItemId)> {
        let items = self.personal_items();
        let mut uniforms: Vec<_> = items
            .instances()
            .filter(|item| item.location == crate::personal_items::ItemLocation::Carried(character))
            .filter_map(|item| {
                items
                    .type_definition(item.item_type)
                    .filter(|definition| definition.equipable)
                    .and_then(|definition| definition.uniform_affiliation)
                    .map(|organization| (organization, item.id))
            })
            .collect();
        let initial = crate::personal_items::initial_uniform_item(character);
        if items.instance(initial).is_none()
            && let Some((organization, _)) = self.initial_affiliation_of(character)
        {
            uniforms.push((organization, initial));
        }
        uniforms.sort();
        uniforms.dedup_by_key(|(organization, _)| *organization);
        uniforms
    }

    /// The initial uniform of the crew member `member` (rank from 1) of the character's vessel.
    pub fn crew_uniform_item(
        &self,
        character: EntityId,
        member: u64,
    ) -> Option<crate::personal_items::ItemId> {
        let RoomOf::InRoom { vessel, .. } = self.room_of(character) else {
            return None;
        };
        self.projectile_target(vessel, member)
            .map(crate::personal_items::initial_uniform_item)
    }

    /// The initial uniform of the station character `handle` (rank from 1) where the
    /// character's vessel is moored.
    pub fn station_uniform_item(
        &self,
        character: EntityId,
        handle: u64,
    ) -> Option<crate::personal_items::ItemId> {
        let RoomOf::InRoom { vessel, .. } = self.room_of(character) else {
            return None;
        };
        let Ok(VesselState::Moored { station }) = self.vessel_state(vessel) else {
            return None;
        };
        self.station_character_target(station, handle)
            .map(crate::personal_items::initial_uniform_item)
    }

    /// The uniform the handle `handle` (rank from 1 in `uniform_items`) names; `Some(None)` for
    /// handle 0, civilian clothing.
    pub fn uniform_choice(
        &self,
        character: EntityId,
        handle: u64,
    ) -> Option<Option<crate::personal_items::ItemId>> {
        match handle.checked_sub(1) {
            None => Some(None),
            Some(index) => self
                .uniform_items(character)
                .get(usize::try_from(index).ok()?)
                .map(|(_, item)| Some(*item)),
        }
    }

    /// The floor the character stands on: the port module it reported while its vessel is
    /// moored, otherwise its room aboard.
    pub fn floor_of(&self, character: EntityId) -> Option<crate::personal_items::ItemLocation> {
        use crate::personal_items::ItemLocation;
        let RoomOf::InRoom { vessel, room } = self.room_of(character) else {
            return None;
        };
        match (
            self.docked_station_of(character),
            self.port_presence(character),
        ) {
            (Some(station), Some(presence)) if presence.present && presence.station == station => {
                Some(ItemLocation::StationFloor {
                    station,
                    module: presence.module,
                })
            }
            _ => Some(ItemLocation::Floor { vessel, room }),
        }
    }

    /// The items lying on the floor the character stands on.
    pub fn floor_items(
        &self,
        character: EntityId,
    ) -> Vec<crate::personal_items::PersonalItemInstance> {
        let Some(here) = self.floor_of(character) else {
            return Vec::new();
        };
        self.personal_items()
            .instances()
            .filter(|item| item.location == here)
            .cloned()
            .collect()
    }

    pub fn uniform_inventory(&self, character: EntityId) -> Vec<EntityId> {
        self.uniform_items(character)
            .into_iter()
            .map(|(organization, _)| organization)
            .collect()
    }

    pub fn uniform_available(&self, victim: EntityId) -> bool {
        self.crew_dead_at(victim).is_some()
            && !self.personal_items().legacy_uniform_taken(victim)
            && self.initial_affiliation_of(victim).is_some()
    }

    /// Personal item types and state-zero instances, as reconstructed from
    /// catalogue definitions and the authenticated zero-state snapshot.
    fn shipyard(&self) -> &crate::shipyard::Shipyard {
        &self.log.state().shipyard
    }

    /// The onboard systems the shipyards fit.
    pub fn equipment_offers(
        &self,
    ) -> impl Iterator<Item = (u64, &crate::shipyard::EquipmentOffer)> {
        self.shipyard().equipment()
    }

    /// The vessels the shipyards sell, in the order of their identifiers.
    pub fn vessel_offers(&self) -> impl Iterator<Item = (u64, &crate::shipyard::VesselOffer)> {
        self.shipyard().offers()
    }

    pub fn personal_items(&self) -> &crate::personal_items::PersonalItems {
        &self.log.state().personal_items
    }

    /// Personal inventory projection, available only to its commander in the private cabin.
    pub fn personal_storage_view(
        &self,
        character: EntityId,
    ) -> Result<Vec<crate::personal_items::PersonalItemInstance>, QueryRefusal> {
        if !self.at_own_locker(character) {
            return Err(QueryRefusal::PersonalStorageUnavailable);
        }
        Ok(self
            .personal_items()
            .instances()
            .filter(|item| item.location.holder() == Some(character))
            .cloned()
            .collect())
    }

    pub fn personal_storage_equipped(
        &self,
        character: EntityId,
    ) -> Result<Option<crate::personal_items::ItemId>, QueryRefusal> {
        self.personal_storage_view(character)?;
        Ok(self.personal_items().equipped(character).flatten())
    }

    pub fn personal_item_equipable(&self, item_type: crate::personal_items::ItemTypeId) -> bool {
        self.personal_items()
            .type_definition(item_type)
            .is_some_and(|definition| definition.equipable)
    }

    /// None means civilian clothing; absent change means the initial uniform.
    pub fn worn_uniform(&self, character: EntityId) -> Option<EntityId> {
        self.personal_items()
            .equipped(character)
            .map(|item| {
                item.and_then(|item| {
                    self.personal_items().instance(item).and_then(|instance| {
                        self.personal_items()
                            .type_definition(instance.item_type)
                            .and_then(|definition| definition.uniform_affiliation)
                    })
                })
            })
            .unwrap_or_else(|| self.initial_affiliation_of(character).map(|(id, _)| id))
    }

    pub fn uniform_appearance(&self, uniform: EntityId) -> Option<(String, String)> {
        self.population()
            .organization_appearance(uniform)
            .map(|(name, kind)| (name.into(), kind.into()))
    }

    /// Where the routine puts a crew member at `tick`, if it follows one
    /// (`specs/noyau/routine-de-l-equipage.md`, section 3.6). It writes nothing.
    pub fn routine_of(&self, character: EntityId, tick: u64) -> Option<RoutineAt> {
        if self.crew_hp(character) == Some(0) {
            return None;
        }
        let state = self.log.state();
        state
            .presence
            .routine_of(character, tick, &state.catalog, |vessel| {
                state.cargo.class_of(vessel)
            })
    }

    /// The watchkeeper of a vessel at `tick` (`specs/noyau/routine-de-l-equipage.md`,
    /// section 3.3), if any: the routine's, unless an order handed the watch over or an
    /// outgoing watchkeeper waits for a late relief (`specs/noyau/ordres-a-l-equipage.md`,
    /// section 3.7).
    pub fn watchkeeper(&self, vessel: EntityId, tick: u64) -> Option<EntityId> {
        let state = self.log.state();
        state
            .presence
            .effective_watchkeeper(vessel, tick, &state.catalog, |vessel| {
                state.cargo.class_of(vessel)
            })
            .filter(|character| self.crew_hp(*character) != Some(0))
    }

    /// What a crew member follows now: its routine, an order, or its way back
    /// (`specs/noyau/ordres-a-l-equipage.md`, section 3.7).
    pub fn crew_state(&self, character: EntityId) -> CrewState {
        let state = self.log.state();
        state
            .presence
            .crew_state(character, self.now(), &state.catalog, |vessel| {
                state.cargo.class_of(vessel)
            })
    }

    /// The activity of the day plan a crew member follows at `tick`; none under an order, whose
    /// kind no speech list names, and for a character an account controls.
    fn day_activity(&self, character: EntityId, tick: u64) -> Option<String> {
        if let CrewState::Order { .. } = self.crew_state(character) {
            return None;
        }
        self.routine_of(character, tick).map(|at| at.activity)
    }

    /// What is said aboard `vessel` at `tick` (`specs/noyau/paroles-de-l-equipage.md`,
    /// section 3.2), deduced since `memory` last heard, from the presence and from `facts`, the
    /// facts of the world the caller reads (the kernel never reads its log back); it writes
    /// nothing. A fresh memory hears nothing: it learns who is where and how many facts it saw.
    pub fn speech(
        &self,
        vessel: EntityId,
        tick: u64,
        facts: &[Fact],
        memory: &mut SpeechMemory,
    ) -> Vec<Utterance> {
        let state = self.log.state();
        let Some(definition) = state.presence.speech.as_ref() else {
            return Vec::new();
        };
        let routine = &state.presence.routine;
        let keeper = self.watchkeeper(vessel, tick);
        let Some(last) = memory.tick.filter(|last| *last <= tick) else {
            // A fresh memory, or a tick gone back: learn who is where, say nothing.
            let start = keeper.map(|k| {
                routine
                    .watch_at(vessel, tick)
                    .filter(|(r, _, _)| *r == k)
                    .map_or((k, tick), |(_, start, _)| (k, start))
            });
            *memory = SpeechMemory {
                tick: Some(tick),
                rooms: self.rooms_aboard(vessel, tick),
                watch: start,
                seen: facts.len(),
                ..SpeechMemory::default()
            };
            return Vec::new();
        };
        let seed = self.log.seed();
        let said = |heard: &mut Vec<Utterance>, line: Line| {
            if self.crew_hp(line.from) == Some(0) {
                return;
            }
            if routine.is_controlled(line.from) {
                return;
            }
            let Some(count) = definition.variants(line.occasion) else {
                return;
            };
            let index = heard.iter().filter(|u| u.from == line.from).count() as u64;
            let key = Context::new(ContextKind::Bubble, vessel.0).map(|context| DrawKey {
                seed,
                entity: line.from,
                context,
                local_tick: tick,
                draw_type: DrawType::Utterance,
            });
            let Ok(drawn) = key.and_then(|key| bounded(&key, index, u64::from(count))) else {
                return;
            };
            heard.push(Utterance {
                from: line.from,
                to: line.to,
                room: line.room,
                occasion: line.occasion,
                variant: drawn as u32 + 1,
                count: line.count,
                order: line.order,
            });
        };
        if last < tick {
            let mut heard = Vec::new();
            for line in self.encounters(vessel, tick, definition, memory) {
                said(&mut heard, line);
            }
            if let Some(line) = self.relief(vessel, tick, facts, definition, keeper, memory) {
                said(&mut heard, line);
            }
            memory.tick = Some(tick);
            memory.heard = heard;
        }
        // The orders: their acceptance and their end (section 3.2, 3), each fact once.
        let seen = memory.seen.min(facts.len());
        for (at, fact) in facts.iter().enumerate().skip(seen) {
            let ordered_by = |member: EntityId| {
                facts[..at].iter().rev().find_map(|f| match f.payload() {
                    FactPayload::CrewOrderAccepted {
                        member: m,
                        ordered_by,
                        room,
                        ..
                    } if *m == member => Some((*ordered_by, room.clone())),
                    _ => None,
                })
            };
            let Some((occasion, member, by, kind, order_room)) =
                speech::order_occasion(fact, vessel, ordered_by)
            else {
                continue;
            };
            // The acknowledgement is said where the order is heard, before the member leaves
            // (TS1: the order changes its room at the tick it is accepted).
            let said_in = (occasion == Occasion::OrderAck)
                .then(|| {
                    facts[at..].iter().find_map(|f| match f.payload() {
                        FactPayload::CharacterRoomChanged {
                            character, from, ..
                        } if *character == member && f.tick() == fact.tick() => Some(from.clone()),
                        _ => None,
                    })
                })
                .flatten();
            // The report is said in the room of the order, which the routine leaves at once.
            let said_in = match occasion {
                Occasion::OrderReport => order_room.clone().or(said_in),
                _ => said_in,
            };
            let room = match (said_in, self.room_at(member, tick)) {
                (Some(room), _) | (None, RoomOf::InRoom { room, .. }) => room,
                (None, RoomOf::NotAboard) => continue,
            };
            let order = (occasion != Occasion::OrderReleased).then_some((kind, order_room));
            let line = Line::new(member, by, room, occasion);
            said(&mut memory.heard, Line { order, ..line });
        }
        memory.seen = facts.len();
        memory.heard.clone()
    }

    /// The room of each member of the crew of `vessel` standing in one at `tick`.
    fn rooms_aboard(
        &self,
        vessel: EntityId,
        tick: u64,
    ) -> alloc::collections::BTreeMap<EntityId, String> {
        self.log
            .state()
            .presence
            .routine
            .crew(vessel)
            .into_iter()
            .filter(|c| self.crew_hp(*c) != Some(0))
            .filter_map(|c| match self.room_at(c, tick) {
                RoomOf::InRoom { room, .. } => Some((c, room)),
                _ => None,
            })
            .collect()
    }

    /// The greetings of two persons in one room who were not together at the last tick
    /// (section 3.2, 1); a sleeper first forgets whom it greeted.
    fn encounters(
        &self,
        vessel: EntityId,
        tick: u64,
        definition: &speech::Definition,
        memory: &mut SpeechMemory,
    ) -> Vec<Line> {
        let routine = &self.log.state().presence.routine;
        let rooms = self.rooms_aboard(vessel, tick);
        let activities: alloc::collections::BTreeMap<EntityId, Option<String>> = rooms
            .keys()
            .map(|c| (*c, self.day_activity(*c, tick)))
            .collect();
        let activity = |c: &EntityId| activities.get(c).and_then(|a| a.as_deref());
        memory
            .greeted
            .retain(|(speaker, _)| !definition.is_mute(activity(speaker)));
        let mut lines = Vec::new();
        for (speaker, room) in &rooms {
            for (listener, other) in &rooms {
                let together_before = memory.rooms.get(speaker) == Some(room)
                    && memory.rooms.get(listener) == Some(room);
                if speaker == listener || other != room || together_before {
                    continue;
                }
                if definition.is_mute(activity(speaker)) || definition.is_mute(activity(listener)) {
                    continue;
                }
                if definition.skips_greeting(activity(speaker))
                    || definition.skips_greeting(activity(listener))
                    || memory.greeted.contains(&(*speaker, *listener))
                {
                    continue;
                }
                let occasion = if routine.commands(*listener) {
                    Occasion::GreetCommander
                } else {
                    Occasion::GreetPeer
                };
                if !routine.is_controlled(*speaker) {
                    memory.greeted.insert((*speaker, *listener));
                }
                lines.push(Line::new(*speaker, *listener, room.clone(), occasion));
            }
        }
        memory.rooms = rooms;
        lines
    }

    /// The report of the outgoing watchkeeper when the incoming one reaches the watch room
    /// (section 3.2, 2): the reportable facts of the vessel since its watch began.
    fn relief(
        &self,
        vessel: EntityId,
        tick: u64,
        facts: &[Fact],
        definition: &speech::Definition,
        keeper: Option<EntityId>,
        memory: &mut SpeechMemory,
    ) -> Option<Line> {
        let state = self.log.state();
        let (outgoing, since) = match (memory.watch, keeper) {
            (Some((outgoing, _)), Some(incoming)) if outgoing == incoming => return None,
            (Some(watch), Some(incoming)) => {
                memory.watch = Some((incoming, tick));
                watch
            }
            (_, keeper) => {
                memory.watch = keeper.map(|k| (k, tick));
                return None;
            }
        };
        let incoming = keeper?;
        let room = Presence::plan_of(&state.catalog, state.cargo.class_of(vessel))
            .and_then(|plan| state.presence.routine.watch_room(plan, incoming))
            .filter(|room| memory.rooms.get(&incoming) == Some(room))?;
        let reported = facts
            .iter()
            .filter(|f| (since..=tick).contains(&f.tick()))
            .filter(|f| definition.is_reportable(f.fact_type()))
            .filter(|f| speech::vessel_of(f) == Some(vessel))
            .count() as u64;
        let mut line = Line::new(outgoing, incoming, room, Occasion::HandoverQuiet);
        if reported > 0 {
            line.occasion = Occasion::HandoverEvents;
            line.count = Some(reported);
        }
        Some(line)
    }

    /// The tick of the world now: the last one it was advanced to, or of its last fact.
    fn now(&self) -> u64 {
        self.reached.max(self.log.last_tick().unwrap_or(0))
    }

    /// Query: the image of the onboard radar for `character` at `time_ms`
    /// (specs/noyau/radar-de-bord.md, section 3.2). It writes nothing.
    pub fn radar(&self, character: EntityId, time_ms: i64) -> RadarImage {
        let state = self.log.state();
        let class = |vessel| {
            state
                .cargo
                .class_of(vessel)
                .and_then(|class| state.catalog.vessel_class(class))
        };
        let Some(vessel) = self.viewing_vessel(character) else {
            return RadarImage::Unavailable;
        };
        let blind = state
            .interceptions
            .damage(vessel, self.now())
            .is_some_and(|(damage, _)| damage.radar);
        if blind || !state.flight.is_underway(vessel) {
            return RadarImage::Off;
        }
        let around = state.around_flight();
        let Ok(from) = state.flight.position(vessel, time_ms, &around) else {
            return RadarImage::Unavailable;
        };
        let passive = state.interceptions.is_passive(vessel);
        let heard = |other: &EntityId| !passive || self.names_itself(*other);
        let others = state.flight.underway().filter(heard).filter_map(|other| {
            Some(Seen {
                vessel: other,
                at: state.flight.position(other, time_ms, &around).ok()?,
                vessel_class: &class(other)?.designation,
                band: state
                    .interceptions
                    .band_of(other)
                    .and_then(|band| state.population.organization_name(band))
                    .unwrap_or_default(),
                mute: state.interceptions.is_silent(other),
            })
        });
        RadarImage::On {
            blips: state.radar.image(vessel, from, others),
        }
    }

    /// Query: what the parts of the vessel `character` is aboard change to a fight.
    pub fn fittings_aboard(&self, character: EntityId) -> Option<crate::interception::Fittings> {
        let RoomOf::InRoom { vessel, .. } = self.room_of(character) else {
            return None;
        };
        Some(self.fittings_of(vessel))
    }

    /// Query: the encounter and the damage of the vessel `character` is aboard, if there is any
    /// (specs/noyau/interception.md, section 4).
    pub fn interception_of(&self, character: EntityId, tick: u64) -> Option<InterceptionView> {
        let RoomOf::InRoom { vessel, .. } = self.room_of(character) else {
            return None;
        };
        let state = self.log.state();
        let encounter = state.interceptions.known_encounter(vessel, tick);
        let damage = state.interceptions.damage(vessel, tick);
        let passive = state.interceptions.is_passive(vessel);
        let signature = if state.flight.is_underway(vessel) {
            let thrusting = self.is_thrusting(vessel, tick);
            state.interceptions.signature(vessel, thrusting, tick)
        } else {
            100
        };
        let summons = state.interceptions.summons(vessel, tick);
        let authority = summons.and_then(|summons| {
            let name = state.population.organization_name(summons.state)?;
            Some(name.to_string())
        });
        let aftermath = state.interceptions.aftermath(vessel, tick);
        let mute = state.interceptions.is_silent(vessel);
        let kept_out = matches!(
            state.flight.state(vessel, &state.around_flight()),
            Ok(VesselState::Holding { station }) if state.interceptions.turns_away(vessel, station)
        );
        let hides = mute || passive || signature < 100;
        let inspection = state.customs.finding(vessel, tick).and_then(|finding| {
            let name = state.population.organization_name(finding.state)?;
            Some(InspectionView {
                tick: finding.tick,
                state: name.to_string(),
                seized: finding.seized,
                fine: finding.fines.get(&character).copied(),
                closed_until: (state.customs.closed_until(finding.state, character))
                    .filter(|until| tick < *until),
            })
        });
        let told =
            encounter.is_some() || damage.is_some() || aftermath.is_some() || inspection.is_some();
        if !told && !hides && !kept_out && summons.is_none() {
            return None;
        }
        let attacker = encounter.and_then(|open| {
            let class = state
                .catalog
                .vessel_class(state.cargo.class_of(open.attacker)?)?;
            let registration = state.radar.registration_of(open.attacker)?;
            Some((class.designation.clone(), registration.to_owned()))
        });
        Some(InterceptionView {
            mute,
            passive,
            signature,
            summons: authority.clone().zip(
                summons
                    .filter(|summons| summons.fined.is_none())
                    .map(|summons| summons.until),
            ),
            fined: authority
                .zip(summons.and_then(|summons| summons.fined))
                .map(|(state, (due, paid))| (state, due, paid)),
            kept_out,
            encounter,
            contact: encounter.map(|open| state.interceptions.contact(&open)),
            attacker,
            navy: encounter.and_then(|open| {
                let name = state.population.organization_name(open.navy?)?;
                let fires = state.interceptions.contact(&open) + state.interceptions.warning();
                Some((name.to_string(), fires))
            }),
            damage,
            fittings: self.fittings_of(vessel),
            inspection,
            aftermath: aftermath.map(|known| {
                let name = |id: EntityId| state.entities.name_of(id).map(ToString::to_string);
                AftermathView {
                    ended: known.ended,
                    outcome: known.outcome,
                    bounty: known.bounty.and_then(|bounty| {
                        let state = state.population.organization_name(bounty.state)?;
                        Some((state.to_string(), bounty.due, bounty.paid))
                    }),
                    wounded: known.wounded.iter().copied().filter_map(name).collect(),
                    self_wounded: known.wounded.contains(&character),
                    navy: known
                        .navy
                        .and_then(|navy| state.population.organization_name(navy))
                        .map(ToString::to_string),
                    customs: known.customs,
                    bail: known.bails.get(&character).copied(),
                    lost: known
                        .lost
                        .iter()
                        .map(|(good, lost)| (*good, *lost))
                        .collect(),
                }
            }),
        })
    }

    /// The vessel of a character standing in a room of the viewing genre of the radar
    /// convention (`specs/noyau/radar-de-bord.md`, section 3.2); `None` elsewhere.
    fn viewing_vessel(&self, character: EntityId) -> Option<EntityId> {
        let state = self.log.state();
        let RoomOf::InRoom { vessel, room } = self.room_of(character) else {
            return None;
        };
        let class = state
            .cargo
            .class_of(vessel)
            .and_then(|class| state.catalog.vessel_class(class))?;
        class
            .plan
            .pieces
            .iter()
            .any(|p| p.piece == room && Some(p.kind.as_str()) == state.radar.viewing_genre())
            .then_some(vessel)
    }

    /// Query: the pilot's image of `character` at `time_ms` (specs/noyau/vue-pilote.md, section
    /// 3.3). It writes no fact.
    pub fn pilot_view(&self, character: EntityId, time_ms: i64) -> PilotView {
        let Some(vessel) = self.viewing_vessel(character) else {
            return PilotView::Unavailable;
        };
        self.pilot_image(vessel, time_ms)
    }

    /// The image of the systems of the vessel carrying `character`, independent of the room
    /// where the character stands. The client uses this projection for control-panel MFDs.
    pub fn systems_view(&self, character: EntityId, time_ms: i64) -> PilotView {
        let RoomOf::InRoom { vessel, .. } = self.room_of(character) else {
            return PilotView::Unavailable;
        };
        self.pilot_image(vessel, time_ms)
    }

    fn pilot_image(&self, vessel: EntityId, time_ms: i64) -> PilotView {
        let state = self.log.state();
        let around = state.around_flight();
        let place = match state.flight.state(vessel, &around) {
            Ok(
                VesselState::Moored { station }
                | VesselState::Approaching { station }
                | VesselState::Holding { station },
            ) => Some(station),
            Ok(VesselState::InFlight { origin, .. }) => Some(origin),
            _ => state.flight.drifts_from(vessel),
        };
        let frame = place
            .and_then(|place| {
                state
                    .space
                    .central_designation((place, self.kind_of(place)))
            })
            .map(String::from);
        let position = state
            .flight
            .position(vessel, time_ms, &around)
            .unwrap_or(OrbitalPoint { x_m: 0, y_m: 0 });
        let progress = state
            .flight
            .progress(vessel, time_ms, &around)
            .ok()
            .flatten()
            .or_else(|| {
                state
                    .flight
                    .approach(vessel, time_ms, &around)
                    .ok()
                    .flatten()
            });
        // The destination is a vessel when joining one.
        let name = |place| {
            self.entities()
                .place_name(place)
                .or_else(|| self.entities().name_of(place))
                .map(String::from)
                .unwrap_or_default()
        };
        let body = |place: EntityId| {
            state
                .space
                .body_designation((place, self.kind_of(place)))
                .map(String::from)
        };
        PilotView::On(Box::new(PilotImage {
            frame,
            position,
            velocity_mm_s: progress
                .as_ref()
                .map(|p| p.velocity_mm_s)
                .or_else(|| state.flight.drift_velocity(vessel, time_ms, &around))
                .unwrap_or((0, 0)),
            flight: progress.as_ref().map(|p| PilotFlight {
                from: name(p.origin),
                to: name(p.destination),
                departure_ms: p.departure_ms,
                switch_at_ms: p.switch_at_ms,
                arrival_ms: p.arrival_ms,
                runs_dry: p.runs_dry,
                arrival: p.arrival_point,
                from_body: body(p.origin),
                to_body: body(p.destination),
                end_ms: p.end_ms,
                departure: p.departure_point,
                legs: p.legs.clone(),
                departure_fuel: p.departure_fuel,
                end_fuel: p.end_fuel,
                clearance: p.clearance,
                braking: p.braking,
                emerged: p.emerged,
                assisted: p.assisted,
                manual: p.manual,
                ground_profile_id: state.space.ground_profile_id().to_owned(),
                ground_clearance_percent: state.space.ground_clearance_percent(),
                braking_distance_m: state.space.ground_kinematics().braking_distance_nm
                    / 1_000_000_000,
                final_distance_m: state.space.ground_kinematics().final_distance_nm / 1_000_000_000,
                held_thrust_tenths: state.space.ground_kinematics().held_thrust_tenths,
                ground_profile_snapshot: crate::pilot::GroundProfileSnapshot {
                    id: state.space.ground_profile_id().to_owned(),
                    ground_clearance_percent: state.space.ground_clearance_percent(),
                    rise_duration_ms: state.space.ground_kinematics().rise_duration_ms,
                    departure_climb_ratio: state.space.ground_kinematics().departure_climb_ratio,
                    arrival_descent_ratio: state.space.ground_kinematics().arrival_descent_ratio,
                    held_thrust_tenths: state.space.ground_kinematics().held_thrust_tenths,
                    fold_share: state.space.ground_kinematics().fold_share,
                    longest_fold_ms: state.space.ground_kinematics().longest_fold_ms,
                    braking_distance_nm: state.space.ground_kinematics().braking_distance_nm,
                    final_distance_nm: state.space.ground_kinematics().final_distance_nm,
                    final_entry_speed_um_s: state.space.ground_kinematics().final_entry_speed_um_s,
                    final_step_count: state.space.ground_kinematics().final_step_count,
                },
            }),
            ground_ms: state.flight.announced_ground(vessel, time_ms),
            vessel: self.pilot_vessel(vessel, time_ms),
            establishments: place
                .into_iter()
                .chain(
                    progress
                        .as_ref()
                        .map(|p| p.destination)
                        .filter(|to| Some(*to) != place),
                )
                .filter_map(|place| self.establishment(place))
                .collect(),
        }))
    }

    /// What shows of a station from outside: `None` for a place without inhabitants.
    fn establishment(&self, station: EntityId) -> Option<PilotEstablishment> {
        let inhabitants: i64 = self
            .population()
            .cohorts()
            .filter(|(_, cohort)| cohort.station == station)
            .map(|(_, cohort)| cohort.headcount)
            .sum();
        if inhabitants == 0 {
            return None;
        }
        Some(PilotEstablishment {
            name: self.entities().place_name(station)?.to_string(),
            inhabitants,
            docks: self.entities().docks_of(station).unwrap_or(0),
            stocks: self
                .market()
                .lines_of(i64::try_from(station.0).ok()?)
                .filter(|(_, line)| line.stock > 0)
                .filter_map(|(good, line)| {
                    Some((String::from(self.good_designation(good)?), line.stock))
                })
                .collect(),
        })
    }

    /// What PROP and DATA show of a vessel (specs/noyau/mfd-pilote.md, section 3.1).
    fn pilot_vessel(&self, vessel: EntityId, time_ms: i64) -> Option<PilotVessel> {
        let state = self.log.state();
        let around = state.around_flight();
        let engines = state.flight.propulsion(vessel, time_ms, &around).ok()?;
        let cargo = &state.cargo;
        let class = cargo
            .class_of(vessel)
            .and_then(|class| state.catalog.vessel_class(class))?;
        let containers = cargo
            .containers_of(vessel)
            .into_iter()
            .map(|container| {
                let content = cargo.container(container).and_then(|c| c.content());
                PilotContainer {
                    id: container.0,
                    quantity: content.map_or(0, |c| c.quantity),
                    capacity: cargo.capacity_of(container).unwrap_or(0),
                    good: content.map(|c| c.good),
                    recipient: content
                        .and_then(|c| self.entities().place_name(c.owner).map(String::from)),
                }
            })
            .collect();
        let modules = cargo
            .module_counts(vessel)
            .into_iter()
            .filter_map(|(model, count)| {
                Some((state.catalog.module(model)?.designation.clone(), count))
            })
            .collect();
        let propulsion = cargo
            .component_counts(vessel)
            .into_keys()
            .filter_map(|engine| {
                let definition = state.catalog.propulsion_engine(engine)?;
                Some(PropulsionEngineView {
                    engine: engine.to_string(),
                    designation: definition.designation.clone(),
                    levels: definition
                        .levels
                        .iter()
                        .map(|(key, level)| PropulsionLevelView {
                            key: key.clone(),
                            order: level.order,
                            setpoint: level.setpoint,
                        })
                        .collect(),
                })
            })
            .collect();
        let at = state.flight.state(vessel, &around);
        let holding = matches!(at, Ok(VesselState::Holding { .. }));
        let berth = match at {
            Ok(VesselState::Moored { station } | VesselState::Holding { station }) => {
                self.entities().place_name(station).map(String::from)
            }
            _ => None,
        };
        Some(PilotVessel {
            name: self.entities().name_of(vessel)?.to_string(),
            class: class.designation.clone(),
            fuel: engines.fuel,
            tank_capacity: engines.tank_capacity,
            fuel_flow: engines.fuel_flow,
            containers,
            modules,
            berth,
            holding,
            max_acceleration: state.flight.acceleration_cap(vessel, cargo).ok(),
            jump_reserve: state.flight.jump_reserve(vessel, time_ms),
            jump_reserve_capacity: Flight::jump_reserve_capacity(),
            jump_hold: self.jump_hold(vessel, time_ms),
            destination: self.pilot_destination(vessel, time_ms),
            orbit: state.flight.orbit(vessel).and_then(|(place, ring)| {
                let (body_radius_m, _) = state.space.orbited(place)?;
                Some(PilotOrbit {
                    body: self.entities().place_name(place)?.to_string(),
                    altitude_m: ring.radius_m - body_radius_m,
                    start_ms: ring.start_ms,
                    x_m: ring.x_m,
                    y_m: ring.y_m,
                    mean_motion_ndeg_per_day: ring.mean_motion_ndeg_per_day,
                })
            }),
            circle: state.flight.circle(vessel).map(|circle| PilotCircle {
                registration: state
                    .radar
                    .registration_of(circle.target)
                    .map(String::from)
                    .unwrap_or_default(),
                name: self
                    .entities()
                    .name_of(circle.target)
                    .map(String::from)
                    .unwrap_or_default(),
                start_ms: circle.ring.start_ms,
                centre: circle.centre,
                centre_velocity_mm_s: circle.velocity_mm_s,
                radius_m: circle.ring.radius_m,
                mean_motion_ndeg_per_day: circle.ring.mean_motion_ndeg_per_day,
                lap_ms: circle.lap_ms,
                acceleration_mm_s2: circle.acceleration_mm_s2,
                dry_ms: circle.dry_ms,
            }),
            jump: state
                .flight
                .jump_window(vessel)
                .map(|(started_ms, emerges_ms, to)| PilotJump {
                    started_ms,
                    emerges_ms,
                    to: self
                        .entities()
                        .place_name(to)
                        .map(String::from)
                        .unwrap_or_default(),
                }),
            propulsion,
            links: self.links_of(vessel, time_ms),
            refuel: self.refuel_of(vessel, time_ms),
        })
    }

    /// Robot serving the logbook whose original is in `vessel`, deduced from
    /// the creation facts.
    pub fn serving_robot(&self, vessel: EntityId) -> Option<EntityId> {
        self.entities().serving_robot(vessel)
    }

    /// Rights holder to whom `robot` is loyal, deduced (MCD-21).
    pub fn loyal_to(&self, robot: EntityId) -> Option<EntityId> {
        self.entities().loyal_to(robot)
    }

    /// Berth of a vessel that has not left it yet, from the creation facts.
    pub fn moored_at(&self, vessel: EntityId) -> Option<EntityId> {
        self.entities().moored_at(vessel)
    }

    /// Inhabitants of a place counted in its cohorts, adults and children
    /// (specs/noyau/cohortes.md).
    pub fn residents_of(&self, place: EntityId) -> i64 {
        self.log
            .state()
            .population
            .cohorts()
            .filter(|(_, cohort)| cohort.station == place)
            .map(|(_, cohort)| cohort.headcount + cohort.children)
            .sum()
    }

    /// Dock a moored vessel occupies, when its berth numbers its docks
    /// (specs/noyau/attente-et-docks.md).
    pub fn dock_of(&self, vessel: EntityId) -> Option<u32> {
        self.entities().dock_of(vessel)
    }

    /// What the shipyards sell, as their counters show it.
    pub fn vessel_offer_views(&self) -> Vec<crate::query::VesselOfferView> {
        let catalog = &self.log.state().catalog;
        self.vessel_offers()
            .filter_map(|(id, offer)| {
                let class =
                    catalog.vessel_class(&catalog.preset(&offer.vessel_preset)?.vessel_class)?;
                Some(crate::query::VesselOfferView {
                    offer: id,
                    shop: offer.shop.clone(),
                    vessel_class: class.designation.clone(),
                    hull: class.plan.hull,
                    price_credits: offer.price_credits,
                })
            })
            .collect()
    }

    /// What the shipyards can fit aboard the vessel `character` owns and serves aboard, moored at
    /// `station`.
    pub fn equipment_offer_views(
        &self,
        character: EntityId,
        station: EntityId,
    ) -> Vec<crate::query::EquipmentOfferView> {
        let Ok(vessel) = self.own_vessel_at(character, station) else {
            return Vec::new();
        };
        let state = self.log.state();
        self.equipment_offers()
            .filter_map(|(id, offer)| {
                let (parts, former, price_credits) = self.equipment_deal(vessel, offer).ok()?;
                let system = state.catalog.onboard_system(&offer.onboard_system)?;
                let mut fitted = vec![offer.onboard_system.as_str(); parts];
                if offer.by_unit {
                    fitted.extend(&former);
                }
                Some(crate::query::EquipmentOfferView {
                    offer: id,
                    shop: offer.shop.clone(),
                    designation: system.designation.clone(),
                    parts: parts as u64,
                    price_credits,
                    fitting_ticks: offer.fitting_ticks,
                    changes: state.cargo.changes(&former, &fitted),
                })
            })
            .collect()
    }

    /// The tick at which the shipyard hands back the vessel `character` serves aboard, while it
    /// works on it.
    pub fn fitting_until(&self, character: EntityId, tick: u64) -> Option<u64> {
        let state = self.log.state();
        let vessel = state.presence.routine.vessel_of(character)?;
        state.shipyard.fitting_until(vessel, tick)
    }

    /// What the parts of a vessel change to an encounter.
    fn fittings_of(&self, vessel: EntityId) -> crate::interception::Fittings {
        let state = self.log.state();
        let Some(names) = state.interceptions.fitting_properties() else {
            return crate::interception::Fittings::default();
        };
        let read = |property: &str| {
            let value = state.cargo.vessel_property(vessel, property);
            value.map_or(0, |value| u32::try_from(value).unwrap_or(0))
        };
        crate::interception::Fittings {
            armor: read(&names.armor),
            cannon: read(&names.cannon),
            cannon_rate: read(&names.cannon_rate),
            detection: read(&names.detection),
            evasion: read(&names.evasion),
            torpedoes: read(&names.torpedoes),
        }
    }

    /// The vessels `character` owns among those moored at `station`, ordered by dock number.
    pub fn vessels_owned_at(
        &self,
        character: EntityId,
        station: EntityId,
    ) -> Vec<crate::query::DockedVesselView> {
        let mut vessels = self.docked_vessels_at(station);
        vessels.retain(|docked| self.vessel_owner(docked.vessel) == Some(character));
        vessels
    }

    /// Vessels actually occupying numbered docks of `station`, ordered by dock number.
    pub fn docked_vessels_at(&self, station: EntityId) -> Vec<crate::query::DockedVesselView> {
        let state = self.log.state();
        let mut vessels: Vec<_> = self
            .entities()
            .known()
            .iter()
            .filter(|(_, kind)| **kind == EntityKind::Vessel)
            .filter_map(|(vessel, _)| {
                if self.entities().moored_at(*vessel) != Some(station) {
                    return None;
                }
                let dock = self.entities().dock_of(*vessel)?;
                let name = self.entities().name_of(*vessel)?.to_owned();
                let class = state
                    .cargo
                    .class_of(*vessel)
                    .and_then(|id| state.catalog.vessel_class(id))?;
                Some(crate::query::DockedVesselView {
                    vessel: *vessel,
                    dock,
                    name,
                    registration: state
                        .radar
                        .registration_of(*vessel)
                        .unwrap_or_default()
                        .into(),
                    vessel_class: class.designation.clone(),
                    hull: class.plan.hull,
                })
            })
            .collect();
        vessels.sort_by_key(|vessel| (vessel.dock, vessel.vessel));
        vessels
    }

    /// The effective plan of `place`, read once when it is recorded.
    pub fn place_plan(&self, place: EntityId) -> Option<&serde_json::Value> {
        self.log
            .state()
            .place_plans
            .get(&place)
            .map(|plan| plan.as_ref())
    }

    /// The first effective layout of a place, including the version that made it. Later
    /// generator changes are irrelevant to this recorded content.
    pub fn place_layout(&self, place: EntityId) -> Option<(&str, &str)> {
        self.log
            .state()
            .place_layouts
            .get(&place)
            .map(|(version, json)| (version.as_str(), json.as_str()))
    }

    /// Materializes a place once, after the world has validated the generated layout. A fact
    /// records its full content, so replay and reconnection see the same geometry.
    pub fn materialize_place_layout(
        &mut self,
        tick: u64,
        place: EntityId,
        generator_version: String,
        layout_json: String,
    ) -> Result<&Fact, SubmitError> {
        if self.kind_of(place) != Some(EntityKind::Place) {
            return Err(SubmitError::PlaceUnknown);
        }
        if self.place_layout(place).is_some() {
            return Err(SubmitError::PlaceAlreadyMaterialized);
        }
        self.reach(tick).map_err(SubmitError::Log)?;
        self.log
            .append(
                tick,
                None,
                FactPayload::PlaceLayoutMaterialized {
                    place,
                    generator_version,
                    layout_json,
                },
            )
            .map_err(SubmitError::Log)
    }

    /// Records a fact of the world at `tick`, as the world engine does (no
    /// actor, no intention), then lets the robot of the vessel react to it.
    /// Refused for a type whose `x-emitters` does not list the world engine.
    /// Test support only: not part of the production API.
    #[cfg(feature = "test-support")]
    pub fn record_world_fact(
        &mut self,
        tick: u64,
        payload: FactPayload,
    ) -> Result<&Fact, SubmitError> {
        self.reach(tick).map_err(SubmitError::Log)?;
        // Every world fact goes through the protocol of the robot, creation
        // facts included: `react` decides, by its exhaustive match.
        let id = if payload.is_space_declaration() {
            self.record_space(tick, payload)?
        } else if payload.is_population() {
            self.record_population(tick, payload)?
        } else if payload.is_definition() {
            self.record_definition(tick, payload)
                .map_err(SubmitError::Definition)?
                .id()
                .to_string()
        } else if payload.is_creation() {
            self.record_creation(tick, payload)
                .map_err(SubmitError::Creation)?
                .id()
                .to_string()
        } else {
            if !payload.is_emitted_by_world_engine() {
                return Err(SubmitError::EmitterNotAllowed);
            }
            if let FactPayload::Declared(declared) = &payload {
                self.log
                    .state()
                    .relations
                    .check(declared)
                    .map_err(SubmitError::Relation)?;
            }
            self.log
                .append(tick, None, payload)
                .map_err(SubmitError::Log)?
                .id()
                .to_string()
        };
        // The fact just recorded is the last one: the robot reacts to it.
        let position = self.log.len() - 1;
        debug_assert_eq!(self.log.last().id(), id);
        self.react()?;
        let departed = match self.log.last().payload() {
            FactPayload::VesselDepartureOccurred { vessel, .. } => Some(*vessel),
            _ => None,
        };
        if let Some(vessel) = departed {
            self.store_departed_containers(tick, vessel)
                .map_err(SubmitError::Log)?;
        }
        Ok(self.log.fact(position))
    }

    /// Records a batch of fact types and rule versions during play. Test support only: in
    /// production, rules enter the world at genesis.
    #[cfg(feature = "test-support")]
    pub fn record_rules(
        &mut self,
        tick: u64,
        types: Vec<FactTypeDefinition>,
        rules: Vec<RuleDefinition>,
    ) -> Result<Vec<AdmissionNotice>, SubmitError> {
        // The deadlines reached run under the rules recorded before this batch.
        self.reach(tick).map_err(SubmitError::Log)?;
        self.admit_and_record(tick, types, rules)
    }

    /// Records the fact types and rule versions of one batch at `tick`, emitted by the world
    /// engine, once the whole batch is admitted together with the definitions already recorded:
    /// types first, then rules, all or none (specs/noyau/application-des-regles.md, 3.2).
    fn admit_and_record(
        &mut self,
        tick: u64,
        types: Vec<FactTypeDefinition>,
        rules: Vec<RuleDefinition>,
    ) -> Result<Vec<AdmissionNotice>, SubmitError> {
        let position = self.log.len();
        let book = self.log.rules_before(position);
        let notices = admit(book, &types, &rules).map_err(SubmitError::Admission)?;
        if let Some((series, rule)) = self.log.destroyed_past(&rules, tick) {
            return Err(SubmitError::Admission(AdmissionError {
                cause: AdmissionCause::SeriesPastDestroyed,
                names: Vec::from([series, rule]),
            }));
        }
        let types = types
            .into_iter()
            .map(|definition| FactPayload::FactTypeDefined(Box::new(definition)));
        let rules = rules
            .into_iter()
            .map(|rule| FactPayload::RuleDefined(Box::new(rule)));
        self.log
            .append_all(tick, None, None, None, types.chain(rules).collect())
            .map_err(SubmitError::Log)?;
        Ok(notices)
    }

    /// Advances the world to `tick`: processes each market and flight deadline reached, in
    /// order, at its own tick (specs/noyau/marche-de-station.md, section 3.2;
    /// specs/noyau/vol-et-carburant.md, section 3.5), and returns what failed on the
    /// deadlines since the last report. A tick before the last fact is refused.
    pub fn advance_to(&mut self, tick: u64) -> Result<Reactions, SubmitError> {
        if let Some(last) = self.log.last_tick()
            && tick < last
        {
            let error = FactLogError::TickWentBackwards { last, given: tick };
            return Err(SubmitError::Log(error));
        }
        // Advancing the world says that its clock has reached that tick.
        self.instant_ms = None;
        self.reach(tick).map_err(SubmitError::Log)?;
        self.reached = self.reached.max(tick);
        Ok(core::mem::take(&mut self.unreported))
    }

    /// Flight transitions due between region ticks, without running economic deadlines.
    /// Their exact world time is retained in the fact; a replay sees the same transition once.
    pub fn advance_interactive_to(&mut self, world_ms: i64) -> Result<bool, SubmitError> {
        self.instant_ms = Some(world_ms);
        let mut changed = false;
        let registry = self.catalog().ledger_registry();
        loop {
            let due = {
                let state = self.log.state();
                state
                    .flight
                    .next_precise_due(world_ms, &state.around_flight())
            };
            let Some(mut due) = due else { break };
            due.tick = due.tick.max(self.log.first_open_tick());
            let arrival = due.fact.clone();
            let at = due.tick;
            self.record_component_and_apply(&registry, due)
                .map_err(SubmitError::Log)?;
            self.complete_autonomous_arrival(&registry, at, &arrival)
                .map_err(SubmitError::Log)?;
            changed = true;
        }
        Ok(changed)
    }

    /// Earliest exact flight deadline, for the server's timer. Economic ticks stay separate.
    pub fn next_interactive_due_ms(&self) -> Option<i64> {
        let state = self.log.state();
        state.flight.next_precise_deadline_ms()
    }

    fn flight_due(&self, tick: u64) -> Option<ComponentFact> {
        let state = self.log.state();
        let end = i64::try_from(tick)
            .ok()
            .and_then(|at| at.checked_mul(flight::TICK_MS));
        // The tick of the minute in progress can be processed early, for a command received
        // after an event of that minute: what flights have not reached yet stays owed.
        let early = self.instant_ms.filter(|&now| {
            end.is_some_and(|end| (end.saturating_sub(flight::TICK_MS)..end).contains(&now))
        });
        let legacy = state
            .flight_due(tick)
            .filter(|due| early.is_none() || due.tick < tick);
        let precise = early
            .or(end)
            .and_then(|through| {
                state
                    .flight
                    .next_precise_due(through, &state.around_flight())
            })
            .map(|mut due| {
                due.tick = due.tick.max(self.log.first_open_tick());
                due
            });
        match (precise, legacy) {
            (Some(precise), Some(legacy)) if legacy.tick < precise.tick => Some(legacy),
            (Some(precise), _) => Some(precise),
            (_, legacy) => legacy,
        }
    }

    /// Runs the deadlines reached at `tick`: called before any write at that tick. Once the
    /// deadlines of a station at a tick are processed, its cohorts are evaluated. The facts
    /// the flights owe at a tick follow the deadlines of the stations at that tick, and
    /// what the supply services owe follows both. The call of a vessel that runs dry comes
    /// right after its exhaustion.
    fn reach(&mut self, tick: u64) -> Result<(), FactLogError> {
        if self.aboard_due(tick).is_none()
            && self.market().next_due(tick, self.population()).is_none()
            && self.log.state().industry_due(tick).is_none()
            && self.flight_due(tick).is_none()
            && self.log.state().supply_due(tick).is_none()
            && self.log.state().rescue_due(tick).is_none()
            && self.log.state().delivery_due(tick).is_none()
            && self.log.state().cargo_due(tick).is_none()
            && self.log.state().job_due(tick).is_none()
            && self.log.state().quest_due(tick).is_none()
            && self.log.state().interception_due(tick).is_none()
            && self.log.state().customs.next_due(tick).is_none()
            && !self.quests_missing()
        {
            return Ok(());
        }
        let registry = self.catalog().ledger_registry();
        let mut generated_contract_ids = BTreeSet::new();
        loop {
            // What is owed aboard is written once nothing is owed before it.
            if let Some((at, cause, arrived)) = self.aboard_due(tick)
                && self.first_other_due(tick).is_none_or(|other| at <= other)
            {
                let arrival = match &arrived {
                    FactPayload::Declared(declared) => Some(declared.clone()),
                    _ => None,
                };
                self.log.append_caused_by(at, None, Some(cause), arrived)?;
                if let Some(arrival) = arrival {
                    self.complete_autonomous_arrival(&registry, at, &arrival)?;
                }
                continue;
            }
            // A vessel that has just run dry calls before anything else happens.
            if let Some(call) = self.log.state().distress.next_due(tick) {
                self.record_component_and_apply(&registry, call)?;
                continue;
            }
            if let Some(staged) = self.log.state().cargo_due(tick)
                && self
                    .first_other_due(tick)
                    .is_none_or(|other| staged.tick <= other)
            {
                self.stage_container(&registry, staged)?;
                continue;
            }
            if let Some(at) = self.log.state().job_due(tick)
                && self.first_other_due(tick).is_none_or(|other| at <= other)
            {
                self.step_handling_order(&registry, tick)?;
                continue;
            }
            if let Some(due) = self.log.state().interception_due(tick)
                && self
                    .first_other_due(tick)
                    .is_none_or(|other| due.tick() <= other)
            {
                self.advance_interception(&registry, due)?;
                continue;
            }
            if let Some((at, vessel, authority)) = self.log.state().customs.next_due(tick)
                && self.first_other_due(tick).is_none_or(|other| at <= other)
            {
                self.draw_customs(&registry, at, vessel, authority)?;
                continue;
            }
            if let Some(due) = self.log.state().quest_due(tick)
                && self
                    .first_other_due(tick)
                    .is_none_or(|other| due.tick() <= other)
            {
                match due {
                    QuestDue::Close(closing) => {
                        self.record_component_and_apply(&registry, closing)?;
                    }
                    QuestDue::Draw {
                        tick: at,
                        template,
                        period,
                    } => self.draw_quest_period(&registry, at, template, period)?,
                }
                continue;
            }
            if let Some(expired) = self.log.state().delivery_due(tick)
                && self
                    .first_other_due(tick)
                    .is_none_or(|other| expired.tick <= other)
            {
                let acceptance = (expired.fact.fact.name
                    == crate::delivery::CONTRACT_ACCEPTANCE_DUE)
                    .then(|| expired.fact.fields.get("contract").copied())
                    .flatten()
                    .and_then(|id| u64::try_from(id).ok())
                    .map(EntityId);
                let at = expired.tick;
                self.record_component_and_apply(&registry, expired)?;
                if let Some(contract) = acceptance
                    && self.log.state().delivery.terms().is_none()
                {
                    self.refresh_autonomous_candidates(&registry, at, contract)?;
                }
                if let Some(contract) = acceptance
                    && self.log.state().delivery.terms().is_some()
                {
                    self.attribute_parts(&registry, at, contract)?;
                } else if let Some(contract) = acceptance
                    && let Some(fact) = self.log.state().delivery.autonomous_acceptance(contract)
                {
                    self.record_component_and_apply(
                        &registry,
                        ComponentFact {
                            tick: at,
                            cause: format!("contract:{}", contract.0),
                            fact,
                        },
                    )?;
                    self.start_autonomous_delivery(&registry, at, contract)?;
                } else if let Some(contract) = acceptance {
                    let next_attempt_at = self
                        .log
                        .state()
                        .delivery
                        .next_attribution_attempt(contract, at);
                    let mut fields = [("contract".into(), contract.0 as i64), ("reason".into(), 1)]
                        .into_iter()
                        .collect::<BTreeMap<_, _>>();
                    fields.insert("next_attempt_at".into(), next_attempt_at as i64);
                    self.record_component_and_apply(
                        &registry,
                        ComponentFact {
                            tick: at,
                            cause: format!("contract:{}:attribution", contract.0),
                            fact: DeclaredFact {
                                fact: crate::rule::TypeRef {
                                    name: crate::delivery::CONTRACT_ATTRIBUTION_DEFERRED.into(),
                                    version: 1,
                                },
                                fields,
                            },
                        },
                    )?;
                }
                continue;
            }
            if let Some(industry_due) = self.log.state().industry_due(tick)
                && self
                    .first_other_due(tick)
                    .is_none_or(|other| industry_due.tick <= other)
            {
                self.record_component_and_apply(
                    &registry,
                    ComponentFact {
                        tick: industry_due.tick,
                        cause: industry_due.cause,
                        fact: industry_due.fact,
                    },
                )?;
                continue;
            }
            let station_due = self.market().next_due(tick, self.population());
            let flight_due = self.flight_due(tick);
            let others = station_due
                .as_ref()
                .map(|due| due.tick)
                .into_iter()
                .chain(flight_due.as_ref().map(|due| due.tick))
                .min();
            // A service acts at a tick once nothing else is owed at it; at one tick, the
            // rescue services before the supply services.
            let before_others = others.map_or(Some(tick), |other| other.checked_sub(1));
            let service_due = before_others.and_then(|last| {
                let state = self.log.state();
                [state.rescue_due(last), state.supply_due(last)]
                    .into_iter()
                    .flatten()
                    .min_by_key(|due| due.tick)
            });
            if let Some(service_due) = service_due {
                self.record_component_and_apply(&registry, service_due)?;
                continue;
            }
            if let Some(flight_due) = flight_due
                && station_due
                    .as_ref()
                    .is_none_or(|due| flight_due.tick < due.tick)
            {
                let (at, arrival) = (flight_due.tick, flight_due.fact.clone());
                self.record_component_and_apply(&registry, flight_due)?;
                self.complete_autonomous_arrival(&registry, at, &arrival)?;
                continue;
            }
            let Some(due) = station_due else {
                if self.refill_quests(&registry, tick)? {
                    continue;
                }
                break;
            };
            let at = due.tick;
            let station = due.fact.fields.get("station").copied();
            let position = self.log.len();
            let recorded = self.record_component(due)?;
            let market_fact = recorded.id().to_string();
            self.apply_rules(&registry, position, recorded)?;
            let more = self
                .market()
                .next_due(tick, self.population())
                .is_some_and(|next| {
                    next.tick == at && next.fact.fields.get("station").copied() == station
                });
            let Some(station) = station.filter(|_| !more) else {
                continue;
            };
            // The account is refilled first: the station publishes with what it then holds.
            if let Some(fact) = self
                .log
                .state()
                .credit
                .refill_due(EntityId(station.unsigned_abs()))
            {
                let refill = ComponentFact {
                    tick: at,
                    cause: market_fact.clone(),
                    fact,
                };
                self.record_component_and_apply(&registry, refill)?;
            }
            self.generate_autonomous_contracts(
                at,
                EntityId(station as u64),
                &market_fact,
                &registry,
                &mut generated_contract_ids,
            )?;
            // All are measured before anyone leaves.
            for evaluation in self.population().evaluations_due(station, at) {
                let cohort = evaluation.fact.fields.get("cohort").copied();
                self.record_component_and_apply(&registry, evaluation)?;
                if let Some((cause, left)) =
                    cohort.and_then(|id| self.population().departure_due(id))
                {
                    for departed in left {
                        self.log
                            .append_caused_by(at, None, Some(cause.clone()), departed)?;
                    }
                }
            }
            // Births and deaths follow the departures: they concern those who stay.
            for due in self.population().demography_due(station, at) {
                let cohort = due.fact.fields.get("cohort").copied();
                self.record_component_and_apply(&registry, due)?;
                if let Some((cause, applied)) =
                    cohort.and_then(|id| self.population().demography_applied(id))
                {
                    self.log.append_caused_by(at, None, Some(cause), applied)?;
                }
            }
        }
        Ok(())
    }

    /// The earliest tick at which a component other than the presence owes a fact.
    /// What the orders owe aboard at or before `tick`.
    fn aboard_due(&self, tick: u64) -> Option<(u64, String, FactPayload)> {
        let state = self.log.state();
        state
            .presence
            .next_due(tick, &state.catalog, |vessel| state.cargo.class_of(vessel))
    }

    /// A container whose preparation ends reaches the drop zone; when the last container of
    /// its carrier at that station arrives, the carrier is told they are available.
    /// The next step of a handling order of a crew member: the facts of its task, written
    /// by the member and caused by the order, and its end when the cargo refuses or has done
    /// (specs/noyau/mfd-cargo.md, R7 to R10).
    fn step_handling_order(
        &mut self,
        registry: &LedgerRegistry,
        tick: u64,
    ) -> Result<(), FactLogError> {
        let entities = self.entities();
        let Some(step) = self
            .log
            .state()
            .cargo
            .job_step(tick, |vessel| entities.moored_at(vessel))
        else {
            return Ok(());
        };
        let cause = alloc::format!("crew:{}:handle", step.member.0);
        for fact in step.facts {
            self.record_component_and_apply(
                registry,
                ComponentFact {
                    tick: step.at,
                    cause: cause.clone(),
                    fact,
                },
            )?;
        }
        if let Some((reason, code)) = step.end {
            self.log.append_caused_by(
                step.at,
                None,
                Some(cause),
                FactPayload::CrewOrderEnded {
                    vessel: step.vessel,
                    member: step.member,
                    kind: CrewOrderKind::Handle,
                    reason,
                    code: (!code.is_empty()).then_some(code),
                },
            )?;
        }
        Ok(())
    }

    fn stage_container(
        &mut self,
        registry: &LedgerRegistry,
        staged: ComponentFact,
    ) -> Result<(), FactLogError> {
        let at = staged.tick;
        let field = |name: &str| staged.fact.fields.get(name).copied();
        let container = field("container")
            .and_then(|v| u64::try_from(v).ok())
            .map(EntityId);
        let station = field("station")
            .and_then(|v| u64::try_from(v).ok())
            .map(EntityId);
        let ramp_closed = (staged.fact.fact.name == crate::cargo::RAMP_MOVED
            && field("to") == Some(crate::cargo::RAMP_CLOSED))
        .then(|| {
            field(crate::cargo::VESSEL_FIELD)
                .and_then(|v| u64::try_from(v).ok())
                .map(EntityId)
        })
        .flatten();
        self.record_component_and_apply(registry, staged)?;
        if let Some(vessel) = ramp_closed {
            return self.launch_pending_departure(registry, at, vessel);
        }
        let (Some(container), Some(station)) = (container, station) else {
            return Ok(());
        };
        let cargo = &self.log.state().cargo;
        let Some(carrier) = cargo.carrier_of_container(container) else {
            return Ok(());
        };
        let (count, preparing) = cargo.staging_of(carrier, station);
        if preparing > 0 {
            return Ok(());
        }
        self.record_component_and_apply(
            registry,
            ComponentFact {
                tick: at,
                cause: format!("container:{}:available", container.0),
                fact: DeclaredFact {
                    fact: crate::rule::TypeRef {
                        name: crate::cargo::CONTAINERS_AVAILABLE.into(),
                        version: 1,
                    },
                    fields: [
                        ("character".to_string(), carrier.0 as i64),
                        ("station".to_string(), station.0 as i64),
                        ("count".to_string(), count),
                    ]
                    .into_iter()
                    .collect(),
                },
            },
        )
    }

    /// Writes what an encounter owes: the draw of a watched vessel, or the cargo given up by a
    /// crew that did not answer.
    fn advance_interception(
        &mut self,
        registry: &LedgerRegistry,
        due: InterceptionDue,
    ) -> Result<(), FactLogError> {
        match due {
            InterceptionDue::Draw { tick, vessel } => {
                let state = self.log.state();
                let refuge = state.interceptions.alarmed_by(vessel).and_then(|pirates| {
                    let departure = self.refuge(pirates, tick)?;
                    Some((pirates, departure))
                });
                if let Some(fact) = state.interceptions.draw(
                    self.log.seed(),
                    crate::interception::Prey {
                        vessel,
                        owner: state.rescue.owner_of(vessel),
                        class: state.cargo.class_of(vessel),
                        fittings: self.fittings_of(vessel),
                        thrusting: self.is_thrusting(vessel, tick),
                    },
                    tick,
                    (
                        state.is_played_aboard(vessel, tick),
                        state
                            .interceptions
                            .watched_state(vessel)
                            .is_some_and(|navy| {
                                !state.wanted_aboard(vessel, navy, tick).is_empty()
                            }),
                    ),
                    refuge.is_some(),
                    state.patrol_chance(vessel, tick),
                ) {
                    let fled = fact.fact.fields.contains_key("fled");
                    self.record_component_and_apply(registry, fact)?;
                    if let Some((pirates, fact)) = refuge.filter(|_| fled) {
                        let cause = format!("vessel:{}:flight", pirates.0);
                        let departure = ComponentFact { tick, cause, fact };
                        self.record_component_and_apply(registry, departure)?;
                    }
                }
                Ok(())
            }
            InterceptionDue::Contact { tick, vessel } => {
                let state = self.log.state();
                let thrusting = self.is_thrusting(vessel, tick);
                let fact = state
                    .interceptions
                    .met(self.log.seed(), vessel, thrusting, tick);
                let cause = format!("vessel:{}:contact", vessel.0);
                self.record_component_and_apply(registry, ComponentFact { tick, cause, fact })
                    .map(|_| ())
            }
            InterceptionDue::Disobeyed { tick, vessel } => {
                let facts = self.fine_facts(vessel);
                self.append_with_rules(tick, None, None, facts)
            }
            InterceptionDue::Unanswered { tick, vessel } => {
                let open = self.log.state().interceptions.encounter(vessel);
                let customs = open.is_some_and(|open| open.customs);
                let navy = open.and_then(|open| open.navy);
                let bails = navy
                    .filter(|_| !customs)
                    .map(|navy| self.bail_facts(tick, vessel, navy));
                let fact = Interceptions::ended(vessel, Outcome::Surrendered, Damage::default());
                self.record_component_and_apply(
                    registry,
                    ComponentFact {
                        tick,
                        cause: format!("vessel:{}:interception", vessel.0),
                        fact,
                    },
                )?;
                if let Some(bails) = bails {
                    let bails = bails.into_iter().map(FactPayload::Declared).collect();
                    return self.append_with_rules(tick, None, None, bails);
                }
                match navy {
                    Some(navy) => self.inspect(tick, vessel, navy),
                    None => self.plunder(tick, vessel),
                }
            }
        }
    }

    /// Draws whether the customs come aboard a vessel that has just docked.
    fn draw_customs(
        &mut self,
        registry: &LedgerRegistry,
        tick: u64,
        vessel: EntityId,
        authority: EntityId,
    ) -> Result<(), FactLogError> {
        let state = self.log.state();
        let suspect = state.is_suspect(vessel, authority, tick);
        let Some(drawn) = state.customs.draw(self.log.seed(), vessel, suspect) else {
            return Ok(());
        };
        let inspected = drawn.fact.fields.get("inspected") == Some(&1);
        self.record_component_and_apply(registry, drawn)?;
        if inspected {
            self.inspect(tick, vessel, authority)?;
        }
        Ok(())
    }

    /// The customs of `authority` go through the holds of a vessel: they take the goods sent to
    /// the State without papers, fine whoever carries them, and leave the rest alone.
    fn inspect(
        &mut self,
        tick: u64,
        vessel: EntityId,
        authority: EntityId,
    ) -> Result<(), FactLogError> {
        let state = self.log.state();
        let parts = state.smuggled_aboard(vessel, authority);
        let least = state.customs.policy().map_or(0, |policy| policy.fine);
        let mut facts = Vec::new();
        let mut carriers: BTreeMap<EntityId, (u64, i64)> = BTreeMap::new();
        for (part, containers) in &parts {
            facts.push(Customs::seized(vessel, authority, *part));
            let Some(contract) = state.delivery.contract(*part) else {
                continue;
            };
            let Some(carrier) = contract.accepted_by else {
                continue;
            };
            let (seized, promised) = carriers.entry(carrier).or_default();
            *seized += containers.len() as u64;
            *promised = promised.saturating_add(contract.payment);
        }
        for (carrier, (seized, promised)) in &carriers {
            let due = least.max(*promised);
            let paid = self.credit_available(*carrier).unwrap_or(0).clamp(0, due);
            let bill = Some(police_bill(authority, *carrier, paid))
                .filter(|bill| state.credit.check_bill(bill).is_ok());
            let offence = Offence {
                carrier: *carrier,
                seized: *seized,
                due,
                paid: if bill.is_some() { paid } else { 0 },
                closed_until: state.customs.closure(authority, *carrier, tick),
            };
            facts.push(Customs::inspected(vessel, authority, Some(offence)));
            facts.extend(bill);
        }
        if carriers.is_empty() {
            facts.push(Customs::inspected(vessel, authority, None));
        }
        let facts = facts.into_iter().map(FactPayload::Declared).collect();
        self.append_with_rules(tick, None, None, facts)?;
        for container in parts.into_values().flatten() {
            self.empty_container(tick, container, "seized")?;
        }
        Ok(())
    }

    /// The departure of pirates who leave the station they wait at for the nearest other one they
    /// can fly to; `None` for those under way, bound by a contract or out of fuel.
    fn refuge(&self, pirates: EntityId, tick: u64) -> Option<DeclaredFact> {
        let state = self.log.state();
        let Ok(VesselState::Holding { station }) = self.vessel_state(pirates) else {
            return None;
        };
        if state.delivery.accepted_for_vessel(pirates).next().is_some() {
            return None;
        }
        let around = state.around_flight();
        let mut legs = crate::flight::Legs::new();
        let (_, destination, acceleration) = self
            .docks()
            .into_iter()
            .map(|(place, _, _)| place)
            .filter(|place| *place != station)
            .filter_map(|place| {
                let leg = [station, place];
                let passage = state
                    .flight
                    .passage(pirates, leg, tick, &around, &mut legs)
                    .filter(|passage| !passage.jumps)?;
                Some((passage.duration_ms, place, passage.acceleration))
            })
            .min()?;
        Some(DeclaredFact {
            fact: crate::rule::TypeRef {
                name: String::from(flight::DESTINATION_PROGRAMMED),
                version: 1,
            },
            fields: [
                ("vessel_id".into(), i64::try_from(pirates.0).ok()?),
                ("destination".into(), i64::try_from(destination.0).ok()?),
                ("acceleration".into(), acceleration),
            ]
            .into_iter()
            .collect(),
        })
    }

    /// A torpedo of the character's vessel launched at its attacker: whoever is at the turret may
    /// do it, and what it hits is played by their client.
    fn launch_torpedo(&mut self, tick: u64, intent: &Intent) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let refused = |reason| Err(IntentRejection::Interception(reason));
        let RoomOf::InRoom { vessel, .. } = self.room_of(intent.character) else {
            return refused("interception.none");
        };
        if self.log.state().interceptions.encounter(vessel).is_none() {
            return refused("interception.none");
        }
        if self.fittings_of(vessel).torpedoes == 0 {
            return refused("interception.no_torpedo");
        }
        let fact = FactPayload::Declared(Interceptions::torpedo_launched(vessel));
        self.append_with_rules(
            tick,
            Some(intent.character),
            Some(crate::fact::Producer::Intent(intent.intent_id.clone())),
            vec![fact],
        )
        .map_err(IntentRejection::Log)?;
        self.intent_fact(intent)
    }

    /// The outcome of the encounter of the character's vessel, as its client played it.
    fn resolve_interception(
        &mut self,
        tick: u64,
        intent: &Intent,
        outcome: Outcome,
        damage: Damage,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let none = IntentRejection::Interception("interception.none");
        let RoomOf::InRoom { vessel, .. } = self.room_of(intent.character) else {
            return Err(none);
        };
        let Some(encounter) = self.log.state().interceptions.encounter(vessel) else {
            return Err(none);
        };
        let damage = Damage {
            // A disabled vessel has always lost its propulsion.
            propulsion: damage.propulsion || outcome == Outcome::Defeated,
            ..damage
        };
        let mut facts = vec![Interceptions::ended(vessel, outcome, damage)];
        if outcome == Outcome::Repelled {
            facts.extend(self.bounty_facts(tick, vessel, intent.character));
            facts.extend(self.fulfilled_hunts(tick, vessel));
        }
        let boarded = encounter.navy.filter(|_| outcome.is_looted());
        if let Some(navy) = boarded.filter(|_| !encounter.customs) {
            facts.extend(self.bail_facts(tick, vessel, navy));
        }
        facts.extend(self.wounds(tick, vessel, intent.character, damage));
        let first = self.log.len();
        let recorded = self
            .log
            .append_all(
                tick,
                Some(intent.character),
                None,
                Some(crate::fact::Producer::Intent(intent.intent_id.clone())),
                facts.into_iter().map(FactPayload::Declared).collect(),
            )
            .map_err(IntentRejection::Log)?;
        let registry = self.catalog().ledger_registry();
        for (position, fact) in (first..).zip(recorded) {
            self.apply_rules(&registry, position, fact)
                .map_err(IntentRejection::Log)?;
        }
        if outcome == Outcome::Defeated
            && let Ok(vessel_id) = i64::try_from(vessel.0)
        {
            let cut = DeclaredFact {
                fact: crate::rule::TypeRef {
                    name: String::from(flight::ENGINE_CUT),
                    version: 1,
                },
                fields: [(String::from("vessel_id"), vessel_id)]
                    .into_iter()
                    .collect(),
            };
            match self.record_source_by(tick, Emitter::WorldEngine, cut, None) {
                // A vessel that already drifts has no engine to cut.
                Ok(_) | Err(SubmitError::Flight(FlightError::NotFlying)) => {}
                Err(SubmitError::Log(error)) => return Err(IntentRejection::Log(error)),
                Err(_) => {
                    return Err(IntentRejection::Departure(DepartureRefusal::Refused));
                }
            }
        }
        if outcome.is_looted() && encounter.navy.is_none() {
            self.plunder(tick, vessel).map_err(IntentRejection::Log)?;
        }
        if let Some(navy) = boarded.filter(|_| encounter.customs) {
            self.inspect(tick, vessel, navy)
                .map_err(IntentRejection::Log)?;
        }
        self.intent_fact(intent)
    }

    /// What the State in control of the place owes the character who repelled an attacker, and
    /// the bill that pays as much of it as its treasury holds.
    fn bounty_facts(&self, tick: u64, vessel: EntityId, character: EntityId) -> Vec<DeclaredFact> {
        let Some((state, due)) = self.log.state().interceptions.bounty(vessel, tick) else {
            return Vec::new();
        };
        let paid = self.credit_available(state).unwrap_or(0).clamp(0, due);
        let bills = self.shared_bills(vessel, character, state, paid);
        let paid = if bills.is_empty() { 0 } else { paid };
        let bounty = crate::interception::Bounty { state, due, paid };
        let mut facts = vec![Interceptions::bounty_settled(vessel, character, bounty)];
        facts.extend(bills);
        facts
    }

    /// The bills by which `debtor` pays what the players aboard `vessel` won in a fight, in equal
    /// parts (docs/decisions/2026-12-26-partage-des-gains-du-combat.md). `holder` comes first and
    /// takes the thousandths no equal part can hold. Empty when nothing can be paid.
    fn shared_bills(
        &self,
        vessel: EntityId,
        holder: EntityId,
        debtor: EntityId,
        amount: i64,
    ) -> Vec<DeclaredFact> {
        let state = self.log.state();
        let guests = state.entities.crew_of(vessel);
        let players: Vec<EntityId> = state
            .presence
            .commander_of(vessel)
            .into_iter()
            .chain(
                guests
                    .map(|(member, _)| *member)
                    .filter(|member| state.guests.service(*member).is_some()),
            )
            .filter(|player| *player != holder && self.credit_available(*player).is_some())
            .collect();
        let part = amount / i64::try_from(players.len() + 1).unwrap_or(i64::MAX);
        let others = part * i64::try_from(players.len()).unwrap_or(0);
        core::iter::once((holder, amount - others))
            .chain(players.into_iter().map(|player| (player, part)))
            .map(|(player, part)| police_bill(player, debtor, part))
            .filter(|bill| state.credit.check_bill(bill).is_ok())
            .collect()
    }

    /// The hunting contracts the attacker driven away from `vessel` fulfils, each with the bill of
    /// its sum. The State owes what its treasury cannot pay at once, as a station does.
    fn fulfilled_hunts(&self, tick: u64, vessel: EntityId) -> Vec<DeclaredFact> {
        let state = self.log.state();
        let Some(met) = state.interceptions.meeting(vessel) else {
            return Vec::new();
        };
        let Some(debtor) = state.interceptions.state_of(met.place) else {
            return Vec::new();
        };
        let mut facts = Vec::new();
        for (request, holder, hunt) in state.hunts_aboard(vessel, met.place, tick) {
            let Some(QuestReward::Sum(credits)) = self.quest_reward(request) else {
                continue;
            };
            let Some(amount) = self.credit_amount(credits).filter(|_| hunt == met) else {
                continue;
            };
            let bills = self.shared_bills(vessel, holder, debtor, amount);
            if bills.is_empty() {
                continue;
            }
            facts.push(crate::quest::declared(
                crate::quest::HUNTED,
                [
                    ("request", request.0),
                    ("character", holder.0),
                    ("amount", amount.unsigned_abs()),
                ],
            ));
            facts.extend(bills);
        }
        facts
    }

    /// Whether the engines of a vessel give it away.
    fn is_thrusting(&self, vessel: EntityId, tick: u64) -> bool {
        let state = self.log.state();
        let hides = state.interceptions.is_quiet(vessel, tick);
        state.flight.is_thrusting(vessel, hides)
    }

    /// What the commander of a vessel that stayed mute owes the State that summoned it, paid as
    /// far as its credit goes.
    fn fine_facts(&self, vessel: EntityId) -> Vec<FactPayload> {
        let state = self.log.state();
        let Some((authority, fine)) = state.interceptions.fine_due(vessel) else {
            return Vec::new();
        };
        let commander = state.presence.commander_of(vessel);
        let due = commander.map_or(0, |_| fine);
        let bill = commander.and_then(|commander| {
            let paid = self.credit_available(commander)?.clamp(0, due);
            let bill = police_bill(authority, commander, paid);
            state
                .credit
                .check_bill(&bill)
                .is_ok()
                .then_some((bill, paid))
        });
        let settled = crate::interception::Bounty {
            state: authority,
            due,
            paid: bill.as_ref().map_or(0, |(_, paid)| *paid),
        };
        let fined = Interceptions::fined(vessel, commander, settled);
        [fined]
            .into_iter()
            .chain(bill.map(|(bill, _)| bill))
            .map(FactPayload::Declared)
            .collect()
    }

    /// What the navy of `navy` collects from the wanted characters aboard: each pays its bail as
    /// far as its credit goes, and owes the rest to the State.
    fn bail_facts(&self, tick: u64, vessel: EntityId, navy: EntityId) -> Vec<DeclaredFact> {
        let state = self.log.state();
        let mut facts = Vec::new();
        for (character, due) in state.wanted_aboard(vessel, navy, tick) {
            let paid = self
                .credit_available(character)
                .unwrap_or(0)
                .clamp(0, due.max(0));
            let bill = Some(police_bill(navy, character, paid))
                .filter(|bill| state.credit.check_bill(bill).is_ok());
            let paid = if bill.is_some() { paid } else { 0 };
            let bail = crate::interception::Bounty {
                state: navy,
                due,
                paid,
            };
            facts.push(Interceptions::bail_settled(vessel, character, bail));
            facts.extend(bill);
        }
        facts
    }

    /// The people aboard hurt by the damage; none of them loses its last point.
    fn wounds(
        &self,
        tick: u64,
        vessel: EntityId,
        character: EntityId,
        damage: Damage,
    ) -> Vec<DeclaredFact> {
        let state = self.log.state();
        let mut aboard: BTreeSet<EntityId> = self
            .entities()
            .crew_of(vessel)
            .map(|(member, _)| *member)
            .chain(state.needs.present())
            .collect();
        aboard.insert(character);
        let armor = self.fittings_of(vessel).armor;
        aboard
            .into_iter()
            .filter(|person| {
                matches!(self.room_of(*person), RoomOf::InRoom { vessel: at, .. } if at == vessel)
                    && state.crew_health.hp(*person).is_some_and(|hp| hp > 1)
            })
            .filter_map(|person| {
                state
                    .interceptions
                    .wound(self.log.seed(), vessel, person, tick, damage, armor)
            })
            .collect()
    }

    /// The attacker empties the holds of a vessel.
    fn plunder(&mut self, tick: u64, vessel: EntityId) -> Result<(), FactLogError> {
        for container in self.log.state().cargo.containers_of(vessel) {
            self.empty_container(tick, container, "plundered")?;
        }
        Ok(())
    }

    /// Takes everything out of a container, which `reason` explains.
    fn empty_container(
        &mut self,
        tick: u64,
        container: EntityId,
        reason: &str,
    ) -> Result<(), FactLogError> {
        let registry = self.catalog().ledger_registry();
        let facts = self.log.state().cargo.plan_damage(container, 1000);
        for (index, fact) in facts.into_iter().enumerate() {
            self.record_component_and_apply(
                &registry,
                ComponentFact {
                    tick,
                    cause: format!("container:{}:{reason}:{index}", container.0),
                    fact,
                },
            )?;
        }
        Ok(())
    }

    /// An unsecured container of a departing vessel may lose a fraction of what it carries:
    /// one draw per container, keyed by the vessel, the container and the tick of departure.
    fn damage_unsecured(&mut self, tick: u64, vessel: EntityId) -> Result<(), FactLogError> {
        let Some(convention) = self.handling_convention().cloned() else {
            return Ok(());
        };
        let registry = self.catalog().ledger_registry();
        let seed = self.log.seed();
        for container in self.log.state().cargo.unsecured(vessel) {
            let Ok(context) = crate::rng::Context::new(crate::rng::ContextKind::Region, vessel.0)
            else {
                continue;
            };
            let key = crate::rng::DrawKey {
                seed,
                entity: container,
                context,
                local_tick: tick,
                draw_type: crate::rng::DrawType::Stowage,
            };
            let lost = crate::rng::bounded(&key, 0, 1000).is_ok_and(|draw| {
                i64::try_from(draw).unwrap_or(i64::MAX) < convention.damage_probability
            });
            if !lost {
                continue;
            }
            let facts = self
                .log
                .state()
                .cargo
                .plan_damage(container, convention.damage_fraction);
            for (index, fact) in facts.into_iter().enumerate() {
                self.record_component_and_apply(
                    &registry,
                    ComponentFact {
                        tick,
                        cause: format!("container:{}:damaged:{index}", container.0),
                        fact,
                    },
                )?;
            }
        }
        Ok(())
    }

    /// A departure that waited for the ramp leaves once the ramp is closed.
    fn launch_pending_departure(
        &mut self,
        registry: &LedgerRegistry,
        tick: u64,
        vessel: EntityId,
    ) -> Result<(), FactLogError> {
        let state = self.log.state();
        if state.cargo.ramp_state(vessel) != crate::cargo::RAMP_CLOSED {
            return Ok(());
        }
        let Some((destination, acceleration)) = state.cargo.pending_departure(vessel) else {
            return Ok(());
        };
        self.record_component_and_apply(
            registry,
            ComponentFact {
                tick,
                cause: format!("vessel:{}:departure", vessel.0),
                fact: DeclaredFact {
                    fact: crate::rule::TypeRef {
                        name: crate::flight::DESTINATION_PROGRAMMED.into(),
                        version: 1,
                    },
                    fields: [
                        ("vessel_id".into(), vessel.0 as i64),
                        ("destination".into(), destination),
                        ("acceleration".into(), acceleration),
                    ]
                    .into_iter()
                    .collect(),
                },
            },
        )?;
        self.damage_unsecured(tick, vessel)?;
        self.store_departed_containers(tick, vessel)
    }

    /// The characters aboard a departing vessel leave their station: the containers they
    /// carry that are on a drop zone return to storage (specs/noyau/conteneurs.md, R19).
    fn store_departed_containers(
        &mut self,
        tick: u64,
        vessel: EntityId,
    ) -> Result<(), FactLogError> {
        let registry = self.catalog().ledger_registry();
        let state = self.log.state();
        let returning: Vec<(EntityId, EntityId)> = state
            .entities
            .crew_of(vessel)
            .flat_map(|(character, _)| state.cargo.dropped_by(*character))
            .collect();
        for (container, station) in returning {
            self.record_component_and_apply(
                &registry,
                ComponentFact {
                    tick,
                    cause: format!("container:{}:stored", container.0),
                    fact: DeclaredFact {
                        fact: crate::rule::TypeRef {
                            name: crate::cargo::CONTAINER_STORED.into(),
                            version: 1,
                        },
                        fields: [
                            ("container".to_string(), container.0 as i64),
                            ("station".to_string(), station.0 as i64),
                        ]
                        .into_iter()
                        .collect(),
                    },
                },
            )?;
        }
        Ok(())
    }

    fn first_other_due(&self, tick: u64) -> Option<u64> {
        let state = self.log.state();
        [
            state.distress.next_due(tick).map(|due| due.tick),
            self.market()
                .next_due(tick, self.population())
                .map(|due| due.tick),
            state.industry_due(tick).map(|due| due.tick),
            self.flight_due(tick).map(|due| due.tick),
            state.rescue_due(tick).map(|due| due.tick),
            state.supply_due(tick).map(|due| due.tick),
            state.delivery_due(tick).map(|due| due.tick),
            state.cargo_due(tick).map(|due| due.tick),
            state.job_due(tick),
            state.quest_due(tick).map(|due| due.tick()),
            state.interception_due(tick).map(InterceptionDue::tick),
            state.customs.next_due(tick).map(|(due, ..)| due),
        ]
        .into_iter()
        .flatten()
        .min()
    }

    /// The carriers of the world free to take a contract offered at `offer_station`, the closest
    /// first: each is moored at that station or, where contracts have a term of delivery that
    /// lets it come from elsewhere, moored or holding at another one. It serves no supply
    /// service, carries no contract and has no character of a player aboard: a player accepts
    /// its own contracts. It offers its first empty container, since a vessel carries one
    /// contract at a time. Where a deposit is due, its beneficiary has an account to pay it from.
    fn free_carriers(&self, tick: u64, offer_station: EntityId) -> Vec<AutonomousCandidate> {
        let state = self.log.state();
        let around = state.around_flight();
        let with_terms = state.delivery.terms().is_some();
        let time_ms = i64::try_from(tick)
            .unwrap_or(i64::MAX)
            .saturating_mul(TickDuration::REGION_DEFAULT_MS as i64);
        let engaged: BTreeSet<EntityId> = state
            .delivery
            .accepted_contracts()
            .flat_map(|part| [part.vessel, part.container])
            .flatten()
            .collect();
        let mut distances: BTreeMap<EntityId, Option<i64>> = BTreeMap::new();
        let mut carriers = Vec::new();
        for (vessel, kind) in state.entities.known() {
            if *kind != EntityKind::Vessel
                || engaged.contains(vessel)
                || state.supply.serves(*vessel)
                || state.rescue.serves(*vessel)
                || state.guests.awaited(*vessel)
            {
                continue;
            }
            let station = match state.flight.state(*vessel, &around) {
                Ok(VesselState::Moored { station }) if station == offer_station || with_terms => {
                    station
                }
                // Holding near the offer station means that no dock there takes it.
                Ok(VesselState::Holding { station }) if station != offer_station && with_terms => {
                    station
                }
                _ => continue,
            };
            let mut crew = state.entities.crew_of(*vessel);
            let Some((character, _)) = crew.next() else {
                continue;
            };
            let routine = &state.presence.routine;
            if routine.is_controlled(*character)
                || crew.any(|(member, _)| routine.is_controlled(*member))
            {
                continue;
            }
            let Some(container) = state.cargo.empty_container_of(*vessel) else {
                continue;
            };
            let payer = state.rescue.owner_of(*vessel).unwrap_or(*character);
            if engaged.contains(&container)
                || (with_terms && state.credit.available(payer).is_none())
            {
                continue;
            }
            let distance = *distances.entry(station).or_insert_with(|| {
                if station == offer_station {
                    Some(0)
                } else {
                    self.distance_between(station, offer_station, time_ms).ok()
                }
            });
            if let Some(distance) = distance {
                carriers.push((
                    distance,
                    AutonomousCandidate {
                        character: *character,
                        vessel: *vessel,
                        container,
                    },
                ));
            }
        }
        carriers.sort_unstable();
        carriers.into_iter().map(|(_, carrier)| carrier).collect()
    }

    fn record_candidate(
        &mut self,
        registry: &LedgerRegistry,
        tick: u64,
        contract: EntityId,
        candidate: AutonomousCandidate,
    ) -> Result<(), FactLogError> {
        if self
            .log
            .state()
            .delivery
            .knows_candidate(contract, &candidate)
        {
            return Ok(());
        }
        self.record_component_and_apply(
            registry,
            ComponentFact {
                tick,
                cause: format!("contract:{}:candidate-search", contract.0),
                fact: DeclaredFact {
                    fact: crate::rule::TypeRef {
                        name: crate::delivery::CONTRACT_CANDIDATE_AVAILABLE.into(),
                        version: 1,
                    },
                    fields: [
                        ("contract".into(), contract.0 as i64),
                        ("character".into(), candidate.character.0 as i64),
                        ("ship".into(), candidate.vessel.0 as i64),
                        ("container".into(), candidate.container.0 as i64),
                    ]
                    .into_iter()
                    .collect(),
                },
            },
        )
    }

    /// Records the carriers free at the offer station of a contract taken whole.
    fn refresh_autonomous_candidates(
        &mut self,
        registry: &LedgerRegistry,
        tick: u64,
        contract: EntityId,
    ) -> Result<(), FactLogError> {
        let Some(item) = self.log.state().delivery.contract(contract).copied() else {
            return Ok(());
        };
        for candidate in self.free_carriers(tick, item.offer_station) {
            self.record_candidate(registry, tick, contract, candidate)?;
        }
        Ok(())
    }

    /// What a carrier of the world can take of a split offer now: its remainder, within the
    /// stock the station has not promised yet; nothing below the smallest part.
    fn takeable(&self, offer: EntityId) -> i64 {
        let state = self.log.state();
        let remainder = state.delivery.remainder(offer);
        let (Some(item), Some(terms)) = (state.delivery.contract(offer), state.delivery.terms())
        else {
            return 0;
        };
        if remainder <= 0 {
            return 0;
        }
        let quantity = remainder.min(state.unpromised_stock(item.offer_station, item.good));
        if quantity < terms.min_quantity && quantity != remainder {
            return 0;
        }
        quantity
    }

    /// The world attributes a split offer by parts (contracting spec, section 3.5): each free
    /// carrier, the closest first, takes what its container holds of what is takeable, its
    /// owner paying the deposit; one that cannot fly the delivery on its tank or in time, or
    /// whose part is refused, is passed.
    fn place_parts(
        &mut self,
        registry: &LedgerRegistry,
        tick: u64,
        offer: EntityId,
        carriers: &[AutonomousCandidate],
        legs: &mut crate::flight::Legs,
    ) -> Result<(), FactLogError> {
        let Some(station) = self
            .log
            .state()
            .delivery
            .contract(offer)
            .map(|item| item.offer_station)
        else {
            return Ok(());
        };
        let mut coming = self.coming_carriers(station);
        let mut takeable = self.takeable(offer);
        for candidate in carriers.iter().copied() {
            if takeable <= 0 {
                break;
            }
            let state = self.log.state();
            let Some(capacity) = state.cargo.capacity_of(candidate.container) else {
                continue;
            };
            if !self.finds_dock(candidate.vessel, station, coming)
                || !self.can_fly_delivery(tick, offer, candidate.vessel, legs)
            {
                continue;
            }
            let beneficiary = state
                .rescue
                .owner_of(candidate.vessel)
                .unwrap_or(candidate.character);
            let Ok(fact) = self.part_source(
                tick,
                offer,
                (
                    candidate.character,
                    candidate.vessel,
                    Some(candidate.container),
                ),
                Some(capacity.min(takeable)),
                beneficiary,
            ) else {
                continue;
            };
            let part = fact
                .fields
                .get("part")
                .and_then(|id| u64::try_from(*id).ok())
                .map(EntityId);
            self.record_candidate(registry, tick, offer, candidate)?;
            self.record_component_and_apply(
                registry,
                ComponentFact {
                    tick,
                    cause: format!("contract:{}", offer.0),
                    fact,
                },
            )?;
            if let Some(part) = part {
                self.start_autonomous_delivery(registry, tick, part)?;
            }
            coming = self.coming_carriers(station);
            takeable = self.takeable(offer);
        }
        Ok(())
    }

    /// How many carriers are on their way to load at `station`: their container is empty until
    /// they have docked there.
    fn coming_carriers(&self, station: EntityId) -> usize {
        let state = self.log.state();
        state
            .delivery
            .accepted_contracts()
            .filter(|part| part.offer_station == station)
            .filter_map(|part| part.container)
            .filter(|container| {
                state
                    .cargo
                    .container(*container)
                    .is_some_and(|container| container.content().is_none())
            })
            .count()
    }

    /// Whether `vessel` is already at `station`, or finds a dock left for it there once the
    /// `coming` carriers have theirs.
    fn finds_dock(&self, vessel: EntityId, station: EntityId, coming: usize) -> bool {
        let state = self.log.state();
        let around = state.around_flight();
        state.flight.origin(vessel, &around) == Some(station)
            || state.flight.free_compatible_docks(vessel, station, &around) > coming
    }

    /// A loaded carrier has left a dock of `station`: the offers that still wait there for a
    /// carrier, the oldest first, try to have one come to it.
    fn place_waiting_parts(
        &mut self,
        registry: &LedgerRegistry,
        tick: u64,
        station: EntityId,
    ) -> Result<(), FactLogError> {
        let mut offers = self.log.state().delivery.waiting_offers(station, tick);
        offers.retain(|offer| self.takeable(*offer) > 0);
        if offers.is_empty() {
            return Ok(());
        }
        let coming = self.coming_carriers(station);
        let mut carriers = self.free_carriers(tick, station);
        carriers.retain(|carrier| self.finds_dock(carrier.vessel, station, coming));
        if carriers.is_empty() {
            return Ok(());
        }
        let mut legs = crate::flight::Legs::new();
        for offer in offers {
            let before = self.log.state().delivery.remainder(offer);
            self.place_parts(registry, tick, offer, &carriers, &mut legs)?;
            if self.log.state().delivery.remainder(offer) < before {
                break;
            }
        }
        Ok(())
    }

    /// Attributes an offer at one of its attempts; a remainder left is deferred to the next.
    fn attribute_parts(
        &mut self,
        registry: &LedgerRegistry,
        tick: u64,
        offer: EntityId,
    ) -> Result<(), FactLogError> {
        let Some(station) = self
            .log
            .state()
            .delivery
            .contract(offer)
            .map(|item| item.offer_station)
        else {
            return Ok(());
        };
        if self.takeable(offer) > 0 {
            let carriers = self.free_carriers(tick, station);
            self.place_parts(
                registry,
                tick,
                offer,
                &carriers,
                &mut crate::flight::Legs::new(),
            )?;
        }
        if self.log.state().delivery.remainder(offer) <= 0 {
            return Ok(());
        }
        let next_attempt_at = self
            .log
            .state()
            .delivery
            .next_attribution_attempt(offer, tick);
        self.record_component_and_apply(
            registry,
            ComponentFact {
                tick,
                cause: format!("contract:{}:attribution", offer.0),
                fact: DeclaredFact {
                    fact: crate::rule::TypeRef {
                        name: crate::delivery::CONTRACT_ATTRIBUTION_DEFERRED.into(),
                        version: 1,
                    },
                    fields: [
                        ("contract".into(), offer.0 as i64),
                        ("reason".into(), 1),
                        ("next_attempt_at".into(), next_attempt_at as i64),
                    ]
                    .into_iter()
                    .collect(),
                },
            },
        )
    }

    /// Whether a carrier reaches the offer station, then the destination, within the term of
    /// delivery.
    fn can_fly_delivery(
        &self,
        tick: u64,
        offer: EntityId,
        vessel: EntityId,
        legs: &mut crate::flight::Legs,
    ) -> bool {
        let state = self.log.state();
        let around = state.around_flight();
        let (Some(item), Some(terms)) = (state.delivery.contract(offer), state.delivery.terms())
        else {
            return false;
        };
        if [item.offer_station, item.destination]
            .iter()
            .any(|place| !state.flight.has_dock_for(vessel, *place, &around))
        {
            return false;
        }
        let Some(station) = state.flight.origin(vessel, &around) else {
            return false;
        };
        let mut duration = |leg| {
            state
                .flight
                .passage(vessel, leg, tick, &around, legs)
                .map(|passage| passage.duration_ms)
        };
        let approach = if station == item.offer_station {
            Some(0)
        } else {
            duration([station, item.offer_station])
        };
        let term_ms = i64::try_from(terms.delivery_delay)
            .unwrap_or(i64::MAX)
            .saturating_mul(TickDuration::REGION_DEFAULT_MS as i64);
        approach
            .zip(duration([item.offer_station, item.destination]))
            .is_some_and(|(approach, delivery)| approach.saturating_add(delivery) <= term_ms)
    }

    /// Starts an autonomous delivery with the existing cargo and flight facts.
    /// Cargo and Flight remain the owners of the physical state.
    fn start_autonomous_delivery(
        &mut self,
        registry: &LedgerRegistry,
        tick: u64,
        contract: EntityId,
    ) -> Result<(), FactLogError> {
        let Some(item) = self.log.state().delivery.contract(contract).copied() else {
            return Ok(());
        };
        let (Some(vessel), Some(container)) = (item.vessel, item.container) else {
            return Ok(());
        };
        let state = self.log.state();
        let Some(berth) = state.flight.origin(vessel, &state.around_flight()) else {
            return Ok(());
        };
        let at_offer = berth == item.offer_station;
        if at_offer && state.stock(item.offer_station, item.good) < item.quantity {
            return Ok(());
        }
        if at_offer {
            self.record_component_and_apply(
                registry,
                ComponentFact {
                    tick,
                    cause: format!("contract:{}:load", contract.0),
                    fact: DeclaredFact {
                        fact: crate::rule::TypeRef {
                            name: crate::cargo::CONTAINER_LOADED.into(),
                            version: 1,
                        },
                        fields: [
                            ("container".into(), container.0 as i64),
                            ("station".into(), item.offer_station.0 as i64),
                            ("good".into(), item.good),
                            ("quantity".into(), item.quantity),
                        ]
                        .into_iter()
                        .collect(),
                    },
                },
            )?;
        }
        let state = self.log.state();
        if let Some(fact) = state
            .flight
            .refuelling(vessel, berth, &state.around_flight())
        {
            self.record_component_and_apply(
                registry,
                ComponentFact {
                    tick,
                    cause: format!("contract:{}:refuel", contract.0),
                    fact,
                },
            )?;
        }
        let destination = if at_offer {
            item.destination
        } else {
            item.offer_station
        };
        let state = self.log.state();
        let Some(passage) = state.flight.passage(
            vessel,
            [berth, destination],
            tick,
            &state.around_flight(),
            &mut crate::flight::Legs::new(),
        ) else {
            return Ok(());
        };
        let mut fields: BTreeMap<String, i64> = [
            ("vessel_id".into(), vessel.0 as i64),
            ("destination".into(), destination.0 as i64),
            ("acceleration".into(), passage.acceleration),
        ]
        .into_iter()
        .collect();
        let name = if passage.jumps {
            fields.insert("distance".into(), flight::CLEARANCE_M);
            flight::CLEARANCE_PROGRAMMED
        } else {
            flight::DESTINATION_PROGRAMMED
        };
        self.record_component_and_apply(
            registry,
            ComponentFact {
                tick,
                cause: format!("contract:{}:departure", contract.0),
                fact: DeclaredFact {
                    fact: crate::rule::TypeRef {
                        name: name.into(),
                        version: 1,
                    },
                    fields,
                },
            },
        )
    }

    /// A carrier of the world that has cleared the station it left jumps to the station of its
    /// contract it is bound for (specs/noyau/saut-et-emergence.md, rule 8).
    fn jump_autonomous(
        &mut self,
        registry: &LedgerRegistry,
        tick: u64,
        vessel: EntityId,
    ) -> Result<(), FactLogError> {
        let state = self.log.state();
        let Some(contract) = state
            .delivery
            .accepted_for_vessel(vessel)
            .map(|contract| contract.contract)
            .find(|contract| state.delivery.is_autonomous(*contract))
        else {
            return Ok(());
        };
        let around = state.around_flight();
        let Ok(Some(destination)) = state.flight.destination(vessel, &around) else {
            return Ok(());
        };
        let order = JumpOrder {
            destination,
            overdrive_pct: flight::DEFAULT_OVERDRIVE_PCT,
            orbit: None,
        };
        let Ok((emerges_at, _)) = state.flight.plan_jump(vessel, order, &around, tick) else {
            return Ok(());
        };
        self.record_component_and_apply(
            registry,
            ComponentFact {
                tick,
                cause: format!("contract:{}:jump", contract.0),
                fact: DeclaredFact {
                    fact: crate::rule::TypeRef {
                        name: flight::JUMP_STARTED.into(),
                        version: 1,
                    },
                    fields: [
                        ("vessel_id".into(), vessel.0 as i64),
                        ("destination".into(), destination.0 as i64),
                        ("emerges_at".into(), emerges_at as i64),
                        ("overdrive_pct".into(), order.overdrive_pct),
                    ]
                    .into_iter()
                    .collect(),
                },
            },
        )
    }

    fn complete_autonomous_arrival(
        &mut self,
        registry: &LedgerRegistry,
        tick: u64,
        arrival: &DeclaredFact,
    ) -> Result<(), FactLogError> {
        let Some(vessel) = arrival
            .fields
            .get("vessel_id")
            .and_then(|id| u64::try_from(*id).ok())
            .map(EntityId)
        else {
            return Ok(());
        };
        if arrival.fact.name == flight::CLEARANCE_COMPLETED {
            return self.jump_autonomous(registry, tick, vessel);
        }
        let docked = arrival.fact.name == flight::DOCKING_COMPLETED;
        if !docked
            && ![flight::FLIGHT_ARRIVED, flight::HOLDING_STARTED]
                .contains(&arrival.fact.name.as_str())
        {
            return Ok(());
        }
        let Some(destination) = arrival
            .fields
            .get("station")
            .and_then(|id| u64::try_from(*id).ok())
            .map(EntityId)
        else {
            return Ok(());
        };
        // The tank of a player's vessel is filled at every call
        // (docs/decisions/2026-11-28-choix-du-transport.md); the vessels of the world fill theirs
        // when they start a contract or a supply service.
        let state = self.log.state();
        if docked
            && state
                .entities
                .crew_of(vessel)
                .any(|(member, _)| state.presence.routine.is_controlled(*member))
            && let Some(fact) = state
                .flight
                .refuelling(vessel, destination, &state.around_flight())
        {
            self.record_component_and_apply(
                registry,
                ComponentFact {
                    tick,
                    cause: format!("vessel:{}:refuel", vessel.0),
                    fact,
                },
            )?;
        }
        let Some(contract) = self
            .log
            .state()
            .delivery
            .accepted_for_vessel(vessel)
            .find(|contract| {
                contract.status == ContractStatus::Accepted
                    && contract.vessel == Some(vessel)
                    && (contract.destination == destination
                        || contract.offer_station == destination)
            })
            .copied()
        else {
            return Ok(());
        };
        // Only the autonomous cycle delivers on arrival; a contract accepted by an intention
        // waits for its manifest and its delivery order (section 4.3).
        if !self.log.state().delivery.is_autonomous(contract.contract) {
            return Ok(());
        }
        // It loads at the offer station once docked, and delivers as soon as it arrives.
        if contract.offer_station == destination {
            return if docked {
                self.start_autonomous_delivery(registry, tick, contract.contract)?;
                self.place_waiting_parts(registry, tick, destination)
            } else {
                Ok(())
            };
        }
        // A flight delivers at its arrival; a jump at the docking or the hold its glide ends in.
        let state = self.log.state();
        let Some(container) = contract.container.filter(|container| {
            state
                .cargo
                .container(*container)
                .is_some_and(|container| container.content().is_some())
        }) else {
            return Ok(());
        };
        let id = |value: EntityId| value.0 as i64;
        self.record_component_and_apply(
            registry,
            ComponentFact {
                tick,
                cause: format!("contract:{}:documents", contract.contract.0),
                fact: DeclaredFact {
                    fact: crate::rule::TypeRef {
                        name: crate::delivery::DOCUMENTS_PRESENTED.into(),
                        version: 1,
                    },
                    fields: [
                        ("contract".into(), id(contract.contract)),
                        ("destination".into(), id(destination)),
                        ("good".into(), contract.good),
                        ("quantity".into(), contract.quantity),
                        ("container".into(), id(container)),
                    ]
                    .into_iter()
                    .collect(),
                },
            },
        )?;
        self.record_component_and_apply(
            registry,
            ComponentFact {
                tick,
                cause: format!("contract:{}:complete", contract.contract.0),
                fact: DeclaredFact {
                    fact: crate::rule::TypeRef {
                        name: crate::delivery::CONTRACT_COMPLETED.into(),
                        version: 1,
                    },
                    fields: [
                        ("contract".into(), id(contract.contract)),
                        ("destination".into(), id(destination)),
                        ("container".into(), id(container)),
                        ("good".into(), contract.good),
                        ("quantity".into(), contract.quantity),
                    ]
                    .into_iter()
                    .collect(),
                },
            },
        )?;
        // A part returns its deposit, less its penalty (contracting spec, section 3.4).
        if let Some(settlement) = self
            .log
            .state()
            .delivery
            .settlement(contract.contract, tick)
        {
            self.record_component_and_apply(
                registry,
                ComponentFact {
                    tick,
                    cause: format!("contract:{}:settlement", contract.contract.0),
                    fact: settlement,
                },
            )?;
        }
        // The destination station pays the owner of the carrier (section 3 of
        // `socle-monetaire-des-contrats.md`); without an owner account nothing is billed.
        let Some(owner) = self.log.state().rescue.owner_of(vessel) else {
            return Ok(());
        };
        if contract.payment <= 0 {
            return Ok(());
        }
        let bill = DeclaredFact {
            fact: crate::rule::TypeRef {
                name: crate::credit::BILL_ISSUED.into(),
                version: 1,
            },
            fields: [
                ("debtor".into(), id(destination)),
                ("creditor".into(), id(owner)),
                ("amount".into(), contract.payment),
            ]
            .into_iter()
            .collect(),
        };
        if self.log.state().credit.check_bill(&bill).is_err() {
            return Ok(());
        }
        self.record_component_and_apply(
            registry,
            ComponentFact {
                tick,
                cause: format!("contract:{}:payment", contract.contract.0),
                fact: bill,
            },
        )
    }

    /// Publishes the transport offers of each shortage observed after a station market
    /// deadline: one offer per container load, from the supplier whose good comes cheapest once
    /// delivered, then from the next one, until the need, the surplus or the balance is used
    /// up. All entities are selected from the loaded state; no vessel, crew member or
    /// container is created.
    fn generate_autonomous_contracts(
        &mut self,
        tick: u64,
        destination: EntityId,
        market_fact: &str,
        registry: &LedgerRegistry,
        generated_contract_ids: &mut BTreeSet<EntityId>,
    ) -> Result<(), FactLogError> {
        let state = self.log.state();
        let stations = state
            .entities
            .stations()
            .map(|(id, _)| id)
            .collect::<Vec<_>>();
        let destinations = state
            .market
            .lines_of(i64::try_from(destination.0).unwrap_or(i64::MAX))
            .map(|(good, line)| (good, line.clone()))
            .collect::<Vec<_>>();
        let number = |id: EntityId| i64::try_from(id.0).unwrap_or(i64::MAX);
        let mut next_contract = state.delivery.next_generated_id().unwrap_or(EntityId(1));
        let mut plans = Vec::new();
        let mut deferred = Vec::new();
        // The largest container carried by any vessel of the world, wherever it is:
        // publication does not wait for a carrier to be moored (decision 2026-12-08).
        let carrier_capacity = state
            .entities
            .known()
            .iter()
            .filter_map(|(vessel, kind)| (*kind == EntityKind::Vessel).then_some(*vessel))
            .flat_map(|vessel| state.cargo.containers_of(vessel))
            .filter_map(|container| state.cargo.capacity_of(container))
            .max()
            .unwrap_or(i64::MAX);
        let mut balance = state.credit.balance(destination).unwrap_or(0);
        let mut carriers = BTreeMap::new();
        for (good, destination_line) in destinations {
            let lacking = crate::delivery::needed_quantity(
                &destination_line,
                state.industry.input_need(number(destination), good),
            );
            if lacking <= 0 {
                continue;
            }
            let mut suppliers = stations
                .iter()
                .copied()
                .filter(|station| *station != destination)
                .filter(|station| !state.is_prohibited(*station, destination, good))
                .filter_map(|station| {
                    let line = state.market.line(number(station), good)?;
                    let surplus = line
                        .stock
                        .saturating_add(line.production)
                        .saturating_sub(line.reference_demand)
                        .saturating_sub(state.industry.input_need(number(station), good));
                    let tariff = state.freight_tariff(station, destination, good)?;
                    let cost = line.price.saturating_add(tariff);
                    (surplus > 0).then_some((cost, station, surplus, tariff))
                })
                .collect::<Vec<_>>();
            if suppliers.is_empty() {
                deferred.push((good, 1));
                continue;
            }
            suppliers.sort_unstable();
            let period_ticks =
                u64::try_from(destination_line.period_ms / TickDuration::REGION_DEFAULT_MS as i64)
                    .ok()
                    .filter(|period| *period > 0);
            let Some(period_ticks) = period_ticks else {
                deferred.push((good, 2));
                continue;
            };
            let Some(expires_at) = tick.checked_add(period_ticks.saturating_mul(2)) else {
                continue;
            };
            let mut need = lacking.saturating_sub(state.delivery.ordered(destination, good));
            let mut published = false;
            // Why the last supplier considered published nothing more.
            let mut reason = 3;
            'suppliers: for (_, offer_station, surplus, freight_tariff) in suppliers {
                let reserved = state
                    .delivery
                    .offered(offer_station, good)
                    .saturating_add(state.promised(offer_station, good));
                let mut spare = surplus.saturating_sub(reserved);
                while need > 0 && spare > 0 {
                    while state.entities.known().contains_key(&next_contract)
                        || state.delivery.contract(next_contract).is_some()
                        || generated_contract_ids.contains(&next_contract)
                    {
                        let Some(next) = next_contract.0.checked_add(1) else {
                            break 'suppliers;
                        };
                        next_contract = EntityId(next);
                    }
                    let candidates = carriers
                        .entry(offer_station)
                        .or_insert_with(|| state.available_carriers(offer_station));
                    // Attribution is conditional rather than synchronized: the window depends
                    // on the number of carrier resources that satisfy the existing policy.
                    let attribution_window = period_ticks
                        .checked_div((candidates.len().max(1) as u64).saturating_add(1))
                        .unwrap_or(1)
                        .max(1);
                    let draft = state.delivery.draft_from_market_line(AutonomousDraftInput {
                        contract: next_contract,
                        offer_station,
                        destination,
                        good,
                        need,
                        freight_tariff,
                        ceiling: spare.min(carrier_capacity),
                        schedule: crate::delivery::ContractSchedule {
                            published_at: tick,
                            acceptance_deadline: tick
                                .saturating_add(attribution_window)
                                .min(expires_at),
                            expires_at,
                        },
                    });
                    let draft = match draft {
                        Ok(Some(draft)) => draft,
                        Ok(None) => break,
                        Err(_) => {
                            reason = 5;
                            break 'suppliers;
                        }
                    };
                    if balance < draft.payment {
                        reason = 4;
                        break 'suppliers;
                    }
                    balance -= draft.payment;
                    need -= draft.quantity;
                    spare -= draft.quantity;
                    generated_contract_ids.insert(draft.contract);
                    published = true;
                    // An offer split by parts looks for its carriers when it is attributed.
                    plans.push((
                        draft,
                        if state.delivery.terms().is_none() {
                            candidates.clone()
                        } else {
                            Vec::new()
                        },
                    ));
                }
            }
            if !published {
                deferred.push((good, reason));
            }
        }
        for (good, reason) in deferred {
            self.record_component_and_apply(
                registry,
                ComponentFact {
                    tick,
                    cause: market_fact.to_string(),
                    fact: DeclaredFact {
                        fact: crate::rule::TypeRef {
                            name: crate::delivery::CONTRACT_PUBLICATION_DEFERRED.into(),
                            version: 1,
                        },
                        fields: [
                            ("destination".into(), destination.0 as i64),
                            ("good".into(), good),
                            ("reason".into(), reason),
                        ]
                        .into_iter()
                        .collect(),
                    },
                },
            )?;
        }
        for (draft, candidates) in plans {
            let issuer = self
                .log
                .state()
                .population
                .authority(draft.destination)
                .and_then(|name| self.log.state().population.organization_id(name));
            let fields = |pairs: &[(&str, i64)]| DeclaredFact {
                fact: crate::rule::TypeRef {
                    name: String::new(),
                    version: 1,
                },
                fields: pairs
                    .iter()
                    .map(|(name, value)| ((*name).into(), *value))
                    .collect(),
            };
            let id = |id: EntityId| i64::try_from(id.0).unwrap_or(i64::MAX);
            let need = [
                ("offer_station", id(draft.offer_station)),
                ("destination", id(draft.destination)),
                ("good", draft.good),
                ("quantity", draft.quantity),
                ("unit_price", draft.payment / draft.quantity),
            ];
            let decision = [
                ("contract", id(draft.contract)),
                ("offer_station", id(draft.offer_station)),
                ("destination", id(draft.destination)),
                ("good", draft.good),
                ("quantity", draft.quantity),
                ("payment", draft.payment),
            ];
            let publication = [
                ("contract", id(draft.contract)),
                ("offer_station", id(draft.offer_station)),
                ("destination", id(draft.destination)),
                ("good", draft.good),
                ("quantity", draft.quantity),
                ("payment", draft.payment),
                ("published_at", draft.schedule.published_at as i64),
                (
                    "acceptance_deadline",
                    draft.schedule.acceptance_deadline as i64,
                ),
                ("expires_at", draft.schedule.expires_at as i64),
            ];
            let declared = [
                ("contract", id(draft.contract)),
                ("offer_station", id(draft.offer_station)),
                ("destination", id(draft.destination)),
                ("good", draft.good),
                ("quantity", draft.quantity),
                ("payment", draft.payment),
            ];
            let scheduled = [
                ("contract", id(draft.contract)),
                ("published_at", draft.schedule.published_at as i64),
                (
                    "acceptance_deadline",
                    draft.schedule.acceptance_deadline as i64,
                ),
                ("expires_at", draft.schedule.expires_at as i64),
            ];
            for (name, pairs) in [
                (crate::delivery::CONTRACT_NEED_ANTICIPATED, &need[..]),
                (crate::delivery::CONTRACT_DECIDED, &decision[..]),
                (crate::delivery::CONTRACT_PUBLISHED, &publication[..]),
                (crate::delivery::CONTRACT_DECLARED, &declared[..]),
                (crate::delivery::CONTRACT_SCHEDULED, &scheduled[..]),
            ] {
                let mut fact = fields(pairs);
                fact.fact.name = name.into();
                if name == crate::delivery::CONTRACT_DECLARED
                    && let Some(issuer) = issuer
                {
                    fact.fields.insert("issuer".into(), id(issuer));
                }
                self.record_component_and_apply(
                    registry,
                    ComponentFact {
                        tick,
                        cause: market_fact.to_string(),
                        fact,
                    },
                )?;
            }
            for candidate in candidates {
                let mut fact = fields(&[
                    ("contract", id(draft.contract)),
                    ("character", id(candidate.character)),
                    ("ship", id(candidate.vessel)),
                    ("container", id(candidate.container)),
                ]);
                fact.fact.name = crate::delivery::CONTRACT_CANDIDATE_AVAILABLE.into();
                self.record_component_and_apply(
                    registry,
                    ComponentFact {
                        tick,
                        cause: format!("contract:{}", draft.contract.0),
                        fact,
                    },
                )?;
            }
        }
        Ok(())
    }

    /// Draws a period of a quest template for every station with inhabitants, by ascending
    /// identifier: each station is drawn on the state its predecessors left
    /// (`specs/noyau/quete-du-colis-personnel.md`, QC-R3, QC-R4).
    fn draw_quest_period(
        &mut self,
        registry: &LedgerRegistry,
        tick: u64,
        template: u64,
        period: u64,
    ) -> Result<(), FactLogError> {
        self.record_component_and_apply(registry, Quests::period_drawn(tick, template, period))?;
        let seed = self.log.seed();
        for station in Quests::stations(self.population()) {
            let hunts = self.hunting_grounds(station);
            let loads = self.smuggling_loads(station);
            while let Some(facts) = self.log.state().quests.publication(
                seed,
                tick,
                (template, period),
                station,
                self.population(),
                Openings {
                    hunts: &hunts,
                    loads: &loads,
                },
            ) {
                for fact in facts {
                    self.record_component_and_apply(registry, fact)?;
                }
            }
        }
        Ok(())
    }

    /// What the State of `station` can ask to hunt around the places vessels dock at.
    fn hunting_grounds(&self, station: EntityId) -> Vec<crate::quest::Hunt> {
        let served: Vec<EntityId> = self.entities().docked_places().collect();
        let interceptions = &self.log.state().interceptions;
        interceptions.hunting_grounds(station, &served)
    }

    /// What a contact of `station` can send without papers: a good it holds, to each station of
    /// another State that forbids it.
    fn smuggling_loads(&self, station: EntityId) -> Vec<Smuggled> {
        let state = self.log.state();
        let Some(terms) = state.customs.policy().map(|policy| policy.smuggling) else {
            return Vec::new();
        };
        let quantity = terms.quantity();
        let sold = |station: EntityId, good: i64| {
            i64::try_from(station.0).is_ok_and(|id| state.market.line(id, good).is_some())
        };
        let mut loads = Vec::new();
        for destination in state.entities.docked_places() {
            let Some(authority) = state.interceptions.state_of(destination) else {
                continue;
            };
            for good in state.customs.prohibited(authority) {
                if !state.is_prohibited(station, destination, good)
                    || !sold(destination, good)
                    || state.unpromised_stock(station, good) < quantity
                {
                    continue;
                }
                let payment = state
                    .freight_tariff(station, destination, good)
                    .and_then(|tariff| tariff.checked_mul(quantity)?.checked_mul(terms.freights));
                loads.extend(payment.map(|payment| Smuggled {
                    destination,
                    good,
                    quantity,
                    payment,
                    contract: None,
                }));
            }
        }
        loads
    }

    /// Whether a station has no open request of a template whose offers are replaced (QC-R3).
    fn quests_missing(&self) -> bool {
        let quests = &self.log.state().quests;
        let stations = Quests::stations(self.population());
        quests.refilled_periods().iter().any(|(template, _)| {
            stations
                .iter()
                .any(|station| quests.open_count(*template, *station) == 0)
        })
    }

    /// A station left without any open request, its last one taken or expired, gets its
    /// missing requests at once, for the period drawn last (QC-R3: always at least one).
    /// Whether anything was published.
    fn refill_quests(
        &mut self,
        registry: &LedgerRegistry,
        tick: u64,
    ) -> Result<bool, FactLogError> {
        let seed = self.log.seed();
        let mut published = false;
        for (template, period) in self.log.state().quests.refilled_periods() {
            for station in Quests::stations(self.population()) {
                if self.log.state().quests.open_count(template, station) > 0 {
                    continue;
                }
                let hunts = self.hunting_grounds(station);
                let loads = self.smuggling_loads(station);
                while let Some(facts) = self.log.state().quests.publication(
                    seed,
                    tick,
                    (template, period),
                    station,
                    self.population(),
                    Openings {
                        hunts: &hunts,
                        loads: &loads,
                    },
                ) {
                    for fact in facts {
                        self.record_component_and_apply(registry, fact)?;
                    }
                    published = true;
                }
            }
        }
        Ok(published)
    }

    /// Records a fact a component writes, then applies the rules to it.
    fn record_component_and_apply(
        &mut self,
        registry: &LedgerRegistry,
        component: ComponentFact,
    ) -> Result<(), FactLogError> {
        let position = self.log.len();
        let fact = self.record_component(component)?;
        let consigned = fact.clone();
        self.apply_rules(registry, position, fact)?;
        self.consign(&consigned)
    }

    fn record_component(&mut self, component: ComponentFact) -> Result<Fact, FactLogError> {
        self.log
            .append_caused_by(
                component.tick,
                None,
                Some(component.cause),
                FactPayload::Declared(component.fact),
            )
            .cloned()
    }

    /// Takes `quantity` of `good` out of the stock of `station`, as an industrial process
    /// consuming it would. Test support only: the stock of a station falls through the
    /// processes of the engine, which a scenario cannot wait for.
    #[cfg(feature = "test-support")]
    pub fn consume_station_stock(
        &mut self,
        tick: u64,
        station: EntityId,
        good: i64,
        quantity: i64,
    ) -> Result<(), SubmitError> {
        self.reach(tick).map_err(SubmitError::Log)?;
        let registry = self.catalog().ledger_registry();
        let fields = [
            ("process", 0),
            ("station", i64::try_from(station.0).unwrap_or(i64::MAX)),
            ("good", good),
            ("quantity", quantity),
        ]
        .into_iter()
        .map(|(name, value)| (String::from(name), value))
        .collect();
        let fact = DeclaredFact {
            fact: TypeRef {
                name: crate::industry::INPUT_CONSUMED.into(),
                version: 1,
            },
            fields,
        };
        self.market()
            .excerpt(core::slice::from_ref(&fact), None)
            .check(&fact, None, tick, &registry)
            .map_err(SubmitError::Market)?;
        self.record_component_and_apply(
            &registry,
            ComponentFact {
                tick,
                cause: String::from("test:stock"),
                fact,
            },
        )
        .map_err(SubmitError::Log)
    }

    /// Records a source fact of a declared type at `tick`, written by `emitter`, then applies
    /// the rules to it and to the facts they produce, breadth first. Test support only: no
    /// production actor writes a source fact during play yet.
    #[cfg(feature = "test-support")]
    pub fn inject_source_fact(
        &mut self,
        tick: u64,
        emitter: Emitter,
        fact: TypeRef,
        fields: BTreeMap<String, i64>,
    ) -> Result<Injection, SubmitError> {
        self.reach(tick).map_err(SubmitError::Log)?;
        let fact_id = self.record_source(tick, emitter, DeclaredFact { fact, fields })?;
        let Reactions { errors, refusals } = core::mem::take(&mut self.unreported);
        Ok(Injection {
            fact_id,
            errors,
            refusals,
        })
    }

    /// Applies the rules to the fact recorded at `position`, then to each fact recorded in
    /// turn, in recording order (specs/noyau/application-des-regles.md, 3.4 and 3.5); the
    /// market answers a demand with its flows in the same queue. A fact enters the rules once
    /// its own rules have read the tables.
    fn apply_rules(
        &mut self,
        registry: &LedgerRegistry,
        position: usize,
        first: Fact,
    ) -> Result<(), FactLogError> {
        let mut pending = VecDeque::from([(position, first)]);
        while let Some((position, trigger)) = pending.pop_front() {
            let productions = self.log.rules_before(position).react(&trigger);
            // The next rules read the tables with this fact.
            self.log.rules_before(position + 1);
            let id = trigger.id();
            for production in productions {
                match production {
                    Ok(production) => {
                        let producer = Producer::Rule {
                            key: production.rule,
                            version: production.version,
                        };
                        // A fact the market refuses is not recorded; each accepted one counts
                        // for the next.
                        let mut trial = self.market().excerpt(&production.facts, Some(id));
                        let mut accepted = Vec::new();
                        for fact in production.facts {
                            match trial
                                .check(&fact, Some(id), trigger.tick(), registry)
                                .and_then(|()| trial.record(&fact, Some(id), ""))
                            {
                                Ok(()) => accepted.push(FactPayload::Declared(fact)),
                                Err(refusal) => self.unreported.refusals.push(refusal),
                            }
                        }
                        let first = self.log.len();
                        let recorded = self.log.append_all(
                            trigger.tick(),
                            None,
                            Some(id.to_string()),
                            Some(producer),
                            accepted,
                        )?;
                        pending.extend((first..).zip(recorded));
                    }
                    Err(error) => self.unreported.errors.push(error),
                }
            }
            let flows = self.market().flows(id, trigger.tick(), |station, good| {
                self.log.state().industry.input_need(station, good)
            });
            if let Some(flows) = flows {
                let position = self.log.len();
                pending.push_back((position, self.record_component(flows)?));
            }
        }
        Ok(())
    }

    /// The robot of the vessel concerned records the fact if its protocol says
    /// so: an entry with the robot as author and the fact as cause. No delay,
    /// no text: a message identifier with parameters.
    #[cfg_attr(not(feature = "test-support"), allow(dead_code))]
    fn react(&mut self) -> Result<(), SubmitError> {
        let fact = self.log.last();
        let tick = fact.tick();
        // No wildcard arm: a new variant does not compile until it is decided
        // here whether it triggers a reaction.
        let (vessel, base) = match fact.payload() {
            FactPayload::VesselDepartureOccurred { vessel, base } => (*vessel, base.clone()),
            FactPayload::LogbookEntryRecorded { .. }
            | FactPayload::PlaceCreationCompleted { .. }
            | FactPayload::CharacterCreationCompleted { .. }
            | FactPayload::VesselRegistrationCompleted { .. }
            | FactPayload::LogbookCreationCompleted { .. }
            | FactPayload::RobotCreationCompleted { .. }
            | FactPayload::CharacterControlAssigned { .. }
            | FactPayload::CharacterInitialAffiliationAssigned { .. }
            | FactPayload::VesselCrewMemberAssigned { .. }
            | FactPayload::PresenceConventionDefined { .. }
            | FactPayload::RadarConventionDefined { .. }
            | FactPayload::CrewRoutineDefined { .. }
            | FactPayload::CrewSpeechDefined { .. }
            | FactPayload::CharacterRoomChanged { .. }
            | FactPayload::CrewOrderAccepted { .. }
            | FactPayload::CrewWatchHandedOver { .. }
            | FactPayload::CrewOrderEnded { .. }
            | FactPayload::CrewWatchReliefLate { .. }
            | FactPayload::VesselModuleDefined { .. }
            | FactPayload::VesselSystemDefined { .. }
            | FactPayload::PropulsionEngineDefined { .. }
            | FactPayload::PropulsionLevelDefined { .. }
            | FactPayload::PropulsionGroupDefined { .. }
            | FactPayload::PropulsionGroupLevelDefined { .. }
            | FactPayload::PropulsionGroupMemberDefined { .. }
            | FactPayload::VesselClassDefined { .. }
            | FactPayload::VesselClassPropertyDeclared { .. }
            | FactPayload::VesselPresetDefined { .. }
            | FactPayload::RobotModelDefined { .. }
            | FactPayload::AsteroidDefined { .. }
            | FactPayload::DrillModelDefined { .. }
            | FactPayload::MineModelDefined { .. }
            | FactPayload::PartsSourceDefined { .. }
            | FactPayload::RobotModelVersionDefined { .. }
            | FactPayload::LogbookEntryCategoryDefined { .. }
            | FactPayload::InterfaceTypeDefined { .. }
            | FactPayload::WorldCreationReasonDefined { .. }
            | FactPayload::LedgerReasonDefined { .. }
            | FactPayload::RetentionDurationDefined { .. }
            | FactPayload::RetentionKindDefined { .. }
            | FactPayload::MarketGoodDefined { .. }
            | FactPayload::OrganizationDeclared { .. }
            | FactPayload::PlaceAuthorityDeclared { .. }
            | FactPayload::PopulationCategoryDefined { .. }
            | FactPayload::PopulationConsumptionDefined { .. }
            | FactPayload::PopulationDepartureDefined { .. }
            | FactPayload::PopulationWeightDefined { .. }
            | FactPayload::PopulationDemographyDefined { .. }
            | FactPayload::CohortChildrenDeclared { .. }
            | FactPayload::SpaceBodyDefined { .. }
            | FactPayload::PlaceBodyDeclared { .. }
            | FactPayload::PropertyDefined { .. }
            | FactPayload::LedgerUnitDefined { .. }
            | FactPayload::FlightLimitDefined { .. }
            | FactPayload::FlightConventionDefined { .. }
            | FactPayload::CreditConventionDefined { .. }
            | FactPayload::CargoContainerFormatDefined { .. }
            | FactPayload::HandlingConventionDefined { .. }
            | FactPayload::CargoConventionDefined { .. }
            | FactPayload::PopulationConventionDefined { .. }
            | FactPayload::DistressNatureDefined { .. }
            | FactPayload::RescueResponseDefined { .. }
            | FactPayload::CohortChildrenLeft { .. }
            | FactPayload::CohortDemographyApplied { .. }
            | FactPayload::CohortDeclared { .. }
            | FactPayload::CohortMembersMoved { .. }
            | FactPayload::CohortMembersEntered { .. }
            | FactPayload::CohortMembersLeft { .. }
            | FactPayload::RobotModelVersionInstalled { .. }
            | FactPayload::EntityCreated { .. }
            | FactPayload::EntityDestroyed { .. }
            | FactPayload::RegionIdBlockAssigned { .. }
            | FactPayload::RegionCheckpointed { .. }
            | FactPayload::PlaceLayoutMaterialized { .. }
            | FactPayload::RuleDefined(_)
            | FactPayload::FactTypeDefined(_)
            | FactPayload::PersonalItemTypeDefined { .. }
            | FactPayload::PersonalItemCapabilityDefined { .. }
            | FactPayload::QuestTemplateDefined { .. }
            | FactPayload::PersonalItemLimitsDefined { .. }
            | FactPayload::PersonalItemOfferDefined { .. }
            | FactPayload::VesselOfferDefined { .. }
            | FactPayload::EquipmentOfferDefined { .. }
            | FactPayload::InhabitantNamesDefined { .. }
            | FactPayload::PersonalItemInstanceDeclared { .. }
            | FactPayload::PersonalItemTransferred { .. }
            | FactPayload::PersonalItemEquipmentChanged { .. }
            | FactPayload::Declared(_) => return Ok(()),
        };
        let fact_id = String::from(fact.id());
        let Some((robot, payload)) = self.robot_entry(fact, vessel, Some(&base)) else {
            return Ok(());
        };
        entry::validate(self.entities(), self.catalog(), &payload).map_err(SubmitError::Entry)?;
        self.log
            .append_caused_by(tick, Some(robot), Some(fact_id), payload)
            .map_err(SubmitError::Log)?;
        Ok(())
    }

    /// The robot of the vessel a declared fact names consigns it, by its protocol
    /// (specs/noyau/logbook-du-trajet.md, LT-1 to LT-5). Called once the rules are applied
    /// to the fact; an entry the validator refuses is not written (LT-4).
    fn consign(&mut self, fact: &Fact) -> Result<(), FactLogError> {
        let FactPayload::Declared(declared) = fact.payload() else {
            return Ok(());
        };
        let Some(vessel) = declared
            .fields
            .get("vessel_id")
            .and_then(|id| u64::try_from(*id).ok())
        else {
            return Ok(());
        };
        let Some((robot, payload)) = self.robot_entry(fact, EntityId(vessel), None) else {
            return Ok(());
        };
        if entry::validate(self.entities(), self.catalog(), &payload).is_err() {
            return Ok(());
        }
        // The rules applied to the fact may have recorded later facts.
        let tick = fact.tick().max(self.log.last().tick());
        self.log
            .append_caused_by(tick, Some(robot), Some(String::from(fact.id())), payload)?;
        Ok(())
    }

    /// The entry the robot serving `vessel` writes for `fact`, by the protocol of the version
    /// installed on it, as the catalogue defines it; `None` without robot, logbook, protocol
    /// line or parameter value (LT-2, LT-3).
    fn robot_entry(
        &self,
        fact: &Fact,
        vessel: EntityId,
        base: Option<&str>,
    ) -> Option<(EntityId, FactPayload)> {
        let robot = self.entities().serving_robot(vessel)?;
        let logbook = self.entities().logbook_of_vessel(vessel)?;
        let fact_type = fact.fact_type();
        let rule = self
            .entities()
            .installed_version_of(robot)
            .and_then(|v| self.catalog().version(v))
            .and_then(|v| v.protocol.iter().find(|l| l.fact_type == fact_type))?;
        let params = rule
            .params
            .iter()
            .map(|p| {
                let value = match p.source {
                    ParamSource::Base => base.map(String::from),
                    ParamSource::Tick => Some(fact.tick().to_string()),
                    ParamSource::Payload => match fact.payload() {
                        FactPayload::Declared(declared) => {
                            declared.fields.get(&p.name).map(i64::to_string)
                        }
                        _ => None,
                    },
                }?;
                Some((p.name.clone(), value))
            })
            .collect::<Option<MessageParams>>()?;
        let payload = FactPayload::LogbookEntryRecorded {
            logbook,
            category: rule.category.clone(),
            author: robot,
            content: EntryContent::Robot {
                message_id: rule.message_id.clone(),
                params,
            },
        };
        Some((robot, payload))
    }

    /// Test support: the number of recorded facts the kernel has read back (EM-I5).
    #[cfg(feature = "test-support")]
    pub fn reread_facts(&self) -> usize {
        self.log.reread_facts()
    }

    /// Test support: compares the live state with a replay of the log and each index with
    /// what it indexes; names the first part that differs (EM-I2, EM-I6).
    #[cfg(feature = "test-support")]
    pub fn check_live_state(&self) -> Result<(), &'static str> {
        self.log.check_live_state()
    }

    /// Test support: makes every write fail after `writes` more of them; `None` lifts it.
    #[cfg(feature = "test-support")]
    pub fn fail_writes_after(&mut self, writes: Option<usize>) {
        self.log.fail_writes_after(writes)
    }

    /// Test support: replaces the live state by the one a replay of the log gives, as a
    /// kernel built again from its facts would hold it.
    #[cfg(feature = "test-support")]
    pub fn rebuild_live_state(&mut self) {
        self.log.rebuild_live_state()
    }

    /// Query: the logbook `reader` may read (the one he holds when `logbook` is `None`), as a
    /// view. Rights before place; nonexistent and foreign logbooks get the same refusal.
    pub fn read_logbook(
        &self,
        reader: EntityId,
        logbook: Option<EntityId>,
    ) -> Result<LogbookView, QueryRefusal> {
        query::read_logbook(
            self.entities(),
            |logbook| self.log.state().entries_of(logbook),
            |key| self.log.indexed(key),
            reader,
            logbook,
        )
    }

    /// The logbook `character` holds the rights of, if any (the deduction the read uses).
    pub fn logbook_held_by(&self, character: EntityId) -> Option<EntityId> {
        self.entities().logbook_held_by(character)
    }

    /// Query: the place where `character` is.
    pub fn where_am_i(&self, character: EntityId) -> Result<PositionView, QueryRefusal> {
        query::where_am_i(self.entities(), character)
    }

    /// Query: the sheet of the vessel whose place is the place of `character`
    /// (specs/noyau/vue-du-vaisseau.md). It writes no fact.
    pub fn vessel_view(&self, character: EntityId) -> Result<VesselView, QueryRefusal> {
        let state = self.log.state();
        query::vessel_view(
            self.entities(),
            &state.catalog,
            &state.cargo,
            &state.market,
            &state.delivery,
            &state.presence,
            character,
        )
    }

    /// Query: where an attached place stands at `time_ms`, around its central body. Like the
    /// two queries below, it writes no fact (specs/noyau/positions-orbitales.md).
    pub fn place_position(
        &self,
        place: EntityId,
        time_ms: i64,
    ) -> Result<OrbitalPoint, SpaceError> {
        let place = (place, self.kind_of(place));
        self.log.state().space.position(place, time_ms)
    }

    /// Query: the distance in metres between two places of the same central body at
    /// `time_ms`.
    pub fn distance_between(
        &self,
        from: EntityId,
        to: EntityId,
        time_ms: i64,
    ) -> Result<i64, SpaceError> {
        let (from, to) = ((from, self.kind_of(from)), (to, self.kind_of(to)));
        self.log.state().space.distance(from, to, time_ms)
    }

    /// Query: the estimate of a trip under continuous thrust, the destination being taken
    /// where it will be on arrival, at the velocity it will have.
    pub fn travel_estimate(
        &self,
        from: EntityId,
        to: EntityId,
        departure_ms: i64,
        acceleration_mm_s2: i64,
    ) -> Result<TravelEstimate, SpaceError> {
        let (from, to) = ((from, self.kind_of(from)), (to, self.kind_of(to)));
        self.log
            .state()
            .space
            .estimate(from, to, departure_ms, acceleration_mm_s2)
    }

    /// Read-only route construction trace for the autonomous navigation calibrator.
    pub fn navigation_diagnostic(
        &self,
        from: EntityId,
        to: EntityId,
        departure_ms: i64,
        acceleration_mm_s2: i64,
        sample_step_ms: i64,
    ) -> Result<crate::NavigationDiagnostic, SpaceError> {
        let (from, to) = ((from, self.kind_of(from)), (to, self.kind_of(to)));
        self.log.state().space.diagnostic_route(
            from,
            to,
            departure_ms,
            acceleration_mm_s2,
            sample_step_ms,
        )
    }

    /// Opt-in, read-only local 3D experiment. The live flight state remains planar.
    #[cfg(feature = "local-3d-experiment")]
    pub fn navigation_diagnostic_local_3d(
        &self,
        from: EntityId,
        to: EntityId,
        latitudes_ndeg: [i64; 2],
        departure_ms: i64,
        acceleration_mm_s2: i64,
        sample_step_ms: i64,
    ) -> Result<crate::Local3dDiagnostic, SpaceError> {
        let (from, to) = ((from, self.kind_of(from)), (to, self.kind_of(to)));
        self.log
            .state()
            .space
            .local_3d_template(
                from,
                to,
                latitudes_ndeg,
                departure_ms,
                acceleration_mm_s2,
                sample_step_ms,
            )
            .map(|template| template.build())
    }

    /// Native XYZ route for an isolated local calibration, never a live flight.
    #[cfg(feature = "local-3d-experiment")]
    #[allow(clippy::too_many_arguments)]
    pub fn navigation_diagnostic_native_3d(
        &self,
        from: EntityId,
        to: EntityId,
        latitudes_ndeg: [i64; 2],
        departure_ms: i64,
        acceleration_mm_s2: i64,
        sample_step_ms: i64,
        waypoint_offset_deg: f64,
        initial_heading_deg: f64,
        angular_velocity_limit_deg_s: f64,
        angular_acceleration_limit_deg_s2: f64,
    ) -> Result<crate::Native3dDiagnostic, SpaceError> {
        let (from, to) = ((from, self.kind_of(from)), (to, self.kind_of(to)));
        self.log.state().space.native_3d_route(
            from,
            to,
            latitudes_ndeg,
            departure_ms,
            acceleration_mm_s2,
            sample_step_ms,
            waypoint_offset_deg,
            initial_heading_deg,
            angular_velocity_limit_deg_s,
            angular_acceleration_limit_deg_s2,
        )
    }

    /// Sweep-only XYZ diagnostic: exact contour clearance and a shared D3 vector.
    #[cfg(feature = "local-3d-experiment")]
    #[allow(clippy::too_many_arguments)]
    pub fn navigation_diagnostic_native_3d_with_clearance(
        &self,
        from: EntityId,
        to: EntityId,
        latitudes_ndeg: [i64; 2],
        departure_ms: i64,
        acceleration_mm_s2: i64,
        sample_step_ms: i64,
        waypoint_offset_deg: f64,
        initial_heading_deg: f64,
        angular_velocity_limit_deg_s: f64,
        angular_acceleration_limit_deg_s2: f64,
        clearance_percent: i128,
        departure_transition_direction_xyz_body_fixed: Option<[f64; 3]>,
    ) -> Result<crate::Native3dDiagnostic, SpaceError> {
        let (from, to) = ((from, self.kind_of(from)), (to, self.kind_of(to)));
        self.log.state().space.native_3d_route_with_clearance(
            from,
            to,
            latitudes_ndeg,
            departure_ms,
            acceleration_mm_s2,
            sample_step_ms,
            waypoint_offset_deg,
            initial_heading_deg,
            angular_velocity_limit_deg_s,
            angular_acceleration_limit_deg_s2,
            clearance_percent,
            departure_transition_direction_xyz_body_fixed,
            false,
            None,
            crate::D4Timing::LocalCaps,
            None,
        )
    }

    /// Corrected D4 diagnostic using contour-constrained geometry and a curvature-limited speed plan.
    #[cfg(feature = "local-3d-experiment")]
    #[allow(clippy::too_many_arguments)]
    pub fn navigation_diagnostic_native_3d_corrected_with_clearance(
        &self,
        from: EntityId,
        to: EntityId,
        latitudes_ndeg: [i64; 2],
        departure_ms: i64,
        acceleration_mm_s2: i64,
        sample_step_ms: i64,
        waypoint_offset_deg: f64,
        initial_heading_deg: f64,
        angular_velocity_limit_deg_s: f64,
        angular_acceleration_limit_deg_s2: f64,
        clearance_percent: i128,
        departure_transition_direction_xyz_body_fixed: Option<[f64; 3]>,
    ) -> Result<crate::Native3dDiagnostic, SpaceError> {
        let (from, to) = ((from, self.kind_of(from)), (to, self.kind_of(to)));
        self.log.state().space.native_3d_route_with_clearance(
            from,
            to,
            latitudes_ndeg,
            departure_ms,
            acceleration_mm_s2,
            sample_step_ms,
            waypoint_offset_deg,
            initial_heading_deg,
            angular_velocity_limit_deg_s,
            angular_acceleration_limit_deg_s2,
            clearance_percent,
            departure_transition_direction_xyz_body_fixed,
            true,
            None,
            crate::D4Timing::LocalCaps,
            None,
        )
    }

    /// Jerk-bounded D4 diagnostic using the same native XYZ route and D1-D3 setup.
    #[cfg(feature = "local-3d-experiment")]
    #[allow(clippy::too_many_arguments)]
    pub fn navigation_diagnostic_native_3d_jerk_limited_with_clearance(
        &self,
        from: EntityId,
        to: EntityId,
        latitudes_ndeg: [i64; 2],
        departure_ms: i64,
        acceleration_mm_s2: i64,
        sample_step_ms: i64,
        waypoint_offset_deg: f64,
        initial_heading_deg: f64,
        angular_velocity_limit_deg_s: f64,
        angular_acceleration_limit_deg_s2: f64,
        clearance_percent: i128,
        departure_transition_direction_xyz_body_fixed: Option<[f64; 3]>,
        jerk_limit_m_s3: f64,
        d4_timing: crate::D4Timing,
        terminal: Option<crate::TerminalApproach>,
    ) -> Result<crate::Native3dDiagnostic, SpaceError> {
        let (from, to) = ((from, self.kind_of(from)), (to, self.kind_of(to)));
        self.log.state().space.native_3d_route_with_clearance(
            from,
            to,
            latitudes_ndeg,
            departure_ms,
            acceleration_mm_s2,
            sample_step_ms,
            waypoint_offset_deg,
            initial_heading_deg,
            angular_velocity_limit_deg_s,
            angular_acceleration_limit_deg_s2,
            clearance_percent,
            departure_transition_direction_xyz_body_fixed,
            true,
            Some(jerk_limit_m_s3),
            d4_timing,
            terminal,
        )
    }

    /// Local read-only trace, accepted only when a fresh reconstruction matches every flown leg.
    /// The caller decides whether local diagnostic output is enabled; this query writes no fact.
    pub fn pilot_route_decisions(
        &self,
        character: EntityId,
        time_ms: i64,
    ) -> Option<Vec<crate::NavigationRouteDecision>> {
        let vessel = self.viewing_vessel(character)?;
        let state = self.log.state();
        let progress = state
            .flight
            .progress(vessel, time_ms, &state.around_flight())
            .ok()??;
        let acceleration = progress.acceleration_mm_s2?;
        let step = (progress.arrival_ms - progress.departure_ms).max(1);
        let diagnostic = state
            .space
            .diagnostic_route(
                (progress.origin, self.kind_of(progress.origin)),
                (progress.destination, self.kind_of(progress.destination)),
                progress.departure_ms,
                acceleration,
                step,
            )
            .ok()?;
        if diagnostic.duration_ms != progress.arrival_ms - progress.departure_ms
            || diagnostic.segments.len() != progress.legs.len()
        {
            return None;
        }
        for (calculated, flown) in diagnostic.segments.iter().zip(&progress.legs) {
            if calculated.start_ms != flown.start_ms - progress.departure_ms
                || calculated.end_ms != flown.end_ms - progress.departure_ms
                || calculated.position_x_mm != flown.position_mm.0
                || calculated.position_y_mm != flown.position_mm.1
                || calculated.velocity_x_um_s != flown.velocity_um_s.0
                || calculated.velocity_y_um_s != flown.velocity_um_s.1
                || calculated.thrust_x_nm_s2 != flown.thrust_nm_s2.0
                || calculated.thrust_y_nm_s2 != flown.thrust_nm_s2.1
            {
                return None;
            }
        }
        Some(diagnostic.route_decisions)
    }

    /// Test support: bodies consulted by the space queries and checks (PO-T05).
    #[cfg(feature = "test-support")]
    pub fn space_consulted(&self) -> usize {
        self.log.state().space.consulted()
    }

    /// Query: the value of a property for a vessel, computed on its installed components. It
    /// writes no fact (specs/noyau/cargaison.md, section 3.3).
    pub fn vessel_property(&self, vessel: EntityId, property: &str) -> Result<i64, CargoError> {
        self.log.state().cargo.vessel_property(vessel, property)
    }

    /// Query: where a vessel stands. This query and those below write no fact
    /// (specs/noyau/vol-et-carburant.md, section 3.8).
    pub fn vessel_state(&self, vessel: EntityId) -> Result<VesselState, FlightError> {
        let state = self.log.state();
        state.flight.state(vessel, &state.around_flight())
    }

    /// Query: the destination programmed in the system of a vessel, until it arrives.
    pub fn programmed_destination(
        &self,
        vessel: EntityId,
    ) -> Result<Option<EntityId>, FlightError> {
        let state = self.log.state();
        state.flight.destination(vessel, &state.around_flight())
    }

    /// Query: the fuel on board at a time of the current state of a vessel, in the unit of
    /// the tanks.
    pub fn fuel_on_board(&self, vessel: EntityId, time_ms: i64) -> Result<i64, FlightError> {
        let state = self.log.state();
        state.flight.fuel(vessel, time_ms, &state.around_flight())
    }

    /// Query: where a vessel stands in the common plane at a time of its current state.
    pub fn vessel_position(
        &self,
        vessel: EntityId,
        time_ms: i64,
    ) -> Result<OrbitalPoint, FlightError> {
        let state = self.log.state();
        state
            .flight
            .position(vessel, time_ms, &state.around_flight())
    }

    /// Query: the progress of the flight of a vessel at a time of its current state; `None`
    /// when it flies none (specs/noyau/carte-vaisseaux-en-mouvement.md, section 3.1).
    pub fn flight_progress(
        &self,
        vessel: EntityId,
        time_ms: i64,
    ) -> Result<Option<FlightProgress>, FlightError> {
        let state = self.log.state();
        state
            .flight
            .progress(vessel, time_ms, &state.around_flight())
    }

    /// Query: the distress calls under way, by vessel
    /// (specs/noyau/appels-de-detresse.md, section 3.5).
    pub fn distress_calls(&self) -> Vec<DistressCall> {
        self.log.state().distress.calls().collect()
    }

    /// Query: the balance of a holder, in thousandths of a credit; `None` without an account.
    pub fn credit_balance(&self, holder: EntityId) -> Option<i64> {
        self.log.state().credit.balance(holder)
    }

    /// The organization that controls a station, if its authority is a known organization:
    /// the one whose deposit rate applies to the offers published there.
    pub fn station_organization(&self, station: EntityId) -> Option<EntityId> {
        let state = self.log.state();
        state
            .population
            .authority(station)
            .and_then(|name| state.population.organization_id(name))
    }

    /// Query: what a holder can spend, its balance less the deposits blocked on accepted
    /// parts, in thousandths of a credit; `None` without an account.
    pub fn credit_available(&self, holder: EntityId) -> Option<i64> {
        self.log.state().credit.available(holder)
    }

    /// Query: the own balance of a character and what it can spend, both in thousandths of a
    /// credit (specs/noyau/vue-du-solde.md). It writes no fact.
    pub fn balance_view(&self, character: EntityId) -> Result<(i64, i64), QueryRefusal> {
        match (
            self.credit_balance(character),
            self.credit_available(character),
        ) {
            (Some(balance), Some(available)) => Ok((balance, available)),
            _ => Err(QueryRefusal::NoAccount),
        }
    }

    /// Query: owner (character or organisation) of a registered vessel.
    pub fn vessel_owner(&self, vessel: EntityId) -> Option<EntityId> {
        self.log.state().rescue.owner_of(vessel)
    }

    /// Query: what is still open in a divisible offer (contracting spec, section 3.1).
    pub fn delivery_remainder(&self, offer: EntityId) -> i64 {
        self.log.state().delivery.remainder(offer)
    }

    /// Query: the deposit, beneficiary and due date of a contract carved out of an offer.
    pub fn delivery_part(&self, part: EntityId) -> Option<crate::delivery::Part> {
        self.log.state().delivery.part(part)
    }

    /// Query: what a holder owes, in the order of the bills.
    pub fn debts(&self, debtor: EntityId) -> &[Debt] {
        self.log.state().credit.debts(debtor)
    }

    /// Query: how much of a good `buyer` can pay at the price `seller` displays.
    pub fn affordable_quantity(
        &self,
        buyer: EntityId,
        seller: EntityId,
        good: i64,
    ) -> Result<i64, CreditError> {
        let state = self.log.state();
        state
            .credit
            .affordable_quantity(buyer, seller, good, &state.market)
    }

    /// Query: a declared cargo container.
    pub fn cargo_container(&self, container: EntityId) -> Option<&CargoContainer> {
        self.log.state().cargo.container(container)
    }

    /// Query: every declared cargo container, by ascending identifier.
    pub fn container_ids(&self) -> impl Iterator<Item = EntityId> {
        self.log.state().cargo.container_ids()
    }

    /// Query: the state of the ramp of a vessel (0 closed, 1 opening, 2 open, 3 closing).
    pub fn ramp_state(&self, vessel: EntityId) -> i64 {
        self.log.state().cargo.ramp_state(vessel)
    }

    /// Query: the running handling tasks, by ascending identifier.
    pub fn handling_tasks(&self) -> Vec<(i64, crate::cargo::HandlingTask)> {
        self.log
            .state()
            .cargo
            .handling_tasks()
            .iter()
            .map(|(id, task)| (*id, *task))
            .collect()
    }

    /// Query: whether a container placed aboard is locked.
    pub fn container_locked(&self, container: EntityId) -> bool {
        self.log.state().cargo.is_locked(container)
    }

    /// Query: the hold slot a container occupies aboard.
    pub fn container_slot(&self, container: EntityId) -> Option<i64> {
        self.log.state().cargo.slot_of(container)
    }

    /// Query: the exoskeletons installed on a vessel.
    pub fn exoskeletons(&self, vessel: EntityId) -> Vec<EntityId> {
        self.log.state().cargo.exoskeletons(vessel)
    }

    /// Query: the randomness root of the world.
    pub fn random_seed(&self) -> u64 {
        self.log.seed()
    }

    /// Query: the quantity of a good inscribed as destroyed.
    pub fn destroyed_quantity(&self, good: i64) -> i64 {
        self.log.state().cargo.destroyed(good)
    }

    /// Adds an exoskeleton to a vessel, outside the fact log. Test support only: the parts
    /// of a vessel are fixed at its registration, which a scenario cannot redo.
    #[cfg(feature = "test-support")]
    pub fn add_exoskeleton_for_test(&mut self, vessel: EntityId, part: EntityId) {
        let model = self
            .log
            .state()
            .cargo
            .handling()
            .map(|h| h.exoskeleton.clone())
            .unwrap_or_default();
        self.log
            .state_mut()
            .cargo
            .install_part_for_test(vessel, part, &model);
    }

    /// Removes the exoskeletons of a vessel, outside the fact log. Test support only.
    #[cfg(feature = "test-support")]
    pub fn remove_exoskeletons_for_test(&mut self, vessel: EntityId) {
        let model = self
            .log
            .state()
            .cargo
            .handling()
            .map(|h| h.exoskeleton.clone())
            .unwrap_or_default();
        self.log
            .state_mut()
            .cargo
            .remove_parts_for_test(vessel, &model);
    }

    /// Query: the handling convention of the catalogue, once defined.
    pub fn handling_convention(&self) -> Option<&crate::cargo::HandlingConvention> {
        self.log.state().cargo.handling()
    }

    /// Query: the standard container format, once defined.
    pub fn container_format(&self) -> Option<&crate::cargo::ContainerFormat> {
        self.log.state().cargo.format()
    }

    /// Query: the stock of `good` held by `station`, zero when it has no line for it.
    pub fn station_stock(&self, station: EntityId, good: i64) -> i64 {
        let station = i64::try_from(station.0).unwrap_or(i64::MAX);
        self.market()
            .line(station, good)
            .map_or(0, |line| line.stock)
    }

    /// Query: the containers a component carries, by ascending identifier.
    pub fn containers_in(&self, hold: EntityId) -> impl Iterator<Item = EntityId> {
        self.log.state().cargo.containers_in(hold)
    }

    /// Entries of `logbook`, in recording order. A query: it writes no fact.
    /// The logbook is a view of the fact log.
    pub fn logbook_entries(&self, logbook: EntityId) -> impl Iterator<Item = &Fact> {
        self.log
            .state()
            .entries_of(logbook)
            .iter()
            .map(|key| self.log.indexed(*key))
    }
}

/// World time of a tick, in milliseconds.
const WORLD_TICK_MS: u64 = TickDuration::REGION_DEFAULT_MS;

/// The officers who walk in a port as long as nothing happens.
const PATROL: usize = 2;

/// Identifiers of the officers drawn from the inhabitants, below those of the quests.
const DRAWN_OFFICERS: u64 = 1 << 49;

/// Handles of these officers in their station, above those of its other characters.
const DRAWN_OFFICER_HANDLES: usize = 1_000;

/// A fact of the port police about a character.
fn police_fact(
    name: &str,
    station: EntityId,
    target: EntityId,
    fields: &[(&str, i64)],
) -> crate::rule::DeclaredFact {
    let id = |id: EntityId| i64::try_from(id.0).unwrap_or(i64::MAX);
    crate::rule::DeclaredFact {
        fact: crate::rule::TypeRef {
            name: name.into(),
            version: 1,
        },
        fields: [("station", id(station)), ("target", id(target))]
            .iter()
            .chain(fields)
            .map(|(name, value)| ((*name).into(), *value))
            .collect(),
    }
}

/// The bill of what a character pays to the police of a station.
fn police_bill(station: EntityId, target: EntityId, amount: i64) -> crate::rule::DeclaredFact {
    let id = |id: EntityId| i64::try_from(id.0).unwrap_or(i64::MAX);
    crate::rule::DeclaredFact {
        fact: crate::rule::TypeRef {
            name: crate::credit::BILL_ISSUED.into(),
            version: 1,
        },
        fields: [
            ("debtor".into(), id(target)),
            ("creditor".into(), id(station)),
            ("amount".into(), amount),
        ]
        .into_iter()
        .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    fn reason_defined(id: &str, reason: &str) -> FactPayload {
        reason_with(id, reason, false)
    }

    fn reason_with(id: &str, reason: &str, genesis_admitted: bool) -> FactPayload {
        FactPayload::WorldCreationReasonDefined {
            creation_reason: id.to_string(),
            designation: id.to_string(),
            genesis_admitted,
            reason: reason.to_string(),
        }
    }

    fn character_with(reason: &str) -> FactPayload {
        FactPayload::CharacterCreationCompleted {
            character: EntityId(1),
            name: "Name".to_string(),
            place: EntityId(2),
            reason: reason.to_string(),
        }
    }

    #[test]
    fn genesis_accepts_a_bootstrap_reason() {
        let k = Kernel::from_genesis(
            "r1",
            vec![reason_defined(BOOTSTRAP_REASON, BOOTSTRAP_REASON)],
        )
        .unwrap();
        assert_eq!(k.fact_log().iter().count(), 1);
    }

    #[test]
    fn genesis_refuses_a_reason_other_than_bootstrap() {
        let r = Kernel::from_genesis("r1", vec![reason_defined("x", "x")]);
        assert_eq!(
            r.unwrap_err(),
            GenesisError::ReasonNotBootstrap { index: 0 }
        );
    }

    #[test]
    fn genesis_refuses_a_fact_that_is_neither_definition_nor_creation() {
        let fact = FactPayload::VesselDepartureOccurred {
            vessel: EntityId(1),
            base: String::from("b"),
        };
        let r = Kernel::from_genesis("r1", vec![fact]);
        assert_eq!(r.unwrap_err(), GenesisError::NotAGenesisFact { index: 0 });
    }

    #[test]
    fn genesis_refuses_a_non_empty_log() {
        let mut k = Kernel::new("r1");
        k.apply_genesis(vec![reason_defined(BOOTSTRAP_REASON, BOOTSTRAP_REASON)])
            .unwrap();
        let r = k.apply_genesis(vec![]);
        assert_eq!(r.unwrap_err(), GenesisError::LogNotEmpty);
    }

    #[test]
    fn genesis_goes_through_the_validators() {
        let r = Kernel::from_genesis(
            "r1",
            vec![
                reason_defined(BOOTSTRAP_REASON, BOOTSTRAP_REASON),
                reason_with("x", BOOTSTRAP_REASON, true),
                character_with("x"),
            ],
        );
        assert!(matches!(r, Err(GenesisError::Creation { index: 2, .. })));
    }

    #[test]
    fn genesis_refuses_a_reason_the_catalogue_does_not_admit() {
        let r = Kernel::from_genesis(
            "r1",
            vec![
                reason_defined(BOOTSTRAP_REASON, BOOTSTRAP_REASON),
                reason_with("fresh", BOOTSTRAP_REASON, false),
                character_with("fresh"),
            ],
        );
        assert_eq!(r.unwrap_err(), GenesisError::ReasonNotAdmitted { index: 2 });
    }

    #[test]
    fn genesis_refuses_the_bootstrap_reason_on_a_creation_fact() {
        let r = Kernel::from_genesis(
            "r1",
            vec![
                reason_defined(BOOTSTRAP_REASON, BOOTSTRAP_REASON),
                character_with(BOOTSTRAP_REASON),
            ],
        );
        assert_eq!(r.unwrap_err(), GenesisError::ReasonNotAdmitted { index: 1 });
    }

    #[test]
    fn genesis_refuses_an_undefined_reason() {
        let r = Kernel::from_genesis("r1", vec![character_with("nowhere")]);
        assert_eq!(r.unwrap_err(), GenesisError::ReasonNotAdmitted { index: 0 });
    }
}
