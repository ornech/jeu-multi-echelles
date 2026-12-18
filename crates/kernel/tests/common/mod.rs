//! Test catalogue: the definition facts come from
//! `tests/data/catalogue-test.json`, read here with `std`. The Rust of the
//! tests names no catalogue identifier: every value is read from the facts
//! (`docs/decisions/2026-11-22-aucune-donnee-du-monde-dans-le-code.md`).
#![allow(dead_code)]

pub mod cabin;

use kernel::{
    BOOTSTRAP_REASON, ClaimableType, ComponentSpec, DeckPiece, DeckPlan, EntityId, FactPayload,
    Kernel, ModuleSpec, PresetCategory, ProtocolLine, SystemSpec,
};

/// A deck plan for the classes the kernel tests define: one bridge and one corridor, no
/// module bay. The kernel carries it without reading it; the loader's rules are tested where
/// the sheets are read.
pub fn plan() -> DeckPlan {
    DeckPlan {
        hull: [10, 4],
        pieces: vec![
            DeckPiece {
                piece: "bridge".to_string(),
                kind: "bridge".to_string(),
                rect: [0, 0, 4, 4],
                category: None,
                private_to_captain: false,
            },
            DeckPiece {
                piece: "corridor".to_string(),
                kind: "corridor".to_string(),
                rect: [4, 1, 6, 2],
                category: None,
                private_to_captain: false,
            },
        ],
        doors: Vec::new(),
        exterior_doors: Vec::new(),
    }
}

/// The definition facts of the test catalogue, in loading order.
pub fn definitions() -> Vec<FactPayload> {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/catalogue-test.json");
    let text = std::fs::read_to_string(path).expect("catalogue-test.json is readable");
    let file: serde_json::Value = serde_json::from_str(&text).expect("catalogue-test.json is JSON");
    file["facts"]
        .as_array()
        .expect("`facts` is an array")
        .iter()
        .map(|fact| {
            let fact_type = fact["type"].as_str().expect("fact type");
            FactPayload::deserialize_typed(fact_type, 1, &fact["payload"])
                .unwrap_or_else(|e| panic!("{fact_type}: {e}"))
        })
        .collect()
}

/// Records the definition facts, as the world engine would before any creation.
pub fn record_catalog(kernel: &mut Kernel, tick: u64) {
    for payload in definitions() {
        kernel
            .record_world_fact(tick, payload)
            .expect("a definition fact of the test catalogue is accepted");
    }
}

/// A fresh kernel whose catalogue is already in the log.
pub fn kernel_with_catalog() -> Kernel {
    let mut kernel = Kernel::new("r1");
    record_catalog(&mut kernel, 1);
    kernel
}

/// Reason of the creation facts: the first reason defined other than the
/// bootstrap one.
pub fn reason() -> String {
    definitions()
        .into_iter()
        .find_map(|p| match p {
            FactPayload::WorldCreationReasonDefined {
                creation_reason, ..
            } if creation_reason != BOOTSTRAP_REASON => Some(creation_reason),
            _ => None,
        })
        .expect("the catalogue defines a creation reason")
}

pub fn interface_type() -> String {
    definitions()
        .into_iter()
        .find_map(|p| match p {
            FactPayload::InterfaceTypeDefined { interface_type, .. } => Some(interface_type),
            _ => None,
        })
        .expect("the catalogue defines an interface type")
}

/// (vessel class, present categories) of the first vessel class defined.
pub fn vessel_class() -> (String, Vec<String>) {
    definitions()
        .into_iter()
        .find_map(|p| match p {
            FactPayload::VesselClassDefined {
                vessel_class,
                categories,
                ..
            } => Some((vessel_class, categories)),
            _ => None,
        })
        .expect("the catalogue defines a vessel class")
}

/// Onboard systems of the first preset, grouped by category.
fn preset_systems() -> Vec<PresetCategory> {
    definitions()
        .into_iter()
        .find_map(|p| match p {
            FactPayload::VesselPresetDefined { systems, .. } => Some(systems),
            _ => None,
        })
        .expect("the catalogue defines a vessel preset")
}

/// Modules of the first preset.
pub fn preset_modules() -> Vec<String> {
    definitions()
        .into_iter()
        .find_map(|p| match p {
            FactPayload::VesselPresetDefined { modules, .. } => Some(modules),
            _ => None,
        })
        .expect("the catalogue defines a vessel preset")
}

/// (version, protocol) of the first robot model version defined.
pub fn model_version() -> (String, Vec<ProtocolLine>) {
    definitions()
        .into_iter()
        .find_map(|p| match p {
            FactPayload::RobotModelVersionDefined {
                model_version,
                protocol,
                ..
            } => Some((model_version, protocol)),
            _ => None,
        })
        .expect("the catalogue defines a model version")
}

fn initial_state_of(model: &str) -> String {
    definitions()
        .into_iter()
        .find_map(|p| match p {
            FactPayload::VesselSystemDefined {
                onboard_system,
                initial_state,
                ..
            } if onboard_system == model => Some(initial_state),
            _ => None,
        })
        .expect("onboard system defined")
}

fn module_state_of(model: &str) -> String {
    definitions()
        .into_iter()
        .find_map(|p| match p {
            FactPayload::VesselModuleDefined {
                module,
                initial_state,
                ..
            } if module == model => Some(initial_state),
            _ => None,
        })
        .expect("module defined")
}

/// Systems of the first preset, as a creation fact carries them: one component per unit of
/// each onboard system. `next_id` supplies entity ids.
pub fn systems(mut next_id: impl FnMut() -> EntityId) -> Vec<SystemSpec> {
    preset_systems()
        .into_iter()
        .map(|group| SystemSpec {
            system: next_id(),
            category: group.category,
            components: group
                .onboard_systems
                .iter()
                .flat_map(|item| (0..item.quantity).map(move |_| item.onboard_system.clone()))
                .map(|model| ComponentSpec {
                    component: next_id(),
                    state: initial_state_of(&model),
                    onboard_system: model,
                })
                .collect(),
        })
        .collect()
}

/// Modules of the first preset, as a creation fact carries them. `next_id` supplies entity ids.
pub fn modules(mut next_id: impl FnMut() -> EntityId) -> Vec<ModuleSpec> {
    preset_modules()
        .into_iter()
        .map(|model| ModuleSpec {
            installed_module: next_id(),
            state: module_state_of(&model),
            module: model,
        })
        .collect()
}

/// Entry categories with their claimable types, in definition order.
pub fn categories() -> Vec<(String, Vec<ClaimableType>)> {
    definitions()
        .into_iter()
        .filter_map(|p| match p {
            FactPayload::LogbookEntryCategoryDefined {
                category,
                claimable,
                ..
            } => Some((category, claimable)),
            _ => None,
        })
        .collect()
}

/// A category that lists at least one claimable type, with that type.
pub fn category_with_claim() -> (String, ClaimableType) {
    categories()
        .into_iter()
        .find_map(|(c, t)| t.into_iter().next().map(|t| (c, t)))
        .expect("a category lists a claimable type")
}

/// A category that lists no claimable type.
pub fn category_without_claim() -> String {
    categories()
        .into_iter()
        .find(|(_, t)| t.is_empty())
        .map(|(c, _)| c)
        .expect("a category lists nothing")
}

/// Parameters the catalogue lists for a claimable type (empty if unlisted).
pub fn claim_params(claim_type: &str) -> Vec<kernel::ClaimableParam> {
    categories()
        .into_iter()
        .flat_map(|(_, types)| types)
        .find(|t| t.fact_type == claim_type)
        .map(|t| t.params)
        .unwrap_or_default()
}

/// A creation reason admitted at genesis (read from the catalogue, not named in code).
pub fn genesis_reason() -> String {
    definitions()
        .into_iter()
        .find_map(|p| match p {
            FactPayload::WorldCreationReasonDefined {
                creation_reason,
                genesis_admitted: true,
                ..
            } => Some(creation_reason),
            _ => None,
        })
        .expect("the catalogue defines a reason admitted at genesis")
}
