//! Steps of `pilotage_auto_manuel.feature`: a pilot at the console commands the thrust of a
//! vessel in flight, and the kernel is asked what it does of it. Tanks, limits and arrivals are
//! those of the steps of the flight.

use std::collections::BTreeMap;

use cucumber::{given, then, when};
use kernel::{
    FactPayload, FlightLeg, FlightProgress, Intent, IntentBody, ManualCommand, OrbitalPoint,
    VesselState,
};

use crate::cargo_steps::{Berth, accepted, define_models, define_properties, record};
use crate::flight_steps::{advance, filled_tank, program, state, tank};
use crate::market_support::{TICK_MS, facts_of};
use crate::{KernelWorld, common, orbit_steps};

const CHANGED: &str = "vessel.thrust.changed";
const ALARM: &str = "vessel.braking.alarm";
const MISSED: &str = "vessel.braking.missed";
/// The tank of the vessel, full at the departure.
const TANK: i64 = 24_000;
/// Two engines at full thrust, in grams a second.
const FLOW_G_S: i64 = 2 * 608;
/// The tick at which the pilot takes the vessel over when the scenario does not say.
const TAKEN_OVER_AT: u64 = 20;
/// No scenario lasts longer.
const LONG: u64 = 2_000;

#[derive(Debug, Default)]
pub struct Thrust {
    /// The flight of the background, until its limits are known.
    waiting: Option<[String; 2]>,
    acceleration: i64,
    pilot: String,
    /// The vessel just before the last command, and its fuel.
    before: Option<(FlightProgress, i64)>,
    /// The way of the plan the pilot left.
    planned: Vec<FlightLeg>,
    orders: u32,
}

fn rows(table: &[&[&str]]) -> Vec<Vec<String>> {
    table
        .iter()
        .map(|row| row.iter().map(|cell| cell.to_string()).collect())
        .collect()
}

/// A vessel of two engines and one tank at a berth, and its pilot at the console.
fn piloted_vessel(world: &mut KernelWorld, vessel: &str, base: &str, pilot: &str) {
    let berth = Berth {
        base: base.to_string(),
        dock: None,
        dockable: None,
    };
    let modules = rows(&[&["", ""], &["thruster", "2"], &["fuel_tank", "1"]]);
    crate::cargo_steps::register_vessel(world, vessel.to_string(), &berth, &modules);
    let (vessel, character) = (world.id_of(vessel), world.ensure_character(pilot));
    record(
        world,
        FactPayload::VesselCrewMemberAssigned {
            vessel,
            character,
            role: None,
            reason: common::reason(),
        },
    );
}

/// Phobos and Deimos, as in `vol_et_carburant.feature`; the vessel leaves once the limits are
/// known.
#[given(
    expr = "le vaisseau {string} en vol de {string} vers {string}, en AUTO, avec le personnage {string} aux commandes"
)]
fn flying(world: &mut KernelWorld, vessel: String, from: String, to: String, pilot: String) {
    define_properties(
        world,
        &rows(&[
            &["", "", "", ""],
            &["fuel_flow", "unit.gram_per_second", "somme", "non"],
            &["fuel_capacity", "unit.kilogram", "somme", "non"],
            &["container_slots", "unit.container", "somme", "non"],
            &["container_capacity", "unit.kilogram", "minimum", "non"],
        ]),
    );
    define_models(
        world,
        &rows(&[
            &["", "fuel_flow", "fuel_capacity"],
            &["thruster", "608", ""],
            &["fuel_tank", "", "24000"],
        ]),
    );
    orbit_steps::define_bodies(
        world,
        &rows(&[
            &["", "", "", "", ""],
            &["mars", "", "", "", ""],
            &["phobos", "mars", "9378562", "1127970594380", "42245105582"],
            &["deimos", "mars", "23458413", "285137431840", "197050705314"],
        ]),
    );
    orbit_steps::attached_station(world, from.clone(), "deimos".to_string());
    orbit_steps::attached_station(world, to.clone(), "phobos".to_string());
    let console = common::plan().pieces[0].kind.clone();
    record(
        world,
        FactPayload::PresenceConventionDefined {
            starting_genre: console.clone(),
            crew_only_genres: Vec::new(),
            reason: common::reason(),
        },
    );
    record(
        world,
        FactPayload::RadarConventionDefined {
            viewing_genre: console,
            range_m: 10_000_000,
            reason: common::reason(),
        },
    );
    piloted_vessel(world, &vessel, &from, &pilot);
    world.thrust.pilot = pilot;
    world.thrust.waiting = Some([vessel, to]);
}

#[given(expr = "le préavis d'alarme de freinage de {int} secondes")]
fn braking_notice(world: &mut KernelWorld, seconds: i64) {
    let limits: Vec<_> = world
        .kernel
        .fact_log()
        .iter()
        .filter_map(|fact| match fact.payload() {
            FactPayload::FlightLimitDefined {
                max_acceleration,
                braking_notice_ms,
                ..
            } => Some((*max_acceleration, *braking_notice_ms)),
            _ => None,
        })
        .collect();
    let [(max_acceleration, notice_ms)] = limits[..] else {
        panic!("one flight limit: {limits:?}");
    };
    assert_eq!(notice_ms, seconds * 1_000);
    let [vessel, to] = world.thrust.waiting.take().expect("a flight to start");
    filled_tank(world, vessel.clone(), TANK);
    program(world, &to, &vessel, max_acceleration);
    accepted(world);
    world.thrust.acceleration = max_acceleration;
}

#[given(expr = "le vaisseau {string} amarré à {string}, avec le personnage {string} aux commandes")]
fn moored_with_pilot(world: &mut KernelWorld, vessel: String, base: String, pilot: String) {
    piloted_vessel(world, &vessel, &base, &pilot);
}

fn now_ms(world: &KernelWorld) -> i64 {
    i64::try_from(world.tick).expect("a small tick") * TICK_MS
}

/// The flight of a vessel at the current tick.
fn progress(world: &mut KernelWorld, vessel: &str) -> Option<FlightProgress> {
    let vessel = world.id_of(vessel);
    world
        .kernel
        .flight_progress(vessel, now_ms(world))
        .expect("a vessel")
}

fn command(world: &mut KernelWorld, pilot: &str, vessel: &str, manual: Option<ManualCommand>) {
    world.thrust.before = progress(world, vessel).map(|flight| (flight, tank(world, vessel)));
    if let Some((flight, _)) = &world.thrust.before
        && flight.manual.is_none()
    {
        world.thrust.planned = flight.legs.clone();
    }
    world.thrust.orders += 1;
    let character = world.ensure_character(pilot);
    let intent = Intent {
        intent_id: format!("thrust-{}", world.thrust.orders),
        character,
        session_character: character,
        body: IntentBody::ThrustCommand { manual },
    };
    let facts_before = world.kernel.fact_log().len();
    world.rejection = match world.kernel.submit_intent(world.tick, &intent) {
        Ok(_) => None,
        Err(rejection) => Some(rejection.reason()),
    };
    if world.rejection.is_some() {
        assert_eq!(world.kernel.fact_log().len(), facts_before);
    }
}

fn ahead(setpoint: i64) -> Option<ManualCommand> {
    Some(ManualCommand {
        setpoint,
        backward: false,
    })
}

fn astern(setpoint: i64) -> Option<ManualCommand> {
    Some(ManualCommand {
        setpoint,
        backward: true,
    })
}

/// The pilot of the scenario commands the thrust, and is obeyed.
fn obeyed(world: &mut KernelWorld, vessel: &str, manual: Option<ManualCommand>) {
    let pilot = world.thrust.pilot.clone();
    command(world, &pilot, vessel, manual);
    assert_eq!(world.rejection, None);
}

#[when(
    expr = "le personnage {string} demande une consigne de {int} vers l'avant pour {string} au tick {int}"
)]
fn asks_ahead(world: &mut KernelWorld, pilot: String, setpoint: i64, vessel: String, tick: u64) {
    advance(world, tick);
    command(world, &pilot, &vessel, ahead(setpoint));
}

#[when(
    expr = "le personnage {string} demande successivement les consignes {int}, {int} et {int} vers l'avant pour {string} aux ticks {int}, {int} et {int}"
)]
#[allow(clippy::too_many_arguments)]
fn asks_in_turn(
    world: &mut KernelWorld,
    pilot: String,
    first: i64,
    second: i64,
    third: i64,
    vessel: String,
    first_tick: u64,
    second_tick: u64,
    third_tick: u64,
) {
    for (setpoint, tick) in [
        (first, first_tick),
        (second, second_tick),
        (third, third_tick),
    ] {
        asks_ahead(world, pilot.clone(), setpoint, vessel.clone(), tick);
        assert_eq!(world.rejection, None);
    }
}

/// The braking point the alarm of the scenario announces.
fn announced(world: &KernelWorld) -> u64 {
    let alarm = facts_of(&world.kernel, ALARM).last().expect("an alarm");
    u64::try_from(alarm["braking_at"] / TICK_MS).expect("a tick")
}

#[when(
    regex = r#"^le personnage "([^"]*)" demande une consigne de (\d+) vers l'(avant|arrière) pour "([^"]*)" avant le top$"#
)]
fn asks_before_braking(
    world: &mut KernelWorld,
    pilot: String,
    setpoint: i64,
    sense: String,
    vessel: String,
) {
    let braking = announced(world);
    assert!(world.tick < braking);
    let manual = if sense == "avant" {
        ahead(setpoint)
    } else {
        astern(setpoint)
    };
    command(world, &pilot, &vessel, manual);
    assert_eq!(world.rejection, None);
    advance(world, braking);
}

#[when(expr = "le personnage {string} demande le retour en AUTO pour {string}")]
fn asks_auto(world: &mut KernelWorld, pilot: String, vessel: String) {
    command(world, &pilot, &vessel, None);
}

#[given(expr = "{string} en MANUEL avec une consigne de {int}")]
#[given(expr = "{string} en MANUEL avec une consigne de {int} vers l'avant, en approche de \"P1\"")]
fn by_hand_ahead(world: &mut KernelWorld, vessel: String, setpoint: i64) {
    advance(world, TAKEN_OVER_AT);
    obeyed(world, &vessel, ahead(setpoint));
}

#[given(expr = "{string} en MANUEL avec une consigne de {int} vers l'arrière")]
fn by_hand_astern(world: &mut KernelWorld, vessel: String, setpoint: i64) {
    advance(world, TAKEN_OVER_AT);
    obeyed(world, &vessel, astern(setpoint));
}

#[given(
    expr = "{string} en MANUEL avec une consigne de {int} vers l'avant, trop près de {string} pour s'y arrêter"
)]
fn by_hand_too_near(world: &mut KernelWorld, vessel: String, setpoint: i64, _to: String) {
    by_hand_ahead(world, vessel.clone(), setpoint);
    brakes_too_late(world, vessel);
}

/// Advances tick by tick until the engine has written such a fact.
fn advance_to_fact(world: &mut KernelWorld, name: &str) {
    while facts_of(&world.kernel, name).next().is_none() {
        assert!(world.tick < LONG, "no {name}");
        let next = world.tick + 1;
        advance(world, next);
    }
}

#[given(expr = "l'alarme de freinage de {string} est enregistrée")]
fn alarmed(world: &mut KernelWorld, _vessel: String) {
    advance_to_fact(world, ALARM);
}

/// The pilot only cuts the engines at the alarm, then starts them again on the last tick from
/// which a drifting vessel would still stop.
#[given(expr = "le top de freinage de {string} est dépassé sans plan de freinage réalisable")]
fn brakes_too_late(world: &mut KernelWorld, vessel: String) {
    let setpoint = manual_of(world, &vessel).setpoint;
    advance_to_fact(world, ALARM);
    obeyed(world, &vessel, ahead(0));
    let braking_ms = manual_of(world, &vessel)
        .braking_ms
        .expect("a braking point");
    let last = u64::try_from(braking_ms / TICK_MS).expect("a tick") - 1;
    advance(world, last);
    obeyed(world, &vessel, ahead(setpoint));
    advance_to_fact(world, MISSED);
}

fn manual_of(world: &mut KernelWorld, vessel: &str) -> kernel::ManualThrust {
    progress(world, vessel)
        .and_then(|flight| flight.manual)
        .expect("flown by hand")
}

#[then(expr = "{string} est en MANUEL à partir du tick {int}")]
fn by_hand_since(world: &mut KernelWorld, vessel: String, tick: i64) {
    let flight = progress(world, &vessel).expect("in flight");
    assert!(flight.manual.is_some());
    assert_eq!(flight.departure_ms, tick * TICK_MS);
}

#[then(expr = "{string} est toujours en MANUEL")]
fn still_by_hand(world: &mut KernelWorld, vessel: String) {
    manual_of(world, &vessel);
}

#[then(expr = "{string} est en AUTO")]
fn in_auto(world: &mut KernelWorld, vessel: String) {
    assert_eq!(progress(world, &vessel).expect("in flight").manual, None);
}

/// The changes of thrust of a vessel: their tick and their fields.
fn changes(world: &mut KernelWorld, vessel: &str) -> Vec<(u64, BTreeMap<String, i64>)> {
    let vessel = crate::cargo_steps::number(world, vessel);
    world
        .kernel
        .fact_log()
        .iter()
        .filter_map(|fact| match fact.payload() {
            FactPayload::Declared(d)
                if d.fact.name == CHANGED && d.fields["vessel_id"] == vessel =>
            {
                Some((fact.tick(), d.fields.clone()))
            }
            _ => None,
        })
        .collect()
}

fn mode(name: &str) -> i64 {
    match name {
        "auto" => 1,
        "manual" => 2,
        other => panic!("unknown mode {other}"),
    }
}

fn cause(name: &str) -> i64 {
    match name {
        "pilot" => 1,
        "braking_point" => 2,
        other => panic!("unknown cause {other}"),
    }
}

#[then(
    expr = "le fait \"thrust_changed\" de {string} porte le mode {string}, la cause {string} et la consigne {int}"
)]
fn changed_by_hand(
    world: &mut KernelWorld,
    vessel: String,
    by: String,
    why: String,
    setpoint: i64,
) {
    let changes = changes(world, &vessel);
    let [(_, fields)] = &changes[..] else {
        panic!("one change: {changes:?}");
    };
    assert_eq!(
        [fields["mode"], fields["cause"], fields["setpoint"]],
        [mode(&by), cause(&why), setpoint]
    );
}

#[then(
    expr = "le fait \"thrust_changed\" de {string} porte le mode {string} et la cause {string} au top"
)]
fn changed_at_braking(world: &mut KernelWorld, vessel: String, by: String, why: String) {
    let braking = announced(world);
    let (tick, fields) = changes(world, &vessel).pop().expect("a change");
    assert_eq!(
        (tick, fields["mode"], fields["cause"]),
        (braking, mode(&by), cause(&why))
    );
}

#[then(expr = "aucun fait \"thrust_changed\" de cause {string} n'est enregistré pour {string}")]
fn not_changed_by(world: &mut KernelWorld, why: String, vessel: String) {
    let changes = changes(world, &vessel);
    assert!(!changes.is_empty());
    assert!(
        changes.iter().all(|(_, f)| f["cause"] != cause(&why)),
        "{changes:?}"
    );
}

#[then(
    expr = "les faits \"thrust_changed\" de {string} portent les consignes {int}, {int} et {int} dans cet ordre"
)]
fn changed_in_turn(world: &mut KernelWorld, vessel: String, first: i64, second: i64, third: i64) {
    let found: Vec<_> = changes(world, &vessel)
        .into_iter()
        .map(|(_, fields)| fields["setpoint"])
        .collect();
    assert_eq!(found, [first, second, third]);
}

#[then("le rejeu complet des faits donne le même état que l'état courant")]
fn replayed(world: &mut KernelWorld) {
    assert_eq!(world.kernel.check_live_state(), Ok(()));
}

#[then(
    expr = "la position et la vitesse de {string} juste après le tick {int} sont celles de juste avant"
)]
fn continuous(world: &mut KernelWorld, vessel: String, tick: u64) {
    assert_eq!(world.tick, tick);
    let after = progress(world, &vessel).expect("in flight");
    let (before, _) = world.thrust.before.as_ref().expect("a command");
    assert_eq!(
        (after.position, after.velocity_mm_s),
        (before.position, before.velocity_mm_s)
    );
}

#[then(expr = "la vitesse de {string} est égale à celle du tick du passage en MANUEL")]
fn same_velocity(world: &mut KernelWorld, vessel: String) {
    let now = progress(world, &vessel).expect("in flight");
    let (before, _) = world.thrust.before.as_ref().expect("a command");
    assert_eq!(now.velocity_mm_s, before.velocity_mm_s);
}

#[then(expr = "le carburant à bord de {string} est inchangé")]
fn same_fuel(world: &mut KernelWorld, vessel: String) {
    let now = tank(world, &vessel);
    let (_, before) = world.thrust.before.as_ref().expect("a command");
    assert_eq!(now, *before);
}

/// The speed of a flight towards a point, times the way to it.
fn towards(flight: &FlightProgress, from: OrbitalPoint, to: OrbitalPoint) -> i128 {
    i128::from(flight.velocity_mm_s.0) * i128::from(to.x_m - from.x_m)
        + i128::from(flight.velocity_mm_s.1) * i128::from(to.y_m - from.y_m)
}

#[then(
    expr = "la vitesse de {string} vers {string} est inférieure à celle du tick du passage en MANUEL"
)]
fn slower(world: &mut KernelWorld, vessel: String, to: String) {
    let now = progress(world, &vessel).expect("in flight");
    let place = world.id_of(&to);
    let (before, _) = world.thrust.before.as_ref().expect("a command");
    let aim = world
        .kernel
        .place_position(place, now_ms(world))
        .expect("a place");
    assert!(
        towards(&now, before.position, aim) < towards(before, before.position, aim),
        "{now:?}"
    );
}

/// What the plan the pilot left burned until `tick`, in kilograms: a mass flow times a time, for
/// each stretch of its way.
fn burned_by_plan(planned: &[FlightLeg], tick: u64, full_mm_s2: i64) -> i64 {
    let until_ms = i64::try_from(tick).expect("a small tick") * TICK_MS;
    // In g/s, nm/s^2 and ms.
    let burned: i128 = planned
        .iter()
        .map(|leg| {
            let (x, y) = (
                i128::from(leg.thrust_nm_s2.0),
                i128::from(leg.thrust_nm_s2.1),
            );
            let lasted_ms = (leg.end_ms.min(until_ms) - leg.start_ms).max(0);
            i128::from(FLOW_G_S) * (x * x + y * y).isqrt() * i128::from(lasted_ms)
        })
        .sum();
    let kilogram = i128::from(full_mm_s2) * 1_000_000_000_000;
    i64::try_from((burned + kilogram - 1) / kilogram).expect("a small mass")
}

/// What the engines burned since the departure: the plan until the pilot took over, then the
/// share of each command; a mass flow times a time.
pub(crate) fn burned_by_hand(world: &mut KernelWorld, vessel: &str) -> i64 {
    let changes = changes(world, vessel);
    let (taken_over, first) = &changes[0];
    let full = world.thrust.acceleration;
    let mut burned = burned_by_plan(&world.thrust.planned, *taken_over, full);
    let (mut share, mut since) = (first["setpoint"], *taken_over);
    let end = (world.tick, BTreeMap::new());
    for (tick, fields) in changes[1..].iter().chain([&end]) {
        let seconds = i64::try_from(tick - since).expect("a small tick") * TICK_MS / 1_000;
        let grams = FLOW_G_S * seconds * share / 10_000;
        // The tank gives whole kilograms, at each change of thrust.
        burned += grams.div_euclid(1_000) + i64::from(grams % 1_000 > 0);
        since = *tick;
        share = fields.get("setpoint").copied().unwrap_or(0);
    }
    burned
}

#[when(expr = "le monde avance jusqu'au tick où {string} passe au point de {string}")]
fn advancing_past(world: &mut KernelWorld, vessel: String, to: String) {
    brakes_too_late(world, vessel.clone());
    let place = world.id_of(&to);
    let gap = |world: &mut KernelWorld| {
        let at = progress(world, &vessel).expect("in flight").position;
        let aim = world
            .kernel
            .place_position(place, now_ms(world))
            .expect("a place");
        i128::from(aim.x_m - at.x_m).pow(2) + i128::from(aim.y_m - at.y_m).pow(2)
    };
    let mut nearest = gap(world);
    loop {
        assert!(world.tick < LONG, "never past {to}");
        let next = world.tick + 1;
        advance(world, next);
        let now = gap(world);
        if now > nearest {
            return;
        }
        nearest = now;
    }
}

#[then(expr = "{string} n'est pas amarrée à {string}")]
fn not_moored(world: &mut KernelWorld, vessel: String, to: String) {
    let destination = world.id_of(&to);
    assert!(
        matches!(state(world, &vessel), VesselState::InFlight { destination: d, .. } if d == destination)
    );
}

#[when(expr = "le monde avance jusqu'au top de freinage de {string}")]
fn advancing_to_braking(world: &mut KernelWorld, _vessel: String) {
    advance_to_fact(world, ALARM);
    let braking = announced(world);
    advance(world, braking);
}

#[then(expr = "le fait \"braking_alarm\" de {string} est enregistré {int} secondes avant le top")]
fn alarm_recorded(world: &mut KernelWorld, vessel: String, seconds: i64) {
    let vessel = crate::cargo_steps::number(world, &vessel);
    let found: Vec<_> = world
        .kernel
        .fact_log()
        .iter()
        .filter_map(|fact| match fact.payload() {
            FactPayload::Declared(d) if d.fact.name == ALARM => Some((fact.tick(), &d.fields)),
            _ => None,
        })
        .collect();
    let [(tick, fields)] = found[..] else {
        panic!("one alarm: {found:?}");
    };
    assert_eq!(fields["vessel_id"], vessel);
    let alarm_at = fields["braking_at"] - seconds * 1_000;
    assert_eq!(fields["alarm_at"], alarm_at);
    // The alarm keeps the region tick: it is counted from the minute in which braking falls.
    let braking_minute = fields["braking_at"] / TICK_MS * TICK_MS;
    let rung = (braking_minute - seconds * 1_000) / TICK_MS;
    assert_eq!(i64::try_from(tick), Ok(rung));
}

#[then(expr = "le monde avance jusqu'à l'arrivée de {string} et {string} est amarrée à {string}")]
fn arrives(world: &mut KernelWorld, vessel: String, same: String, to: String) {
    assert_eq!(vessel, same);
    advance_to_fact(world, "vessel.docking.completed");
    let station = world.id_of(&to);
    assert_eq!(state(world, &vessel), VesselState::Moored { station });
}

#[then(expr = "le fait \"braking_missed\" de {string} est enregistré")]
fn missed(world: &mut KernelWorld, vessel: String) {
    let vessel = crate::cargo_steps::number(world, &vessel);
    let found: Vec<_> = facts_of(&world.kernel, MISSED).collect();
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["vessel_id"], vessel);
}
