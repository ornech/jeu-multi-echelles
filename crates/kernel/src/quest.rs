//! Small quests: the personal parcel (`specs/noyau/quete-du-colis-personnel.md`).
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
pub(crate) const DELIVERED: &str = "quest.parcel.delivered";
pub(crate) const EXPIRED: &str = "quest.request.expired";
pub(crate) const FAILED: &str = "quest.request.failed";

const VERSION: u32 = 1;

/// Identifiers of the quests: a space of their own, apart from the identifiers the data
/// give and from the legacy uniforms (`1 << 63`). Each request takes eight: the request,
/// its requester, its recipient, its parcel and its reward. Kept under 2^53: clients read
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

/// Why a template definition is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestError {
    DuplicateTemplate,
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
    pub parcel_type: ItemTypeId,
    pub rewards: Vec<ItemTypeId>,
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
    Delivered,
    Expired,
    Failed,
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
}

impl QuestRequest {
    pub fn parcel(id: EntityId) -> u64 {
        id.0 + 3
    }

    pub fn reward(id: EntityId) -> u64 {
        id.0 + 4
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
        let (given, family) = self.names.as_ref()?;
        let seed = *self.seeds.get(&inhabitant)?;
        let given_count = given.len() as u64;
        let first = given.get((seed % given_count) as usize)?;
        let last = family.get(((seed / given_count) % family.len() as u64) as usize)?;
        Some(format!("{first} {last}"))
    }

    /// The fact types of the component, which a world with quest templates must define.
    pub fn fact_types() -> [TypeRef; 7] {
        [
            PERIOD_DRAWN,
            MATERIALIZED,
            PUBLISHED,
            ACCEPTED,
            DELIVERED,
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
            .filter(|request| matches!(request.stage, QuestStage::Offered | QuestStage::Accepted))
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
            rewards,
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
        if rewards.is_empty() {
            return Err(QuestError::NoReward);
        }
        if !type_exists(*parcel_type) || !rewards.iter().all(|reward| type_exists(*reward)) {
            return Err(QuestError::UnknownItemType);
        }
        if *period_ticks == 0 {
            return Err(QuestError::BadPeriod);
        }
        if *max_offers == 0 {
            return Err(QuestError::BadOfferCount);
        }
        if !STEPS.iter().all(|step| texts.contains_key(*step)) {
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
                rewards,
                period_ticks,
                max_offers,
                validity_ticks,
                delay_ticks,
                texts,
            } => {
                self.templates.entry(*template).or_insert(QuestTemplate {
                    parcel_type: *parcel_type,
                    rewards: rewards.clone(),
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
                }
            }
            DELIVERED => self.close(request, QuestStage::Accepted, QuestStage::Delivered),
            EXPIRED => self.close(request, QuestStage::Offered, QuestStage::Expired),
            FAILED => self.close(request, QuestStage::Accepted, QuestStage::Failed),
            _ => {}
        }
    }

    fn close(&mut self, request: Option<EntityId>, from: QuestStage, to: QuestStage) {
        if let Some(item) = request.and_then(|id| self.requests.get_mut(&id))
            && item.stage == from
        {
            item.stage = to;
        }
    }

    /// The first thing owed at `tick` or before: closings come before a draw of the same
    /// tick, so that a station whose offer expires may publish again.
    pub(crate) fn next_due(&self, tick: u64) -> Option<QuestDue> {
        let close = self
            .requests
            .iter()
            .filter_map(|(id, request)| match (request.stage, request.accepted) {
                (QuestStage::Offered, _) => Some((request.valid_until, *id, EXPIRED)),
                (QuestStage::Accepted, Some((_, due))) => Some((due, *id, FAILED)),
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

    /// The last period drawn of each template.
    pub(crate) fn drawn_periods(&self) -> Vec<(u64, u64)> {
        self.drawn
            .iter()
            .map(|(template, period)| (*template, *period))
            .collect()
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
    /// the requester, that of the recipient, then the publication.
    pub(crate) fn publication(
        &self,
        seed: u64,
        tick: u64,
        template: u64,
        period: u64,
        station: EntityId,
        population: &Population,
    ) -> Option<[ComponentFact; 3]> {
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
        let requester_cohort = pick(&peopled(station), 1)?;
        let others: Vec<EntityId> = Self::stations(population)
            .into_iter()
            .filter(|other| *other != station)
            .collect();
        let recipient_station = pick(&others, 2)?;
        let recipient_cohort = pick(&peopled(recipient_station), 3)?;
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
        Some([
            materialize(request + 1, requester_cohort, station, name_seed(4)?),
            materialize(
                request + 2,
                recipient_cohort,
                recipient_station,
                name_seed(5)?,
            ),
            ComponentFact {
                tick,
                cause: cause.clone(),
                fact: declared(
                    PUBLISHED,
                    [
                        ("request", request),
                        ("template", template),
                        ("requester", request + 1),
                        ("recipient", request + 2),
                        ("station", station.0),
                        ("recipient_station", recipient_station.0),
                        (
                            "valid_until",
                            tick.saturating_add(definition.validity_ticks),
                        ),
                    ],
                ),
            },
        ])
    }

    /// The reward a delivery gives, among those of the template (QC-R13).
    pub(crate) fn reward_type(&self, seed: u64, request: EntityId) -> Option<ItemTypeId> {
        let item = self.requests.get(&request)?;
        let rewards = &self.templates.get(&item.template)?.rewards;
        let key = DrawKey {
            seed,
            entity: request,
            context: Context::new(ContextKind::Region, item.station.0 & ((1 << 56) - 1)).ok()?,
            local_tick: item.valid_until,
            draw_type: DrawType::QuestReward,
        };
        let at = rng::bounded(&key, 0, u64::try_from(rewards.len()).ok()?).ok()?;
        rewards.get(usize::try_from(at).ok()?).copied()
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
        ] {
            assert!(id < 1 << 53, "{id} does not round-trip through a double");
            assert_eq!(id as f64 as u64, id);
        }
    }

    #[test]
    fn a_station_targets_between_one_offer_and_the_template_maximum() {
        let template = QuestTemplate {
            parcel_type: ItemTypeId(1),
            rewards: Vec::from([ItemTypeId(2)]),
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
