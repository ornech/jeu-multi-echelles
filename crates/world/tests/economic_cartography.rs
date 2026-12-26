use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use world::starting;

fn repository() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository")
}

#[test]
fn starting_world_imports_the_quantified_economic_cartography() {
    let mut loaded = starting::load(&repository()).expect("starting world");
    let places = loaded.sources.world["lieu"]
        .rows
        .iter()
        .filter(|row| row["etablissement"].is_string())
        .count();
    let market_lines = loaded.sources.world["ligne_de_marche"].rows.len();

    assert_eq!(places, 59);
    assert_eq!(loaded.sources.catalogue["bien"].rows.len(), 22);
    assert!(market_lines > 7, "the cartography must add market lines");
    assert!(
        loaded.sources.world["ligne_de_marche"]
            .rows
            .iter()
            .any(|row| row["source"] == "cartographie-economique-t0.json")
    );
    loaded.kernel.advance_to(563).expect("contract publication");
    let mut contracts = Vec::new();
    for (station, _) in loaded.kernel.stations() {
        contracts.extend(loaded.kernel.local_delivery_contracts(station));
    }
    let ids = contracts
        .iter()
        .map(|contract| contract.contract)
        .collect::<BTreeSet<_>>();
    assert_eq!(
        contracts.len(),
        ids.len(),
        "contract identifiers must be unique"
    );
    // The parts the carriers of the world already took are contracts of their own.
    let offers = contracts
        .iter()
        .filter(|contract| loaded.kernel.delivery_part(contract.contract).is_none())
        .count();
    assert_eq!(
        offers, 702,
        "the component state is the single source for visible contracts"
    );
    assert!(contracts.iter().all(|contract| contract.quantity > 0));
    // Each generated offer pays its quantity at the tariff between the two freight zones, and
    // a large shortage is covered by several offers.
    let world = &loaded.sources.world;
    let zone = |station: kernel::EntityId| {
        world["lieu_de_fret"]
            .rows
            .iter()
            .find(|row| row["desservir_en_fret"].as_u64() == Some(station.0))
            .and_then(|row| row["zone"].as_i64())
            .expect("every station has a freight zone")
    };
    let tariff = |from: i64, to: i64| {
        world["tarif_de_zone"]
            .rows
            .iter()
            .find(|row| {
                let pair = (row["premiere_zone"].as_i64(), row["seconde_zone"].as_i64());
                pair == (Some(from), Some(to)) || pair == (Some(to), Some(from))
            })
            .and_then(|row| row["tarif"].as_i64())
            .expect("every pair of zones has a tariff")
    };
    let mut offers = BTreeMap::new();
    for contract in contracts
        .iter()
        .filter(|contract| contract.contract.0 != 900_000_000_000)
    {
        assert_eq!(
            contract.payment,
            contract.quantity * tariff(zone(contract.offer_station), zone(contract.destination)),
            "{contract:?}"
        );
        *offers
            .entry((contract.destination, contract.good))
            .or_insert(0) += 1;
    }
    assert!(offers.values().any(|count| *count > 1), "{offers:?}");
    for contract in &contracts {
        let issuer = loaded
            .kernel
            .delivery_issuer(contract.contract)
            .expect("every offer has an issuer");
        if contract.contract.0 != 900_000_000_000 {
            assert_eq!(
                Some(issuer),
                loaded.kernel.station_organization(contract.destination),
                "automatic offer records the purchasing station authority"
            );
        }
    }
    assert!(contracts.iter().all(|contract| {
        loaded
            .kernel
            .delivery_contract(contract.contract)
            .map(|_| ())
            .is_some()
    }));
    let historical = contracts
        .iter()
        .find(|contract| contract.contract.0 == 900_000_000_000)
        .expect("historical contract");
    assert_eq!(
        loaded.kernel.delivery_schedule(historical.contract),
        Some(kernel::ContractSchedule {
            published_at: 0,
            acceptance_deadline: 10_080,
            expires_at: 20_160,
        })
    );
    loaded.kernel.advance_to(10_080).expect("industrial cycle");
    let events: Vec<_> = loaded
        .kernel
        .fact_log()
        .iter()
        .filter_map(|fact| match fact.payload() {
            kernel::FactPayload::Declared(declared)
                if declared.fact.name.starts_with("industry.") =>
            {
                Some(declared.fact.name.as_str())
            }
            _ => None,
        })
        .collect();
    assert!(events.contains(&"industry.cycle.due"));
    assert!(events.contains(&"industry.input.consumed"));
    assert!(events.contains(&"industry.production.applied"));
    let production = loaded
        .kernel
        .fact_log()
        .iter()
        .filter_map(|fact| match fact.payload() {
            kernel::FactPayload::Declared(declared)
                if declared.fact.name == "industry.production.applied" =>
            {
                Some(declared)
            }
            _ => None,
        })
        .next()
        .expect("production projection");
    assert!(
        production.fields["effective_capacity"] <= production.fields["nominal_capacity"],
        "effective capacity cannot exceed nominal capacity"
    );
}

/// The ports on the ground of the Earth trade with orbit week after week: they once had no
/// market, then lost every order to the cheaper stocks of Mars.
#[test]
fn every_port_on_the_ground_keeps_offers_and_receives_goods() {
    let mut loaded = starting::load(&repository()).expect("starting world");
    let figures: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(
            repository().join("data/monde-depart/economie-quantification-t0.json"),
        )
        .expect("figures"),
    )
    .expect("json");
    let ports: Vec<kernel::EntityId> = loaded.sources.world["lieu"]
        .rows
        .iter()
        .filter(|row| {
            row["etablissement"]
                .as_str()
                .is_some_and(|name| figures["echanges_avec_la_terre"].get(name).is_some())
        })
        .map(|row| kernel::EntityId(row["id"].as_u64().expect("id")))
        .collect();
    assert_eq!(ports.len(), 9);
    let period = 10_080;
    for week in 0..4 {
        loaded
            .kernel
            .advance_to(60 + week * period)
            .expect("a market period");
        let mut published = BTreeSet::new();
        let mut ordered = BTreeSet::new();
        for fact in loaded.kernel.fact_log().iter() {
            let kernel::FactPayload::Declared(declared) = fact.payload() else {
                continue;
            };
            if fact.tick() == 60 + week * period
                && declared.fact.name == "delivery.contract.declared"
            {
                published.insert(declared.fields["offer_station"]);
                ordered.insert(declared.fields["destination"]);
            }
        }
        for port in &ports {
            let port = i64::try_from(port.0).expect("id");
            assert!(
                published.contains(&port),
                "no offer at {port} in week {week}"
            );
            assert!(
                week > 0 || ordered.contains(&port),
                "nothing ordered by {port}"
            );
        }
    }
}
