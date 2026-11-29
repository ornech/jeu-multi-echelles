//! Steps of `reprise_et_remorquage.feature`: drifting vessels leave again, receive fuel or
//! are towed, then the kernel is asked. The world, the flights and the rendezvous are those
//! of the other steps.

use cucumber::{given, then, when};
use kernel::VesselState;

use crate::KernelWorld;
use crate::cargo_steps::{accepted, attempt, number};

fn resume(world: &mut KernelWorld, vessel: &str, station: &str, acceleration: i64) {
    let fields = [
        ("vessel_id", number(world, vessel)),
        ("destination", number(world, station)),
        ("acceleration", acceleration),
    ];
    attempt(world, "vessel.resumption.programmed", &fields);
}

#[given(regex = r#"^la reprise de vol de "([^"]*)" vers "([^"]*)" à (\d+) mm/s² programmée$"#)]
fn resumed(world: &mut KernelWorld, vessel: String, station: String, acceleration: i64) {
    resume(world, &vessel, &station, acceleration);
    accepted(world);
}

#[when(regex = r#"^la reprise de vol de "([^"]*)" vers "([^"]*)" à (\d+) mm/s² est programmée$"#)]
fn resuming(world: &mut KernelWorld, vessel: String, station: String, acceleration: i64) {
    resume(world, &vessel, &station, acceleration);
}

fn transfer(world: &mut KernelWorld, quantity: i64, giver: &str, receiver: &str) {
    let fields = [
        ("vessel_id", number(world, giver)),
        ("receiver", number(world, receiver)),
        ("quantity", quantity),
    ];
    attempt(world, "vessel.fuel.transferred", &fields);
}

#[given(expr = "{int} kg de carburant transférés de {string} à {string}")]
fn transferred(world: &mut KernelWorld, quantity: i64, giver: String, receiver: String) {
    transfer(world, quantity, &giver, &receiver);
    accepted(world);
}

#[when(expr = "{int} kg de carburant sont transférés de {string} à {string}")]
fn transferring(world: &mut KernelWorld, quantity: i64, giver: String, receiver: String) {
    transfer(world, quantity, &giver, &receiver);
}

fn tow(world: &mut KernelWorld, towed: &str, tug: &str, station: &str, acceleration: i64) {
    let fields = [
        ("vessel_id", number(world, tug)),
        ("towed", number(world, towed)),
        ("destination", number(world, station)),
        ("acceleration", acceleration),
    ];
    attempt(world, "vessel.tow.programmed", &fields);
}

#[given(
    regex = r#"^le remorquage de "([^"]*)" par "([^"]*)" vers "([^"]*)" à (\d+) mm/s² programmé$"#
)]
fn towing_programmed(
    world: &mut KernelWorld,
    towed: String,
    tug: String,
    station: String,
    acceleration: i64,
) {
    tow(world, &towed, &tug, &station, acceleration);
    accepted(world);
}

#[when(
    regex = r#"^le remorquage de "([^"]*)" par "([^"]*)" vers "([^"]*)" à (\d+) mm/s² est programmé$"#
)]
fn towing_programming(
    world: &mut KernelWorld,
    towed: String,
    tug: String,
    station: String,
    acceleration: i64,
) {
    tow(world, &towed, &tug, &station, acceleration);
}

#[then(expr = "{string} vole vers {string}")]
fn flies_to(world: &mut KernelWorld, vessel: String, station: String) {
    let (vessel, station) = (world.id_of(&vessel), world.id_of(&station));
    let state = world.kernel.vessel_state(vessel);
    assert!(
        matches!(state, Ok(VesselState::InFlight { destination, .. }) if destination == station),
        "{state:?}"
    );
}

#[then(expr = "{string} est remorqué par {string}")]
fn towed_by(world: &mut KernelWorld, vessel: String, tug: String) {
    let (vessel, tug) = (world.id_of(&vessel), world.id_of(&tug));
    assert_eq!(
        world.kernel.vessel_state(vessel),
        Ok(VesselState::Towed { tug })
    );
}

#[then(expr = "la reprise est refusée avec le motif {string}")]
fn resumption_refused(world: &mut KernelWorld, reason: String) {
    refused(world, &reason);
}

#[then(expr = "le transfert est refusé avec le motif {string}")]
fn transfer_refused(world: &mut KernelWorld, reason: String) {
    refused(world, &reason);
}

#[then(expr = "le remorquage est refusé avec le motif {string}")]
fn tow_refused(world: &mut KernelWorld, reason: String) {
    refused(world, &reason);
}

fn refused(world: &KernelWorld, reason: &str) {
    assert_eq!(world.cargo.refusal, Some(reason));
    assert_eq!(world.kernel.fact_log().len(), world.cargo.facts_before);
}
