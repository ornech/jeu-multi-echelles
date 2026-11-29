//! Steps of `appels_de_detresse.feature`: vessels declare and cancel distress calls, then the
//! kernel is asked. Bodies, stations, vessels, flights and refusals are those of the other
//! steps.

use std::collections::BTreeMap;

use cucumber::gherkin::Step;
use cucumber::{given, then, when};
use kernel::{DistressCall, FactPayload};

use crate::cargo_steps::{accepted, attempt, number, record};
use crate::{KernelWorld, common, market_support};

#[derive(Debug, Default)]
pub(crate) struct Distress {
    /// Test-side memory: nature name -> code.
    natures: BTreeMap<String, i64>,
}

impl Distress {
    /// The code of a nature of the scenario.
    pub(crate) fn code(&self, nature: &str) -> i64 {
        self.natures[nature]
    }
}

fn integer(text: &str) -> i64 {
    text.parse().expect("an integer")
}

#[given("ces natures de détresse")]
fn natures(world: &mut KernelWorld, step: &Step) {
    let tick = world.tick;
    world
        .kernel
        .record_rules(tick, market_support::distress_types(), Vec::new())
        .expect("admitted types");
    let table = step.table.as_ref().expect("a table of natures");
    for row in table.rows.iter().skip(1) {
        let code = integer(&row[1]);
        world.distress.natures.insert(row[0].clone(), code);
        record(
            world,
            FactPayload::DistressNatureDefined {
                nature: row[0].clone(),
                code,
                designation: format!("distress.{}", row[0]),
                transponder_code: integer(&row[2]),
                reason: common::reason(),
            },
        );
    }
}

fn declare(world: &mut KernelWorld, nature: &str, vessel: &str) {
    let fields = [
        ("vessel_id", number(world, vessel)),
        ("nature", world.distress.natures[nature]),
    ];
    attempt(world, "vessel.distress.declared", &fields);
}

#[given(expr = "l'appel de détresse {string} de {string} déclaré")]
fn declared(world: &mut KernelWorld, nature: String, vessel: String) {
    declare(world, &nature, &vessel);
    accepted(world);
}

#[when(expr = "l'appel de détresse {string} de {string} est déclaré")]
fn declaring(world: &mut KernelWorld, nature: String, vessel: String) {
    declare(world, &nature, &vessel);
}

#[when(expr = "l'appel de {string} est levé")]
fn cancelling(world: &mut KernelWorld, vessel: String) {
    let fields = [("vessel_id", number(world, &vessel))];
    attempt(world, "vessel.distress.cancelled", &fields);
}

#[then("les appels en cours sont")]
fn calls_are(world: &mut KernelWorld, step: &Step) {
    let table = step.table.as_ref().expect("a table of calls");
    let expected: Vec<DistressCall> = table
        .rows
        .iter()
        .skip(1)
        .map(|row| DistressCall {
            vessel: world.id_of(&row[0]),
            nature: world.distress.natures[&row[1]],
            transponder_code: integer(&row[2]),
            since_ms: integer(&row[3]),
        })
        .collect();
    assert_eq!(world.kernel.distress_calls(), expected);
}

#[then("aucun appel n'est en cours")]
fn no_call(world: &mut KernelWorld) {
    assert_eq!(world.cargo.refusal, None, "the last fact was refused");
    assert_eq!(world.kernel.distress_calls(), []);
}

#[then(expr = "l'appel de {string} a pour cause sa panne sèche")]
fn caused_by_exhaustion(world: &mut KernelWorld, vessel: String) {
    let vessel = number(world, &vessel);
    let only = |name: &str| {
        let found: Vec<_> = world
            .kernel
            .fact_log()
            .iter()
            .filter(|fact| match fact.payload() {
                FactPayload::Declared(d) => d.fact.name == name && d.fields["vessel_id"] == vessel,
                _ => false,
            })
            .collect();
        assert_eq!(found.len(), 1, "{name}: {found:?}");
        found[0]
    };
    let exhaustion = only("vessel.flight.exhausted");
    let call = only("vessel.distress.declared");
    assert_eq!(call.causation(), Some(exhaustion.id()));
    assert_eq!(call.tick(), exhaustion.tick());
}

#[then(expr = "l'appel est refusé avec le motif {string}")]
fn call_refused(world: &mut KernelWorld, reason: String) {
    refused(world, &reason);
}

#[then(expr = "la levée est refusée avec le motif {string}")]
fn cancellation_refused(world: &mut KernelWorld, reason: String) {
    refused(world, &reason);
}

fn refused(world: &KernelWorld, reason: &str) {
    assert_eq!(world.cargo.refusal, Some(reason));
    assert_eq!(world.kernel.fact_log().len(), world.cargo.facts_before);
}
