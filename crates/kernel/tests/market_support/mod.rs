//! A kernel with a station market, for the acceptance steps and the technical guarantees: fact
//! types of `schemas/facts/`, rules of `regles/` read by the loader.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::path::Path;

use kernel::{
    BOOTSTRAP_REASON, Emitter, FactPayload, FactTypeDefinition, Injection, Kernel, LedgerDirection,
    Market, RuleDefinition, SubmitError, TypeRef, replay,
};

pub const TICK_MS: i64 = 60_000;

const TYPES: [&str; 6] = [
    "market.line.declared",
    "market.production.set",
    "market.period.due",
    "market.demand.assessed",
    "market.flows.applied",
    "market.price.assessed",
];

pub fn repository_file(path: &str) -> String {
    let full = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path);
    std::fs::read_to_string(&full).unwrap_or_else(|error| panic!("{}: {error}", full.display()))
}

pub fn types() -> Vec<FactTypeDefinition> {
    TYPES.iter().map(|name| fact_type(name)).collect()
}

/// The fact types of the cargo, which a world with containers adds to those of the market.
pub fn cargo_types() -> Vec<FactTypeDefinition> {
    [
        "cargo.container.declared",
        "cargo.container.loaded",
        "cargo.container.unloaded",
    ]
    .iter()
    .map(|name| fact_type(name))
    .collect()
}

/// The fact types of the credits, which a world with accounts adds to those of the cargo.
pub fn credit_types() -> Vec<FactTypeDefinition> {
    [
        "credit.account.opened",
        "cargo.container.purchased",
        "credit.owner_account.opened",
        "credit.bill.issued",
        "credit.refill.declared",
        "credit.account.refilled",
    ]
    .iter()
    .map(|name| fact_type(name))
    .collect()
}

/// Keeps the vessels nobody steers off the ground.
pub const GROUND_AVOIDED: &str = "vessel.ground.avoided";

/// The fact types of the flights, which a world with a flight limit or filled tanks adds. The
/// ground is not watched: the stations of the test worlds stand at the centre of their body.
pub fn flight_types() -> Vec<FactTypeDefinition> {
    kernel::Flight::fact_types()
        .iter()
        .filter(|fact| fact.name != GROUND_AVOIDED)
        .map(|fact| versioned_type(&fact.name, fact.version))
        .collect()
}

/// The fact types of the delivery contracts.
pub fn delivery_types() -> Vec<FactTypeDefinition> {
    kernel::DeliveryContracts::fact_types()
        .iter()
        .map(|fact| versioned_type(&fact.name, fact.version))
        .collect()
}

/// The source fact types of the distress calls, which a world with distress natures adds.
pub fn distress_types() -> Vec<FactTypeDefinition> {
    ["vessel.distress.declared", "vessel.distress.cancelled"]
        .iter()
        .map(|name| fact_type(name))
        .collect()
}

/// The fact types of the rescue services, which a world with one adds to those of the flights,
/// of the calls and of the credits.
pub fn rescue_types() -> Vec<FactTypeDefinition> {
    [
        "rescue.service.declared",
        "rescue.mission.started",
        "vessel.refuel.requested",
    ]
    .iter()
    .map(|name| fact_type(name))
    .collect()
}

/// The fact types of the supply services, which a world with one adds to those of the cargo,
/// of the credits and of the flights.
pub fn supply_types() -> Vec<FactTypeDefinition> {
    [
        "supply.service.declared",
        "supply.call.due",
        "supply.call.assessed",
        "supply.container.due",
        "supply.container.assessed",
    ]
    .iter()
    .map(|name| fact_type(name))
    .collect()
}

pub fn supply_rules() -> Vec<RuleDefinition> {
    vec![rule_file("supply_departure"), rule_file("supply_container")]
}

/// The data identifiers the flight reads by convention (FL-I7): the unit of the tanks, the
/// reasons that move fuel and the properties of a vessel.
pub const FLIGHT_CONVENTION: [&str; 7] = [
    "fuel",
    "fuel.initial",
    "fuel.refuel",
    "fuel.burn",
    "fuel_flow",
    "fuel_capacity",
    "container_capacity",
];

/// The property that caps the acceleration of a vessel, named by the flight convention of the
/// test worlds that define it (PL-I1).
pub const ACCELERATION_CAP: &str = "max_acceleration";

/// The credit convention of the test worlds: the unit of the accounts and their opening
/// reason, both to define before it.
pub const CREDIT_CONVENTION: [&str; 2] = ["credit", "credit.initial"];

pub fn credit_convention(reason: String) -> FactPayload {
    let [unit, opening_reason] = CREDIT_CONVENTION.map(String::from);
    FactPayload::CreditConventionDefined {
        unit,
        opening_reason,
        reason,
    }
}

/// The cargo convention of the test worlds: the two properties of a hold, to define before it.
pub const CARGO_CONVENTION: [&str; 2] = ["container_slots", "container_capacity"];

pub fn cargo_convention(reason: String) -> FactPayload {
    let [slots_property, capacity_property] = CARGO_CONVENTION.map(String::from);
    FactPayload::CargoConventionDefined {
        slots_property,
        capacity_property,
        reason,
    }
}

/// The flight convention of the test worlds, which names the identifiers of
/// [`FLIGHT_CONVENTION`]; the unit and the three reasons must be defined before it.
pub fn flight_convention(reason: String) -> FactPayload {
    let [
        unit,
        initial_reason,
        refuel_reason,
        burn_reason,
        fuel_flow,
        tank_capacity,
        container_capacity,
    ] = FLIGHT_CONVENTION.map(String::from);
    FactPayload::FlightConventionDefined {
        unit,
        initial_reason,
        refuel_reason,
        burn_reason,
        fuel_flow_property: fuel_flow,
        tank_capacity_property: tank_capacity,
        container_capacity_property: container_capacity,
        acceleration_cap_property: None,
        reason,
    }
}

pub(crate) fn fact_type(name: &str) -> FactTypeDefinition {
    versioned_type(name, 1)
}

fn versioned_type(name: &str, version: u32) -> FactTypeDefinition {
    let schema = repository_file(&format!("schemas/facts/{name}.v{version}.schema.json"));
    rule_loader::load_fact_type(&schema).expect("loadable schema")
}

/// A rule of `regles/`, by its key.
pub fn rule_file(key: &str) -> RuleDefinition {
    rule_loader::load(&repository_file(&format!("regles/{key}.toml"))).expect("loadable rule")
}

pub fn rules() -> Vec<RuleDefinition> {
    vec![rule_file("station_demand"), rule_file("station_price")]
}

/// The ledger reasons a market line needs.
pub const REASONS: [&str; 3] = [
    "market.initial_stock",
    "market.production",
    "market.consumption",
];

/// The definition of a ledger reason, under the creation reason of the tests.
pub fn ledger_reason(id: &str, direction: LedgerDirection) -> FactPayload {
    FactPayload::LedgerReasonDefined {
        ledger_reason: id.into(),
        designation: format!("ledger_reason.{id}"),
        direction,
        reason: "test".into(),
    }
}

/// Of the market reasons, consumption alone destroys.
pub fn direction_of(market_reason: &str) -> LedgerDirection {
    if market_reason == "market.consumption" {
        LedgerDirection::Destruction
    } else {
        LedgerDirection::Creation
    }
}

/// Records the creation reason of the tests, then `reasons` as ledger reasons.
pub fn define_reasons(kernel: &mut Kernel, reasons: &[&str]) {
    let creation = FactPayload::WorldCreationReasonDefined {
        creation_reason: "test".into(),
        designation: "reason.test".into(),
        genesis_admitted: false,
        reason: BOOTSTRAP_REASON.into(),
    };
    let ledger = reasons.iter().map(|id| ledger_reason(id, direction_of(id)));
    for fact in std::iter::once(creation).chain(ledger) {
        kernel.record_world_fact(0, fact).expect("a new reason");
    }
}

/// A kernel with the market types, `rules` and the market reasons.
pub fn kernel_with(rules: Vec<RuleDefinition>) -> Kernel {
    let mut kernel = Kernel::new("r1");
    define_reasons(&mut kernel, &REASONS);
    kernel
        .record_rules(0, types(), rules)
        .expect("admitted batch");
    kernel
}

/// The data of a line declaration.
#[derive(Clone, Copy, Debug)]
pub struct Line {
    pub station: i64,
    pub good: i64,
    pub initial_stock: i64,
    pub initial_price: i64,
    pub production: i64,
    pub period_ms: i64,
    pub first_deadline_ms: i64,
    pub reference_demand: i64,
    pub reference_price: i64,
    pub demand_sensitivity: i64,
    pub coverage: i64,
    pub price_sensitivity: i64,
}

impl Line {
    pub fn fields(&self) -> BTreeMap<String, i64> {
        fields(&[
            ("station", self.station),
            ("good", self.good),
            ("initial_stock", self.initial_stock),
            ("initial_price", self.initial_price),
            ("production", self.production),
            ("period_ms", self.period_ms),
            ("first_deadline_ms", self.first_deadline_ms),
            ("reference_demand", self.reference_demand),
            ("reference_price", self.reference_price),
            ("demand_sensitivity", self.demand_sensitivity),
            ("coverage", self.coverage),
            ("price_sensitivity", self.price_sensitivity),
        ])
    }
}

pub fn fields(pairs: &[(&str, i64)]) -> BTreeMap<String, i64> {
    pairs
        .iter()
        .map(|(name, value)| (String::from(*name), *value))
        .collect()
}

pub fn inject(
    kernel: &mut Kernel,
    tick: u64,
    name: &str,
    fields: BTreeMap<String, i64>,
) -> Result<Injection, SubmitError> {
    let fact = TypeRef {
        name: name.into(),
        version: 1,
    };
    kernel.inject_source_fact(tick, Emitter::WorldEngine, fact, fields)
}

pub fn declare(kernel: &mut Kernel, tick: u64, line: &Line) -> Result<Injection, SubmitError> {
    inject(kernel, tick, "market.line.declared", line.fields())
}

pub fn set_production(
    kernel: &mut Kernel,
    tick: u64,
    station: i64,
    good: i64,
    production: i64,
) -> Result<Injection, SubmitError> {
    let values = [
        ("station", station),
        ("good", good),
        ("production", production),
    ];
    inject(kernel, tick, "market.production.set", fields(&values))
}

/// The market a full replay of the log gives.
pub fn market(kernel: &Kernel) -> Market {
    replay(Market::default(), kernel.fact_log()).expect("replay")
}

/// The fields of each fact of a declared type, in log order.
pub fn facts_of<'a>(
    kernel: &'a Kernel,
    name: &'a str,
) -> impl DoubleEndedIterator<Item = &'a BTreeMap<String, i64>> {
    kernel
        .fact_log()
        .facts()
        .iter()
        .filter_map(move |fact| match fact.payload() {
            FactPayload::Declared(declared) if declared.fact.name == name => Some(&declared.fields),
            _ => None,
        })
}
