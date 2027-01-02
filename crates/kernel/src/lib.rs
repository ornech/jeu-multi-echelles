//! Deterministic simulation kernel (`no_std`, `alloc` only). Layout and boundaries:
//! `specs/noyau/structure-du-depot.md`.
//!
//! Actors emit intentions; the kernel validates them and writes facts to the
//! fact log. A companion robot reacts to facts by its protocol (data) (`.claude/rules/noyau.md`). No clock, no global randomness: the
//! caller provides the tick.

#![no_std]

extern crate alloc;
#[cfg(any(feature = "local-3d-experiment", test))]
extern crate std;

mod canonical;
mod cargo;
mod catalog;
mod commerce;
mod contact;
mod creation;
mod credit;
mod crew_guest;
mod crew_health;
mod crew_order;
mod customs;
mod delivery;
mod demography;
mod distress;
mod door_maintenance;
mod entity;
mod entry;
mod fact;
mod fact_log;
mod flight;
mod incident;
mod industry;
mod intent;
mod interception;
mod journal;
mod kernel;
mod kernel_snapshot;
mod ledger;
mod live;
#[cfg(feature = "local-3d-experiment")]
#[allow(clippy::float_arithmetic)] // Opt-in XYZ diagnostics require trigonometric vector math.
mod local_3d;
mod market;
mod mine;
#[cfg(feature = "local-3d-experiment")]
#[allow(clippy::float_arithmetic, clippy::too_many_arguments)]
// Opt-in XYZ route math and explicit diagnostic inputs.
mod native_3d;
mod needs;
mod personal_items;
mod pilot;
mod population;
mod port_incident;
mod presence;
mod propulsion;
mod protocol;
mod query;
mod quest;
mod radar;
mod regimes;
mod registry;
mod relation;
mod replay;
mod reputation;
mod rescue;
mod retention;
mod rng;
mod route;
mod routine;
mod rule;
mod shipyard;
mod snapshot;
mod space;
mod speech;
mod supply;
mod time;
mod trajectory;
mod vector;
mod zero_state;

#[cfg(feature = "local-3d-experiment")]
pub use local_3d::{Local3dDiagnostic, Local3dSample};
#[cfg(feature = "local-3d-experiment")]
pub use native_3d::{
    D4Timing, Native3dDiagnostic, Native3dSample, TerminalApproach, TerminalApproachCalibration,
    TerminalApproachObservation, TerminalPhase, TerminalPhaseTracker,
};

pub use canonical::{CanonicalError, Value, to_canonical_bytes, to_value};
pub use cargo::{
    Aggregation, Cargo, CargoContainer, CargoContent, CargoError, ContainerFormat, ContainerLine,
    ContainerPlace, HandlingConvention, HandlingTask,
};
pub use catalog::{BOOTSTRAP_REASON, DefinitionError};
pub use commerce::{BasketLine, Commerce, LineReview, LineVerdict, Reading};
pub use contact::ContactState;
pub use creation::{CreationError, DockError, EntityKind};
pub use credit::{Credit, CreditError, Debt};
pub use crew_guest::GuestPolicy;
pub use crew_order::CrewState;
pub use customs::{CustomsPolicy, SmugglingTerms};
pub use delivery::{
    AutonomousCandidate, AutonomousContractDraft, AutonomousDraftInput, ContractSchedule,
    ContractStatus, DeliveryContract, DeliveryContracts, DeliveryError, GoodTolerance,
    InspectionResult, InspectionState, Manifest, OfferQuote, PROVISIONAL_STATION_PLAN, Part,
    StationPlan,
};
pub use distress::{Distress, DistressCall, DistressError};
pub use door_maintenance::{DoorAction, DoorCondition};
pub use entity::{
    AllocError, BlockAllocator, ComponentTable, EntityError, EntityState, IdBlock, LifecycleError,
    ReasonId, RegionAllocator, RegionEntities, Tombstone, entity_id_from_u128,
};
pub use entry::EntryError;
pub use fact::{
    BreakKind, CheckpointData, Claim, ClaimParams, ClaimValue, ClaimableParam, ClaimableType,
    ComponentSpec, CrewOrderEnd, CrewOrderKind, DaySegment, DeckDoor, DeckPiece, DeckPlan,
    EntityId, EntryContent, ExteriorDoor, Fact, FactKind, FactPayload, HandleDirection,
    MessageParams, ModuleSpec, Owner, Payload, PlaceAnchor, PresetCategory, PresetSystem,
    PropertyValue, ProtocolLine, ProtocolParam, Screen, SegmentPart, SpeechKey, SystemSlot,
    SystemSpec, Workplace,
};
pub use fact_log::{FactLog, FactLogError};
pub use flight::{Flight, FlightError, FlightProgress, ManualThrust, OrbitOrder, VesselState};
pub use incident::{
    IncidentContext, IncidentObservation, IncidentResponse, LocalResponse, assess_injury,
};
pub use industry::{IndustrialProcess, Industry, IndustryError};
pub use intent::{
    CrewCommand, CrewRefusal, DepartureRefusal, Intent, IntentBody, IntentRejection, ManualCommand,
};
pub use interception::{
    AftermathView, Attacker, Damage, Discretion, Encounter, FittingProperties, Fittings,
    InspectionView, InterceptionPolicy, InterceptionView, Interceptions, NavyPolicy, Outcome,
    Territory,
};
pub use journal::{ChainBreak, Hash, JournalHeader, verify_chain, verify_chain_from};
pub use kernel::{
    ArrivalError, GenesisError, Injection, IntentStatus, InvitationView, Kernel, LinkStatus,
    Policies, PortPlayer, Reactions, RefuelView, SubmitError, VesselLink,
};
pub use kernel_snapshot::{
    Deletion, KernelSnapshot, RetentionError, UnstoredFacts, VerifiedSnapshot,
};
pub use ledger::{Ledger, LedgerDirection, LedgerError, LedgerRegistry, Quantity, add_quantities};
pub use market::{Market, MarketError, MarketLine};
pub use mine::{DrillStatus, MineError, MineSpec, MineState};
pub use needs::{Gauges, NeedBand, NeedsPolicy, NeedsView, Rest};
pub use personal_items::{
    ItemCapability, ItemId, ItemLimits, ItemLocation, ItemOffer, ItemTypeId, PersonalItemError,
    PersonalItemInstance, PersonalItemType, PersonalItems, initial_uniform_item,
};
pub use pilot::{
    GroundProfileSnapshot, PilotCircle, PilotContainer, PilotDestination, PilotEstablishment,
    PilotFlight, PilotImage, PilotJump, PilotOrbit, PilotVessel, PilotView, PropulsionEngineView,
    PropulsionLevelView,
};
pub use population::{Cohort, Population, PopulationError};
pub use port_incident::{Gravity, PortPolice, PortPresence, PortSanction, PortShot, PortVictim};
pub use presence::{MoveRefusal, RoomOf, route};
pub use propulsion::{EngineState, Propulsion, PropulsionError, SETPOINT_MAX};
pub use protocol::ParamSource;
pub use query::{
    ActionableSituation, AuthorView, ClaimView, ContentView, CrewMemberView, DockedVesselView,
    EntryView, EquipmentOfferView, LogbookView, MacroscopicCohort, MacroscopicDelivery,
    MacroscopicMarketLine, MacroscopicProjection, NamedEntity, ParamView, PositionView,
    PropertyChange, QueryRefusal, SituationAction, SituationConsequence, SituationConstraint,
    SituationObjective, TradeFactionView, VesselCargoView, VesselCategoryView,
    VesselMarketLineView, VesselModuleView, VesselOfferView, VesselPlanView, VesselPropertyView,
    VesselSystemView, VesselView,
};
pub use quest::{
    Hunt, QuestError, QuestRequest, QuestReward, QuestStage, QuestTemplate, Quests, Smuggled,
};
pub use radar::{Blip, RadarImage};
pub use regimes::{
    Accumulation, AccumulationError, DECAY_TABLE, DECAY_VALUE_MAX, DecayError, DecayState,
    EvaluationCounter, HalfLife,
};
pub use registry::ParamKind;
pub use relation::{RelationError, RelationManifestationView, RelationView, Relations};
pub use replay::Replay;
pub use reputation::{Deed, ReputationPolicy, Tier};
pub use rescue::{Rescue, RescueError};
pub use rng::{
    Context, ContextKind, DrawKey, DrawType, RngError, bounded, chance_ppm, draw, draw_block,
    philox4x64_10, tick_order,
};
pub use route::{DepartureCalibration, GroundKinematicProfile};
pub use routine::RoutineAt;
pub use rule::{
    AdmissionCause, AdmissionError, AdmissionNotice, Condition, DeclaredFact, Emission, Emitter,
    EvalCause, EvalError, EvalSite, Evaluation, Expr, ExprError, FactTypeDefinition, FieldKind,
    Incomplete, Inputs, Parameter, ProducedFact, RuleDefinition, RuleProduction, RuleType,
    Rulebook, SeriesDeclaration, Source, Step, TypeRef, VariableBinding, admit, evaluate, is_name,
    parse_expr,
};
pub use shipyard::{EquipmentOffer, ShipyardError, VesselOffer};
pub use snapshot::{
    AnchoredLoad, ApplyError, PrefixStatus, RegionState, Snapshot, SnapshotError, load_anchored,
    replay, replay_from_snapshot, state_hash, verify_prefix,
};
pub use space::{
    NavigationDiagnostic, NavigationDiagnosticBody, NavigationDiagnosticSample,
    NavigationDiagnosticSegment, NavigationDiagnosticStage, NavigationRouteDecision,
};
pub use space::{OrbitalPoint, SpaceError, TravelEstimate};
pub use speech::{Occasion, SpeechMemory, Utterance};
pub use supply::{Supply, SupplyError};
pub use time::{
    BubbleClock, RegionClock, TickDuration, TimeError, WorldTime, real_to_world_ms, region_tick,
};
pub use trajectory::FlightLeg;
pub use zero_state::{ZeroObjectError, ZeroStateError, is_zero_state_declaration};
