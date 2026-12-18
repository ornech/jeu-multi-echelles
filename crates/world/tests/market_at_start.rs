//! The station market at the start of the world (`specs/noyau/marche-au-lancement.md`,
//! section 5). ML-T04 between the database and the files is carried by WD-T01
//! (`crates/world_db/tests/database.rs`); the write guard of ML-T06 by
//! `crates/kernel/tests/write_guard.rs`.

use std::collections::BTreeMap;
use std::path::Path;

use kernel::{
    Cargo, Claim, ClaimParams, ClaimValue, Credit, DeclaredFact, DeliveryContracts, Distress,
    EntityId, Fact, FactLog, FactPayload, Flight, GenesisError, Industry, Intent, IntentBody,
    Kernel, Market, Population, Relations, Rescue, Snapshot, SubmitError, Supply, TickDuration,
    TypeRef, WorldTime, replay, replay_from_snapshot,
};
use serde_json::{Value, json};
use world::{Cause, Layout, LoadError, Sources, build_facts, load_sources, read_sources};

const PERIOD_MS: u64 = 604_800_000;
const STATION: i64 = 1;
const COLONY: i64 = 42;
const TEXTILE: i64 = 1;
const SUGAR: i64 = 2;
const METAL: i64 = 3;

fn sources() -> Sources {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut sources = read_sources(&Layout::under(&root)).expect("the files are readable");
    // The daily quest draws are not part of the market: they stay out of these counts.
    sources.catalogue.remove("gabarit_de_quete");
    sources.catalogue.remove("recompenser");
    sources
}

fn loaded(sources: &Sources) -> Kernel {
    load_sources("r1", sources).expect("the reference world loads")
}

fn tick_of_period(period: u64) -> u64 {
    period * PERIOD_MS / TickDuration::REGION_DEFAULT_MS
}

fn advanced(periods: u64) -> Kernel {
    let mut kernel = loaded(&sources());
    let reactions = kernel.advance_to(tick_of_period(periods)).expect("advance");
    assert_eq!(reactions, kernel::Reactions::default());
    kernel
}

fn market(kernel: &Kernel) -> Market {
    replay(Market::default(), kernel.fact_log()).expect("replay")
}

fn payloads<'a>(kernel: &'a Kernel, fact_type: &'a str) -> Vec<&'a FactPayload> {
    kernel
        .fact_log()
        .iter()
        .map(Fact::payload)
        .filter(|p| p.fact_type() == fact_type)
        .collect()
}

fn row<'a>(sources: &'a mut Sources, table: &str, id: &Value) -> &'a mut Value {
    let tables = if sources.catalogue.contains_key(table) {
        &mut sources.catalogue
    } else {
        &mut sources.world
    };
    tables
        .get_mut(table)
        .and_then(|t| t.rows.iter_mut().find(|r| &r["id"] == id))
        .unwrap_or_else(|| panic!("{table} {id}"))
}

/// ML-T01
#[test]
fn ml_t01_the_reference_world_loads_its_market_in_the_described_order() {
    let kernel = loaded(&sources());
    assert!(kernel.fact_log().iter().all(|f| f.tick() == 0));
    let types: Vec<&str> = kernel.fact_log().iter().map(Fact::fact_type).collect();
    let mut families = types.clone();
    families.dedup();
    let start = families
        .iter()
        .position(|t| *t == "ledger.reason.defined")
        .expect("ledger reasons");
    assert_eq!(
        families[start..start + 23],
        [
            "ledger.reason.defined",
            "market.good.defined",
            "ledger.unit.defined",
            "credit.convention.defined",
            "cargo.convention.defined",
            "population.convention.defined",
            "cargo.container.format.defined",
            "handling.convention.defined",
            "flight.convention.defined",
            "flight.limit.defined",
            "distress.nature.defined",
            "rescue.response.defined",
            "organization.declared",
            "population.category.defined",
            "population.consumption.defined",
            "population.departure.defined",
            "population.weight.defined",
            "population.demography.defined",
            "fact_type.defined",
            "rule.defined",
            "delivery.terms.defined",
            "retention.duration.defined",
            "retention.kind.defined",
        ]
    );
    // The catalogue: definitions, among them the values a vessel class declares.
    assert!(
        families[..start]
            .iter()
            .all(|t| t.ends_with(".defined") || *t == "vessel.class.property.declared"),
        "{:?}",
        &families[..start]
    );
    assert_eq!(families[start + 23], "place.creation.completed");
    assert_eq!(
        families[families.len() - 10..],
        [
            "market.line.declared",
            "place.authority.declared",
            "cohort.declared",
            "cohort.children.declared",
            "cargo.container.declared",
            "credit.account.opened",
            "credit.owner_account.opened",
            "vessel.tank.filled",
            "supply.service.declared",
            "rescue.service.declared",
        ]
    );
    assert_eq!(payloads(&kernel, "ledger.reason.defined").len(), 11);
    assert_eq!(payloads(&kernel, "market.good.defined").len(), 22);
    let rules: Vec<(String, u64)> = payloads(&kernel, "rule.defined")
        .into_iter()
        .map(|p| match p {
            FactPayload::RuleDefined(rule) => (rule.key.clone(), rule.version),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        rules,
        [
            ("station_demand".into(), 1),
            ("station_price".into(), 1),
            ("cohort_departure".into(), 1),
            ("cohort_demography".into(), 1),
            ("supply_departure".into(), 1),
            ("supply_container".into(), 1)
        ]
    );
    let lines: Vec<(i64, i64)> = payloads(&kernel, "market.line.declared")
        .into_iter()
        .map(|p| match p {
            FactPayload::Declared(line) => (line.fields["station"], line.fields["good"]),
            other => panic!("{other:?}"),
        })
        .collect();
    // By line identifier.
    let expected = [
        (STATION, TEXTILE, 228_000),
        (STATION, SUGAR, 228_000),
        (COLONY, TEXTILE, 45_600),
        (COLONY, SUGAR, 45_600),
        (COLONY, METAL, 456_000),
        (STATION, METAL, 228_000),
    ];
    assert_eq!(lines, expected.map(|(station, good, _)| (station, good)));
    let market = market(&kernel);
    for (station, good, stock) in expected {
        let line = market.line(station, good).expect("a line");
        assert_eq!((line.stock, line.price), (stock, 15_000));
    }
}

/// ML-T02: B1 produces neither textile nor sugar, the shuttle brings both from the colony; each
/// price has barely moved.
#[test]
fn ml_t02_after_a_year_textile_and_sugar_have_barely_moved_at_b1() {
    let market = market(&advanced(52));
    assert_eq!(market.line(STATION, TEXTILE).unwrap().price, 15_012);
    assert_eq!(market.line(STATION, SUGAR).unwrap().price, 15_012);
}

#[test]
fn autonomous_publication_does_not_wait_for_a_transport_candidate() {
    let kernel = advanced(1);
    assert!(
        payloads(&kernel, "delivery.contract.declared").len() > 1,
        "the T0 contract must be joined by autonomous publications"
    );
}

/// ML-T03 (ML-I1)
#[test]
fn ml_t03_the_log_alone_gives_the_market_again() {
    let start = loaded(&sources());
    let end = advanced(52);
    let mut log = FactLog::new("r1");
    let append = |log: &mut FactLog, fact: &Fact| {
        log.append_caused_by(
            fact.tick(),
            fact.executor(),
            fact.causation().map(String::from),
            fact.payload().clone(),
        )
        .expect("same order");
    };
    for fact in start.fact_log().iter() {
        append(&mut log, fact);
    }
    let state = replay(Market::default(), &log).expect("the start");
    let snapshot = Snapshot::take(&mut log, 0, WorldTime(0), &state).expect("snapshot");
    for fact in end.fact_log().iter().skip(start.fact_log().len()) {
        append(&mut log, fact);
    }
    let resumed = replay_from_snapshot(&snapshot, &log).expect("from the snapshot");
    assert_eq!(resumed, market(&end));
    assert_ne!(resumed, state);
}

/// ML-T04 (ML-I2)
#[test]
fn ml_t04_the_same_data_and_advance_give_the_same_log() {
    assert_eq!(advanced(52).fact_log(), advanced(52).fact_log());
}

fn refusal(sources: &Sources) -> LoadError {
    load_sources("r1", sources).expect_err("the data must be refused")
}

fn genesis_code(error: &LoadError) -> Option<&'static str> {
    match &error.cause {
        Cause::Genesis(refused) => refused.code(),
        _ => None,
    }
}

/// The refusal of a genesis built by hand, which gives no kernel.
fn refused_facts(facts: Vec<FactPayload>) -> GenesisError {
    Kernel::from_genesis("r1", facts).expect_err("the facts must be refused")
}

fn reference_facts() -> Vec<FactPayload> {
    build_facts(&sources()).expect("facts")
}

/// The reference facts with the field `name` of the first line set to `value`.
fn with_line_field(name: &str, value: i64) -> Vec<FactPayload> {
    let mut facts = reference_facts();
    let line = facts
        .iter_mut()
        .find_map(|f| match f {
            FactPayload::Declared(line) if line.fact.name == "market.line.declared" => Some(line),
            _ => None,
        })
        .expect("a line");
    line.fields.insert(name.to_string(), value);
    facts
}

/// ML-T05: the codes of the kernel.
#[test]
fn ml_t05_the_kernel_refuses_a_double_definition_and_a_line_of_nothing() {
    let mut facts = reference_facts();
    let reason = facts
        .iter()
        .position(|f| f.fact_type() == "ledger.reason.defined")
        .unwrap();
    facts.insert(reason, facts[reason].clone());
    assert_eq!(refused_facts(facts).code(), Some("ledger_reason_exists"));

    // Two goods with the same code.
    let mut s = sources();
    row(&mut s, "bien", &json!("sugar"))["code"] = json!(TEXTILE);
    assert_eq!(genesis_code(&refusal(&s)), Some("market_good_exists"));

    let unknown_good = with_line_field("good", 99);
    assert_eq!(
        refused_facts(unknown_good).code(),
        Some("market_unknown_good")
    );
    // A character is not a place, and no entity has the second identifier.
    for station in [3, 9_999, -1] {
        let facts = with_line_field("station", station);
        assert_eq!(
            refused_facts(facts).code(),
            Some("market_unknown_station"),
            "{station}"
        );
    }
}

/// ML-T05: the refusals of the component and of the admission stop the launch too.
#[test]
fn ml_t05_the_refusals_of_the_component_and_of_the_admission_stop_the_launch() {
    let mut s = sources();
    row(&mut s, "ligne_de_marche", &json!(31))["duree_de_periode"] = json!(1);
    assert_eq!(genesis_code(&refusal(&s)), Some("market_bad_period"));

    let mut s = sources();
    s.catalogue.remove("motif_comptable");
    // The population cites ledger reasons: without them, nobody lives here.
    for table in [
        "cohorte",
        "consommation_par_habitant",
        "categorie_de_population",
    ] {
        s.world.remove(table);
    }
    assert_eq!(genesis_code(&refusal(&s)), Some("unknown_reason"));

    let mut facts = reference_facts();
    let rule = facts
        .iter()
        .position(|f| f.fact_type() == "rule.defined")
        .unwrap();
    facts.insert(rule, facts[rule].clone());
    assert!(matches!(
        refused_facts(facts),
        GenesisError::Submission {
            cause: SubmitError::Admission(_),
            ..
        }
    ));
}

/// ML-T05: the codes of the loader.
#[test]
fn ml_t05_the_loader_refuses_an_incomplete_line_and_an_unavailable_rule() {
    let columns = [
        "stock_initial",
        "prix_initial",
        "production_par_periode",
        "duree_de_periode",
        "premiere_echeance",
        "consommation_de_reference",
        "prix_de_reference",
        "sensibilite_de_la_consommation",
        "couverture",
        "sensibilite_du_prix",
    ];
    for column in columns {
        let mut s = sources();
        row(&mut s, "ligne_de_marche", &json!(32))
            .as_object_mut()
            .unwrap()
            .remove(column);
        let error = refusal(&s);
        assert_eq!(error.cause.id(), "market_incomplete_line", "{column}");
        let location = error.location.unwrap();
        assert_eq!(location.line, Some(2));
        assert_eq!(location.column.as_deref(), Some(column));
    }

    let unavailable = |s: &Sources| assert_eq!(refusal(s).cause.id(), "world_rule_unavailable");
    let demand = json!("station_demand");
    let mut s = sources();
    s.definitions.rules.remove("station_demand");
    unavailable(&s);
    let mut s = sources();
    row(&mut s, "regle_active", &demand)["version"] = json!(2);
    unavailable(&s);
    // The file of one rule holds another one.
    let mut s = sources();
    let other = s.definitions.rules["station_price"].clone();
    s.definitions.rules.insert("station_demand".into(), other);
    unavailable(&s);

    // A file the rule loader refuses keeps the code of that loader.
    let mut s = sources();
    s.definitions.rules.get_mut("station_demand").unwrap().text = "[".into();
    assert_eq!(refusal(&s).cause.id(), "toml_invalide");
    let mut s = sources();
    s.definitions
        .fact_schemas
        .remove("market.period.due.v1")
        .unwrap();
    let error = refusal(&s);
    assert_eq!(error.cause, Cause::Unreadable);
    assert!(
        error
            .location
            .unwrap()
            .file
            .ends_with("market.period.due.v1.schema.json")
    );
}

/// ML-I5 and section 3.3: a rule absent from the table stays out of the world.
#[test]
fn only_the_active_rules_enter_the_world() {
    let mut s = sources();
    assert!(s.definitions.rules.len() > 2);
    s.catalogue.remove("regle_active");
    let kernel = loaded(&s);
    assert!(payloads(&kernel, "rule.defined").is_empty());
    // The types of the market, industry, population, cargo, credit, flight, distress, supply and
    // rescue components enter all the same.
    assert_eq!(
        payloads(&kernel, "fact_type.defined").len(),
        Market::fact_types().len()
            + Industry::fact_types().len()
            + Population::fact_types().len()
            + Population::demography_fact_types().len()
            + Cargo::fact_types().len()
            + Credit::fact_types().len()
            + Flight::fact_types().len()
            + Distress::fact_types().len()
            + Supply::fact_types().len()
            + Rescue::fact_types().len()
            + DeliveryContracts::fact_types().len()
            + Relations::fact_types().len()
    );
}

/// ML-T06 (ML-I4): a genesis admits no market fact but the declaration of a line.
#[test]
fn ml_t06_a_genesis_refuses_every_other_market_fact() {
    for fact in Market::fact_types() {
        if fact.name == "market.line.declared" {
            continue;
        }
        let mut facts = reference_facts();
        let index = facts.len();
        facts.push(FactPayload::Declared(DeclaredFact {
            fact: TypeRef {
                name: fact.name.clone(),
                version: fact.version,
            },
            fields: BTreeMap::new(),
        }));
        assert_eq!(
            refused_facts(facts),
            GenesisError::NotAGenesisFact { index },
            "{}",
            fact.name
        );
    }
}

fn departure(id: &str) -> Intent {
    let (alma, vessel, logbook) = (EntityId(3), EntityId(5), EntityId(6));
    let params: ClaimParams = [
        ("vessel", ClaimValue::Entity(vessel)),
        ("base", ClaimValue::Text("B1".to_string())),
    ]
    .into_iter()
    .map(|(n, v)| (n.to_string(), v))
    .collect();
    Intent {
        intent_id: id.to_string(),
        character: alma,
        session_character: alma,
        body: IntentBody::LogbookEntryAdd {
            logbook,
            category: "navigation".to_string(),
            claim: Claim {
                claim_type: "vessel.departure.occurred".to_string(),
                params,
            },
        },
    }
}

/// ML-T07
#[test]
fn ml_t07_an_intention_after_a_deadline_records_the_deadline_first() {
    let mut kernel = loaded(&sources());
    let start = kernel.fact_log().len();
    let tick = tick_of_period(1) + 5;
    kernel
        .submit_intent(tick, &departure("i-1"))
        .expect("accepted");
    let recorded: Vec<(&str, u64)> = kernel
        .fact_log()
        .iter()
        .skip(start)
        .map(|f| (f.fact_type(), f.tick()))
        .collect();
    let (entry, recorded_deadlines) = recorded.split_last().expect("facts");
    let deadlines: Vec<_> = recorded_deadlines
        .iter()
        .copied()
        .filter(|(fact_type, _)| !fact_type.starts_with("delivery."))
        .collect();
    assert_eq!(*entry, ("logbook.entry.recorded", tick));
    // Station after station, four facts per line, then two per cohort for its departure and
    // three for its demography; then the call of the carrier, all at the tick of the deadline.
    assert_eq!(deadlines.len(), 6 * 4 + 4 * 5 + 2);
    assert!(deadlines.iter().all(|(_, at)| *at == tick_of_period(1)));
    for station in deadlines[..44].chunks(22) {
        assert!(station[..12].iter().all(|(t, _)| t.starts_with("market.")));
        assert!(station[12..].iter().all(|(t, _)| t.starts_with("cohort.")));
    }
    assert_eq!(
        [deadlines[44].0, deadlines[45].0],
        ["supply.call.due", "supply.call.assessed"]
    );
    // The same deadlines as a plain advance (MS-I6).
    let market_of_advance = market(&advanced(1));
    assert_eq!(market(&kernel), market_of_advance);
}

/// Section 3.5: a tick before the last fact is refused and records nothing.
#[test]
fn an_advance_to_an_earlier_tick_is_refused() {
    let mut kernel = advanced(2);
    let before = kernel.fact_log().clone();
    assert!(matches!(
        kernel.advance_to(tick_of_period(1)),
        Err(SubmitError::Log(_))
    ));
    assert_eq!(kernel.fact_log(), &before);
}

/// Section 6: no line, no deadline reached, ten years at once.
#[test]
fn an_advance_records_exactly_the_deadlines_reached() {
    let mut s = sources();
    s.world.remove("ligne_de_marche");
    // A cohort requires a line for every good it consumes.
    s.world.remove("cohorte");
    let mut empty = loaded(&s);
    let start = empty.fact_log().len();
    empty.advance_to(tick_of_period(10)).expect("advance");
    assert_eq!(empty.fact_log().len(), start);

    let mut kernel = loaded(&sources());
    let start = kernel.fact_log().len();
    kernel.advance_to(tick_of_period(1) - 1).expect("advance");
    assert_eq!(kernel.fact_log().len(), start);

    let decade = advanced(520);
    assert_eq!(payloads(&decade, "market.period.due").len(), 6 * 520);
}

/// ML-I5: the loader and the kernel name no active rule and no good of the data.
#[test]
fn ml_i5_the_code_names_no_rule_and_no_good() {
    let s = sources();
    let ids: Vec<String> = ["regle_active", "bien"]
        .iter()
        .flat_map(|table| &s.catalogue[*table].rows)
        .map(|row| format!("\"{}\"", row["id"].as_str().expect("an identifier")))
        .collect();
    assert_eq!(ids.len(), 28);
    let mut read = 0;
    for directory in ["src", "../kernel/src"] {
        let mut pending = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join(directory)];
        while let Some(path) = pending.pop() {
            if path.is_dir() {
                let entries = std::fs::read_dir(&path).expect("a readable directory");
                pending.extend(entries.map(|e| e.expect("an entry").path()));
            } else if !path.ends_with("tests.rs") {
                let text = std::fs::read_to_string(&path).expect("a source file");
                let code = &text[..text.find("#[cfg(test)]").unwrap_or(text.len())];
                for id in &ids {
                    assert!(!code.contains(id.as_str()), "{}: {id}", path.display());
                }
                read += 1;
            }
        }
    }
    assert!(read > 10);
}
