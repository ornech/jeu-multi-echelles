//! Steps of `rendez_vous.feature`: vessels cut their thrust and join one another, then the
//! kernel is asked. Bodies, stations, vessels, flights and refusals are those of the other
//! steps.

use cucumber::{given, then, when};
use kernel::{FactPayload, VesselState};

use crate::KernelWorld;
use crate::cargo_steps::{accepted, attempt, number};

fn cut(world: &mut KernelWorld, vessel: &str) {
    let fields = [("vessel_id", number(world, vessel))];
    attempt(world, "vessel.engine.cut", &fields);
}

#[given(expr = "la propulsion de {string} coupée")]
fn engine_cut(world: &mut KernelWorld, vessel: String) {
    cut(world, &vessel);
    accepted(world);
}

#[when(expr = "la propulsion de {string} est coupée")]
fn cutting(world: &mut KernelWorld, vessel: String) {
    cut(world, &vessel);
}

fn join(world: &mut KernelWorld, vessel: &str, target: &str, acceleration: i64) {
    let fields = [
        ("vessel_id", number(world, vessel)),
        ("target", number(world, target)),
        ("acceleration", acceleration),
    ];
    attempt(world, "vessel.rendezvous.programmed", &fields);
}

#[given(regex = r#"^le rendez-vous de "([^"]*)" avec "([^"]*)" à (\d+) mm/s² programmé$"#)]
fn programmed(world: &mut KernelWorld, vessel: String, target: String, acceleration: i64) {
    join(world, &vessel, &target, acceleration);
    accepted(world);
}

#[when(regex = r#"^le rendez-vous de "([^"]*)" avec "([^"]*)" à (\d+) mm/s² est programmé$"#)]
fn programming(world: &mut KernelWorld, vessel: String, target: String, acceleration: i64) {
    join(world, &vessel, &target, acceleration);
}

#[then(expr = "{string} est à couple de {string}")]
fn alongside(world: &mut KernelWorld, vessel: String, target: String) {
    let (vessel, target) = (world.id_of(&vessel), world.id_of(&target));
    assert_eq!(
        world.kernel.vessel_state(vessel),
        Ok(VesselState::Alongside { target })
    );
}

#[then(expr = "la fin du rendez-vous de {string} avec {string} est enregistrée au tick {int}")]
fn completion_recorded(world: &mut KernelWorld, vessel: String, target: String, tick: u64) {
    let (vessel, target) = (number(world, &vessel), number(world, &target));
    let found: Vec<_> = world
        .kernel
        .fact_log()
        .iter()
        .filter_map(|fact| match fact.payload() {
            FactPayload::Declared(d)
                if d.fact.name == "vessel.rendezvous.completed"
                    && d.fields["vessel_id"] == vessel =>
            {
                Some((fact.tick(), d.fields["target"]))
            }
            _ => None,
        })
        .collect();
    assert_eq!(found, [(tick, target)]);
}

#[then(expr = "la coupure est refusée avec le motif {string}")]
fn cut_refused(world: &mut KernelWorld, reason: String) {
    refused(world, &reason);
}

#[then(expr = "le rendez-vous est refusé avec le motif {string}")]
fn rendezvous_refused(world: &mut KernelWorld, reason: String) {
    refused(world, &reason);
}

fn refused(world: &KernelWorld, reason: &str) {
    assert_eq!(world.cargo.refusal, Some(reason));
    assert_eq!(world.kernel.fact_log().len(), world.cargo.facts_before);
}
