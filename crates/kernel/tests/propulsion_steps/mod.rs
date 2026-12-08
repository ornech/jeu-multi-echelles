use cucumber::{given, then, when};
use kernel::{Propulsion, PropulsionError};

use crate::KernelWorld;

fn propulsion(world: &mut KernelWorld) -> &mut Propulsion {
    &mut world.propulsion
}

#[given(regex = r#"^le vaisseau "([^"]*)" possède le moteur "([^"]*)"$"#)]
fn engine(world: &mut KernelWorld, _vessel: String, engine_id: String) {
    propulsion(world).add_engine(engine_id, 10_000, 10_000);
}

#[given(regex = r#"^le vaisseau "([^"]*)" possède les moteurs "([^"]*)" et "([^"]*)"$"#)]
fn two_engines(world: &mut KernelWorld, _vessel: String, first: String, second: String) {
    propulsion(world).add_engine(first, 10_000, 10_000);
    propulsion(world).add_engine(second, 10_000, 10_000);
}

#[given(regex = r#"^le moteur "([^"]*)" accepte une consigne de (\d+) pour cent$"#)]
fn engine_setpoint(world: &mut KernelWorld, engine: String, setpoint: i64) {
    propulsion(world)
        .accept_setpoint(&engine, setpoint * 100)
        .expect("engine exists");
}

#[given(regex = r#"^le groupe "([^"]*)" contient "([^"]*)" et "([^"]*)"$"#)]
fn group(world: &mut KernelWorld, group_id: String, first: String, second: String) {
    propulsion(world)
        .add_group(group_id, vec![first, second])
        .expect("group members exist");
}

#[given(regex = r#"^le groupe "([^"]*)" accepte une consigne de (\d+) pour cent$"#)]
fn group_setpoint(world: &mut KernelWorld, group: String, setpoint: i64) {
    propulsion(world)
        .accept_setpoint(&group, setpoint * 100)
        .expect("group exists");
}

#[given(regex = r#"^la montée en puissance du moteur "([^"]*)" est progressive$"#)]
fn progressive(world: &mut KernelWorld, engine: String) {
    // The test model uses a lower per-tick ramp than its maximum.
    let propulsion = propulsion(world);
    let state = propulsion.engine(&engine).cloned().expect("engine exists");
    propulsion.add_engine(engine, state.maximum, 1_000);
}

#[given(regex = r#"^le moteur "([^"]*)" est limité à (\d+) pour cent$"#)]
fn limited(world: &mut KernelWorld, engine: String, maximum: i64) {
    let propulsion = propulsion(world);
    let state = propulsion.engine(&engine).cloned().expect("engine exists");
    propulsion.add_engine(engine, maximum * 100, state.ramp_per_tick);
}

#[given(regex = r#"^le vaisseau "([^"]*)" ne possède pas le moteur "([^"]*)"$"#)]
fn no_engine(_world: &mut KernelWorld, _vessel: String, _engine: String) {}

#[when(regex = r#"^le personnage demande (\d+) pour cent de propulsion à "([^"]*)"$"#)]
fn command(world: &mut KernelWorld, setpoint: i64, target: String) {
    let result = propulsion(world).command(&target, setpoint * 100);
    if matches!(result, Err(PropulsionError::UnknownTarget)) {
        world.rejection = Some("propulsion_target_unknown");
    }
    world.propulsion_result = Some(result);
}

#[when(regex = r#"^le personnage demande (\d+) pour cent de propulsion au groupe "([^"]*)"$"#)]
fn command_group(world: &mut KernelWorld, setpoint: i64, target: String) {
    command(world, setpoint, target);
}

#[then(regex = r#"^la consigne demandée de "([^"]*)" est (\d+) pour cent$"#)]
fn target_is(world: &mut KernelWorld, target: String, expected: i64) {
    assert_eq!(propulsion(world).target(&target), Some(expected * 100));
}

#[then(regex = r#"^la consigne demandée du groupe "([^"]*)" est (\d+) pour cent$"#)]
fn group_target_is(world: &mut KernelWorld, target: String, expected: i64) {
    target_is(world, target, expected);
}

#[then(regex = r#"^la poussée effective de "([^"]*)" est produite par la simulation$"#)]
fn effective_exists(world: &mut KernelWorld, target: String) {
    assert!(propulsion(world).effective(&target).is_some());
}

#[then(regex = r#"^chaque moteur du groupe tente de suivre cette consigne$"#)]
fn group_follows(world: &mut KernelWorld) {
    assert_eq!(
        propulsion(world)
            .group_members("principaux")
            .map(|m| m.len()),
        Some(2)
    );
}

#[then(expr = "la poussée effective du groupe est produite par la simulation")]
fn group_effective_exists(world: &mut KernelWorld) {
    effective_exists(world, "principaux".to_string());
}

#[then(regex = r#"^la consigne effective de "([^"]*)" est inférieure ou égale à (\d+) pour cent$"#)]
fn effective_at_most(world: &mut KernelWorld, target: String, expected: i64) {
    assert!(propulsion(world).effective(&target).expect("effective") <= expected * 100);
}

#[then(regex = r#"^la projection indique la poussée effective de "([^"]*)"$"#)]
fn projection_effective(world: &mut KernelWorld, target: String) {
    effective_exists(world, target);
}

#[then(regex = r#"^la poussée effective de "([^"]*)" est au plus (\d+) pour cent$"#)]
fn effective_limited(world: &mut KernelWorld, target: String, expected: i64) {
    effective_at_most(world, target, expected);
}
