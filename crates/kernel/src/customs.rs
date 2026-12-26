//! The customs of a State: the goods it forbids to bring in, the inspection of a vessel that
//! arrives from another State, and what the goods sent without papers cost once found
//! (`specs/noyau/contrebande-et-douane.md`).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use serde::Serialize;

use crate::fact::{EntityId, Fact, FactPayload};
use crate::flight;
use crate::market::{ComponentFact, as_pairs};
use crate::quest::declared;
use crate::rng;
use crate::rule::{DeclaredFact, TypeRef};

/// The draw of a vessel that has just docked: inspected, or not.
pub(crate) const DRAWN: &str = "vessel.customs.drawn";
/// The goods of a part of a contract taken by the customs.
pub(crate) const SEIZED: &str = "vessel.customs.cargo.seized";
/// What an inspection found against a carrier, or that it found nothing.
pub(crate) const INSPECTED: &str = "vessel.customs.inspected";
const VERSION: u32 = 1;

/// The rules of the customs, from the data of the starting world. Durations in ticks, chances out
/// of a thousand.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CustomsPolicy {
    /// The goods each State forbids to bring in from another one.
    #[serde(serialize_with = "as_pairs")]
    pub prohibited: BTreeMap<EntityId, BTreeSet<i64>>,
    /// Chance of an inspection at the berth.
    pub berth: u32,
    /// The same when someone aboard has `threshold` points of reputation or fewer there.
    pub suspect: u32,
    pub threshold: i64,
    /// Chance that a patrol stops a vessel that arrives by a jump and hides nothing.
    pub patrol: u32,
    /// The least a carrier owes, in thousandths of a credit; else what the goods would have paid.
    pub fine: i64,
    /// From one offence to the last one that counts as a repeat.
    pub window: u32,
    /// How long the ports of the State stay closed to a carrier who repeats.
    pub closure: u32,
    /// How long an inspection spares the vessel another one, and stays told.
    pub notice: u32,
    pub smuggling: SmugglingTerms,
}

/// What a contact sends without papers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct SmugglingTerms {
    pub containers: u32,
    /// What each container holds, in the unit of the good.
    pub load: i64,
    /// How many times the ordinary freight it pays.
    pub freights: i64,
}

impl SmugglingTerms {
    pub(crate) fn quantity(&self) -> i64 {
        self.load.saturating_mul(self.containers.into())
    }
}

/// A vessel at its berth, not yet drawn.
#[derive(Clone, Copy, Debug, Serialize)]
struct Arrival {
    state: EntityId,
    place: EntityId,
    tick: u64,
}

/// What the last inspection of a vessel gave.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Finding {
    pub(crate) tick: u64,
    pub(crate) state: EntityId,
    /// The containers seized.
    pub(crate) seized: i64,
    /// What each carrier owed, and paid.
    #[serde(serialize_with = "as_pairs")]
    pub(crate) fines: BTreeMap<EntityId, (i64, i64)>,
}

/// What an inspection holds against a carrier.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Offence {
    pub(crate) carrier: EntityId,
    pub(crate) seized: u64,
    pub(crate) due: i64,
    pub(crate) paid: i64,
    /// Until when the ports of the State are closed to a carrier who repeats.
    pub(crate) closed_until: Option<u64>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub(crate) struct Customs {
    policy: Option<CustomsPolicy>,
    #[serde(serialize_with = "as_pairs")]
    arrivals: BTreeMap<EntityId, Arrival>,
    /// The last offence of each carrier in each State.
    #[serde(serialize_with = "as_pairs")]
    offences: BTreeMap<(EntityId, EntityId), u64>,
    #[serde(serialize_with = "as_pairs")]
    closed: BTreeMap<(EntityId, EntityId), u64>,
    #[serde(serialize_with = "as_pairs")]
    findings: BTreeMap<EntityId, Finding>,
}

impl Customs {
    const FACTS: [&'static str; 3] = [DRAWN, SEIZED, INSPECTED];

    pub(crate) fn is_unused(&self) -> bool {
        self.policy.is_none()
    }

    pub(crate) fn set_policy(&mut self, policy: Option<CustomsPolicy>) {
        self.policy = policy;
    }

    pub(crate) fn policy(&self) -> Option<&CustomsPolicy> {
        self.policy.as_ref()
    }

    pub(crate) fn is_component_type(fact: &TypeRef) -> bool {
        Self::FACTS.contains(&fact.name.as_str())
    }

    /// The goods `state` forbids to bring in.
    pub(crate) fn prohibited(&self, state: EntityId) -> impl Iterator<Item = i64> + '_ {
        self.policy
            .as_ref()
            .and_then(|policy| policy.prohibited.get(&state))
            .into_iter()
            .flatten()
            .copied()
    }

    pub(crate) fn forbids(&self, state: EntityId, good: i64) -> bool {
        self.prohibited(state).any(|forbidden| forbidden == good)
    }

    /// Whether the customs of `state` have just been aboard.
    pub(crate) fn has_cleared(&self, vessel: EntityId, state: EntityId, tick: u64) -> bool {
        self.finding(vessel, tick)
            .is_some_and(|finding| finding.state == state)
    }

    /// The last inspection of a vessel, as long as it is told.
    pub(crate) fn finding(&self, vessel: EntityId, tick: u64) -> Option<&Finding> {
        let notice = u64::from(self.policy.as_ref()?.notice);
        self.findings
            .get(&vessel)
            .filter(|finding| tick < finding.tick + notice)
    }

    /// The tick the ports of `state` open again to a carrier they were closed to.
    pub(crate) fn closed_until(&self, state: EntityId, character: EntityId) -> Option<u64> {
        self.closed.get(&(state, character)).copied()
    }

    /// Until when the ports of `state` close to a carrier caught at `tick`, for a repeat.
    pub(crate) fn closure(&self, state: EntityId, carrier: EntityId, tick: u64) -> Option<u64> {
        let policy = self.policy.as_ref()?;
        let last = *self.offences.get(&(state, carrier))?;
        let repeated = tick.saturating_sub(last) < u64::from(policy.window);
        repeated.then(|| tick + u64::from(policy.closure))
    }

    /// A vessel with cargo from another State has docked at `place`: it awaits its draw.
    pub(crate) fn expect(&mut self, vessel: EntityId, place: EntityId, state: EntityId, tick: u64) {
        self.arrivals.insert(vessel, Arrival { state, place, tick });
    }

    /// The first vessel to draw at `tick` or before, with its State.
    pub(crate) fn next_due(&self, tick: u64) -> Option<(u64, EntityId, EntityId)> {
        self.arrivals
            .iter()
            .map(|(vessel, arrival)| (arrival.tick, *vessel, arrival.state))
            .min()
            .filter(|(due, ..)| *due <= tick)
    }

    /// The draw of a vessel at its berth; `suspect` when the State distrusts someone aboard.
    pub(crate) fn draw(&self, seed: u64, vessel: EntityId, suspect: bool) -> Option<ComponentFact> {
        let policy = self.policy.as_ref()?;
        let arrival = self.arrivals.get(&vessel)?;
        let key = rng::DrawKey {
            seed,
            entity: vessel,
            context: rng::Context::new(rng::ContextKind::Region, arrival.state.0).ok()?,
            local_tick: arrival.tick,
            draw_type: rng::DrawType::Customs,
        };
        let chance = if suspect {
            policy.suspect
        } else {
            policy.berth
        };
        let inspected = rng::bounded(&key, 0, 1000).ok()? < u64::from(chance);
        Some(ComponentFact {
            tick: arrival.tick,
            cause: alloc::format!("vessel:{}:customs", vessel.0),
            fact: declared(
                DRAWN,
                [
                    ("vessel_id", vessel.0),
                    ("place", arrival.place.0),
                    ("organization", arrival.state.0),
                    ("inspected", inspected.into()),
                ],
            ),
        })
    }

    pub(crate) fn seized(vessel: EntityId, state: EntityId, part: EntityId) -> DeclaredFact {
        declared(
            SEIZED,
            [
                ("vessel_id", vessel.0),
                ("organization", state.0),
                ("contract", part.0),
            ],
        )
    }

    /// The end of an inspection, for one carrier at fault or for a vessel in order.
    pub(crate) fn inspected(
        vessel: EntityId,
        state: EntityId,
        offence: Option<Offence>,
    ) -> DeclaredFact {
        let mut fields = Vec::from([
            ("vessel_id", vessel.0),
            ("organization", state.0),
            ("seized", offence.map_or(0, |offence| offence.seized)),
        ]);
        if let Some(offence) = offence {
            fields.push(("character", offence.carrier.0));
            fields.push(("due", offence.due.unsigned_abs()));
            fields.push(("paid", offence.paid.unsigned_abs()));
            fields.extend(offence.closed_until.map(|until| ("closed_until", until)));
        }
        declared(INSPECTED, fields)
    }

    pub(crate) fn follow(&mut self, fact: &Fact) {
        let FactPayload::Declared(declared) = fact.payload() else {
            return;
        };
        let field = |name: &str| declared.fields.get(name).copied();
        let entity = |name: &str| u64::try_from(field(name)?).ok().map(EntityId);
        let Some(vessel) = entity("vessel_id") else {
            return;
        };
        match declared.fact.name.as_str() {
            DRAWN | flight::CLEARANCE_PROGRAMMED | flight::DESTINATION_PROGRAMMED => {
                self.arrivals.remove(&vessel);
            }
            INSPECTED => {
                let Some(state) = entity("organization") else {
                    return;
                };
                let tick = fact.tick();
                // One fact for each carrier at fault, all at the same tick.
                let finding = self
                    .findings
                    .entry(vessel)
                    .and_modify(|finding| {
                        if finding.tick != tick || finding.state != state {
                            *finding = Finding::empty(tick, state);
                        }
                    })
                    .or_insert_with(|| Finding::empty(tick, state));
                finding.seized += field("seized").unwrap_or(0);
                let Some(carrier) = entity("character") else {
                    return;
                };
                let fine = (field("due").unwrap_or(0), field("paid").unwrap_or(0));
                finding.fines.insert(carrier, fine);
                self.offences.insert((state, carrier), tick);
                if let Some(until) = field("closed_until").and_then(|until| until.try_into().ok()) {
                    self.closed.insert((state, carrier), until);
                }
            }
            _ => {}
        }
    }
}

impl Finding {
    fn empty(tick: u64, state: EntityId) -> Self {
        Self {
            tick,
            state,
            seized: 0,
            fines: BTreeMap::new(),
        }
    }
}

impl CustomsPolicy {
    pub fn fact_types() -> [TypeRef; 3] {
        Customs::FACTS.map(|name| TypeRef {
            name: name.into(),
            version: VERSION,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATE: EntityId = EntityId(1);
    const CARRIER: EntityId = EntityId(2);

    #[test]
    fn only_a_repeat_within_the_window_closes_the_ports() {
        let mut customs = Customs::default();
        customs.set_policy(Some(CustomsPolicy {
            prohibited: BTreeMap::new(),
            berth: 0,
            suspect: 0,
            threshold: 0,
            patrol: 0,
            fine: 0,
            window: 100,
            closure: 50,
            notice: 0,
            smuggling: SmugglingTerms {
                containers: 1,
                load: 1,
                freights: 1,
            },
        }));
        assert_eq!(customs.closure(STATE, CARRIER, 10), None);
        customs.offences.insert((STATE, CARRIER), 10);
        assert_eq!(customs.closure(STATE, CARRIER, 60), Some(110));
        assert_eq!(customs.closure(EntityId(3), CARRIER, 60), None);
        assert_eq!(customs.closure(STATE, CARRIER, 110), None);
    }
}
