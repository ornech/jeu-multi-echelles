//! Steps of `service_de_ravitaillement.feature`: markets and the service are recorded as
//! facts, and the world advanced. Bodies, stations, vessel, containers, accounts and tank are
//! those of the other steps.

use cucumber::{gherkin::Step, given, then};
use kernel::{CargoContent, FactPayload};

use crate::cargo_steps::{SUGAR, accepted, attempt, content, number, open_market, record};
use crate::{KernelWorld, common, market_support};

/// Class code of the second good.
const TEXTILE: i64 = 1;
/// Long enough for a single deadline in each scenario.
const PERIOD_MS: i64 = 1_000 * market_support::TICK_MS;

/// The market rules, the fact types and the rules of the supply, then the service.
#[given(
    regex = r#"^le service de ravitaillement de "([^"]*)" entre "([^"]*)" et "([^"]*)", à (\d+) mm/s² et (\d+) minutes par caisson$"#
)]
fn service(
    world: &mut KernelWorld,
    vessel: String,
    first: String,
    second: String,
    acceleration: i64,
    minutes: i64,
) {
    open_market(world);
    record(
        world,
        FactPayload::MarketGoodDefined {
            good: TEXTILE,
            designation: "good.textile".to_string(),
            unit: "unit.kilogram".to_string(),
            freight_tariff: 1_000,
            reason: common::reason(),
        },
    );
    let mut rules = market_support::rules();
    rules.extend(market_support::supply_rules());
    let tick = world.tick;
    // The flight limit brought the flight types; the purchases bring those of the credits.
    world
        .kernel
        .record_rules(tick, market_support::supply_types(), rules)
        .expect("admitted batch");
    let fields = [
        ("vessel_id", number(world, &vessel)),
        ("first_station", number(world, &first)),
        ("second_station", number(world, &second)),
        ("acceleration", acceleration),
        ("handling_ms", minutes * market_support::TICK_MS),
    ];
    attempt(world, "supply.service.declared", &fields);
    accepted(world);
}

fn good(name: &str) -> i64 {
    match name {
        "sucre" => SUGAR,
        "textile" => TEXTILE,
        other => panic!("unknown good {other}"),
    }
}

/// Lines whose price never moves and that produce nothing: one row per station and good.
#[given(expr = "ces marchés, de couverture {int}, à échéance au tick {int}")]
fn markets(world: &mut KernelWorld, coverage: i64, tick: i64, step: &Step) {
    let table = step.table.as_ref().expect("a table of markets");
    for row in table.rows.iter().skip(1) {
        let whole = |i: usize| -> i64 { row[i].parse().expect("a whole number") };
        let station = number(world, &row[0]);
        let price = whole(4) * 1_000;
        let line = market_support::Line {
            station,
            good: good(&row[1]),
            initial_stock: whole(2),
            initial_price: price,
            production: 0,
            period_ms: PERIOD_MS,
            first_deadline_ms: tick * market_support::TICK_MS,
            reference_demand: whole(3),
            reference_price: price,
            demand_sensitivity: 0,
            coverage,
            price_sensitivity: 0,
        };
        let now = world.tick;
        market_support::declare(&mut world.kernel, now, &line).expect("a line");
        if line.good == SUGAR {
            world.cargo.stations.push(station);
        }
    }
}

#[then(regex = r#"^"([^"]*)" décide (de charger|d'aller à vide|d'attendre) au tick (\d+)$"#)]
fn decides(world: &mut KernelWorld, vessel: String, choice: String, tick: u64) {
    let vessel = number(world, &vessel);
    let log = world.kernel.fact_log();
    let answers: Vec<(i64, i64)> = log
        .iter()
        .filter(|fact| fact.tick() == tick)
        .filter_map(|fact| match fact.payload() {
            FactPayload::Declared(d) if d.fact.name == "supply.call.assessed" => {
                let call = log
                    .iter()
                    .find(|c| Some(c.id()) == fact.causation())
                    .expect("the call");
                match call.payload() {
                    FactPayload::Declared(c) if c.fields["vessel_id"] == vessel => {
                        Some((d.fields["load"], d.fields["relocate"]))
                    }
                    _ => None,
                }
            }
            _ => None,
        })
        .collect();
    let expected = match choice.as_str() {
        "de charger" => (1, 0),
        "d'aller à vide" => (0, 1),
        _ => (0, 0),
    };
    assert_eq!(answers, [expected]);
}

#[then("aucun achat n'est enregistré")]
fn no_purchase(world: &mut KernelWorld) {
    let found = market_support::facts_of(&world.kernel, "cargo.container.purchased").count();
    assert_eq!(found, 0);
}

#[then(expr = "le caisson {string} contient {int} de textile")]
fn holds_textile(world: &mut KernelWorld, container: String, quantity: i64) {
    let found = content(world, &container).map(|c: CargoContent| (c.good, c.quantity));
    assert_eq!(found, Some((TEXTILE, quantity)));
}

#[then(expr = "le stock de textile à {string} est {int}")]
fn textile_stock(world: &mut KernelWorld, station: String, expected: i64) {
    let station = number(world, &station);
    let line = market_support::market(&world.kernel)
        .line(station, TEXTILE)
        .map(|line| line.stock);
    assert_eq!(line, Some(expected));
}
