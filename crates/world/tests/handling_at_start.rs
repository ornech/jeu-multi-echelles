//! HM-T09 and HM-T10 (`specs/noyau/manutention-et-chargement.md`, section 7), played on the
//! single starting world: random sequences of handling orders and cancellations keep every
//! container in one place and the traded good in balance, and a restart from a snapshot gives
//! the same handling state as the live kernel.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use kernel::{ContainerPlace, EntityId, Intent, IntentBody, Kernel};

const OFFER: EntityId = EntityId(900_000_000_000);
const ORIGIN: EntityId = EntityId(1);
/// The good of the offer: sugar.
const GOOD: i64 = 2;
const START: u64 = 10;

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

/// A counter-based draw in `0..bound`: the same seed and step give the same value.
fn draw(seed: u64, step: u64, kind: u64, bound: u64) -> u64 {
    let mut x = seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(step.wrapping_mul(0xBF58_476D_1CE4_E5B9))
        .wrapping_add(kind.wrapping_mul(0x94D0_49BB_1331_11EB));
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    x % bound
}

struct Run {
    kernel: Kernel,
    tick: u64,
    counter: u64,
    vessel: EntityId,
    containers: Vec<EntityId>,
    slots: i64,
}

impl Run {
    /// The starting world, with three containers of the player prepared on the drop zone.
    fn new() -> Self {
        let character = base().character;
        let mut kernel = base().kernel.clone();
        kernel.advance_to(START).expect("advanced");
        let vessel = kernel.vessel_view(character).expect("a vessel").vessel;
        let slots = kernel
            .vessel_property(vessel, "container_slots")
            .expect("slots");
        let mut run = Run {
            kernel,
            tick: START,
            counter: 0,
            vessel,
            containers: Vec::new(),
            slots,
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
            intent_id: format!("hm-{}", self.counter),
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

    /// One random order of the sequence `seed`, refused or not.
    fn step(&mut self, seed: u64, step: u64) {
        let pick = |n: usize, kind: u64| draw(seed, step, kind, n as u64) as usize;
        let tasks: Vec<i64> = self
            .kernel
            .handling_tasks()
            .iter()
            .map(|(id, _)| *id)
            .collect();
        let task = (!tasks.is_empty()).then(|| tasks[pick(tasks.len(), 2)]);
        let container = self.containers[pick(self.containers.len(), 3)];
        match draw(seed, step, 1, 7) {
            0 => {
                let open = draw(seed, step, 4, 2) == 0;
                self.submit(IntentBody::RampCommand { open });
            }
            1 => {
                let direction = i64::try_from(draw(seed, step, 4, 2)).unwrap();
                self.submit(IntentBody::HandlingBegin {
                    container,
                    direction,
                    executor: None,
                });
            }
            2 => {
                if let Some(task) = task {
                    // Slots are numbered from 1; the draw also reaches the invalid 0.
                    let bound = u64::try_from(self.slots).unwrap() + 1;
                    let slot = i64::try_from(draw(seed, step, 4, bound)).unwrap();
                    self.submit(IntentBody::HandlingPlace { task, slot });
                }
            }
            3 => {
                if let Some(task) = task {
                    self.submit(IntentBody::HandlingComplete { task });
                }
            }
            4 => {
                if let Some(task) = task {
                    self.submit(IntentBody::HandlingCancel { task });
                }
            }
            5 => {
                self.submit(IntentBody::ContainerUnlock { container });
            }
            _ => self.advance(1 + draw(seed, step, 4, 5)),
        }
    }

    /// The quantity of the traded good held in the containers plus the quantity destroyed.
    fn balance(&self) -> i64 {
        let held: i64 = self
            .containers
            .iter()
            .filter_map(|id| self.kernel.cargo_container(*id))
            .flat_map(|c| c.lines.iter())
            .filter(|line| line.good == GOOD)
            .map(|line| line.quantity)
            .sum();
        held + self.kernel.destroyed_quantity(GOOD)
    }

    /// The handling state compared between two kernels.
    fn handling_state(&self) -> impl PartialEq + std::fmt::Debug {
        let containers: Vec<_> = self
            .containers
            .iter()
            .map(|id| {
                (
                    self.kernel.cargo_container(*id).cloned(),
                    self.kernel.container_slot(*id),
                    self.kernel.container_locked(*id),
                )
            })
            .collect();
        (
            self.kernel.ramp_state(self.vessel),
            self.kernel.handling_tasks(),
            containers,
        )
    }

    /// HM-I1 and HM-I2 on the current state.
    fn check_places(&self, seed: u64, step: u64) {
        let mut slots = Vec::new();
        for id in &self.containers {
            let container = self
                .kernel
                .cargo_container(*id)
                .unwrap_or_else(|| panic!("seed {seed} step {step}: container {id:?} lost"));
            let slot = self.kernel.container_slot(*id);
            match container.place {
                ContainerPlace::Hold(_) => {
                    let slot = slot.unwrap_or_else(|| {
                        panic!("seed {seed} step {step}: {id:?} aboard without a slot")
                    });
                    assert!(
                        !slots.contains(&slot),
                        "seed {seed} step {step}: slot {slot} held twice"
                    );
                    slots.push(slot);
                }
                _ => assert_eq!(slot, None, "seed {seed} step {step}: {id:?} has a slot"),
            }
        }
        // HM-I1 holds for the tasks that run: an actor's queued tasks keep his equipment.
        let all = self.kernel.handling_tasks();
        let tasks: Vec<_> = all
            .iter()
            .filter(|(id, task)| {
                !all.iter()
                    .any(|(other, queued)| queued.actor == task.actor && other < id)
            })
            .collect();
        for (i, (_, a)) in tasks.iter().enumerate() {
            for (_, b) in &tasks[i + 1..] {
                assert_ne!(a.equipment, b.equipment, "seed {seed} step {step}");
                assert_ne!(a.container, b.container, "seed {seed} step {step}");
                assert!(
                    a.vessel != b.vessel || a.slot != b.slot,
                    "seed {seed} step {step}"
                );
            }
        }
    }
}

/// HM-T09: random sequences of orders and cancellations; a balance of zero and one place per
/// container after every order.
#[test]
fn hm_t09_random_orders_keep_one_place_per_container_and_the_balance() {
    for seed in 0..4 {
        let mut run = Run::new();
        let before = run.balance();
        assert!(before > 0);
        for step in 0..80 {
            run.step(seed, step);
            run.check_places(seed, step);
            assert_eq!(run.balance(), before, "seed {seed} step {step}");
        }
        assert_eq!(run.kernel.check_live_state(), Ok(()), "seed {seed}");
    }
}

/// HM-T10: a restart from a snapshot replays the orders after it and gives the same handling
/// state, the same next fact and the same state hash as the live kernel.
#[test]
fn hm_t10_replay_from_a_snapshot_gives_the_same_handling_state() {
    for seed in 0..3 {
        let mut run = Run::new();
        for step in 0..40 {
            run.step(seed, step);
        }
        let snapshot = run.kernel.snapshot(run.tick).expect("taken");
        for step in 40..80 {
            run.step(seed, step);
        }
        let log = run.kernel.fact_log().clone();
        let head = log.head();
        let mut restored = Run {
            kernel: Kernel::restore(&snapshot, log, head).expect("restored"),
            tick: run.tick,
            counter: run.counter,
            vessel: run.vessel,
            containers: run.containers.clone(),
            slots: run.slots,
        };
        assert_eq!(restored.kernel.check_live_state(), Ok(()), "seed {seed}");
        assert_eq!(
            restored.handling_state(),
            run.handling_state(),
            "seed {seed}"
        );
        let [first, second] = [&mut run, &mut restored].map(|r| {
            r.step(seed, 80);
            r.advance(1);
            r.kernel.fact_log().iter().next_back().cloned()
        });
        assert_eq!(first, second, "seed {seed}");
        let tick = run.tick;
        let [a, b] =
            [run, restored].map(|mut r| r.kernel.snapshot(tick).expect("taken").state_hash());
        assert_eq!(a, b, "seed {seed}");
    }
}
