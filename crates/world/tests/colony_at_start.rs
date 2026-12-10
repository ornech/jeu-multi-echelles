//! CN-T04 to CN-T06 (`specs/noyau/colonie-et-navette.md`, section 7): the reference world loads
//! the colony, the third good, the shuttle and its supply service, and lives ten years without
//! a player.

use std::collections::BTreeMap;
use std::path::Path;

use kernel::{EntityId, Fact, FactPayload, Kernel, Market, TickDuration, VesselState, replay};
use serde_json::json;
use world::{Cause, Layout, LoadError, Sources, load_sources, read_sources};

const WEEK_MS: u64 = 604_800_000;
const B1: u64 = 1;
const COLONY: u64 = 42;
const SHUTTLE: u64 = 44;
const REGIE: u64 = 35;
const METAL: i64 = 3;
const ACCOUNT: i64 = 10_000_000_000;

fn sources() -> Sources {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    read_sources(&Layout::under(&root)).expect("the files are readable")
}

fn world() -> Kernel {
    load_sources("r1", &sources()).expect("the reference world loads")
}

/// The fields of each fact of a declared type, with its tick, in log order.
fn declared<'a>(kernel: &'a Kernel, name: &str) -> Vec<(u64, &'a BTreeMap<String, i64>)> {
    kernel
        .fact_log()
        .iter()
        .filter_map(|fact| match fact.payload() {
            FactPayload::Declared(d) if d.fact.name == name => Some((fact.tick(), &d.fields)),
            _ => None,
        })
        .collect()
}

/// CN-T04: the two places, the three goods, the shuttle and its service.
#[test]
fn cn_t04_the_reference_world_loads_the_colony_the_shuttle_and_its_service() {
    let kernel = world();
    let goods: Vec<i64> = kernel
        .fact_log()
        .iter()
        .filter_map(|fact| match fact.payload() {
            FactPayload::MarketGoodDefined { good, .. } => Some(*good),
            _ => None,
        })
        .collect();
    // The catalogue holds 22 goods since the quantified T0 cartography; the colony's three
    // goods come first.
    assert_eq!(goods.len(), 22);
    assert_eq!(goods[..3], [1, 2, METAL]);
    let market = replay(Market::default(), kernel.fact_log()).expect("replay");
    for station in [B1, COLONY] {
        let station = i64::try_from(station).unwrap();
        for good in goods[..3].iter().copied() {
            assert!(market.line(station, good).is_some(), "{station} {good}");
        }
    }
    assert_eq!(kernel.credit_balance(EntityId(COLONY)), Some(ACCOUNT));
    let berth = VesselState::Moored {
        station: EntityId(COLONY),
    };
    assert_eq!(kernel.vessel_state(EntityId(SHUTTLE)), Ok(berth));
    assert_eq!(kernel.fuel_on_board(EntityId(SHUTTLE), 0), Ok(24_000));
    let owner = kernel.fact_log().iter().any(|fact| {
        matches!(
            fact.payload(),
            FactPayload::VesselRegistrationCompleted { vessel, owner, .. }
                if *vessel == EntityId(SHUTTLE)
                    && *owner == kernel::Owner::Organisation(EntityId(REGIE))
        )
    });
    assert!(owner);
    let service: Vec<_> = declared(&kernel, "supply.service.declared")
        .into_iter()
        .map(|(tick, fields)| (tick, fields.clone()))
        .collect();
    let expected: BTreeMap<String, i64> = [
        ("vessel_id", 44),
        ("first_station", 42),
        ("second_station", 1),
        ("acceleration", 9_810),
        ("handling_ms", 900_000),
    ]
    .into_iter()
    .map(|(name, value)| (name.to_string(), value))
    .collect();
    assert_eq!(service, [(0, expected)]);
}

fn refusal(s: &Sources) -> LoadError {
    load_sources("r1", s).expect_err("the data must be refused")
}

/// CN-T04 (CN-I3): a service without status is refused.
#[test]
fn cn_t04_a_service_without_status_is_refused() {
    let mut s = sources();
    let table = s.world.get_mut("service_de_ravitaillement").expect("table");
    table.rows[0]
        .as_object_mut()
        .expect("a row")
        .remove("statut");
    let error = refusal(&s);
    assert_eq!(error.cause, Cause::ValueWithoutStatusOrSource, "{error:?}");
}

/// CN-T04 (CN-I4): a service of an unknown place, or of one place with itself, loads nothing.
#[test]
fn cn_t04_a_broken_service_is_refused() {
    let with_second_place = |place: u64| {
        let mut s = sources();
        let table = s.world.get_mut("service_de_ravitaillement").expect("table");
        table.rows[0]["second_lieu"] = json!(place);
        refusal(&s)
    };
    let error = with_second_place(9_999);
    assert_eq!(error.cause, Cause::DanglingReference, "{error:?}");
    let error = with_second_place(COLONY);
    let Cause::Genesis(refused) = &error.cause else {
        panic!("{error:?}");
    };
    assert_eq!(refused.code(), Some("supply_same_station"));
}

/// CN-T05 (CN-I4): same root and same data give the same log.
#[test]
fn cn_t05_the_same_root_and_data_give_the_same_log() {
    let year = 52 * WEEK_MS / TickDuration::REGION_DEFAULT_MS;
    let advanced = || {
        let mut kernel = world();
        kernel.advance_to(year).expect("advance");
        kernel
    };
    assert_eq!(advanced().fact_log(), advanced().fact_log());
}

/// CN-T06 (decision, section 5): ten years without a player.
#[test]
fn cn_t06_over_ten_years_the_shuttle_flies_and_nobody_leaves_for_want() {
    let mut kernel = world();
    let years = 520 * WEEK_MS / TickDuration::REGION_DEFAULT_MS;
    let reactions = kernel.advance_to(years).expect("advance");
    assert_eq!(reactions, kernel::Reactions::default());
    let flights = declared(&kernel, "vessel.destination.programmed");
    let last_year = years - years / 10;
    for destination in [B1, COLONY] {
        let destination = i64::try_from(destination).unwrap();
        let of_last_year = flights
            .iter()
            .filter(|(tick, f)| *tick >= last_year && f["destination"] == destination)
            .count();
        assert!(
            of_last_year > 0,
            "no flight to {destination} in the last year"
        );
    }
    assert!(declared(&kernel, "vessel.flight.exhausted").is_empty());
    let departures = kernel
        .fact_log()
        .iter()
        .map(Fact::fact_type)
        .filter(|t| matches!(*t, "cohort.members.left" | "cohort.children.left"))
        .count();
    assert_eq!(departures, 0);
    for station in [B1, COLONY] {
        let balance = kernel
            .credit_balance(EntityId(station))
            .expect("an account");
        assert!(balance > 0, "{station}: {balance}");
    }
    let total: i64 = [B1, COLONY]
        .map(|s| kernel.credit_balance(EntityId(s)).expect("an account"))
        .iter()
        .sum();
    assert_eq!(total, 2 * ACCOUNT);
}
