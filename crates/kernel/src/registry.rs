//! Registries as data: creation reasons, interface types, vessel recipes.
//! Slices of `&'static` values: no allocation, fixed at compile time, and
//! readable by the validator and the tests alike.

use crate::creation::EntityKind;
use serde::{Deserialize, Serialize};

/// Category of a system of a vessel: the ten of
/// `docs/decisions/2026-11-20-systemes-vaisseau.md`, section 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SystemCategory {
    Propulsion,
    Power,
    HeatRejection,
    LifeSupport,
    StructureArmor,
    SensorsComms,
    Navigation,
    Cargo,
    Medical,
    Security,
}

/// A component of a recipe system, with the initial state of its type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecipeComponent {
    pub label: &'static str,
    pub initial_state: &'static str,
}

/// A system of a recipe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecipeSystem {
    pub category: SystemCategory,
    pub components: &'static [RecipeComponent],
}

/// Recipe of a vessel type. Documented fiction (R5 of
/// `docs/decisions/2026-11-22-constitution-et-frontiere-des-regles.md`):
/// no source gives the composition of a vessel; provisional.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VesselRecipe {
    pub vessel_type: &'static str,
    pub systems: &'static [RecipeSystem],
}

/// Creation reasons (`reason`): identifiers, never texts (A12).
pub const CREATION_REASONS: &[&str] = &["reference_world", "fresh_start"];

/// Interface types (`2026-11-21-acces-interfaces-topologie.md`).
pub const INTERFACE_TYPES: &[&str] = &["vessel", "door", "terminal"];

/// A category of logbook entry, with the fact types a character may claim in
/// it (`docs/decisions/2026-11-22-entrees-structurees-du-journal.md`, point 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntryCategory {
    pub id: &'static str,
    /// Claimable fact types (`claimable`): each must have a schema.
    pub claimable: &'static [&'static str],
}

/// Registry of entry categories. PROVISIONAL: the decision names navigation,
/// damage, cargo and watch; only the fact types that have a schema today are
/// listed, so damage, cargo and watch claim nothing yet (cargo: a money transfer is
/// not a movement of cargo; see the cargo view in the roadmap). The list is to be completed
/// by JF with the fact types of the rules to come.
pub const ENTRY_CATEGORIES: &[EntryCategory] = &[
    EntryCategory {
        id: "navigation",
        claimable: &["vessel.departure.occurred"],
    },
    EntryCategory {
        id: "damage",
        claimable: &[],
    },
    EntryCategory {
        id: "cargo",
        claimable: &[],
    },
    EntryCategory {
        id: "watch",
        claimable: &[],
    },
];

const fn one(label: &'static str) -> RecipeComponent {
    RecipeComponent {
        label,
        initial_state: "operational",
    }
}

const fn system(category: SystemCategory, components: &'static [RecipeComponent]) -> RecipeSystem {
    RecipeSystem {
        category,
        components,
    }
}

/// Vessel recipes: one system per category (systemes-vaisseau, section 1),
/// two levels only (system, main components).
///
/// DATA STATUS: `light_freighter` is documented fiction, provisional (R5).
/// Its composition has no source yet; it is to be sourced together with the
/// rules of the vessel. Until then it must not be read as a game rule.
pub const VESSEL_RECIPES: &[VesselRecipe] = &[VesselRecipe {
    vessel_type: "light_freighter",
    systems: &[
        system(
            SystemCategory::Propulsion,
            &[one("fusion_reactor"), one("thruster")],
        ),
        system(SystemCategory::Power, &[one("generator")]),
        system(SystemCategory::HeatRejection, &[one("radiator")]),
        system(SystemCategory::LifeSupport, &[one("recycler")]),
        system(SystemCategory::StructureArmor, &[one("hull")]),
        system(SystemCategory::SensorsComms, &[one("antenna")]),
        system(SystemCategory::Navigation, &[one("flight_computer")]),
        system(SystemCategory::Cargo, &[one("hold")]),
        system(SystemCategory::Medical, &[one("infirmary")]),
        system(SystemCategory::Security, &[one("airlock_control")]),
    ],
}];

/// Nature of a claim parameter, as the schema of the type claimed states it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamKind {
    /// Entity identifier (JSON integer) of an entity of this kind
    /// (`x-entity-kind` in the schema).
    Entity(EntityKind),
    /// Non-empty text (JSON string, `minLength` 1).
    Text,
}

/// Parameters of the claimable fact types: the exact names a claim must
/// carry, and the nature of each value. Mirrors the required properties and
/// types of the schemas of `schemas/facts/`; the kernel is `no_std` and does
/// not read the schemas at run time, a test compares the two so that there
/// are never two truths. Every claimable type of `ENTRY_CATEGORIES` has a
/// line here (tested).
pub const CLAIM_PARAMS: &[(&str, &[(&str, ParamKind)])] = &[(
    "vessel.departure.occurred",
    &[
        ("vessel", ParamKind::Entity(EntityKind::Vessel)),
        ("base", ParamKind::Text),
    ],
)];
