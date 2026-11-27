//! Steps of the station market scenarios (`marche_de_station.feature`), MS-T01: the rules are
//! the files of `regles/`.

use std::collections::BTreeMap;

use cucumber::{gherkin::Step, given, then, when};

use crate::market_support::{self as support, Line, TICK_MS};
use crate::{KernelWorld, assert_conforms_to_schema};

/// One period of the scenarios: a week of the world.
pub const PERIOD_MS: i64 = 7 * 24 * 3_600_000;
const STATION: i64 = 1;

/// State of the market scenarios.
#[derive(Debug, Default)]
pub struct Markets {
    /// Data common to the lines, by column title.
    common: BTreeMap<String, i64>,
    /// The kernel has the market types and rules.
    ready: bool,
    /// Production changes to come: period, good, quantity.
    changes: Vec<(u64, i64, i64)>,
    /// Periods the world time has advanced.
    elapsed: u64,
}

impl Markets {
    /// The tick the world has reached.
    pub fn tick(&self) -> u64 {
        tick_of_period(self.elapsed)
    }
}

pub fn good(name: &str) -> i64 {
    match name {
        "textile" => 1,
        "sucre" => 2,
        other => panic!("unknown good {other}"),
    }
}

/// Gives the world a kernel with the market types and rules, once.
pub fn ensure_market(world: &mut KernelWorld) {
    if !world.markets.ready {
        world.kernel = support::kernel_with(support::rules());
        world.markets.ready = true;
    }
}

fn tick_of_period(period: u64) -> u64 {
    period * u64::try_from(PERIOD_MS / TICK_MS).expect("positive")
}

#[given("des lignes de marché ayant ces données communes")]
fn common_data(world: &mut KernelWorld, step: &Step) {
    let table = step.table.as_ref().expect("a table");
    let [titles, values] = table.rows.as_slice() else {
        panic!("one row of titles, one of values");
    };
    world.markets.common = titles
        .iter()
        .zip(values)
        .map(|(title, value)| (title.clone(), value.parse().expect("an integer")))
        .collect();
}

#[given(
    regex = r"^une ligne de (\w+) au prix de (\d+), de sensibilité de prix (\d+), qui produit (\d+) par période$"
)]
fn line(world: &mut KernelWorld, name: String, price: i64, sensitivity: i64, production: i64) {
    ensure_market(world);
    let demand_sensitivity = world.markets.common["sensibilité de la consommation"];
    open_line(
        world,
        &name,
        price,
        sensitivity,
        demand_sensitivity,
        production,
    );
}

#[given(
    regex = r"^une ligne de (\w+) au prix de (\d+), de sensibilité de prix (\d+) et de consommation (\d+), qui produit (\d+) par période$"
)]
fn line_with_consumption(
    world: &mut KernelWorld,
    name: String,
    price: i64,
    sensitivity: i64,
    demand_sensitivity: i64,
    production: i64,
) {
    ensure_market(world);
    open_line(
        world,
        &name,
        price,
        sensitivity,
        demand_sensitivity,
        production,
    );
}

fn open_line(
    world: &mut KernelWorld,
    name: &str,
    price: i64,
    sensitivity: i64,
    demand_sensitivity: i64,
    production: i64,
) {
    let common = |title: &str| world.markets.common[title];
    let line = Line {
        station: STATION,
        good: good(name),
        initial_stock: common("stock initial"),
        initial_price: price,
        production,
        period_ms: PERIOD_MS,
        first_deadline_ms: PERIOD_MS,
        reference_demand: common("consommation de référence"),
        reference_price: common("prix de référence"),
        demand_sensitivity,
        coverage: common("couverture"),
        price_sensitivity: sensitivity,
    };
    support::declare(&mut world.kernel, 0, &line).expect("accepted line");
}

#[given(regex = r"^la production de (\w+) rétablie à (\d+) après (\d+) périodes$")]
fn production_restored(world: &mut KernelWorld, name: String, production: i64, period: u64) {
    world
        .markets
        .changes
        .push((period, good(&name), production));
}

#[given(regex = r"^le temps du monde avancé de (\d+) périodes?$")]
fn time_has_advanced(world: &mut KernelWorld, periods: u64) {
    time_advances(world, periods);
}

#[when(regex = r"^le temps du monde avance de (\d+) périodes?$")]
fn time_advances(world: &mut KernelWorld, periods: u64) {
    world.markets.elapsed += periods;
    for (period, good, production) in std::mem::take(&mut world.markets.changes) {
        let done = support::set_production(
            &mut world.kernel,
            tick_of_period(period),
            STATION,
            good,
            production,
        )
        .expect("accepted change");
        assert!(
            done.errors.is_empty() && done.refusals.is_empty(),
            "{done:?}"
        );
    }
    let reactions = world
        .kernel
        .advance_to(world.markets.tick())
        .expect("advance");
    assert_eq!(reactions, kernel::Reactions::default());
    for fact in world.kernel.fact_log().iter() {
        if ["market.", "cohort."]
            .iter()
            .any(|family| fact.fact_type().starts_with(family))
        {
            assert_conforms_to_schema(fact);
        }
    }
}

#[then(regex = r"^le prix affiché du (\w+) est (\d+)$")]
fn displayed_price(world: &mut KernelWorld, name: String, price: i64) {
    let market = support::market(&world.kernel);
    let line = market.line(STATION, good(&name)).expect("a line");
    assert_eq!(line.price, price);
}

#[then(regex = r"^le stock de (\w+) est (\d+)$")]
fn stock_is(world: &mut KernelWorld, name: String, expected: i64) {
    let market = support::market(&world.kernel);
    let line = market.line(STATION, good(&name)).expect("a line");
    assert_eq!(line.stock, expected);
}

#[then(regex = r"^la demande de (\w+) de la période est (\d+)$")]
fn demand_of_the_period(world: &mut KernelWorld, name: String, demand: i64) {
    let wanted = good(&name);
    let flows = support::facts_of(&world.kernel, "market.flows.applied")
        .rfind(|fields| fields["good"] == wanted)
        .expect("flows of the period");
    assert_eq!(flows["demanded"], demand);
}
