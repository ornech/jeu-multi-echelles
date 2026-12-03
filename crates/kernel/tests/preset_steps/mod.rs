//! Steps of `prereglages.feature` (`specs/noyau/classes-et-prereglages.md`): a class sheet's
//! empty mass, slots and module places; a preset; and the vessels that follow them. The models
//! and their values are those of `cargo_steps`.

use std::collections::BTreeMap;

use cucumber::{gherkin::Step, given, then, when};
use kernel::{
    ComponentSpec, CreationError, DefinitionError, FactPayload, ModuleSpec, Owner, PresetCategory,
    PresetSystem, SubmitError, SystemSlot, SystemSpec,
};

use crate::{KernelWorld, cargo_steps, common};

/// The one category every sort of the scenario belongs to.
const FITTING: &str = "test_fitting";

/// A class the scenario declared: the categories a vessel of that class cites.
#[derive(Clone, Debug)]
struct Class {
    categories: Vec<String>,
}

/// What the steps remember between the sentences of a scenario.
#[derive(Debug, Default)]
pub struct Presets {
    classes: BTreeMap<String, Class>,
    /// Class, systems and modules of each declared preset, by name.
    presets: BTreeMap<String, (String, Vec<PresetCategory>, Vec<String>)>,
    /// The preset the last sentence declared, for the sentence that adds its modules.
    last_preset: Option<String>,
    /// Code of the last refusal, and the size of the log before the attempt.
    refusal: Option<&'static str>,
    facts_before: usize,
}

/// The code of a refusal of this feature.
fn code(error: &SubmitError) -> &'static str {
    match error {
        SubmitError::Definition(DefinitionError::PresetSlotsExceeded) => {
            "vessel_preset_slots_exceeded"
        }
        SubmitError::Definition(DefinitionError::PresetCategoryAbsent) => {
            "vessel_preset_category_absent"
        }
        SubmitError::Definition(DefinitionError::PresetPlacesExceeded) => {
            "vessel_preset_places_exceeded"
        }
        SubmitError::Creation(CreationError::SlotsExceeded) => "vessel_slots_exceeded",
        SubmitError::Creation(CreationError::PlacesExceeded) => "vessel_places_exceeded",
        other => panic!("{other:?}"),
    }
}

/// The class the scenario declared.
fn class<'a>(world: &'a KernelWorld, name: &str) -> &'a Class {
    world
        .presets
        .classes
        .get(name)
        .unwrap_or_else(|| panic!("unknown class {name}"))
}

#[given(
    expr = "une classe {string} de masse à vide {int} avec {int} places de module et ces emplacements"
)]
fn vessel_class(world: &mut KernelWorld, name: String, empty_mass: i64, places: u32, step: &Step) {
    world.ensure_catalog();
    let table = step.table.as_ref().expect("a table of slots");
    let mut slots = Vec::new();
    for row in table.rows.iter().skip(1) {
        slots.push(SystemSlot {
            sort: row[0].clone(),
            category: FITTING.to_string(),
            count: row[1].parse().expect("a whole number"),
        });
    }
    let categories = vec![FITTING.to_string()];
    cargo_steps::record(
        world,
        FactPayload::VesselClassDefined {
            vessel_class: name.clone(),
            designation: format!("vessel_class.{name}"),
            categories: categories.clone(),
            slots,
            module_places: places,
            plan: common::plan(),
            reason: common::reason(),
            dockable: None,
        },
    );
    cargo_steps::record(
        world,
        FactPayload::VesselClassPropertyDeclared {
            vessel_class: name.clone(),
            property: "mass".to_string(),
            value: empty_mass,
            reason: common::reason(),
        },
    );
    world.presets.classes.insert(name, Class { categories });
}

#[given(expr = "la classe {string} admet {int} caissons")]
fn class_containers(world: &mut KernelWorld, name: String, count: i64) {
    class(world, &name);
    cargo_steps::record(
        world,
        FactPayload::VesselClassPropertyDeclared {
            vessel_class: name,
            property: "container_slots".to_string(),
            value: count,
            reason: common::reason(),
        },
    );
}

#[given(expr = "un préréglage {string} de la classe {string} avec ces systèmes")]
fn preset(world: &mut KernelWorld, name: String, class_name: String, step: &Step) {
    class(world, &class_name);
    let table = step.table.as_ref().expect("a table of systems");
    let onboard_systems: Vec<PresetSystem> = table
        .rows
        .iter()
        .skip(1)
        .map(|row| PresetSystem {
            onboard_system: row[0].clone(),
            quantity: row[1].parse().expect("a whole number"),
        })
        .collect();
    let systems = vec![PresetCategory {
        category: FITTING.to_string(),
        onboard_systems,
    }];
    world
        .presets
        .presets
        .insert(name.clone(), (class_name, systems, Vec::new()));
    world.presets.last_preset = Some(name);
}

#[given("ce préréglage emporte ces modules")]
fn preset_modules(world: &mut KernelWorld, step: &Step) {
    let name = world
        .presets
        .last_preset
        .clone()
        .expect("a preset declared before");
    let table = step.table.as_ref().expect("a table of modules");
    let modules = table
        .rows
        .iter()
        .skip(1)
        .map(|row| row[0].clone())
        .collect();
    world.presets.presets.get_mut(&name).expect("the preset").2 = modules;
}

/// Records the preset the scenario declared; the refusal code, if any.
fn define(world: &mut KernelWorld, name: &str) -> Option<&'static str> {
    let (class_name, systems, modules) = world
        .presets
        .presets
        .get(name)
        .cloned()
        .expect("a declared preset");
    world.presets.facts_before = world.kernel.fact_log().len();
    let fact = FactPayload::VesselPresetDefined {
        vessel_preset: name.to_string(),
        vessel_class: class_name,
        designation: format!("vessel_preset.{name}"),
        systems,
        modules,
        reason: common::reason(),
    };
    match world.kernel.record_world_fact(world.tick, fact) {
        Ok(_) => None,
        Err(e) => Some(code(&e)),
    }
}

#[given(expr = "le préréglage {string} est admis")]
fn admitted_preset(world: &mut KernelWorld, name: String) {
    assert_eq!(define(world, &name), None, "the preset must be admitted");
}

#[when(expr = "le préréglage {string} est défini")]
fn define_preset(world: &mut KernelWorld, name: String) {
    world.presets.refusal = define(world, &name);
}

/// Registers a vessel of `class_name` with the models of the table; the refusal, if any.
fn register(
    world: &mut KernelWorld,
    name: &str,
    class_name: &str,
    base: &str,
    step: &Step,
) -> Result<(), &'static str> {
    let categories = class(world, class_name).categories.clone();
    let moored_at = cargo_steps::station(world, base);
    let owner = world.ensure_character(&format!("propriétaire de {name}"));
    let table = step.table.as_ref().expect("a table of modules");
    let vessel_class = class_name.to_string();
    let mut components = Vec::new();
    let mut modules = Vec::new();
    for row in table.rows.iter().skip(1) {
        let model = row[0].clone();
        let quantity: u32 = row[1].parse().expect("a whole number");
        let (category, state) = world.cargo.models[&model].clone();
        for _ in 0..quantity {
            let part = world.fresh_id();
            world
                .cargo
                .modules
                .entry((name.to_string(), model.clone()))
                .or_default()
                .push(part);
            if category.is_empty() {
                modules.push(ModuleSpec {
                    installed_module: part,
                    module: model.clone(),
                    state: state.clone(),
                });
            } else {
                components.push(ComponentSpec {
                    component: part,
                    onboard_system: model.clone(),
                    state: state.clone(),
                });
            }
        }
    }
    let systems = if components.is_empty() {
        Vec::new()
    } else {
        vec![SystemSpec {
            system: world.fresh_id(),
            category: FITTING.to_string(),
            components,
        }]
    };
    let vessel = world.id_of(name);
    let place = world.id_of(&format!("{name} (lieu)"));
    cargo_steps::record(
        world,
        FactPayload::PlaceCreationCompleted {
            place,
            enclosing_place: None,
            name: None,
            reason: common::reason(),
            docks: None,
        },
    );
    world.presets.facts_before = world.kernel.fact_log().len();
    let fact = FactPayload::VesselRegistrationCompleted {
        vessel,
        owner: Owner::Character(owner),
        vessel_class,
        place,
        moored_at,
        permanent_identity: format!("PI-{}", vessel.0),
        name: name.to_string(),
        flag: "reference_flag".to_string(),
        categories,
        systems,
        modules,
        reason: common::reason(),
        dock: None,
    };
    match world.kernel.record_world_fact(world.tick, fact) {
        Ok(recorded) => {
            crate::assert_conforms_to_schema(recorded);
            Ok(())
        }
        Err(e) => Err(code(&e)),
    }
}

#[given(expr = "un vaisseau {string} de la classe {string} amarré à {string} avec ces modules")]
fn vessel(world: &mut KernelWorld, name: String, class_name: String, base: String, step: &Step) {
    world.ensure_catalog();
    register(world, &name, &class_name, &base, step).expect("the vessel is admitted");
}

#[when(
    expr = "un vaisseau {string} est immatriculé dans la classe {string} à {string} avec ces modules"
)]
fn refused_vessel(
    world: &mut KernelWorld,
    name: String,
    class_name: String,
    base: String,
    step: &Step,
) {
    world.ensure_catalog();
    world.presets.refusal = register(world, &name, &class_name, &base, step).err();
}

#[then(expr = "le préréglage est refusé avec le motif {string}")]
fn preset_refused(world: &mut KernelWorld, code: String) {
    assert_eq!(world.presets.refusal, Some(code.as_str()));
    assert_eq!(world.kernel.fact_log().len(), world.presets.facts_before);
}

#[then(expr = "le vaisseau est refusé avec le motif {string}")]
fn vessel_refused(world: &mut KernelWorld, code: String) {
    assert_eq!(world.presets.refusal, Some(code.as_str()));
    assert_eq!(world.kernel.fact_log().len(), world.presets.facts_before);
}
