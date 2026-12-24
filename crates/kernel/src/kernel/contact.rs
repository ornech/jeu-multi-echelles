//! Validated client contacts. Precise local collision is provisional until positions are authoritative.
use super::*;
use crate::contact::{
    CLERK, CREW, ContactState, OBJECT, PASSER, PLAYER, STATION_STAFF, TECHNICIAN, TRADE_CLERK,
};

impl Kernel {
    pub(super) fn report_contact_repair(
        &mut self,
        tick: u64,
        intent: &Intent,
        target: u64,
        station: bool,
        room: &str,
    ) -> Result<&Fact, IntentRejection> {
        if target == 0 || room.is_empty() || room.len() > 96 {
            return Err(IntentRejection::Projectile("contact.invalid_target"));
        }
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        let place = if station {
            let place = self
                .docked_station_of(intent.character)
                .ok_or(IntentRejection::Projectile("contact.not_at_station"))?;
            let reported_module = room
                .strip_prefix("port_")
                .and_then(|rest| rest.split_once('_'))
                .and_then(|(number, _)| number.parse::<u32>().ok());
            if !self.contact_room_valid(place, room)
                || self
                    .log
                    .state()
                    .port_incidents
                    .presence(intent.character)
                    .is_none_or(|presence| {
                        !presence.present
                            || presence.station != place
                            || Some(presence.module) != reported_module
                    })
            {
                return Err(IntentRejection::Projectile("contact.target_elsewhere"));
            }
            place
        } else {
            let RoomOf::InRoom {
                vessel,
                room: own_room,
            } = self.room_of(intent.character)
            else {
                return Err(IntentRejection::Projectile("contact.not_aboard"));
            };
            if own_room != room {
                return Err(IntentRejection::Projectile("contact.target_elsewhere"));
            }
            vessel
        };
        let Some(state) = self.log.state().contacts.get(place, OBJECT, target, 0) else {
            return Err(IntentRejection::Projectile("contact.not_broken"));
        };
        if !state.broken {
            return Err(IntentRejection::Projectile("contact.not_broken"));
        }
        self.log
            .append_produced_by(
                tick,
                Some(intent.character),
                intent.intent_id.clone(),
                FactPayload::Declared(crate::rule::DeclaredFact {
                    fact: crate::rule::TypeRef {
                        name: "contact.repaired".into(),
                        version: 1,
                    },
                    fields: [
                        ("place".into(), i64::try_from(place.0).unwrap_or(i64::MAX)),
                        ("target".into(), i64::try_from(target).unwrap_or(i64::MAX)),
                        (
                            "actor".into(),
                            i64::try_from(intent.character.0).unwrap_or(i64::MAX),
                        ),
                    ]
                    .into_iter()
                    .collect(),
                }),
            )
            .map_err(IntentRejection::Log)
    }

    pub(super) fn contact_active(
        &self,
        place: EntityId,
        kind: u8,
        target: u64,
        aux: u64,
        tick: u64,
    ) -> bool {
        self.log
            .state()
            .contacts
            .get(place, kind, target, aux)
            .is_some_and(|state| state.until > tick)
    }

    pub(super) fn contact_fighting(
        &self,
        place: EntityId,
        kind: u8,
        target: u64,
        aux: u64,
        attacker: EntityId,
    ) -> bool {
        self.log
            .state()
            .contacts
            .get(place, kind, target, aux)
            .is_some_and(|state| state.attacker == attacker.0 && state.hits > 0 && state.until == 0)
    }

    /// States visible at the character's vessel and, when moored, its port.
    pub fn contact_states(&self, character: EntityId, tick: u64) -> Vec<ContactState> {
        let RoomOf::InRoom { vessel, .. } = self.room_of(character) else {
            return Vec::new();
        };
        let mut states = self.log.state().contacts.at(vessel, tick);
        if let Some(station) = self.docked_station_of(character) {
            states.extend(self.log.state().contacts.at(station, tick));
        }
        states
    }

    fn contact_room_valid(&self, station: EntityId, room: &str) -> bool {
        let Some(rest) = room.strip_prefix("port_") else {
            return false;
        };
        let Some((module, piece)) = rest.split_once('_') else {
            return false;
        };
        let Ok(module) = module.parse::<u32>() else {
            return false;
        };
        let Some(layout) = self.place_plan(station) else {
            return false;
        };
        if piece.is_empty()
            || piece.len() > 48
            || !piece
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        {
            return false;
        }
        layout["modules"].as_array().is_some_and(|modules| {
            modules
                .iter()
                .any(|entry| entry["id"].as_u64() == Some(u64::from(module)))
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn report_contact(
        &mut self,
        tick: u64,
        intent: &Intent,
        kind: u8,
        target: u64,
        aux: u64,
        station: bool,
        room: &str,
        shot: bool,
        counter: bool,
    ) -> Result<&Fact, IntentRejection> {
        let bad = |reason| IntentRejection::Projectile(reason);
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        if room.is_empty()
            || room.len() > 96
            || (shot && kind != OBJECT)
            || (counter && (shot || kind == OBJECT))
        {
            return Err(bad("contact.invalid_target"));
        }
        let RoomOf::InRoom {
            vessel,
            room: own_room,
        } = self.room_of(intent.character)
        else {
            return Err(bad("contact.not_aboard"));
        };
        let place = if station {
            let place = self
                .docked_station_of(intent.character)
                .ok_or_else(|| bad("contact.not_at_station"))?;
            if !self.contact_room_valid(place, room) {
                return Err(bad("contact.unknown_room"));
            }
            // The port position is a checked, provisional client observation.
            let reported_module = room
                .strip_prefix("port_")
                .and_then(|rest| rest.split_once('_'))
                .and_then(|(number, _)| number.parse::<u32>().ok());
            if self
                .log
                .state()
                .port_incidents
                .presence(intent.character)
                .is_none_or(|presence| {
                    !presence.present
                        || presence.station != place
                        || Some(presence.module) != reported_module
                })
            {
                return Err(bad("contact.target_elsewhere"));
            }
            place
        } else {
            if own_room != room {
                return Err(bad("contact.target_elsewhere"));
            }
            vessel
        };
        let (ko_real_ms, knockout_punches, decor_punches) = self
            .log
            .state()
            .contacts
            .policy()
            .ok_or_else(|| bad("contact.no_policy"))?;
        let (k, region_tick_ms) = self.door_clock;
        if k == 0 || region_tick_ms == 0 {
            return Err(bad("contact.clock_unknown"));
        }
        if self.contact_active(place, PLAYER, intent.character.0, 0, tick) {
            return Err(bad("contact.knocked_out"));
        }
        if kind == OBJECT {
            if target == 0 || aux != 0 {
                return Err(bad("contact.invalid_target"));
            }
            if shot && station {
                let recent = self
                    .log
                    .state()
                    .port_incidents
                    .shot_at(place)
                    .is_some_and(|last| {
                        last.shooter == intent.character && tick.saturating_sub(last.tick) <= 1
                    });
                if !recent {
                    return Err(bad("contact.no_shot"));
                }
            }
        } else {
            if shot {
                return Err(bad("contact.invalid_target"));
            }
            let alive = match kind {
                CREW if !station && aux == 0 => self
                    .projectile_target(vessel, target)
                    .filter(|person| *person != intent.character)
                    .filter(|person| self.room_of(*person) == self.room_of(intent.character))
                    .is_some_and(|person| self.crew_hp(person).is_some_and(|hp| hp > 0)),
                STATION_STAFF if station && aux == 0 => self
                    .station_character_target(place, target)
                    .is_some_and(|person| self.crew_hp(person).is_some_and(|hp| hp > 0)),
                PASSER if station && aux == 0 => {
                    self.port_passer_slots(place)
                        .iter()
                        .any(|(slot, _)| u64::from(*slot) == target)
                        && self
                            .log
                            .state()
                            .port_incidents
                            .victim(place, target as u32)
                            .is_none()
                }
                CLERK if station && aux == 0 => {
                    self.station_counter(place) == Some(EntityId(target))
                        && self.clerk_hp(EntityId(target)).is_some_and(|hp| hp > 0)
                }
                TRADE_CLERK if station => {
                    self.station_counter(place) == Some(EntityId(target))
                        && self
                            .trade_factions_at(place, tick)
                            .iter()
                            .any(|faction| faction.issuer.0 == aux)
                        && self
                            .faction_clerk(EntityId(target), EntityId(aux))
                            .is_some_and(|(hp, _)| hp > 0)
                }
                TECHNICIAN if aux == 0 => self
                    .log
                    .state()
                    .doors
                    .faults
                    .get(&(place, station, target))
                    .is_some_and(|fault| fault.worker_active && fault.hp > 0),
                _ => false,
            };
            if !alive {
                return Err(bad("contact.invalid_target"));
            }
            if self.contact_active(place, kind, target, aux, tick) {
                return Err(bad("contact.knocked_out"));
            }
        }
        let id = |value: u64| i64::try_from(value).unwrap_or(i64::MAX);
        let ko_ticks = ko_real_ms.saturating_mul(k).div_ceil(region_tick_ms);
        let knockout_hits = u32::try_from(knockout_punches).unwrap_or(u32::MAX);
        let decor_hits = u32::try_from(decor_punches).unwrap_or(u32::MAX);
        let contact = |attacker: u64,
                       place: u64,
                       kind: u8,
                       target: u64,
                       aux: u64,
                       until: u64,
                       hits: u32,
                       source_kind: u8,
                       source_target: u64,
                       source_aux: u64| {
            FactPayload::Declared(crate::rule::DeclaredFact {
                fact: crate::rule::TypeRef {
                    name: "contact.resulted".into(),
                    version: 1,
                },
                fields: [
                    ("attacker".into(), id(attacker)),
                    ("place".into(), id(place)),
                    ("kind".into(), i64::from(kind)),
                    ("target".into(), id(target)),
                    ("aux".into(), id(aux)),
                    ("until".into(), id(until)),
                    ("hits".into(), i64::from(hits)),
                    ("source_kind".into(), i64::from(source_kind)),
                    ("source_target".into(), id(source_target)),
                    ("source_aux".into(), id(source_aux)),
                ]
                .into_iter()
                .collect(),
            })
        };
        let old = self.log.state().contacts.get(place, kind, target, aux);
        if counter {
            let assaulted = self.contact_fighting(place, kind, target, aux, intent.character);
            let police_intervention = station
                && kind == STATION_STAFF
                && self.port_police(place).is_some_and(|police| {
                    !police.closed && !police.cuffed && police.target == Some(intent.character)
                })
                // Shots without a victim call for no handcuffs.
                && self.police_gravity(place) > Some(Gravity::Harmless);
            if !assaulted && !police_intervention {
                return Err(bad("contact.no_fight"));
            }
            let previous = self
                .log
                .state()
                .contacts
                .get(place, PLAYER, intent.character.0, 0);
            if previous.is_some_and(|state| state.last_tick == tick) {
                return Err(bad("contact.too_soon"));
            }
            let hits = previous.map_or(1, |state| {
                if state.until > 0 && state.until <= tick {
                    1
                } else {
                    state.hits.saturating_add(1)
                }
            });
            let until = if hits >= knockout_hits {
                tick.saturating_add(ko_ticks)
            } else {
                0
            };
            let attacker = match kind {
                CREW => self
                    .projectile_target(vessel, target)
                    .map_or(0, |person| person.0),
                STATION_STAFF => self
                    .station_character_target(place, target)
                    .map_or(0, |person| person.0),
                CLERK => self.station_counter(place).map_or(0, |counter| counter.0),
                _ => 0,
            };
            return self
                .log
                .append_produced_by(
                    tick,
                    Some(intent.character),
                    intent.intent_id.clone(),
                    contact(
                        attacker,
                        place.0,
                        PLAYER,
                        intent.character.0,
                        0,
                        until,
                        hits,
                        kind,
                        target,
                        aux,
                    ),
                )
                .map_err(IntentRejection::Log);
        }
        // A living target keeps its bruises until it falls; once the KO expires it starts over.
        // A stunned target was refused above, so `until > tick` is a defensive keep.
        let prior = |old: Option<ContactState>, threshold: u32| {
            old.map_or(0, |state| {
                if state.until > tick || state.hits < threshold {
                    state.hits
                } else {
                    0
                }
            })
        };
        let (hits, until) = if kind == OBJECT {
            if old.is_some_and(|state| state.hits >= decor_hits) {
                return Err(bad("contact.already_broken"));
            }
            let hits = if shot {
                decor_hits
            } else {
                old.map_or(1, |state| state.hits + 1)
            };
            (hits, 0)
        } else {
            let hits = prior(old, knockout_hits).saturating_add(1);
            let until = if hits >= knockout_hits {
                tick.saturating_add(ko_ticks)
            } else {
                0
            };
            (hits, until)
        };
        self.log
            .append_produced_by(
                tick,
                Some(intent.character),
                intent.intent_id.clone(),
                contact(
                    intent.character.0,
                    place.0,
                    kind,
                    target,
                    aux,
                    until,
                    hits,
                    0,
                    0,
                    0,
                ),
            )
            .map_err(IntentRejection::Log)?;
        Ok(self.log.last())
    }
}
