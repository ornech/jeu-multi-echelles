//! Steps of `positions_orbitales.feature`: bodies and attachments are recorded as facts, and
//! the queries of the kernel are asked. Places are those of the other steps.

use cucumber::{gherkin::Step, given, then, when};
use kernel::{EntityId, FactPayload, TravelEstimate};

use crate::{KernelWorld, QueryResult, assert_conforms_to_schema, common};

fn record(world: &mut KernelWorld, fact: FactPayload) {
    world.record(fact);
    let recorded = world.kernel.fact_log().iter().next_back().expect("a fact");
    assert_conforms_to_schema(recorded);
}

/// The place of a station, created once.
fn station(world: &mut KernelWorld, name: &str) -> EntityId {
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
                docks: None,
            },
        );
    }
    place
}

/// One row per body: a row without a central body is a central body. The designation is the
/// identifier, since the scenarios display nothing.
#[given("ces corps célestes")]
fn bodies(world: &mut KernelWorld, step: &Step) {
    let table = step.table.as_ref().expect("a table of bodies");
    define_bodies(world, &table.rows);
}

/// The bodies of a table, its header first.
pub(crate) fn define_bodies(world: &mut KernelWorld, rows: &[Vec<String>]) {
    world.ensure_catalog();
    for row in rows.iter().skip(1) {
        let text = |i: usize| Some(row[i].clone()).filter(|cell| !cell.is_empty());
        let number = |i: usize| text(i).map(|cell| cell.parse().expect("a whole number"));
        record(
            world,
            FactPayload::SpaceBodyDefined {
                body: row[0].clone(),
                designation: row[0].clone(),
                mean_radius_m: 1_000_000,
                central_body: text(1),
                orbit_radius_m: number(2),
                mean_motion_ndeg_per_day: number(3),
                initial_phase_ndeg: number(4),
                reason: common::reason(),
                rotation_initial_ndeg: None,
                rotation_ndeg_per_day: None,
                gm_micro_km3_s2: None,
            },
        );
    }
}

#[given(expr = "une station {string} rattachée à {string}")]
pub(crate) fn attached_station(world: &mut KernelWorld, name: String, body: String) {
    let place = station(world, &name);
    record(
        world,
        FactPayload::PlaceBodyDeclared {
            place,
            body,
            anchor: None,
            distance_m: None,
            angle_ndeg: None,
        },
    );
}

#[given(expr = "une station {string} sans rattachement")]
fn unattached_station(world: &mut KernelWorld, name: String) {
    station(world, &name);
}

#[when(expr = "la distance de {string} à {string} est demandée au temps {int}")]
fn asks_distance(world: &mut KernelWorld, from: String, to: String, time_ms: i64) {
    let (from, to) = (world.id_of(&from), world.id_of(&to));
    world.facts_before_query = world.kernel.fact_log().len();
    let result = world.kernel.distance_between(from, to, time_ms);
    world.query = Some(QueryResult::Distance(result));
}

#[when(
    regex = r#"^un trajet de "([^"]*)" à "([^"]*)" est estimé, départ au temps (-?\d+), à (\d+) mm/s²$"#
)]
fn estimates_travel(
    world: &mut KernelWorld,
    from: String,
    to: String,
    departure_ms: i64,
    acceleration_mm_s2: i64,
) {
    let (from, to) = (world.id_of(&from), world.id_of(&to));
    world.facts_before_query = world.kernel.fact_log().len();
    let result = world
        .kernel
        .travel_estimate(from, to, departure_ms, acceleration_mm_s2);
    world.query = Some(QueryResult::Travel(result));
}

fn assert_close(what: &str, found: i64, expected: i64, tolerance: i64) {
    assert!(
        (found - expected).abs() <= tolerance,
        "{what}: {found}, expected {expected} within {tolerance}"
    );
}

fn estimate(world: &KernelWorld) -> TravelEstimate {
    match world.query.as_ref().expect("no query made") {
        QueryResult::Travel(Ok(estimate)) => *estimate,
        other => panic!("no estimate: {other:?}"),
    }
}

#[then(expr = "la distance est {int} m, à {int} m près")]
fn distance_is(world: &mut KernelWorld, expected: i64, tolerance: i64) {
    match world.query.as_ref().expect("no query made") {
        QueryResult::Distance(Ok(found)) => assert_close("distance", *found, expected, tolerance),
        other => panic!("no distance: {other:?}"),
    }
}

#[then(expr = "la durée estimée est {int} ms, à {int} ms près")]
fn duration_is(world: &mut KernelWorld, expected: i64, tolerance: i64) {
    assert_close("duration", estimate(world).duration_ms, expected, tolerance);
}

#[then(expr = "l'arrivée estimée est au temps {int}, à {int} ms près")]
fn arrival_is(world: &mut KernelWorld, expected: i64, tolerance: i64) {
    assert_close("arrival", estimate(world).arrival_ms, expected, tolerance);
}

#[then(expr = "la longueur estimée est {int} km, à {int} km près")]
fn length_is(world: &mut KernelWorld, expected: i64, tolerance: i64) {
    let found = estimate(world).distance_m;
    assert_close("length (m)", found, expected * 1_000, tolerance * 1_000);
}

#[then("la demande n'enregistre aucun fait")]
fn nothing_recorded(world: &mut KernelWorld) {
    assert_eq!(world.kernel.fact_log().len(), world.facts_before_query);
}
