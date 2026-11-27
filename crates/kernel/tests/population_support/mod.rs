//! The population facts of a test world, for the acceptance steps and the technical
//! guarantees of `specs/noyau/cohortes.md`. Every name and value here is test data.

#![allow(dead_code)]

use kernel::{EntityId, FactPayload, Kernel, LedgerDirection, Population, SubmitError, replay};

use crate::market_support::ledger_reason;

/// The organization in power at the station of the tests.
pub const ORGANIZATION: &str = "test_authority";
/// Ledger reason of a declared headcount, named by the specification.
pub const INITIAL: &str = "population.initial";
/// Ledger reasons of the movements of the tests.
pub const ARRIVAL: &str = "test.arrival";
pub const DEPARTURE: &str = "test.departure";

/// The ledger reasons of the population, with their direction.
pub const REASONS: [(&str, LedgerDirection); 3] = [
    (INITIAL, LedgerDirection::Creation),
    (ARRIVAL, LedgerDirection::Creation),
    (DEPARTURE, LedgerDirection::Destruction),
];

/// Defines the ledger reasons of the population, after those of the market.
pub fn define_population_reasons(kernel: &mut Kernel) {
    for (reason, direction) in REASONS {
        let fact = ledger_reason(reason, direction);
        kernel.record_world_fact(0, fact).expect("a new reason");
    }
}

pub fn good(code: i64) -> FactPayload {
    FactPayload::MarketGoodDefined {
        good: code,
        designation: format!("good.{code}"),
        unit: "unit.test".into(),
        reason: "test".into(),
    }
}

pub fn place(id: u64) -> FactPayload {
    FactPayload::PlaceCreationCompleted {
        place: EntityId(id),
        enclosing_place: None,
        name: None,
        reason: "test".into(),
    }
}

pub fn organization(id: u64, name: &str) -> FactPayload {
    FactPayload::OrganizationDeclared {
        organization: EntityId(id),
        name: name.into(),
        organization_type: "test".into(),
    }
}

pub fn authority(place: u64, organization: &str) -> FactPayload {
    FactPayload::PlaceAuthorityDeclared {
        place: EntityId(place),
        organization: organization.into(),
    }
}

pub fn category(code: i64, organization: &str) -> FactPayload {
    FactPayload::PopulationCategoryDefined {
        category: code,
        designation: format!("population.{code}"),
        organization: organization.into(),
        reason: "test".into(),
    }
}

pub fn consumption(category: i64, good: i64, per_thousand: i64, period_ms: i64) -> FactPayload {
    FactPayload::PopulationConsumptionDefined {
        category,
        good,
        per_thousand,
        period_ms,
        reason: "test".into(),
    }
}

pub fn cohort(id: u64, station: u64, category: i64, headcount: i64) -> FactPayload {
    FactPayload::CohortDeclared {
        cohort: EntityId(id),
        station: EntityId(station),
        category,
        headcount,
    }
}

pub fn moved(from: u64, to: u64, count: i64) -> FactPayload {
    FactPayload::CohortMembersMoved {
        from: EntityId(from),
        to: EntityId(to),
        count,
    }
}

pub fn entered(cohort: u64, count: i64) -> FactPayload {
    FactPayload::CohortMembersEntered {
        cohort: EntityId(cohort),
        count,
        ledger_reason: ARRIVAL.into(),
    }
}

pub fn left(cohort: u64, count: i64) -> FactPayload {
    FactPayload::CohortMembersLeft {
        cohort: EntityId(cohort),
        count,
        ledger_reason: DEPARTURE.into(),
    }
}

pub fn record(kernel: &mut Kernel, tick: u64, fact: FactPayload) -> Result<(), SubmitError> {
    kernel.record_world_fact(tick, fact).map(drop)
}

/// The population a full replay of the log gives.
pub fn population(kernel: &Kernel) -> Population {
    replay(Population::default(), kernel.fact_log()).expect("replay")
}
