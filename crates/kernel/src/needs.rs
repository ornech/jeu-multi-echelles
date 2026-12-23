//! Tiredness and hunger of the played characters (`specs/noyau/survie-du-personnage.md`).
//!
//! Nothing runs at each tick: the levels are settled when a fact changes the way they move, and
//! read by extrapolation in between.

use alloc::collections::BTreeMap;
use serde::Serialize;

use crate::fact::{EntityId, Fact, FactPayload};

pub(crate) const REST_CHANGED: &str = "character.rest.changed";
pub(crate) const MEAL_EATEN: &str = "character.meal.eaten";
pub(crate) const RECOVERED: &str = "character.recovered";
const CANTEEN_MEAL: &str = "station.canteen.meal.purchased";

/// Thresholds and rates, in ticks awake; they are world data.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct NeedsPolicy {
    pub tired_uneasy: u32,
    pub tired_critical: u32,
    pub hunger_uneasy: u32,
    pub hunger_critical: u32,
    /// Ticks of tiredness removed by one tick of rest.
    pub recovery: u32,
    /// Ticks of tiredness removed by a coffee, at most once per `coffee_interval`.
    pub coffee: u32,
    pub coffee_interval: u32,
    /// Ticks of sleep that give one hit point back.
    pub healing: u32,
    /// Ticks an incapacitated character stays down before being able to stand again.
    pub down: u32,
}

/// How a played character spends the time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum Rest {
    Awake,
    Asleep,
    /// The player is not there: the character sleeps and eats on its own.
    Away,
}

impl Rest {
    pub(crate) fn code(self) -> i64 {
        match self {
            Rest::Awake => 0,
            Rest::Asleep => 1,
            Rest::Away => 2,
        }
    }

    fn from_code(code: i64) -> Option<Rest> {
        [Rest::Awake, Rest::Asleep, Rest::Away]
            .into_iter()
            .find(|rest| rest.code() == code)
    }
}

/// What a need does to the character: the levels themselves never leave the kernel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum NeedBand {
    Fine,
    Uneasy,
    Critical,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NeedsView {
    pub hunger: NeedBand,
    pub tiredness: NeedBand,
    pub rest: Rest,
    /// Nothing more to gain from this rest, neither vigour nor hit points: a sleeper wakes up.
    pub rested: bool,
    pub wounded: bool,
    pub gauges: Gauges,
}

/// What is left of each need, from 100 (nothing lacking) down to 0 (at the critical threshold).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gauges {
    pub health: u32,
    pub satiety: u32,
    pub vigour: u32,
}

/// Rounded up, so that only what is spent reads 0.
fn left(spent: u32, whole: u32) -> u32 {
    let whole = u64::from(whole.max(1));
    let kept = whole.saturating_sub(u64::from(spent));
    u32::try_from((kept * 100).div_ceil(whole)).unwrap_or(100)
}

#[derive(Clone, Copy, Debug, Serialize)]
struct Levels {
    tired: u32,
    hunger: u32,
    since: u64,
    rest: Rest,
    last_coffee: Option<u64>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub(crate) struct Needs {
    policy: Option<NeedsPolicy>,
    #[serde(serialize_with = "crate::market::as_pairs")]
    levels: BTreeMap<EntityId, Levels>,
}

impl Needs {
    pub(crate) fn is_unused(&self) -> bool {
        self.policy.is_none()
    }

    pub(crate) fn set_policy(&mut self, policy: Option<NeedsPolicy>) {
        self.policy = policy;
    }

    pub(crate) fn policy(&self) -> Option<&NeedsPolicy> {
        self.policy.as_ref()
    }

    /// `hp` is the number of hit points the character has left, `wounds` those it has lost.
    pub(crate) fn view(
        &self,
        character: EntityId,
        tick: u64,
        hp: u32,
        wounds: u32,
    ) -> Option<NeedsView> {
        let policy = self.policy.as_ref()?;
        let now = settled(self.levels.get(&character)?, policy, tick);
        Some(NeedsView {
            hunger: band(now.hunger, policy.hunger_uneasy, policy.hunger_critical),
            tiredness: band(now.tired, policy.tired_uneasy, policy.tired_critical),
            rest: now.rest,
            rested: now.tired == 0
                && (now.hunger >= policy.hunger_critical
                    || self.healed_by(character, tick) >= wounds),
            wounded: wounds > 0,
            gauges: Gauges {
                health: left(wounds, hp.saturating_add(wounds)),
                satiety: left(now.hunger, policy.hunger_critical),
                vigour: left(now.tired, policy.tired_critical),
            },
        })
    }

    /// Hit points given back by the rest that would end at `tick`: none on an empty stomach.
    pub(crate) fn healed_by(&self, character: EntityId, tick: u64) -> u32 {
        let (Some(policy), Some(levels)) = (self.policy.as_ref(), self.levels.get(&character))
        else {
            return 0;
        };
        if levels.rest == Rest::Awake
            || settled(levels, policy, tick).hunger >= policy.hunger_critical
        {
            return 0;
        }
        elapsed(levels, tick) / policy.healing.max(1)
    }

    /// The played characters whose player is there.
    pub(crate) fn present(&self) -> impl Iterator<Item = EntityId> + '_ {
        self.levels
            .iter()
            .filter(|(_, levels)| levels.rest != Rest::Away)
            .map(|(character, _)| *character)
    }

    pub(crate) fn follow(&mut self, fact: &Fact) {
        let Some(policy) = self.policy else {
            return;
        };
        let tick = fact.tick();
        let declared = match fact.payload() {
            FactPayload::CharacterControlAssigned { character, .. } => {
                self.levels.entry(*character).or_insert(Levels {
                    tired: 0,
                    hunger: 0,
                    since: tick,
                    rest: Rest::Away,
                    last_coffee: None,
                });
                return;
            }
            FactPayload::Declared(declared) => declared,
            _ => return,
        };
        let name = declared.fact.name.as_str();
        if ![REST_CHANGED, MEAL_EATEN, CANTEEN_MEAL].contains(&name) {
            return;
        }
        let Some(levels) = declared
            .fields
            .get("character")
            .and_then(|id| u64::try_from(*id).ok())
            .and_then(|id| self.levels.get_mut(&EntityId(id)))
        else {
            return;
        };
        *levels = settled(levels, &policy, tick);
        if name == REST_CHANGED {
            if let Some(rest) = declared
                .fields
                .get("rest")
                .and_then(|c| Rest::from_code(*c))
            {
                levels.rest = rest;
            }
        } else if declared.fields.get("coffee") != Some(&1) {
            levels.hunger = 0;
        } else if levels
            .last_coffee
            .is_none_or(|last| tick.saturating_sub(last) >= u64::from(policy.coffee_interval))
        {
            levels.tired = levels.tired.saturating_sub(policy.coffee);
            levels.last_coffee = Some(tick);
        }
    }
}

fn elapsed(levels: &Levels, tick: u64) -> u32 {
    u32::try_from(tick.saturating_sub(levels.since)).unwrap_or(u32::MAX)
}

/// The levels at `tick`. They stop at the critical threshold: a longer wait is not worse.
fn settled(levels: &Levels, policy: &NeedsPolicy, tick: u64) -> Levels {
    let elapsed = elapsed(levels, tick);
    let recovered = elapsed.saturating_mul(policy.recovery);
    let tired = match levels.rest {
        Rest::Awake => levels.tired.saturating_add(elapsed),
        Rest::Asleep | Rest::Away => levels.tired.saturating_sub(recovered),
    };
    let hunger = match levels.rest {
        Rest::Awake | Rest::Asleep => levels.hunger.saturating_add(elapsed),
        Rest::Away => levels.hunger.saturating_sub(recovered),
    };
    Levels {
        tired: tired.min(policy.tired_critical),
        hunger: hunger.min(policy.hunger_critical),
        since: tick.max(levels.since),
        ..*levels
    }
}

fn band(level: u32, uneasy: u32, critical: u32) -> NeedBand {
    if level >= critical {
        NeedBand::Critical
    } else if level >= uneasy {
        NeedBand::Uneasy
    } else {
        NeedBand::Fine
    }
}
