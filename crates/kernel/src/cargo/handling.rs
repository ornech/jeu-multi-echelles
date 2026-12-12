//! Handling of containers aboard a vessel: ramp, tasks, hold slots, locks and the goods lost
//! by an unsecured departure (specs/noyau/manutention-et-chargement.md).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use serde::Serialize;

use super::{Cargo, CargoError, ContainerLine, ContainerPlace, PartKind, VERSION, entity, field};
use crate::fact::{CrewOrderEnd, EntityId};
use crate::market::{ComponentFact, as_pairs};
use crate::rule::{DeclaredFact, TypeRef};

pub(crate) const RAMP_MOVED: &str = "vessel.ramp.moved";
pub(crate) const TASK_STARTED: &str = "handling.task.started";
pub(crate) const TASK_COMPLETED: &str = "handling.task.completed";
pub(crate) const TASK_CANCELLED: &str = "handling.task.cancelled";
pub(crate) const CONTAINER_PLACED: &str = "cargo.container.placed";
pub(crate) const CONTAINER_REMOVED: &str = "cargo.container.removed";
pub(crate) const CONTAINER_LOCKED: &str = "cargo.container.locked";
pub(crate) const CONTAINER_UNLOCKED: &str = "cargo.container.unlocked";
pub(crate) const CONTAINER_DAMAGED: &str = "cargo.container.damaged";
pub(crate) const DEPARTURE_REQUESTED: &str = "cargo.departure.requested";
/// Field naming the vessel in the handling facts the kernel builds or reads.
pub(crate) const VESSEL_FIELD: &str = "vessel";

pub(crate) const CLOSED: i64 = 0;
pub(crate) const OPENING: i64 = 1;
pub(crate) const OPEN: i64 = 2;
pub(crate) const CLOSING: i64 = 3;

/// A handling task: one actor, one exoskeleton, one container, one slot reserved.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Task {
    pub actor: EntityId,
    pub vessel: EntityId,
    pub equipment: EntityId,
    pub container: EntityId,
    /// 0: loading, 1: unloading.
    pub direction: i64,
    pub slot: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Handling {
    /// State of the ramp and tick of its last change; a vessel absent has a closed ramp.
    #[serde(serialize_with = "as_pairs")]
    ramps: BTreeMap<EntityId, (i64, u64)>,
    #[serde(serialize_with = "as_pairs")]
    tasks: BTreeMap<i64, Task>,
    next_task: i64,
    /// The container in each slot of a vessel's holds.
    #[serde(serialize_with = "as_pairs")]
    slots: BTreeMap<(EntityId, i64), EntityId>,
    /// Containers placed and locked.
    locked: BTreeSet<EntityId>,
    /// Tick at which a placed container locks itself, unless unlocked by hand first.
    #[serde(serialize_with = "as_pairs")]
    lock_due: BTreeMap<EntityId, u64>,
    /// Departures waiting for the ramp to close: destination and acceleration by vessel.
    #[serde(serialize_with = "as_pairs")]
    pending: BTreeMap<EntityId, (i64, i64)>,
    /// Goods inscribed as destroyed, by good.
    #[serde(serialize_with = "as_pairs")]
    destroyed: BTreeMap<i64, i64>,
    /// The handling orders being carried out, by crew member.
    #[serde(serialize_with = "as_pairs")]
    jobs: BTreeMap<EntityId, Job>,
}

/// A handling order of the commander to a crew member (specs/noyau/mfd-cargo.md, R6 to R10),
/// followed from the facts of the order and of its tasks alone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Job {
    pub vessel: EntityId,
    /// 0 for a loading, 1 for an unloading.
    pub direction: i64,
    /// The container named by the order; none for "all".
    pub container: Option<EntityId>,
    /// Tick of the next step: the attempt, or the end of the running task.
    pub next: u64,
    pub task: Option<i64>,
    /// A task of the job has been completed.
    pub done: bool,
    /// The order has ended: the running task is cancelled.
    pub cancel: bool,
}

impl Handling {
    pub(crate) fn open_job(&mut self, member: EntityId, job: Job) {
        self.jobs.insert(member, job);
    }

    /// Takes into account the end of the order of `member`.
    pub(crate) fn close_job(&mut self, member: EntityId, tick: u64) {
        let Some(job) = self.jobs.get_mut(&member) else {
            return;
        };
        if job.task.is_some() {
            job.cancel = true;
            job.next = tick;
        } else {
            self.jobs.remove(&member);
        }
    }

    /// The job whose step falls due at `tick` or before: the earliest, then the lowest member.
    pub(crate) fn job_due(&self, tick: u64) -> Option<(EntityId, &Job)> {
        self.jobs
            .iter()
            .filter(|(_, job)| job.next <= tick)
            .min_by_key(|(member, job)| (job.next, member.0))
            .map(|(member, job)| (*member, job))
    }

    /// The tick of the next step of a handling order due at `tick`.
    pub(crate) fn next_job_tick(&self, tick: u64) -> Option<u64> {
        self.job_due(tick).map(|(_, job)| job.next)
    }

    fn job_of_task(&self, task: i64) -> Option<EntityId> {
        self.jobs
            .iter()
            .find(|(_, job)| job.task == Some(task))
            .map(|(member, _)| *member)
    }

    /// A task of `actor` has started at `tick`: it ends `duration` ticks later.
    pub(crate) fn job_started(&mut self, actor: EntityId, task: i64, tick: u64, duration: i64) {
        if let Some(job) = self.jobs.get_mut(&actor) {
            job.task = Some(task);
            job.next = tick + u64::try_from(duration).unwrap_or(0);
        }
    }

    /// A task ended at `tick`: the job goes on with its next container, or is over.
    pub(crate) fn job_task_ended(&mut self, task: i64, tick: u64, completed: bool) {
        let Some(member) = self.job_of_task(task) else {
            return;
        };
        let Some(job) = self.jobs.get_mut(&member) else {
            return;
        };
        job.task = None;
        job.next = tick;
        job.done |= completed;
        if job.cancel {
            self.jobs.remove(&member);
        }
    }
}

impl Handling {
    pub(crate) fn ramp(&self, vessel: EntityId) -> (i64, u64) {
        self.ramps.get(&vessel).copied().unwrap_or((CLOSED, 0))
    }

    /// The containers in the slots of a vessel, by slot.
    pub(crate) fn slots_of(&self, vessel: EntityId) -> impl Iterator<Item = EntityId> + '_ {
        self.slots
            .iter()
            .filter(move |((v, _), _)| *v == vessel)
            .map(|(_, container)| *container)
    }

    pub(crate) fn tasks(&self) -> &BTreeMap<i64, Task> {
        &self.tasks
    }

    pub(crate) fn next_task(&self) -> i64 {
        self.next_task.max(1)
    }

    pub(crate) fn is_locked(&self, container: EntityId) -> bool {
        self.locked.contains(&container)
    }

    /// The slot a container occupies aboard, with its vessel.
    pub(crate) fn slot_of(&self, container: EntityId) -> Option<(EntityId, i64)> {
        self.slots
            .iter()
            .find(|(_, occupant)| **occupant == container)
            .map(|(key, _)| *key)
    }

    pub(crate) fn destroyed(&self, good: i64) -> i64 {
        self.destroyed.get(&good).copied().unwrap_or(0)
    }

    pub(crate) fn pending(&self, vessel: EntityId) -> Option<(i64, i64)> {
        self.pending.get(&vessel).copied()
    }

    /// Containers placed in a slot and not locked.
    pub(crate) fn unsecured(&self, vessel: EntityId) -> impl Iterator<Item = EntityId> + '_ {
        self.slots
            .iter()
            .filter(move |((v, _), _)| *v == vessel)
            .map(|(_, container)| *container)
            .filter(|container| !self.locked.contains(container))
    }

    /// The task of an actor that runs: the lowest identifier.
    pub(crate) fn active_task_of(&self, actor: EntityId) -> Option<i64> {
        self.tasks
            .iter()
            .find(|(_, task)| task.actor == actor)
            .map(|(id, _)| *id)
    }

    /// The equipment an actor already uses, else a free one among `candidates`.
    pub(crate) fn equipment_for(
        &self,
        actor: EntityId,
        candidates: &[EntityId],
    ) -> Result<EntityId, CargoError> {
        if let Some(task) = self.tasks.values().find(|task| task.actor == actor) {
            return Ok(task.equipment);
        }
        if candidates.is_empty() {
            return Err(CargoError::HandlingNoExoskeleton);
        }
        candidates
            .iter()
            .find(|e| !self.tasks.values().any(|task| task.equipment == **e))
            .copied()
            .ok_or(CargoError::HandlingEquipmentBusy)
    }

    pub(crate) fn container_busy(&self, container: EntityId) -> bool {
        self.tasks.values().any(|task| task.container == container)
    }

    /// The lowest slot of 1..=count neither occupied nor reserved.
    pub(crate) fn free_slot(&self, vessel: EntityId, count: i64) -> Option<i64> {
        (1..=count).find(|slot| self.slot_available(vessel, *slot, None))
    }

    /// Whether a slot is neither occupied nor reserved by a task other than `except`.
    pub(crate) fn slot_available(&self, vessel: EntityId, slot: i64, except: Option<i64>) -> bool {
        !self.slots.contains_key(&(vessel, slot))
            && !self.tasks.iter().any(|(id, task)| {
                Some(*id) != except
                    && task.vessel == vessel
                    && task.direction == 0
                    && task.slot == slot
            })
    }

    /// Next tick at which a ramp ends its movement or a placed container locks itself.
    pub(crate) fn next_due(&self, tick: u64, travel: i64) -> Option<Due> {
        let travel = u64::try_from(travel).ok()?;
        let ramp = self
            .ramps
            .iter()
            .filter(|(_, (state, _))| matches!(*state, OPENING | CLOSING))
            .map(|(vessel, (state, since))| (since + travel, 0u8, vessel.0, *state))
            .filter(|(at, ..)| *at <= tick);
        let lock = self
            .lock_due
            .iter()
            .filter(|(_, at)| **at <= tick)
            .map(|(container, at)| (*at, 1u8, container.0, 0));
        let (at, kind, id, state) = ramp.chain(lock).min()?;
        Some(if kind == 0 {
            Due::Ramp {
                at,
                vessel: EntityId(id),
                from: state,
            }
        } else {
            Due::Lock {
                at,
                container: EntityId(id),
            }
        })
    }

    pub(crate) fn set_ramp(&mut self, vessel: EntityId, to: i64, tick: u64) {
        self.ramps.insert(vessel, (to, tick));
    }

    pub(crate) fn start(&mut self, task: i64, value: Task) {
        self.next_task = self.next_task.max(task + 1);
        self.tasks.insert(task, value);
    }

    pub(crate) fn end(&mut self, task: i64) {
        self.tasks.remove(&task);
    }

    pub(crate) fn place(&mut self, container: EntityId, vessel: EntityId, slot: i64, tick: u64) {
        for task in self.tasks.values_mut().filter(|t| t.container == container) {
            task.slot = slot;
        }
        self.slots.insert((vessel, slot), container);
        self.locked.remove(&container);
        self.lock_due.insert(container, tick + 1);
    }

    pub(crate) fn remove(&mut self, container: EntityId) {
        self.slots.retain(|_, occupant| *occupant != container);
        self.locked.remove(&container);
        self.lock_due.remove(&container);
    }

    pub(crate) fn lock(&mut self, container: EntityId) {
        self.locked.insert(container);
        self.lock_due.remove(&container);
    }

    pub(crate) fn unlock(&mut self, container: EntityId) {
        self.locked.remove(&container);
        self.lock_due.remove(&container);
    }

    pub(crate) fn destroy(&mut self, good: i64, quantity: i64) {
        *self.destroyed.entry(good).or_insert(0) += quantity;
    }
}

/// What falls due in the handling component.
pub(crate) enum Due {
    Ramp {
        at: u64,
        vessel: EntityId,
        from: i64,
    },
    Lock {
        at: u64,
        container: EntityId,
    },
}

fn declared(name: &str, fields: &[(&str, i64)]) -> DeclaredFact {
    DeclaredFact {
        fact: TypeRef {
            name: name.into(),
            version: VERSION,
        },
        fields: fields.iter().map(|(k, v)| ((*k).into(), *v)).collect(),
    }
}

impl Cargo {
    /// Takes into account a handling fact recorded at `tick`; the other facts are ignored.
    pub(crate) fn follow_handling(&mut self, tick: u64, fact: &DeclaredFact) {
        let name = fact.fact.name.as_str();
        let get = |n: &str| field(fact, n).ok();
        let id = |n: &str| get(n).and_then(entity);
        match name {
            RAMP_MOVED => {
                if let (Some(vessel), Some(to)) = (id("vessel"), get("to")) {
                    self.stowage.set_ramp(vessel, to, tick);
                }
            }
            TASK_STARTED => {
                let (Some(task), Some(actor), Some(vessel), Some(equipment), Some(container)) = (
                    get("task"),
                    id("actor"),
                    id("vessel"),
                    id("equipment"),
                    id("container"),
                ) else {
                    return;
                };
                let (Some(direction), Some(slot)) = (get("direction"), get("slot")) else {
                    return;
                };
                let duration = self.handling.as_ref().map_or(0, |h| h.task_duration);
                self.stowage.job_started(actor, task, tick, duration);
                self.stowage.start(
                    task,
                    Task {
                        actor,
                        vessel,
                        equipment,
                        container,
                        direction,
                        slot,
                    },
                );
            }
            TASK_COMPLETED | TASK_CANCELLED => {
                if let Some(task) = get("task") {
                    self.stowage
                        .job_task_ended(task, tick, name == TASK_COMPLETED);
                    self.stowage.end(task);
                }
            }
            CONTAINER_PLACED => {
                let (Some(container), Some(vessel), Some(hold), Some(slot)) =
                    (id("container"), id("vessel"), id("hold"), get("slot"))
                else {
                    return;
                };
                self.detach(container);
                if let Some(part) = self.parts.get_mut(&hold) {
                    part.containers.insert(container);
                }
                if let Some(c) = self.containers.get_mut(&container) {
                    c.place = ContainerPlace::Hold(hold);
                }
                self.stowage.place(container, vessel, slot, tick);
            }
            CONTAINER_REMOVED => {
                let (Some(container), Some(station)) = (id("container"), id("station")) else {
                    return;
                };
                self.detach(container);
                if let Some(c) = self.containers.get_mut(&container) {
                    c.place = ContainerPlace::DropZone(station);
                }
                self.stowage.remove(container);
            }
            CONTAINER_LOCKED => {
                if let Some(container) = id("container") {
                    self.stowage.lock(container);
                }
            }
            CONTAINER_UNLOCKED => {
                if let Some(container) = id("container") {
                    self.stowage.unlock(container);
                }
            }
            DEPARTURE_REQUESTED => {
                if let (Some(vessel), Some(destination), Some(acceleration)) =
                    (id("vessel"), get("destination"), get("acceleration"))
                {
                    self.stowage
                        .pending
                        .insert(vessel, (destination, acceleration));
                }
            }
            crate::flight::DESTINATION_PROGRAMMED => {
                if let Some(vessel) = id("vessel_id") {
                    self.stowage.pending.remove(&vessel);
                }
            }
            CONTAINER_DAMAGED => {
                let (Some(container), Some(good), Some(lost)) =
                    (id("container"), get("good"), get("quantity"))
                else {
                    return;
                };
                if let Some(c) = self.containers.get_mut(&container) {
                    let mut left = lost;
                    for line in c.lines.iter_mut().filter(|l| l.good == good) {
                        let taken = left.min(line.quantity);
                        line.quantity -= taken;
                        left -= taken;
                    }
                    c.lines.retain(|l: &ContainerLine| l.quantity > 0);
                    if c.lines.is_empty() {
                        c.owner = None;
                    }
                    self.stowage.destroy(good, lost - left);
                }
            }
            _ => {}
        }
    }

    /// Takes a container out of the hold module that carries it.
    fn detach(&mut self, container: EntityId) {
        if let Some(hold) = self.containers.get(&container).and_then(|c| c.hold())
            && let Some(part) = self.parts.get_mut(&hold)
        {
            part.containers.remove(&container);
        }
    }

    pub(crate) fn ramp_state(&self, vessel: EntityId) -> i64 {
        self.stowage.ramp(vessel).0
    }

    pub(crate) fn is_locked(&self, container: EntityId) -> bool {
        self.stowage.is_locked(container)
    }

    pub(crate) fn destroyed(&self, good: i64) -> i64 {
        self.stowage.destroyed(good)
    }

    /// The departure of `vessel` waiting for its ramp to close.
    pub(crate) fn pending_departure(&self, vessel: EntityId) -> Option<(i64, i64)> {
        self.stowage.pending(vessel)
    }

    pub(crate) fn handling_tasks(&self) -> &BTreeMap<i64, Task> {
        self.stowage.tasks()
    }

    /// The containers of `vessel` placed in a slot and not locked.
    pub(crate) fn unsecured(&self, vessel: EntityId) -> Vec<EntityId> {
        self.stowage.unsecured(vessel).collect()
    }

    /// The slot of a container aboard.
    pub(crate) fn slot_of(&self, container: EntityId) -> Option<i64> {
        self.stowage.slot_of(container).map(|(_, slot)| slot)
    }

    pub(crate) fn exoskeletons(&self, vessel: EntityId) -> Vec<EntityId> {
        let Some(model) = self.handling.as_ref().map(|h| &h.exoskeleton) else {
            return Vec::new();
        };
        self.vessels
            .get(&vessel)
            .into_iter()
            .flatten()
            .filter(|id| self.parts.get(id).is_some_and(|p| &p.model == model))
            .copied()
            .collect()
    }

    fn slot_count(&self, vessel: EntityId) -> i64 {
        self.vessel_classes
            .get(&vessel)
            .zip(self.container_slots_property())
            .and_then(|(class, slots)| self.class_value(class, slots))
            .unwrap_or(0)
    }

    /// The first hold module of a vessel.
    fn first_hold(&self, vessel: EntityId) -> Option<EntityId> {
        self.vessels
            .get(&vessel)?
            .iter()
            .find(|id| {
                self.parts.get(id).is_some_and(|p| {
                    p.kind == PartKind::Module && self.capacity(&p.model).is_some()
                })
            })
            .copied()
    }

    /// The ramp movement a command asks for: `None` when the ramp is already there.
    pub(crate) fn plan_ramp(
        &self,
        vessel: EntityId,
        open: bool,
    ) -> Result<Option<DeclaredFact>, CargoError> {
        let state = self.ramp_state(vessel);
        let (from, to) = match (state, open) {
            (OPENING | CLOSING, _) => return Err(CargoError::RampMoving),
            (CLOSED, true) => (CLOSED, OPENING),
            (OPEN, false) => (OPEN, CLOSING),
            _ => return Ok(None),
        };
        Ok(Some(declared(
            RAMP_MOVED,
            &[("vessel", vessel.0 as i64), ("from", from), ("to", to)],
        )))
    }

    /// The start of a loading (`direction` 0) or an unloading (1) of `container` by `actor`.
    pub(crate) fn plan_begin(
        &self,
        vessel: EntityId,
        actor: EntityId,
        container: EntityId,
        direction: i64,
    ) -> Result<DeclaredFact, CargoError> {
        let place = self
            .containers
            .get(&container)
            .ok_or(CargoError::UnknownContainer)?
            .place;
        if self.stowage.container_busy(container) {
            return Err(CargoError::HandlingContainerBusy);
        }
        let equipment = self
            .stowage
            .equipment_for(actor, &self.exoskeletons(vessel))?;
        let slot = if direction == 0 {
            if !matches!(place, ContainerPlace::DropZone(_)) {
                return Err(CargoError::NotOnDropZone);
            }
            // A task queued behind another of the same actor reserves nothing (slot 0): the
            // slot is chosen when it places its container.
            if self.stowage.active_task_of(actor).is_some() {
                0
            } else {
                self.stowage
                    .free_slot(vessel, self.slot_count(vessel))
                    .ok_or(CargoError::HandlingSlotBusy)?
            }
        } else {
            match self.stowage.slot_of(container) {
                Some((v, slot)) if v == vessel => slot,
                _ => return Err(CargoError::UnknownContainer),
            }
        };
        Ok(declared(
            TASK_STARTED,
            &[
                ("task", self.stowage.next_task()),
                ("actor", actor.0 as i64),
                ("vessel", vessel.0 as i64),
                ("equipment", equipment.0 as i64),
                ("container", container.0 as i64),
                ("direction", direction),
                ("slot", slot),
            ],
        ))
    }

    /// The task that runs for `task`'s actor must be `task` itself (queue in identifier order).
    fn runs(&self, task: i64) -> Result<Task, CargoError> {
        let value = *self
            .stowage
            .tasks()
            .get(&task)
            .ok_or(CargoError::HandlingTaskUnknown)?;
        if self.stowage.active_task_of(value.actor) != Some(task) {
            return Err(CargoError::HandlingEquipmentBusy);
        }
        Ok(value)
    }

    /// The task of a handling fact, if it exists.
    pub(crate) fn task(&self, task: i64) -> Result<Task, CargoError> {
        self.stowage
            .tasks()
            .get(&task)
            .copied()
            .ok_or(CargoError::HandlingTaskUnknown)
    }

    /// The pose of the container of a loading task on `slot`.
    pub(crate) fn plan_place(&self, task: i64, slot: i64) -> Result<DeclaredFact, CargoError> {
        let value = self.runs(task)?;
        if value.direction != 0 {
            return Err(CargoError::HandlingTaskUnknown);
        }
        if slot < 1 || slot > self.slot_count(value.vessel) {
            return Err(CargoError::HandlingSlotInvalid);
        }
        if !self.stowage.slot_available(value.vessel, slot, Some(task)) {
            return Err(CargoError::HandlingSlotBusy);
        }
        let hold = self.first_hold(value.vessel).ok_or(CargoError::NotAHold)?;
        Ok(declared(
            CONTAINER_PLACED,
            &[
                ("container", value.container.0 as i64),
                ("vessel", value.vessel.0 as i64),
                ("hold", hold.0 as i64),
                ("slot", slot),
            ],
        ))
    }

    /// One transfer by the player's own gesture: a loading (`direction` 0) places a container of
    /// the drop zone on `slot`, an unloading (1) removes it from its slot onto the drop zone.
    /// A single fact, no task and no ramp (the ramp belongs to the client).
    pub(crate) fn plan_transfer(
        &self,
        vessel: EntityId,
        container: EntityId,
        direction: i64,
        slot: i64,
        station: Option<EntityId>,
    ) -> Result<DeclaredFact, CargoError> {
        let place = self
            .containers
            .get(&container)
            .ok_or(CargoError::UnknownContainer)?
            .place;
        if self.stowage.container_busy(container) {
            return Err(CargoError::HandlingContainerBusy);
        }
        if direction == 0 {
            if !matches!(place, ContainerPlace::DropZone(_)) {
                return Err(CargoError::NotOnDropZone);
            }
            if slot < 1 || slot > self.slot_count(vessel) {
                return Err(CargoError::HandlingSlotInvalid);
            }
            if !self.stowage.slot_available(vessel, slot, None) {
                return Err(CargoError::HandlingSlotBusy);
            }
            let hold = self.first_hold(vessel).ok_or(CargoError::NotAHold)?;
            Ok(declared(
                CONTAINER_PLACED,
                &[
                    ("container", container.0 as i64),
                    ("vessel", vessel.0 as i64),
                    ("hold", hold.0 as i64),
                    ("slot", slot),
                ],
            ))
        } else {
            // A container of the starting world sits in the hold without a slot (slot 0).
            let slot = match self.stowage.slot_of(container) {
                Some((v, slot)) if v == vessel => slot,
                None if self.carrier_of(container) == Some(vessel) => 0,
                _ => return Err(CargoError::UnknownContainer),
            };
            let station = station.ok_or(CargoError::NotDocked)?;
            Ok(declared(
                CONTAINER_REMOVED,
                &[
                    ("container", container.0 as i64),
                    ("vessel", vessel.0 as i64),
                    ("station", station.0 as i64),
                    ("slot", slot),
                ],
            ))
        }
    }

    /// The facts that end a task: an unloading also removes the container from its slot.
    pub(crate) fn plan_complete(
        &self,
        task: i64,
        station: Option<EntityId>,
    ) -> Result<Vec<DeclaredFact>, CargoError> {
        let value = self.runs(task)?;
        let mut facts = Vec::new();
        if value.direction == 0 {
            if self.stowage.slot_of(value.container).is_none() {
                return Err(CargoError::HandlingSlotInvalid);
            }
        } else {
            let station = station.ok_or(CargoError::NotDocked)?;
            facts.push(declared(
                CONTAINER_REMOVED,
                &[
                    ("container", value.container.0 as i64),
                    ("vessel", value.vessel.0 as i64),
                    ("station", station.0 as i64),
                    ("slot", value.slot),
                ],
            ));
        }
        facts.push(declared(TASK_COMPLETED, &[("task", task)]));
        Ok(facts)
    }

    /// The cancellation of a task: a loading whose container was placed removes it again.
    pub(crate) fn plan_cancel(
        &self,
        task: i64,
        station: Option<EntityId>,
    ) -> Result<Vec<DeclaredFact>, CargoError> {
        let value = self.task(task)?;
        let mut facts = Vec::new();
        if value.direction == 0 && self.stowage.slot_of(value.container).is_some() {
            let station = station.ok_or(CargoError::NotDocked)?;
            facts.push(declared(
                CONTAINER_REMOVED,
                &[
                    ("container", value.container.0 as i64),
                    ("vessel", value.vessel.0 as i64),
                    ("station", station.0 as i64),
                    ("slot", value.slot),
                ],
            ));
        }
        facts.push(declared(TASK_CANCELLED, &[("task", task)]));
        Ok(facts)
    }

    /// The voluntary unlocking of a container placed and locked.
    pub(crate) fn plan_unlock(&self, container: EntityId) -> Result<DeclaredFact, CargoError> {
        if self.stowage.slot_of(container).is_none() {
            return Err(CargoError::UnknownContainer);
        }
        if !self.stowage.is_locked(container) {
            return Err(CargoError::ContainerNotLocked);
        }
        Ok(declared(
            CONTAINER_UNLOCKED,
            &[("container", container.0 as i64)],
        ))
    }

    /// The loss of an unsecured container: `fraction` thousandths of each of its lines.
    pub(crate) fn plan_damage(&self, container: EntityId, fraction: i64) -> Vec<DeclaredFact> {
        let Some(c) = self.containers.get(&container) else {
            return Vec::new();
        };
        c.lines
            .iter()
            .filter_map(|line| {
                let lost = line.quantity.checked_mul(fraction)? / 1000;
                (lost > 0).then(|| {
                    declared(
                        CONTAINER_DAMAGED,
                        &[
                            ("container", container.0 as i64),
                            ("good", line.good),
                            ("quantity", lost),
                        ],
                    )
                })
            })
            .collect()
    }

    /// The next handling fact that falls due at `tick` or before: a ramp that ends its
    /// movement, a container that locks itself.
    pub(crate) fn handling_due(&self, tick: u64) -> Option<ComponentFact> {
        let travel = self.handling.as_ref()?.ramp_travel;
        Some(match self.stowage.next_due(tick, travel)? {
            Due::Ramp { at, vessel, from } => ComponentFact {
                tick: at,
                cause: alloc::format!("vessel:{}:ramp", vessel.0),
                fact: declared(
                    RAMP_MOVED,
                    &[
                        ("vessel", vessel.0 as i64),
                        ("from", from),
                        ("to", if from == OPENING { OPEN } else { CLOSED }),
                    ],
                ),
            },
            Due::Lock { at, container } => ComponentFact {
                tick: at,
                cause: alloc::format!("container:{}:lock", container.0),
                fact: declared(CONTAINER_LOCKED, &[("container", container.0 as i64)]),
            },
        })
    }

    /// Takes into account the order of a handling given to a crew member, or its end.
    pub(crate) fn follow_job(&mut self, tick: u64, payload: &crate::fact::FactPayload) {
        use crate::fact::{CrewOrderKind, FactPayload};
        match payload {
            FactPayload::CrewOrderAccepted {
                vessel,
                member,
                kind: CrewOrderKind::Handle,
                direction: Some(direction),
                container,
                ..
            } => {
                let travel = self.handling.as_ref().map_or(0, |h| h.crew_travel);
                self.stowage.open_job(
                    *member,
                    Job {
                        vessel: *vessel,
                        direction: match direction {
                            crate::fact::HandleDirection::Load => 0,
                            crate::fact::HandleDirection::Unload => 1,
                        },
                        container: *container,
                        next: tick + u64::try_from(travel).unwrap_or(0),
                        task: None,
                        done: false,
                        cancel: false,
                    },
                );
            }
            FactPayload::CrewOrderEnded {
                member,
                kind: CrewOrderKind::Handle,
                ..
            } => self.stowage.close_job(*member, tick),
            _ => {}
        }
    }

    /// The tick of the next step of a handling order due at `tick`.
    pub(crate) fn job_due_tick(&self, tick: u64) -> Option<u64> {
        self.stowage.next_job_tick(tick)
    }

    /// The next step of a handling order: the facts it writes and, when the order ends, why.
    /// `moored_at` gives the station where a vessel is moored.
    pub(crate) fn job_step(
        &self,
        tick: u64,
        moored_at: impl Fn(EntityId) -> Option<EntityId>,
    ) -> Option<JobStep> {
        let (member, job) = self.stowage.job_due(tick)?;
        let station = moored_at(job.vessel);
        let at = job.next;
        let step = |facts, end| JobStep {
            at,
            member,
            vessel: job.vessel,
            facts,
            end,
        };
        if let Some(task) = job.task {
            if job.cancel {
                let facts = self
                    .plan_cancel(task, station)
                    .unwrap_or_else(|_| vec![declared(TASK_CANCELLED, &[("task", task)])]);
                return Some(step(facts, None));
            }
            let Ok(value) = self.task(task) else {
                return Some(step(
                    Vec::new(),
                    Some((CrewOrderEnd::Refused, "handling_task_unknown".into())),
                ));
            };
            if value.direction == 0 && self.stowage.slot_of(value.container).is_none() {
                let slot = if value.slot > 0 {
                    value.slot
                } else {
                    self.stowage
                        .free_slot(value.vessel, self.slot_count(value.vessel))
                        .unwrap_or(0)
                };
                return Some(match self.plan_place(task, slot) {
                    Ok(fact) => step(vec![fact], None),
                    Err(error) => step(
                        Vec::new(),
                        Some((CrewOrderEnd::Refused, error.code().into())),
                    ),
                });
            }
            return Some(match self.plan_complete(task, station) {
                Ok(facts) => step(facts, None),
                Err(error) => step(
                    Vec::new(),
                    Some((CrewOrderEnd::Refused, error.code().into())),
                ),
            });
        }
        // The attempt, after the travel of the member or at the end of the previous task.
        let target = match job.container {
            Some(_) if job.done => None,
            Some(container) => Some(container),
            None => self.available_for(job, station),
        };
        let Some(container) = target else {
            return Some(step(Vec::new(), Some((CrewOrderEnd::Done, String::new()))));
        };
        Some(
            match self.plan_begin(job.vessel, member, container, job.direction) {
                Ok(fact) => step(vec![fact], None),
                Err(error) => step(
                    Vec::new(),
                    Some((CrewOrderEnd::Refused, error.code().into())),
                ),
            },
        )
    }

    /// The first container an "all" order can take: on the drop zone of the station for a
    /// loading, in a slot of the vessel for an unloading.
    fn available_for(&self, job: &Job, station: Option<EntityId>) -> Option<EntityId> {
        if job.direction == 0 {
            let station = station?;
            self.containers
                .iter()
                .find(|(id, c)| {
                    c.place == ContainerPlace::DropZone(station)
                        && !self.stowage.container_busy(**id)
                })
                .map(|(id, _)| *id)
        } else {
            self.stowage
                .slots_of(job.vessel)
                .find(|id| !self.stowage.container_busy(*id))
        }
    }
}

/// What a handling order writes at its next step.
pub(crate) struct JobStep {
    pub at: u64,
    pub member: EntityId,
    pub vessel: EntityId,
    pub facts: Vec<DeclaredFact>,
    /// The order ends with this reason and, for a refusal, the code of the refusal.
    pub end: Option<(CrewOrderEnd, String)>,
}
