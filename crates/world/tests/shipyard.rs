//! What the shipyards sell on the starting world, bought by the player where the game starts:
//! payment, delivery at a free dock, command, trade-in of the former vessel, refusals.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use kernel::{EntityId, Intent, IntentBody, IntentRejection, Kernel};
use starting_world::Sources;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The starting files, the player's opening balance replaced by `milli` thousandths.
fn sources(milli: i64) -> Sources {
    let mut files = Sources::read(
        &root().join("data/monde-depart"),
        &root().join("data/catalogue"),
    )
    .expect("the starting files");
    files.settlement = files
        .settlement
        .lines()
        .map(|line| match line.starts_with("solde_du_joueur = ") {
            true => format!("solde_du_joueur = {milli}\n"),
            false => format!("{line}\n"),
        })
        .collect();
    files
}

fn load(milli: i64) -> (Kernel, EntityId) {
    let loaded = world::starting::load_files(&root(), &sources(milli)).expect("the world loads");
    let character = loaded
        .kernel
        .controlled_character(&loaded.accounts[0])
        .expect("a played character");
    (loaded.kernel, character)
}

/// The player with enough to buy every vessel on sale.
fn rich() -> (Kernel, EntityId) {
    static WORLD: OnceLock<(Kernel, EntityId)> = OnceLock::new();
    WORLD.get_or_init(|| load(1_000_000_000)).clone()
}

fn vessel_of(kernel: &Kernel, character: EntityId) -> EntityId {
    kernel.vessel_view(character).expect("aboard").vessel
}

/// The module of the port where the counter `shop` stands.
fn counter(kernel: &Kernel, station: EntityId, shop: &str) -> u32 {
    let layout: serde_json::Value =
        serde_json::from_str(kernel.place_layout(station).expect("a port").1).unwrap();
    layout["modules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|module| {
            module["function"] == shop
                || module["places"]
                    .as_array()
                    .is_some_and(|places| places.iter().any(|place| place == shop))
        })
        .expect("the counter stands in the port")["id"]
        .as_u64()
        .unwrap() as u32
}

fn submit(
    kernel: &mut Kernel,
    character: EntityId,
    id: &str,
    body: IntentBody,
) -> Result<(), IntentRejection> {
    kernel
        .submit_intent(
            2,
            &Intent {
                intent_id: id.into(),
                character,
                session_character: character,
                body,
            },
        )
        .map(|_| ())
}

/// The player in front of the seller: the port, and the counter's module.
fn at_the_counter(kernel: &mut Kernel, character: EntityId) -> (EntityId, u32) {
    let station = kernel.moored_at(vessel_of(kernel, character)).unwrap();
    let shop = kernel.vessel_offers().next().unwrap().1.shop.clone();
    let module = counter(kernel, station, &shop);
    let body = IntentBody::StationPresence {
        module,
        x_mm: 1000,
        y_mm: 1000,
        armed: false,
        present: true,
    };
    submit(kernel, character, "arrival", body).unwrap();
    (station, module)
}

fn refused(result: Result<(), IntentRejection>) -> &'static str {
    match result {
        Err(IntentRejection::Shipyard(reason)) => reason,
        other => panic!("{other:?}"),
    }
}

/// The offers from the cheapest: identifier and price, in the unit of the ledger.
fn offers(kernel: &Kernel) -> Vec<(u64, i64)> {
    let unit = 10_i64.pow(kernel.credit_unit().unwrap().1 as u32);
    let mut offers: Vec<_> = kernel
        .vessel_offers()
        .map(|(id, offer)| (id, offer.price_credits as i64 * unit))
        .collect();
    offers.sort_by_key(|(_, price)| *price);
    offers
}

#[test]
fn every_offer_of_the_catalogue_is_delivered_and_the_former_vessel_is_kept() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(
        &std::fs::read_to_string(root().join("data/catalogue/offre_de_vaisseau.json")).unwrap(),
    )
    .unwrap();
    let (start, character) = rich();
    assert_eq!(offers(&start).len(), rows.len());
    for (offer, price) in offers(&start) {
        let mut kernel = start.clone();
        kernel.advance_to(1).unwrap();
        let snapshot = kernel.snapshot(1).unwrap();
        let former = vessel_of(&kernel, character);
        let (station, module) = at_the_counter(&mut kernel, character);
        let before = kernel.credit_balance(character).unwrap();
        let port_before = kernel.credit_balance(station).unwrap();
        let order = || IntentBody::VesselOrder {
            module,
            offer,
            trade_in: false,
        };
        submit(&mut kernel, character, "purchase", order()).unwrap();
        // The same order sent again is recognised, so the server does not pay it twice.
        let status = |body| {
            let resent = Intent {
                intent_id: "purchase".into(),
                character,
                session_character: character,
                body,
            };
            matches!(kernel.intent_status(&resent), kernel::IntentStatus::Same(_))
        };
        assert!(status(order()));
        assert!(!status(IntentBody::VesselOrder {
            module,
            offer,
            trade_in: true,
        }));
        let bought = vessel_of(&kernel, character);
        assert_ne!(bought, former);
        assert_eq!(kernel.moored_at(bought), Some(station));
        assert_eq!(kernel.vessel_owner(bought), Some(character));
        assert_eq!(kernel.moored_at(former), Some(station), "it keeps its dock");
        assert_eq!(kernel.vessel_owner(former), Some(character));
        assert_eq!(kernel.credit_balance(character), Some(before - price));
        assert_eq!(kernel.credit_balance(station), Some(port_before + price));

        // The former vessel is there to be commanded again.
        let command = |vessel| IntentBody::VesselCommand { module, vessel };
        assert_eq!(
            refused(submit(&mut kernel, character, "same", command(bought))),
            "shipyard.already_commanded"
        );
        submit(&mut kernel, character, "back", command(former)).unwrap();
        assert_eq!(vessel_of(&kernel, character), former);

        // The world goes on, and its facts rebuild the same one.
        kernel.advance_to(10).unwrap();
        let log = kernel.fact_log().clone();
        let head = log.head();
        let restored = Kernel::restore(&snapshot, log, head).expect("replayed");
        assert_eq!(vessel_of(&restored, character), former);
        assert_eq!(restored.vessel_owner(bought), Some(character));
        assert_eq!(restored.moored_at(bought), Some(station));
    }
}

#[test]
fn a_traded_vessel_pays_half_of_what_its_class_sells_for() {
    let (mut kernel, character) = rich();
    let former = vessel_of(&kernel, character);
    let (station, module) = at_the_counter(&mut kernel, character);
    let before = kernel.credit_balance(character).unwrap();
    // The player starts with a vessel of the cheapest class.
    let (cheapest, new) = offers(&kernel)[0];
    let (offer, price) = offers(&kernel)[1];
    let order = |offer| IntentBody::VesselOrder {
        module,
        offer,
        trade_in: true,
    };
    submit(&mut kernel, character, "trade", order(offer)).unwrap();
    assert_ne!(vessel_of(&kernel, character), former);
    assert_eq!(kernel.vessel_owner(former), Some(station));
    assert_eq!(
        kernel.credit_balance(character),
        Some(before - (price - new / 2))
    );
    assert_eq!(
        refused(submit(&mut kernel, character, "down", order(cheapest))),
        "shipyard.trade_in_above_price"
    );
    let command = IntentBody::VesselCommand {
        module,
        vessel: former,
    };
    assert_eq!(
        refused(submit(&mut kernel, character, "back", command)),
        "shipyard.not_owner"
    );
    kernel.advance_to(10).unwrap();
}

#[test]
fn an_order_without_the_means_or_away_from_the_counter_changes_nothing() {
    let (mut kernel, character) = load(500_000);
    let vessel = vessel_of(&kernel, character);
    let before = kernel.credit_balance(character);
    let (cheapest, _) = offers(&kernel)[0];
    let order = |module, offer| IntentBody::VesselOrder {
        module,
        offer,
        trade_in: false,
    };
    assert_eq!(
        refused(submit(&mut kernel, character, "far", order(0, cheapest))),
        "shipyard.not_present"
    );
    let (_, module) = at_the_counter(&mut kernel, character);
    assert_eq!(
        refused(submit(
            &mut kernel,
            character,
            "poor",
            order(module, cheapest)
        )),
        "shipyard.insufficient_funds"
    );
    assert_eq!(
        refused(submit(
            &mut kernel,
            character,
            "odd",
            order(module, u64::MAX)
        )),
        "shipyard.unknown_offer"
    );
    assert_eq!(vessel_of(&kernel, character), vessel);
    assert_eq!(kernel.credit_balance(character), before);
}
