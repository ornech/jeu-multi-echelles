//! Pirates on the way of a loaded vessel: when one closes in, what the encounter left behind,
//! and how long the damage lasts. The fight itself is played by the client, which sends the
//! resulting state (docs/decisions/2026-12-17-roles-client-et-moteur.md).

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use serde::Serialize;

use crate::fact::{EntityId, Fact, FactPayload};
use crate::flight;
use crate::market::ComponentFact;
use crate::quest::declared;
use crate::rng;
use crate::rule::{DeclaredFact, TypeRef};

/// The draw of a watched vessel: with an attacker and a deadline when pirates close in.
pub(crate) const DRAWN: &str = "vessel.interception.drawn";
/// How an encounter ended, and the systems it damaged.
pub(crate) const ENDED: &str = "vessel.interception.ended";
const VERSION: u32 = 1;

/// The rules of the encounters, from the data of the starting world. Durations in ticks.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct InterceptionPolicy {
    /// The vessels that may attack.
    pub attackers: Vec<Attacker>,
    /// What a vessel risks around each place; nobody attacks around a place left out.
    #[serde(serialize_with = "crate::market::as_pairs")]
    pub territories: BTreeMap<EntityId, Territory>,
    /// What the vessels of a class run of the chance of the place, in percent; all of it for a
    /// class left out.
    pub prey: BTreeMap<String, u32>,
    /// From the departure or the emergence to the encounter.
    pub delay: u32,
    /// What a vessel must hold out for to escape.
    pub duration: u32,
    /// Left to the client to answer once the encounter is over.
    pub grace: u32,
    /// From one encounter of a vessel to the next watch over it.
    pub respite: u32,
    /// What the crew takes to repair the damage.
    pub repair: u32,
}

/// A vessel that may attack, and the band that owns it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Attacker {
    pub vessel: EntityId,
    pub band: EntityId,
}

/// What the pirates know of the vessel they watch.
#[derive(Clone, Copy)]
pub(crate) struct Prey<'a> {
    pub vessel: EntityId,
    pub owner: Option<EntityId>,
    pub class: Option<&'a str>,
}

/// The surroundings of a place, as pirates see them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Territory {
    /// Chance of an encounter on each departure and each arrival, out of a thousand.
    pub chance: u32,
    /// The bands seated there: they hunt around it and spare their own.
    pub bands: Vec<EntityId>,
}

/// The draw a watched vessel awaits, and the place it leaves or reaches.
#[derive(Clone, Copy, Debug, Serialize)]
struct Watch {
    tick: u64,
    place: EntityId,
}

/// How an encounter ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The gunner drove the attacker off.
    Repelled,
    /// The vessel held out until help was too near for the attacker.
    Escaped,
    /// The crew gave up its cargo.
    Surrendered,
    /// The vessel was disabled, then looted.
    Defeated,
}

impl Outcome {
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "repelled" => Self::Repelled,
            "escaped" => Self::Escaped,
            "surrendered" => Self::Surrendered,
            "defeated" => Self::Defeated,
            _ => return None,
        })
    }

    fn code(self) -> u64 {
        match self {
            Self::Repelled => 1,
            Self::Escaped => 2,
            Self::Surrendered => 3,
            Self::Defeated => 4,
        }
    }

    /// Whether the attacker leaves with the cargo.
    pub(crate) fn is_looted(self) -> bool {
        matches!(self, Self::Surrendered | Self::Defeated)
    }
}

/// The systems of a vessel an encounter can damage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Damage {
    /// No clearance and no jump can be ordered.
    pub propulsion: bool,
    /// The turret does not fire.
    pub turret: bool,
    /// The radar shows nothing.
    pub radar: bool,
}

impl Damage {
    fn is_none(self) -> bool {
        self == Self::default()
    }

    fn with(self, other: Self) -> Self {
        Self {
            propulsion: self.propulsion || other.propulsion,
            turret: self.turret || other.turret,
            radar: self.radar || other.radar,
        }
    }
}

/// An encounter under way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Encounter {
    pub attacker: EntityId,
    pub since: u64,
    /// The tick at which the vessel has escaped.
    pub until: u64,
}

/// What the people aboard a vessel know of its encounter and of its damage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterceptionView {
    pub encounter: Option<Encounter>,
    /// Class designation and registration of the attacker.
    pub attacker: Option<(String, String)>,
    /// The damage not repaired yet, with the tick it will be.
    pub damage: Option<(Damage, u64)>,
}

#[derive(Clone, Copy, Debug, Serialize)]
struct Repair {
    damage: Damage,
    done: u64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Interceptions {
    policy: Option<InterceptionPolicy>,
    /// The draw each watched vessel awaits.
    #[serde(serialize_with = "crate::market::as_pairs")]
    watched: BTreeMap<EntityId, Watch>,
    #[serde(serialize_with = "crate::market::as_pairs")]
    open: BTreeMap<EntityId, Encounter>,
    /// The tick of the last encounter of each vessel.
    #[serde(serialize_with = "crate::market::as_pairs")]
    last: BTreeMap<EntityId, u64>,
    #[serde(serialize_with = "crate::market::as_pairs")]
    repairs: BTreeMap<EntityId, Repair>,
}

/// What the world owes the encounters at a tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InterceptionDue {
    Draw {
        tick: u64,
        vessel: EntityId,
    },
    /// Nobody answered: the crew gives up the cargo.
    Unanswered {
        tick: u64,
        vessel: EntityId,
    },
}

impl InterceptionDue {
    pub(crate) fn tick(self) -> u64 {
        match self {
            Self::Draw { tick, .. } | Self::Unanswered { tick, .. } => tick,
        }
    }
}

impl Interceptions {
    pub(crate) fn is_unused(&self) -> bool {
        self.policy.is_none()
    }

    pub(crate) fn set_policy(&mut self, policy: Option<InterceptionPolicy>) {
        self.policy = policy;
    }

    pub fn fact_types() -> [TypeRef; 2] {
        [DRAWN, ENDED].map(|name| TypeRef {
            name: name.into(),
            version: VERSION,
        })
    }

    pub(crate) fn is_component_type(fact: &TypeRef) -> bool {
        [DRAWN, ENDED].contains(&fact.name.as_str())
    }

    pub(crate) fn encounter(&self, vessel: EntityId) -> Option<Encounter> {
        self.open.get(&vessel).copied()
    }

    /// The damage of a vessel at `tick`, with the tick its crew will have repaired it.
    pub(crate) fn damage(&self, vessel: EntityId, tick: u64) -> Option<(Damage, u64)> {
        let repair = self.repairs.get(&vessel)?;
        (tick < repair.done).then_some((repair.damage, repair.done))
    }

    /// The first thing due by `tick`.
    pub(crate) fn next_due(&self, tick: u64) -> Option<InterceptionDue> {
        let grace = u64::from(self.policy.as_ref()?.grace);
        let draws = self
            .watched
            .iter()
            .map(|(vessel, watch)| InterceptionDue::Draw {
                tick: watch.tick,
                vessel: *vessel,
            });
        let unanswered = self
            .open
            .iter()
            .map(|(vessel, open)| InterceptionDue::Unanswered {
                tick: open.until + grace,
                vessel: *vessel,
            });
        draws
            .chain(unanswered)
            .min_by_key(|due| due.tick())
            .filter(|due| due.tick() <= tick)
    }

    /// The draw of a watched vessel; one that no player is aboard any more meets nobody.
    pub(crate) fn draw(
        &self,
        seed: u64,
        prey: Prey,
        tick: u64,
        played: bool,
    ) -> Option<ComponentFact> {
        let vessel = prey.vessel;
        let policy = self.policy.as_ref()?;
        let place = self.watched.get(&vessel)?.place;
        let attacker = played
            .then(|| Self::attacker(policy, seed, prey, place, tick))
            .flatten();
        let fact = match attacker {
            Some(attacker) => declared(
                DRAWN,
                [
                    ("vessel_id", vessel.0),
                    ("attacker", attacker.0),
                    ("until", tick + u64::from(policy.duration)),
                ],
            ),
            None => declared(DRAWN, [("vessel_id", vessel.0)]),
        };
        Some(ComponentFact {
            tick,
            cause: alloc::format!("vessel:{}:watched", vessel.0),
            fact,
        })
    }

    /// The bands seated at the place hunt around it; every band does where none is seated or
    /// where those seated have no vessel for it.
    fn attacker(
        policy: &InterceptionPolicy,
        seed: u64,
        prey: Prey,
        place: EntityId,
        tick: u64,
    ) -> Option<EntityId> {
        let Prey {
            vessel,
            owner,
            class,
        } = prey;
        let territory = policy.territories.get(&place)?;
        if owner.is_some_and(|owner| territory.bands.contains(&owner)) {
            return None;
        }
        let (local, roaming): (Vec<&Attacker>, Vec<&Attacker>) = policy
            .attackers
            .iter()
            .filter(|attacker| attacker.vessel != vessel && Some(attacker.band) != owner)
            .partition(|attacker| territory.bands.contains(&attacker.band));
        let hunters = if local.is_empty() { roaming } else { local };
        let key = rng::DrawKey {
            seed,
            entity: vessel,
            context: rng::Context::new(rng::ContextKind::Region, vessel.0).ok()?,
            local_tick: tick,
            draw_type: rng::DrawType::Interception,
        };
        let count = u64::try_from(hunters.len()).ok()?;
        let share = class
            .and_then(|class| policy.prey.get(class))
            .unwrap_or(&100);
        let chance = u64::from(territory.chance) * u64::from(*share) / 100;
        // One draw for both: the thousandth of the chance, then the rank of the attacker.
        let drawn = rng::bounded(&key, 0, count * 1000).ok()?;
        if drawn % 1000 >= chance {
            return None;
        }
        hunters
            .get(usize::try_from(drawn / 1000).ok()?)
            .map(|attacker| attacker.vessel)
    }

    /// The end of an encounter. A disabled vessel has always lost its propulsion.
    pub(crate) fn ended(vessel: EntityId, outcome: Outcome, damage: Damage) -> DeclaredFact {
        let propulsion = damage.propulsion || outcome == Outcome::Defeated;
        declared(
            ENDED,
            [
                ("vessel_id", vessel.0),
                ("outcome", outcome.code()),
                ("propulsion", propulsion.into()),
                ("turret", damage.turret.into()),
                ("radar", damage.radar.into()),
            ],
        )
    }

    /// The vessel a fact puts within reach of pirates, by its departure or its emergence, and the
    /// place it reaches; a departure does not name the place it leaves.
    pub(crate) fn exposed(&self, fact: &Fact) -> Option<(EntityId, Option<EntityId>)> {
        self.policy.as_ref()?;
        let FactPayload::Declared(declared) = fact.payload() else {
            return None;
        };
        let place = match declared.fact.name.as_str() {
            flight::CLEARANCE_PROGRAMMED => None,
            flight::JUMP_EMERGED => entity(declared, "station"),
            _ => return None,
        };
        Some((entity(declared, "vessel_id")?, place))
    }

    /// Starts to watch a vessel exposed around `place` that is worth an attack, once its respite
    /// is over.
    pub(crate) fn watch(&mut self, vessel: EntityId, place: EntityId, tick: u64) {
        let Some(policy) = &self.policy else {
            return;
        };
        let respite = u64::from(policy.respite);
        if self
            .last
            .get(&vessel)
            .is_none_or(|last| tick.saturating_sub(*last) >= respite)
            && !self.open.contains_key(&vessel)
        {
            let tick = tick + u64::from(policy.delay);
            self.watched.insert(vessel, Watch { tick, place });
        }
    }

    pub(crate) fn follow(&mut self, fact: &Fact) {
        let Some(policy) = &self.policy else {
            return;
        };
        let FactPayload::Declared(declared) = fact.payload() else {
            return;
        };
        let tick = fact.tick();
        match declared.fact.name.as_str() {
            flight::DOCKING_COMPLETED | flight::JUMP_STARTED => {
                if let Some(vessel) = entity(declared, "vessel_id") {
                    self.watched.remove(&vessel);
                    self.open.remove(&vessel);
                }
            }
            DRAWN => {
                let Some(vessel) = entity(declared, "vessel_id") else {
                    return;
                };
                self.watched.remove(&vessel);
                if let (Some(attacker), Some(until)) =
                    (entity(declared, "attacker"), entity(declared, "until"))
                {
                    self.last.insert(vessel, tick);
                    self.open.insert(
                        vessel,
                        Encounter {
                            attacker,
                            since: tick,
                            until: until.0,
                        },
                    );
                }
            }
            ENDED => {
                let Some(vessel) = entity(declared, "vessel_id") else {
                    return;
                };
                self.open.remove(&vessel);
                let hit = |system: &str| declared.fields.get(system) == Some(&1);
                let fresh = Damage {
                    propulsion: hit("propulsion"),
                    turret: hit("turret"),
                    radar: hit("radar"),
                };
                if fresh.is_none() {
                    return;
                }
                let done = tick + u64::from(policy.repair);
                let damage = self
                    .damage(vessel, tick)
                    .map_or(fresh, |(earlier, _)| fresh.with(earlier));
                self.repairs.insert(vessel, Repair { damage, done });
            }
            _ => {}
        }
    }
}

fn entity(declared: &DeclaredFact, field: &str) -> Option<EntityId> {
    declared
        .fields
        .get(field)
        .and_then(|id| u64::try_from(*id).ok())
        .map(EntityId)
}
