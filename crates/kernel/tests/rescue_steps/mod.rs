//! Steps of `depannage.feature`: responses and rescue services are declared as facts, then the
//! kernel answers the calls on its own. Bodies, stations, vessels, flights, calls and accounts
//! are those of the other steps.

use cucumber::gherkin::Step;
use cucumber::{given, then};
use kernel::{FactPayload, Rescue};

use crate::cargo_steps::{accepted, attempt, number, record};
use crate::credit_steps::amount;
use crate::{KernelWorld, common, market_support};

#[given("ces réponses aux natures de détresse")]
fn responses(world: &mut KernelWorld, step: &Step) {
    let tick = world.tick;
    world
        .kernel
        .record_rules(tick, market_support::rescue_types(), Vec::new())
        .expect("admitted types");
    let table = step.table.as_ref().expect("a table of responses");
    for row in table.rows.iter().skip(1) {
        let response = match row[1].as_str() {
            "transfert" => 1,
            "remorquage" => 2,
            other => panic!("unknown response {other}"),
        };
        let nature = world.distress.code(&row[0]);
        record(world, Rescue::response(nature, response, &common::reason()));
    }
}

#[given(
    regex = r#"^le service de dépannage de "([^"]*)" à "([^"]*)" à (\d+) mm/s², à (\d+) crédits par kilogramme avec une marge de (\d+) pour mille$"#
)]
fn service(
    world: &mut KernelWorld,
    vessel: String,
    base: String,
    acceleration: i64,
    price: String,
    margin: i64,
) {
    let fields = [
        ("vessel_id", number(world, &vessel)),
        ("base", number(world, &base)),
        ("acceleration", acceleration),
        ("fuel_price", amount(&price)),
        ("fuel_margin", margin),
    ];
    attempt(world, "rescue.service.declared", &fields);
    accepted(world);
}

/// The missions started, as tick, rescuer and target.
fn missions(world: &KernelWorld) -> Vec<(u64, i64, i64)> {
    world
        .kernel
        .fact_log()
        .iter()
        .filter_map(|fact| match fact.payload() {
            FactPayload::Declared(d) if d.fact.name == "rescue.mission.started" => {
                Some((fact.tick(), d.fields["vessel_id"], d.fields["target"]))
            }
            _ => None,
        })
        .collect()
}

#[then(expr = "la mission de dépannage de {string} vers {string} commence au tick {int}")]
fn mission_started(world: &mut KernelWorld, rescuer: String, target: String, tick: u64) {
    let named = (number(world, &rescuer), number(world, &target));
    let found: Vec<_> = missions(world)
        .into_iter()
        .filter(|&(_, rescuer, target)| (rescuer, target) == named)
        .collect();
    assert_eq!(found, [(tick, named.0, named.1)]);
}

#[then("aucune mission de dépannage n'a commencé")]
fn no_mission(world: &mut KernelWorld) {
    accepted(world);
    assert_eq!(missions(world), []);
}
