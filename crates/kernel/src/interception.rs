//! Pirates on the way of a vessel, the navy after a wanted character, and its patrols that stop a
//! vessel for the customs: when one closes in, what the encounter left behind, and how long the
//! damage lasts. The fight itself is played by the client, which sends the resulting state (docs/decisions/2026-12-17-roles-client-et-moteur.md).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use serde::Serialize;

use crate::fact::{EntityId, Fact, FactPayload};
use crate::flight;
use crate::market::ComponentFact;
use crate::quest::{Hunt, declared};
use crate::rng;
use crate::rule::{DeclaredFact, TypeRef};

/// The draw of a watched vessel: with an attacker and a deadline when pirates close in.
pub(crate) const DRAWN: &str = "vessel.interception.drawn";
/// How an encounter ended, and the systems it damaged.
pub(crate) const ENDED: &str = "vessel.interception.ended";
/// What the State in control of the place owed for a repelled attacker, and what it paid.
pub(crate) const BOUNTY: &str = "vessel.interception.bounty.settled";
/// Someone aboard hurt by the hits the vessel took.
pub(crate) const WOUNDED: &str = "vessel.interception.crew.wounded";
/// What a wanted character aboard owed the State whose navy stopped the vessel, and paid.
pub(crate) const BAIL: &str = "vessel.interception.bail.settled";
/// The transponder of a vessel switched on or off.
pub(crate) const TRANSPONDER: &str = "vessel.transponder.set";
pub(crate) const RADAR: &str = "vessel.radar.set";
/// A mute vessel did not name itself in the time its summons left.
pub(crate) const FINED: &str = "vessel.transponder.fined";
/// The pirates that come to a vessel are in range of it.
const CONTACT: &str = "vessel.interception.contact";
/// A torpedo leaves the vessel for good.
pub(crate) const TORPEDO: &str = "vessel.torpedo.launched";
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
    pub fittings: FittingProperties,
    /// What is left of the danger once a vessel hides.
    pub discretion: Discretion,
    /// From the departure or the emergence to the first pass of the pirates, then from one pass
    /// to the next.
    pub delay: u32,
    /// The passes that share the danger of a departure; an arrival has only one.
    pub passes: u32,
    /// Chance that pirates on their way lose a vessel that shows nothing any more when they come
    /// in range, out of a thousand.
    pub loses_track: u32,
    /// From the detection of the attacker, far away, to its first possible shot.
    pub approach: u32,
    /// Left to a vessel that joined pirates unrecognised before they open fire.
    pub surprise: u32,
    /// Chance that pirates who saw a vessel come to them leave, out of a thousand.
    pub flees: u32,
    /// What a vessel must hold out for to escape, once the attacker is in range.
    pub duration: u32,
    /// Left to the client to answer once the encounter is over.
    pub grace: u32,
    /// Flown between the end of an encounter met on the way to a hunt and the arrival.
    pub onward: u32,
    /// From one encounter of a vessel to the next watch over it.
    pub respite: u32,
    /// What the crew takes to repair the damage.
    pub repair: u32,
    /// Paid by the State in control of the place for a repelled attacker, in thousandths of a
    /// credit.
    pub bounty: i64,
    /// Chance of a wound for each person aboard and each damaged system, out of a thousand.
    pub wounded: u32,
    /// The navies after the wanted characters; `None`: no State pursues in space.
    pub navy: Option<NavyPolicy>,
}

/// What is left of the danger for a vessel that switches something off, in percent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Discretion {
    pub engines: u32,
    pub transponder: u32,
    pub radar: u32,
}

/// How the navy of a State looks for the characters it wants and for the mute vessels, around the
/// places it controls.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NavyPolicy {
    /// The vessels of the navy of each State.
    #[serde(serialize_with = "crate::market::as_pairs")]
    pub fleets: BTreeMap<EntityId, Vec<EntityId>>,
    /// Chance to find a vessel whose transponder names it, out of a thousand.
    pub seen: u32,
    /// The same for a mute vessel, which is only an echo.
    pub silent: u32,
    /// From the hail to the first shot, in ticks.
    pub warning: u32,
    /// Left to a mute vessel to switch its transponder on again, in ticks.
    pub answer: u32,
    /// What its commander owes past that, in thousandths of a credit.
    pub fine: i64,
    /// From one encounter with a navy to the next watch over the vessel.
    pub respite: u32,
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
    pub fittings: Fittings,
    /// Its engines burn.
    pub thrusting: bool,
}

/// What the parts of a vessel change to an encounter, in percent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fittings {
    /// Taken off the blows the hull and the people aboard receive.
    pub armor: u32,
    /// Added to the blows of its cannon.
    pub cannon: u32,
    /// Added to the rate of fire of its cannon.
    pub cannon_rate: u32,
    /// Attacks it sees coming early enough to avoid them.
    pub detection: u32,
    /// Taken off what it must hold out for to escape.
    pub evasion: u32,
    /// Not a percentage: the torpedoes left aboard.
    pub torpedoes: u32,
}

/// The properties of the catalogue the fittings are read from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FittingProperties {
    pub armor: String,
    pub cannon: String,
    pub cannon_rate: String,
    pub detection: String,
    pub evasion: String,
    pub torpedoes: String,
}

/// What is left of `whole` once `percent` of it is taken off.
fn less(whole: u64, percent: u32) -> u64 {
    whole * u64::from(100 - percent.min(100)) / 100
}

/// The surroundings of a place, as pirates see them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Territory {
    /// Chance of an encounter on each departure and each arrival, out of a thousand.
    pub chance: u32,
    /// The bands seated there: they hunt around it and spare their own.
    pub bands: Vec<EntityId>,
    /// The State in control of the place, which pays the bounties; nobody pays without one.
    pub state: Option<EntityId>,
}

/// The draw a watched vessel awaits, and the place it leaves or reaches.
#[derive(Clone, Copy, Debug, Serialize)]
struct Watch {
    tick: u64,
    place: EntityId,
    /// Whether the pirates may attack it.
    pirates: bool,
    /// The band someone aboard hunts there: it attacks for sure.
    #[serde(skip_serializing_if = "Option::is_none")]
    hunted: Option<EntityId>,
    /// The State whose navy looks for someone aboard.
    navy: Option<EntityId>,
    /// The pirates the vessel has just joined.
    #[serde(skip_serializing_if = "Option::is_none")]
    joined: Option<EntityId>,
    /// The State whose navy summons mute vessels there.
    #[serde(skip_serializing_if = "Option::is_none")]
    patrolled: Option<EntityId>,
    /// It has just come out of a jump: a patrol may stop it for the customs.
    #[serde(skip_serializing_if = "core::ops::Not::not")]
    arriving: bool,
    /// The tick of the chances all the passes are measured against.
    since: u64,
    /// The passes that share the danger, and those behind.
    passes: u32,
    passed: u32,
    exposed: Shown,
}

/// What a vessel has shown over the passes behind, in thousandths of a chance times percents.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
struct Shown {
    to_pirates: u64,
    to_navy: u64,
}

/// The order of a navy to a mute vessel: to name itself before `until`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Summons {
    pub(crate) state: EntityId,
    pub(crate) until: u64,
    /// What it owed for not doing so, and paid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) fined: Option<(i64, i64)>,
}

/// A vessel within reach of pirates or of a navy.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Exposure {
    pub vessel: EntityId,
    /// Unknown for a departure, which does not name the place it leaves.
    pub place: Option<EntityId>,
    /// Whether it enters the surroundings of the place; else it only showed itself there.
    pub enters: bool,
    /// Whether it leaves the place: the danger then lasts for several passes.
    pub leaves: bool,
}

/// How an encounter ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Outcome {
    /// The gunner drove the attacker off.
    Repelled,
    /// The vessel held out until help was too near for the attacker.
    Escaped,
    /// The crew gave up, with its cargo if it had any.
    Surrendered,
    /// The vessel was disabled, then looted.
    Defeated,
    /// The pirates the vessel came to left before any shot.
    Fled,
    /// The pirates that came to the vessel lost track of it.
    Lost,
}

impl Outcome {
    /// An outcome a client may report: the engine alone writes that pirates fled or lost track.
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "repelled" => Self::Repelled,
            "escaped" => Self::Escaped,
            "surrendered" => Self::Surrendered,
            "defeated" => Self::Defeated,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Repelled => "repelled",
            Self::Escaped => "escaped",
            Self::Surrendered => "surrendered",
            Self::Defeated => "defeated",
            Self::Fled => "fled",
            Self::Lost => "lost",
        }
    }

    pub(crate) fn from_code(code: i64) -> Option<Self> {
        [
            Self::Repelled,
            Self::Escaped,
            Self::Surrendered,
            Self::Defeated,
            Self::Fled,
            Self::Lost,
        ]
        .into_iter()
        .find(|outcome| outcome.code() as i64 == code)
    }

    fn code(self) -> u64 {
        match self {
            Self::Repelled => 1,
            Self::Escaped => 2,
            Self::Surrendered => 3,
            Self::Defeated => 4,
            Self::Fled => 5,
            Self::Lost => 6,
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

    /// The number of damaged systems.
    fn count(self) -> u32 {
        [self.propulsion, self.turret, self.radar]
            .into_iter()
            .map(u32::from)
            .sum()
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
    /// The place the vessel was leaving or reaching.
    pub place: EntityId,
    pub since: u64,
    /// The tick at which the vessel has escaped.
    pub until: u64,
    /// The State whose navy stops the vessel; `None` for pirates.
    pub navy: Option<EntityId>,
    /// When the pirates the vessel came to open fire; `None` for those that came to it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fires: Option<u64>,
    /// The attacker has come in range.
    pub reached: bool,
    /// The navy only wants to inspect the cargo.
    #[serde(skip_serializing_if = "core::ops::Not::not")]
    pub customs: bool,
}

/// What the people aboard a vessel know of its encounter and of its damage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterceptionView {
    /// The transponder is off.
    pub mute: bool,
    /// The radar only listens.
    pub passive: bool,
    /// What the vessel shows of itself, in percent.
    pub signature: u32,
    /// The State whose navy wants the transponder on again, and the tick it fines the commander.
    pub summons: Option<(String, u64)>,
    /// The State that fined the commander, what was due and paid.
    pub fined: Option<(String, i64, i64)>,
    /// The station the vessel holds near keeps it out.
    pub kept_out: bool,
    pub encounter: Option<Encounter>,
    /// The tick the attacker, seen from far away, comes in range.
    pub contact: Option<u64>,
    /// Class designation and registration of the attacker.
    pub attacker: Option<(String, String)>,
    /// For a navy: the State it serves and the tick of its first shot.
    pub navy: Option<(String, u64)>,
    /// The damage not repaired yet, with the tick it will be.
    pub damage: Option<(Damage, u64)>,
    pub fittings: Fittings,
    pub aftermath: Option<AftermathView>,
    pub inspection: Option<InspectionView>,
}

/// What the customs found aboard, as the character who asks knows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InspectionView {
    pub tick: u64,
    /// The State whose customs came aboard.
    pub state: String,
    /// The containers seized.
    pub seized: i64,
    /// What the character owed for them, and paid.
    pub fine: Option<(i64, i64)>,
    /// Until when the ports of that State are closed to the character.
    pub closed_until: Option<u64>,
}

/// What the last encounter of a vessel cost and brought.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Aftermath {
    pub(crate) ended: u64,
    pub(crate) outcome: Outcome,
    pub(crate) bounty: Option<Bounty>,
    pub(crate) wounded: Vec<EntityId>,
    /// The quantity taken of each good.
    #[serde(serialize_with = "crate::market::as_pairs")]
    pub(crate) lost: BTreeMap<i64, i64>,
    /// The State whose navy stopped the vessel; `None` for pirates.
    pub(crate) navy: Option<EntityId>,
    #[serde(skip_serializing_if = "core::ops::Not::not")]
    pub(crate) customs: bool,
    /// What each wanted character aboard owed that State, and paid.
    #[serde(serialize_with = "crate::market::as_pairs")]
    pub(crate) bails: BTreeMap<EntityId, (i64, i64)>,
}

impl Aftermath {
    fn new(ended: u64, outcome: Outcome, open: Option<&Encounter>) -> Self {
        Self {
            ended,
            outcome,
            bounty: None,
            wounded: Vec::new(),
            lost: BTreeMap::new(),
            navy: open.and_then(|open| open.navy),
            customs: open.is_some_and(|open| open.customs),
            bails: BTreeMap::new(),
        }
    }
}

/// A bounty owed by a State, or a bail owed to it; `paid` is lower when the purse ran short.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Bounty {
    pub(crate) state: EntityId,
    pub(crate) due: i64,
    pub(crate) paid: i64,
}

/// The aftermath as the people aboard know it, with names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AftermathView {
    pub ended: u64,
    pub outcome: Outcome,
    /// The State that pays, what it owed and what it paid.
    pub bounty: Option<(String, i64, i64)>,
    pub wounded: Vec<String>,
    /// Whether the character who asks is among the wounded.
    pub self_wounded: bool,
    /// The quantity taken of each good.
    pub lost: Vec<(i64, i64)>,
    /// The State whose navy stopped the vessel.
    pub navy: Option<String>,
    /// It only wanted to inspect the cargo.
    pub customs: bool,
    /// What the character who asks owed that State, and paid.
    pub bail: Option<(i64, i64)>,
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
    /// The last encounter that ended, by vessel.
    #[serde(serialize_with = "crate::market::as_pairs")]
    aftermaths: BTreeMap<EntityId, Aftermath>,
    /// The tick each vessel last repelled each band.
    #[serde(serialize_with = "crate::market::as_pairs")]
    repelled: BTreeMap<(EntityId, EntityId), u64>,
    /// The tick of the last encounter of each vessel with a navy.
    #[serde(serialize_with = "crate::market::as_pairs")]
    stopped: BTreeMap<EntityId, u64>,
    /// The place whose surroundings each vessel with a player aboard is in.
    #[serde(serialize_with = "crate::market::as_pairs")]
    near: BTreeMap<EntityId, EntityId>,
    /// The vessels whose transponder is off.
    silent: BTreeSet<EntityId>,
    /// The vessels whose radar only listens.
    passive: BTreeSet<EntityId>,
    /// The last summons of each mute vessel, kept once it is fined.
    #[serde(serialize_with = "crate::market::as_pairs")]
    summons: BTreeMap<EntityId, Summons>,
}

/// What the world owes the encounters at a tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InterceptionDue {
    Draw {
        tick: u64,
        vessel: EntityId,
    },
    /// The pirates come in range, or lose track.
    Contact {
        tick: u64,
        vessel: EntityId,
    },
    /// A mute vessel did not obey the navy.
    Disobeyed {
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
            Self::Draw { tick, .. }
            | Self::Contact { tick, .. }
            | Self::Disobeyed { tick, .. }
            | Self::Unanswered { tick, .. } => tick,
        }
    }
}

impl Interceptions {
    const FACTS: [&'static str; 10] = [
        DRAWN,
        CONTACT,
        ENDED,
        BOUNTY,
        WOUNDED,
        BAIL,
        TRANSPONDER,
        RADAR,
        FINED,
        TORPEDO,
    ];

    pub(crate) fn is_unused(&self) -> bool {
        self.policy.is_none() && self.silent.is_empty()
    }

    pub(crate) fn set_policy(&mut self, policy: Option<InterceptionPolicy>) {
        self.policy = policy;
    }

    /// Where the fittings are read from; nothing without pirates.
    pub(crate) fn fitting_properties(&self) -> Option<&FittingProperties> {
        self.policy.as_ref().map(|policy| &policy.fittings)
    }

    pub fn fact_types() -> [TypeRef; 10] {
        Self::FACTS.map(|name| TypeRef {
            name: name.into(),
            version: VERSION,
        })
    }

    pub(crate) fn is_component_type(fact: &TypeRef) -> bool {
        Self::FACTS.contains(&fact.name.as_str())
    }

    pub(crate) fn encounter(&self, vessel: EntityId) -> Option<Encounter> {
        self.open.get(&vessel).copied()
    }

    /// The damage of a vessel at `tick`, with the tick its crew will have repaired it.
    pub(crate) fn damage(&self, vessel: EntityId, tick: u64) -> Option<(Damage, u64)> {
        let repair = self.repairs.get(&vessel)?;
        (tick < repair.done).then_some((repair.damage, repair.done))
    }

    /// The aftermath of the last encounter of a vessel, known as long as the repairs take.
    pub(crate) fn aftermath(&self, vessel: EntityId, tick: u64) -> Option<&Aftermath> {
        let kept = u64::from(self.policy.as_ref()?.repair);
        self.aftermaths
            .get(&vessel)
            .filter(|aftermath| tick < aftermath.ended + kept)
    }

    /// Whether the transponder of a vessel is off.
    pub(crate) fn is_silent(&self, vessel: EntityId) -> bool {
        self.silent.contains(&vessel)
    }

    /// Whether the radar of a vessel only listens.
    pub(crate) fn is_passive(&self, vessel: EntityId) -> bool {
        self.passive.contains(&vessel)
    }

    /// Whether the radar of a vessel sends: neither switched off nor out of order.
    fn radar_sends(&self, vessel: EntityId, tick: u64) -> bool {
        let damaged = matches!(self.damage(vessel, tick), Some((damage, _)) if damage.radar);
        !damaged && !self.is_passive(vessel)
    }

    /// What a vessel shows of itself, in percent: each thing switched off leaves its share.
    pub(crate) fn signature(&self, vessel: EntityId, thrusting: bool, tick: u64) -> u32 {
        let Some(policy) = &self.policy else {
            return 100;
        };
        let left = policy.discretion;
        [
            (thrusting, left.engines),
            (!self.is_silent(vessel), left.transponder),
            (self.radar_sends(vessel, tick), left.radar),
        ]
        .into_iter()
        .filter(|(shows, _)| !shows)
        .fold(100, |shown, (_, left)| shown * left / 100)
    }

    /// Whether a vessel sends nothing any more: neither its transponder nor its radar.
    pub(crate) fn is_quiet(&self, vessel: EntityId, tick: u64) -> bool {
        self.is_silent(vessel) && !self.radar_sends(vessel, tick)
    }

    /// The last summons of a vessel, told once fined as long as an aftermath.
    pub(crate) fn summons(&self, vessel: EntityId, tick: u64) -> Option<Summons> {
        let kept = u64::from(self.policy.as_ref()?.repair);
        self.summons
            .get(&vessel)
            .filter(|summons| summons.fined.is_none() || tick < summons.until + kept)
            .copied()
    }

    /// What the commander of a vessel that stays mute owes, and to which State.
    pub(crate) fn fine_due(&self, vessel: EntityId) -> Option<(EntityId, i64)> {
        let fine = self.policy.as_ref()?.navy.as_ref()?.fine;
        Some((self.summons.get(&vessel)?.state, fine))
    }

    /// What the people aboard know of their encounter: pirates send nothing, so that a vessel
    /// whose radar does not send only learns of them once they are in range.
    pub(crate) fn known_encounter(&self, vessel: EntityId, tick: u64) -> Option<Encounter> {
        self.encounter(vessel).filter(|open| {
            open.navy.is_some() || tick >= self.contact(open) || self.radar_sends(vessel, tick)
        })
    }

    /// Whether `station` keeps a vessel out: every place under a State does, when the vessel is
    /// mute or while the navy of that State is after it.
    pub(crate) fn turns_away(&self, vessel: EntityId, station: EntityId) -> bool {
        let Some(state) = self.state_of(station) else {
            return false;
        };
        let hunted = self.watched.get(&vessel).and_then(|watch| watch.navy);
        let stopped = self.open.get(&vessel).and_then(|open| open.navy);
        self.is_silent(vessel) || hunted == Some(state) || stopped == Some(state)
    }

    /// The State in control of a place.
    pub(crate) fn state_of(&self, place: EntityId) -> Option<EntityId> {
        self.policy.as_ref()?.territories.get(&place)?.state
    }

    /// The State of the place a watched vessel is near.
    pub(crate) fn watched_state(&self, vessel: EntityId) -> Option<EntityId> {
        self.watched.get(&vessel)?.navy
    }

    pub(crate) fn has_navy(&self, state: EntityId) -> bool {
        let navy = self.policy.as_ref().and_then(|policy| policy.navy.as_ref());
        navy.is_some_and(|navy| navy.fleets.contains_key(&state))
    }

    /// Whether the vessel is still out of range of the one that comes to it: it may jump away.
    pub(crate) fn may_jump(&self, vessel: EntityId, tick: u64) -> bool {
        self.encounter(vessel)
            .is_none_or(|open| tick < self.contact(&open))
    }

    /// The State whose patrols may stop a vessel for the customs: that of the place where it has
    /// just come out of its jump.
    pub(crate) fn patrolled_arrival(&self, vessel: EntityId) -> Option<EntityId> {
        let watch = self.watched.get(&vessel).filter(|watch| watch.arriving)?;
        watch.patrolled
    }

    /// The band of a vessel that may attack.
    pub(crate) fn band_of(&self, vessel: EntityId) -> Option<EntityId> {
        let mut attackers = self.policy.as_ref()?.attackers.iter();
        Some(attackers.find(|known| known.vessel == vessel)?.band)
    }

    /// The pirates `vessel` has just joined, who saw it come.
    pub(crate) fn alarmed_by(&self, vessel: EntityId) -> Option<EntityId> {
        let joined = self.watched.get(&vessel)?.joined?;
        (!self.is_silent(vessel)).then_some(joined)
    }

    /// When the attacker of an encounter comes in range: at once when the vessel came to it.
    pub(crate) fn contact(&self, open: &Encounter) -> u64 {
        if open.fires.is_some() {
            return open.since;
        }
        let approach = self.policy.as_ref().map_or(0, |policy| policy.approach);
        (open.since + u64::from(approach)).min(open.until)
    }

    /// What a navy leaves between its arrival in range and its first shot.
    pub(crate) fn warning(&self) -> u64 {
        let navy = self.policy.as_ref().and_then(|policy| policy.navy.as_ref());
        navy.map_or(0, |navy| navy.warning.into())
    }

    pub(crate) fn transponder_set(vessel: EntityId, on: bool) -> DeclaredFact {
        declared(TRANSPONDER, [("vessel_id", vessel.0), ("on", on.into())])
    }

    pub(crate) fn radar_set(vessel: EntityId, on: bool) -> DeclaredFact {
        declared(RADAR, [("vessel_id", vessel.0), ("on", on.into())])
    }

    /// The end of a summons: what the commander owed the State, and paid; nobody owes anything
    /// for a vessel without a commander.
    pub(crate) fn fined(
        vessel: EntityId,
        commander: Option<EntityId>,
        fine: Bounty,
    ) -> DeclaredFact {
        let mut fields = Vec::from([
            ("vessel_id", vessel.0),
            ("organization", fine.state.0),
            ("due", fine.due.unsigned_abs()),
            ("paid", fine.paid.unsigned_abs()),
        ]);
        fields.extend(commander.map(|commander| ("character", commander.0)));
        declared(FINED, fields)
    }

    /// The pirates come in range of the vessel, unless it hid from them in time: they may then
    /// have lost it.
    pub(crate) fn met(
        &self,
        seed: u64,
        vessel: EntityId,
        thrusting: bool,
        tick: u64,
    ) -> DeclaredFact {
        let hidden = !thrusting && self.is_quiet(vessel, tick);
        let chance = self.policy.as_ref().map_or(0, |policy| policy.loses_track);
        if hidden && happens(seed, vessel, tick, chance) {
            return Self::ended(vessel, Outcome::Lost, Damage::default());
        }
        declared(CONTACT, [("vessel_id", vessel.0)])
    }

    pub(crate) fn torpedo_launched(vessel: EntityId) -> DeclaredFact {
        declared(TORPEDO, [("vessel_id", vessel.0)])
    }

    /// The vessel a launch takes a torpedo from, and the property that counts them.
    pub(crate) fn torpedo_spent(&self, fact: &Fact) -> Option<(EntityId, &str)> {
        let FactPayload::Declared(declared) = fact.payload() else {
            return None;
        };
        if declared.fact.name != TORPEDO {
            return None;
        }
        Some((
            entity(declared, "vessel_id")?,
            &self.fitting_properties()?.torpedoes,
        ))
    }

    pub(crate) fn bail_settled(
        vessel: EntityId,
        character: EntityId,
        bail: Bounty,
    ) -> DeclaredFact {
        declared(
            BAIL,
            [
                ("vessel_id", vessel.0),
                ("character", character.0),
                ("organization", bail.state.0),
                ("due", bail.due.unsigned_abs()),
                ("paid", bail.paid.unsigned_abs()),
            ],
        )
    }

    /// Who pays a bounty for the attacker of a vessel, and how much: one bounty for a band the
    /// vessel meets again before it has rested.
    pub(crate) fn bounty(&self, vessel: EntityId, tick: u64) -> Option<(EntityId, i64)> {
        let policy = self.policy.as_ref()?;
        let place = self
            .open
            .get(&vessel)
            .filter(|open| open.navy.is_none())?
            .place;
        let state = policy.territories.get(&place)?.state?;
        let band = self.meeting(vessel)?.band;
        let paid = self
            .repelled
            .get(&(vessel, band))
            .is_some_and(|last| tick.saturating_sub(*last) < u64::from(policy.respite));
        if paid {
            return None;
        }
        (policy.bounty > 0).then_some((state, policy.bounty))
    }

    pub(crate) fn bounty_settled(
        vessel: EntityId,
        character: EntityId,
        bounty: Bounty,
    ) -> DeclaredFact {
        declared(
            BOUNTY,
            [
                ("vessel_id", vessel.0),
                ("character", character.0),
                ("organization", bounty.state.0),
                ("due", bounty.due.unsigned_abs()),
                ("paid", bounty.paid.unsigned_abs()),
            ],
        )
    }

    /// The wound of a person aboard, when the damaged systems hurt them.
    pub(crate) fn wound(
        &self,
        seed: u64,
        vessel: EntityId,
        person: EntityId,
        tick: u64,
        damage: Damage,
        armor: u32,
    ) -> Option<DeclaredFact> {
        let chance = self.policy.as_ref()?.wounded.saturating_mul(damage.count());
        let chance = less(chance.into(), armor);
        let key = rng::DrawKey {
            seed,
            entity: person,
            context: rng::Context::new(rng::ContextKind::Region, vessel.0).ok()?,
            local_tick: tick,
            draw_type: rng::DrawType::Wound,
        };
        (rng::bounded(&key, 0, 1000).ok()? < chance).then(|| {
            declared(
                WOUNDED,
                [
                    ("vessel_id", vessel.0),
                    ("character", person.0),
                    ("hp_loss", 1),
                ],
            )
        })
    }

    /// Goods destroyed aboard a vessel that has just been looted went with the attacker.
    pub(crate) fn follow_loss(&mut self, vessel: EntityId, good: i64, quantity: i64, tick: u64) {
        if let Some(aftermath) = self.aftermaths.get_mut(&vessel)
            && aftermath.ended == tick
            && aftermath.outcome.is_looted()
        {
            *aftermath.lost.entry(good).or_default() += quantity;
        }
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
        let contacts = self
            .open
            .iter()
            .filter(|(_, open)| !open.reached && open.navy.is_none() && open.fires.is_none())
            .map(|(vessel, open)| InterceptionDue::Contact {
                tick: self.contact(open),
                vessel: *vessel,
            });
        let disobeyed = self
            .summons
            .iter()
            .filter(|(_, summons)| summons.fined.is_none())
            .map(|(vessel, summons)| InterceptionDue::Disobeyed {
                tick: summons.until,
                vessel: *vessel,
            });
        draws
            .chain(contacts)
            .chain(disobeyed)
            .chain(unanswered)
            .min_by_key(|due| due.tick())
            .filter(|due| due.tick() <= tick)
    }

    /// The draw of a watched vessel; one that no player is aboard any more meets nobody. The navy
    /// comes first: for someone aboard it still wants, else for a mute vessel it finds, which it
    /// summons. Pirates the vessel joined are taken by surprise when its transponder was off; else
    /// they fight at once, or leave when they can (`may_flee`). A patrol then has `customs` chances out of
    /// a thousand to stop it for its cargo. Without any of them, the next pass follows, if there is
    /// one.
    pub(crate) fn draw(
        &self,
        seed: u64,
        prey: Prey,
        tick: u64,
        (played, wanted): (bool, bool),
        may_flee: bool,
        customs: u32,
    ) -> Option<ComponentFact> {
        let vessel = prey.vessel;
        let policy = self.policy.as_ref()?;
        let watch = self.watched.get(&vessel)?;
        let patrol = watch
            .navy
            .filter(|_| played && wanted)
            .and_then(|state| Some((self.patrol(seed, prey, state, tick)?, state)));
        let mut fields = Vec::from([("vessel_id", vessel.0)]);
        let held = less(policy.duration.into(), prey.fittings.evasion).max(1);
        let contact = tick + u64::from(policy.approach);
        let shown = self.shown(policy, watch, prey, tick);
        if let Some((attacker, state)) = patrol {
            fields.push(("attacker", attacker.0));
            fields.push(("until", contact + self.warning() + held));
            fields.push(("authority", state.0));
        } else if let Some(pirates) = watch.joined.filter(|_| played) {
            if may_flee && happens(seed, vessel, tick, policy.flees) {
                fields.push(("fled", pirates.0));
            } else {
                let unseen = self.is_silent(vessel);
                let fires = tick + if unseen { policy.surprise.into() } else { 0 };
                fields.push(("attacker", pirates.0));
                fields.push(("fires", fires));
                fields.push(("until", fires + held));
            }
        } else if let Some((state, answer)) = played
            .then(|| self.summoner(seed, watch, vessel, shown))
            .flatten()
        {
            fields.push(("authority", state.0));
            fields.push(("answer_by", tick + answer));
        } else if let Some((attacker, state)) = played
            .then(|| self.customs_patrol(seed, watch, prey, tick, customs))
            .flatten()
        {
            fields.push(("attacker", attacker.0));
            fields.push(("until", contact + self.warning() + held));
            fields.push(("authority", state.0));
            fields.push(("customs", 1));
        } else if let Some(attacker) = played
            .then(|| {
                watch
                    .hunted
                    .and_then(|band| Self::quarry(policy, seed, prey, band, tick))
                    .or_else(|| Self::attacker(policy, seed, prey, watch, shown))
            })
            .flatten()
        {
            fields.push(("attacker", attacker.0));
            fields.push(("until", contact + held));
        } else if played
            && watch.passed + 1 < watch.passes
            && (watch.pirates || watch.patrolled.is_some())
        {
            fields.push(("next", tick + u64::from(policy.delay)));
            fields.push(("shown_to_pirates", shown.to_pirates));
            fields.push(("shown_to_navy", shown.to_navy));
        }
        Some(ComponentFact {
            tick,
            cause: alloc::format!("vessel:{}:watched", vessel.0),
            fact: declared(DRAWN, fields),
        })
    }

    /// What a vessel has shown once this pass is over.
    fn shown(&self, policy: &InterceptionPolicy, watch: &Watch, prey: Prey, tick: u64) -> Shown {
        let Prey {
            vessel, fittings, ..
        } = prey;
        let chance = policy.territories.get(&watch.place).map_or(0, |at| {
            let share = prey.class.and_then(|class| policy.prey.get(class));
            u64::from(at.chance) * u64::from(*share.unwrap_or(&100)) / 100
        });
        let signature = u64::from(self.signature(vessel, prey.thrusting, tick));
        let silent = policy.navy.as_ref().map_or(0, |navy| navy.silent);
        let mute = u64::from(self.is_silent(vessel));
        Shown {
            to_pirates: watch.exposed.to_pirates + less(chance, fittings.detection) * signature,
            to_navy: watch.exposed.to_navy + less(silent.into(), fittings.detection) * mute * 100,
        }
    }

    /// The State whose navy has found a mute vessel, and the ticks it leaves it to name itself.
    fn summoner(
        &self,
        seed: u64,
        watch: &Watch,
        vessel: EntityId,
        shown: Shown,
    ) -> Option<(EntityId, u64)> {
        let state = watch.patrolled.filter(|_| self.is_silent(vessel))?;
        let answer = self.policy.as_ref()?.navy.as_ref()?.answer;
        let key = key(seed, vessel, state, watch.since)?;
        let drawn = rng::bounded(&key, 0, 1000).ok()?;
        (shown.to_navy > drawn * whole(watch)).then_some((state, answer.into()))
    }

    /// The vessel of the navy of `state` that finds the vessel: nearly always when its transponder
    /// names it, seldom when it is mute and the navy only has its echo.
    fn patrol(&self, seed: u64, prey: Prey, state: EntityId, tick: u64) -> Option<EntityId> {
        let navy = self.policy.as_ref()?.navy.as_ref()?;
        let fleet = Self::fleet(navy, state, prey.vessel)?;
        let chance = if self.is_silent(prey.vessel) {
            less(navy.silent.into(), prey.fittings.detection)
        } else {
            navy.seen.into()
        };
        let key = key(seed, prey.vessel, state, tick)?;
        let drawn = rng::bounded(&key, 0, u64::try_from(fleet.len()).ok()? * 1000).ok()?;
        if drawn % 1000 >= chance {
            return None;
        }
        fleet.get(usize::try_from(drawn / 1000).ok()?).copied()
    }

    /// The vessels of the navy of `state`, apart from the one it looks for.
    fn fleet(navy: &NavyPolicy, state: EntityId, sought: EntityId) -> Option<Vec<EntityId>> {
        let fleet = navy.fleets.get(&state)?.iter().copied();
        Some(fleet.filter(|vessel| *vessel != sought).collect())
    }

    /// The patrol that stops a vessel out of its jump for the customs of its State: the less the
    /// vessel shows, the more often it goes by. A mute one is summoned instead.
    fn customs_patrol(
        &self,
        seed: u64,
        watch: &Watch,
        prey: Prey,
        tick: u64,
        chance: u32,
    ) -> Option<(EntityId, EntityId)> {
        let state = watch.patrolled.filter(|_| watch.arriving)?;
        if self.is_silent(prey.vessel) {
            return None;
        }
        let fleet = Self::fleet(self.policy.as_ref()?.navy.as_ref()?, state, prey.vessel)?;
        let key = rng::DrawKey {
            draw_type: rng::DrawType::Customs,
            ..key(seed, prey.vessel, state, tick)?
        };
        let drawn = rng::bounded(&key, 0, u64::try_from(fleet.len()).ok()? * 1000).ok()?;
        let signature = u64::from(self.signature(prey.vessel, prey.thrusting, tick));
        if less(chance.into(), prey.fittings.detection) * signature <= drawn % 1000 * 100 {
            return None;
        }
        let patrol = fleet.get(usize::try_from(drawn / 1000).ok()?).copied()?;
        Some((patrol, state))
    }

    /// The vessel of the hunted band that its hunter meets.
    fn quarry(
        policy: &InterceptionPolicy,
        seed: u64,
        prey: Prey,
        band: EntityId,
        tick: u64,
    ) -> Option<EntityId> {
        let known = policy.attackers.iter();
        let vessels: Vec<EntityId> = known
            .filter(|known| known.band == band && known.vessel != prey.vessel)
            .map(|known| known.vessel)
            .collect();
        let key = key(seed, prey.vessel, prey.vessel, tick)?;
        let count = u64::try_from(vessels.len())
            .ok()
            .filter(|count| *count > 0)?;
        let rank = rng::bounded(&key, 0, count).ok()?;
        vessels.get(usize::try_from(rank).ok()?).copied()
    }

    /// What the State in control of `station` can ask to hunt: any band, around another place it
    /// controls, or around the station itself when it has no other; nothing without a State.
    /// `served`: the places a vessel can reach.
    pub(crate) fn hunting_grounds(&self, station: EntityId, served: &[EntityId]) -> Vec<Hunt> {
        let (Some(policy), Some(state)) = (self.policy.as_ref(), self.state_of(station)) else {
            return Vec::new();
        };
        let mut places: Vec<EntityId> = served
            .iter()
            .copied()
            .filter(|place| *place != station && self.state_of(*place) == Some(state))
            .collect();
        if places.is_empty() {
            places.push(station);
        }
        let bands: BTreeSet<EntityId> = policy.attackers.iter().map(|known| known.band).collect();
        places
            .into_iter()
            .flat_map(|place| bands.iter().map(move |band| Hunt { place, band: *band }))
            .collect()
    }

    /// The band and the place of the pirate `vessel` is meeting.
    pub(crate) fn meeting(&self, vessel: EntityId) -> Option<Hunt> {
        let open = self.open.get(&vessel).filter(|open| open.navy.is_none())?;
        Some(Hunt {
            place: open.place,
            band: self.band_of(open.attacker)?,
        })
    }

    /// The bands seated at the place hunt around it; every band does where none is seated or
    /// where those seated have no vessel for it.
    fn attacker(
        policy: &InterceptionPolicy,
        seed: u64,
        prey: Prey,
        watch: &Watch,
        shown: Shown,
    ) -> Option<EntityId> {
        let Prey { vessel, owner, .. } = prey;
        let territory = policy
            .territories
            .get(&watch.place)
            .filter(|_| watch.pirates)?;
        if owner.is_some_and(|owner| territory.bands.contains(&owner)) {
            return None;
        }
        let (local, roaming): (Vec<&Attacker>, Vec<&Attacker>) = policy
            .attackers
            .iter()
            .filter(|attacker| attacker.vessel != vessel && Some(attacker.band) != owner)
            .partition(|attacker| territory.bands.contains(&attacker.band));
        let hunters = if local.is_empty() { roaming } else { local };
        let key = key(seed, vessel, vessel, watch.since)?;
        let count = u64::try_from(hunters.len()).ok()?;
        // One draw for both: the thousandth of the chance, then the rank of the attacker.
        let drawn = rng::bounded(&key, 0, count * 1000).ok()?;
        if shown.to_pirates <= drawn % 1000 * whole(watch) {
            return None;
        }
        hunters
            .get(usize::try_from(drawn / 1000).ok()?)
            .map(|attacker| attacker.vessel)
    }

    /// The end of an encounter.
    pub(crate) fn ended(vessel: EntityId, outcome: Outcome, damage: Damage) -> DeclaredFact {
        declared(
            ENDED,
            [
                ("vessel_id", vessel.0),
                ("outcome", outcome.code()),
                ("propulsion", damage.propulsion.into()),
                ("turret", damage.turret.into()),
                ("radar", damage.radar.into()),
            ],
        )
    }

    /// The vessel a fact puts within reach of pirates or of a navy: by its departure, for a jump
    /// or for a flight, its emergence, or its transponder switched on again near a place.
    pub(crate) fn exposed(&self, fact: &Fact) -> Option<Exposure> {
        self.policy.as_ref()?;
        let FactPayload::Declared(declared) = fact.payload() else {
            return None;
        };
        let vessel = entity(declared, "vessel_id")?;
        let (place, enters, leaves) = match declared.fact.name.as_str() {
            flight::CLEARANCE_PROGRAMMED | flight::DESTINATION_PROGRAMMED => (None, true, true),
            flight::JUMP_EMERGED => (entity(declared, "station"), true, false),
            TRANSPONDER if declared.fields.get("on") == Some(&1) => {
                (Some(*self.near.get(&vessel)?), false, false)
            }
            _ => return None,
        };
        Some(Exposure {
            vessel,
            place,
            enters,
            leaves,
        })
    }

    /// Starts to watch a vessel exposed around `place`, whatever its hold holds: once the respite
    /// of the pirates is over, at once when someone aboard hunts a band there (`hunted`), or when
    /// the State of the place wants someone aboard (`wanted`), once the respite of its navy is over.
    /// A vessel that flies to its hunt meets the band early enough to fly on before its `arrival`.
    pub(crate) fn watch(
        &mut self,
        exposure: Exposure,
        place: EntityId,
        (hunted, arrival): (Option<EntityId>, Option<u64>),
        wanted: bool,
        tick: u64,
    ) {
        let Some(policy) = &self.policy else {
            return;
        };
        let vessel = exposure.vessel;
        self.near.insert(vessel, place);
        if self.open.contains_key(&vessel) {
            return;
        }
        let rested = |last: &BTreeMap<EntityId, u64>, respite: u32| {
            last.get(&vessel)
                .is_none_or(|last| tick.saturating_sub(*last) >= u64::from(respite))
        };
        let state = self.state_of(place);
        let navy = policy.navy.as_ref().and_then(|navy| {
            state.filter(|state| {
                wanted && navy.fleets.contains_key(state) && rested(&self.stopped, navy.respite)
            })
        });
        let pirates = exposure.enters && rested(&self.last, policy.respite);
        let patrolled = policy.navy.as_ref().and_then(|navy| {
            state.filter(|state| {
                exposure.enters
                    && navy.fleets.contains_key(state)
                    && rested(&self.stopped, navy.respite)
            })
        });
        let soonest = tick + u64::from(policy.delay);
        let met = arrival.map_or(soonest, |arrival| {
            let fight = [
                policy.delay,
                policy.approach,
                policy.duration,
                policy.grace,
                policy.onward,
            ]
            .into_iter()
            .map(u64::from)
            .sum::<u64>();
            soonest.max(arrival.saturating_sub(fight))
        });
        // A vessel that shows itself keeps the draw it already awaits, brought forward for a navy.
        let awaited = self.watched.get(&vessel).filter(|_| !exposure.enters);
        let passes = if exposure.leaves { policy.passes } else { 1 };
        let next = awaited.map_or(met, |watch| match navy {
            Some(_) => watch.tick.min(met),
            None => watch.tick,
        });
        let watch = Watch {
            tick: next,
            place,
            pirates: pirates || awaited.is_some_and(|watch| watch.pirates),
            hunted: hunted.or_else(|| awaited.and_then(|watch| watch.hunted)),
            navy,
            joined: awaited.and_then(|watch| watch.joined),
            patrolled: patrolled.or_else(|| awaited.and_then(|watch| watch.patrolled)),
            arriving: awaited.map_or(exposure.enters && !exposure.leaves, |watch| watch.arriving),
            since: awaited.map_or(tick, |watch| watch.since),
            passes: awaited.map_or(passes, |watch| watch.passes),
            passed: awaited.map_or(0, |watch| watch.passed),
            exposed: awaited.map_or(Shown::default(), |watch| watch.exposed),
        };
        if watch.pirates
            || watch.hunted.is_some()
            || watch.navy.is_some()
            || watch.joined.is_some()
            || watch.patrolled.is_some()
        {
            self.watched.insert(vessel, watch);
        }
    }

    /// A vessel has joined another near `place`: when it is one of the pirates, they meet at
    /// the next tick.
    pub(crate) fn join(&mut self, vessel: EntityId, other: EntityId, place: EntityId, tick: u64) {
        if self.policy.is_none() {
            return;
        }
        self.near.insert(vessel, place);
        if self.open.contains_key(&vessel) || self.band_of(other).is_none() {
            return;
        }
        let navy = self.watched.get(&vessel).and_then(|watch| watch.navy);
        self.watched.insert(
            vessel,
            Watch {
                tick: tick + 1,
                place,
                pirates: false,
                hunted: None,
                navy,
                joined: Some(other),
                patrolled: None,
                arriving: false,
                since: tick,
                passes: 1,
                passed: 0,
                exposed: Shown::default(),
            },
        );
    }

    /// Adds damage to a vessel; the repair starts over.
    fn harm(&mut self, vessel: EntityId, fresh: Damage, repair: u32, tick: u64) {
        let damage = self
            .damage(vessel, tick)
            .map_or(fresh, |(earlier, _)| fresh.with(earlier));
        let done = tick + u64::from(repair);
        self.repairs.insert(vessel, Repair { damage, done });
    }

    pub(crate) fn follow(&mut self, fact: &Fact) {
        let FactPayload::Declared(declared) = fact.payload() else {
            return;
        };
        if [TRANSPONDER, RADAR].contains(&declared.fact.name.as_str()) {
            let Some(vessel) = entity(declared, "vessel_id") else {
                return;
            };
            let on = declared.fields.get("on") != Some(&0);
            let transponder = declared.fact.name == TRANSPONDER;
            let off = if transponder {
                &mut self.silent
            } else {
                &mut self.passive
            };
            if on {
                off.remove(&vessel);
            } else {
                off.insert(vessel);
            }
            // A vessel that names itself in time owes nothing.
            if on && transponder && self.summons.get(&vessel).is_some_and(|s| s.fined.is_none()) {
                self.summons.remove(&vessel);
            }
            return;
        }
        let Some(policy) = &self.policy else {
            return;
        };
        let tick = fact.tick();
        match declared.fact.name.as_str() {
            flight::DOCKING_COMPLETED | flight::JUMP_STARTED => {
                if let Some(vessel) = entity(declared, "vessel_id") {
                    self.watched.remove(&vessel);
                    self.near.remove(&vessel);
                    let open = self.open.remove(&vessel);
                    // The jump leaves the attacker behind.
                    if let Some(open) = open.filter(|_| declared.fact.name == flight::JUMP_STARTED)
                    {
                        let left = Aftermath::new(tick, Outcome::Escaped, Some(&open));
                        self.aftermaths.insert(vessel, left);
                    }
                }
            }
            DRAWN => {
                let Some(vessel) = entity(declared, "vessel_id") else {
                    return;
                };
                let watch = self.watched.remove(&vessel);
                let shown = |name: &str| entity(declared, name).map_or(0, |shown| shown.0);
                if let (Some(watch), Some(next)) = (watch, entity(declared, "next")) {
                    let watch = Watch {
                        tick: next.0,
                        navy: None,
                        hunted: None,
                        passed: watch.passed + 1,
                        exposed: Shown {
                            to_pirates: shown("shown_to_pirates"),
                            to_navy: shown("shown_to_navy"),
                        },
                        ..watch
                    };
                    self.watched.insert(vessel, watch);
                }
                if let (Some(state), Some(until)) =
                    (entity(declared, "authority"), entity(declared, "answer_by"))
                {
                    let summons = Summons {
                        state,
                        until: until.0,
                        fined: None,
                    };
                    self.stopped.insert(vessel, tick);
                    self.summons.insert(vessel, summons);
                }
                if declared.fields.contains_key("fled") {
                    let left = Aftermath::new(tick, Outcome::Fled, None);
                    self.aftermaths.insert(vessel, left);
                }
                if let (Some(watch), Some(attacker), Some(until)) = (
                    watch,
                    entity(declared, "attacker"),
                    entity(declared, "until"),
                ) {
                    let navy = entity(declared, "authority");
                    let fires = entity(declared, "fires").map(|fires| fires.0);
                    if navy.is_some() {
                        self.stopped.insert(vessel, tick);
                    } else if fires.is_none() {
                        self.last.insert(vessel, tick);
                    }
                    self.open.insert(
                        vessel,
                        Encounter {
                            attacker,
                            place: watch.place,
                            since: tick,
                            until: until.0,
                            navy,
                            fires,
                            reached: false,
                            customs: declared.fields.get("customs") == Some(&1),
                        },
                    );
                }
            }
            CONTACT => {
                let open = entity(declared, "vessel_id").and_then(|id| self.open.get_mut(&id));
                if let Some(open) = open {
                    open.reached = true;
                }
            }
            FINED => {
                let amount = |name: &str| declared.fields.get(name).copied();
                if let (Some(vessel), Some(due), Some(paid)) =
                    (entity(declared, "vessel_id"), amount("due"), amount("paid"))
                    && let Some(summons) = self.summons.get_mut(&vessel)
                {
                    summons.fined = Some((due, paid));
                }
            }
            ENDED => {
                let Some(vessel) = entity(declared, "vessel_id") else {
                    return;
                };
                let band = self.meeting(vessel).map(|met| met.band);
                let open = self.open.remove(&vessel);
                if let Some(outcome) = declared
                    .fields
                    .get("outcome")
                    .and_then(|code| Outcome::from_code(*code))
                {
                    self.aftermaths
                        .insert(vessel, Aftermath::new(tick, outcome, open.as_ref()));
                    if let Some(band) = band.filter(|_| outcome == Outcome::Repelled) {
                        self.repelled.insert((vessel, band), tick);
                    }
                }
                let hit = |system: &str| declared.fields.get(system) == Some(&1);
                let fresh = Damage {
                    propulsion: hit("propulsion"),
                    turret: hit("turret"),
                    radar: hit("radar"),
                };
                if fresh.is_none() {
                    return;
                }
                let repair = policy.repair;
                self.harm(vessel, fresh, repair, tick);
            }
            // Braking at the last moment strains the engines; a tug spares them.
            flight::GROUND_AVOIDED if declared.fields.get("assisted") == Some(&0) => {
                let strained = Damage {
                    propulsion: true,
                    ..Damage::default()
                };
                let repair = policy.repair;
                if let Some(vessel) = entity(declared, "vessel_id") {
                    self.harm(vessel, strained, repair, tick);
                }
            }
            BOUNTY => {
                let amount = |name: &str| declared.fields.get(name).copied();
                if let (Some(vessel), Some(state), Some(due), Some(paid)) = (
                    entity(declared, "vessel_id"),
                    entity(declared, "organization"),
                    amount("due"),
                    amount("paid"),
                ) && let Some(aftermath) = self.aftermaths.get_mut(&vessel)
                {
                    aftermath.bounty = Some(Bounty { state, due, paid });
                }
            }
            BAIL => {
                let amount = |name: &str| declared.fields.get(name).copied();
                if let (Some(vessel), Some(character), Some(due), Some(paid)) = (
                    entity(declared, "vessel_id"),
                    entity(declared, "character"),
                    amount("due"),
                    amount("paid"),
                ) && let Some(aftermath) = self.aftermaths.get_mut(&vessel)
                {
                    aftermath.bails.insert(character, (due, paid));
                }
            }
            WOUNDED => {
                if let (Some(vessel), Some(person)) =
                    (entity(declared, "vessel_id"), entity(declared, "character"))
                    && let Some(aftermath) = self.aftermaths.get_mut(&vessel)
                {
                    aftermath.wounded.push(person);
                }
            }
            _ => {}
        }
    }
}

/// Whether a fact may end what kept a vessel out of a station: a transponder switched on, a
/// watch that met nobody, the end of an encounter.
pub(crate) fn may_let_in(declared: &DeclaredFact) -> bool {
    match declared.fact.name.as_str() {
        TRANSPONDER => declared.fields.get("on") == Some(&1),
        DRAWN => !declared.fields.contains_key("attacker"),
        ENDED => true,
        _ => false,
    }
}

/// The key of a draw about `vessel`, against `other` (itself for pirates, a State for its navy).
fn key(seed: u64, vessel: EntityId, other: EntityId, tick: u64) -> Option<rng::DrawKey> {
    Some(rng::DrawKey {
        seed,
        entity: vessel,
        context: rng::Context::new(rng::ContextKind::Region, other.0).ok()?,
        local_tick: tick,
        draw_type: rng::DrawType::Interception,
    })
}

/// Whether what has `chance` out of a thousand to happen to a vessel at `tick` does.
fn happens(seed: u64, vessel: EntityId, tick: u64, chance: u32) -> bool {
    key(seed, vessel, vessel, tick)
        .and_then(|key| rng::bounded(&key, 0, 1000).ok())
        .is_some_and(|drawn| drawn < u64::from(chance))
}

/// What a vessel that hides nothing shows over all its passes, for each thousandth of a chance.
fn whole(watch: &Watch) -> u64 {
    u64::from(watch.passes) * 100
}

fn entity(declared: &DeclaredFact, field: &str) -> Option<EntityId> {
    declared
        .fields
        .get(field)
        .and_then(|id| u64::try_from(*id).ok())
        .map(EntityId)
}
