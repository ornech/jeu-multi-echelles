//! The population facts of a test world, for the acceptance steps and the technical
//! guarantees of `specs/noyau/cohortes.md`. Every name and value here is test data.

#![allow(dead_code)]

use kernel::{
    EntityId, FactPayload, FactTypeDefinition, Kernel, LedgerDirection, Population, SubmitError,
    TypeRef, replay,
};

use crate::market_support::{ledger_reason, rule_file};

/// The organization in power at the station of the tests.
pub const ORGANIZATION: &str = "test_authority";
/// Ledger reason of a declared headcount, named by the convention of the tests.
pub const INITIAL: &str = "population.initial";
/// Ledger reasons of the movements of the tests.
pub const ARRIVAL: &str = "test.arrival";
pub const DEPARTURE: &str = "test.departure";
pub const BIRTH: &str = "test.birth";
pub const DEATH: &str = "test.death";

/// The ledger reasons of the population, with their direction.
pub const REASONS: [(&str, LedgerDirection); 5] = [
    (INITIAL, LedgerDirection::Creation),
    (ARRIVAL, LedgerDirection::Creation),
    (DEPARTURE, LedgerDirection::Destruction),
    (BIRTH, LedgerDirection::Creation),
    (DEATH, LedgerDirection::Destruction),
];

/// Defines the ledger reasons of the population, after those of the market, then the
/// convention that names the reason of a declared headcount.
pub fn define_population_reasons(kernel: &mut Kernel) {
    for (reason, direction) in REASONS {
        let fact = ledger_reason(reason, direction);
        kernel.record_world_fact(0, fact).expect("a new reason");
    }
    kernel
        .record_world_fact(0, convention())
        .expect("a new convention");
}

/// The population convention of the tests: [`INITIAL`] names the reason of a declared headcount.
pub fn convention() -> FactPayload {
    FactPayload::PopulationConventionDefined {
        initial_reason: INITIAL.into(),
        reason: "test".into(),
    }
}

pub fn good(code: i64) -> FactPayload {
    FactPayload::MarketGoodDefined {
        good: code,
        designation: format!("good.{code}"),
        unit: "unit.test".into(),
        freight_tariff: 1_000,
        reason: "test".into(),
    }
}

pub fn place(id: u64) -> FactPayload {
    FactPayload::PlaceCreationCompleted {
        place: EntityId(id),
        enclosing_place: None,
        name: None,
        reason: "test".into(),
        docks: None,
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

/// The departure data of a category: rank, unrest and departure thresholds, rate, contagion.
pub fn departure(category: i64, values: [i64; 5]) -> FactPayload {
    let [
        rank,
        unrest_threshold,
        departure_threshold,
        departure_rate,
        contagion,
    ] = values;
    FactPayload::PopulationDepartureDefined {
        category,
        rank,
        unrest_threshold,
        departure_threshold,
        departure_rate,
        contagion,
        departure_reason: DEPARTURE.into(),
        reason: "test".into(),
    }
}

pub fn weight(category: i64, good: i64, weight: i64) -> FactPayload {
    FactPayload::PopulationWeightDefined {
        category,
        good,
        weight,
        reason: "test".into(),
    }
}

/// The demography of a category: births and deaths per thousand and per year, years of
/// childhood, consumption of a child, birth crisis threshold, recoverable share and catch-up.
pub fn demography(category: i64, values: [i64; 7]) -> FactPayload {
    let [
        birth_rate,
        death_rate,
        childhood_years,
        child_consumption,
        birth_crisis_threshold,
        recoverable_share,
        catch_up_rate,
    ] = values;
    FactPayload::PopulationDemographyDefined {
        category,
        birth_rate,
        death_rate,
        childhood_years,
        child_consumption,
        birth_crisis_threshold,
        recoverable_share,
        catch_up_rate,
        birth_reason: BIRTH.into(),
        death_reason: DEATH.into(),
        reason: "test".into(),
    }
}

pub fn children(cohort: u64, children: i64) -> FactPayload {
    FactPayload::CohortChildrenDeclared {
        cohort: EntityId(cohort),
        children,
    }
}

/// The fact types of the departures, from `schemas/facts/`.
pub fn departure_types() -> Vec<FactTypeDefinition> {
    types(&Population::fact_types())
}

/// The fact types of the demography, from `schemas/facts/`.
pub fn demography_types() -> Vec<FactTypeDefinition> {
    types(&Population::demography_fact_types())
}

fn types(facts: &[TypeRef]) -> Vec<FactTypeDefinition> {
    facts
        .iter()
        .map(|fact| {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
                "../../schemas/facts/{}.v{}.schema.json",
                fact.name, fact.version
            ));
            let schema = std::fs::read_to_string(&path).expect("a schema");
            rule_loader::load_fact_type(&schema).expect("loadable schema")
        })
        .collect()
}

/// Records the types of the departures and the rule of `regles/`.
pub fn record_departure_rule(kernel: &mut Kernel) {
    kernel
        .record_rules(0, departure_types(), vec![rule_file("cohort_departure")])
        .expect("admitted batch");
}

/// Records the types of the demography and the rule of `regles/`.
pub fn record_demography_rule(kernel: &mut Kernel) {
    kernel
        .record_rules(0, demography_types(), vec![rule_file("cohort_demography")])
        .expect("admitted batch");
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
