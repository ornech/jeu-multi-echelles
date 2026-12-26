//! Small quests: the personal parcel (`specs/noyau/quete-du-colis-personnel.md`), the parcel
//! whose recipient sends something back, the item an inhabitant asks for, the band a State wants
//! driven away from one of its places, and the goods a contact sends without papers to a State
//! that forbids them.
//!
//! A template is a definition fact; the world draws, at each period and for each eligible
//! station, whether a request is published. A published request materializes a requester
//! and a recipient out of the cohorts; a character accepts it then hands the parcel over.
//! Time closes what is left: expiration of an offer, failure of an accepted quest.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde::Serialize;

use crate::customs;
use crate::delivery::{CONTRACT_COMPLETED, CONTRACT_FAILED, PART_DEFAULTED};
use crate::fact::{EntityId, Fact, FactPayload};
use crate::market::{ComponentFact, as_pairs};
use crate::personal_items::ItemTypeId;
use crate::population::Population;
use crate::rng::{self, Context, ContextKind, DrawKey, DrawType};
use crate::rule::{DeclaredFact, TypeRef};

pub(crate) const PERIOD_DRAWN: &str = "quest.period.drawn";
pub(crate) const MATERIALIZED: &str = "npc.individual.materialized";
pub(crate) const PUBLISHED: &str = "quest.request.published";
pub(crate) const ACCEPTED: &str = "quest.request.accepted";
/// The recipient took the parcel and entrusted what it sends back to the requester.
pub(crate) const REPLY_ENTRUSTED: &str = "quest.reply.entrusted";
pub(crate) const DELIVERED: &str = "quest.parcel.delivered";
/// The band of a hunting contract was driven away from its place.
pub(crate) const HUNTED: &str = "quest.hunt.fulfilled";
pub(crate) const EXPIRED: &str = "quest.request.expired";
pub(crate) const FAILED: &str = "quest.request.failed";

const VERSION: u32 = 1;

/// The stages between the acceptance and the end.
const UNDER_WAY: [QuestStage; 2] = [QuestStage::Accepted, QuestStage::Answered];

/// Identifiers of the quests: a space of their own, apart from the identifiers the data
/// give and from the legacy uniforms (`1 << 63`). Each request takes eight: the request,
/// its requester, its recipient, its parcel, its reward and its reply. Kept under 2^53: clients read
/// JSON numbers as doubles, and a parcel id rounded there names no item.
pub(crate) const SPACE: u64 = 1 << 50;
const SLOT: u64 = 8;

/// The step names a template must give a text key for (QC-R1).
pub(crate) const STEPS: [&str; 6] = [
    "offered",
    "accepted",
    "delivered",
    "refused",
    "expired",
    "failed",
];

/// The step of a template whose recipient sends something back.
pub(crate) const ANSWERED: &str = "answered";

/// Why a template definition is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestError {
    DuplicateTemplate,
    /// Not exactly one of a parcel to carry, items to find, a band to hunt and goods to smuggle.
    NoTask,
    NoReward,
    UnknownItemType,
    BadPeriod,
    BadOfferCount,
    MissingText,
    NoName,
}

impl QuestError {
    pub fn code(self) -> &'static str {
        match self {
            Self::DuplicateTemplate => "quest_template_duplicate",
            Self::NoTask => "quest_template_without_task",
            Self::NoReward => "quest_template_without_reward",
            Self::UnknownItemType => "quest_template_unknown_item_type",
            Self::BadPeriod => "quest_template_bad_period",
            Self::BadOfferCount => "quest_template_bad_offer_count",
            Self::MissingText => "quest_template_missing_text",
            Self::NoName => "inhabitant_names_empty",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct QuestTemplate {
    /// The parcel to carry; absent when the requester asks for an item instead.
    pub parcel_type: Option<ItemTypeId>,
    /// What the recipient sends back to the requester.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_type: Option<ItemTypeId>,
    /// The items a requester may ask for.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub wanted: Vec<ItemTypeId>,
    /// Whether a State asks for a band to be driven away, instead of an item or a parcel.
    #[serde(skip_serializing_if = "core::ops::Not::not")]
    pub hunt: bool,
    /// Whether a contact sends goods without papers, for a price of their own.
    #[serde(skip_serializing_if = "core::ops::Not::not")]
    pub smuggling: bool,
    pub rewards: Vec<ItemTypeId>,
    /// The sums a requester may give instead of an item, in credits.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sums: Vec<u64>,
    pub period_ticks: u64,
    pub max_offers: u32,
    pub validity_ticks: u64,
    pub delay_ticks: u64,
    #[serde(serialize_with = "as_pairs")]
    pub texts: BTreeMap<String, String>,
    /// Tick of the definition: the first period is drawn at the next tick.
    pub defined_at: u64,
}

/// The step a request is at (QC-R1). A refusal is no step: it records nothing (QC-R8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum QuestStage {
    Offered,
    Accepted,
    /// The recipient has the parcel; the character brings its reply back to the requester.
    Answered,
    Delivered,
    Expired,
    Failed,
}

/// What a requester gives for a quest fulfilled, known from the offer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestReward {
    Item(ItemTypeId),
    /// In credits.
    Sum(u64),
}

/// A band reported near a place, which a State wants driven away.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Hunt {
    pub place: EntityId,
    pub band: EntityId,
}

/// Goods a contact sends without papers to a place whose State forbids them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Smuggled {
    pub destination: EntityId,
    pub good: i64,
    pub quantity: i64,
    /// In thousandths of a credit.
    pub payment: i64,
    /// The part of the delivery contract its acceptance opened.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contract: Option<EntityId>,
}

/// What the world around a station lets its quests ask for.
#[derive(Clone, Copy, Default)]
pub(crate) struct Openings<'a> {
    pub hunts: &'a [Hunt],
    pub loads: &'a [Smuggled],
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct QuestRequest {
    pub template: u64,
    pub station: EntityId,
    pub recipient_station: EntityId,
    pub requester: EntityId,
    pub recipient: EntityId,
    pub valid_until: u64,
    pub stage: QuestStage,
    /// The character who accepted it, with the delivery deadline.
    pub accepted: Option<(EntityId, u64)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hunt: Option<Hunt>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smuggled: Option<Smuggled>,
}

impl QuestRequest {
    pub fn parcel(id: EntityId) -> u64 {
        id.0 + 3
    }

    pub fn reward(id: EntityId) -> u64 {
        id.0 + 4
    }

    pub fn reply(id: EntityId) -> u64 {
        id.0 + 5
    }

    /// Who the character has to see to go on with the quest, and at which station.
    pub fn meeting(&self) -> (EntityId, EntityId) {
        match self.stage {
            QuestStage::Offered | QuestStage::Answered => (self.requester, self.station),
            _ => (self.recipient, self.recipient_station),
        }
    }
}

/// What the world owes the quests at a tick.
pub(crate) enum QuestDue {
    /// An offer expires or an accepted quest fails.
    Close(ComponentFact),
    /// The period `period` of `template` is drawn.
    Draw {
        tick: u64,
        template: u64,
        period: u64,
    },
}

impl QuestDue {
    pub(crate) fn tick(&self) -> u64 {
        match self {
            Self::Close(fact) => fact.tick,
            Self::Draw { tick, .. } => *tick,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Quests {
    #[serde(serialize_with = "as_pairs")]
    templates: BTreeMap<u64, QuestTemplate>,
    /// The last period drawn, by template.
    #[serde(serialize_with = "as_pairs")]
    drawn: BTreeMap<u64, u64>,
    #[serde(serialize_with = "as_pairs")]
    requests: BTreeMap<EntityId, QuestRequest>,
    /// The given and family names materialized inhabitants are named from (QC-R4).
    names: Option<(Vec<String>, Vec<String>)>,
    /// The name seed of each materialized inhabitant.
    #[serde(serialize_with = "as_pairs")]
    seeds: BTreeMap<EntityId, u64>,
}

impl Quests {
    pub fn is_unused(&self) -> bool {
        self.templates.is_empty() && self.requests.is_empty() && self.names.is_none()
    }

    /// The name of a materialized inhabitant, drawn from the population name lists by its
    /// seed (QC-R4).
    pub fn inhabitant_name(&self, inhabitant: EntityId) -> Option<String> {
        self.name_of_seed(*self.seeds.get(&inhabitant)?)
    }

    /// The name `seed` draws from the population name lists.
    pub(crate) fn name_of_seed(&self, seed: u64) -> Option<String> {
        let (given, family) = self.names.as_ref()?;
        let given_count = given.len() as u64;
        let first = given.get((seed % given_count) as usize)?;
        let last = family.get(((seed / given_count) % family.len() as u64) as usize)?;
        Some(format!("{first} {last}"))
    }

    /// The fact types of the component, which a world with quest templates must define.
    pub fn fact_types() -> [TypeRef; 9] {
        [
            PERIOD_DRAWN,
            MATERIALIZED,
            PUBLISHED,
            ACCEPTED,
            REPLY_ENTRUSTED,
            DELIVERED,
            HUNTED,
            EXPIRED,
            FAILED,
        ]
        .map(|name| TypeRef {
            name: name.to_string(),
            version: VERSION,
        })
    }

    /// Whether only the world engine records facts of this type.
    pub(crate) fn is_component_type(fact: &TypeRef) -> bool {
        [PERIOD_DRAWN, MATERIALIZED, PUBLISHED, EXPIRED, FAILED].contains(&fact.name.as_str())
    }

    pub fn templates(&self) -> impl Iterator<Item = &QuestTemplate> {
        self.templates.values()
    }

    pub fn template(&self, template: u64) -> Option<&QuestTemplate> {
        self.templates.get(&template)
    }

    pub fn request(&self, request: EntityId) -> Option<&QuestRequest> {
        self.requests.get(&request)
    }

    /// The requests by ascending identifier.
    pub fn requests(&self) -> impl Iterator<Item = (EntityId, &QuestRequest)> {
        self.requests.iter().map(|(id, request)| (*id, request))
    }

    /// The requester or recipient a request materialized, with its station, while the
    /// request is not closed (QC-R5).
    pub fn inhabitants(&self) -> impl Iterator<Item = (EntityId, EntityId)> + '_ {
        self.requests
            .values()
            .filter(|request| {
                matches!(
                    request.stage,
                    QuestStage::Offered | QuestStage::Accepted | QuestStage::Answered
                )
            })
            .flat_map(|request| {
                [
                    (request.requester, request.station),
                    (request.recipient, request.recipient_station),
                ]
            })
    }

    /// Checks a template definition against those already recorded (QC-R1).
    pub(crate) fn check_template(
        &self,
        payload: &FactPayload,
        type_exists: impl Fn(ItemTypeId) -> bool,
    ) -> Result<(), QuestError> {
        let FactPayload::QuestTemplateDefined {
            template,
            parcel_type,
            reply_type,
            wanted,
            hunt,
            smuggling,
            rewards,
            sums,
            period_ticks,
            max_offers,
            texts,
            ..
        } = payload
        else {
            return Ok(());
        };
        if self.templates.contains_key(template) {
            return Err(QuestError::DuplicateTemplate);
        }
        // One task: a parcel to carry, whatever comes back, an item to find, a band to hunt or
        // goods to smuggle.
        let tasks = [parcel_type.is_some(), !wanted.is_empty(), *hunt, *smuggling];
        if tasks.into_iter().filter(|task| *task).count() != 1
            || (reply_type.is_some() && parcel_type.is_none())
        {
            return Err(QuestError::NoTask);
        }
        // A State pays its hunters in credits; the price of smuggling comes with each offer.
        let paid = !sums.is_empty() || !rewards.is_empty();
        if paid == *smuggling || sums.contains(&0) || (*hunt && !rewards.is_empty()) {
            return Err(QuestError::NoReward);
        }
        let mut items = parcel_type
            .iter()
            .chain(reply_type)
            .chain(wanted)
            .chain(rewards);
        if !items.all(|item| type_exists(*item)) {
            return Err(QuestError::UnknownItemType);
        }
        if *period_ticks == 0 {
            return Err(QuestError::BadPeriod);
        }
        if *max_offers == 0 {
            return Err(QuestError::BadOfferCount);
        }
        let answered = reply_type.map(|_| &ANSWERED);
        if !(STEPS.iter().chain(answered)).all(|step| texts.contains_key(*step)) {
            return Err(QuestError::MissingText);
        }
        Ok(())
    }

    /// Takes into account a recorded fact.
    pub(crate) fn follow(&mut self, fact: &Fact) {
        match fact.payload() {
            FactPayload::QuestTemplateDefined {
                template,
                parcel_type,
                reply_type,
                wanted,
                hunt,
                smuggling,
                rewards,
                sums,
                period_ticks,
                max_offers,
                validity_ticks,
                delay_ticks,
                texts,
            } => {
                self.templates.entry(*template).or_insert(QuestTemplate {
                    parcel_type: *parcel_type,
                    reply_type: *reply_type,
                    wanted: wanted.clone(),
                    hunt: *hunt,
                    smuggling: *smuggling,
                    rewards: rewards.clone(),
                    sums: sums.clone(),
                    period_ticks: *period_ticks,
                    max_offers: *max_offers,
                    validity_ticks: *validity_ticks,
                    delay_ticks: *delay_ticks,
                    texts: texts.clone(),
                    defined_at: fact.tick(),
                });
            }
            FactPayload::InhabitantNamesDefined {
                given_names,
                family_names,
            } => {
                if self.names.is_none() {
                    self.names = Some((given_names.clone(), family_names.clone()));
                }
            }
            FactPayload::Declared(declared) => self.follow_declared(declared),
            _ => {}
        }
    }

    fn follow_declared(&mut self, declared: &DeclaredFact) {
        let field = |name: &str| declared.fields.get(name).copied();
        let id = |name: &str| field(name).and_then(|value| u64::try_from(value).ok());
        let request = id("request").map(EntityId);
        match declared.fact.name.as_str() {
            PERIOD_DRAWN => {
                if let (Some(template), Some(period)) = (id("template"), id("period")) {
                    self.drawn.insert(template, period);
                }
            }
            MATERIALIZED => {
                if let (Some(individual), Some(seed)) = (id("individual"), id("name_seed")) {
                    self.seeds.entry(EntityId(individual)).or_insert(seed);
                }
            }
            PUBLISHED => {
                if let (
                    Some(request),
                    Some(template),
                    Some(station),
                    Some(recipient_station),
                    Some(requester),
                    Some(recipient),
                    Some(valid_until),
                ) = (
                    request,
                    id("template"),
                    id("station"),
                    id("recipient_station"),
                    id("requester"),
                    id("recipient"),
                    id("valid_until"),
                ) {
                    self.requests.entry(request).or_insert(QuestRequest {
                        template,
                        station: EntityId(station),
                        recipient_station: EntityId(recipient_station),
                        requester: EntityId(requester),
                        recipient: EntityId(recipient),
                        valid_until,
                        stage: QuestStage::Offered,
                        accepted: None,
                        hunt: id("place").zip(id("band")).map(|(place, band)| Hunt {
                            place: EntityId(place),
                            band: EntityId(band),
                        }),
                        smuggled: id("destination")
                            .zip(field("good"))
                            .zip(field("quantity").zip(field("payment")))
                            .map(|((destination, good), (quantity, payment))| Smuggled {
                                destination: EntityId(destination),
                                good,
                                quantity,
                                payment,
                                contract: None,
                            }),
                    });
                }
            }
            ACCEPTED => {
                if let (Some(request), Some(character), Some(due)) =
                    (request, id("character"), id("due"))
                    && let Some(item) = self.requests.get_mut(&request)
                    && item.stage == QuestStage::Offered
                {
                    item.stage = QuestStage::Accepted;
                    item.accepted = Some((EntityId(character), due));
                    if let Some(smuggled) = &mut item.smuggled {
                        smuggled.contract = id("contract").map(EntityId);
                    }
                }
            }
            REPLY_ENTRUSTED => self.close(request, &[QuestStage::Accepted], QuestStage::Answered),
            DELIVERED | HUNTED => self.close(request, &UNDER_WAY, QuestStage::Delivered),
            EXPIRED => self.close(request, &[QuestStage::Offered], QuestStage::Expired),
            FAILED => self.close(request, &UNDER_WAY, QuestStage::Failed),
            // Smuggled goods end with their contract.
            CONTRACT_COMPLETED | CONTRACT_FAILED | PART_DEFAULTED | customs::SEIZED => {
                let part = id("contract").or_else(|| id("part")).map(EntityId);
                let request = part.and_then(|part| self.smuggled_by(part));
                let stage = if declared.fact.name == CONTRACT_COMPLETED {
                    QuestStage::Delivered
                } else {
                    QuestStage::Failed
                };
                self.close(request, &UNDER_WAY, stage);
            }
            _ => {}
        }
    }

    fn close(&mut self, request: Option<EntityId>, from: &[QuestStage], to: QuestStage) {
        if let Some(item) = request.and_then(|id| self.requests.get_mut(&id))
            && from.contains(&item.stage)
        {
            item.stage = to;
        }
    }

    /// The request whose goods travel without papers under this part of a contract.
    pub(crate) fn smuggled_by(&self, part: EntityId) -> Option<EntityId> {
        self.requests
            .iter()
            .find(|(_, request)| {
                (request.smuggled.as_ref()).is_some_and(|goods| goods.contract == Some(part))
            })
            .map(|(id, _)| *id)
    }

    /// The first thing owed at `tick` or before: closings come before a draw of the same
    /// tick, so that a station whose offer expires may publish again.
    pub(crate) fn next_due(&self, tick: u64) -> Option<QuestDue> {
        let close = self
            .requests
            .iter()
            .filter_map(|(id, request)| match (request.stage, request.accepted) {
                (QuestStage::Offered, _) => Some((request.valid_until, *id, EXPIRED)),
                // The contract of smuggled goods keeps its own deadlines.
                (QuestStage::Accepted | QuestStage::Answered, Some((_, due)))
                    if request.smuggled.is_none() =>
                {
                    Some((due, *id, FAILED))
                }
                _ => None,
            })
            .filter(|(at, ..)| *at <= tick)
            .min();
        let draw = self
            .templates
            .iter()
            .map(|(id, template)| {
                let first = template.defined_at / template.period_ticks;
                let period = self.drawn.get(id).map_or(first, |last| last + 1).max(first);
                let at = period
                    .saturating_mul(template.period_ticks)
                    .max(template.defined_at + 1);
                (at, *id, period)
            })
            .filter(|(at, ..)| *at <= tick)
            .min();
        match (close, draw) {
            (Some((at, request, name)), draw) if draw.is_none_or(|(d, ..)| at <= d) => {
                Some(QuestDue::Close(ComponentFact {
                    tick: at,
                    cause: format!("quest:{}", request.0),
                    fact: declared(name, [("request", request.0)]),
                }))
            }
            (_, Some((at, template, period))) => Some(QuestDue::Draw {
                tick: at,
                template,
                period,
            }),
            _ => None,
        }
    }

    /// The fact that records a drawn period.
    pub(crate) fn period_drawn(tick: u64, template: u64, period: u64) -> ComponentFact {
        ComponentFact {
            tick,
            cause: format!("quest_template:{template}"),
            fact: declared(PERIOD_DRAWN, [("template", template), ("period", period)]),
        }
    }

    /// The stations a period draws for, by ascending identifier: those with inhabitants.
    pub(crate) fn stations(population: &Population) -> Vec<EntityId> {
        population
            .cohorts()
            .filter(|(_, cohort)| cohort.headcount > 0)
            .map(|(_, cohort)| cohort.station)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    /// The last period drawn of each template whose offers taken are replaced at once: those
    /// that take the character away. An item asked for may be sold next to the requester: the
    /// next request waits for the next draw, so that a hall is no endless source of rewards. So
    /// does the next hunt.
    pub(crate) fn refilled_periods(&self) -> Vec<(u64, u64)> {
        self.drawn
            .iter()
            .filter(|(template, _)| {
                self.templates
                    .get(template)
                    .is_some_and(|template| template.parcel_type.is_some())
            })
            .map(|(template, period)| (*template, *period))
            .collect()
    }

    /// The hunts under way for `hunter` around `place`.
    pub(crate) fn hunts(
        &self,
        hunter: EntityId,
        place: EntityId,
    ) -> impl Iterator<Item = (EntityId, Hunt)> + '_ {
        self.requests.iter().filter_map(move |(id, request)| {
            let hunt = request.hunt.filter(|hunt| hunt.place == place)?;
            let held = request.stage == QuestStage::Accepted
                && request.accepted.is_some_and(|(by, _)| by == hunter);
            held.then_some((*id, hunt))
        })
    }

    /// Who fulfilled a hunting contract by this fact, and around which place.
    pub(crate) fn hunt_fulfilled_by(&self, fact: &Fact) -> Option<(EntityId, EntityId)> {
        let FactPayload::Declared(declared) = fact.payload() else {
            return None;
        };
        if declared.fact.name != HUNTED {
            return None;
        }
        let id = |name: &str| {
            let id = declared.fields.get(name)?;
            u64::try_from(*id).ok().map(EntityId)
        };
        let hunt = self.requests.get(&id("request")?)?.hunt?;
        Some((id("character")?, hunt.place))
    }

    /// The requests of `template` open at `station`.
    pub(crate) fn open_count(&self, template: u64, station: EntityId) -> usize {
        self.requests
            .values()
            .filter(|request| {
                request.template == template
                    && request.station == station
                    && request.stage == QuestStage::Offered
            })
            .count()
    }

    /// The number of offers of `template` a station keeps open during a period: at least one,
    /// at most the template's maximum (QC-R3).
    pub(crate) fn offer_target(
        seed: u64,
        template: &QuestTemplate,
        period: u64,
        station: EntityId,
    ) -> Option<u64> {
        let key = DrawKey {
            seed,
            entity: station,
            context: Context::new(ContextKind::Region, station.0 & ((1 << 56) - 1)).ok()?,
            local_tick: period,
            draw_type: DrawType::Quest,
        };
        let extra = rng::bounded(&key, 0, u64::from(template.max_offers.max(1))).ok()?;
        Some(1 + extra)
    }

    /// The facts that publish a request of `template` at `station` for the period, while the
    /// station has fewer open offers than its target (QC-R3, QC-R4): the materialization of
    /// the requester, that of the recipient, then the publication. An item asked for goes to the
    /// requester itself, a hunt takes one of the grounds of the station, and smuggling one of its
    /// loads (`openings`): nobody else is materialized. A station without any offers none.
    pub(crate) fn publication(
        &self,
        seed: u64,
        tick: u64,
        (template, period): (u64, u64),
        station: EntityId,
        population: &Population,
        openings: Openings,
    ) -> Option<Vec<ComponentFact>> {
        let definition = self.templates.get(&template)?;
        let open = self.open_count(template, station);
        if u64::try_from(open).ok()? >= Self::offer_target(seed, definition, period, station)? {
            return None;
        }
        let request = SPACE | (u64::try_from(self.requests.len()).ok()? * SLOT);
        let key = DrawKey {
            seed,
            entity: EntityId(request),
            context: Context::new(ContextKind::Region, station.0 & ((1 << 56) - 1)).ok()?,
            local_tick: period,
            draw_type: DrawType::Quest,
        };
        let peopled = |of: EntityId| -> Vec<EntityId> {
            population
                .cohorts()
                .filter(|(_, cohort)| cohort.station == of && cohort.headcount > 0)
                .map(|(id, _)| id)
                .collect()
        };
        let pick = |items: &[EntityId], index: u64| -> Option<EntityId> {
            let bound = u64::try_from(items.len()).ok().filter(|n| *n > 0)?;
            let at = rng::bounded(&key, index, bound).ok()?;
            items.get(usize::try_from(at).ok()?).copied()
        };
        let rank = |count: usize| -> Option<usize> {
            let bound = u64::try_from(count).ok().filter(|n| *n > 0)?;
            usize::try_from(rng::bounded(&key, 2, bound).ok()?).ok()
        };
        let hunt = if definition.hunt {
            Some(*openings.hunts.get(rank(openings.hunts.len())?)?)
        } else {
            None
        };
        let smuggled = if definition.smuggling {
            Some(*openings.loads.get(rank(openings.loads.len())?)?)
        } else {
            None
        };
        let requester_cohort = pick(&peopled(station), 1)?;
        let addressee = if definition.parcel_type.is_some() {
            let others: Vec<EntityId> = Self::stations(population)
                .into_iter()
                .filter(|other| *other != station)
                .collect();
            let at = pick(&others, 2)?;
            Some((at, pick(&peopled(at), 3)?))
        } else {
            None
        };
        let name_seed = |index: u64| rng::draw(&key, index).ok().map(|raw| raw >> 1);
        let cause = format!("quest_template:{template}");
        let materialize =
            |individual: u64, cohort: EntityId, at: EntityId, seed: u64| ComponentFact {
                tick,
                cause: cause.clone(),
                fact: declared(
                    MATERIALIZED,
                    [
                        ("individual", individual),
                        ("cohort", cohort.0),
                        ("station", at.0),
                        ("name_seed", seed),
                    ],
                ),
            };
        let mut facts = Vec::from([materialize(
            request + 1,
            requester_cohort,
            station,
            name_seed(4)?,
        )]);
        let (recipient, recipient_station) = match addressee {
            Some((at, cohort)) => {
                facts.push(materialize(request + 2, cohort, at, name_seed(5)?));
                (request + 2, at)
            }
            None => (request + 1, station),
        };
        facts.push(ComponentFact {
            tick,
            cause: cause.clone(),
            fact: declared(
                PUBLISHED,
                [
                    ("request", request),
                    ("template", template),
                    ("requester", request + 1),
                    ("recipient", recipient),
                    ("station", station.0),
                    ("recipient_station", recipient_station.0),
                    (
                        "valid_until",
                        tick.saturating_add(definition.validity_ticks),
                    ),
                ]
                .into_iter()
                .chain(
                    hunt.into_iter()
                        .flat_map(|hunt| [("place", hunt.place.0), ("band", hunt.band.0)]),
                )
                .chain(smuggled.into_iter().flat_map(|goods| {
                    [
                        ("destination", goods.destination.0),
                        ("good", goods.good.unsigned_abs()),
                        ("quantity", goods.quantity.unsigned_abs()),
                        ("payment", goods.payment.unsigned_abs()),
                    ]
                })),
            ),
        });
        Some(facts)
    }

    /// The reward a quest gives, among the items and the sums of the template (QC-R13).
    pub(crate) fn reward(&self, seed: u64, request: EntityId) -> Option<QuestReward> {
        let item = self.requests.get(&request)?;
        let template = self.templates.get(&item.template)?;
        let choices: Vec<QuestReward> = (template.rewards.iter().copied().map(QuestReward::Item))
            .chain(template.sums.iter().copied().map(QuestReward::Sum))
            .collect();
        Self::drawn_for(seed, request, item, 0, &choices)
    }

    /// The item the requester asks for, when the template carries no parcel.
    pub(crate) fn wanted_type(&self, seed: u64, request: EntityId) -> Option<ItemTypeId> {
        let item = self.requests.get(&request)?;
        let wanted = &self.templates.get(&item.template)?.wanted;
        Self::drawn_for(seed, request, item, 1, wanted)
    }

    /// One of `choices`, always the same for a request.
    fn drawn_for<T: Copy>(
        seed: u64,
        request: EntityId,
        item: &QuestRequest,
        index: u64,
        choices: &[T],
    ) -> Option<T> {
        let bound = u64::try_from(choices.len()).ok().filter(|n| *n > 0)?;
        let key = DrawKey {
            seed,
            entity: request,
            context: Context::new(ContextKind::Region, item.station.0 & ((1 << 56) - 1)).ok()?,
            local_tick: item.valid_until,
            draw_type: DrawType::QuestReward,
        };
        let at = rng::bounded(&key, index, bound).ok()?;
        choices.get(usize::try_from(at).ok()?).copied()
    }
}

/// A declared fact of the quests; identifiers beyond `i64` are cut to its range, which the
/// identifier space never reaches.
pub(crate) fn declared<'a>(
    name: &str,
    fields: impl IntoIterator<Item = (&'a str, u64)>,
) -> DeclaredFact {
    DeclaredFact {
        fact: TypeRef {
            name: name.to_string(),
            version: VERSION,
        },
        fields: fields
            .into_iter()
            .map(|(key, value)| (key.to_string(), i64::try_from(value).unwrap_or(i64::MAX)))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quest_identifiers_survive_a_double_on_the_client() {
        // The client reads JSON numbers as doubles: an id above 2^53 comes back rounded,
        // and the parcel it names is unknown to the kernel ("personal_item.unknown_item").
        let last = EntityId(SPACE | (1_000_000 * SLOT));
        for id in [
            last.0,
            QuestRequest::parcel(last),
            QuestRequest::reward(last),
            QuestRequest::reply(last),
        ] {
            assert!(id < 1 << 53, "{id} does not round-trip through a double");
            assert_eq!(id as f64 as u64, id);
        }
    }

    #[test]
    fn a_station_targets_between_one_offer_and_the_template_maximum() {
        let template = QuestTemplate {
            parcel_type: Some(ItemTypeId(1)),
            reply_type: None,
            wanted: Vec::new(),
            hunt: false,
            smuggling: false,
            rewards: Vec::from([ItemTypeId(2)]),
            sums: Vec::new(),
            period_ticks: 60,
            max_offers: 3,
            validity_ticks: 1,
            delay_ticks: 1,
            texts: BTreeMap::new(),
            defined_at: 0,
        };
        let targets: BTreeSet<u64> = (0..200)
            .filter_map(|period| Quests::offer_target(7, &template, period, EntityId(10)))
            .collect();
        assert_eq!(targets, BTreeSet::from([1, 2, 3]));
        assert_eq!(
            Quests::offer_target(7, &template, 5, EntityId(10)),
            Quests::offer_target(7, &template, 5, EntityId(10))
        );
    }
}
