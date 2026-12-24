//! The played characters serving aboard the vessel of another one: invitation in a port, service,
//! departure (`docs/decisions/2026-12-24-equipage-de-joueurs.md`).

use alloc::collections::BTreeMap;
use alloc::string::String;
use serde::Serialize;

use crate::cargo::VESSEL_FIELD;
use crate::fact::{EntityId, Fact, FactPayload};
use crate::intent::{Intent, IntentBody};
use crate::rule::{DeclaredFact, TypeRef};

pub(crate) const INVITED: &str = "crew.invitation.sent";
pub(crate) const DECLINED: &str = "crew.invitation.declined";
pub(crate) const JOINED: &str = "crew.guest.joined";
pub(crate) const LEFT: &str = "crew.guest.left";

/// What the service of a played character aboard the vessel of another one needs from the world.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct GuestPolicy {
    /// The most people a crew counts, by vessel class.
    pub places: BTreeMap<String, u32>,
    /// The creation reason of the assignments to a crew.
    pub reason: String,
}

/// An invitation without an answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Invitation {
    pub captain: EntityId,
    pub vessel: EntityId,
}

/// A service under way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Service {
    pub vessel: EntityId,
    /// The vessel the character commanded before, which waits for it at its berth.
    pub former: EntityId,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Guests {
    policy: Option<GuestPolicy>,
    /// The last invitation of each played character.
    #[serde(serialize_with = "crate::market::as_pairs")]
    invitations: BTreeMap<EntityId, Invitation>,
    #[serde(serialize_with = "crate::market::as_pairs")]
    services: BTreeMap<EntityId, Service>,
}

fn id(entity: EntityId) -> i64 {
    i64::try_from(entity.0).unwrap_or(i64::MAX)
}

/// A fact about `guest` and `vessel`, with its other field.
fn told(name: &str, guest: EntityId, vessel: EntityId, other: (&str, i64)) -> FactPayload {
    FactPayload::Declared(DeclaredFact {
        fact: TypeRef {
            name: name.into(),
            version: 1,
        },
        fields: [
            ("guest".into(), id(guest)),
            (VESSEL_FIELD.into(), id(vessel)),
            (other.0.into(), other.1),
        ]
        .into_iter()
        .collect(),
    })
}

pub(crate) fn invited(guest: EntityId, invitation: Invitation) -> FactPayload {
    let captain = ("captain", id(invitation.captain));
    told(INVITED, guest, invitation.vessel, captain)
}

pub(crate) fn declined(guest: EntityId, invitation: Invitation) -> FactPayload {
    let captain = ("captain", id(invitation.captain));
    told(DECLINED, guest, invitation.vessel, captain)
}

pub(crate) fn joined(guest: EntityId, service: Service) -> FactPayload {
    told(
        JOINED,
        guest,
        service.vessel,
        ("former", id(service.former)),
    )
}

pub(crate) fn left(guest: EntityId, vessel: EntityId, dismissed: bool) -> FactPayload {
    told(LEFT, guest, vessel, ("dismissed", i64::from(dismissed)))
}

/// The guest that starts (`true`) or ends (`false`) a service by this fact.
pub(crate) fn service_change(fact: &Fact) -> Option<(EntityId, bool)> {
    let FactPayload::Declared(told) = fact.payload() else {
        return None;
    };
    let starts = match told.fact.name.as_str() {
        JOINED => true,
        LEFT => false,
        _ => return None,
    };
    let guest = u64::try_from(*told.fields.get("guest")?).ok()?;
    Some((EntityId(guest), starts))
}

/// Whether `payload` is what `intent`, about a crew, records first.
pub(crate) fn records(payload: &FactPayload, intent: &Intent) -> bool {
    let FactPayload::Declared(told) = payload else {
        return false;
    };
    let says = |name: &str, field: &str, entity: EntityId| {
        told.fact.name == name && told.fields.get(field) == Some(&id(entity))
    };
    let actor = intent.character;
    match &intent.body {
        IntentBody::CrewInvite { character } => {
            says(INVITED, "guest", *character) && says(INVITED, "captain", actor)
        }
        IntentBody::CrewInviteAnswer { accepted: true } => says(JOINED, "guest", actor),
        IntentBody::CrewInviteAnswer { accepted: false } => says(DECLINED, "guest", actor),
        IntentBody::CrewLeave => {
            says(LEFT, "guest", actor) && told.fields.get("dismissed") == Some(&0)
        }
        IntentBody::CrewDismiss { .. } => {
            told.fact.name == LEFT && told.fields.get("dismissed") == Some(&1)
        }
        _ => false,
    }
}

impl Guests {
    pub(crate) fn is_unused(&self) -> bool {
        self.policy.is_none() && self.invitations.is_empty() && self.services.is_empty()
    }

    pub(crate) fn set_policy(&mut self, policy: Option<GuestPolicy>) {
        self.policy = policy;
    }

    pub(crate) fn policy(&self) -> Option<&GuestPolicy> {
        self.policy.as_ref()
    }

    pub(crate) fn invitation(&self, guest: EntityId) -> Option<Invitation> {
        self.invitations.get(&guest).copied()
    }

    pub(crate) fn service(&self, guest: EntityId) -> Option<Service> {
        self.services.get(&guest).copied()
    }

    pub(crate) fn serve(&self, vessel: EntityId) -> bool {
        self.services
            .values()
            .any(|service| service.vessel == vessel)
    }

    /// Whether `vessel` waits for its captain, who serves aboard another one.
    pub(crate) fn awaited(&self, vessel: EntityId) -> bool {
        self.services
            .values()
            .any(|service| service.former == vessel)
    }

    pub(crate) fn follow(&mut self, fact: &Fact) {
        let FactPayload::Declared(told) = fact.payload() else {
            return;
        };
        let entity = |field| {
            let value = told.fields.get(field).copied()?;
            u64::try_from(value).ok().map(EntityId)
        };
        let (Some(guest), Some(vessel)) = (entity("guest"), entity(VESSEL_FIELD)) else {
            return;
        };
        match told.fact.name.as_str() {
            INVITED => {
                if let Some(captain) = entity("captain") {
                    self.invitations
                        .insert(guest, Invitation { captain, vessel });
                }
            }
            DECLINED => {
                self.invitations.remove(&guest);
            }
            JOINED => {
                self.invitations.remove(&guest);
                if let Some(former) = entity("former") {
                    self.services.insert(guest, Service { vessel, former });
                }
            }
            LEFT => {
                self.services.remove(&guest);
            }
            _ => {}
        }
    }
}
