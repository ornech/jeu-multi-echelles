//! Persistent door faults and the local maintenance worker assigned to each incident.
use crate::fact::{EntityId, Fact, FactPayload};
use alloc::collections::BTreeMap;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DoorAction {
    Hit,
    Repair,
    Cancel,
    WorkerArrived,
    WorkerFlee,
    WorkerHit,
    WorkerHome,
}
impl DoorAction {
    pub fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "hit" => Self::Hit,
            "repair" => Self::Repair,
            "cancel" => Self::Cancel,
            "worker-arrived" => Self::WorkerArrived,
            "worker-flee" => Self::WorkerFlee,
            "worker-hit" => Self::WorkerHit,
            "worker-home" => Self::WorkerHome,
            _ => return None,
        })
    }
    pub fn code(self) -> i64 {
        match self {
            Self::Hit => 0,
            Self::Repair => 1,
            Self::Cancel => 2,
            Self::WorkerArrived => 3,
            Self::WorkerFlee => 4,
            Self::WorkerHit => 5,
            Self::WorkerHome => 6,
        }
    }
    pub fn event(self) -> &'static str {
        match self {
            Self::Hit => "door.control.destroyed",
            Self::Repair | Self::WorkerArrived => "door.repair.started",
            Self::Cancel => "door.repair.cancelled",
            Self::WorkerFlee => "door.worker.alerted",
            Self::WorkerHit => "door.worker.hit",
            Self::WorkerHome => "door.worker.returned",
        }
    }
}

/// Field of the door maintenance facts, as declared in their schemas.
pub(crate) const DOOR_FIELD: &str = "door";

/// Stable room-pair key, without exposing world entity identifiers to the client. It is
/// limited to 52 bits: clients read JSON numbers as doubles, which keep 53 bits of integer.
pub(crate) fn door_key(first: &str, second: &str) -> u64 {
    let (a, b) = if first <= second {
        (first, second)
    } else {
        (second, first)
    };
    a.bytes()
        .chain(core::iter::once(0))
        .chain(b.bytes())
        .fold(14695981039346656037_u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(1099511628211)
        })
        & 0xf_ffff_ffff_ffff
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DoorCondition {
    pub door: u64,
    pub broken: u8,
    pub generation: u32,
    pub worker_hp: u32,
    pub worker_active: bool,
    pub repairing: bool,
    pub repair_by_me: bool,
    pub repair_worker: bool,
    pub repair_due: u64,
    pub resume_due: u64,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub(crate) struct Policy {
    pub min_ms: u64,
    pub max_ms: u64,
    pub resume_ms: u64,
    pub hp: u32,
}
#[derive(Clone, Copy, Debug, Serialize)]
pub(crate) struct Fault {
    pub place: EntityId,
    pub key: u64,
    pub station: bool,
    pub first: u32,
    pub second: u32,
    pub broken: u8,
    pub generation: u32,
    pub hp: u32,
    pub home: Option<u32>,
    pub worker_active: bool,
    pub repair_actor: u64,
    pub repair_worker: bool,
    pub repair_due: u64,
    pub resume_due: u64,
}
#[derive(Clone, Debug, Default, Serialize)]
pub(crate) struct Doors {
    pub policy: Option<Policy>,
    #[serde(serialize_with = "crate::market::as_pairs")]
    pub faults: BTreeMap<(EntityId, bool, u64), Fault>,
}
impl Doors {
    pub(crate) fn is_unused(&self) -> bool {
        self.policy.is_none() && self.faults.is_empty()
    }
    pub(crate) fn load_policy<'a>(&mut self, layouts: impl Iterator<Item = &'a str>) {
        for text in layouts {
            let Ok(layout) = serde_json::from_str::<serde_json::Value>(text) else {
                continue;
            };
            if let (Some(min_ms), Some(max_ms), Some(resume_ms), Some(hp)) = (
                layout["repair_min_real_ms"].as_u64(),
                layout["repair_max_real_ms"].as_u64(),
                layout["maintenance_resume_real_ms"].as_u64(),
                layout["maintenance_hp"].as_u64(),
            ) && min_ms > 0
                && max_ms >= min_ms
                && resume_ms > 0
                && let Ok(hp) = u32::try_from(hp)
                && hp > 0
            {
                self.policy = Some(Policy {
                    min_ms,
                    max_ms,
                    resume_ms,
                    hp,
                });
                return;
            }
        }
    }
    pub(crate) fn follow(&mut self, fact: &Fact) {
        let FactPayload::Declared(d) = fact.payload() else {
            return;
        };
        if !matches!(
            d.fact.name.as_str(),
            "door.control.destroyed"
                | "door.repair.started"
                | "door.repair.cancelled"
                | "door.worker.alerted"
                | "door.worker.hit"
                | "door.repair.completed"
                | "door.worker.returned"
        ) {
            return;
        }
        let v = |name| d.fields.get(name).copied().unwrap_or(0);
        let fault = Fault {
            place: EntityId(v("place") as u64),
            key: v(DOOR_FIELD) as u64,
            station: v("station") != 0,
            first: v("first") as u32,
            second: v("second") as u32,
            broken: v("broken") as u8,
            generation: v("generation") as u32,
            hp: v("hp") as u32,
            home: u32::try_from(v("home")).ok(),
            worker_active: v("worker_active") != 0,
            repair_actor: v("repair_actor") as u64,
            repair_worker: v("repair_worker") != 0,
            repair_due: v("repair_due") as u64,
            resume_due: v("resume_due") as u64,
        };
        self.faults
            .insert((fault.place, fault.station, fault.key), fault);
    }
}

#[cfg(test)]
mod key_tests {
    use super::door_key;

    #[test]
    fn door_key_survives_a_json_double_and_ignores_the_order() {
        let key = door_key("port_hall", "port_dock_1");
        assert_eq!(key, door_key("port_dock_1", "port_hall"));
        assert_eq!(key, 4_322_143_714_390_911);
        assert_eq!(door_key("bridge", "corridor"), 1_231_684_100_535_962);
        assert_eq!(key as f64 as u64, key);
    }
}
