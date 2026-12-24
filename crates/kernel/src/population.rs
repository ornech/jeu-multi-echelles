//! Population of the stations: organizations, the social categories they define and the
//! cohorts, whose headcounts set the reference demand of their station market
//! (specs/noyau/cohortes.md). At the end of a period it measures the privation of each
//! cohort; a rule says who wants to leave, and the component makes them leave
//! (specs/regles/depart-pour-privation.md). It then has those who stay born, grow up and die
//! (specs/regles/demographie.md). It names no organization, category or good: the data says
//! which ones.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde::Serialize;

use crate::catalog::Catalog;
use crate::creation::EntityKind;
use crate::demography::{self, Carried, Demography, Outcome, Pending};
use crate::fact::{EntityId, Fact, FactPayload};
use crate::ledger::LedgerDirection;
use crate::market::{ComponentFact, Market, as_pairs};
use crate::rule::{DeclaredFact, TypeRef};
use crate::snapshot::{ApplyError, RegionState};
use crate::time::TickDuration;

/// Consumption is given for this many residents.
const RESIDENTS: i128 = 1_000;

/// Proportions are integers per mille.
const PER_MILLE: i128 = 1_000;

const PERIOD_DUE: &str = "cohort.period.due";
const DEPARTURE_ASSESSED: &str = "cohort.departure.assessed";
/// The market fact that says what a station consumed.
const FLOWS_APPLIED: &str = "market.flows.applied";
const VERSION: u32 = 1;

const TICK_MS: i64 = TickDuration::REGION_DEFAULT_MS as i64;

/// A child consumes a share of an adult: needs are counted in thousandths of a resident.
const MOUTHS: i128 = RESIDENTS * PER_MILLE;

/// Why the population refused a fact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopulationError {
    /// The catalogue already defines the convention of the population.
    ConventionExists,
    /// No convention names the reason of a declared headcount.
    ConventionMissing,
    OrganizationExists,
    UnknownOrganization,
    AuthorityExists,
    CategoryExists,
    UnknownCategory,
    ConsumptionExists,
    UnknownGood,
    BadConsumption,
    CohortExists,
    /// A station, or a place under an authority, that is not a created place.
    UnknownStation,
    /// The category is not one of the organization in power at the station.
    ForeignCategory,
    /// A consumed good has no line in the station.
    MissingLine,
    PeriodMismatch,
    UnknownCohort,
    BadCount,
    SameCohort,
    InsufficientHeadcount,
    UnknownReason,
    Overflow,
    BadDeparture,
    BadWeight,
    DepartureExists,
    /// In a station, some consuming categories leave under privation and others not.
    MissingDeparture,
    /// The lines the cohorts of a station consume do not share their deadlines.
    DeadlineMismatch,
    BadDemography,
    DemographyExists,
    /// A demography needs the departure data of its category, which give the privation.
    DemographyWithoutDeparture,
    MissingDemography,
    ChildrenExists,
}

impl PopulationError {
    /// Error code of the specifications of the cohorts, the departures and the demography.
    pub fn code(self) -> &'static str {
        match self {
            Self::ConventionExists => "population_convention_exists",
            Self::ConventionMissing => "population_convention_missing",
            Self::OrganizationExists => "organization_exists",
            Self::UnknownOrganization => "organization_unknown",
            Self::AuthorityExists => "place_authority_exists",
            Self::CategoryExists => "population_category_exists",
            Self::UnknownCategory => "population_unknown_category",
            Self::ConsumptionExists => "population_consumption_exists",
            Self::UnknownGood => "market_unknown_good",
            Self::BadConsumption => "population_bad_consumption",
            Self::CohortExists => "cohort_exists",
            Self::UnknownStation => "cohort_unknown_station",
            Self::ForeignCategory => "cohort_foreign_category",
            Self::MissingLine => "cohort_missing_line",
            Self::PeriodMismatch => "cohort_period_mismatch",
            Self::UnknownCohort => "cohort_unknown",
            Self::BadCount => "cohort_bad_count",
            Self::SameCohort => "cohort_same",
            Self::InsufficientHeadcount => "cohort_insufficient_headcount",
            Self::UnknownReason => "unknown_reason",
            Self::Overflow => "depassement",
            Self::BadDeparture => "population_bad_departure",
            Self::BadWeight => "population_bad_weight",
            Self::DepartureExists => "population_departure_exists",
            Self::MissingDeparture => "population_missing_departure",
            Self::DeadlineMismatch => "cohort_deadline_mismatch",
            Self::BadDemography => "population_bad_demography",
            Self::DemographyExists => "population_demography_exists",
            Self::DemographyWithoutDeparture => "population_demography_without_departure",
            Self::MissingDemography => "population_missing_demography",
            Self::ChildrenExists => "cohort_children_exists",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Organization {
    name: String,
    organization_type: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Category {
    designation: String,
    organization: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
struct Consumption {
    per_thousand: i64,
    period_ms: i64,
}

/// When the residents of a category leave.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Departure {
    rank: i64,
    unrest_threshold: i64,
    departure_threshold: i64,
    departure_rate: i64,
    contagion: i64,
    departure_reason: String,
}

/// What a station consumed of a good at its last deadline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
struct Supply {
    tick: u64,
    consumed: i64,
}

/// What an evaluation waits for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Awaiting {
    Nothing,
    /// The assessment answering this `cohort.period.due` fact.
    Assessment(String),
    /// The departure of the candidates of this assessment fact.
    Departure {
        assessment: String,
        candidates: i64,
    },
}

/// The last evaluation of a cohort.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Evaluation {
    tick: u64,
    headcount: i64,
    privation: i64,
    /// Residents who left because of it.
    departed: i64,
    unrest: Option<i64>,
    awaiting: Awaiting,
}

/// Residents of one category in one station: `headcount` adults, and their children.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Cohort {
    pub station: EntityId,
    pub category: i64,
    pub headcount: i64,
    pub children: i64,
}

/// The population of a region, derived from the recorded facts alone.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Population {
    #[serde(serialize_with = "as_pairs")]
    organizations: BTreeMap<EntityId, Organization>,
    /// Name of the organization in power, by place.
    #[serde(serialize_with = "as_pairs")]
    authorities: BTreeMap<EntityId, String>,
    #[serde(serialize_with = "as_pairs")]
    categories: BTreeMap<i64, Category>,
    /// By category then good.
    #[serde(serialize_with = "as_pairs")]
    consumptions: BTreeMap<(i64, i64), Consumption>,
    #[serde(serialize_with = "as_pairs")]
    cohorts: BTreeMap<EntityId, Cohort>,
    /// Identifier of the declaration fact of each cohort, cause of its evaluations.
    #[serde(serialize_with = "as_pairs")]
    declarations: BTreeMap<EntityId, String>,
    /// By category.
    #[serde(serialize_with = "as_pairs")]
    departures: BTreeMap<i64, Departure>,
    /// By category then good.
    #[serde(serialize_with = "as_pairs")]
    weights: BTreeMap<(i64, i64), i64>,
    /// By station then good.
    #[serde(serialize_with = "as_pairs")]
    supplies: BTreeMap<(i64, i64), Supply>,
    #[serde(serialize_with = "as_pairs")]
    evaluations: BTreeMap<EntityId, Evaluation>,
    /// By category.
    #[serde(serialize_with = "as_pairs")]
    demographies: BTreeMap<i64, Demography>,
    /// The cohorts whose children were declared.
    declared_children: BTreeSet<EntityId>,
    /// Ledger reason under which a declared headcount is created, as the catalogue names it
    /// (`population.convention.defined`); `None` until then.
    #[serde(skip_serializing_if = "Option::is_none")]
    initial_reason: Option<String>,
    #[serde(serialize_with = "as_pairs")]
    carried: BTreeMap<EntityId, Carried>,
    #[serde(serialize_with = "as_pairs")]
    pending: BTreeMap<EntityId, Pending>,
    /// The inhabitants materialized out of a cohort, by individual
    /// (`specs/noyau/quete-du-colis-personnel.md`, QC-R4).
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        serialize_with = "as_pairs"
    )]
    materialized: BTreeMap<EntityId, EntityId>,
    /// Index: the cohorts of each station.
    #[serde(skip)]
    residents: BTreeMap<EntityId, BTreeSet<EntityId>>,
    /// Index: the cohort whose departure assessment answers a due fact.
    #[serde(skip)]
    assessed: BTreeMap<String, EntityId>,
    /// Index: the cohort whose demography assessment answers a due fact.
    #[serde(skip)]
    born: BTreeMap<String, EntityId>,
}

/// What the component reads of the rest of the world to check a fact.
pub(crate) struct Surroundings<'a> {
    pub(crate) market: &'a Market,
    pub(crate) catalog: &'a Catalog,
    pub(crate) entities: &'a BTreeMap<EntityId, EntityKind>,
}

impl Surroundings<'_> {
    fn place(&self, place: EntityId) -> Result<(), PopulationError> {
        match self.entities.get(&place) {
            Some(EntityKind::Place) => Ok(()),
            _ => Err(PopulationError::UnknownStation),
        }
    }

    fn creation_reason(&self, reason: &str) -> Result<(), PopulationError> {
        known(self.catalog.has_reason(reason))
    }

    /// The ledger reason is defined for this direction.
    fn ledger_reason(
        &self,
        reason: &str,
        direction: LedgerDirection,
    ) -> Result<(), PopulationError> {
        known(self.catalog.ledger_direction(reason) == Some(direction))
    }

    /// The station has a line of the good, at the period of the consumption.
    fn line(&self, station: EntityId, good: i64, period_ms: i64) -> Result<(), PopulationError> {
        let line = i64::try_from(station.0)
            .ok()
            .and_then(|station| self.market.line(station, good))
            .ok_or(PopulationError::MissingLine)?;
        if line.period_ms != period_ms {
            return Err(PopulationError::PeriodMismatch);
        }
        Ok(())
    }
}

fn known(reason: bool) -> Result<(), PopulationError> {
    if reason {
        Ok(())
    } else {
        Err(PopulationError::UnknownReason)
    }
}

/// What is left of `present` residents once `count` are gone.
fn remaining(present: i64, count: i64) -> Result<i64, PopulationError> {
    present
        .checked_sub(count)
        .filter(|left| *left >= 0)
        .ok_or(PopulationError::InsufficientHeadcount)
}

fn positive(count: i64) -> Result<(), PopulationError> {
    if count > 0 {
        Ok(())
    } else {
        Err(PopulationError::BadCount)
    }
}

impl Population {
    pub fn cohort(&self, cohort: EntityId) -> Option<&Cohort> {
        self.cohorts.get(&cohort)
    }

    /// The inhabitants materialized out of a cohort, with their cohort.
    pub fn materialized(&self) -> impl Iterator<Item = (EntityId, EntityId)> + '_ {
        self.materialized.iter().map(|(id, cohort)| (*id, *cohort))
    }

    /// The cohorts by ascending identifier.
    pub fn cohorts(&self) -> impl Iterator<Item = (EntityId, &Cohort)> {
        self.cohorts.iter().map(|(id, cohort)| (*id, cohort))
    }

    /// The fact types of the component, which a world with departures must define.
    pub fn fact_types() -> [TypeRef; 2] {
        [PERIOD_DUE, DEPARTURE_ASSESSED].map(|name| TypeRef {
            name: name.to_string(),
            version: VERSION,
        })
    }

    /// The fact types of the component that a world with a demography must define.
    pub fn demography_fact_types() -> [TypeRef; 2] {
        [demography::DUE, demography::ASSESSED].map(|name| TypeRef {
            name: name.to_string(),
            version: VERSION,
        })
    }

    /// Whether only the component records facts of this type.
    pub(crate) fn is_component_type(fact: &TypeRef) -> bool {
        fact.name == PERIOD_DUE || fact.name == demography::DUE
    }

    /// The unrest level of a cohort at its last evaluation; `None` before the first
    /// assessment.
    pub fn unrest(&self, cohort: EntityId) -> Option<i64> {
        self.evaluations.get(&cohort)?.unrest
    }

    /// The privation measured at the last evaluation of a cohort.
    pub fn privation(&self, cohort: EntityId) -> Option<i64> {
        self.evaluations
            .get(&cohort)
            .map(|evaluation| evaluation.privation)
    }

    /// The organization in power at a station, when one was declared.
    pub fn authority(&self, station: EntityId) -> Option<&str> {
        self.authorities.get(&station).map(String::as_str)
    }

    /// The reference demand the consuming cohorts of a station give for a good; `None` when
    /// the station has none (section 3.2).
    pub fn reference_demand(&self, station: i64, good: i64) -> Option<i64> {
        let station = EntityId(u64::try_from(station).ok()?);
        self.demand(station, good)
            .map(|demand| demand.expect("every accepted fact keeps the demand in range"))
    }

    /// What a cohort asks for `per_thousand` residents, in thousandths of a resident times the
    /// quantity: an adult counts whole, a child for the share of its category. `None` when it
    /// no longer fits.
    fn need_of(&self, cohort: &Cohort, per_thousand: i64) -> Option<i128> {
        let share = self
            .demographies
            .get(&cohort.category)
            .map_or(0, |demography| demography.child_consumption);
        // 64-bit integers: their products by a share and their sum fit 128 bits.
        let mouths = i128::from(cohort.headcount) * PER_MILLE
            + i128::from(cohort.children) * i128::from(share);
        mouths.checked_mul(i128::from(per_thousand))
    }

    /// The cohorts of a station, by ascending identifier.
    fn of_station(&self, station: EntityId) -> impl Iterator<Item = (&EntityId, &Cohort)> {
        self.residents
            .get(&station)
            .into_iter()
            .flatten()
            .filter_map(|id| Some((id, self.cohorts.get(id)?)))
    }

    /// One rounding, on the sum.
    fn demand(&self, station: EntityId, good: i64) -> Option<Result<i64, PopulationError>> {
        let mut consuming = self
            .of_station(station)
            .map(|(_, cohort)| cohort)
            .filter_map(|cohort| {
                let consumption = self.consumptions.get(&(cohort.category, good))?;
                Some(self.need_of(cohort, consumption.per_thousand))
            })
            .peekable();
        consuming.peek()?;
        Some(
            consuming
                .try_fold(0_i128, |sum, need| sum.checked_add(need?))
                .and_then(|sum| i64::try_from(sum / MOUTHS).ok())
                .ok_or(PopulationError::Overflow),
        )
    }

    /// Every demand the cohorts give fits a quantity.
    fn demands_fit(&self) -> Result<(), PopulationError> {
        for cohort in self.cohorts.values() {
            for (_, good) in self.consumed_by(cohort.category) {
                if let Some(demand) = self.demand(cohort.station, good) {
                    demand?;
                }
            }
        }
        Ok(())
    }

    /// The consumptions of a category, with their good.
    fn consumed_by(&self, category: i64) -> impl Iterator<Item = (Consumption, i64)> {
        self.consumptions
            .range((category, i64::MIN)..=(category, i64::MAX))
            .map(|((_, good), consumption)| (*consumption, *good))
    }

    /// The goods the cohorts of a station consume, with the period they consume them at.
    fn consumed_in(&self, station: EntityId) -> BTreeMap<i64, i64> {
        self.of_station(station)
            .map(|(_, cohort)| cohort)
            .flat_map(|cohort| self.consumed_by(cohort.category))
            .map(|(consumption, good)| (good, consumption.period_ms))
            .collect()
    }

    /// In each station, the consuming categories all have departure data, or none has.
    fn departures_whole(&self) -> Result<(), PopulationError> {
        let mut seen = BTreeMap::new();
        for cohort in self.cohorts.values() {
            if self.consumed_by(cohort.category).next().is_none() {
                continue;
            }
            let leaves = self.departures.contains_key(&cohort.category);
            if *seen.entry(cohort.station).or_insert(leaves) != leaves {
                return Err(PopulationError::MissingDeparture);
            }
        }
        Ok(())
    }

    /// In each station, the consumed goods share one period and their lines reach their
    /// deadlines together.
    fn deadlines_match(&self, market: &Market) -> Result<(), PopulationError> {
        let stations: BTreeSet<EntityId> = self.cohorts.values().map(|c| c.station).collect();
        for station in stations {
            let Ok(number) = i64::try_from(station.0) else {
                continue;
            };
            let consumed = self.consumed_in(station);
            if consumed.values().collect::<BTreeSet<_>>().len() > 1 {
                return Err(PopulationError::PeriodMismatch);
            }
            let deadlines: BTreeSet<Option<i64>> = consumed
                .keys()
                .filter_map(|good| market.line(number, *good))
                .map(|line| line.next_deadline_ms)
                .collect();
            if deadlines.len() > 1 {
                return Err(PopulationError::DeadlineMismatch);
            }
        }
        Ok(())
    }

    /// The privation of each rank for each good of a station: ranks are served in
    /// ascending order from what was consumed, each up to its need.
    fn privations(
        &self,
        station: EntityId,
        supplies: &BTreeMap<i64, i64>,
    ) -> BTreeMap<(i64, i64), i128> {
        let mut privations = BTreeMap::new();
        for (good, consumed) in supplies {
            let mut needs: BTreeMap<i64, i128> = BTreeMap::new();
            for (_, cohort) in self.of_station(station) {
                if let (Some(departure), Some(consumption)) = (
                    self.departures.get(&cohort.category),
                    self.consumptions.get(&(cohort.category, *good)),
                ) {
                    // Every accepted fact keeps the demand of the station in range.
                    *needs.entry(departure.rank).or_default() += self
                        .need_of(cohort, consumption.per_thousand)
                        .expect("a demand in range");
                }
            }
            let mut left = i128::from(*consumed);
            for (rank, sum) in needs {
                let need = sum / MOUTHS;
                let received = need.min(left);
                left -= received;
                let privation = if need == 0 {
                    0
                } else {
                    PER_MILLE * (need - received) / need
                };
                privations.insert((*good, rank), privation);
            }
        }
        privations
    }

    /// The weighted mean of the privations of the goods a category consumes.
    fn privation_of(
        &self,
        category: i64,
        rank: i64,
        privations: &BTreeMap<(i64, i64), i128>,
    ) -> i128 {
        let (sum, weights) = self
            .consumed_by(category)
            .filter_map(|(_, good)| {
                let weight = i128::from(*self.weights.get(&(category, good))?);
                Some((privations.get(&(good, rank))? * weight, weight))
            })
            .fold((0, 0), |(sum, total), (part, weight)| {
                (sum + part, total + weight)
            });
        if weights == 0 { 0 } else { sum / weights }
    }

    /// The share of a cohort that left at the period before the one ending at `tick`, per
    /// mille.
    fn share_left(&self, cohort: EntityId, tick: u64, period_ms: i64) -> i128 {
        let previous = u64::try_from(period_ms / TICK_MS)
            .ok()
            .and_then(|period| tick.checked_sub(period));
        match self.evaluations.get(&cohort) {
            Some(last) if Some(last.tick) == previous && last.headcount > 0 => {
                PER_MILLE * i128::from(last.departed) / i128::from(last.headcount)
            }
            _ => 0,
        }
    }

    /// The evaluations of a station once the deadlines of `tick` are processed, by ascending
    /// cohort: none unless every good its cohorts consume had its flows at that tick.
    pub(crate) fn evaluations_due(&self, station: i64, tick: u64) -> Vec<ComponentFact> {
        let Ok(number) = u64::try_from(station) else {
            return Vec::new();
        };
        let place = EntityId(number);
        let goods = self.consumed_in(place);
        let supplies: BTreeMap<i64, i64> = goods
            .keys()
            .filter_map(|good| {
                let supply = self.supplies.get(&(station, *good))?;
                (supply.tick == tick).then_some((*good, supply.consumed))
            })
            .collect();
        // The consumed goods share one period.
        let Some(&period_ms) = goods.values().next() else {
            return Vec::new();
        };
        if supplies.len() != goods.len() {
            return Vec::new();
        }
        let privations = self.privations(place, &supplies);
        self.of_station(place)
            .filter_map(|(id, cohort)| {
                let departure = self.departures.get(&cohort.category)?;
                let privation = self.privation_of(cohort.category, departure.rank, &privations);
                // Both proportions are between zero and a thousand.
                let fields = [
                    ("cohort", i64::try_from(id.0).ok()?),
                    ("headcount", cohort.headcount),
                    ("privation", i64::try_from(privation).ok()?),
                    (
                        "share_left",
                        i64::try_from(self.share_left(*id, tick, period_ms)).ok()?,
                    ),
                    ("unrest_threshold", departure.unrest_threshold),
                    ("departure_threshold", departure.departure_threshold),
                    ("departure_rate", departure.departure_rate),
                    ("contagion", departure.contagion),
                ];
                Some(ComponentFact {
                    tick,
                    cause: self.declarations.get(id)?.clone(),
                    fact: DeclaredFact {
                        fact: TypeRef {
                            name: PERIOD_DUE.to_string(),
                            version: VERSION,
                        },
                        fields: fields
                            .into_iter()
                            .map(|(name, value)| (name.to_string(), value))
                            .collect(),
                    },
                })
            })
            .collect()
    }

    /// The evaluations of the births and deaths of a station, by ascending cohort, for the
    /// cohorts measured at `tick` whose category has a demography.
    pub(crate) fn demography_due(&self, station: i64, tick: u64) -> Vec<ComponentFact> {
        let Ok(number) = u64::try_from(station) else {
            return Vec::new();
        };
        let place = EntityId(number);
        let Some(&period_ms) = self.consumed_in(place).values().next() else {
            return Vec::new();
        };
        self.of_station(place)
            .filter_map(|(id, cohort)| {
                let demography = self.demographies.get(&cohort.category)?;
                let evaluation = self.evaluations.get(id).filter(|e| e.tick == tick)?;
                let fields = [
                    ("cohort", i64::try_from(id.0).ok()?),
                    ("adults", cohort.headcount),
                    ("children", cohort.children),
                    ("privation", evaluation.privation),
                    ("period_ms", period_ms),
                    ("birth_rate", demography.birth_rate),
                    ("death_rate", demography.death_rate),
                    ("childhood_years", demography.childhood_years),
                    ("birth_crisis_threshold", demography.birth_crisis_threshold),
                    ("recoverable_share", demography.recoverable_share),
                    ("catch_up_rate", demography.catch_up_rate),
                ];
                let carried = self.carried.get(id).copied().unwrap_or_default();
                self.component_fact(*id, tick, demography::DUE, fields, carried.fields())
            })
            .collect()
    }

    /// A fact the component writes about a cohort, caused by its declaration.
    fn component_fact<const N: usize, const M: usize>(
        &self,
        cohort: EntityId,
        tick: u64,
        name: &str,
        fields: [(&str, i64); N],
        more: [(&str, i64); M],
    ) -> Option<ComponentFact> {
        Some(ComponentFact {
            tick,
            cause: self.declarations.get(&cohort)?.clone(),
            fact: DeclaredFact {
                fact: TypeRef {
                    name: name.to_string(),
                    version: VERSION,
                },
                fields: fields
                    .into_iter()
                    .chain(more)
                    .map(|(name, value)| (name.to_string(), value))
                    .collect(),
            },
        })
    }

    /// The ledger reason of a death in a cohort, given by the demography of its category.
    pub(crate) fn death_reason(&self, cohort: EntityId) -> Option<&str> {
        let category = self.cohorts.get(&cohort)?.category;
        Some(self.demographies.get(&category)?.death_reason.as_str())
    }

    /// The application the assessment of a cohort calls for, with the identifier of that
    /// assessment.
    pub(crate) fn demography_applied(&self, cohort: i64) -> Option<(String, FactPayload)> {
        let id = EntityId(u64::try_from(cohort).ok()?);
        let Pending::Application {
            assessment,
            outcome,
        } = self.pending.get(&id)?
        else {
            return None;
        };
        let demography = self.demographies.get(&self.cohorts.get(&id)?.category)?;
        let applied = FactPayload::CohortDemographyApplied {
            cohort: id,
            births: outcome.births,
            adult_deaths: outcome.adult_deaths,
            child_deaths: outcome.child_deaths,
            coming_of_age: outcome.coming_of_age,
            birth_reason: demography.birth_reason.clone(),
            death_reason: demography.death_reason.clone(),
        };
        Some((assessment.clone(), applied))
    }

    /// The departure the assessment of a cohort calls for, with the identifier of that
    /// assessment: every candidate leaves, as far as the cohort has residents, and the
    /// children in the same proportion.
    pub(crate) fn departure_due(&self, cohort: i64) -> Option<(String, Vec<FactPayload>)> {
        let id = EntityId(u64::try_from(cohort).ok()?);
        let Awaiting::Departure {
            assessment,
            candidates,
        } = &self.evaluations.get(&id)?.awaiting
        else {
            return None;
        };
        let cohort = self.cohorts.get(&id)?;
        let count = (*candidates).min(cohort.headcount);
        let departure = self.departures.get(&cohort.category)?;
        (count > 0).then(|| {
            let mut left = Vec::from([FactPayload::CohortMembersLeft {
                cohort: id,
                count,
                ledger_reason: departure.departure_reason.clone(),
            }]);
            let children = demography::share(cohort.children, count, cohort.headcount);
            if children > 0 {
                left.push(FactPayload::CohortChildrenLeft {
                    cohort: id,
                    count: children,
                    ledger_reason: departure.departure_reason.clone(),
                });
            }
            (assessment.clone(), left)
        })
    }

    /// Whether an identifier names a cohort or an organization.
    pub(crate) fn holds(&self, id: EntityId) -> bool {
        self.cohorts.contains_key(&id) || self.organizations.contains_key(&id)
    }

    pub(crate) fn declares_organization(&self, id: EntityId) -> bool {
        self.organizations.contains_key(&id)
    }

    /// The identifier of a declared organization, from its name.
    pub(crate) fn organization_id(&self, name: &str) -> Option<EntityId> {
        self.organizations
            .iter()
            .find(|(_, o)| o.name == name)
            .map(|(id, _)| *id)
    }

    pub(crate) fn organization_name(&self, id: EntityId) -> Option<&str> {
        self.organizations.get(&id).map(|o| o.name.as_str())
    }

    pub(crate) fn organization_appearance(&self, id: EntityId) -> Option<(&str, &str)> {
        self.organizations.get(&id).map(|organization| {
            (
                organization.name.as_str(),
                organization.organization_type.as_str(),
            )
        })
    }

    /// Organization identifiers in deterministic order for local faction projections.
    pub(crate) fn organization_ids(&self) -> impl Iterator<Item = EntityId> + '_ {
        self.organizations.keys().copied()
    }

    fn declared_organization(&self, name: &str) -> Result<(), PopulationError> {
        if self.organizations.values().any(|o| o.name == name) {
            Ok(())
        } else {
            Err(PopulationError::UnknownOrganization)
        }
    }

    fn headcount_of(&self, cohort: EntityId) -> Result<i64, PopulationError> {
        self.cohort(cohort)
            .map(|c| c.headcount)
            .ok_or(PopulationError::UnknownCohort)
    }

    /// Whether the component accepts a fact not yet recorded.
    pub(crate) fn check(
        &self,
        payload: &FactPayload,
        around: &Surroundings,
        unsettled: &mut BTreeSet<EntityId>,
    ) -> Result<(), PopulationError> {
        match payload {
            FactPayload::OrganizationDeclared {
                organization, name, ..
            } => {
                if self.organizations.contains_key(organization)
                    || self.declared_organization(name).is_ok()
                {
                    return Err(PopulationError::OrganizationExists);
                }
            }
            FactPayload::PlaceAuthorityDeclared {
                place,
                organization,
            } => {
                around.place(*place)?;
                self.declared_organization(organization)?;
                if self.authorities.contains_key(place) {
                    return Err(PopulationError::AuthorityExists);
                }
            }
            FactPayload::PopulationCategoryDefined {
                category,
                organization,
                reason,
                ..
            } => {
                around.creation_reason(reason)?;
                if self.categories.contains_key(category) {
                    return Err(PopulationError::CategoryExists);
                }
                self.declared_organization(organization)?;
            }
            FactPayload::PopulationConsumptionDefined {
                category,
                good,
                per_thousand,
                period_ms,
                reason,
            } => {
                around.creation_reason(reason)?;
                if !self.categories.contains_key(category) {
                    return Err(PopulationError::UnknownCategory);
                }
                if !around.catalog.has_good(*good) {
                    return Err(PopulationError::UnknownGood);
                }
                if self.consumptions.contains_key(&(*category, *good)) {
                    return Err(PopulationError::ConsumptionExists);
                }
                if *per_thousand < 0 || *period_ms <= 0 {
                    return Err(PopulationError::BadConsumption);
                }
                for cohort in self.cohorts.values() {
                    if cohort.category == *category {
                        around.line(cohort.station, *good, *period_ms)?;
                    }
                }
            }
            FactPayload::PopulationDepartureDefined {
                category,
                rank,
                unrest_threshold,
                departure_threshold,
                departure_rate,
                contagion,
                departure_reason,
                reason,
            } => {
                around.creation_reason(reason)?;
                if !self.categories.contains_key(category) {
                    return Err(PopulationError::UnknownCategory);
                }
                if self.departures.contains_key(category) {
                    return Err(PopulationError::DepartureExists);
                }
                if *rank <= 0
                    || *unrest_threshold < 0
                    || unrest_threshold > departure_threshold
                    || i128::from(*departure_threshold) >= PER_MILLE
                    || *departure_rate < 0
                    || i128::from(*departure_rate) > PER_MILLE
                    || *contagion < 0
                {
                    return Err(PopulationError::BadDeparture);
                }
                around.ledger_reason(departure_reason, LedgerDirection::Destruction)?;
            }
            FactPayload::PopulationWeightDefined {
                category,
                good,
                weight,
                reason,
            } => {
                around.creation_reason(reason)?;
                if !self.categories.contains_key(category) {
                    return Err(PopulationError::UnknownCategory);
                }
                if !around.catalog.has_good(*good) {
                    return Err(PopulationError::UnknownGood);
                }
                if *weight < 0 {
                    return Err(PopulationError::BadWeight);
                }
                if self.weights.contains_key(&(*category, *good)) {
                    return Err(PopulationError::DepartureExists);
                }
            }
            FactPayload::PopulationDemographyDefined {
                category,
                birth_rate,
                death_rate,
                childhood_years,
                child_consumption,
                birth_crisis_threshold,
                recoverable_share,
                catch_up_rate,
                birth_reason,
                death_reason,
                reason,
            } => {
                around.creation_reason(reason)?;
                if !self.categories.contains_key(category) {
                    return Err(PopulationError::UnknownCategory);
                }
                if self.demographies.contains_key(category) {
                    return Err(PopulationError::DemographyExists);
                }
                if !self.departures.contains_key(category) {
                    return Err(PopulationError::DemographyWithoutDeparture);
                }
                let per_mille = [
                    birth_rate,
                    death_rate,
                    child_consumption,
                    recoverable_share,
                    catch_up_rate,
                ];
                if per_mille
                    .iter()
                    .any(|value| !(0..=PER_MILLE).contains(&i128::from(**value)))
                    || *childhood_years <= 0
                    || !(0..PER_MILLE).contains(&i128::from(*birth_crisis_threshold))
                {
                    return Err(PopulationError::BadDemography);
                }
                around.ledger_reason(birth_reason, LedgerDirection::Creation)?;
                around.ledger_reason(death_reason, LedgerDirection::Destruction)?;
            }
            FactPayload::CohortChildrenDeclared { cohort, children } => {
                let declared = self.cohort(*cohort).ok_or(PopulationError::UnknownCohort)?;
                if *children < 0 {
                    return Err(PopulationError::BadCount);
                }
                if self.declared_children.contains(cohort) {
                    return Err(PopulationError::ChildrenExists);
                }
                if !self.demographies.contains_key(&declared.category) {
                    return Err(PopulationError::MissingDemography);
                }
                self.initial_reason(around)?;
            }
            FactPayload::CohortDeclared {
                cohort,
                station,
                category,
                headcount,
            } => {
                if *headcount < 0 {
                    return Err(PopulationError::BadCount);
                }
                if self.cohorts.contains_key(cohort)
                    || self
                        .of_station(*station)
                        .any(|(_, c)| c.category == *category)
                {
                    return Err(PopulationError::CohortExists);
                }
                around.place(*station)?;
                let defined = self
                    .categories
                    .get(category)
                    .ok_or(PopulationError::UnknownCategory)?;
                if self.authorities.get(station) != Some(&defined.organization) {
                    return Err(PopulationError::ForeignCategory);
                }
                for (consumption, good) in self.consumed_by(*category) {
                    around.line(*station, good, consumption.period_ms)?;
                }
                self.initial_reason(around)?;
            }
            FactPayload::CohortMembersMoved { from, to, count } => {
                let leaving = self.headcount_of(*from)?;
                self.headcount_of(*to)?;
                positive(*count)?;
                if from == to {
                    return Err(PopulationError::SameCohort);
                }
                if leaving < *count {
                    return Err(PopulationError::InsufficientHeadcount);
                }
            }
            FactPayload::CohortMembersEntered {
                cohort,
                count,
                ledger_reason,
            } => {
                self.headcount_of(*cohort)?;
                positive(*count)?;
                around.ledger_reason(ledger_reason, LedgerDirection::Creation)?;
            }
            FactPayload::CohortMembersLeft {
                cohort,
                count,
                ledger_reason,
            } => {
                let present = self.headcount_of(*cohort)?;
                positive(*count)?;
                around.ledger_reason(ledger_reason, LedgerDirection::Destruction)?;
                if present < *count {
                    return Err(PopulationError::InsufficientHeadcount);
                }
            }
            _ => {}
        }
        // A headcount or a demand out of range refuses the fact, the state unchanged. Only
        // the stations the fact changes, and those changed since their last check, can fail.
        let changed = self.stations_changed_by(payload);
        let mut examined = changed.clone();
        examined.extend(unsettled.iter());
        let mut next = self.excerpt(&examined);
        next.record(payload)?;
        next.demands_fit()?;
        next.departures_whole()?;
        next.deadlines_match(around.market)?;
        // What passed needs no new check; what the fact changes is not recorded yet.
        unsettled.retain(|station| changed.contains(station));
        Ok(())
    }

    /// The stations whose checks a fact may change: those of the cohorts it declares or
    /// moves, and those of the cohorts of a category it gives data to.
    pub(crate) fn stations_changed_by(&self, payload: &FactPayload) -> BTreeSet<EntityId> {
        let station_of = |cohort: &EntityId| self.cohorts.get(cohort).map(|c| c.station);
        match payload {
            FactPayload::CohortDeclared { station, .. } => BTreeSet::from([*station]),
            FactPayload::CohortChildrenDeclared { cohort, .. }
            | FactPayload::CohortMembersEntered { cohort, .. }
            | FactPayload::CohortMembersLeft { cohort, .. }
            | FactPayload::CohortChildrenLeft { cohort, .. }
            | FactPayload::CohortDemographyApplied { cohort, .. } => {
                station_of(cohort).into_iter().collect()
            }
            FactPayload::CohortMembersMoved { from, to, .. } => {
                [from, to].into_iter().filter_map(station_of).collect()
            }
            FactPayload::Declared(declared) if declared.fact.name == crate::quest::MATERIALIZED => {
                declared
                    .fields
                    .get("cohort")
                    .and_then(|id| u64::try_from(*id).ok())
                    .and_then(|id| station_of(&EntityId(id)))
                    .into_iter()
                    .collect()
            }
            FactPayload::PopulationConsumptionDefined { category, .. }
            | FactPayload::PopulationDepartureDefined { category, .. }
            | FactPayload::PopulationDemographyDefined { category, .. } => self
                .cohorts
                .values()
                .filter(|cohort| cohort.category == *category)
                .map(|cohort| cohort.station)
                .collect(),
            _ => BTreeSet::new(),
        }
    }

    /// A population holding the data of the categories and only the cohorts of `stations`:
    /// what the checks of those stations read.
    fn excerpt(&self, stations: &BTreeSet<EntityId>) -> Population {
        let mut part = Population {
            categories: self.categories.clone(),
            consumptions: self.consumptions.clone(),
            departures: self.departures.clone(),
            demographies: self.demographies.clone(),
            ..Population::default()
        };
        for station in stations {
            for (id, cohort) in self.of_station(*station) {
                part.settle(*id, *cohort);
                if self.declared_children.contains(id) {
                    part.declared_children.insert(*id);
                }
                if let Some(carried) = self.carried.get(id) {
                    part.carried.insert(*id, *carried);
                }
            }
        }
        part
    }

    fn settle(&mut self, id: EntityId, cohort: Cohort) {
        self.residents.entry(cohort.station).or_default().insert(id);
        self.cohorts.insert(id, cohort);
    }

    /// Whether the indexes are those the cohorts and what they await give.
    #[cfg(feature = "test-support")]
    pub(crate) fn indexes_hold(&self) -> bool {
        let mut residents: BTreeMap<EntityId, BTreeSet<EntityId>> = BTreeMap::new();
        for (id, cohort) in &self.cohorts {
            residents.entry(cohort.station).or_default().insert(*id);
        }
        let assessed: BTreeMap<String, EntityId> = self
            .evaluations
            .iter()
            .filter_map(|(id, evaluation)| match &evaluation.awaiting {
                Awaiting::Assessment(due) => Some((due.clone(), *id)),
                _ => None,
            })
            .collect();
        let born: BTreeMap<String, EntityId> = self
            .pending
            .iter()
            .filter_map(|(id, pending)| match pending {
                Pending::Assessment(due) => Some((due.clone(), *id)),
                _ => None,
            })
            .collect();
        residents == self.residents && assessed == self.assessed && born == self.born
    }

    /// Whether every station outside `unsettled` passes the demand and departure checks. Its
    /// deadlines are not looked at: an advance stopped by a failed write leaves them apart
    /// until the next one, which runs before any check.
    #[cfg(feature = "test-support")]
    pub(crate) fn settled_stations_pass(&self, unsettled: &BTreeSet<EntityId>) -> bool {
        let settled = self
            .residents
            .keys()
            .filter(|station| !unsettled.contains(station))
            .copied()
            .collect();
        let part = self.excerpt(&settled);
        part.demands_fit().is_ok() && part.departures_whole().is_ok()
    }

    /// Whether a population convention not yet recorded is accepted: its reason is a defined
    /// creation reason.
    pub(crate) fn check_convention(
        &self,
        payload: &FactPayload,
        catalog: &Catalog,
    ) -> Result<(), PopulationError> {
        let FactPayload::PopulationConventionDefined { initial_reason, .. } = payload else {
            return Ok(());
        };
        if self.initial_reason.is_some() {
            return Err(PopulationError::ConventionExists);
        }
        known(catalog.ledger_direction(initial_reason) == Some(LedgerDirection::Creation))
    }

    /// The reason of a declared headcount: named by the convention, defined as a creation.
    fn initial_reason(&self, around: &Surroundings) -> Result<(), PopulationError> {
        let reason = self
            .initial_reason
            .as_deref()
            .ok_or(PopulationError::ConventionMissing)?;
        around.ledger_reason(reason, LedgerDirection::Creation)
    }

    /// Applies an accepted fact.
    fn record(&mut self, payload: &FactPayload) -> Result<(), PopulationError> {
        match payload {
            FactPayload::PopulationConventionDefined { initial_reason, .. } => {
                self.initial_reason = Some(initial_reason.clone());
            }
            FactPayload::OrganizationDeclared {
                organization,
                name,
                organization_type,
            } => {
                let declared = Organization {
                    name: name.clone(),
                    organization_type: organization_type.clone(),
                };
                self.organizations.insert(*organization, declared);
            }
            FactPayload::PlaceAuthorityDeclared {
                place,
                organization,
            } => {
                self.authorities.insert(*place, organization.clone());
            }
            FactPayload::PopulationCategoryDefined {
                category,
                designation,
                organization,
                ..
            } => {
                let defined = Category {
                    designation: designation.clone(),
                    organization: organization.clone(),
                };
                self.categories.insert(*category, defined);
            }
            FactPayload::PopulationConsumptionDefined {
                category,
                good,
                per_thousand,
                period_ms,
                ..
            } => {
                let consumption = Consumption {
                    per_thousand: *per_thousand,
                    period_ms: *period_ms,
                };
                self.consumptions.insert((*category, *good), consumption);
            }
            FactPayload::PopulationDepartureDefined {
                category,
                rank,
                unrest_threshold,
                departure_threshold,
                departure_rate,
                contagion,
                departure_reason,
                ..
            } => {
                let departure = Departure {
                    rank: *rank,
                    unrest_threshold: *unrest_threshold,
                    departure_threshold: *departure_threshold,
                    departure_rate: *departure_rate,
                    contagion: *contagion,
                    departure_reason: departure_reason.clone(),
                };
                self.departures.insert(*category, departure);
            }
            FactPayload::PopulationWeightDefined {
                category,
                good,
                weight,
                ..
            } => {
                self.weights.insert((*category, *good), *weight);
            }
            FactPayload::PopulationDemographyDefined {
                category,
                birth_rate,
                death_rate,
                childhood_years,
                child_consumption,
                birth_crisis_threshold,
                recoverable_share,
                catch_up_rate,
                birth_reason,
                death_reason,
                ..
            } => {
                let demography = Demography {
                    birth_rate: *birth_rate,
                    death_rate: *death_rate,
                    childhood_years: *childhood_years,
                    child_consumption: *child_consumption,
                    birth_crisis_threshold: *birth_crisis_threshold,
                    recoverable_share: *recoverable_share,
                    catch_up_rate: *catch_up_rate,
                    birth_reason: birth_reason.clone(),
                    death_reason: death_reason.clone(),
                };
                self.demographies.insert(*category, demography);
            }
            FactPayload::CohortDeclared {
                cohort,
                station,
                category,
                headcount,
            } => {
                let declared = Cohort {
                    station: *station,
                    category: *category,
                    headcount: *headcount,
                    children: 0,
                };
                self.settle(*cohort, declared);
            }
            FactPayload::CohortChildrenDeclared { cohort, children } => {
                let declared = self.cohort_mut(*cohort)?;
                declared.children = declared
                    .children
                    .checked_add(*children)
                    .ok_or(PopulationError::Overflow)?;
                self.declared_children.insert(*cohort);
            }
            FactPayload::CohortChildrenLeft { cohort, count, .. } => {
                let left = self.cohort_mut(*cohort)?;
                left.children = remaining(left.children, *count)?;
            }
            FactPayload::CohortDemographyApplied {
                cohort,
                births,
                adult_deaths,
                child_deaths,
                coming_of_age,
                ..
            } => {
                let applied = self.cohort_mut(*cohort)?;
                // Deaths first: those who come of age are among the children left.
                applied.headcount = remaining(applied.headcount, *adult_deaths)?
                    .checked_add(*coming_of_age)
                    .ok_or(PopulationError::Overflow)?;
                applied.children =
                    remaining(remaining(applied.children, *child_deaths)?, *coming_of_age)?
                        .checked_add(*births)
                        .ok_or(PopulationError::Overflow)?;
            }
            FactPayload::CohortMembersMoved { from, to, count } => {
                self.leave(*from, *count)?;
                self.join(*to, *count)?;
            }
            FactPayload::CohortMembersEntered { cohort, count, .. } => {
                self.join(*cohort, *count)?;
            }
            FactPayload::CohortMembersLeft { cohort, count, .. } => {
                self.leave(*cohort, *count)?;
            }
            _ => {}
        }
        Ok(())
    }

    /// Applies a recorded fact, with what its envelope says.
    fn record_fact(&mut self, fact: &Fact) -> Result<(), PopulationError> {
        match fact.payload() {
            FactPayload::Declared(declared) if declared.fact.version == VERSION => {
                self.record_declared(declared, fact);
                Ok(())
            }
            payload => {
                self.record(payload)?;
                match payload {
                    FactPayload::CohortDeclared { cohort, .. } => {
                        self.declarations.insert(*cohort, fact.id().to_string());
                    }
                    FactPayload::CohortMembersLeft { cohort, count, .. } => {
                        self.count_departure(*cohort, *count, fact.causation());
                    }
                    FactPayload::CohortDemographyApplied { cohort, .. } => {
                        match self.pending.remove(cohort) {
                            Some(Pending::Application { outcome, .. }) => {
                                self.carried.insert(*cohort, outcome.carried);
                            }
                            Some(Pending::Assessment(due)) => {
                                self.born.remove(&due);
                            }
                            None => {}
                        }
                    }
                    _ => {}
                }
                Ok(())
            }
        }
    }

    /// The facts of declared types the component reads: what the market consumed, and its
    /// own evaluations. A fact without the fields of its type changes nothing.
    fn record_declared(&mut self, declared: &DeclaredFact, fact: &Fact) {
        let field = |name: &str| declared.fields.get(name).copied();
        match declared.fact.name.as_str() {
            FLOWS_APPLIED => {
                if let (Some(station), Some(good), Some(consumed)) =
                    (field("station"), field("good"), field("consumed"))
                {
                    let supply = Supply {
                        tick: fact.tick(),
                        consumed,
                    };
                    self.supplies.insert((station, good), supply);
                }
            }
            PERIOD_DUE => {
                if let (Some(cohort), Some(headcount), Some(privation)) = (
                    field("cohort").and_then(|id| u64::try_from(id).ok()),
                    field("headcount"),
                    field("privation"),
                ) {
                    let evaluation = Evaluation {
                        tick: fact.tick(),
                        headcount,
                        privation,
                        departed: 0,
                        unrest: None,
                        awaiting: Awaiting::Assessment(fact.id().to_string()),
                    };
                    self.assessed
                        .insert(fact.id().to_string(), EntityId(cohort));
                    if let Some(Evaluation {
                        awaiting: Awaiting::Assessment(due),
                        ..
                    }) = self.evaluations.insert(EntityId(cohort), evaluation)
                    {
                        self.assessed.remove(&due);
                    }
                }
            }
            DEPARTURE_ASSESSED => {
                if let (Some(due), Some(candidates), Some(unrest)) =
                    (fact.causation(), field("candidates"), field("unrest"))
                    && let Some(cohort) = self.assessed.remove(due)
                    && let Some(evaluation) = self.evaluations.get_mut(&cohort)
                {
                    evaluation.unrest = Some(unrest);
                    evaluation.awaiting = Awaiting::Departure {
                        assessment: fact.id().to_string(),
                        candidates,
                    };
                }
            }
            demography::DUE => {
                if let Some(cohort) = field("cohort").and_then(|id| u64::try_from(id).ok()) {
                    let due = Pending::Assessment(fact.id().to_string());
                    self.born.insert(fact.id().to_string(), EntityId(cohort));
                    if let Some(Pending::Assessment(old)) =
                        self.pending.insert(EntityId(cohort), due)
                    {
                        self.born.remove(&old);
                    }
                }
            }
            crate::quest::MATERIALIZED => {
                if let (Some(individual), Some(cohort)) = (
                    field("individual").and_then(|id| u64::try_from(id).ok()),
                    field("cohort").and_then(|id| u64::try_from(id).ok()),
                ) && self.leave(EntityId(cohort), 1).is_ok()
                {
                    self.materialized
                        .insert(EntityId(individual), EntityId(cohort));
                }
            }
            demography::ASSESSED => {
                if let (Some(due), Some(outcome)) = (fact.causation(), Outcome::read(declared))
                    && let Some(cohort) = self.born.remove(due)
                {
                    let application = Pending::Application {
                        assessment: fact.id().to_string(),
                        outcome,
                    };
                    self.pending.insert(cohort, application);
                }
            }
            _ => {}
        }
    }

    /// Counts a departure the component made, told apart by its cause.
    fn count_departure(&mut self, cohort: EntityId, count: i64, cause: Option<&str>) {
        if let Some(evaluation) = self.evaluations.get_mut(&cohort)
            && matches!(&evaluation.awaiting,
                Awaiting::Departure { assessment, .. } if Some(assessment.as_str()) == cause)
        {
            evaluation.departed = count;
            evaluation.awaiting = Awaiting::Nothing;
        }
    }

    /// Takes into account a fact recorded after those the population was built from.
    pub(crate) fn follow(&mut self, fact: &Fact) {
        self.record_fact(fact)
            .expect("only accepted facts are recorded");
    }

    fn join(&mut self, cohort: EntityId, count: i64) -> Result<(), PopulationError> {
        let cohort = self
            .cohorts
            .get_mut(&cohort)
            .ok_or(PopulationError::UnknownCohort)?;
        cohort.headcount = cohort
            .headcount
            .checked_add(count)
            .ok_or(PopulationError::Overflow)?;
        Ok(())
    }

    fn cohort_mut(&mut self, cohort: EntityId) -> Result<&mut Cohort, PopulationError> {
        self.cohorts
            .get_mut(&cohort)
            .ok_or(PopulationError::UnknownCohort)
    }

    /// Adults leave a cohort, by departure or movement: the births it may still catch up leave
    /// with them.
    fn leave(&mut self, cohort: EntityId, count: i64) -> Result<(), PopulationError> {
        let leaving = self.cohort_mut(cohort)?;
        let before = leaving.headcount;
        leaving.headcount = remaining(before, count)?;
        if let Some(carried) = self.carried.get_mut(&cohort) {
            carried.leave(count, before);
        }
        Ok(())
    }
}

impl RegionState for Population {
    fn apply(&mut self, fact: &Fact) -> Result<(), ApplyError> {
        self.record_fact(fact)
            .map_err(|error| ApplyError(error.code()))
    }
}
