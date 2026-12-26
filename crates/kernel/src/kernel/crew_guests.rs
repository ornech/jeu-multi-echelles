//! Intents of the crews of played characters (`docs/decisions/2026-12-24-equipage-de-joueurs.md`).

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::Kernel;
use crate::crew_guest::{self, Invitation, Service};
use crate::fact::{EntityId, Fact, FactPayload, Producer};
use crate::flight::VesselState;
use crate::intent::{CrewRefusal, Intent, IntentRejection};

/// Another played character walking in the port of the reader.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortPlayer {
    pub character: EntityId,
    pub name: String,
    pub presence: crate::port_incident::PortPresence,
}

/// An invitation the reader may accept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvitationView {
    pub captain: String,
    pub vessel: String,
}

const fn refused(refusal: CrewRefusal) -> IntentRejection {
    IntentRejection::Crew(refusal)
}

impl Kernel {
    /// The other played characters walking in the port `character` walks in.
    pub fn players_in_port(&self, character: EntityId) -> Vec<PortPlayer> {
        let state = self.log.state();
        let Some(station) = self
            .docked_station_of(character)
            .filter(|station| self.in_station_port(character, *station))
        else {
            return Vec::new();
        };
        state
            .port_incidents
            .presences_at(station)
            .filter(|(other, _)| *other != character && self.in_station_port(*other, station))
            .filter_map(|(other, presence)| {
                Some(PortPlayer {
                    character: other,
                    name: state.entities.name_of(other)?.into(),
                    presence,
                })
            })
            .collect()
    }

    /// The invitation `character` may still accept where it stands.
    pub fn crew_invitation(&self, character: EntityId) -> Option<InvitationView> {
        let state = self.log.state();
        let invitation = state.guests.invitation(character)?;
        self.crew_place(invitation, character).ok()?;
        Some(InvitationView {
            captain: state.entities.name_of(invitation.captain)?.into(),
            vessel: state.entities.name_of(invitation.vessel)?.into(),
        })
    }

    /// Proper noun of a character.
    pub fn character_name(&self, character: EntityId) -> Option<&str> {
        self.log.state().entities.name_of(character)
    }

    /// Gives the characters of `accounts`, and of them only, the name of their account.
    pub fn name_characters_after(&mut self, accounts: BTreeSet<String>) {
        self.log.set_naming_accounts(accounts);
    }

    /// Whether an account plays `character`.
    pub fn is_played(&self, character: EntityId) -> bool {
        self.log.state().presence.routine.is_controlled(character)
    }

    /// Whether `character` serves aboard the vessel of another played character.
    pub fn is_crew_guest(&self, character: EntityId) -> bool {
        self.log.state().guests.service(character).is_some()
    }

    /// The vessel `captain` may take `guest` aboard of, and the one `guest` then leaves.
    fn crew_place(
        &self,
        invitation: Invitation,
        guest: EntityId,
    ) -> Result<Service, IntentRejection> {
        let Invitation { captain, vessel } = invitation;
        let state = self.log.state();
        let presence = &state.presence;
        if !presence.commands_vessel(captain, vessel) {
            return Err(refused(CrewRefusal::NotInCommand));
        }
        let Ok(VesselState::Moored { station }) = self.vessel_state(vessel) else {
            return Err(refused(CrewRefusal::NotMoored));
        };
        if captain == guest
            || !self.in_station_port(captain, station)
            || !self.in_station_port(guest, station)
        {
            return Err(refused(CrewRefusal::NotInPort));
        }
        let former = presence
            .routine
            .vessel_of(guest)
            .filter(|former| presence.commands_vessel(guest, *former))
            .filter(|former| !state.guests.serve(*former))
            .ok_or(refused(CrewRefusal::NotFree))?;
        let places = state
            .cargo
            .class_of(vessel)
            .and_then(|class| state.guests.policy()?.places.get(class).copied())
            .unwrap_or(0);
        if state.entities.crew_of(vessel).count() >= places as usize {
            return Err(refused(CrewRefusal::NoPlace));
        }
        Ok(Service { vessel, former })
    }

    pub(super) fn invite_crew(
        &mut self,
        tick: u64,
        intent: &Intent,
        guest: EntityId,
    ) -> Result<&Fact, IntentRejection> {
        let captain = intent.character;
        let vessel = self
            .log
            .state()
            .presence
            .routine
            .vessel_of(captain)
            .ok_or(refused(CrewRefusal::NotInCommand))?;
        let invitation = Invitation { captain, vessel };
        self.crew_place(invitation, guest)?;
        self.record_crew(tick, intent, vec![crew_guest::invited(guest, invitation)])
    }

    pub(super) fn answer_invitation(
        &mut self,
        tick: u64,
        intent: &Intent,
        accepted: bool,
    ) -> Result<&Fact, IntentRejection> {
        let guest = intent.character;
        let invitation = self
            .log
            .state()
            .guests
            .invitation(guest)
            .ok_or(refused(CrewRefusal::NotInvited))?;
        if !accepted {
            return self.record_crew(tick, intent, vec![crew_guest::declined(guest, invitation)]);
        }
        let service = self.crew_place(invitation, guest)?;
        let assigned = self.crew_assignment(guest, service.vessel)?;
        let joined = crew_guest::joined(guest, service);
        self.record_crew(tick, intent, vec![joined, assigned])
    }

    pub(super) fn leave_crew(
        &mut self,
        tick: u64,
        intent: &Intent,
    ) -> Result<&Fact, IntentRejection> {
        self.end_service(tick, intent, intent.character, false)
    }

    pub(super) fn dismiss_crew(
        &mut self,
        tick: u64,
        intent: &Intent,
        member: u64,
    ) -> Result<&Fact, IntentRejection> {
        let presence = &self.log.state().presence;
        let vessel = presence
            .routine
            .vessel_of(intent.character)
            .filter(|vessel| presence.commands_vessel(intent.character, *vessel))
            .ok_or(refused(CrewRefusal::NotInCommand))?;
        let guest = self
            .projectile_target(vessel, member)
            .ok_or(refused(CrewRefusal::UnknownMember))?;
        self.end_service(tick, intent, guest, true)
    }

    /// A guest goes back to the command of the vessel it left. When that vessel waits in another
    /// port, the regular line takes it there: neither its duration nor its fare is simulated yet.
    fn end_service(
        &mut self,
        tick: u64,
        intent: &Intent,
        guest: EntityId,
        dismissed: bool,
    ) -> Result<&Fact, IntentRejection> {
        let service = self
            .log
            .state()
            .guests
            .service(guest)
            .ok_or(refused(CrewRefusal::UnknownMember))?;
        if !matches!(
            self.vessel_state(service.vessel),
            Ok(VesselState::Moored { .. })
        ) {
            return Err(refused(CrewRefusal::NotMoored));
        }
        let assigned = self.crew_assignment(guest, service.former)?;
        let left = crew_guest::left(guest, service.vessel, dismissed);
        self.record_crew(tick, intent, vec![left, assigned])
    }

    /// A captain who takes another command leaves no player aboard the vessel it hands back.
    pub(super) fn no_guest_left_behind(&self, captain: EntityId) -> Result<(), IntentRejection> {
        let state = self.log.state();
        let vessel = state.presence.routine.vessel_of(captain);
        if vessel.is_some_and(|vessel| state.guests.serve(vessel)) {
            return Err(IntentRejection::Shipyard("shipyard.crew_aboard"));
        }
        Ok(())
    }

    fn crew_assignment(
        &self,
        guest: EntityId,
        vessel: EntityId,
    ) -> Result<FactPayload, IntentRejection> {
        let policy = self.log.state().guests.policy();
        Ok(FactPayload::VesselCrewMemberAssigned {
            vessel,
            character: guest,
            role: self.crew_role(guest),
            reason: policy.ok_or(refused(CrewRefusal::NoPlace))?.reason.clone(),
        })
    }

    fn record_crew(
        &mut self,
        tick: u64,
        intent: &Intent,
        facts: Vec<FactPayload>,
    ) -> Result<&Fact, IntentRejection> {
        if intent.character != intent.session_character {
            return Err(IntentRejection::CharacterSessionMismatch);
        }
        self.log
            .append_all(
                tick,
                Some(intent.character),
                None,
                Some(Producer::Intent(intent.intent_id.clone())),
                facts,
            )
            .map_err(IntentRejection::Log)?;
        self.intent_fact(intent)
    }
}
