//! The population at the start of the world (`specs/noyau/cohortes.md`, section 5, and the data
//! of `specs/regles/depart-pour-privation.md` and `specs/regles/demographie.md`). CH-T04 is
//! carried by the database tests (`crates/world_db/tests/database.rs`).

use std::path::Path;

use kernel::{Cohort, EntityId, Fact, FactPayload, Kernel, Population, TickDuration, replay};
use serde_json::Value;
use world::{Cause, Layout, LoadError, Sources, load_sources, read_sources};

const PERIOD_MS: u64 = 604_800_000;
const STATION: i64 = 1;
const COLONY: i64 = 42;
const GOODS: [i64; 2] = [1, 2];
/// What the cohorts of each station ask for at the first deadline, of each consumed good.
const REFERENCE_DEMANDS: [(i64, i64); 2] = [(STATION, 57_000), (COLONY, 11_400)];

fn sources() -> Sources {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut sources = read_sources(&Layout::under(&root)).expect("the files are readable");
    // Quest requesters leave their cohort (QC-R4): they stay out of these counts.
    sources.catalogue.remove("gabarit_de_quete");
    sources.catalogue.remove("recompenser");
    sources
}

fn loaded() -> Kernel {
    load_sources("r1", &sources()).expect("the reference world loads")
}

fn payloads<'a>(kernel: &'a Kernel, fact_type: &'a str) -> Vec<&'a FactPayload> {
    kernel
        .fact_log()
        .iter()
        .map(Fact::payload)
        .filter(|p| p.fact_type() == fact_type)
        .collect()
}

/// CH-T01
#[test]
fn ch_t01_the_reference_world_loads_its_population_and_sets_the_reference_demand() {
    let mut kernel = loaded();
    for (fact_type, count) in [
        ("organization.declared", 2),
        ("population.category.defined", 2),
        ("population.consumption.defined", 4),
        ("place.authority.declared", 2),
        ("cohort.declared", 4),
        ("cohort.children.declared", 4),
    ] {
        assert_eq!(payloads(&kernel, fact_type).len(), count, "{fact_type}");
    }
    match payloads(&kernel, "organization.declared")[0] {
        FactPayload::OrganizationDeclared {
            organization,
            name,
            organization_type,
        } => assert_eq!(
            (*organization, name.as_str(), organization_type.as_str()),
            (EntityId(35), "regie_test_b1", "test")
        ),
        other => panic!("{other:?}"),
    }
    let population = replay(Population::default(), kernel.fact_log()).expect("replay");
    let cohort = |category, headcount, children| Cohort {
        station: EntityId(1),
        category,
        headcount,
        children,
    };
    let workers = cohort(1, 36_000, 8_000);
    let managers = cohort(2, 9_000, 2_000);
    assert_eq!(population.cohort(EntityId(33)), Some(&workers));
    assert_eq!(population.cohort(EntityId(34)), Some(&managers));

    let weeks = 52;
    let tick = weeks * PERIOD_MS / TickDuration::REGION_DEFAULT_MS;
    kernel.advance_to(tick).expect("advance");
    let demands: Vec<(i64, i64, i64)> = payloads(&kernel, "market.period.due")
        .into_iter()
        .map(|p| match p {
            FactPayload::Declared(due) => (
                due.fields["station"],
                due.fields["good"],
                due.fields["reference_demand"],
            ),
            other => panic!("{other:?}"),
        })
        .collect();
    // Three lines per station, a year of weeks.
    assert_eq!(demands.len(), 6 * 52);
    for (station, demand) in REFERENCE_DEMANDS {
        for good in GOODS {
            let mut of_line = demands
                .iter()
                .filter(|(s, g, _)| (*s, *g) == (station, good));
            assert_eq!(of_line.next(), Some(&(station, good, demand)));
            assert_eq!(of_line.count(), 51);
        }
    }
}

/// DM-T08: each station of the reference world asks for what its cohorts consume at its first
/// deadline, and every headcount moves by less than 1 % in 52 weeks.
#[test]
fn dm_t08_the_reference_population_is_nearly_stable_for_a_year() {
    let mut kernel = loaded();
    let counts = |kernel: &Kernel| -> Vec<i64> {
        replay(Population::default(), kernel.fact_log())
            .expect("replay")
            .cohorts()
            .flat_map(|(_, cohort)| [cohort.headcount, cohort.children])
            .collect()
    };
    let start = counts(&kernel);
    assert_eq!(
        start,
        [36_000, 8_000, 9_000, 2_000, 7_200, 1_600, 1_800, 400]
    );
    for week in 1..=52 {
        let tick = week * PERIOD_MS / TickDuration::REGION_DEFAULT_MS;
        let reactions = kernel.advance_to(tick).expect("advance");
        assert!(reactions.errors.is_empty(), "{:?}", reactions.errors);
        if week == 1 {
            assert_reference_demands(&kernel);
        }
        for (now, initial) in counts(&kernel).into_iter().zip(&start) {
            assert!(
                (now - initial).abs() * 100 < *initial,
                "week {week}: {now} for {initial}"
            );
        }
    }
    assert_eq!(payloads(&kernel, "cohort.demography.applied").len(), 4 * 52);
    assert_ne!(counts(&kernel), start);
}

/// CH-I4 at the start: the value of the lines is ignored where cohorts consume.
#[test]
fn the_value_of_a_line_is_ignored_in_a_populated_station() {
    let mut s = sources();
    for line in &mut s.world.get_mut("ligne_de_marche").expect("the lines").rows {
        line["consommation_de_reference"] = 1.into();
    }
    let mut kernel = load_sources("r1", &s).expect("the world loads");
    kernel
        .advance_to(PERIOD_MS / TickDuration::REGION_DEFAULT_MS)
        .expect("advance");
    assert_reference_demands(&kernel);
}

/// The demand of every line of a consumed good is that of the cohorts of its station.
fn assert_reference_demands(kernel: &Kernel) {
    let mut read = 0;
    for payload in payloads(kernel, "market.period.due") {
        let FactPayload::Declared(due) = payload else {
            panic!("{payload:?}");
        };
        if !GOODS.contains(&due.fields["good"]) {
            continue;
        }
        let station = due.fields["station"];
        let found = (station, due.fields["reference_demand"]);
        assert!(REFERENCE_DEMANDS.contains(&found), "{found:?}");
        read += 1;
    }
    assert_eq!(read, 4);
}

/// The demography data of the reference world: parameters, reasons and the active rule.
#[test]
fn the_reference_world_loads_its_demography_data() {
    let kernel = loaded();
    let parameters: Vec<[i64; 8]> = payloads(&kernel, "population.demography.defined")
        .into_iter()
        .map(|payload| match payload {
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
                assert_eq!(birth_reason, "population.birth");
                assert_eq!(death_reason, "population.death");
                [
                    *category,
                    *birth_rate,
                    *death_rate,
                    *childhood_years,
                    *child_consumption,
                    *birth_crisis_threshold,
                    *recoverable_share,
                    *catch_up_rate,
                ]
            }
            other => panic!("{other:?}"),
        })
        .collect();
    // Categories by ascending identifier: managers before workers.
    assert_eq!(
        parameters,
        [
            [2, 15, 12, 18, 500, 50, 500, 10],
            [1, 15, 12, 18, 500, 150, 500, 10]
        ]
    );
}

/// The departure data of the reference world: parameters, weights and the active rule.
#[test]
fn the_reference_world_loads_its_departure_data_and_nobody_leaves_in_a_year() {
    let mut kernel = loaded();
    let parameters: Vec<[i64; 6]> = payloads(&kernel, "population.departure.defined")
        .into_iter()
        .map(|payload| match payload {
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
                assert_eq!(departure_reason, "population.emigration");
                [
                    *category,
                    *rank,
                    *unrest_threshold,
                    *departure_threshold,
                    *departure_rate,
                    *contagion,
                ]
            }
            other => panic!("{other:?}"),
        })
        .collect();
    // Categories by ascending identifier: managers before workers.
    assert_eq!(
        parameters,
        [[2, 1, 50, 150, 50, 0], [1, 1, 150, 300, 30, 0]]
    );
    assert_eq!(payloads(&kernel, "population.weight.defined").len(), 4);

    let tick = 52 * PERIOD_MS / TickDuration::REGION_DEFAULT_MS;
    let reactions = kernel.advance_to(tick).expect("advance");
    assert!(reactions.errors.is_empty(), "{:?}", reactions.errors);
    assert_eq!(payloads(&kernel, "cohort.period.due").len(), 4 * 52);
    assert_eq!(payloads(&kernel, "cohort.departure.assessed").len(), 4 * 52);
    assert_eq!(payloads(&kernel, "cohort.members.left").len(), 0);
}

fn category<'a>(sources: &'a mut Sources, id: &str) -> &'a mut serde_json::Map<String, Value> {
    sources
        .world
        .get_mut("categorie_de_population")
        .expect("the categories")
        .rows
        .iter_mut()
        .find(|row| row["id"] == id)
        .and_then(Value::as_object_mut)
        .expect("a category")
}

fn refusal(sources: &Sources) -> LoadError {
    load_sources("r1", sources).expect_err("a refused world")
}

const DEPARTURE_COLUMNS: [&str; 6] = [
    "rang_de_service",
    "seuil_de_troubles",
    "seuil_de_depart",
    "rythme_de_depart",
    "poids_de_contagion",
    "motif_de_depart",
];

/// A category gives its six departure columns or none.
#[test]
fn partial_departure_columns_are_refused() {
    for column in DEPARTURE_COLUMNS {
        let mut s = sources();
        let id = s.world["categorie_de_population"].rows[0]["id"]
            .as_str()
            .expect("an id")
            .to_string();
        category(&mut s, &id).remove(column);
        let error = refusal(&s);
        assert!(matches!(error.cause, Cause::FactMalformed), "{error:?}");
        let at = error.location.expect("a location");
        assert_eq!(at.column.as_deref(), Some(column));
    }
}

const DEMOGRAPHY_COLUMNS: [&str; 9] = [
    "taux_de_naissance",
    "taux_de_mort",
    "annees_d_enfance",
    "consommation_d_un_enfant",
    "seuil_de_crise_des_naissances",
    "part_rattrapable",
    "rythme_de_rattrapage",
    "motif_de_naissance",
    "motif_de_mort",
];

/// A category gives its nine demography columns or none.
#[test]
fn partial_demography_columns_are_refused() {
    for column in DEMOGRAPHY_COLUMNS {
        let mut s = sources();
        let id = s.world["categorie_de_population"].rows[0]["id"]
            .as_str()
            .expect("an id")
            .to_string();
        category(&mut s, &id).remove(column);
        let error = refusal(&s);
        assert!(matches!(error.cause, Cause::FactMalformed), "{error:?}");
        let at = error.location.expect("a location");
        assert_eq!(at.column.as_deref(), Some(column));
    }
}

/// In a station, every consuming category leaves or none does.
#[test]
fn a_station_mixing_categories_with_and_without_departure_is_refused() {
    let mut s = sources();
    let id = s.world["categorie_de_population"].rows[0]["id"]
        .as_str()
        .expect("an id")
        .to_string();
    // The demography goes too: it requires the departure data.
    for column in DEPARTURE_COLUMNS.iter().chain(&DEMOGRAPHY_COLUMNS) {
        category(&mut s, &id).remove(*column);
    }
    s.world
        .get_mut("cohorte")
        .expect("the cohorts")
        .rows
        .iter_mut()
        .for_each(|row| {
            row.as_object_mut().expect("a row").remove("enfants");
        });
    match refusal(&s).cause {
        Cause::Genesis(refused) => {
            assert_eq!(refused.code(), Some("population_missing_departure"));
        }
        other => panic!("{other:?}"),
    }
}

/// CH-I6: the loader and the kernel name no category and no organization of the data.
#[test]
fn ch_i6_the_code_names_no_category_and_no_organization() {
    let s = sources();
    let names: Vec<String> = [("categorie_de_population", "id"), ("organisation", "nom")]
        .iter()
        .flat_map(|(table, column)| s.world[*table].rows.iter().map(move |row| (row, column)))
        .map(|(row, column)| format!("\"{}\"", row[*column].as_str().expect("a name")))
        .collect();
    assert_eq!(names.len(), 4);
    let mut read = 0;
    for directory in ["src", "../kernel/src"] {
        let mut pending = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join(directory)];
        while let Some(path) = pending.pop() {
            if path.is_dir() {
                let entries = std::fs::read_dir(&path).expect("a readable directory");
                pending.extend(entries.map(|e| e.expect("an entry").path()));
            } else if !path.ends_with("tests.rs") {
                let text = std::fs::read_to_string(&path).expect("a source file");
                for name in &names {
                    assert!(!text.contains(name), "{name} in {}", path.display());
                }
                read += 1;
            }
        }
    }
    assert!(read > 10);
}
