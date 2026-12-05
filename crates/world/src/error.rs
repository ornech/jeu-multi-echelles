//! Loader errors. No displayable text (A12): a cause identifier and the
//! place in the data (file, line, column) that the caller may translate.

use kernel::{GenesisError, ZeroStateError};

/// Where in the data an error was found. `line` is the 1-based rank of the
/// row in the array of the file; `column` is the name of the column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Location {
    pub file: String,
    pub line: Option<usize>,
    pub column: Option<String>,
}

/// Why the data was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cause {
    /// A file or a directory could not be read.
    Unreadable,
    /// A schema of `schemas/tables/` is not a valid schema.
    SchemaInvalid,
    /// The file is not JSON.
    NotJson,
    /// The file is JSON but not an array of rows.
    NotAnArray,
    /// The file name matches no table of its scope.
    UnknownTable,
    /// The name of a sheet is not its identifier.
    SheetNameMismatch,
    /// The row is not an object.
    RowNotAnObject,
    /// The row has a column the table does not have.
    UnknownColumn,
    /// A mandatory link is absent or null.
    MissingMandatoryLink,
    /// The value does not fit the schema of its column.
    SchemaViolation,
    /// Two rows carry the same identifier (globally unique in the world).
    DuplicateIdentifier,
    /// Two rows carry the same value in a column declared unique.
    UniqueViolation,
    /// A link designates no row of the table it must designate.
    DanglingReference,
    /// A link designates a row of another table than the one it must designate.
    WrongTable,
    /// A link designates a row created after the row that cites it.
    HigherRank,
    /// A vessel has two owners or none (MCD-7).
    OwnerNotExactlyOne,
    /// A vessel is not in exactly one of moored, holding and in flight (MCD-8).
    MooringNotExactlyOne,
    /// A vessel in flight cannot be registered: the fact needs its berth.
    NotMooredAtCreation,
    /// A vessel module carried by a planned system has another category.
    CategoryMismatch,
    /// A component state differs from the initial state of its model.
    StateMismatch,
    /// A vessel module declares no value of a property required of every module.
    RequiredPropertyMissing,
    /// The catalogue defines no creation reason other than the bootstrap one.
    NoCreationReason,
    /// A place constituted by a vessel carries its own name: it takes the vessel's (one source).
    PlaceNamedTwice,
    /// A place that no vessel constitutes has no name.
    PlaceWithoutName,
    /// A character has no name (world data, not translated).
    CharacterWithoutName,
    /// A sourced value has no status or no source (a value of the world is never anonymous).
    ValueWithoutStatusOrSource,
    /// A row breaks a constraint its table schema declares.
    ConstraintViolation,
    /// The deck plan of a vessel class breaks the rules of its shape.
    PlanInvalid,
    /// The starting genre of the presence is absent from the plan of a class, or there twice.
    PresenceStartAmbiguous,
    /// The day plan of the routine has not exactly one watch and one rest segment, or its fixed
    /// segments exceed a day, or the order convention is missing.
    RoutineInvalid,
    /// A value cannot become the field of its fact.
    FactMalformed,
    /// A starting market line lacks an attribute.
    MarketIncompleteLine,
    /// An active rule has no file, or its file has another key or version.
    RuleUnavailable,
    /// The rule loader refused an active rule or one of the fact types.
    RuleRefused(rule_loader::LoadError),
    /// The kernel refused the facts.
    Genesis(GenesisError),
    /// The kernel refused the zero state of the starting world.
    ZeroState(ZeroStateError),
    /// The zero state rebuilt from the files has not the fingerprint of the checkpoint of tick 0.
    ZeroStateMismatch,
}

impl Cause {
    /// Cause identifier (`domain.cause`), never a text.
    pub fn id(&self) -> &'static str {
        match self {
            Cause::Unreadable => "world.unreadable",
            Cause::SchemaInvalid => "world.schema_invalid",
            Cause::NotJson => "world.not_json",
            Cause::NotAnArray => "world.not_an_array",
            Cause::UnknownTable => "world.unknown_table",
            Cause::SheetNameMismatch => "world.sheet_name_mismatch",
            Cause::RowNotAnObject => "world.row_not_an_object",
            Cause::UnknownColumn => "world.unknown_column",
            Cause::MissingMandatoryLink => "world.missing_mandatory_link",
            Cause::SchemaViolation => "world.schema_violation",
            Cause::DuplicateIdentifier => "world.duplicate_identifier",
            Cause::UniqueViolation => "world.unique_violation",
            Cause::DanglingReference => "world.dangling_reference",
            Cause::WrongTable => "world.wrong_table",
            Cause::HigherRank => "world.higher_rank",
            Cause::OwnerNotExactlyOne => "world.owner_not_exactly_one",
            Cause::MooringNotExactlyOne => "world.mooring_not_exactly_one",
            Cause::NotMooredAtCreation => "world.not_moored_at_creation",
            Cause::CategoryMismatch => "world.category_mismatch",
            Cause::StateMismatch => "world.state_mismatch",
            Cause::RequiredPropertyMissing => "world.required_property_missing",
            Cause::NoCreationReason => "world.no_creation_reason",
            Cause::PlaceNamedTwice => "world.place_named_twice",
            Cause::PlaceWithoutName => "world.place_without_name",
            Cause::CharacterWithoutName => "world.character_without_name",
            Cause::ValueWithoutStatusOrSource => "world.value_without_status_or_source",
            Cause::ConstraintViolation => "world.constraint_violation",
            Cause::PlanInvalid => "world.vessel_class_plan_invalid",
            Cause::PresenceStartAmbiguous => "world.presence_start_ambiguous",
            Cause::RoutineInvalid => "world.routine_invalid",
            Cause::FactMalformed => "world.fact_malformed",
            Cause::MarketIncompleteLine => "market_incomplete_line",
            Cause::RuleUnavailable => "world_rule_unavailable",
            Cause::RuleRefused(error) => error.cause.code(),
            Cause::Genesis(_) => "world.genesis_refused",
            Cause::ZeroState(error) => error.code().unwrap_or("world.zero_state_refused"),
            Cause::ZeroStateMismatch => "genesis.zero_state_mismatch",
        }
    }
}

/// The first error found: its cause and, when it is in a file, where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadError {
    pub cause: Cause,
    pub location: Option<Location>,
}

impl LoadError {
    pub(crate) fn new(cause: Cause) -> Self {
        LoadError {
            cause,
            location: None,
        }
    }

    pub fn at(cause: Cause, file: &str, line: Option<usize>, column: Option<&str>) -> Self {
        LoadError {
            cause,
            location: Some(Location {
                file: file.to_string(),
                line,
                column: column.map(str::to_string),
            }),
        }
    }
}
