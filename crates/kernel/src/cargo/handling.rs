//! Handling of containers aboard a vessel: ramp, tasks, hold slots, locks and the goods lost
//! by an unsecured departure (specs/noyau/manutention-et-chargement.md).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;
use serde::Serialize;

use super::{Cargo, CargoError, ContainerLine, ContainerPlace, PartKind, VERSION, entity, field};
use crate::fact::EntityId;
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
}

impl Handling {
    pub(crate) fn ramp(&self, vessel: EntityId) -> (i64, u64) {
        self.ramps.get(&vessel).copied().unwrap_or((CLOSED, 0))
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

    pub(crate) fn occupant(&self, vessel: EntityId, slot: i64) -> Option<EntityId> {
        self.slots.get(&(vessel, slot)).copied()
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
        if self.ramp_state(vessel) != OPEN {
            return Err(CargoError::HandlingRampClosed);
        }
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
        if self.ramp_state(value.vessel) != OPEN {
            return Err(CargoError::HandlingRampClosed);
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
}
