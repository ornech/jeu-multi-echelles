//! Steps of `cargaison.feature`: properties, models, vessels, market lines and containers are
//! recorded as facts, and the kernel is asked. Station and vessel names are those of the other
//! steps.

use std::collections::BTreeMap;

use cucumber::{gherkin::Step, given, then, when};
use kernel::{
    Aggregation, CargoContent, ComponentSpec, Emitter, EntityId, FactPayload, LedgerDirection,
    ModuleSpec, Owner, PropertyValue, SubmitError, SystemSlot, SystemSpec, TypeRef,
};

use crate::{KernelWorld, QueryResult, assert_conforms_to_schema, common, market_support};

/// Class code of the only good of the scenarios.
pub(crate) const SUGAR: i64 = 2;
/// A deadline no scenario reaches.
const NEVER_MS: i64 = 1_000_000 * market_support::TICK_MS;

#[derive(Debug, Default)]
pub struct Cargo {
    /// Components of each module of a vessel, by (vessel, model), in installation order.
    pub(crate) modules: BTreeMap<(String, String), Vec<EntityId>>,
    /// Category and initial state of the models of the scenario; an empty category is a module.
    pub(crate) models: BTreeMap<String, (String, String)>,
    /// Number of containers the class of the scenario admits, read from the table.
    pub(crate) container_slots: Option<i64>,
    /// Containers the scenario declared or tried to declare.
    containers: Vec<EntityId>,
    /// Stations whose account the scenario opened, once the credits are defined.
    pub(crate) accounts: Vec<EntityId>,
    pub(crate) credits_open: bool,
    /// Stations with a sugar line.
    pub(crate) stations: Vec<i64>,
    market_open: bool,
    /// Code of the refusal of the last movement, and the size of the log before it.
    pub(crate) refusal: Option<&'static str>,
    pub(crate) facts_before: usize,
}

pub(crate) fn record(world: &mut KernelWorld, fact: FactPayload) {
    world.record(fact);
    let recorded = world.kernel.fact_log().iter().next_back().expect("a fact");
    assert_conforms_to_schema(recorded);
}

#[given("ces propriétés de modules")]
fn properties(world: &mut KernelWorld, step: &Step) {
    let table = step.table.as_ref().expect("a table of properties");
    define_properties(world, &table.rows);
}

/// The properties of a table, its header first.
pub(crate) fn define_properties(world: &mut KernelWorld, rows: &[Vec<String>]) {
    world.ensure_catalog();
    for row in rows.iter().skip(1) {
        let aggregation = match row[2].as_str() {
            "somme" => Aggregation::Sum,
            "minimum" => Aggregation::Minimum,
            other => panic!("unknown aggregation {other}"),
        };
        record(
            world,
            FactPayload::PropertyDefined {
                property: row[0].clone(),
                designation: format!("property.{}", row[0]),
                unit: row[1].clone(),
                aggregation,
                required: row[3] == "oui",
                reason: common::reason(),
            },
        );
    }
    // The catalogue names the properties of a hold once both are defined, as the data does.
    let defined = |name: &str| rows.iter().skip(1).any(|row| row[0] == name);
    if market_support::CARGO_CONVENTION
        .iter()
        .all(|name| defined(name))
    {
        record(world, market_support::cargo_convention(common::reason()));
    }
}

/// A model of the test catalogue keeps its definition; another one is defined here with the
/// values of the table. The hold and the infirmary are spaces (modules), the others systems.
#[given("ces modules de vaisseau avec leurs valeurs")]
fn models(world: &mut KernelWorld, step: &Step) {
    let table = step.table.as_ref().expect("a table of models");
    define_models(world, &table.rows);
}

/// The models of a table, its header first.
pub(crate) fn define_models(world: &mut KernelWorld, rows: &[Vec<String>]) {
    world.ensure_catalog();
    let header = &rows[0];
    for row in rows.iter().skip(1) {
        let model = row[0].clone();
        let known = common::definitions()
            .into_iter()
            .find_map(|fact| match fact {
                FactPayload::VesselSystemDefined {
                    onboard_system,
                    initial_state,
                    ..
                } if onboard_system == model => Some(("test_fitting".to_string(), initial_state)),
                FactPayload::VesselModuleDefined {
                    module,
                    initial_state,
                    ..
                } if module == model => Some((String::new(), initial_state)),
                _ => None,
            });
        let mut properties = Vec::new();
        let mut slots = None;
        for (property, cell) in header.iter().zip(row).skip(1) {
            if cell.is_empty() {
                continue;
            }
            let value = cell.parse().expect("a whole number");
            if property == "container_slots" {
                slots = Some(value);
            } else {
                properties.push(PropertyValue {
                    property: property.clone(),
                    value,
                });
            }
        }
        let definition = known.unwrap_or_else(|| {
            let state = "test_state".to_string();
            let module = matches!(model.as_str(), "hold" | "infirmary");
            let fact = if module {
                FactPayload::VesselModuleDefined {
                    module: model.clone(),
                    designation: format!("module.{model}"),
                    initial_state: state.clone(),
                    properties,
                    screen: None,
                    reason: common::reason(),
                }
            } else {
                FactPayload::VesselSystemDefined {
                    onboard_system: model.clone(),
                    designation: format!("onboard_system.{model}"),
                    sort: model.clone(),
                    initial_state: state.clone(),
                    properties,
                    screen: None,
                    reason: common::reason(),
                }
            };
            record(world, fact);
            let category = if module {
                String::new()
            } else {
                "test_fitting".to_string()
            };
            (category, state)
        });
        world.cargo.models.insert(model.clone(), definition);
        if let Some(slots) = slots {
            world.cargo.container_slots = Some(slots);
        }
    }
}

/// The place of a station, created once.
pub(crate) fn station(world: &mut KernelWorld, name: &str) -> EntityId {
    station_with_docks(world, name, None)
}

/// The place of a station whose docks are counted or not, created once.
pub(crate) fn station_with_docks(
    world: &mut KernelWorld,
    name: &str,
    docks: Option<u32>,
) -> EntityId {
    world.ensure_catalog();
    let fresh = !world.ids.contains_key(name);
    let place = world.id_of(name);
    if fresh {
        record(
            world,
            FactPayload::PlaceCreationCompleted {
                place,
                enclosing_place: None,
                name: Some(name.to_string()),
                reason: common::reason(),
                docks,
            },
        );
    }
    place
}

/// A vessel of its own type: a slot per sort it carries, a module place per module.
#[given(expr = "un vaisseau {string} amarré à {string} avec ces modules")]
fn vessel(world: &mut KernelWorld, name: String, base: String, step: &Step) {
    let table = step.table.as_ref().expect("a table of modules");
    let berth = Berth {
        base,
        dock: None,
        dockable: None,
    };
    register_vessel(world, name, &berth, &table.rows);
}

/// Where a vessel is registered, and whether its class can dock.
pub(crate) struct Berth {
    pub(crate) base: String,
    pub(crate) dock: Option<u32>,
    pub(crate) dockable: Option<bool>,
}

/// A vessel with the modules of a table, its header first.
pub(crate) fn register_vessel(
    world: &mut KernelWorld,
    name: String,
    berth: &Berth,
    rows: &[Vec<String>],
) {
    let moored_at = station(world, &berth.base);
    let owner = world.ensure_character(&format!("propriétaire de {name}"));
    let mut slots: Vec<SystemSlot> = Vec::new();
    let mut module_places = 0u32;
    for row in rows.iter().skip(1) {
        let model = row[0].clone();
        let quantity: u32 = row[1].parse().expect("a whole number");
        if quantity == 0 {
            // No module of this model aboard: no slot to declare.
            continue;
        }
        if world.cargo.models[&model].0.is_empty() {
            module_places += quantity;
        } else {
            slots.push(SystemSlot {
                sort: model,
                category: "test_fitting".to_string(),
                count: quantity,
            });
        }
    }
    let vessel_class = format!("test_type.{name}");
    record(
        world,
        FactPayload::VesselClassDefined {
            vessel_class: vessel_class.clone(),
            designation: format!("vessel.{name}"),
            categories: vec!["test_fitting".to_string()],
            slots,
            module_places,
            plan: common::plan(),
            reason: common::reason(),
            dockable: berth.dockable,
        },
    );
    if let Some(value) = world.cargo.container_slots {
        record(
            world,
            FactPayload::VesselClassPropertyDeclared {
                vessel_class: vessel_class.clone(),
                property: "container_slots".to_string(),
                value,
                reason: common::reason(),
            },
        );
    }
    let mut components = Vec::new();
    let mut installed = Vec::new();
    for row in rows.iter().skip(1) {
        let model = row[0].clone();
        let quantity: u32 = row[1].parse().expect("a whole number");
        let (category, state) = world.cargo.models[&model].clone();
        for _ in 0..quantity {
            let part = world.fresh_id();
            world
                .cargo
                .modules
                .entry((name.clone(), model.clone()))
                .or_default()
                .push(part);
            if category.is_empty() {
                installed.push(ModuleSpec {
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
            category: "test_fitting".to_string(),
            components,
        }]
    };
    let vessel = world.id_of(&name);
    let place = world.id_of(&format!("{name} (lieu)"));
    record(
        world,
        FactPayload::PlaceCreationCompleted {
            place,
            enclosing_place: None,
            name: None,
            reason: common::reason(),
            docks: None,
        },
    );
    record(
        world,
        FactPayload::VesselRegistrationCompleted {
            vessel,
            owner: Owner::Character(owner),
            vessel_class,
            place,
            moored_at,
            permanent_identity: format!("PI-{}", vessel.0),
            name,
            flag: "reference_flag".to_string(),
            categories: vec!["test_fitting".to_string()],
            systems,
            modules: installed,
            reason: common::reason(),
            dock: berth.dock,
        },
    );
}

fn inject(world: &mut KernelWorld, name: &str, fields: &[(&str, i64)]) -> Result<(), SubmitError> {
    let fact = TypeRef {
        name: name.into(),
        version: 1,
    };
    let tick = world.tick;
    world.kernel.inject_source_fact(
        tick,
        Emitter::WorldEngine,
        fact,
        market_support::fields(fields),
    )?;
    let recorded = world.kernel.fact_log().iter().next_back().expect("a fact");
    assert_conforms_to_schema(recorded);
    Ok(())
}

/// The fact types, the ledger reasons and the good a market line and its cargo need.
pub(crate) fn open_market(world: &mut KernelWorld) {
    if world.cargo.market_open {
        return;
    }
    world.cargo.market_open = true;
    for id in market_support::REASONS {
        let direction: LedgerDirection = market_support::direction_of(id);
        record(
            world,
            FactPayload::LedgerReasonDefined {
                ledger_reason: id.to_string(),
                designation: format!("ledger_reason.{id}"),
                direction,
                reason: common::reason(),
            },
        );
    }
    record(
        world,
        FactPayload::MarketGoodDefined {
            good: SUGAR,
            designation: "good.sugar".to_string(),
            unit: "unit.kilogram".to_string(),
            freight_tariff: 1_000,
            reason: common::reason(),
        },
    );
    let mut types = market_support::types();
    types.extend(market_support::cargo_types());
    let tick = world.tick;
    world
        .kernel
        .record_rules(tick, types, Vec::new())
        .expect("admitted types");
}

#[given(expr = "à {string} un stock de sucre de {int}")]
fn sugar_stock(world: &mut KernelWorld, name: String, quantity: i64) {
    sugar_line(world, name, quantity, 1_000);
}

/// A sugar line that never reaches a deadline, at a displayed price.
pub(crate) fn sugar_line(world: &mut KernelWorld, name: String, quantity: i64, price: i64) {
    let place = i64::try_from(station(world, &name).0).expect("a small identifier");
    open_market(world);
    let line = market_support::Line {
        station: place,
        good: SUGAR,
        initial_stock: quantity,
        initial_price: price,
        production: 0,
        period_ms: market_support::TICK_MS,
        first_deadline_ms: NEVER_MS,
        reference_demand: 1,
        reference_price: 1_000,
        demand_sensitivity: 0,
        coverage: 1,
        price_sensitivity: 0,
    };
    let tick = world.tick;
    market_support::declare(&mut world.kernel, tick, &line).expect("a line");
    world.cargo.stations.push(place);
}

pub(crate) fn number(world: &mut KernelWorld, name: &str) -> i64 {
    i64::try_from(world.id_of(name).0).expect("a small identifier")
}

fn declare(world: &mut KernelWorld, container: &str, model: &str, vessel: &str) {
    declare_in(world, container, model, 0, vessel);
}

/// Declares a container in the `index`-th installed module of that model (0-based).
fn declare_in(world: &mut KernelWorld, container: &str, model: &str, index: usize, vessel: &str) {
    open_market(world);
    let hold = world.cargo.modules[&(vessel.to_string(), model.to_string())][index];
    let id = number(world, container);
    world.cargo.containers.push(EntityId(id.unsigned_abs()));
    let hold = i64::try_from(hold.0).expect("a small identifier");
    attempt(
        world,
        "cargo.container.declared",
        &[("container", id), ("hold_module", hold)],
    );
}

/// Injects a cargo fact and keeps the refusal, if any.
pub(crate) fn attempt(world: &mut KernelWorld, name: &str, fields: &[(&str, i64)]) {
    world.cargo.facts_before = world.kernel.fact_log().len();
    world.cargo.refusal = match inject(world, name, fields) {
        Ok(()) => None,
        Err(SubmitError::Cargo(refusal)) => Some(refusal.code()),
        Err(SubmitError::Credit(refusal)) => Some(refusal.code()),
        Err(SubmitError::Flight(refusal)) => Some(refusal.code()),
        Err(SubmitError::Supply(refusal)) => Some(refusal.code()),
        Err(SubmitError::Distress(refusal)) => Some(refusal.code()),
        Err(other) => panic!("{name}: {other:?}"),
    };
}

fn movement(world: &mut KernelWorld, name: &str, container: &str, station: &str, quantity: i64) {
    let (container, station) = (number(world, container), number(world, station));
    attempt(
        world,
        name,
        &[
            ("container", container),
            ("station", station),
            ("good", SUGAR),
            ("quantity", quantity),
        ],
    );
}

pub(crate) fn accepted(world: &KernelWorld) {
    assert_eq!(world.cargo.refusal, None, "the setup fact was refused");
}

#[given(expr = "un caisson {string} vide dans la soute de {string}")]
pub(crate) fn empty_container(world: &mut KernelWorld, container: String, vessel: String) {
    declare(world, &container, "hold", &vessel);
    accepted(world);
}

#[given(expr = "un caisson {string} vide dans la soute numéro {int} de {string}")]
fn empty_container_in_hold(
    world: &mut KernelWorld,
    container: String,
    number: usize,
    vessel: String,
) {
    let index = number.checked_sub(1).expect("a 1-based hold number");
    declare_in(world, &container, "hold", index, &vessel);
    accepted(world);
}

#[given(
    expr = "un caisson {string} dans la soute de {string}, chargé de {int} de sucre à {string}"
)]
fn loaded_container(
    world: &mut KernelWorld,
    container: String,
    vessel: String,
    quantity: i64,
    station: String,
) {
    declare(world, &container, "hold", &vessel);
    accepted(world);
    movement(
        world,
        "cargo.container.loaded",
        &container,
        &station,
        quantity,
    );
    accepted(world);
}

#[given(expr = "{int} caissons vides dans la soute de {string}")]
fn empty_containers(world: &mut KernelWorld, count: u32, vessel: String) {
    for rank in 1..=count {
        declare(world, &format!("C{rank}"), "hold", &vessel);
        accepted(world);
    }
}

#[given(expr = "le chargement de {int} de sucre dans {string} à {string} est enregistré")]
#[when(expr = "le chargement de {int} de sucre dans {string} à {string} est enregistré")]
fn loading(world: &mut KernelWorld, quantity: i64, container: String, station: String) {
    movement(
        world,
        "cargo.container.loaded",
        &container,
        &station,
        quantity,
    );
}

#[when(expr = "le déchargement de {int} de sucre de {string} à {string} est enregistré")]
fn unloading(world: &mut KernelWorld, quantity: i64, container: String, station: String) {
    movement(
        world,
        "cargo.container.unloaded",
        &container,
        &station,
        quantity,
    );
}

#[when(expr = "un caisson {string} est déclaré dans la soute de {string}")]
fn declared_in_hold(world: &mut KernelWorld, container: String, vessel: String) {
    declare(world, &container, "hold", &vessel);
}

#[when(expr = "un caisson {string} est déclaré dans la soute numéro {int} de {string}")]
fn declared_in_hold_number(
    world: &mut KernelWorld,
    container: String,
    number: usize,
    vessel: String,
) {
    let index = number.checked_sub(1).expect("a 1-based hold number");
    declare_in(world, &container, "hold", index, &vessel);
}

#[when(expr = "un caisson {string} est déclaré dans le module {string} de {string}")]
fn declared_in_module(world: &mut KernelWorld, container: String, model: String, vessel: String) {
    declare(world, &container, &model, &vessel);
}

#[when(expr = "la propriété {string} de {string} est demandée")]
fn asks_property(world: &mut KernelWorld, property: String, vessel: String) {
    let vessel = world.id_of(&vessel);
    world.facts_before_query = world.kernel.fact_log().len();
    let result = world.kernel.vessel_property(vessel, &property);
    world.query = Some(QueryResult::Property(result));
}

#[then(expr = "la valeur de la propriété est {int}")]
fn property_value(world: &mut KernelWorld, expected: i64) {
    match world.query.as_ref().expect("no query made") {
        QueryResult::Property(found) => assert_eq!(*found, Ok(expected)),
        other => panic!("no property: {other:?}"),
    }
}

pub(crate) fn stock(world: &KernelWorld, station: i64) -> i64 {
    market_support::market(&world.kernel)
        .line(station, SUGAR)
        .expect("a sugar line")
        .stock
}

#[then(expr = "le stock de sucre à {string} est {int}")]
fn stock_is(world: &mut KernelWorld, station: String, expected: i64) {
    let station = number(world, &station);
    assert_eq!(stock(world, station), expected);
}

pub(crate) fn content(world: &mut KernelWorld, container: &str) -> Option<CargoContent> {
    let id = world.id_of(container);
    world
        .kernel
        .cargo_container(id)
        .expect("a declared container")
        .content()
}

#[then(expr = "le caisson {string} contient {int} de sucre")]
fn container_holds(world: &mut KernelWorld, container: String, quantity: i64) {
    let found = content(world, &container).map(|c| (c.good, c.quantity));
    assert_eq!(found, Some((SUGAR, quantity)));
}

#[then(expr = "le caisson {string} est vide")]
fn container_empty(world: &mut KernelWorld, container: String) {
    assert_eq!(content(world, &container), None);
}

#[then(expr = "la quantité totale de sucre est {int}")]
fn total_sugar(world: &mut KernelWorld, expected: i64) {
    let in_stations: i64 = world.cargo.stations.iter().map(|s| stock(world, *s)).sum();
    let in_containers: i64 = world
        .cargo
        .containers
        .iter()
        .filter_map(|id| world.kernel.cargo_container(*id)?.content())
        .filter(|content| content.good == SUGAR)
        .map(|content| content.quantity)
        .sum();
    assert_eq!(in_stations + in_containers, expected);
}

#[then(expr = "la soute de {string} porte {int} caissons")]
fn hold_carries(world: &mut KernelWorld, vessel: String, expected: usize) {
    let hold = world.cargo.modules[&(vessel, "hold".to_string())][0];
    assert_eq!(world.kernel.containers_in(hold).count(), expected);
}

#[then(expr = "le mouvement de cargaison est refusé avec le motif {string}")]
fn movement_refused(world: &mut KernelWorld, reason: String) {
    assert_eq!(world.cargo.refusal, Some(reason.as_str()));
    assert_eq!(world.kernel.fact_log().len(), world.cargo.facts_before);
}
