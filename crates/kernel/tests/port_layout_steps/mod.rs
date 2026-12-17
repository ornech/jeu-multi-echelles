//! Public reception is read from the recorded layout, with legacy fallback.

use cucumber::gherkin::Step;
use cucumber::{given, then};
use kernel::{FactPayload, Kernel};

use crate::{KernelWorld, common};

#[given(expr = "le port {string} possède ce plan enregistré")]
fn recorded(world: &mut KernelWorld, name: String, step: &Step) {
    world.ensure_catalog();
    let place = world.id_of(&name);
    world
        .kernel
        .record_world_fact(
            world.tick,
            FactPayload::PlaceCreationCompleted {
                place,
                enclosing_place: None,
                name: Some(name),
                docks: Some(1),
                reason: common::reason(),
            },
        )
        .expect("the test port exists");
    world
        .kernel
        .materialize_place_layout(
            world.tick,
            place,
            "test-layout".into(),
            step.docstring.clone().expect("the scenario provides JSON"),
        )
        .expect("the layout is recorded");
}

#[then(expr = "l'accueil public du port {string} est le module {int}")]
fn reception(world: &mut KernelWorld, name: String, expected: u32) {
    assert_eq!(
        world.kernel.port_public_hall(world.known_id(&name)),
        expected
    );
}

#[then(expr = "après restauration l'accueil public du port {string} est le module {int}")]
fn restored(world: &mut KernelWorld, name: String, expected: u32) {
    let snapshot = world.kernel.snapshot(world.tick).expect("a checkpoint");
    let log = world.kernel.fact_log().clone();
    let head = log.head();
    let resumed = Kernel::restore(&snapshot, log, head).expect("the world resumes");
    assert_eq!(resumed.port_public_hall(world.known_id(&name)), expected);
}
