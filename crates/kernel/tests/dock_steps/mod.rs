//! Steps of `attente_et_docks.feature` (`specs/noyau/attente-et-docks.md`): a station whose
//! docks are counted, vessels at a dock or holding near it, and the replay of both. The world
//! is the one of `vol_et_carburant.feature`, built by the first sentence of a scenario.

use cucumber::{given, then, when};
use kernel::{
    Emitter, EntityId, FactLog, FactPayload, Hash, JournalHeader, Kernel, KernelSnapshot,
    SubmitError, TypeRef, VesselState,
};

use crate::cargo_steps::{Berth, define_models, define_properties, record, register_vessel};
use crate::flight_steps::{advance, filled_tank, flight_limit, program, state};
use crate::orbit_steps::define_bodies;
use crate::{KernelWorld, market_support};

/// The flight limit and the acceleration of the scenarios, in mm/s².
const ACCELERATION: i64 = 9_810;
/// What the tank of a vessel that leaves to hold receives, in kg.
const FUEL: i64 = 24_000;
/// The station the vessels leave from, whose docks are not counted.
const BASE: &str = "B1";
/// Ticks a flight from the base may last before a step gives up.
const LONGEST_FLIGHT: u64 = 1_000;

/// What the steps remember between the sentences of a scenario.
#[derive(Debug, Default)]
pub struct Docks {
    /// The station whose docks the scenario counts, and how many.
    counted: Option<(String, u32)>,
    /// The snapshot of tick 0, taken before the time first advances.
    snapshot: Option<KernelSnapshot>,
    /// The head of the log before a fact of it was altered.
    head: Option<Hash>,
    /// Code of the last refusal of a docking or of a replay.
    refusal: Option<&'static str>,
}

fn table(rows: &[&[&str]]) -> Vec<Vec<String>> {
    rows.iter()
        .map(|row| row.iter().map(|cell| (*cell).to_string()).collect())
        .collect()
}

fn properties() -> Vec<Vec<String>> {
    table(&[
        &["propriété", "unité", "agrégation", "exigée"],
        &["mass", "unit.kilogram", "somme", "oui"],
        &["thrust", "unit.newton", "somme", "non"],
        &[
            "exhaust_velocity",
            "unit.metre_per_second",
            "minimum",
            "non",
        ],
        &["fuel_capacity", "unit.kilogram", "somme", "non"],
        &["container_slots", "unit.container", "somme", "non"],
        &["container_capacity", "unit.kilogram", "minimum", "non"],
    ])
}

fn models() -> Vec<Vec<String>> {
    let header: &[&str] = &[
        "modèle",
        "mass",
        "thrust",
        "exhaust_velocity",
        "fuel_capacity",
        "container_slots",
        "container_capacity",
    ];
    table(&[
        header,
        &["hull", "15000", "", "", "", "", ""],
        &["fusion_reactor", "15000", "", "", "", "", ""],
        &["thruster", "4000", "608220", "1000000", "", "", ""],
        &["radiator", "8000", "", "", "", "", ""],
        &["hold", "3500", "", "", "", "4", "10000"],
        &["generator", "3000", "", "", "", "", ""],
        &["recycler", "2000", "", "", "", "", ""],
        &["fuel_tank", "2000", "", "", "24000", "", ""],
        &["infirmary", "1500", "", "", "", "", ""],
        &["airlock_control", "1000", "", "", "", "", ""],
        &["flight_computer", "500", "", "", "", "", ""],
        &["antenna", "500", "", "", "", "", ""],
    ])
}

fn bodies() -> Vec<Vec<String>> {
    table(&[
        &["corps", "corps central", "rayon", "mouvement", "phase"],
        &["mars", "", "", "", ""],
        &["phobos", "mars", "9378562", "1127970594380", "42245105582"],
        &["deimos", "mars", "23458413", "285137431840", "197050705314"],
    ])
}

/// The modules of every vessel of the scenarios: those of the Aube of the flight examples.
fn fitting() -> Vec<Vec<String>> {
    let mut rows = vec![vec!["modèle".to_string(), "quantité".to_string()]];
    for (model, count) in [
        ("hull", "1"),
        ("fusion_reactor", "1"),
        ("thruster", "2"),
        ("radiator", "1"),
        ("hold", "1"),
        ("generator", "1"),
        ("recycler", "1"),
        ("fuel_tank", "1"),
        ("infirmary", "1"),
        ("airlock_control", "1"),
        ("flight_computer", "1"),
        ("antenna", "1"),
    ] {
        rows.push(vec![model.to_string(), count.to_string()]);
    }
    rows
}

/// Whether a class of the catalogue can dock: the `amarrable` of its sheet.
fn dockable(class: &str) -> bool {
    let sheet = market_support::repository_file(&format!("data/catalogue/vaisseaux/{class}.json"));
    let sheet: serde_json::Value = serde_json::from_str(&sheet).expect("a class sheet");
    sheet["amarrable"].as_bool().expect("a dockable flag")
}

/// The world of the scenario at tick 0: the base, the station with its docks, and the Aube at
/// the base, of a class that can dock or not.
fn build(world: &mut KernelWorld, station: &str, docks: u32, aube_dockable: bool) {
    world.tick = 0;
    define_properties(world, &properties());
    define_models(world, &models());
    define_bodies(world, &bodies());
    for (name, docks, body) in [(BASE, None, "deimos"), (station, Some(docks), "phobos")] {
        let place = crate::cargo_steps::station_with_docks(world, name, docks);
        record(
            world,
            FactPayload::PlaceBodyDeclared {
                place,
                body: body.to_string(),
                anchor: None,
                distance_m: None,
                angle_ndeg: None,
            },
        );
    }
    let berth = Berth {
        base: BASE.to_string(),
        dock: None,
        dockable: Some(aube_dockable),
    };
    register_vessel(world, "Aube".to_string(), &berth, &fitting());
    flight_limit(world, ACCELERATION);
    world.docks.counted = Some((station.to_string(), docks));
}

#[given(regex = r#"^"([^"]*)" a (\d+) docks?$"#)]
fn counted_docks(world: &mut KernelWorld, station: String, docks: u32) {
    build(world, &station, docks, true);
}

/// The Aube is registered with the world: a class that cannot dock gives it again.
#[given(expr = "{string} est de classe {string}")]
fn of_class(world: &mut KernelWorld, vessel: String, class: String) {
    assert_eq!(vessel, "Aube", "only the Aube changes class");
    let (station, docks) = world.docks.counted.clone().expect("the docks first");
    *world = KernelWorld::default();
    build(world, &station, docks, dockable(&class));
}

/// A vessel of the scenario fitted like the Aube, at the base or at a dock.
fn new_vessel(world: &mut KernelWorld, name: &str, base: &str, dock: Option<u32>, dockable: bool) {
    let berth = Berth {
        base: base.to_string(),
        dock,
        dockable: Some(dockable),
    };
    register_vessel(world, name.to_string(), &berth, &fitting());
}

#[given(expr = "{string} est à quai à {string} au dock {int}")]
fn at_dock(world: &mut KernelWorld, vessel: String, station: String, dock: u32) {
    new_vessel(world, &vessel, &station, Some(dock), true);
}

/// The snapshot of tick 0, before the time first advances (AD-T08).
fn snapshot_at_start(world: &mut KernelWorld) {
    if world.tick == 0 && world.docks.snapshot.is_none() {
        let snapshot = world.kernel.snapshot(0).expect("the snapshot of tick 0");
        world.docks.snapshot = Some(snapshot);
    }
}

/// Advances one tick at a time until the vessel no longer flies.
fn until_arrival(world: &mut KernelWorld, vessel: &str) {
    for _ in 0..LONGEST_FLIGHT {
        if !matches!(
            state(world, vessel),
            VesselState::InFlight { .. } | VesselState::Approaching { .. }
        ) {
            return;
        }
        let next = world.tick + 1;
        advance(world, next);
    }
    panic!("{vessel} still flies");
}

/// Whether a vessel of the scenario occupies `dock` at `station`.
fn occupied(world: &mut KernelWorld, station: EntityId, dock: u32) -> bool {
    let vessels: Vec<EntityId> = world.ids.values().copied().collect();
    vessels.into_iter().any(|vessel| {
        world.kernel.moored_at(vessel) == Some(station)
            && world.kernel.dock_of(vessel) == Some(dock)
    })
}

/// The vessel leaves the base at tick `since`, or at once when the world is past it, and holds
/// near the station: the order of the ticks is the order of the waits (AD-T05). The free
/// docks are taken first by vessels of their own, so that a vessel that can dock holds.
fn holding(world: &mut KernelWorld, vessel: &str, class: Option<&str>, station: &str, since: u64) {
    let can_dock = class.is_none_or(dockable);
    if !world.ids.contains_key(vessel) {
        new_vessel(world, vessel, BASE, None, can_dock);
    }
    let place = world.id_of(station);
    let (_, docks) = world.docks.counted.clone().expect("the docks first");
    if can_dock {
        for dock in 1..=docks {
            if !occupied(world, place, dock) {
                new_vessel(
                    world,
                    &format!("occupant {dock}"),
                    station,
                    Some(dock),
                    true,
                );
            }
        }
    }
    snapshot_at_start(world);
    if since > world.tick {
        advance(world, since);
    }
    filled_tank(world, vessel.to_string(), FUEL);
    program(world, station, vessel, ACCELERATION);
    crate::cargo_steps::accepted(world);
    until_arrival(world, vessel);
    let expected = VesselState::Holding { station: place };
    assert_eq!(state(world, vessel), expected, "{vessel}");
}

#[given(expr = "{string} est en attente près de {string} depuis le tick {int}")]
fn holding_since(world: &mut KernelWorld, vessel: String, station: String, since: u64) {
    holding(world, &vessel, None, &station, since);
}

#[given(expr = "{string} de classe {string} est en attente près de {string} depuis le tick {int}")]
fn of_class_holding_since(
    world: &mut KernelWorld,
    vessel: String,
    class: String,
    station: String,
    since: u64,
) {
    holding(world, &vessel, Some(&class), &station, since);
}

#[when(expr = "le monde avance jusqu'à l'arrivée de {string}")]
fn advances_to_arrival(world: &mut KernelWorld, vessel: String) {
    until_arrival(world, &vessel);
}

#[when(expr = "l'amarrage de {string} à {string} au dock {int} est soumis")]
fn docking_submitted(world: &mut KernelWorld, vessel: String, station: String, dock: i64) {
    let fields = [
        ("vessel_id", crate::cargo_steps::number(world, &vessel)),
        ("station", crate::cargo_steps::number(world, &station)),
        ("dock", dock),
    ];
    let fact = TypeRef {
        name: "vessel.docking.completed".into(),
        version: 2,
    };
    let tick = world.tick;
    let refused = world.kernel.inject_source_fact(
        tick,
        Emitter::WorldEngine,
        fact,
        market_support::fields(&fields),
    );
    world.docks.refusal = match refused {
        Err(SubmitError::Flight(error)) => Some(error.code()),
        other => panic!("not refused by the docks: {other:?}"),
    };
}

#[then(expr = "l'amarrage est rejeté avec le motif {string}")]
fn docking_refused(world: &mut KernelWorld, code: String) {
    assert_eq!(world.docks.refusal, Some(code.as_str()));
}

/// The state once the engine has written what it owes at the current tick: a docking at a
/// freed dock follows the departure in the same tick (AD-T05).
fn settled(world: &mut KernelWorld, vessel: &str) -> VesselState {
    let tick = world.tick;
    advance(world, tick);
    state(world, vessel)
}

#[then(expr = "{string} est à quai à {string} au dock {int}")]
fn moored_at_dock(world: &mut KernelWorld, vessel: String, station: String, dock: u32) {
    let station = world.id_of(&station);
    assert_eq!(settled(world, &vessel), VesselState::Moored { station });
    let vessel = world.id_of(&vessel);
    assert_eq!(world.kernel.dock_of(vessel), Some(dock));
}

#[then(expr = "{string} est en attente près de {string}")]
fn holds(world: &mut KernelWorld, vessel: String, station: String) {
    let station = world.id_of(&station);
    assert_eq!(settled(world, &vessel), VesselState::Holding { station });
}

/// The reason of the last holding of a vessel: 1, no free dock; 2, a class that cannot dock.
fn holding_reason(world: &mut KernelWorld, vessel: &str) -> i64 {
    let vessel = crate::cargo_steps::number(world, vessel);
    world
        .kernel
        .fact_log()
        .iter()
        .rev()
        .find_map(|fact| match fact.payload() {
            FactPayload::Declared(d)
                if d.fact.name == "vessel.holding.started" && d.fields["vessel_id"] == vessel =>
            {
                Some(d.fields["reason"])
            }
            _ => None,
        })
        .expect("a holding")
}

#[then(expr = "{string} est en attente près de {string}, faute de dock libre")]
fn holds_without_dock(world: &mut KernelWorld, vessel: String, station: String) {
    holds(world, vessel.clone(), station);
    assert_eq!(holding_reason(world, &vessel), 1);
}

#[then(expr = "{string} est en attente près de {string}, sa classe n'étant pas amarrable")]
fn holds_not_dockable(world: &mut KernelWorld, vessel: String, station: String) {
    holds(world, vessel.clone(), station);
    assert_eq!(holding_reason(world, &vessel), 2);
}

#[then(expr = "{string} n'est ni à quai ni en vol")]
fn neither_moored_nor_flying(world: &mut KernelWorld, vessel: String) {
    let found = settled(world, &vessel);
    assert!(
        !matches!(
            found,
            VesselState::Moored { .. } | VesselState::InFlight { .. }
        ),
        "{found:?}"
    );
    let vessel = world.id_of(&vessel);
    assert_eq!(world.kernel.moored_at(vessel), None);
}

#[given("un fait du FactLog altéré après son enregistrement")]
fn fact_altered(world: &mut KernelWorld) {
    world.docks.head = Some(world.kernel.fact_log().head());
    let facts = world.kernel.fact_log().facts();
    let index = facts.len() - 1;
    // The same payload in a log of another seed: a fact whose hash breaks the chain.
    let header = JournalHeader {
        seed: 1,
        ..JournalHeader::UNSEEDED
    };
    let mut other = FactLog::with_header("r1", header);
    for fact in &facts[..=index] {
        other
            .append(fact.tick(), fact.executor(), fact.payload().clone())
            .expect("same order");
    }
    let altered = other.facts()[index].clone();
    world.kernel.fact_log_mut().facts_mut()[index] = altered;
}

#[when("le FactLog est rejoué depuis l'instantané du tick 0")]
fn replayed(world: &mut KernelWorld) {
    let snapshot = world.docks.snapshot.clone().expect("a snapshot of tick 0");
    let log = world.kernel.fact_log().clone();
    let head = world.docks.head.unwrap_or_else(|| log.head());
    match Kernel::restore(&snapshot, log, head) {
        Ok(kernel) => world.kernel = kernel,
        Err(error) => world.docks.refusal = error.code(),
    }
}

#[then(expr = "le rejeu est refusé avec le motif {string}")]
fn replay_refused(world: &mut KernelWorld, code: String) {
    assert_eq!(world.docks.refusal, Some(code.as_str()));
}
