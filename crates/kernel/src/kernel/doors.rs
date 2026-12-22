//! Door faults and the maintenance worker: intents, deadlines and readings
//! (`specs/noyau/portes-maintenance-et-vie-du-port.md`).
use super::*;
use crate::door_maintenance::{DoorAction, DoorCondition, Fault, door_key};

impl Kernel {
    /// The place whose door the character reports: the docked station or the vessel aboard.
    fn door_place(&self, character: EntityId, station: bool) -> Option<EntityId> {
        if station {
            return self.docked_station_of(character);
        }
        match self.room_of(character) {
            RoomOf::InRoom { vessel, .. } => Some(vessel),
            RoomOf::NotAboard => None,
        }
    }

    /// Whether the door between two rooms of a vessel is out of order.
    pub(super) fn vessel_door_broken(&self, vessel: EntityId, first: &str, second: &str) -> bool {
        self.log
            .state()
            .doors
            .faults
            .get(&(vessel, false, door_key(first, second)))
            .is_some_and(|fault| fault.broken != 0)
    }

    /// The doors of the place the character is in, as seen by that character.
    pub fn door_conditions(&self, character: EntityId, station: bool) -> Vec<DoorCondition> {
        let Some(place) = self.door_place(character, station) else {
            return Vec::new();
        };
        self.log
            .state()
            .doors
            .faults
            .range((place, station, 0)..=(place, station, u64::MAX))
            .map(|(_, fault)| DoorCondition {
                door: fault.key,
                broken: fault.broken,
                generation: fault.generation,
                worker_hp: fault.hp,
                worker_active: fault.worker_active,
                repairing: fault.repair_due != 0,
                repair_by_me: fault.repair_due != 0
                    && !fault.repair_worker
                    && fault.repair_actor == character.0,
                repair_worker: fault.repair_worker,
                repair_due: fault.repair_due,
                resume_due: fault.resume_due,
            })
            .collect()
    }

    fn door_ticks(&self, real_ms: u64) -> Option<u64> {
        let (k, region_tick_ms) = self.door_clock;
        (region_tick_ms > 0).then(|| real_ms.saturating_mul(k).div_ceil(region_tick_ms).max(1))
    }

    fn door_repair_duration(
        &self,
        place: EntityId,
        key: u64,
        tick: u64,
    ) -> Result<u64, &'static str> {
        let policy = self.log.state().doors.policy.ok_or("door.no_policy")?;
        let context =
            crate::rng::Context::new(crate::rng::ContextKind::Region, key & ((1 << 56) - 1))
                .map_err(|_| "door.no_draw")?;
        let draw = crate::rng::DrawKey {
            seed: self.log.seed(),
            entity: place,
            context,
            local_tick: tick,
            draw_type: crate::rng::DrawType::DoorRepair,
        };
        let span = policy.max_ms - policy.min_ms + 1;
        let drawn = crate::rng::bounded(&draw, 0, span).map_err(|_| "door.no_draw")?;
        self.door_ticks(policy.min_ms + drawn)
            .ok_or("door.clock_unknown")
    }

    /// The worker of a place keeps its hit points over all its doors.
    fn worker_hp(&self, place: EntityId, station: bool) -> u32 {
        let doors = &self.log.state().doors;
        doors
            .faults
            .range((place, station, 0)..=(place, station, u64::MAX))
            .map(|(_, fault)| fault.hp)
            .min()
            .or(doors.policy.map(|policy| policy.hp))
            .unwrap_or(0)
    }

    fn door_fact(fault: &Fault, action: DoorAction, side: u8, actor: u64) -> FactPayload {
        let int = |value: u64| i64::try_from(value).unwrap_or(i64::MAX);
        let fields = [
            ("place", int(fault.place.0)),
            (crate::door_maintenance::DOOR_FIELD, int(fault.key)),
            ("station", i64::from(fault.station)),
            ("first", i64::from(fault.first)),
            ("second", i64::from(fault.second)),
            ("broken", i64::from(fault.broken)),
            ("generation", i64::from(fault.generation)),
            ("hp", i64::from(fault.hp)),
            ("home", fault.home.map_or(-1, i64::from)),
            ("worker_active", i64::from(fault.worker_active)),
            ("repair_actor", int(fault.repair_actor)),
            ("repair_worker", i64::from(fault.repair_worker)),
            ("repair_due", int(fault.repair_due)),
            ("resume_due", int(fault.resume_due)),
            ("operation", action.code()),
            ("side", i64::from(side)),
            ("actor", int(actor)),
        ];
        FactPayload::Declared(crate::rule::DeclaredFact {
            fact: crate::rule::TypeRef {
                name: action.event().into(),
                version: 1,
            },
            fields: fields.into_iter().map(|(k, v)| (k.into(), v)).collect(),
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn report_door_action(
        &mut self,
        tick: u64,
        intent: &Intent,
        station: bool,
        first: &str,
        second: &str,
        side: u8,
        generation: u32,
        action: DoorAction,
    ) -> Result<&Fact, IntentRejection> {
        let reject = IntentRejection::Projectile;
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let place = self
            .door_place(intent.character, station)
            .ok_or(reject("door.not_here"))?;
        let key = door_key(first, second);
        if side > 1 || first == second {
            return Err(reject("door.unknown"));
        }
        let policy = self.log.state().doors.policy;
        let known = self
            .log
            .state()
            .doors
            .faults
            .get(&(place, station, key))
            .copied();
        if known.map_or(0, |fault| fault.generation) != generation {
            return Err(reject("door.stale"));
        }
        let mut fault = known.unwrap_or(Fault {
            place,
            key,
            station,
            first: 0,
            second: 0,
            broken: 0,
            generation: 0,
            hp: self.worker_hp(place, station),
            home: None,
            worker_active: false,
            repair_actor: 0,
            repair_worker: false,
            repair_due: 0,
            resume_due: 0,
        });
        let resume = |this: &Self| {
            policy
                .and_then(|policy| this.door_ticks(policy.resume_ms))
                .map_or(0, |ticks| tick + ticks)
        };
        let repairing = fault.repair_due != 0;
        match action {
            DoorAction::Hit => {
                if fault.broken & (1 << side) != 0 {
                    return Err(reject("door.already_broken"));
                }
                if fault.broken == 0 {
                    fault.generation += 1;
                    fault.worker_active = station && fault.hp > 0 && policy.is_some();
                }
                fault.broken |= 1 << side;
                fault.repair_due = 0;
                fault.repair_actor = 0;
                fault.repair_worker = false;
            }
            DoorAction::Repair => {
                if fault.broken == 0 {
                    return Err(reject("door.not_broken"));
                }
                if repairing {
                    return Err(reject("door.repair_in_progress"));
                }
                if !self.personal_items().can_repair(intent.character) {
                    return Err(reject("door.repair_needs_tool"));
                }
                let due = tick
                    + self
                        .door_repair_duration(place, key, tick)
                        .map_err(reject)?;
                fault.repair_due = due;
                fault.repair_actor = intent.character.0;
                fault.repair_worker = false;
            }
            DoorAction::Cancel => {
                if !repairing || fault.repair_worker || fault.repair_actor != intent.character.0 {
                    return Err(reject("door.not_repairing"));
                }
                fault.repair_due = 0;
                fault.repair_actor = 0;
            }
            DoorAction::WorkerArrived => {
                if !fault.worker_active || fault.hp == 0 || fault.broken == 0 || repairing {
                    return Err(reject("door.no_worker"));
                }
                if tick < fault.resume_due {
                    return Err(reject("door.worker_waiting"));
                }
                let due = tick
                    + self
                        .door_repair_duration(place, key, tick)
                        .map_err(reject)?;
                fault.repair_due = due;
                fault.repair_actor = 0;
                fault.repair_worker = true;
            }
            DoorAction::WorkerFlee => {
                if !fault.worker_active {
                    return Err(reject("door.no_worker"));
                }
                fault.repair_due = 0;
                fault.repair_worker = false;
                fault.resume_due = resume(self);
            }
            DoorAction::WorkerHit => {
                if !fault.worker_active || fault.hp == 0 {
                    return Err(reject("door.no_worker"));
                }
                fault.hp -= 1;
                fault.repair_due = 0;
                fault.repair_worker = false;
                if fault.hp == 0 {
                    fault.worker_active = false;
                } else {
                    fault.resume_due = resume(self);
                }
            }
            DoorAction::WorkerHome => {}
        }
        self.log
            .append_produced_by(
                tick,
                Some(intent.character),
                intent.intent_id.clone(),
                Self::door_fact(&fault, action, side, intent.character.0),
            )
            .map_err(IntentRejection::Log)
    }

    /// Completes the repairs whose deadline has passed and records the clock used for durations.
    pub(super) fn advance_door_maintenance(
        &mut self,
        tick: u64,
        k: u64,
        region_tick_ms: u64,
    ) -> Result<(), FactLogError> {
        self.door_clock = (k, region_tick_ms);
        let due: Vec<Fault> = self
            .log
            .state()
            .doors
            .faults
            .values()
            .filter(|fault| {
                fault.repair_due != 0
                    && fault.repair_due <= tick
                    && !(fault.repair_worker
                        && (self.contact_active(
                            fault.place,
                            crate::contact::TECHNICIAN,
                            fault.key,
                            0,
                            tick,
                        ) || self
                            .log
                            .state()
                            .port_incidents
                            .presences_at(fault.place)
                            .any(|(character, presence)| {
                                (presence.module == fault.first || presence.module == fault.second)
                                    && self.contact_fighting(
                                        fault.place,
                                        crate::contact::TECHNICIAN,
                                        fault.key,
                                        0,
                                        character,
                                    )
                            })))
            })
            .copied()
            .collect();
        for mut fault in due {
            let actor = fault.repair_actor;
            let at = fault.repair_due.max(self.log.last_tick().unwrap_or(0));
            fault.broken = 0;
            fault.repair_due = 0;
            fault.repair_actor = 0;
            fault.repair_worker = false;
            fault.worker_active = false;
            fault.resume_due = 0;
            let mut payload = Self::door_fact(&fault, DoorAction::Repair, 0, actor);
            if let FactPayload::Declared(declared) = &mut payload {
                declared.fact.name = "door.repair.completed".into();
            }
            self.log.append_caused_by(at, None, None, payload)?;
        }
        Ok(())
    }
}
