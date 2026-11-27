//! Population of the stations: organizations, the social categories they define and the
//! cohorts, whose headcounts set the reference demand of their station market
//! (specs/noyau/cohortes.md). It names no organization, category or good: the data says which
//! ones.

use alloc::collections::BTreeMap;
use alloc::string::String;
use serde::Serialize;

use crate::catalog::Catalog;
use crate::creation::EntityKind;
use crate::fact::{EntityId, Fact, FactPayload};
use crate::ledger::LedgerDirection;
use crate::market::{Market, as_pairs};
use crate::snapshot::{ApplyError, RegionState};

/// Consumption is given for this many residents.
const RESIDENTS: i128 = 1_000;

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
}

impl PopulationError {
    /// Error code of the specification, section 3.4.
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
        next.demands_fit()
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
            population.record(fact.payload())?;
        }
        Ok(population)
    }
}

impl RegionState for Population {
    fn apply(&mut self, fact: &Fact) -> Result<(), ApplyError> {
        self.record(fact.payload())
            .map_err(|error| ApplyError(error.code()))
    }
}
