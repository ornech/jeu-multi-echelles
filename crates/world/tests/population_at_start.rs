//! The population at the start of the world (`specs/noyau/cohortes.md`, section 5). CH-T04 is
//! carried by the database tests (`crates/world_db/tests/database.rs`).

use std::path::Path;

use kernel::{Cohort, EntityId, Fact, FactPayload, Kernel, Population, TickDuration, replay};
use world::{Layout, Sources, load_sources, read_sources};

const PERIOD_MS: u64 = 604_800_000;
const STATION: i64 = 1;
const GOODS: [i64; 2] = [1, 2];

fn sources() -> Sources {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    read_sources(&Layout::under(&root)).expect("the files are readable")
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
        ("organization.declared", 1),
        ("population.category.defined", 2),
        ("population.consumption.defined", 4),
        ("place.authority.declared", 1),
        ("cohort.declared", 2),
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
    let cohort = |category, headcount| Cohort {
        station: EntityId(1),
        category,
        headcount,
    };
    assert_eq!(population.cohort(EntityId(33)), Some(&cohort(1, 40_000)));
    assert_eq!(population.cohort(EntityId(34)), Some(&cohort(2, 10_000)));

    let weeks = 52;
    let tick = weeks * PERIOD_MS / TickDuration::REGION_DEFAULT_MS;
    kernel.advance_to(tick).expect("advance");
    let demands: Vec<(i64, i64)> = payloads(&kernel, "market.period.due")
        .into_iter()
        .map(|p| match p {
            FactPayload::Declared(due) => {
                assert_eq!(due.fields["station"], STATION);
                (due.fields["good"], due.fields["reference_demand"])
            }
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(demands.len(), 2 * 52);
    for good in GOODS {
        let of_good = demands.iter().filter(|(g, _)| *g == good);
        assert!(of_good.clone().all(|(_, demand)| *demand == 57_000));
        assert_eq!(of_good.count(), 52);
    }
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
    for payload in payloads(&kernel, "market.period.due") {
        let FactPayload::Declared(due) = payload else {
            panic!("{payload:?}");
        };
        assert_eq!(due.fields["reference_demand"], 57_000);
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
    assert_eq!(names.len(), 3);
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
