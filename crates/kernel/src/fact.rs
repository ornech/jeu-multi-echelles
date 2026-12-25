//! Facts: the subset of the envelope needed so far
//! (`schemas/facts/envelope.schema.json`).

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use serde::de::{self, Deserializer, EnumAccess, Error as _, VariantAccess, Visitor};
use serde::{Deserialize, Serialize};

use crate::canonical::{self, CanonicalError};
use crate::cargo::Aggregation;
use crate::journal::Hash;
use crate::ledger::LedgerDirection;
use crate::personal_items::{ItemCapability, ItemId, ItemLocation, ItemTypeId};
use crate::protocol::ParamSource;
use crate::registry::ParamKind;
use crate::rule::{DeclaredFact, FactTypeDefinition, RuleDefinition};

/// Entity identifier: 64-bit unsigned integer (`specs/noyau/entites.md`, EN-E01).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EntityId(pub u64);

/// Message parameters by name. A `BTreeMap`, never a hashed map: iteration
/// order is deterministic (`docs/decisions/2026-11-21-noyau-no-std.md`, D2).
pub type MessageParams = BTreeMap<String, String>;

/// Envelope `kind` of a fact. Only the kinds written so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactKind {
    World,
    /// Facts of the machinery itself (checkpoints), not of the world.
    System,
}

impl FactKind {
    /// Value of the `kind` field of the envelope.
    pub fn as_str(self) -> &'static str {
        match self {
            FactKind::World => "world",
            FactKind::System => "system",
        }
    }
}

/// Owner of a vessel: a character or an organisation, exactly one of the two
/// (MCD-7). Serialized as `{"character": id}` or `{"organisation": id}`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Owner {
    Character(EntityId),
    Organisation(EntityId),
}

/// A piece of the deck plan a vessel class declares (`vessel.class.defined`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeckPiece {
    /// Piece identifier, unique within the class.
    pub piece: String,
    /// Genre of the piece: `bridge`, `airlock`, `corridor`, `quarters`, `mess`, `module_bay`
    /// or `system_room`.
    pub kind: String,
    /// `[x, y, width, height]` in whole metres, within `DeckPlan::hull`.
    pub rect: [u64; 4],
    /// Category the piece houses, for a system room only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// True only for the room reserved to the player captain, when this class is commandable.
    #[serde(default, skip_serializing_if = "is_false")]
    pub private_to_captain: bool,
}

fn is_false(value: &bool) -> bool {
    !value
}

/// A door between two pieces of a deck plan.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeckDoor {
    /// The two pieces the door joins.
    pub between: [String; 2],
    /// `[x, y, width, height]` in whole metres, within `DeckPlan::hull`.
    pub rect: [u64; 4],
    /// Millimetres walked to cross the door from one piece to the other, the same either way
    /// (`specs/noyau/graphe-de-pont.md`, section 3.2).
    pub cost_mm: u64,
}

/// A door from a piece of a deck plan to the outside of the vessel, through the hull
/// (`specs/noyau/porte-exterieure.md`). No walk goes through it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExteriorDoor {
    /// The piece the door opens from.
    pub piece: String,
    /// `[x, y, width, height]` in whole metres, within `DeckPlan::hull`.
    pub rect: [u64; 4],
}

/// The deck plan a vessel class declares: the hull of the class, its pieces, its doors and its
/// exterior doors.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeckPlan {
    /// `[length, width]` of the hull, in whole metres, from the class dimensions.
    pub hull: [u64; 2],
    pub pieces: Vec<DeckPiece>,
    pub doors: Vec<DeckDoor>,
    /// Omitted when empty, so a plan without one keeps its bytes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exterior_doors: Vec<ExteriorDoor>,
}

/// What sets the length of a segment of the day plan (specs/noyau/routine-de-l-equipage.md,
/// section 3.1): the watch, or what is left of the day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SegmentPart {
    Watch,
    Rest,
}

/// A segment of the day plan, as carried by `crew.routine.defined`: its activity, its length
/// (minutes, or the part it takes) and its place (a room genre, or the workplace when absent).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DaySegment {
    pub activity: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minutes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<SegmentPart>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub genre: Option<String>,
}

/// The rooms where a profession works, in order, as carried by `crew.routine.defined`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Workplace {
    pub profession: String,
    pub rooms: Vec<String>,
}

/// A kind of break out of the room: its activity, the genre of its room and its length in
/// minutes, as carried by `crew.routine.defined` (specs/noyau/routine-de-l-equipage.md, 3.7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BreakKind {
    pub activity: String,
    pub genre: String,
    pub minutes: u64,
}

/// A speech key and the number of its variants, as carried by `crew.speech.defined`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpeechKey {
    pub key: String,
    pub variants: u32,
}

/// The kind of an order of the commander to a crew member
/// (specs/noyau/ordres-a-l-equipage.md, section 3.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CrewOrderKind {
    Work,
    Watch,
    Pause,
    Follow,
    /// Load or unload containers (specs/noyau/mfd-cargo.md, R6).
    Handle,
}

/// The direction of a handling order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HandleDirection {
    Load,
    Unload,
}

/// Why an order ended (specs/noyau/ordres-a-l-equipage.md, section 3.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CrewOrderEnd {
    Done,
    Released,
    Superseded,
    Left,
    /// A handling order that the cargo component refused (specs/noyau/mfd-cargo.md, R7).
    Refused,
    /// A handling order that ended while a task ran (specs/noyau/mfd-cargo.md, R10).
    Cancelled,
}

/// A component of a system, as carried by `vessel.registration.completed`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComponentSpec {
    pub component: EntityId,
    /// Onboard system of the catalogue this component installs.
    pub onboard_system: String,
    /// Initial state: the one of the onboard system.
    pub state: String,
}

/// A system of a vessel, as carried by `vessel.registration.completed`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemSpec {
    pub system: EntityId,
    /// System category (identifier of the catalogue, never a literal of the kernel).
    pub category: String,
    pub components: Vec<ComponentSpec>,
}

/// A module installed aboard a vessel, as carried by `vessel.registration.completed`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleSpec {
    /// The installed module, an entity of its own.
    pub installed_module: EntityId,
    /// Module of the catalogue (a space) this installed module is.
    pub module: String,
    /// Initial state: the one of the module.
    pub state: String,
}

/// A property and the value a definition gives it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PropertyValue {
    pub property: String,
    pub value: i64,
}

/// The screen (MFD) an onboard system or a module gives access to, on site.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Screen {
    /// Screen name, which the client maps to a scene (never a path in the data).
    pub name: String,
    /// Label key of the screen.
    pub designation: String,
}

/// A sort of onboard system offered by a vessel class, with its slots.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SystemSlot {
    pub sort: String,
    /// Category of the sort (identifier of the catalogue, never a literal of the kernel).
    pub category: String,
    pub count: u32,
}

/// An onboard system of a preset, with its quantity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PresetSystem {
    pub onboard_system: String,
    pub quantity: u32,
}

/// The onboard systems a preset cites in one category.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PresetCategory {
    pub category: String,
    pub onboard_systems: Vec<PresetSystem>,
}

/// A parameter of the message a robot records, with where its value comes from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProtocolParam {
    pub name: String,
    pub source: ParamSource,
}

/// One line of the logbook protocol of a robot model version.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProtocolLine {
    pub fact_type: String,
    pub category: String,
    pub message_id: String,
    pub params: Vec<ProtocolParam>,
}

/// A parameter of a claimable fact type, with its nature.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClaimableParam {
    pub name: String,
    pub kind: ParamKind,
}

/// A fact type a character may claim in an entry category.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClaimableType {
    pub fact_type: String,
    pub params: Vec<ClaimableParam>,
}

/// What a character claims in an entry: the type of the fact claimed and its
/// parameters, like the claim of `assertion.learned`. Serialized as
/// `{"type": ..., "params": {...}}`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Claim {
    #[serde(rename = "type")]
    pub claim_type: String,
    pub params: ClaimParams,
}

/// Value of a claim parameter, typed by the schema of the type claimed:
/// an entity identifier (JSON integer) or a text (JSON string). Serialized
/// without a tag (`untagged`): the JSON type itself tells the variant.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ClaimValue {
    Entity(EntityId),
    Text(String),
}

/// Parameters of a claim by name (a `BTreeMap`: deterministic order).
pub type ClaimParams = BTreeMap<String, ClaimValue>;

/// Content of a logbook entry: the robot form or the character form, exactly
/// one of the two (MCD-19). Same model as `Owner`: an enum, so the invalid
/// combinations are not constructible. Serialized flat (`untagged`): the
/// variant is not named, its fields join those of the entry
/// (`message_id` + `params`, or `claim`), as the schema requires.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum EntryContent {
    /// Robot form: identifier of a message with its parameters, never text.
    Robot {
        message_id: String,
        params: MessageParams,
    },
    /// Character form: an assertion.
    Character { claim: Claim },
}

/// Flat wire form of `logbook.entry.recorded`, read before conversion.
/// `serde` cannot combine `flatten` and `deny_unknown_fields` when reading, so
/// the object is read as a plain struct (unknown fields refused) and the two
/// forms are then told apart by hand.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EntryWire {
    logbook: EntityId,
    category: String,
    author: EntityId,
    message_id: Option<String>,
    params: Option<MessageParams>,
    claim: Option<Claim>,
}

impl EntryWire {
    fn into_payload(self) -> Result<FactPayload, &'static str> {
        let content = match (self.message_id, self.params, self.claim) {
            (Some(message_id), Some(params), None) => EntryContent::Robot { message_id, params },
            (None, None, Some(claim)) => EntryContent::Character { claim },
            _ => {
                return Err("an entry has the robot form or the character form, not both nor none");
            }
        };
        Ok(FactPayload::LogbookEntryRecorded {
            logbook: self.logbook,
            category: self.category,
            author: self.author,
            content,
        })
    }
}

/// Types whose shape the kernel defines: no definition declares them again, and no rule
/// handles them.
pub(crate) const OWN_SHAPE_TYPES: &[&str] = &[
    "logbook.entry.recorded",
    "vessel.departure.occurred",
    "place.creation.completed",
    "place.layout.materialized",
    "character.creation.completed",
    "vessel.registration.completed",
    "logbook.creation.completed",
    "robot.creation.completed",
    "vessel.module.defined",
    "vessel.system.defined",
    "vessel.class.defined",
    "vessel.class.property.declared",
    "vessel.preset.defined",
    "robot.model.defined",
    "asteroid.defined",
    "drill.model.defined",
    "mine.model.defined",
    "parts_source.defined",
    "robot.model_version.defined",
    "logbook.entry_category.defined",
    "interface.type.defined",
    "world.creation_reason.defined",
    "ledger.reason.defined",
    "retention.duration.defined",
    "retention.kind.defined",
    "market.good.defined",
    "organization.declared",
    "place.authority.declared",
    "population.category.defined",
    "population.consumption.defined",
    "population.departure.defined",
    "population.weight.defined",
    "population.demography.defined",
    "cohort.declared",
    "cohort.children.declared",
    "cohort.children.left",
    "cohort.demography.applied",
    "cohort.members.moved",
    "cohort.members.entered",
    "cohort.members.left",
    "space.body.defined",
    "place.body.declared",
    "catalog.property.defined",
    "ledger.unit.defined",
    "flight.limit.defined",
    "distress.nature.defined",
    "rescue.response.defined",
    "entity.created",
    "entity.destroyed",
    "region.id_block_assigned",
    "robot.model_version.installed",
    "character.control.assigned",
    "character.initial_affiliation.assigned",
    "vessel.crew.member.assigned",
    "presence.convention.defined",
    "radar.convention.defined",
    "crew.routine.defined",
    "crew.speech.defined",
    "crew.order.accepted",
    "crew.watch.handed_over",
    "crew.order.ended",
    "crew.watch.relief_late",
    "character.room.changed",
    "region.checkpointed",
    "rule.defined",
    "fact_type.defined",
];

/// Where a place stands from the body that carries it
/// (specs/noyau/positions-des-etablissements.md, section 3.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlaceAnchor {
    /// At the centre of the body, as a v1 declaration.
    Centre,
    /// Turns with the body, at a longitude.
    Rotation,
    /// Keeps its direction from the central body of the body: a Lagrange point.
    Alignment,
}

/// Typed payload: one variant per fact type and version.
///
/// Serialized (`untagged`) as the bare payload object of the schema in
/// `schemas/facts/`: the fact type and version travel in the envelope, not here.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum FactPayload {
    /// `logbook.entry.recorded` v1.
    ///
    /// The two exclusive forms of the schema (`oneOf`) are the two variants of
    /// `EntryContent`: a payload with both forms, or none, cannot be built.
    LogbookEntryRecorded {
        /// The logbook that receives the entry (not the vessel).
        logbook: EntityId,
        /// Identifier of an entry category (registry in data).
        category: String,
        /// Identity of the author: entity id of the robot or of the character.
        author: EntityId,
        /// Robot form or character form. Flattened: the JSON stays the flat
        /// object of the schema.
        #[serde(flatten)]
        content: EntryContent,
    },
    /// `vessel.departure.occurred` v1: fact of the world, written by the world engine.
    VesselDepartureOccurred {
        vessel: EntityId,
        /// Identifier of the base the vessel left.
        base: String,
    },
    /// `place.creation.completed` v1: creation fact (`CreationFact`).
    PlaceCreationCompleted {
        place: EntityId,
        /// CONTENIR_LIEU (0,1): absent for a place that is not inside another.
        #[serde(skip_serializing_if = "Option::is_none")]
        enclosing_place: Option<EntityId>,
        /// Proper noun of the place (world data, not translated): absent when the
        /// place is unnamed. A vessel's place takes the vessel's name instead.
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        /// Number of docks of an establishment (specs/noyau/attente-et-docks.md): absent
        /// for a place whose docks are not counted.
        #[serde(skip_serializing_if = "Option::is_none")]
        docks: Option<u32>,
        reason: String,
    },
    /// The effective geometry of a place after its first need of detail. The JSON is kept
    /// verbatim so a later generator or module revision cannot change this place.
    PlaceLayoutMaterialized {
        place: EntityId,
        generator_version: String,
        layout_json: String,
    },
    /// `character.creation.completed` v1.
    CharacterCreationCompleted {
        character: EntityId,
        /// Proper noun of the character (world data, not translated; A12): never empty.
        name: String,
        /// SE_TROUVER_PERSONNAGE (1,1).
        place: EntityId,
        reason: String,
    },
    /// `vessel.registration.completed` v1.
    VesselRegistrationCompleted {
        vessel: EntityId,
        owner: Owner,
        vessel_class: String,
        /// CONSTITUER_LIEU (vessel 1,1; place 0,1): an existing place, cited, constituted by no other vessel.
        place: EntityId,
        /// AMARRER: the vessel is created moored here (MCD-8).
        moored_at: EntityId,
        /// Number of the dock it occupies there: absent where the docks are not counted.
        #[serde(skip_serializing_if = "Option::is_none")]
        dock: Option<u32>,
        permanent_identity: String,
        name: String,
        flag: String,
        /// Categories of the class, present ones, in the order of the categories file.
        categories: Vec<String>,
        systems: Vec<SystemSpec>,
        /// Modules (spaces) installed aboard, each occupying a module place.
        modules: Vec<ModuleSpec>,
        reason: String,
    },
    /// `logbook.creation.completed` v1.
    LogbookCreationCompleted {
        logbook: EntityId,
        /// DÉTENIR_DROITS (1,1).
        rights_holder: EntityId,
        /// PLACER_ORIGINAL (1,1).
        original_vessel: EntityId,
        reason: String,
    },
    /// `robot.creation.completed` v1.
    RobotCreationCompleted {
        robot: EntityId,
        /// SERVIR_JOURNAL (1,1).
        logbook: EntityId,
        /// SE_TROUVER_ROBOT (1,1).
        place: EntityId,
        /// ÉQUIPER_ROBOT (1,1): the fact creates the interface port.
        interface_port: EntityId,
        interface_type: String,
        /// Version of the robot model installed at creation (INSTALLER_VERSION).
        model_version: String,
        reason: String,
    },
    /// `vessel.module.defined` v1: definition of a module (a space, catalogue fact).
    VesselModuleDefined {
        module: String,
        designation: String,
        initial_state: String,
        properties: Vec<PropertyValue>,
        /// Screen the module gives access to, on site: absent when it has none.
        #[serde(skip_serializing_if = "Option::is_none")]
        screen: Option<Screen>,
        reason: String,
    },
    /// `vessel.system.defined` v1: definition of an onboard system (catalogue fact).
    VesselSystemDefined {
        onboard_system: String,
        designation: String,
        /// Sort of onboard system (identifier of the catalogue).
        sort: String,
        initial_state: String,
        properties: Vec<PropertyValue>,
        /// Screen the onboard system declares: absent when it has none.
        #[serde(skip_serializing_if = "Option::is_none")]
        screen: Option<Screen>,
        reason: String,
    },
    /// `propulsion.engine.defined` v1: a propulsion engine definition.
    PropulsionEngineDefined {
        engine: String,
        designation: String,
        reason: String,
    },
    /// `propulsion.level.defined` v1: a named normalized setpoint.
    PropulsionLevelDefined {
        engine: String,
        level: String,
        order: u32,
        setpoint: i64,
        reason: String,
    },
    /// `propulsion.group.defined` v1: a propulsion group definition.
    PropulsionGroupDefined {
        group: String,
        designation: String,
        reason: String,
    },
    /// `propulsion.group_level.defined` v1: a named group setpoint.
    PropulsionGroupLevelDefined {
        group: String,
        level: String,
        order: u32,
        setpoint: i64,
        reason: String,
    },
    /// `propulsion.group_member.defined` v1: an engine in a group.
    PropulsionGroupMemberDefined {
        group: String,
        engine: String,
        reason: String,
    },
    /// `vessel.class.defined` v1: a vessel class, its present categories, the sorts it
    /// offers with their slots, its module places, and its deck plan.
    VesselClassDefined {
        vessel_class: String,
        designation: String,
        categories: Vec<String>,
        slots: Vec<SystemSlot>,
        module_places: u32,
        plan: DeckPlan,
        /// Whether its vessels can occupy a dock (specs/noyau/attente-et-docks.md): absent
        /// for a class defined before the docks were counted, which can.
        #[serde(skip_serializing_if = "Option::is_none")]
        dockable: Option<bool>,
        reason: String,
    },
    /// `vessel.class.property.declared` v1: the value a vessel class gives to a property.
    VesselClassPropertyDeclared {
        vessel_class: String,
        property: String,
        value: i64,
        reason: String,
    },
    /// `vessel.preset.defined` v1: a starting configuration of a vessel class.
    VesselPresetDefined {
        vessel_preset: String,
        vessel_class: String,
        designation: String,
        /// Onboard systems, grouped by category.
        systems: Vec<PresetCategory>,
        modules: Vec<String>,
        reason: String,
    },
    /// `asteroid.defined` v1.
    AsteroidDefined {
        asteroid: String,
        designation: String,
        spectral_class: String,
        reserve_g: u64,
        reason: String,
    },
    /// `drill.model.defined` v1.
    DrillModelDefined {
        drill_model: String,
        designation: String,
        yield_g_per_h: u64,
        base_mtbf_ms: u64,
        reliability_factor: u64,
        repair_ms: u64,
        parts_per_repair: u64,
        reason: String,
    },
    /// `mine.model.defined` v1.
    MineModelDefined {
        mine_model: String,
        designation: String,
        drill_model: String,
        stock_days: u64,
        reason: String,
    },
    /// `parts_source.defined` v1.
    PartsSourceDefined {
        parts_source: String,
        designation: String,
        initial_lots: u64,
        reason: String,
    },
    /// `robot.model.defined` v1.
    RobotModelDefined {
        robot_model: String,
        designation: String,
        reason: String,
    },
    /// `robot.model_version.defined` v1: a version with all its protocol.
    RobotModelVersionDefined {
        robot_model: String,
        model_version: String,
        version_number: u32,
        protocol: Vec<ProtocolLine>,
        reason: String,
    },
    /// `logbook.entry_category.defined` v1: a category with its claimable types.
    LogbookEntryCategoryDefined {
        category: String,
        designation: String,
        claimable: Vec<ClaimableType>,
        reason: String,
    },
    /// `interface.type.defined` v1.
    InterfaceTypeDefined {
        interface_type: String,
        designation: String,
        reason: String,
    },
    /// `world.creation_reason.defined` v1: `creation_reason` is the reason
    /// defined; `reason` is the reason of this fact (the bootstrap one).
    WorldCreationReasonDefined {
        creation_reason: String,
        designation: String,
        /// Whether facts submitted at genesis may carry this reason.
        genesis_admitted: bool,
        reason: String,
    },
    /// `retention.duration.defined` v1: the world time ordinary facts are kept.
    RetentionDurationDefined { duration_ms: i64, reason: String },
    /// `retention.kind.defined` v1: a sort of facts kept for good, a fact type and, if given,
    /// the ledger reason it is restricted to.
    RetentionKindDefined {
        fact_type: String,
        ledger_reason: Option<String>,
        reason: String,
    },
    /// `ledger.reason.defined` v1: `ledger_reason` is the reason of creation or
    /// destruction of quantities; `reason` is the creation reason of this fact.
    LedgerReasonDefined {
        ledger_reason: String,
        designation: String,
        direction: LedgerDirection,
        reason: String,
    },
    /// `ledger.unit.defined` v1: a unit the ledger counts, with its display scale.
    LedgerUnitDefined {
        unit: String,
        designation: String,
        decimals: i64,
        reason: String,
    },
    /// `flight.limit.defined` v1: the largest acceleration of a vessel, in mm/s^2.
    FlightLimitDefined {
        max_acceleration: i64,
        reason: String,
    },
    /// `flight.convention.defined` v1, v2 with the acceleration cap: the identifiers of the
    /// catalogue the flight component reads, so that none is written in the code.
    FlightConventionDefined {
        unit: String,
        initial_reason: String,
        refuel_reason: String,
        burn_reason: String,
        fuel_flow_property: String,
        tank_capacity_property: String,
        container_capacity_property: String,
        /// v2: the property whose aggregated value caps the acceleration of a vessel (PL-I1).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        acceleration_cap_property: Option<String>,
        reason: String,
    },
    /// `credit.convention.defined` v1: the unit of the accounts and the reason that opens them,
    /// so that the credit component names no identifier of the catalogue.
    CreditConventionDefined {
        unit: String,
        opening_reason: String,
        reason: String,
    },
    /// `cargo.container.format.defined` v1: the standard container, bounded in `unit` by `capacity`
    /// and prepared in `preparation` ticks.
    CargoContainerFormatDefined {
        capacity: i64,
        unit: String,
        preparation: i64,
        reason: String,
    },
    /// `handling.convention.defined` v1: the exoskeleton model, the ramp travel and handling task
    /// durations (ticks) and the damage of an unsecured departure (per thousand).
    HandlingConventionDefined {
        exoskeleton: String,
        ramp_travel: i64,
        task_duration: i64,
        damage_probability: i64,
        damage_fraction: i64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        crew_travel: Option<i64>,
        reason: String,
    },
    /// `cargo.convention.defined` v1: the two properties that bound a hold.
    CargoConventionDefined {
        slots_property: String,
        capacity_property: String,
        reason: String,
    },
    /// `population.convention.defined` v1: the reason that creates a declared headcount.
    PopulationConventionDefined {
        initial_reason: String,
        reason: String,
    },
    /// `distress.nature.defined` v1: `code` is what distress facts carry.
    DistressNatureDefined {
        nature: String,
        code: i64,
        designation: String,
        transponder_code: i64,
        reason: String,
    },
    /// `rescue.response.defined` v1: what a rescue service does about a nature, by its code.
    RescueResponseDefined {
        nature: i64,
        response: i64,
        reason: String,
    },
    /// `market.good.defined` v1: `good` is the class code market facts carry.
    MarketGoodDefined {
        good: i64,
        designation: String,
        unit: String,
        /// Freight paid per kilogram carried, in thousandths of a credit.
        freight_tariff: i64,
        reason: String,
    },
    /// `organization.declared` v1.
    OrganizationDeclared {
        organization: EntityId,
        /// Identifier without spaces, never a displayed string (A12).
        name: String,
        organization_type: String,
    },
    /// `place.authority.declared` v1: the organization in power at a place.
    PlaceAuthorityDeclared {
        place: EntityId,
        organization: String,
    },
    /// `population.category.defined` v1: `category` is the class code facts carry.
    PopulationCategoryDefined {
        category: i64,
        designation: String,
        organization: String,
        reason: String,
    },
    /// `population.consumption.defined` v1: what 1 000 residents of a category consume of a
    /// good per period.
    PopulationConsumptionDefined {
        category: i64,
        good: i64,
        per_thousand: i64,
        period_ms: i64,
        reason: String,
    },
    /// `population.departure.defined` v1: when the residents of a category leave, thresholds
    /// and shares per mille.
    PopulationDepartureDefined {
        category: i64,
        rank: i64,
        unrest_threshold: i64,
        departure_threshold: i64,
        departure_rate: i64,
        contagion: i64,
        departure_reason: String,
        reason: String,
    },
    /// `population.weight.defined` v1: how much a good weighs in the deprivation of a
    /// category.
    PopulationWeightDefined {
        category: i64,
        good: i64,
        weight: i64,
        reason: String,
    },
    /// `population.demography.defined` v1: births and deaths per thousand and per year,
    /// length of childhood, and shares per mille.
    PopulationDemographyDefined {
        category: i64,
        birth_rate: i64,
        death_rate: i64,
        childhood_years: i64,
        child_consumption: i64,
        birth_crisis_threshold: i64,
        recoverable_share: i64,
        catch_up_rate: i64,
        birth_reason: String,
        death_reason: String,
        reason: String,
    },
    /// `space.body.defined` v1: a central body, or a body on a circular orbit around another
    /// one. The four orbit fields are all present or all absent. v2 adds the rotation of the
    /// body, both fields present (specs/noyau/positions-des-etablissements.md, section 3.2);
    /// v3 its gravitational parameter (specs/noyau/mise-en-orbite.md).
    SpaceBodyDefined {
        body: String,
        designation: String,
        /// Mean radius of the body, in metres.
        mean_radius_m: i64,
        #[serde(skip_serializing_if = "Option::is_none")]
        central_body: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        orbit_radius_m: Option<i64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        mean_motion_ndeg_per_day: Option<i64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        initial_phase_ndeg: Option<i64>,
        /// Angle of the prime meridian in the common plane at the world time 0 (v2).
        #[serde(skip_serializing_if = "Option::is_none")]
        rotation_initial_ndeg: Option<i64>,
        /// Rotation of the body on itself, in nanodegrees per world day (v2); negative when it
        /// turns backwards (v3).
        #[serde(skip_serializing_if = "Option::is_none")]
        rotation_ndeg_per_day: Option<i64>,
        /// Gravitational parameter, in millionths of a cubic kilometre per second squared (v3):
        /// what makes the body one a vessel can orbit (specs/noyau/mise-en-orbite.md).
        #[serde(skip_serializing_if = "Option::is_none")]
        gm_micro_km3_s2: Option<i64>,
        reason: String,
    },
    /// `place.body.declared` v1: the body that carries a place, at its centre. v2 adds where
    /// the place stands from the body, the three fields present
    /// (specs/noyau/positions-des-etablissements.md, section 3.3).
    PlaceBodyDeclared {
        place: EntityId,
        body: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        anchor: Option<PlaceAnchor>,
        /// From the centre of the body, in metres (v2).
        #[serde(skip_serializing_if = "Option::is_none")]
        distance_m: Option<i64>,
        /// The longitude for `rotation`; for `alignment`, from the direction that goes from the
        /// central body to the body (v2).
        #[serde(skip_serializing_if = "Option::is_none")]
        angle_ndeg: Option<i64>,
    },
    /// `catalog.property.defined` v1: a property vessel classes, systems and modules may declare.
    PropertyDefined {
        property: String,
        designation: String,
        unit: String,
        aggregation: Aggregation,
        /// Whether every onboard system and module declares it.
        required: bool,
        reason: String,
    },
    /// `cohort.children.declared` v1: children appear in a cohort.
    CohortChildrenDeclared { cohort: EntityId, children: i64 },
    /// `cohort.children.left` v1: children vanish with the adults who leave.
    CohortChildrenLeft {
        cohort: EntityId,
        count: i64,
        ledger_reason: String,
    },
    /// `cohort.demography.applied` v1: the births, deaths and coming of age of a period.
    CohortDemographyApplied {
        cohort: EntityId,
        births: i64,
        adult_deaths: i64,
        child_deaths: i64,
        coming_of_age: i64,
        birth_reason: String,
        death_reason: String,
    },
    /// `cohort.declared` v1.
    CohortDeclared {
        cohort: EntityId,
        station: EntityId,
        category: i64,
        headcount: i64,
    },
    /// `cohort.members.moved` v1: residents go from a cohort to another.
    CohortMembersMoved {
        from: EntityId,
        to: EntityId,
        count: i64,
    },
    /// `cohort.members.entered` v1: residents appear, under a ledger reason.
    CohortMembersEntered {
        cohort: EntityId,
        count: i64,
        ledger_reason: String,
    },
    /// `cohort.members.left` v1: residents vanish, under a ledger reason.
    CohortMembersLeft {
        cohort: EntityId,
        count: i64,
        ledger_reason: String,
    },
    /// `region.checkpointed` v1 (kind `system`): the checkpoint of a region,
    /// last fact of its tick (JI-I10). `state_hash` is the SHA-256, in
    /// lowercase hexadecimal, of the canonical state alone (JI-I9, D4).
    RegionCheckpointed {
        world_time_ms: i64,
        region_tick: u64,
        state_hash: String,
    },
    /// `entity.created` v1 (`specs/noyau/entites.md`, EN-E07, Q6): an entity
    /// appeared in a region. Self-contained: identifier, region, reason (the
    /// identifier of a registry entry, never text) and initial components (integers).
    EntityCreated {
        entity: EntityId,
        region: u64,
        reason: u32,
        components: BTreeMap<String, i64>,
    },
    /// `entity.destroyed` v1: an entity vanished; its tombstone keeps the tick and the reason.
    EntityDestroyed {
        entity: EntityId,
        region: u64,
        reason: u32,
    },
    /// `region.id_block_assigned` v1 (EN-E13): a block of identifiers handed to a region.
    RegionIdBlockAssigned { region: u64, first: u64, size: u64 },
    /// `robot.model_version.installed` v1: dated act, never automatic.
    RobotModelVersionInstalled {
        robot: EntityId,
        model_version: String,
    },
    /// `character.control.assigned` v1: the account that controls a character. The account
    /// identifier is opaque and never leaves the server (S10).
    CharacterControlAssigned {
        character: EntityId,
        account: String,
        reason: String,
    },
    /// Assigns the initial organization and profession of a character.
    CharacterInitialAffiliationAssigned {
        character: EntityId,
        organization: EntityId,
        profession: String,
        reason: String,
    },
    /// Assigns a character to the crew of a vessel at world creation.
    VesselCrewMemberAssigned {
        vessel: EntityId,
        character: EntityId,
        role: Option<String>,
        reason: String,
    },
    /// `presence.convention.defined` v1: where the crew stands at the zero state and which room
    /// genres only the crew enters
    /// (specs/noyau/presence-a-bord.md, section 3.1).
    PresenceConventionDefined {
        starting_genre: String,
        crew_only_genres: Vec<String>,
        reason: String,
    },
    /// `crew.routine.defined` v1: the day plan of the crew, the workplace of each profession,
    /// the ceiling of a watch, the fallback genre, the longest wait for a relief, the ship
    /// time and the breaks out of the room (specs/noyau/routine-de-l-equipage.md, sections 3.1
    /// and 3.7). Minutes of the world.
    CrewRoutineDefined {
        segments: Vec<DaySegment>,
        workplaces: Vec<Workplace>,
        watch_cap_minutes: u64,
        fallback_genre: String,
        relief_wait_minutes: u64,
        ship_time_offset_minutes: u64,
        ordered_work_minutes: u64,
        pause_minutes: u64,
        pause_genre: String,
        commanding_professions: Vec<String>,
        no_order_activities: Vec<String>,
        breaks: Vec<BreakKind>,
        break_every_minutes: u64,
        break_activities: Vec<String>,
        reason: String,
    },
    /// `crew.speech.defined` v1: the speech keys and their variants, the fact types a
    /// watchkeeper reports, the mute activities and those that get no greeting
    /// (specs/noyau/paroles-de-l-equipage.md, section 3.1).
    CrewSpeechDefined {
        keys: Vec<SpeechKey>,
        reportable_facts: Vec<String>,
        mute_activities: Vec<String>,
        no_greeting_activities: Vec<String>,
        reason: String,
    },
    /// `radar.convention.defined` v1: the room genre the onboard radar is seen from and its
    /// range (specs/noyau/radar-de-bord.md, section 3.1).
    RadarConventionDefined {
        viewing_genre: String,
        /// Metres.
        range_m: u64,
        reason: String,
    },
    /// `crew.order.accepted` v1: a crew member takes an order of the commander
    /// (specs/noyau/ordres-a-l-equipage.md, section 3.5).
    CrewOrderAccepted {
        vessel: EntityId,
        member: EntityId,
        ordered_by: EntityId,
        kind: CrewOrderKind,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        room: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        until_tick: Option<u64>,
        /// Handling order only (v2).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        direction: Option<HandleDirection>,
        /// Handling order only (v2): the container named, none for all of them.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        container: Option<EntityId>,
    },
    /// `crew.watch.handed_over` v1: the watch passes to the member ordered to keep it.
    CrewWatchHandedOver {
        vessel: EntityId,
        from: EntityId,
        to: EntityId,
        until_tick: u64,
    },
    /// `crew.order.ended` v1: the end of an order, which is also its report.
    CrewOrderEnded {
        vessel: EntityId,
        member: EntityId,
        kind: CrewOrderKind,
        reason: CrewOrderEnd,
        /// Code of the refusal of the cargo component (v2, reason `refused`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        code: Option<String>,
    },
    /// `crew.watch.relief_late` v1: an outgoing watchkeeper waited for a late relief
    /// (specs/noyau/routine-de-l-equipage.md, section 3.5).
    CrewWatchReliefLate {
        vessel: EntityId,
        waiting: EntityId,
        late: EntityId,
        waited_ticks: u64,
    },
    /// `character.room.changed` v1: a character goes from a room of its vessel to another, at
    /// the tick it is decided.
    CharacterRoomChanged {
        character: EntityId,
        vessel: EntityId,
        from: String,
        to: String,
    },
    /// `system.control.set.accepted` v1.
    SystemControlSetAccepted {
        character: EntityId,
        vessel: EntityId,
        subject: String,
        operation: String,
        target: Option<String>,
        value: String,
    },
    /// `rule.defined` v1: one version of a rule (specs/noyau/chargeur-de-regles.md, section 6).
    RuleDefined(Box<RuleDefinition>),
    /// `fact_type.defined` v1: one version of a fact type usable by rules.
    FactTypeDefined(Box<FactTypeDefinition>),
    /// A fact of a type declared by `fact_type.defined`; its name and version are its own.
    Declared(DeclaredFact),
    /// `personal_item.type.defined` v1: identity of an item type in the world catalogue.
    PersonalItemTypeDefined {
        item_type: ItemTypeId,
        #[serde(default)]
        equipable: bool,
    },
    /// `personal_item.capability.defined` v1: one capability of an item type
    /// (`specs/noyau/capacites-des-objets.md`).
    PersonalItemCapabilityDefined {
        item_type: ItemTypeId,
        capability: ItemCapability,
    },
    /// `definition.quest_template` v1: a template of small quest
    /// (`specs/noyau/quete-du-colis-personnel.md`, QC-R1).
    QuestTemplateDefined {
        template: u64,
        /// The parcel to carry; absent when the requester asks for an item instead.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parcel_type: Option<ItemTypeId>,
        /// What the recipient sends back to the requester.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reply_type: Option<ItemTypeId>,
        /// The items a requester may ask for.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        wanted: Vec<ItemTypeId>,
        /// Whether a State asks for a band to be driven away instead.
        #[serde(default, skip_serializing_if = "core::ops::Not::not")]
        hunt: bool,
        rewards: Vec<ItemTypeId>,
        /// The sums a requester may give instead of an item, in credits.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        sums: Vec<u64>,
        period_ticks: u64,
        max_offers: u32,
        validity_ticks: u64,
        delay_ticks: u64,
        texts: BTreeMap<String, String>,
    },
    /// `definition.personal_item_limits` v1: how many personal items a character carries and
    /// a locker holds (`specs/noyau/capacites-des-objets.md`).
    PersonalItemLimitsDefined { carried: u32, locker: u32 },
    /// `definition.personal_item_offer` v1: a personal item sold by the shops of one function
    /// of the ports (`specs/noyau/capacites-des-objets.md`).
    PersonalItemOfferDefined {
        offer: u64,
        item_type: ItemTypeId,
        shop: String,
        price_credits: u64,
    },
    /// `definition.equipment_offer` v1: an onboard system the shipyards of the ports fit aboard a
    /// vessel (`docs/decisions/2026-12-24-ameliorations-de-vaisseau.md`), at a price for each part.
    /// The vessel stays at its berth for `fitting_ticks`.
    EquipmentOfferDefined {
        offer: u64,
        shop: String,
        onboard_system: String,
        price_credits: u64,
        fitting_ticks: u32,
        /// Sold one by one, each in a free slot, instead of all those of a sort at once.
        by_unit: bool,
    },
    /// `definition.vessel_offer` v1: a vessel sold by the shipyards of the ports, built from a
    /// preset (`docs/decisions/2026-12-23-chantier-naval.md`). `reason` is the creation reason
    /// the vessels sold carry, `name` what their own names start with.
    VesselOfferDefined {
        offer: u64,
        shop: String,
        vessel_preset: String,
        name: String,
        flag: String,
        price_credits: u64,
        reason: String,
    },
    /// `definition.inhabitant_names` v1: the given and family names an inhabitant the world
    /// materializes is named from (`specs/noyau/quete-du-colis-personnel.md`, QC-R4).
    InhabitantNamesDefined {
        given_names: Vec<String>,
        family_names: Vec<String>,
    },
    /// `personal_item.instance.declared` v1: an individual starting-world instance.
    PersonalItemInstanceDeclared {
        item: ItemId,
        item_type: ItemTypeId,
        owner: EntityId,
        location: ItemLocation,
        quantity: u64,
    },
    /// `personal_item.transferred` v1: an owned instance changes physical location.
    PersonalItemTransferred {
        item: ItemId,
        owner: EntityId,
        from: ItemLocation,
        to: ItemLocation,
        quantity: u64,
    },
    /// `personal_item.equipment.changed` v1: atomically replaces or clears one worn item.
    PersonalItemEquipmentChanged {
        wearer: EntityId,
        previous: Option<ItemId>,
        current: Option<ItemId>,
    },
}

/// Mirror of `FactPayload` used only to read it: externally tagged, with the
/// fact type name as variant name. `remote` makes serde generate a reader that
/// builds the real `FactPayload`, so no field is described twice in code that
/// converts; the compiler checks that the mirror and the enum agree.
#[derive(Deserialize)]
#[serde(remote = "FactPayload", deny_unknown_fields)]
enum FactPayloadByType {
    #[serde(rename = "vessel.departure.occurred")]
    VesselDepartureOccurred { vessel: EntityId, base: String },
    #[serde(rename = "place.creation.completed")]
    PlaceCreationCompleted {
        place: EntityId,
        enclosing_place: Option<EntityId>,
        name: Option<String>,
        docks: Option<u32>,
        reason: String,
    },
    #[serde(rename = "place.layout.materialized")]
    PlaceLayoutMaterialized {
        place: EntityId,
        generator_version: String,
        layout_json: String,
    },
    #[serde(rename = "character.creation.completed")]
    CharacterCreationCompleted {
        character: EntityId,
        name: String,
        place: EntityId,
        reason: String,
    },
    #[serde(rename = "vessel.registration.completed")]
    VesselRegistrationCompleted {
        vessel: EntityId,
        owner: Owner,
        vessel_class: String,
        place: EntityId,
        moored_at: EntityId,
        dock: Option<u32>,
        permanent_identity: String,
        name: String,
        flag: String,
        categories: Vec<String>,
        systems: Vec<SystemSpec>,
        modules: Vec<ModuleSpec>,
        reason: String,
    },
    #[serde(rename = "logbook.creation.completed")]
    LogbookCreationCompleted {
        logbook: EntityId,
        rights_holder: EntityId,
        original_vessel: EntityId,
        reason: String,
    },
    #[serde(rename = "robot.creation.completed")]
    RobotCreationCompleted {
        robot: EntityId,
        logbook: EntityId,
        place: EntityId,
        interface_port: EntityId,
        interface_type: String,
        model_version: String,
        reason: String,
    },
    #[serde(rename = "vessel.module.defined")]
    VesselModuleDefined {
        module: String,
        designation: String,
        initial_state: String,
        properties: Vec<PropertyValue>,
        screen: Option<Screen>,
        reason: String,
    },
    #[serde(rename = "vessel.system.defined")]
    VesselSystemDefined {
        onboard_system: String,
        designation: String,
        sort: String,
        initial_state: String,
        properties: Vec<PropertyValue>,
        screen: Option<Screen>,
        reason: String,
    },
    #[serde(rename = "propulsion.engine.defined")]
    PropulsionEngineDefined {
        engine: String,
        designation: String,
        reason: String,
    },
    #[serde(rename = "propulsion.level.defined")]
    PropulsionLevelDefined {
        engine: String,
        level: String,
        order: u32,
        setpoint: i64,
        reason: String,
    },
    #[serde(rename = "propulsion.group.defined")]
    PropulsionGroupDefined {
        group: String,
        designation: String,
        reason: String,
    },
    #[serde(rename = "propulsion.group_level.defined")]
    PropulsionGroupLevelDefined {
        group: String,
        level: String,
        order: u32,
        setpoint: i64,
        reason: String,
    },
    #[serde(rename = "propulsion.group_member.defined")]
    PropulsionGroupMemberDefined {
        group: String,
        engine: String,
        reason: String,
    },
    #[serde(rename = "vessel.class.defined")]
    VesselClassDefined {
        vessel_class: String,
        designation: String,
        categories: Vec<String>,
        slots: Vec<SystemSlot>,
        module_places: u32,
        plan: DeckPlan,
        dockable: Option<bool>,
        reason: String,
    },
    #[serde(rename = "vessel.class.property.declared")]
    VesselClassPropertyDeclared {
        vessel_class: String,
        property: String,
        value: i64,
        reason: String,
    },
    #[serde(rename = "vessel.preset.defined")]
    VesselPresetDefined {
        vessel_preset: String,
        vessel_class: String,
        designation: String,
        systems: Vec<PresetCategory>,
        modules: Vec<String>,
        reason: String,
    },
    #[serde(rename = "asteroid.defined")]
    AsteroidDefined {
        asteroid: String,
        designation: String,
        spectral_class: String,
        reserve_g: u64,
        reason: String,
    },
    #[serde(rename = "drill.model.defined")]
    DrillModelDefined {
        drill_model: String,
        designation: String,
        yield_g_per_h: u64,
        base_mtbf_ms: u64,
        reliability_factor: u64,
        repair_ms: u64,
        parts_per_repair: u64,
        reason: String,
    },
    #[serde(rename = "mine.model.defined")]
    MineModelDefined {
        mine_model: String,
        designation: String,
        drill_model: String,
        stock_days: u64,
        reason: String,
    },
    #[serde(rename = "parts_source.defined")]
    PartsSourceDefined {
        parts_source: String,
        designation: String,
        initial_lots: u64,
        reason: String,
    },
    #[serde(rename = "robot.model.defined")]
    RobotModelDefined {
        robot_model: String,
        designation: String,
        reason: String,
    },
    #[serde(rename = "robot.model_version.defined")]
    RobotModelVersionDefined {
        robot_model: String,
        model_version: String,
        version_number: u32,
        protocol: Vec<ProtocolLine>,
        reason: String,
    },
    #[serde(rename = "logbook.entry_category.defined")]
    LogbookEntryCategoryDefined {
        category: String,
        designation: String,
        claimable: Vec<ClaimableType>,
        reason: String,
    },
    #[serde(rename = "interface.type.defined")]
    InterfaceTypeDefined {
        interface_type: String,
        designation: String,
        reason: String,
    },
    #[serde(rename = "world.creation_reason.defined")]
    WorldCreationReasonDefined {
        creation_reason: String,
        designation: String,
        /// Whether facts submitted at genesis may carry this reason.
        genesis_admitted: bool,
        reason: String,
    },
    #[serde(rename = "retention.duration.defined")]
    RetentionDurationDefined { duration_ms: i64, reason: String },
    #[serde(rename = "retention.kind.defined")]
    RetentionKindDefined {
        fact_type: String,
        ledger_reason: Option<String>,
        reason: String,
    },
    #[serde(rename = "ledger.reason.defined")]
    LedgerReasonDefined {
        ledger_reason: String,
        designation: String,
        direction: LedgerDirection,
        reason: String,
    },
    #[serde(rename = "market.good.defined")]
    MarketGoodDefined {
        good: i64,
        designation: String,
        unit: String,
        freight_tariff: i64,
        reason: String,
    },
    #[serde(rename = "organization.declared")]
    OrganizationDeclared {
        organization: EntityId,
        name: String,
        organization_type: String,
    },
    #[serde(rename = "place.authority.declared")]
    PlaceAuthorityDeclared {
        place: EntityId,
        organization: String,
    },
    #[serde(rename = "population.category.defined")]
    PopulationCategoryDefined {
        category: i64,
        designation: String,
        organization: String,
        reason: String,
    },
    #[serde(rename = "population.consumption.defined")]
    PopulationConsumptionDefined {
        category: i64,
        good: i64,
        per_thousand: i64,
        period_ms: i64,
        reason: String,
    },
    #[serde(rename = "population.departure.defined")]
    PopulationDepartureDefined {
        category: i64,
        rank: i64,
        unrest_threshold: i64,
        departure_threshold: i64,
        departure_rate: i64,
        contagion: i64,
        departure_reason: String,
        reason: String,
    },
    #[serde(rename = "population.weight.defined")]
    PopulationWeightDefined {
        category: i64,
        good: i64,
        weight: i64,
        reason: String,
    },
    #[serde(rename = "population.demography.defined")]
    PopulationDemographyDefined {
        category: i64,
        birth_rate: i64,
        death_rate: i64,
        childhood_years: i64,
        child_consumption: i64,
        birth_crisis_threshold: i64,
        recoverable_share: i64,
        catch_up_rate: i64,
        birth_reason: String,
        death_reason: String,
        reason: String,
    },
    #[serde(rename = "space.body.defined")]
    SpaceBodyDefined {
        body: String,
        designation: String,
        mean_radius_m: i64,
        central_body: Option<String>,
        orbit_radius_m: Option<i64>,
        mean_motion_ndeg_per_day: Option<i64>,
        initial_phase_ndeg: Option<i64>,
        rotation_initial_ndeg: Option<i64>,
        rotation_ndeg_per_day: Option<i64>,
        gm_micro_km3_s2: Option<i64>,
        reason: String,
    },
    #[serde(rename = "place.body.declared")]
    PlaceBodyDeclared {
        place: EntityId,
        body: String,
        anchor: Option<PlaceAnchor>,
        distance_m: Option<i64>,
        angle_ndeg: Option<i64>,
    },
    #[serde(rename = "catalog.property.defined")]
    PropertyDefined {
        property: String,
        designation: String,
        unit: String,
        aggregation: Aggregation,
        required: bool,
        reason: String,
    },
    #[serde(rename = "ledger.unit.defined")]
    LedgerUnitDefined {
        unit: String,
        designation: String,
        decimals: i64,
        reason: String,
    },
    #[serde(rename = "flight.limit.defined")]
    FlightLimitDefined {
        max_acceleration: i64,
        reason: String,
    },
    #[serde(rename = "flight.convention.defined")]
    FlightConventionDefined {
        unit: String,
        initial_reason: String,
        refuel_reason: String,
        burn_reason: String,
        fuel_flow_property: String,
        tank_capacity_property: String,
        container_capacity_property: String,
        /// v2: the property whose aggregated value caps the acceleration of a vessel (PL-I1).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        acceleration_cap_property: Option<String>,
        reason: String,
    },
    #[serde(rename = "credit.convention.defined")]
    CreditConventionDefined {
        unit: String,
        opening_reason: String,
        reason: String,
    },
    #[serde(rename = "cargo.container.format.defined")]
    CargoContainerFormatDefined {
        capacity: i64,
        unit: String,
        preparation: i64,
        reason: String,
    },
    #[serde(rename = "handling.convention.defined")]
    HandlingConventionDefined {
        exoskeleton: String,
        ramp_travel: i64,
        task_duration: i64,
        damage_probability: i64,
        damage_fraction: i64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        crew_travel: Option<i64>,
        reason: String,
    },
    #[serde(rename = "cargo.convention.defined")]
    CargoConventionDefined {
        slots_property: String,
        capacity_property: String,
        reason: String,
    },
    #[serde(rename = "population.convention.defined")]
    PopulationConventionDefined {
        initial_reason: String,
        reason: String,
    },
    #[serde(rename = "distress.nature.defined")]
    DistressNatureDefined {
        nature: String,
        code: i64,
        designation: String,
        transponder_code: i64,
        reason: String,
    },
    #[serde(rename = "rescue.response.defined")]
    RescueResponseDefined {
        nature: i64,
        response: i64,
        reason: String,
    },
    #[serde(rename = "cohort.children.declared")]
    CohortChildrenDeclared { cohort: EntityId, children: i64 },
    #[serde(rename = "cohort.children.left")]
    CohortChildrenLeft {
        cohort: EntityId,
        count: i64,
        ledger_reason: String,
    },
    #[serde(rename = "cohort.demography.applied")]
    CohortDemographyApplied {
        cohort: EntityId,
        births: i64,
        adult_deaths: i64,
        child_deaths: i64,
        coming_of_age: i64,
        birth_reason: String,
        death_reason: String,
    },
    #[serde(rename = "cohort.declared")]
    CohortDeclared {
        cohort: EntityId,
        station: EntityId,
        category: i64,
        headcount: i64,
    },
    #[serde(rename = "cohort.members.moved")]
    CohortMembersMoved {
        from: EntityId,
        to: EntityId,
        count: i64,
    },
    #[serde(rename = "cohort.members.entered")]
    CohortMembersEntered {
        cohort: EntityId,
        count: i64,
        ledger_reason: String,
    },
    #[serde(rename = "cohort.members.left")]
    CohortMembersLeft {
        cohort: EntityId,
        count: i64,
        ledger_reason: String,
    },
    #[serde(rename = "character.control.assigned")]
    CharacterControlAssigned {
        character: EntityId,
        account: String,
        reason: String,
    },
    #[serde(rename = "character.initial_affiliation.assigned")]
    CharacterInitialAffiliationAssigned {
        character: EntityId,
        organization: EntityId,
        profession: String,
        reason: String,
    },
    #[serde(rename = "region.checkpointed")]
    RegionCheckpointed {
        world_time_ms: i64,
        region_tick: u64,
        state_hash: String,
    },
    #[serde(rename = "vessel.crew.member.assigned")]
    VesselCrewMemberAssigned {
        vessel: EntityId,
        character: EntityId,
        role: Option<String>,
        reason: String,
    },
    #[serde(rename = "presence.convention.defined")]
    PresenceConventionDefined {
        starting_genre: String,
        crew_only_genres: Vec<String>,
        reason: String,
    },
    #[serde(rename = "crew.routine.defined")]
    CrewRoutineDefined {
        segments: Vec<DaySegment>,
        workplaces: Vec<Workplace>,
        watch_cap_minutes: u64,
        fallback_genre: String,
        relief_wait_minutes: u64,
        ship_time_offset_minutes: u64,
        ordered_work_minutes: u64,
        pause_minutes: u64,
        pause_genre: String,
        commanding_professions: Vec<String>,
        no_order_activities: Vec<String>,
        breaks: Vec<BreakKind>,
        break_every_minutes: u64,
        break_activities: Vec<String>,
        reason: String,
    },
    #[serde(rename = "crew.speech.defined")]
    CrewSpeechDefined {
        keys: Vec<SpeechKey>,
        reportable_facts: Vec<String>,
        mute_activities: Vec<String>,
        no_greeting_activities: Vec<String>,
        reason: String,
    },
    #[serde(rename = "radar.convention.defined")]
    RadarConventionDefined {
        viewing_genre: String,
        range_m: u64,
        reason: String,
    },
    #[serde(rename = "crew.order.accepted")]
    CrewOrderAccepted {
        vessel: EntityId,
        member: EntityId,
        ordered_by: EntityId,
        kind: CrewOrderKind,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        room: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        until_tick: Option<u64>,
        /// Handling order only (v2).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        direction: Option<HandleDirection>,
        /// Handling order only (v2): the container named, none for all of them.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        container: Option<EntityId>,
    },
    #[serde(rename = "crew.watch.handed_over")]
    CrewWatchHandedOver {
        vessel: EntityId,
        from: EntityId,
        to: EntityId,
        until_tick: u64,
    },
    #[serde(rename = "crew.order.ended")]
    CrewOrderEnded {
        vessel: EntityId,
        member: EntityId,
        kind: CrewOrderKind,
        reason: CrewOrderEnd,
        /// Code of the refusal of the cargo component (v2, reason `refused`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        code: Option<String>,
    },
    #[serde(rename = "crew.watch.relief_late")]
    CrewWatchReliefLate {
        vessel: EntityId,
        waiting: EntityId,
        late: EntityId,
        waited_ticks: u64,
    },
    #[serde(rename = "character.room.changed")]
    CharacterRoomChanged {
        character: EntityId,
        vessel: EntityId,
        from: String,
        to: String,
    },
    #[serde(rename = "system.control.set.accepted")]
    SystemControlSetAccepted {
        character: EntityId,
        vessel: EntityId,
        subject: String,
        operation: String,
        target: Option<String>,
        value: String,
    },
    #[serde(rename = "entity.created")]
    EntityCreated {
        entity: EntityId,
        region: u64,
        reason: u32,
        components: BTreeMap<String, i64>,
    },
    #[serde(rename = "entity.destroyed")]
    EntityDestroyed {
        entity: EntityId,
        region: u64,
        reason: u32,
    },
    #[serde(rename = "region.id_block_assigned")]
    RegionIdBlockAssigned { region: u64, first: u64, size: u64 },
    #[serde(rename = "robot.model_version.installed")]
    RobotModelVersionInstalled {
        robot: EntityId,
        model_version: String,
    },
    #[serde(rename = "personal_item.type.defined")]
    PersonalItemTypeDefined {
        item_type: ItemTypeId,
        #[serde(default)]
        equipable: bool,
    },
    #[serde(rename = "personal_item.capability.defined")]
    PersonalItemCapabilityDefined {
        item_type: ItemTypeId,
        capability: ItemCapability,
    },
    #[serde(rename = "definition.quest_template")]
    QuestTemplateDefined {
        template: u64,
        /// The parcel to carry; absent when the requester asks for an item instead.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parcel_type: Option<ItemTypeId>,
        /// What the recipient sends back to the requester.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reply_type: Option<ItemTypeId>,
        /// The items a requester may ask for.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        wanted: Vec<ItemTypeId>,
        /// Whether a State asks for a band to be driven away instead.
        #[serde(default, skip_serializing_if = "core::ops::Not::not")]
        hunt: bool,
        rewards: Vec<ItemTypeId>,
        /// The sums a requester may give instead of an item, in credits.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        sums: Vec<u64>,
        period_ticks: u64,
        max_offers: u32,
        validity_ticks: u64,
        delay_ticks: u64,
        texts: BTreeMap<String, String>,
    },
    #[serde(rename = "definition.personal_item_limits")]
    PersonalItemLimitsDefined { carried: u32, locker: u32 },
    #[serde(rename = "definition.personal_item_offer")]
    PersonalItemOfferDefined {
        offer: u64,
        item_type: ItemTypeId,
        shop: String,
        price_credits: u64,
    },
    #[serde(rename = "definition.equipment_offer")]
    EquipmentOfferDefined {
        offer: u64,
        shop: String,
        onboard_system: String,
        price_credits: u64,
        fitting_ticks: u32,
        #[serde(default, skip_serializing_if = "core::ops::Not::not")]
        by_unit: bool,
    },
    #[serde(rename = "definition.vessel_offer")]
    VesselOfferDefined {
        offer: u64,
        shop: String,
        vessel_preset: String,
        name: String,
        flag: String,
        price_credits: u64,
        reason: String,
    },
    #[serde(rename = "definition.inhabitant_names")]
    InhabitantNamesDefined {
        given_names: Vec<String>,
        family_names: Vec<String>,
    },
    #[serde(rename = "personal_item.instance.declared")]
    PersonalItemInstanceDeclared {
        item: ItemId,
        item_type: ItemTypeId,
        owner: EntityId,
        location: ItemLocation,
        quantity: u64,
    },
    #[serde(rename = "personal_item.transferred")]
    PersonalItemTransferred {
        item: ItemId,
        owner: EntityId,
        from: ItemLocation,
        to: ItemLocation,
        quantity: u64,
    },
    #[serde(rename = "personal_item.equipment.changed")]
    PersonalItemEquipmentChanged {
        wearer: EntityId,
        previous: Option<ItemId>,
        current: Option<ItemId>,
    },
}

/// Presents a bare payload object to serde as an enum whose variant is
/// `name`: the variant is imposed from outside, the content is the object.
struct TypeSelected<'a, D> {
    name: &'a str,
    inner: D,
}

impl<'a, 'de, D: Deserializer<'de>> Deserializer<'de> for TypeSelected<'a, D> {
    type Error = D::Error;

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        visitor.visit_enum(self)
    }

    fn deserialize_any<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> {
        Err(D::Error::custom("a payload is read as an enum only"))
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf option unit unit_struct newtype_struct seq tuple
        tuple_struct map struct identifier ignored_any
    }
}

impl<'a, 'de, D: Deserializer<'de>> EnumAccess<'de> for TypeSelected<'a, D> {
    type Error = D::Error;
    type Variant = Content<D>;

    fn variant_seed<V: de::DeserializeSeed<'de>>(
        self,
        seed: V,
    ) -> Result<(V::Value, Self::Variant), Self::Error> {
        let variant = seed.deserialize(de::IntoDeserializer::<D::Error>::into_deserializer(
            self.name,
        ))?;
        Ok((variant, Content(self.inner)))
    }
}

/// Content of the imposed variant: the deserializer of the payload object.
struct Content<D>(D);

impl<'de, D: Deserializer<'de>> VariantAccess<'de> for Content<D> {
    type Error = D::Error;

    fn unit_variant(self) -> Result<(), Self::Error> {
        Err(D::Error::custom("a payload is never a unit"))
    }

    fn newtype_variant_seed<T: de::DeserializeSeed<'de>>(
        self,
        _: T,
    ) -> Result<T::Value, Self::Error> {
        Err(D::Error::custom("a payload is never a newtype"))
    }

    fn tuple_variant<V: Visitor<'de>>(self, _len: usize, _: V) -> Result<V::Value, Self::Error> {
        Err(D::Error::custom("a payload is never a tuple"))
    }

    fn struct_variant<V: Visitor<'de>>(
        self,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.0.deserialize_struct("", fields, visitor)
    }
}

impl FactPayload {
    /// Reads a payload whose variant is chosen by the type carried by the
    /// envelope (`fact_type`, `version`), never by trying the variants in
    /// order. A payload that does not match its own type is an error, and so
    /// is an unknown type, an unsupported version or an unknown field.
    pub fn deserialize_typed<'de, D: Deserializer<'de>>(
        fact_type: &str,
        version: u32,
        deserializer: D,
    ) -> Result<Self, D::Error> {
        let extended = matches!(
            fact_type,
            "space.body.defined"
                | "place.body.declared"
                | "handling.convention.defined"
                | "flight.convention.defined"
                | "crew.order.accepted"
                | "crew.order.ended"
        );
        let weighed = version == 3 && fact_type == "space.body.defined";
        if version != 1 && !(extended && version == 2) && !weighed {
            return Err(D::Error::custom("unsupported fact type version"));
        }
        if fact_type == "logbook.entry.recorded" {
            // Flat object with two exclusive forms: read by `EntryWire`.
            return EntryWire::deserialize(deserializer)?
                .into_payload()
                .map_err(D::Error::custom);
        }
        let payload = FactPayloadByType::deserialize(TypeSelected {
            name: fact_type,
            inner: deserializer,
        })?;
        // The fields of a later version are present in it only.
        if payload.type_version() != version {
            return Err(D::Error::custom("payload of another version"));
        }
        Ok(payload)
    }

    /// Fact type name (`domain.object.past_verb`).
    pub fn fact_type(&self) -> &str {
        match self {
            FactPayload::LogbookEntryRecorded { .. } => "logbook.entry.recorded",
            FactPayload::VesselDepartureOccurred { .. } => "vessel.departure.occurred",
            FactPayload::PlaceCreationCompleted { .. } => "place.creation.completed",
            FactPayload::PlaceLayoutMaterialized { .. } => "place.layout.materialized",
            FactPayload::CharacterCreationCompleted { .. } => "character.creation.completed",
            FactPayload::VesselRegistrationCompleted { .. } => "vessel.registration.completed",
            FactPayload::LogbookCreationCompleted { .. } => "logbook.creation.completed",
            FactPayload::RobotCreationCompleted { .. } => "robot.creation.completed",
            FactPayload::VesselModuleDefined { .. } => "vessel.module.defined",
            FactPayload::VesselSystemDefined { .. } => "vessel.system.defined",
            FactPayload::PropulsionEngineDefined { .. } => "propulsion.engine.defined",
            FactPayload::PropulsionLevelDefined { .. } => "propulsion.level.defined",
            FactPayload::PropulsionGroupDefined { .. } => "propulsion.group.defined",
            FactPayload::PropulsionGroupLevelDefined { .. } => "propulsion.group_level.defined",
            FactPayload::PropulsionGroupMemberDefined { .. } => "propulsion.group_member.defined",
            FactPayload::VesselClassDefined { .. } => "vessel.class.defined",
            FactPayload::VesselClassPropertyDeclared { .. } => "vessel.class.property.declared",
            FactPayload::VesselPresetDefined { .. } => "vessel.preset.defined",
            FactPayload::RobotModelDefined { .. } => "robot.model.defined",
            FactPayload::AsteroidDefined { .. } => "asteroid.defined",
            FactPayload::DrillModelDefined { .. } => "drill.model.defined",
            FactPayload::MineModelDefined { .. } => "mine.model.defined",
            FactPayload::PartsSourceDefined { .. } => "parts_source.defined",
            FactPayload::RobotModelVersionDefined { .. } => "robot.model_version.defined",
            FactPayload::LogbookEntryCategoryDefined { .. } => "logbook.entry_category.defined",
            FactPayload::InterfaceTypeDefined { .. } => "interface.type.defined",
            FactPayload::WorldCreationReasonDefined { .. } => "world.creation_reason.defined",
            FactPayload::LedgerReasonDefined { .. } => "ledger.reason.defined",
            FactPayload::RetentionDurationDefined { .. } => "retention.duration.defined",
            FactPayload::RetentionKindDefined { .. } => "retention.kind.defined",
            FactPayload::MarketGoodDefined { .. } => "market.good.defined",
            FactPayload::OrganizationDeclared { .. } => "organization.declared",
            FactPayload::PlaceAuthorityDeclared { .. } => "place.authority.declared",
            FactPayload::PopulationCategoryDefined { .. } => "population.category.defined",
            FactPayload::PopulationConsumptionDefined { .. } => "population.consumption.defined",
            FactPayload::PopulationDepartureDefined { .. } => "population.departure.defined",
            FactPayload::PopulationWeightDefined { .. } => "population.weight.defined",
            FactPayload::PopulationDemographyDefined { .. } => "population.demography.defined",
            FactPayload::SpaceBodyDefined { .. } => "space.body.defined",
            FactPayload::PlaceBodyDeclared { .. } => "place.body.declared",
            FactPayload::PropertyDefined { .. } => "catalog.property.defined",
            FactPayload::LedgerUnitDefined { .. } => "ledger.unit.defined",
            FactPayload::FlightLimitDefined { .. } => "flight.limit.defined",
            FactPayload::FlightConventionDefined { .. } => "flight.convention.defined",
            FactPayload::CreditConventionDefined { .. } => "credit.convention.defined",
            FactPayload::CargoContainerFormatDefined { .. } => "cargo.container.format.defined",
            FactPayload::HandlingConventionDefined { .. } => "handling.convention.defined",
            FactPayload::CargoConventionDefined { .. } => "cargo.convention.defined",
            FactPayload::PopulationConventionDefined { .. } => "population.convention.defined",
            FactPayload::DistressNatureDefined { .. } => "distress.nature.defined",
            FactPayload::RescueResponseDefined { .. } => "rescue.response.defined",
            FactPayload::CohortChildrenDeclared { .. } => "cohort.children.declared",
            FactPayload::CohortChildrenLeft { .. } => "cohort.children.left",
            FactPayload::CohortDemographyApplied { .. } => "cohort.demography.applied",
            FactPayload::CohortDeclared { .. } => "cohort.declared",
            FactPayload::CohortMembersMoved { .. } => "cohort.members.moved",
            FactPayload::CohortMembersEntered { .. } => "cohort.members.entered",
            FactPayload::CohortMembersLeft { .. } => "cohort.members.left",
            FactPayload::EntityCreated { .. } => "entity.created",
            FactPayload::EntityDestroyed { .. } => "entity.destroyed",
            FactPayload::RegionIdBlockAssigned { .. } => "region.id_block_assigned",
            FactPayload::RobotModelVersionInstalled { .. } => "robot.model_version.installed",
            FactPayload::CharacterControlAssigned { .. } => "character.control.assigned",
            FactPayload::CharacterInitialAffiliationAssigned { .. } => {
                "character.initial_affiliation.assigned"
            }
            FactPayload::VesselCrewMemberAssigned { .. } => "vessel.crew.member.assigned",
            FactPayload::PresenceConventionDefined { .. } => "presence.convention.defined",
            FactPayload::RadarConventionDefined { .. } => "radar.convention.defined",
            FactPayload::CrewSpeechDefined { .. } => "crew.speech.defined",
            FactPayload::CrewRoutineDefined { .. } => "crew.routine.defined",
            FactPayload::CrewOrderAccepted { .. } => "crew.order.accepted",
            FactPayload::CrewWatchHandedOver { .. } => "crew.watch.handed_over",
            FactPayload::CrewOrderEnded { .. } => "crew.order.ended",
            FactPayload::CrewWatchReliefLate { .. } => "crew.watch.relief_late",
            FactPayload::CharacterRoomChanged { .. } => "character.room.changed",
            FactPayload::SystemControlSetAccepted { .. } => "system.control.set.accepted",
            FactPayload::RegionCheckpointed { .. } => "region.checkpointed",
            FactPayload::RuleDefined(_) => "rule.defined",
            FactPayload::FactTypeDefined(_) => "fact_type.defined",
            FactPayload::Declared(declared) => &declared.fact.name,
            FactPayload::PersonalItemTypeDefined { .. } => "personal_item.type.defined",
            FactPayload::PersonalItemCapabilityDefined { .. } => "personal_item.capability.defined",
            FactPayload::QuestTemplateDefined { .. } => "definition.quest_template",
            FactPayload::PersonalItemLimitsDefined { .. } => "definition.personal_item_limits",
            FactPayload::PersonalItemOfferDefined { .. } => "definition.personal_item_offer",
            FactPayload::VesselOfferDefined { .. } => "definition.vessel_offer",
            FactPayload::EquipmentOfferDefined { .. } => "definition.equipment_offer",
            FactPayload::InhabitantNamesDefined { .. } => "definition.inhabitant_names",
            FactPayload::PersonalItemInstanceDeclared { .. } => "personal_item.instance.declared",
            FactPayload::PersonalItemTransferred { .. } => "personal_item.transferred",
            FactPayload::PersonalItemEquipmentChanged { .. } => "personal_item.equipment.changed",
        }
    }

    /// The version of a declared type is its own; a type with a shape in the kernel is at
    /// version 1, except the body and place declarations that carry the fields of their v2.
    pub fn type_version(&self) -> u32 {
        match self {
            FactPayload::Declared(declared) => declared.fact.version,
            FactPayload::SpaceBodyDefined {
                gm_micro_km3_s2: Some(_),
                ..
            } => 3,
            FactPayload::SpaceBodyDefined {
                rotation_initial_ndeg,
                rotation_ndeg_per_day,
                ..
            } if rotation_initial_ndeg.is_some() || rotation_ndeg_per_day.is_some() => 2,
            FactPayload::PlaceBodyDeclared {
                anchor,
                distance_m,
                angle_ndeg,
                ..
            } if anchor.is_some() || distance_m.is_some() || angle_ndeg.is_some() => 2,
            FactPayload::HandlingConventionDefined {
                crew_travel: Some(_),
                ..
            } => 2,
            FactPayload::FlightConventionDefined {
                acceleration_cap_property: Some(_),
                ..
            } => 2,
            FactPayload::CrewOrderAccepted {
                kind: CrewOrderKind::Handle,
                ..
            } => 2,
            FactPayload::CrewOrderEnded {
                kind: CrewOrderKind::Handle,
                ..
            } => 2,
            FactPayload::CrewOrderEnded {
                reason: CrewOrderEnd::Cancelled | CrewOrderEnd::Refused,
                ..
            } => 2,
            _ => 1,
        }
    }

    /// `system` for the checkpoint, `world` for every other type so far.
    pub fn kind(&self) -> FactKind {
        match self {
            FactPayload::RegionCheckpointed { .. } => FactKind::System,
            _ => FactKind::World,
        }
    }

    /// Whether this is one of the five creation facts.
    pub fn is_creation(&self) -> bool {
        matches!(
            self,
            FactPayload::PlaceCreationCompleted { .. }
                | FactPayload::CharacterCreationCompleted { .. }
                | FactPayload::VesselRegistrationCompleted { .. }
                | FactPayload::LogbookCreationCompleted { .. }
                | FactPayload::RobotCreationCompleted { .. }
                | FactPayload::CharacterControlAssigned { .. }
                | FactPayload::CharacterInitialAffiliationAssigned { .. }
                | FactPayload::VesselCrewMemberAssigned { .. }
        )
    }

    /// The creation reason carried by the fact (`reason`), for the types that
    /// have one; the reason definition itself is excluded (its `reason` is the
    /// bootstrap one).
    pub fn creation_reason(&self) -> Option<&str> {
        match self {
            FactPayload::PlaceCreationCompleted { reason, .. }
            | FactPayload::CharacterCreationCompleted { reason, .. }
            | FactPayload::VesselRegistrationCompleted { reason, .. }
            | FactPayload::LogbookCreationCompleted { reason, .. }
            | FactPayload::RobotCreationCompleted { reason, .. }
            | FactPayload::CharacterControlAssigned { reason, .. }
            | FactPayload::CharacterInitialAffiliationAssigned { reason, .. }
            | FactPayload::VesselCrewMemberAssigned { reason, .. }
            | FactPayload::VesselModuleDefined { reason, .. }
            | FactPayload::VesselSystemDefined { reason, .. }
            | FactPayload::PropulsionEngineDefined { reason, .. }
            | FactPayload::PropulsionLevelDefined { reason, .. }
            | FactPayload::PropulsionGroupDefined { reason, .. }
            | FactPayload::PropulsionGroupLevelDefined { reason, .. }
            | FactPayload::PropulsionGroupMemberDefined { reason, .. }
            | FactPayload::VesselClassDefined { reason, .. }
            | FactPayload::VesselClassPropertyDeclared { reason, .. }
            | FactPayload::VesselPresetDefined { reason, .. }
            | FactPayload::RobotModelDefined { reason, .. }
            | FactPayload::AsteroidDefined { reason, .. }
            | FactPayload::DrillModelDefined { reason, .. }
            | FactPayload::MineModelDefined { reason, .. }
            | FactPayload::PartsSourceDefined { reason, .. }
            | FactPayload::RobotModelVersionDefined { reason, .. }
            | FactPayload::LogbookEntryCategoryDefined { reason, .. }
            | FactPayload::InterfaceTypeDefined { reason, .. }
            | FactPayload::LedgerReasonDefined { reason, .. }
            | FactPayload::RetentionDurationDefined { reason, .. }
            | FactPayload::RetentionKindDefined { reason, .. }
            | FactPayload::MarketGoodDefined { reason, .. }
            | FactPayload::PopulationCategoryDefined { reason, .. }
            | FactPayload::PopulationConsumptionDefined { reason, .. }
            | FactPayload::PopulationDepartureDefined { reason, .. }
            | FactPayload::PopulationWeightDefined { reason, .. }
            | FactPayload::PopulationDemographyDefined { reason, .. }
            | FactPayload::SpaceBodyDefined { reason, .. }
            | FactPayload::PropertyDefined { reason, .. }
            | FactPayload::LedgerUnitDefined { reason, .. }
            | FactPayload::FlightLimitDefined { reason, .. }
            | FactPayload::FlightConventionDefined { reason, .. }
            | FactPayload::CreditConventionDefined { reason, .. }
            | FactPayload::CargoContainerFormatDefined { reason, .. }
            | FactPayload::HandlingConventionDefined { reason, .. }
            | FactPayload::CargoConventionDefined { reason, .. }
            | FactPayload::PopulationConventionDefined { reason, .. }
            | FactPayload::DistressNatureDefined { reason, .. }
            | FactPayload::RescueResponseDefined { reason, .. }
            | FactPayload::PresenceConventionDefined { reason, .. }
            | FactPayload::RadarConventionDefined { reason, .. }
            | FactPayload::CrewRoutineDefined { reason, .. }
            | FactPayload::CrewSpeechDefined { reason, .. } => Some(reason),
            _ => None,
        }
    }

    /// The ledger reason a movement of quantities carries.
    pub(crate) fn ledger_reason(&self) -> Option<&str> {
        match self {
            FactPayload::CohortChildrenLeft { ledger_reason, .. }
            | FactPayload::CohortMembersEntered { ledger_reason, .. }
            | FactPayload::CohortMembersLeft { ledger_reason, .. } => Some(ledger_reason),
            _ => None,
        }
    }

    /// Whether this is a definition fact of the catalogue (or the installation
    /// of a robot model version, which is routed with them).
    pub fn is_definition(&self) -> bool {
        matches!(
            self,
            FactPayload::VesselModuleDefined { .. }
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
                | FactPayload::MarketGoodDefined { .. }
                | FactPayload::RetentionDurationDefined { .. }
                | FactPayload::RetentionKindDefined { .. }
                | FactPayload::RobotModelVersionInstalled { .. }
                | FactPayload::SpaceBodyDefined { .. }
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
                | FactPayload::PresenceConventionDefined { .. }
                | FactPayload::RadarConventionDefined { .. }
                | FactPayload::CrewRoutineDefined { .. }
                | FactPayload::CrewSpeechDefined { .. }
                | FactPayload::PersonalItemTypeDefined { .. }
                | FactPayload::PersonalItemCapabilityDefined { .. }
                | FactPayload::QuestTemplateDefined { .. }
                | FactPayload::PersonalItemLimitsDefined { .. }
                | FactPayload::PersonalItemOfferDefined { .. }
                | FactPayload::VesselOfferDefined { .. }
                | FactPayload::EquipmentOfferDefined { .. }
                | FactPayload::InhabitantNamesDefined { .. }
        )
    }

    /// Whether this attaches a place to a body: what a genesis admits of space, beside the
    /// body definitions.
    pub fn is_space_declaration(&self) -> bool {
        matches!(self, FactPayload::PlaceBodyDeclared { .. })
    }

    /// Whether this declares a part of the population of the starting state: what a genesis
    /// admits of the population.
    pub fn is_population_declaration(&self) -> bool {
        matches!(
            self,
            FactPayload::OrganizationDeclared { .. }
                | FactPayload::PlaceAuthorityDeclared { .. }
                | FactPayload::PopulationCategoryDefined { .. }
                | FactPayload::PopulationConsumptionDefined { .. }
                | FactPayload::PopulationDepartureDefined { .. }
                | FactPayload::PopulationWeightDefined { .. }
                | FactPayload::PopulationDemographyDefined { .. }
                | FactPayload::CohortDeclared { .. }
                | FactPayload::CohortChildrenDeclared { .. }
        )
    }

    /// Whether the population component validates this fact: a declaration or a movement.
    pub fn is_population(&self) -> bool {
        self.is_population_declaration()
            || matches!(
                self,
                FactPayload::CohortMembersMoved { .. }
                    | FactPayload::CohortMembersEntered { .. }
                    | FactPayload::CohortMembersLeft { .. }
            )
    }

    /// Whether the schema of this type lists `intent-validator` in
    /// `x-emitters`.
    pub fn is_emitted_by_intent_validator(&self) -> bool {
        matches!(self, FactPayload::Declared(fact)
            if fact.fact.name == "character.projectile.hit"
                || fact.fact.name == crate::commerce::CLERK_HIT
                || fact.fact.name == "character.uniform.taken"
                || fact.fact.name == "character.outfit.changed"
                || fact.fact.name == crate::quest::ACCEPTED
                || fact.fact.name == crate::quest::REPLY_ENTRUSTED
                || fact.fact.name == crate::quest::DELIVERED
                || fact.fact.name == crate::quest::HUNTED
                || [
                    crate::interception::ENDED,
                    crate::interception::BOUNTY,
                    crate::interception::WOUNDED,
                ]
                .contains(&fact.fact.name.as_str()))
            || matches!(
                self,
                FactPayload::LogbookEntryRecorded { .. }
                    | FactPayload::CharacterRoomChanged { .. }
                    | FactPayload::CrewOrderAccepted { .. }
                    | FactPayload::CrewOrderEnded { .. }
                    | FactPayload::SystemControlSetAccepted { .. }
                    | FactPayload::PersonalItemTransferred { .. }
                    | FactPayload::PersonalItemEquipmentChanged { .. }
            )
    }

    /// Whether the schema of this type lists `world-engine` in `x-emitters`.
    #[cfg(feature = "test-support")]
    pub fn is_emitted_by_world_engine(&self) -> bool {
        self.is_creation()
            || self.is_definition()
            || self.is_population()
            || self.is_space_declaration()
            || matches!(
                self,
                FactPayload::VesselDepartureOccurred { .. }
                    | FactPayload::PlaceLayoutMaterialized { .. }
                    | FactPayload::EntityCreated { .. }
                    | FactPayload::EntityDestroyed { .. }
                    | FactPayload::RegionIdBlockAssigned { .. }
                    | FactPayload::CharacterRoomChanged { .. }
                    | FactPayload::CrewWatchHandedOver { .. }
                    | FactPayload::CrewOrderEnded { .. }
                    | FactPayload::CrewWatchReliefLate { .. }
            )
    }
}

/// Content of a `region.checkpointed` fact, seen through the `Payload` trait.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckpointData {
    pub world_time_ms: i64,
    pub region_tick: u64,
    /// SHA-256 of the canonical state, lowercase hexadecimal.
    pub state_hash: String,
}

/// What the fact log, the hash chain and the snapshots need to know of a
/// payload. `FactPayload` is the payload of the real world; another world
/// (the provisional toy world, for example) brings its own type and gets its
/// own log, chain and replay without touching the kernel. The checkpoint is
/// part of the contract: every payload type can carry one (JI-I10).
pub trait Payload: Serialize + Clone + core::fmt::Debug + PartialEq + Eq {
    /// Fact type name (`domain.object.past_verb`).
    fn fact_type(&self) -> &str;
    /// Version of the type, written in the envelope.
    fn type_version(&self) -> u32;
    fn kind(&self) -> FactKind;
    /// The checkpoint carried by this payload, if it is one.
    fn as_checkpoint(&self) -> Option<CheckpointData>;
    /// The payload of a checkpoint with this content.
    fn checkpoint(data: CheckpointData) -> Self;
}

impl Payload for FactPayload {
    fn fact_type(&self) -> &str {
        FactPayload::fact_type(self)
    }
    fn type_version(&self) -> u32 {
        FactPayload::type_version(self)
    }
    fn kind(&self) -> FactKind {
        FactPayload::kind(self)
    }
    fn as_checkpoint(&self) -> Option<CheckpointData> {
        match self {
            FactPayload::RegionCheckpointed {
                world_time_ms,
                region_tick,
                state_hash,
            } => Some(CheckpointData {
                world_time_ms: *world_time_ms,
                region_tick: *region_tick,
                state_hash: state_hash.clone(),
            }),
            _ => None,
        }
    }
    fn checkpoint(data: CheckpointData) -> Self {
        FactPayload::RegionCheckpointed {
            world_time_ms: data.world_time_ms,
            region_tick: data.region_tick,
            state_hash: data.state_hash,
        }
    }
}

/// What produced a fact (`produced_by` of the envelope).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Producer {
    /// Identifier of an intention.
    Intent(String),
    /// A rule, in the version that was applied.
    #[cfg_attr(not(feature = "test-support"), allow(dead_code))]
    Rule { key: String, version: u64 },
}

/// A recorded fact. Fields are private-by-API: the log only hands out `&Fact`,
/// so a recorded fact is never modified (JI-I1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fact<P = FactPayload> {
    pub(crate) id: String,
    pub(crate) tick: u64,
    pub(crate) sequence: u32,
    pub(crate) executor: Option<EntityId>,
    pub(crate) causation: Option<String>,
    pub(crate) produced_by: Option<Producer>,
    pub(crate) payload: P,
    /// Hash of the previous fact of the region; for the first one, the hash of
    /// the journal header (JI-I2).
    pub(crate) prev_hash: Hash,
}

impl Fact {
    /// An object of the zero state of a world in the form of the fact that would have created
    /// it, at tick 0 (`docs/decisions/2026-12-03-etat-zero-du-monde.md`). It is never recorded:
    /// a reader that rebuilds a world from its zero state follows it before the FactLog.
    pub fn of_zero_state(payload: FactPayload) -> Self {
        Fact {
            id: String::new(),
            tick: 0,
            sequence: 0,
            executor: None,
            causation: None,
            produced_by: None,
            payload,
            prev_hash: Hash([0; 32]),
        }
    }

    /// Whether this fact is an object of the zero state: a recorded fact always has an id.
    pub fn is_of_zero_state(&self) -> bool {
        self.id.is_empty()
    }
}

/// A string or `null`, in canonical form.
fn write_optional_string(value: Option<&str>, out: &mut String) {
    match value {
        Some(s) => canonical::write_string(s, out),
        None => out.push_str("null"),
    }
}

impl<P: Payload> Fact<P> {
    /// Hash of the previous fact of the region (the header for the first one).
    pub fn prev_hash(&self) -> Hash {
        self.prev_hash
    }

    /// Canonical JSON of the fact (JI-I3): the envelope fields held so far
    /// plus the payload. `world_time`, `place`, `orderer`, `correlation_id`
    /// and `emitter` of the envelope enter with their own steps.
    pub fn canonical_bytes(&self) -> Result<Vec<u8>, CanonicalError> {
        // Written directly, in the byte order of the keys (CD-I1, CD-I3).
        let mut out = String::with_capacity(256);
        out.push_str("{\"causation_id\":");
        write_optional_string(self.causation.as_deref(), &mut out);
        out.push_str(",\"envelope_version\":1,\"executor\":");
        match self.executor {
            Some(executor) => canonical::write_int(executor.0, &mut out),
            None => out.push_str("null"),
        }
        out.push_str(",\"id\":");
        canonical::write_string(&self.id, &mut out);
        out.push_str(",\"kind\":");
        canonical::write_string(self.payload.kind().as_str(), &mut out);
        out.push_str(",\"payload\":");
        canonical::write_canonical(&self.payload, &mut out)?;
        out.push_str(",\"prev_hash\":");
        canonical::write_string(&self.prev_hash.to_hex(), &mut out);
        out.push_str(",\"produced_by\":");
        match &self.produced_by {
            Some(Producer::Rule { key, version }) => {
                out.push_str("{\"key\":");
                canonical::write_string(key, &mut out);
                out.push_str(",\"kind\":\"rule\",\"version\":");
                canonical::write_int(*version, &mut out);
                out.push('}');
            }
            _ => write_optional_string(self.produced_by(), &mut out),
        }
        out.push_str(",\"sequence\":");
        canonical::write_int(self.sequence, &mut out);
        out.push_str(",\"tick\":");
        canonical::write_int(self.tick, &mut out);
        out.push_str(",\"type\":");
        canonical::write_string(self.fact_type(), &mut out);
        out.push_str(",\"type_version\":");
        canonical::write_int(self.payload.type_version(), &mut out);
        out.push('}');
        Ok(out.into_bytes())
    }

    /// SHA-256 of the canonical JSON of the fact.
    pub fn hash(&self) -> Result<Hash, CanonicalError> {
        Ok(Hash::of(&self.canonical_bytes()?))
    }

    /// `<region>-t<tick, 15 digits>-<sequence, 8 digits>`.
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn tick(&self) -> u64 {
        self.tick
    }
    /// Order number within the tick, starting at 0.
    pub fn sequence(&self) -> u32 {
        self.sequence
    }
    /// Entity that performed the action, if any.
    pub fn executor(&self) -> Option<EntityId> {
        self.executor
    }
    /// Identifier of the fact that caused this one, if any (`causation_id`).
    pub fn causation(&self) -> Option<&str> {
        self.causation.as_deref()
    }
    /// Identifier of the intention that produced this fact, if any
    /// (`produced_by` of the envelope, kind `player_intent`/`npc_intent`).
    pub fn produced_by(&self) -> Option<&str> {
        match &self.produced_by {
            Some(Producer::Intent(id)) => Some(id),
            _ => None,
        }
    }
    /// Key and version of the rule that produced this fact, if any (`produced_by` of the
    /// envelope, kind `rule`).
    pub fn produced_by_rule(&self) -> Option<(&str, u64)> {
        match &self.produced_by {
            Some(Producer::Rule { key, version }) => Some((key, *version)),
            _ => None,
        }
    }
    pub fn payload(&self) -> &P {
        &self.payload
    }
    pub fn fact_type(&self) -> &str {
        self.payload.fact_type()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The variant comes from the type carried by the envelope, never from
    /// trying the variants in order: `place.creation.completed` would accept
    /// the `place` field of a character payload and ignore the others.
    #[test]
    fn the_envelope_type_chooses_the_variant() {
        let json = r#"{"character":2,"name":"Alma","place":1,"reason":"fresh_start"}"#;
        let payload = FactPayload::deserialize_typed(
            "character.creation.completed",
            1,
            &mut serde_json::Deserializer::from_str(json),
        )
        .unwrap();
        assert_eq!(
            payload,
            FactPayload::CharacterCreationCompleted {
                character: EntityId(2),
                name: String::from("Alma"),
                place: EntityId(1),
                reason: String::from("fresh_start"),
            }
        );
    }

    #[test]
    fn payload_serializes_as_the_bare_schema_object() {
        let mut params = MessageParams::new();
        params.insert(String::from("base"), String::from("B1"));
        let payload = FactPayload::LogbookEntryRecorded {
            logbook: EntityId(1),
            category: String::from("navigation"),
            author: EntityId(3),
            content: EntryContent::Robot {
                message_id: String::from("takeoff"),
                params,
            },
        };
        let json = serde_json::to_string(&payload).unwrap();
        assert_eq!(
            json,
            r#"{"logbook":1,"category":"navigation","author":3,"message_id":"takeoff","params":{"base":"B1"}}"#
        );
    }

    fn read(fact_type: &str, version: u32, json: &str) -> Result<FactPayload, serde_json::Error> {
        FactPayload::deserialize_typed(
            fact_type,
            version,
            &mut serde_json::Deserializer::from_str(json),
        )
    }

    #[test]
    fn a_payload_that_does_not_match_its_type_is_refused() {
        // A place payload read as a character: `character` is missing.
        assert!(
            read(
                "character.creation.completed",
                1,
                r#"{"place":1,"reason":"fresh_start"}"#
            )
            .is_err()
        );
        // A character payload read as a place: `character` is an unknown field.
        assert!(
            read(
                "place.creation.completed",
                1,
                r#"{"character":2,"name":"Alma","place":1,"reason":"fresh_start"}"#
            )
            .is_err()
        );
    }

    #[test]
    fn an_unknown_type_or_version_is_refused() {
        let json = r#"{"place":1,"reason":"fresh_start"}"#;
        assert!(read("place.creation.completed", 1, json).is_ok());
        assert!(read("place.creation.completed", 2, json).is_err());
        assert!(read("place.destroyed", 1, json).is_err());
    }

    #[test]
    fn a_serialized_payload_is_read_back_with_its_type() {
        let payload = FactPayload::VesselDepartureOccurred {
            vessel: EntityId(3),
            base: String::from("B1"),
        };
        let json = serde_json::to_string(&payload).unwrap();
        assert_eq!(read(payload.fact_type(), 1, &json).unwrap(), payload);
    }
}
