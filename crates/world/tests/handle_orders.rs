//! MC-T04 to MC-T08 (`specs/noyau/mfd-cargo.md`, section 7): the `handle` order of the
//! commander to a crew member, played on the single starting world.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use kernel::{
    ContainerPlace, CrewCommand, CrewOrderEnd, CrewOrderKind, EntityId, FactPayload,
    HandleDirection, Intent, IntentBody, Kernel,
};

const OFFER: EntityId = EntityId(900_000_000_000);
const ORIGIN: EntityId = EntityId(1);
const START: u64 = 10;
/// The most crew numbers tried to find a member the commander can order.
const CREW_NUMBERS: u64 = 12;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

struct Base {
    kernel: Kernel,
    character: EntityId,
}

fn base() -> &'static Base {
    static BASE: OnceLock<Base> = OnceLock::new();
    BASE.get_or_init(|| {
        let loaded = world::starting::load(&repo()).expect("the starting world");
        let files = starting_world::Sources::read(
            &repo().join("data/monde-depart"),
            &repo().join("data/catalogue"),
        )
        .expect("the starting-world files");
        let root = starting_world::game_root(&files).expect("a root");
        let rows = starting_world::load(&files, root).expect("the rows");
        let character = rows["personnage"]
            .iter()
            .find_map(|p| p["controler"].as_str().map(|_| p["id"].as_u64().unwrap()))
            .map(EntityId)
            .expect("the controlled character");
        Base {
            kernel: loaded.kernel,
            character,
        }
    })
}

struct Run {
    kernel: Kernel,
    tick: u64,
    counter: u64,
    containers: Vec<EntityId>,
}

impl Run {
    /// The starting world, with three containers of the player prepared on the drop zone.
    fn new() -> Self {
        let character = base().character;
        let mut kernel = base().kernel.clone();
        kernel.advance_to(START).expect("advanced");
        let vessel = kernel.vessel_view(character).expect("a vessel").vessel;
        let mut run = Run {
            kernel,
            tick: START,
            counter: 0,
            containers: Vec::new(),
        };
        let counter = run
            .kernel
            .station_counter(ORIGIN)
            .expect("a counter at the origin");
        assert!(run.submit(IntentBody::CounterEnter {
            counter,
            issuer: None
        }));
        let capacity = run
            .kernel
            .vessel_property(vessel, "container_capacity")
            .expect("a capacity");
        for _ in 0..3 {
            assert!(run.submit(IntentBody::DeliveryContractAccept {
                contract: OFFER,
                vessel,
                container: None,
                quantity: Some(capacity),
            }));
            run.advance(40);
        }
        run.containers = run
            .kernel
            .container_ids()
            .filter(|id| {
                run.kernel.cargo_container(*id).is_some_and(|c| {
                    matches!(c.place, ContainerPlace::DropZone(_))
                        && c.lines.iter().any(|line| line.part.is_some())
                })
            })
            .collect();
        assert_eq!(run.containers.len(), 3, "three containers dropped");
        run
    }

    fn submit(&mut self, body: IntentBody) -> bool {
        self.counter += 1;
        let intent = Intent {
            intent_id: format!("mc-{}", self.counter),
            character: base().character,
            session_character: base().character,
            body,
        };
        self.kernel.submit_intent(self.tick, &intent).is_ok()
    }

    fn advance(&mut self, ticks: u64) {
        self.tick += ticks;
        self.kernel.advance_to(self.tick).expect("advanced");
    }

    /// Gives `command` to the first crew number that accepts it; its member.
    fn order(&mut self, command: CrewCommand) -> Option<EntityId> {
        for number in 1..=CREW_NUMBERS {
            self.counter += 1;
            let intent = Intent {
                intent_id: format!("mc-{}", self.counter),
                character: base().character,
                session_character: base().character,
                body: IntentBody::CrewOrder {
                    member: number,
                    command: command.clone(),
                    by_intercom: true,
                },
            };
            if let Ok(fact) = self.kernel.submit_intent(self.tick, &intent) {
                match fact.payload() {
                    FactPayload::CrewOrderAccepted { member, .. }
                    | FactPayload::CrewOrderEnded { member, .. } => return Some(*member),
                    _ => {}
                }
            }
        }
        None
    }

    fn ended(&self) -> Vec<(EntityId, CrewOrderEnd, Option<String>)> {
        self.kernel
            .fact_log()
            .iter()
            .filter_map(|f| match f.payload() {
                FactPayload::CrewOrderEnded {
                    member,
                    kind: CrewOrderKind::Handle,
                    reason,
                    code,
                    ..
                } => Some((*member, *reason, code.clone())),
                _ => None,
            })
            .collect()
    }

    fn handle(&mut self, direction: HandleDirection, container: Option<EntityId>) -> EntityId {
        self.order(CrewCommand::Handle {
            direction,
            container,
        })
        .expect("a crew member accepts the order")
    }
}

/// MC-T04: the order is accepted whatever the state of the ramp; on a closed ramp the attempt
/// is refused with the code of the handling rules.
#[test]
fn mc_t04_a_handle_order_is_accepted_and_refused_with_the_code_of_b5() {
    let mut run = Run::new();
    let container = run.containers[0];
    // The container waits on the drop zone: unloading it from the hold is refused by B5.
    let member = run.handle(HandleDirection::Unload, Some(container));
    run.advance(60);
    let ended = run.ended();
    assert_eq!(ended.len(), 1, "{ended:?}");
    assert_eq!(ended[0].0, member);
    assert_eq!(ended[0].1, CrewOrderEnd::Refused);
    assert_eq!(ended[0].2.as_deref(), Some("cargo_unknown_container"));
    assert!(run.kernel.handling_tasks().is_empty());
}

/// MC-T05: "all" gives a queue of tasks, one after the other; each fact names the member and
/// the commander.
#[test]
fn mc_t05_load_all_is_a_queue_of_tasks_of_the_same_member() {
    let mut run = Run::new();
    assert!(run.submit(IntentBody::RampCommand { open: true }));
    run.advance(10);
    let member = run.handle(HandleDirection::Load, None);
    for _ in 0..60 {
        run.advance(10);
        for (id, _) in run.kernel.handling_tasks() {
            run.submit(IntentBody::HandlingPlace { task: id, slot: 1 });
        }
    }
    let facts: Vec<_> = run
        .kernel
        .fact_log()
        .iter()
        .filter_map(|f| match f.payload() {
            FactPayload::CrewOrderAccepted {
                member: m,
                ordered_by,
                kind: CrewOrderKind::Handle,
                ..
            } => Some((*m, *ordered_by)),
            _ => None,
        })
        .collect();
    assert_eq!(facts, vec![(member, base().character)]);
    assert!(run.ended().iter().all(|(m, _, _)| *m == member));
}

/// MC-T06: an order cancelled by `release` leaves every container in one place and writes
/// `crew.order.ended`.
#[test]
fn mc_t06_release_leaves_one_place_per_container() {
    let mut run = Run::new();
    assert!(run.submit(IntentBody::RampCommand { open: true }));
    run.advance(10);
    let member = run.handle(HandleDirection::Load, None);
    run.advance(6);
    assert!(run.order(CrewCommand::Release).is_some());
    run.advance(30);
    assert!(
        run.ended()
            .iter()
            .any(|(m, reason, _)| *m == member && *reason == CrewOrderEnd::Released)
    );
    for id in &run.containers {
        assert!(run.kernel.cargo_container(*id).is_some());
    }
}

fn play(run: &mut Run) {
    assert!(run.submit(IntentBody::RampCommand { open: true }));
    run.advance(10);
    run.handle(HandleDirection::Load, None);
    run.advance(40);
}

/// MC-T07: a restart from a snapshot replays the orders after it and gives the same state.
#[test]
fn mc_t07_replay_from_a_snapshot_with_handle_orders() {
    let mut run = Run::new();
    assert!(run.submit(IntentBody::RampCommand { open: true }));
    run.advance(10);
    let snapshot = run.kernel.snapshot(run.tick).expect("taken");
    run.advance(1);
    run.handle(HandleDirection::Load, None);
    run.advance(80);
    let log = run.kernel.fact_log().clone();
    let head = log.head();
    let restored = Kernel::restore(&snapshot, log, head).expect("restored");
    assert_eq!(restored.handling_tasks(), run.kernel.handling_tasks());
    let tick = run.tick;
    let [a, b] = [run.kernel, restored].map(|mut k| k.snapshot(tick).expect("taken").state_hash());
    assert_eq!(a, b);
}

/// MC-T08: the same orders on the same world give the same facts.
#[test]
fn mc_t08_the_same_orders_give_the_same_facts() {
    let [a, b] = [(); 2].map(|_| {
        let mut run = Run::new();
        play(&mut run);
        run.kernel.fact_log().clone()
    });
    assert_eq!(a, b);
}
