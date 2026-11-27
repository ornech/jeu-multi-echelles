//! Steps of the cohort scenarios (`cohortes.feature`), on top of the market steps: lines and
//! time advance are theirs.

use std::collections::BTreeMap;

use cucumber::{gherkin::Step, given, then, when};
use kernel::{EntityId, FactPayload, SubmitError};

use crate::population_support::{self as support, ORGANIZATION};
use crate::{KernelWorld, assert_conforms_to_schema, market_steps, market_support};

const STATION: u64 = 1;
/// The other organization of the scenarios.
const OTHER: &str = "other_authority";

/// State of the population scenarios.
#[derive(Debug, Default)]
pub struct Populations {
    /// Code of the last refused population fact.
    refusal: Option<&'static str>,
    /// The kernel has the departure types and rule.
    departures_ready: bool,
}

fn category(name: &str) -> i64 {
    match name {
        "travailleurs" => 1,
        "cadres" => 2,
        "mineurs" => 3,
        "foreurs" => 4,
        other => panic!("unknown category {other}"),
    }
}

/// Identifier of the cohort of a category in the station.
fn cohort_of(name: &str) -> u64 {
    100 + u64::try_from(category(name)).expect("positive")
}

fn record(world: &mut KernelWorld, fact: FactPayload) {
    support::record(&mut world.kernel, 0, fact).expect("accepted fact");
    let recorded = world.kernel.fact_log().iter().next_back().expect("a fact");
    assert_conforms_to_schema(recorded);
}

/// Submits a fact that may be refused, and keeps the code of the refusal.
fn submit(world: &mut KernelWorld, fact: FactPayload) {
    let before = world.kernel.fact_log().iter().count();
    world.populations.refusal = match support::record(&mut world.kernel, 0, fact) {
        Ok(()) => None,
        Err(SubmitError::Population(error)) => {
            assert_eq!(world.kernel.fact_log().iter().count(), before);
            Some(error.code())
        }
        Err(other) => panic!("unexpected error {other:?}"),
    };
}

#[given("une organisation d'essai au pouvoir dans la station")]
fn authority_at_the_station(world: &mut KernelWorld) {
    market_steps::ensure_market(world);
    support::define_population_reasons(&mut world.kernel);
    for fact in [
        support::place(STATION),
        support::good(market_steps::good("textile")),
        support::good(market_steps::good("sucre")),
        support::organization(35, ORGANIZATION),
        support::authority(STATION, ORGANIZATION),
    ] {
        record(world, fact);
    }
}

#[given("ces consommations de ses catégories pour 1000 habitants et par période")]
fn consumptions(world: &mut KernelWorld, step: &Step) {
    let table = step.table.as_ref().expect("a table");
    let titles = &table.rows[0];
    for row in &table.rows[1..] {
        let values: BTreeMap<&str, &str> = titles
            .iter()
            .map(String::as_str)
            .zip(row.iter().map(String::as_str))
            .collect();
        let code = category(values["catégorie"]);
        record(world, support::category(code, ORGANIZATION));
        for good in ["textile", "sucre"] {
            let quantity = values[good].parse().expect("an integer");
            let fact = support::consumption(
                code,
                market_steps::good(good),
                quantity,
                market_steps::PERIOD_MS,
            );
            record(world, fact);
        }
    }
}

#[given(regex = r"^une autre organisation qui définit des (mineurs)$")]
fn other_organization(world: &mut KernelWorld, name: String) {
    record(world, support::organization(37, OTHER));
    record(world, support::category(category(&name), OTHER));
}

#[given(regex = r"^des (foreurs) de l'organisation qui consomment un bien sans ligne$")]
fn category_without_line(world: &mut KernelWorld, name: String) {
    let code = category(&name);
    record(world, support::good(3));
    record(world, support::category(code, ORGANIZATION));
    record(
        world,
        support::consumption(code, 3, 1000, market_steps::PERIOD_MS),
    );
}

#[given(regex = r"^une cohorte de (\d+) (travailleurs|cadres) dans la station$")]
fn cohort_in_the_station(world: &mut KernelWorld, headcount: i64, name: String) {
    let fact = support::cohort(cohort_of(&name), STATION, category(&name), headcount);
    record(world, fact);
}

#[given(regex = r"^l'arrivée de (\d+) (travailleurs|cadres)$")]
fn arrival(world: &mut KernelWorld, count: i64, name: String) {
    record(world, support::entered(cohort_of(&name), count));
}

#[when(regex = r"^une autre cohorte de (\d+) (travailleurs) est déclarée dans la station$")]
fn second_cohort(world: &mut KernelWorld, headcount: i64, name: String) {
    let fact = support::cohort(200, STATION, category(&name), headcount);
    submit(world, fact);
}

#[when(regex = r"^une cohorte de (\d+) (\w+) est déclarée dans la station$")]
fn cohort_declared(world: &mut KernelWorld, headcount: i64, name: String) {
    let fact = support::cohort(cohort_of(&name), STATION, category(&name), headcount);
    submit(world, fact);
}

#[when(regex = r"^(\d+) (travailleurs) deviennent des (cadres)$")]
fn members_move(world: &mut KernelWorld, count: i64, from: String, to: String) {
    record(
        world,
        support::moved(cohort_of(&from), cohort_of(&to), count),
    );
}

#[when(regex = r"^(\d+) (travailleurs) quittent le monde$")]
fn members_leave(world: &mut KernelWorld, count: i64, name: String) {
    submit(world, support::left(cohort_of(&name), count));
}

#[then(regex = r"^la consommation de référence du (textile|sucre) à cette échéance est (\d+)$")]
fn reference_demand(world: &mut KernelWorld, name: String, expected: i64) {
    let wanted = market_steps::good(&name);
    let due = market_support::facts_of(&world.kernel, "market.period.due")
        .rfind(|fields| fields["good"] == wanted)
        .expect("a deadline");
    assert_eq!(due["reference_demand"], expected);
}

#[then(regex = r"^l'effectif des (\w+) est (\d+)$")]
fn headcount(world: &mut KernelWorld, name: String, expected: i64) {
    let population = support::population(&world.kernel);
    let cohort = population
        .cohort(EntityId(cohort_of(&name)))
        .expect("a cohort");
    assert_eq!(cohort.headcount, expected);
}

/// Parameters of departure, one category per row of the table.
fn departures(world: &mut KernelWorld, step: &Step) -> Vec<FactPayload> {
    if !world.populations.departures_ready {
        support::record_departure_rule(&mut world.kernel);
        world.populations.departures_ready = true;
    }
    let table = step.table.as_ref().expect("a table");
    let titles = &table.rows[0];
    table.rows[1..]
        .iter()
        .map(|row| {
            let values: BTreeMap<&str, &str> = titles
                .iter()
                .map(String::as_str)
                .zip(row.iter().map(String::as_str))
                .collect();
            let number = |title: &str| values[title].parse().expect("an integer");
            support::departure(
                category(values["catégorie"]),
                [
                    number("rang"),
                    number("seuil de troubles"),
                    number("seuil de départ"),
                    number("rythme"),
                    number("contagion"),
                ],
            )
        })
        .collect()
}

#[given("ces paramètres de départ")]
fn departure_parameters(world: &mut KernelWorld, step: &Step) {
    for fact in departures(world, step) {
        record(world, fact);
    }
}

#[when("ces paramètres de départ sont déclarés")]
fn departure_parameters_declared(world: &mut KernelWorld, step: &Step) {
    for fact in departures(world, step) {
        submit(world, fact);
    }
}

fn weights(world: &mut KernelWorld, name: &str, textile: i64, sugar: i64) {
    for (good, weight) in [("textile", textile), ("sucre", sugar)] {
        let fact = support::weight(category(name), market_steps::good(good), weight);
        record(world, fact);
    }
}

#[given("des poids égaux pour le textile et le sucre")]
fn equal_weights(world: &mut KernelWorld) {
    for name in ["travailleurs", "cadres"] {
        weights(world, name, 1, 1);
    }
}

#[given(regex = r"^(?:que )?les (travailleurs) pondèrent le textile à (\d+) et le sucre à (\d+)$")]
fn category_weights(world: &mut KernelWorld, name: String, textile: i64, sugar: i64) {
    weights(world, &name, textile, sugar);
}

#[when(regex = r"^les (travailleurs) pondèrent le textile à (-\d+)$")]
fn negative_weight(world: &mut KernelWorld, name: String, weight: i64) {
    let good = market_steps::good("textile");
    submit(world, support::weight(category(&name), good, weight));
}

#[then(regex = r"^la privation des (travailleurs|cadres) est (\d+)$")]
fn privation(world: &mut KernelWorld, name: String, expected: i64) {
    let wanted = i64::try_from(cohort_of(&name)).expect("a small identifier");
    let due = market_support::facts_of(&world.kernel, "cohort.period.due")
        .rfind(|fields| fields["cohort"] == wanted)
        .expect("an evaluation");
    assert_eq!(due["privation"], expected);
}

#[then(regex = r"^le niveau de troubles des (travailleurs|cadres) est (\d+)$")]
fn unrest(world: &mut KernelWorld, name: String, expected: i64) {
    let population = support::population(&world.kernel);
    assert_eq!(
        population.unrest(EntityId(cohort_of(&name))),
        Some(expected)
    );
}

#[then(
    regex = r#"^(?:la déclaration|le mouvement de population) est refusée? avec le motif "(\w+)"$"#
)]
fn refused(world: &mut KernelWorld, code: String) {
    assert_eq!(world.populations.refusal, Some(code.as_str()));
}
