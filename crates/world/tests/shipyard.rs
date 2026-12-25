//! What the shipyards sell on the starting world, bought by the player where the game starts:
//! payment, delivery at a free dock, command, trade-in of the former vessel, refusals.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use kernel::{EntityId, FactPayload, Intent, IntentBody, IntentRejection, Kernel};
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

/// What a vessel is worth in each of its properties.
fn properties(kernel: &Kernel, character: EntityId) -> Vec<(String, i64)> {
    let view = kernel.vessel_view(character).expect("aboard");
    let values = view.properties.into_iter();
    values
        .map(|property| (property.designation, property.value))
        .collect()
}

#[test]
fn every_part_on_sale_is_fitted_and_holds_the_vessel_at_its_berth() {
    let (mut start, character) = rich();
    start.advance_to(1).unwrap();
    let snapshot = start.snapshot(1).unwrap();
    let (station, module) = at_the_counter(&mut start, character);
    let mut fitted = std::collections::BTreeSet::new();
    for (vessel_offer, _) in offers(&start) {
        let mut owner = start.clone();
        let purchase = IntentBody::VesselOrder {
            module,
            offer: vessel_offer,
            trade_in: false,
        };
        submit(&mut owner, character, "vessel", purchase).unwrap();
        let vessel = vessel_of(&owner, character);
        for sold in owner.equipment_offer_views(character, station) {
            let mut kernel = owner.clone();
            let before = kernel.credit_balance(character).unwrap();
            let unit = 10_i64.pow(kernel.credit_unit().unwrap().1 as u32);
            let former = properties(&kernel, character);
            let order = IntentBody::EquipmentOrder {
                module,
                offer: sold.offer,
            };
            submit(&mut kernel, character, "parts", order.clone()).unwrap();
            assert_eq!(
                kernel.credit_balance(character),
                Some(before - sold.price_credits as i64 * unit)
            );
            assert!(!sold.changes.is_empty(), "{}", sold.designation);
            let now = properties(&kernel, character);
            let value = |all: &[(String, i64)], designation: &str| {
                let found = all.iter().find(|(known, _)| known == designation);
                found.map_or(0, |(_, value)| *value)
            };
            for change in &sold.changes {
                assert_eq!(value(&former, &change.designation), change.before);
                assert_eq!(value(&now, &change.designation), change.after);
            }

            // One work at a time, and no departure before its end.
            let until = kernel.fitting_until(character, 2).expect("at work");
            assert_eq!(until, 2 + u64::from(sold.fitting_ticks));
            assert_eq!(
                refused(submit(&mut kernel, character, "again", order.clone())),
                "shipyard.work_under_way"
            );
            let views = kernel.equipment_offer_views(character, station);
            let by_unit = |id| {
                let mut all = kernel.equipment_offers();
                all.any(|(known, offer)| known == id && offer.by_unit)
            };
            let again = views.iter().any(|other| other.offer == sold.offer);
            assert!(!again || by_unit(sold.offer), "{}", sold.designation);

            // The same parts come back from the facts.
            kernel.advance_to(10).unwrap();
            let log = kernel.fact_log().clone();
            let head = log.head();
            let restored = Kernel::restore(&snapshot, log, head).expect("replayed");
            assert_eq!(properties(&restored, character), now);
            assert_eq!(restored.fitting_until(character, until - 1), Some(until));
            assert_eq!(restored.fitting_until(character, until), None);
            assert_eq!(restored.moored_at(vessel), Some(station));
            fitted.insert(sold.offer);
        }
    }
    // Every offer but the parts the new vessels already carry.
    let left = start.equipment_offers().count() - fitted.len();
    assert!(!fitted.is_empty() && left <= 3, "{left} never on sale");
}

#[test]
fn former_parts_pay_half_of_their_new_price() {
    let (mut kernel, character) = rich();
    let (station, module) = at_the_counter(&mut kernel, character);
    let views = kernel.equipment_offer_views(character, station);
    let prices: std::collections::BTreeMap<u64, u64> = kernel
        .equipment_offers()
        .map(|(id, offer)| (id, offer.price_credits))
        .collect();
    let traded: Vec<_> = views
        .iter()
        .filter(|view| view.price_credits < prices[&view.offer] * view.parts)
        .collect();
    assert!(!traded.is_empty());
    for view in traded {
        let taken = prices[&view.offer] * view.parts - view.price_credits;
        let known = prices.values().any(|price| price / 2 * view.parts == taken);
        assert!(known, "{view:?}");
    }
    let order = |offer| IntentBody::EquipmentOrder { module, offer };
    let first = views[0].offer;
    assert_eq!(
        refused(submit(&mut kernel, character, "odd", order(u64::MAX))),
        "shipyard.unknown_offer"
    );
    submit(&mut kernel, character, "parts", order(first)).unwrap();
}

#[test]
fn parts_without_the_means_are_not_fitted() {
    let (mut kernel, character) = load(500_000);
    let (station, module) = at_the_counter(&mut kernel, character);
    let before = properties(&kernel, character);
    for view in kernel.equipment_offer_views(character, station) {
        let order = IntentBody::EquipmentOrder {
            module,
            offer: view.offer,
        };
        assert_eq!(
            refused(submit(&mut kernel, character, "poor", order)),
            "shipyard.insufficient_funds"
        );
    }
    assert_eq!(properties(&kernel, character), before);
    assert_eq!(kernel.fitting_until(character, 2), None);
}

/// The pilot gives the order from the bridge, and the shipyard keeps the vessel until the end.
#[test]
fn a_vessel_leaves_only_once_its_parts_are_fitted() {
    let (mut kernel, character) = rich();
    let (station, module) = at_the_counter(&mut kernel, character);
    let offer = kernel.equipment_offer_views(character, station)[0].offer;
    let order = IntentBody::EquipmentOrder { module, offer };
    submit(&mut kernel, character, "parts", order).unwrap();
    let back = IntentBody::StationPresence {
        module,
        x_mm: 1000,
        y_mm: 1000,
        armed: false,
        present: false,
    };
    submit(&mut kernel, character, "back", back).unwrap();
    for piece in kernel.vessel_view(character).unwrap().plan.pieces {
        let id = format!("to-{}", piece.piece);
        let room = piece.piece.clone();
        let _ = submit(&mut kernel, character, &id, IntentBody::RoomMove { room });
        if kernel.pilot_view(character, 2) != kernel::PilotView::Unavailable {
            break;
        }
    }
    let docks = kernel.docks();
    let elsewhere = docks.iter().find(|(place, _, _)| *place != station);
    let departure = |tick: u64| Intent {
        intent_id: format!("departure-{tick}"),
        character,
        session_character: character,
        body: IntentBody::ClearanceOrder {
            destination: elsewhere.unwrap().1.clone(),
            acceleration_mm_s2: 9_810,
            distance_m: 100_000,
        },
    };
    let until = kernel.fitting_until(character, 2).unwrap();
    kernel.advance_to(until - 1).unwrap();
    let early = kernel.submit_intent(until - 1, &departure(until - 1));
    assert_eq!(early.unwrap_err().reason(), "departure.at_shipyard");
    kernel.advance_to(until).unwrap();
    kernel.submit_intent(until, &departure(until)).unwrap();
}

/// The rich player's world, with an attack around every place.
fn hunted() -> (Kernel, EntityId) {
    let loaded = world::starting::load_files(&root(), &sources(1_000_000_000)).unwrap();
    let character = loaded
        .kernel
        .controlled_character(&loaded.accounts[0])
        .unwrap();
    let definitions = loaded
        .kernel
        .fact_log()
        .facts()
        .iter()
        .map(|fact| fact.payload())
        .filter(|payload| {
            payload.is_definition()
                || matches!(
                    payload,
                    FactPayload::FactTypeDefined(_) | FactPayload::RuleDefined(_)
                )
        })
        .cloned()
        .collect();
    let layouts = loaded
        .layouts
        .places()
        .map(|place| {
            let layout = loaded.layouts.layout(place).unwrap().unwrap();
            (place, places::GENERATOR_VERSION.to_owned(), layout)
        })
        .collect();
    let mut policies = loaded.sources.policies();
    let pirates = policies.interception.as_mut().unwrap();
    for territory in pirates.territories.values_mut() {
        territory.chance = 1000;
    }
    pirates.prey.clear();
    let mut kernel = Kernel::from_genesis("r1", definitions).unwrap();
    kernel
        .import_zero_state_with_layouts(loaded.objects.clone(), policies, layouts)
        .unwrap();
    (kernel, character)
}

/// IN-T35: what is sold by the unit is bought one at a time as long as a slot is free, by the classes
/// that have the slots; each launch spends one, and only in an encounter.
#[test]
fn torpedoes_are_bought_one_by_one_and_spent_one_by_one() {
    let (mut kernel, character) = hunted();
    let (station, module) = at_the_counter(&mut kernel, character);
    let by_unit = |kernel: &Kernel| {
        let ids: Vec<_> = kernel
            .equipment_offers()
            .filter(|(_, offer)| offer.by_unit)
            .map(|(id, _)| id)
            .collect();
        let mut views = kernel.equipment_offer_views(character, station);
        views.retain(|view| ids.contains(&view.offer));
        views
    };
    let mut order = 0;
    let mut submit = |kernel: &mut Kernel, tick: u64, body: IntentBody| {
        order += 1;
        let intent = Intent {
            intent_id: format!("order-{order}"),
            character,
            session_character: character,
            body,
        };
        let sent = kernel.submit_intent(tick, &intent).map(|_| ());
        sent.map_err(|rejection| rejection.reason())
    };
    // Some classes have no room for them, others have several slots.
    let most = offers(&kernel).into_iter().map(|(offer, _)| {
        let mut owner = kernel.clone();
        let purchase = IntentBody::VesselOrder {
            module,
            offer,
            trade_in: false,
        };
        submit(&mut owner, 2, purchase).unwrap();
        (by_unit(&owner).first().map(|view| view.offer), owner)
    });
    let (without, with): (Vec<_>, Vec<_>) = most.partition(|(torpedo, _)| torpedo.is_none());
    assert!(!without.is_empty() && !with.is_empty());
    let (torpedo, mut kernel) = with.into_iter().next_back().unwrap();
    let buy = IntentBody::EquipmentOrder {
        module,
        offer: torpedo.unwrap(),
    };
    let aboard = |kernel: &Kernel| kernel.fittings_aboard(character).unwrap().torpedoes;

    let mut tick = 2;
    while let Some(view) = by_unit(&kernel).into_iter().next() {
        assert_eq!(
            (view.parts, view.changes[0].after),
            (1, aboard(&kernel) as i64 + 1)
        );
        submit(&mut kernel, tick, buy.clone()).unwrap();
        assert_eq!(aboard(&kernel) as i64, view.changes[0].after);
        tick = kernel.fitting_until(character, tick).unwrap();
        kernel.advance_to(tick).unwrap();
    }
    let bought = aboard(&kernel);
    assert!(bought > 1);
    assert_eq!(
        submit(&mut kernel, tick, buy).unwrap_err(),
        "shipyard.no_free_slot"
    );

    let launch = || IntentBody::TorpedoLaunch;
    let away = IntentBody::StationPresence {
        module,
        x_mm: 1000,
        y_mm: 1000,
        armed: false,
        present: false,
    };
    submit(&mut kernel, tick, away).unwrap();
    for piece in kernel.vessel_view(character).unwrap().plan.pieces {
        let _ = submit(
            &mut kernel,
            tick,
            IntentBody::RoomMove { room: piece.piece },
        );
        if kernel.pilot_view(character, 2) != kernel::PilotView::Unavailable {
            break;
        }
    }
    assert_eq!(
        submit(&mut kernel, tick, launch()).unwrap_err(),
        "interception.none"
    );
    let rest = kernel::Rest::Awake;
    submit(&mut kernel, tick, IntentBody::Rest { rest }).unwrap();
    let docks = kernel.docks();
    let elsewhere = docks.iter().find(|(place, _, _)| *place != station);
    let departure = IntentBody::ClearanceOrder {
        destination: elsewhere.unwrap().1.clone(),
        acceleration_mm_s2: 9_810,
        distance_m: 100_000,
    };
    submit(&mut kernel, tick, departure).unwrap();
    let snapshot = kernel.snapshot(tick).unwrap();
    let met = (tick..tick + 60).find(|tick| {
        kernel.advance_to(*tick).unwrap();
        let view = kernel.interception_of(character, *tick);
        view.is_some_and(|view| view.encounter.is_some())
    });
    let tick = met.expect("an attack");
    for left in (0..bought).rev() {
        submit(&mut kernel, tick, launch()).unwrap();
        assert_eq!(aboard(&kernel), left);
    }
    assert_eq!(
        submit(&mut kernel, tick, launch()).unwrap_err(),
        "interception.no_torpedo"
    );

    // Spent for good: the facts give the same vessel back.
    kernel.advance_to(tick + 1).unwrap();
    let log = kernel.fact_log().clone();
    let head = log.head();
    let restored = Kernel::restore(&snapshot, log, head).expect("replayed");
    assert_eq!(aboard(&restored), 0);
}
