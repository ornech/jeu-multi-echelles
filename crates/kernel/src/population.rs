//! Population of the stations: organizations, the social categories they define and the
//! cohorts, whose headcounts set the reference demand of their station market
//! (specs/noyau/cohortes.md). At the end of a period it measures the privation of each
//! cohort; a rule says who wants to leave, and the component makes them leave
//! (specs/regles/depart-pour-privation.md). It names no organization, category or good: the
//! data says which ones.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde::Serialize;

use crate::catalog::Catalog;
use crate::creation::EntityKind;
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

/// Ledger reason under which a declared headcount is created.
const INITIAL_REASON: &str = "population.initial";

/// Why the population refused a fact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopulationError {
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
}

impl PopulationError {
    /// Error code of the specifications of the cohorts and of the departures.
    pub fn code(self) -> &'static str {
        match self {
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
    /// Residents who left because of it.
    departed: i64,
    unrest: Option<i64>,
    awaiting: Awaiting,
}

/// Residents of one category in one station.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Cohort {
    pub station: EntityId,
    pub category: i64,
    pub headcount: i64,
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

    /// Whether only the component records facts of this type.
    pub(crate) fn is_component_type(fact: &TypeRef) -> bool {
        fact.name == PERIOD_DUE
    }

    /// The unrest level of a cohort at its last evaluation; `None` before the first
    /// assessment.
    pub fn unrest(&self, cohort: EntityId) -> Option<i64> {
        self.evaluations.get(&cohort)?.unrest
    }

    /// The reference demand the consuming cohorts of a station give for a good; `None` when
    /// the station has none (section 3.2).
    pub fn reference_demand(&self, station: i64, good: i64) -> Option<i64> {
        let station = EntityId(u64::try_from(station).ok()?);
        self.demand(station, good)
            .map(|demand| demand.expect("every accepted fact keeps the demand in range"))
    }

    /// One rounding, on the sum.
    fn demand(&self, station: EntityId, good: i64) -> Option<Result<i64, PopulationError>> {
        let mut consuming = self
            .cohorts
            .values()
            .filter(|cohort| cohort.station == station)
            .filter_map(|cohort| {
                let consumption = self.consumptions.get(&(cohort.category, good))?;
                // Two 64-bit integers: their product fits 128 bits.
                Some(i128::from(cohort.headcount) * i128::from(consumption.per_thousand))
            })
            .peekable();
        consuming.peek()?;
        Some(
            consuming
                .try_fold(0_i128, i128::checked_add)
                .and_then(|sum| i64::try_from(sum / RESIDENTS).ok())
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
        self.cohorts
            .values()
            .filter(|cohort| cohort.station == station)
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

    /// In each station, the consumed lines reach their deadlines together.
    fn deadlines_match(&self, market: &Market) -> Result<(), PopulationError> {
        let stations: BTreeSet<EntityId> = self.cohorts.values().map(|c| c.station).collect();
        for station in stations {
            let Ok(number) = i64::try_from(station.0) else {
                continue;
            };
            let deadlines: BTreeSet<Option<i64>> = self
                .consumed_in(station)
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
            for cohort in self.cohorts.values().filter(|c| c.station == station) {
                if let (Some(departure), Some(consumption)) = (
                    self.departures.get(&cohort.category),
                    self.consumptions.get(&(cohort.category, *good)),
                ) {
                    // Every accepted fact keeps the demand of the station in range.
                    *needs.entry(departure.rank).or_default() +=
                        i128::from(cohort.headcount) * i128::from(consumption.per_thousand);
                }
            }
            let mut left = i128::from(*consumed);
            for (rank, sum) in needs {
                let need = sum / RESIDENTS;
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
        self.cohorts
            .iter()
            .filter(|(_, cohort)| cohort.station == place)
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

    /// The departure the assessment of a cohort calls for, with the identifier of that
    /// assessment: every candidate leaves, as far as the cohort has residents.
    pub(crate) fn departure_due(&self, cohort: i64) -> Option<(String, FactPayload)> {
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
            let left = FactPayload::CohortMembersLeft {
                cohort: id,
                count,
                ledger_reason: departure.departure_reason.clone(),
            };
            (assessment.clone(), left)
        })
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
                        .cohorts
                        .values()
                        .any(|c| c.station == *station && c.category == *category)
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
                around.ledger_reason(INITIAL_REASON, LedgerDirection::Creation)?;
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
        // A headcount or a demand out of range refuses the fact, the state unchanged.
        let mut next = self.clone();
        next.record(payload)?;
        next.demands_fit()?;
        next.departures_whole()?;
        next.deadlines_match(around.market)
    }

    /// Applies an accepted fact.
    fn record(&mut self, payload: &FactPayload) -> Result<(), PopulationError> {
        match payload {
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
                };
                self.cohorts.insert(*cohort, declared);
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
                if let (Some(cohort), Some(headcount)) = (
                    field("cohort").and_then(|id| u64::try_from(id).ok()),
                    field("headcount"),
                ) {
                    let evaluation = Evaluation {
                        tick: fact.tick(),
                        headcount,
                        departed: 0,
                        unrest: None,
                        awaiting: Awaiting::Assessment(fact.id().to_string()),
                    };
                    self.evaluations.insert(EntityId(cohort), evaluation);
                }
            }
            DEPARTURE_ASSESSED => {
                let answered = self.evaluations.values_mut().find(|evaluation| {
                    matches!(&evaluation.awaiting,
                        Awaiting::Assessment(due) if Some(due.as_str()) == fact.causation())
                });
                if let (Some(evaluation), Some(candidates), Some(unrest)) =
                    (answered, field("candidates"), field("unrest"))
                {
                    evaluation.unrest = Some(unrest);
                    evaluation.awaiting = Awaiting::Departure {
                        assessment: fact.id().to_string(),
                        candidates,
                    };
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

    fn leave(&mut self, cohort: EntityId, count: i64) -> Result<(), PopulationError> {
        let cohort = self
            .cohorts
            .get_mut(&cohort)
            .ok_or(PopulationError::UnknownCohort)?;
        cohort.headcount = cohort
            .headcount
            .checked_sub(count)
            .filter(|left| *left >= 0)
            .ok_or(PopulationError::InsufficientHeadcount)?;
        Ok(())
    }

    /// The population a sequence of recorded facts gives.
    pub(crate) fn from_facts<'a>(
        facts: impl Iterator<Item = &'a Fact>,
    ) -> Result<Self, PopulationError> {
        let mut population = Self::default();
        for fact in facts {
            population.record_fact(fact)?;
        }
        Ok(population)
    }
}

impl RegionState for Population {
    fn apply(&mut self, fact: &Fact) -> Result<(), ApplyError> {
        self.record_fact(fact)
            .map_err(|error| ApplyError(error.code()))
    }
}
