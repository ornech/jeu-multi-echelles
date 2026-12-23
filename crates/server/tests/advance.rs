//! The advance of the world by the server (`specs/noyau/avance-du-monde.md`): AV-T01 to AV-T08.
//! The task is tested through one of its steps, called with a manual clock.

mod common;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use common::{ManualClock, Probe, open, position, submit, world_rig_timed};
use kernel::{
    EntityId, FactPayload, Intent, IntentRejection, Kernel, LogbookView, PositionView,
    QueryRefusal, VesselState, VesselView,
};
use server::advance::{CATCH_UP_SLICE, period_ms};
use server::connection::Server;
use server::starting::{self, StartingWorld};
use server::world_port::{PortStatus, WorldPort, WorldTime};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The starting world, loaded once.
fn world() -> &'static StartingWorld {
    static WORLD: OnceLock<StartingWorld> = OnceLock::new();
    WORLD.get_or_init(|| starting::load(&root()).expect("the starting world loads"))
}

fn probe_of(kernel: Kernel) -> Probe {
    Probe {
        kernel: Arc::new(Mutex::new(kernel)),
        calls: Arc::default(),
        control: Arc::new(Mutex::new(None::<HashMap<String, u64>>)),
        pause: Duration::ZERO,
    }
}

/// The real milliseconds after which the clock reads `ticks` region ticks.
fn real_ms(time: WorldTime, ticks: u64) -> u64 {
    ticks * period_ms(time)
}

/// Steps until caught up; the number of steps.
fn catch_up(server: &Server) -> usize {
    let mut steps = 0;
    loop {
        steps += 1;
        if server.advance_step().expect("the world advances").caught_up {
            return steps;
        }
    }
}

/// Three hours of the world: past the first deadline at Kourou and the end of the loadings
/// (`specs/noyau/ravitaillement-du-monde-de-depart.md`, RM-T05).
fn three_hours(time: WorldTime) -> u64 {
    3 * 3_600_000 / time.region_tick_ms
}

/// The vessels whose destination a fact of the log programmed.
fn departed(kernel: &Kernel) -> Vec<EntityId> {
    vessels_of(kernel, "vessel.destination.programmed")
}

/// The vessels named by the facts of this kind.
fn vessels_of(kernel: &Kernel, kind: &str) -> Vec<EntityId> {
    kernel
        .fact_log()
        .iter()
        .filter_map(|fact| match fact.payload() {
            FactPayload::Declared(d) if d.fact.name == kind => d
                .fields
                .get("vessel_id")
                .map(|v| EntityId(u64::try_from(*v).expect("an id"))),
            _ => None,
        })
        .collect()
}

/// A counter-based draw: the same root and index always give the same value.
fn draw(root: u64, index: u64) -> u64 {
    let mut z = root
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(index.wrapping_mul(0xBF58_476D_1CE4_E5B9));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// AV-T01: one jump, tick by tick, or jumps drawn on 5 roots give the same FactLog.
#[test]
fn av_t01_any_jumps_give_the_same_facts() {
    let target = three_hours(world().time);
    let mut once = world().kernel.clone();
    once.advance_to(target).expect("one jump");
    assert!(!departed(&once).is_empty(), "the cargo has left");
    let mut each = world().kernel.clone();
    for tick in 1..=target {
        each.advance_to(tick).expect("one tick");
    }
    assert!(once.fact_log().facts() == each.fact_log().facts());
    for root in 1..=5 {
        let mut jumps = world().kernel.clone();
        let (mut tick, mut index) = (0, 0);
        while tick < target {
            tick = target.min(tick + 1 + draw(root, index) % 37);
            jumps.advance_to(tick).expect("a jump");
            index += 1;
        }
        assert!(
            once.fact_log().facts() == jumps.fact_log().facts(),
            "root {root}"
        );
    }
}

/// AV-T02: without any intent, the steps of the task make the cargo of Kourou leave.
#[test]
fn av_t02_the_cargo_leaves_without_any_intent() {
    let probe = probe_of(world().kernel.clone());
    let rig = world_rig_timed(probe.clone(), world().time);
    rig.clock
        .advance(real_ms(world().time, three_hours(world().time)));
    catch_up(&rig.server);
    let kernel = probe.kernel.lock().unwrap();
    let left = departed(&kernel);
    // A short trip ends within the three hours: its vessel is in flight, or it has arrived.
    let arrived = vessels_of(&kernel, "vessel.flight.arrived");
    let in_flight = |vessel| {
        kernel.moored_at(vessel).is_none()
            && matches!(
                kernel.vessel_state(vessel),
                Ok(VesselState::InFlight { .. })
            )
    };
    assert!(left.iter().any(|&vessel| in_flight(vessel)), "a departure");
    for vessel in left {
        assert!(
            in_flight(vessel) || arrived.contains(&vessel),
            "{vessel:?} left and is nowhere"
        );
    }
    assert!(!probe.calls().contains(&"submit_intent"));
}

/// AV-T03: 200 ticks behind, the first step reaches one slice; four steps reach 200, and the
/// lock is free between two steps.
#[test]
fn av_t03_a_long_delay_is_caught_up_by_slices() {
    let probe = probe_of(world().kernel.clone());
    let rig = world_rig_timed(probe.clone(), world().time);
    rig.clock.advance(real_ms(world().time, 200));
    let first = rig.server.advance_step().expect("a step");
    assert_eq!((first.reached, first.caught_up), (CATCH_UP_SLICE, false));
    // Between two steps, a session gets the world: a query is answered.
    let mut client = open(&rig.server, 1);
    assert!(position(&mut client, 1).send.is_some());
    assert_eq!(1 + catch_up(&rig.server), 4);
    let last = rig.server.advance_step().expect("a step");
    assert_eq!((last.reached, last.caught_up), (200, true));
}

/// AV-T04: a clock that has not changed tick writes nothing.
#[test]
fn av_t04_the_same_tick_writes_nothing() {
    let probe = probe_of(world().kernel.clone());
    let rig = world_rig_timed(probe.clone(), world().time);
    rig.clock.advance(real_ms(world().time, 70));
    catch_up(&rig.server);
    let facts = probe.fact_count();
    let calls = probe.calls().len();
    rig.clock.advance(period_ms(world().time) / 2);
    let step = rig.server.advance_step().expect("a step");
    assert!(step.caught_up);
    assert_eq!(probe.fact_count(), facts);
    assert_eq!(probe.calls().len(), calls, "the kernel is not called");
}

/// A clock the test can set back: only to show an intent read before the reached tick.
#[derive(Default)]
struct SettableClock(std::sync::atomic::AtomicU64);

impl server::clock::Clock for SettableClock {
    fn now_ms(&self) -> u64 {
        self.0.load(std::sync::atomic::Ordering::SeqCst)
    }
}

/// AV-T05: after an advance to tick 10, an intent read at tick 8 is recorded at tick 10.
#[test]
fn av_t05_an_intent_never_goes_before_the_reached_tick() {
    let probe = Probe::load();
    let time = common::world_time();
    let clock = Arc::new(SettableClock::default());
    let server = Server::with_world(
        common::enrolments_of(&[(common::ACCOUNT, 1)]),
        clock.clone(),
        Box::new(common::CountingEntropy::default()),
        Box::new(probe.clone()),
        time,
    );
    let set = |ticks: u64| {
        clock
            .0
            .store(real_ms(time, ticks), std::sync::atomic::Ordering::SeqCst);
    };
    set(10);
    catch_up(&server);
    set(8);
    let mut client = open(&server, 1);
    let before = probe.fact_count();
    submit(&mut client, 1, "av-t05", common::departure("B1"));
    let kernel = probe.kernel.lock().unwrap();
    let facts = kernel.fact_log().facts();
    assert!(facts.len() > before, "the intent is recorded");
    assert!(facts[before..].iter().all(|f| f.tick() == 10));
}

/// A world whose deadlines fail at each advance.
struct Failing;

impl WorldPort for Failing {
    fn controlled_character(&self, _: &str) -> Option<EntityId> {
        None
    }
    fn intent_status(&self, _: &Intent) -> PortStatus {
        PortStatus::Unknown
    }
    fn submit_intent(&mut self, _: u64, _: &Intent) -> Result<(), IntentRejection> {
        unreachable!("no intent")
    }
    fn advance_to(&mut self, _: u64) -> Result<Vec<&'static str>, String> {
        Ok(vec!["market_overflow"])
    }
    fn read_logbook(&self, _: EntityId, _: Option<EntityId>) -> Result<LogbookView, QueryRefusal> {
        unreachable!("no query")
    }
    fn where_am_i(&self, _: EntityId) -> Result<PositionView, QueryRefusal> {
        unreachable!("no query")
    }
    fn vessel_view(&self, _: EntityId) -> Result<VesselView, QueryRefusal> {
        unreachable!("no query")
    }
    fn logbook_held_by(&self, _: EntityId) -> Option<EntityId> {
        None
    }
}

/// AV-T06: a failure reported by the advance is given with its code and tick, and the task
/// goes on.
#[test]
fn av_t06_a_failure_is_reported_and_the_task_goes_on() {
    let time = common::world_time();
    let clock = Arc::new(ManualClock::default());
    let server = Server::with_world(
        common::enrolments_of(&[]),
        clock.clone(),
        Box::new(common::CountingEntropy::default()),
        Box::new(Failing),
        time,
    );
    clock.advance(real_ms(time, 3));
    let step = server.advance_step().expect("the task goes on");
    assert_eq!((step.reached, step.failures), (3, vec!["market_overflow"]));
    clock.advance(real_ms(time, 2));
    assert_eq!(server.advance_step().expect("a later step").reached, 5);
}

/// AV-T07: a session that only asks queries changes no fact of the world but the presence of its
/// player.
#[test]
fn av_t07_a_watching_player_changes_no_fact() {
    let target = three_hours(world().time);
    let run = |watch: bool| {
        let probe = probe_of(world().kernel.clone());
        let rig = world_rig_timed(probe.clone(), world().time);
        let mut client = watch.then(|| open(&rig.server, 1));
        for _ in 0..target {
            rig.clock.advance(period_ms(world().time));
            catch_up(&rig.server);
            if let Some(client) = client.as_mut() {
                assert!(position(client, 1).send.is_some());
            }
        }
        let kernel = probe.kernel.lock().unwrap();
        kernel
            .fact_log()
            .facts()
            .iter()
            .map(|fact| (fact.tick(), fact.payload().clone()))
            .filter(|(_, payload)| {
                !matches!(payload, kernel::FactPayload::Declared(declared)
                    if declared.fact.name == "character.rest.changed")
            })
            .collect::<Vec<_>>()
    };
    assert!(run(true) == run(false));
}

/// AV-T08: no file of the server but the clock reads the system time.
#[test]
fn av_t08_only_the_clock_reads_the_system_time() {
    let sources = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for entry in std::fs::read_dir(sources).expect("the sources") {
        let path = entry.expect("a source").path();
        if path.file_name().is_some_and(|n| n == "clock.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("a source file");
        for call in ["Instant::now", "SystemTime"] {
            assert!(!text.contains(call), "{} reads {call}", path.display());
        }
    }
}
