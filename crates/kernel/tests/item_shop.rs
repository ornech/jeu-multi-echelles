//! Limits on personal items and purchase at a port shop
//! (`specs/noyau/capacites-des-objets.md`, CO-T07 to CO-T09).

mod common;
mod market_support;

use common::cabin::{self, BASE, CAPTAIN, ITEM_TYPE, ItemSeed, NPC, ORGANIZATION};
use kernel::{
    Credit, Emitter, FactPayload, Intent, IntentBody, IntentStatus, ItemId, ItemLocation, Kernel,
    LedgerDirection,
};

const SHOP: &str = "test shop";
const PRICE: i64 = 4;
const OFFER: u64 = 1;
const FIRST_ITEM: u64 = 501;

fn submit(kernel: &mut Kernel, tick: u64, id: &str, body: IntentBody) -> Result<(), &'static str> {
    kernel
        .submit_intent(
            tick,
            &Intent {
                intent_id: id.into(),
                character: CAPTAIN,
                session_character: CAPTAIN,
                body,
            },
        )
        .map(|_| ())
        .map_err(|error| error.reason())
}

fn buy(kernel: &mut Kernel, id: &str) -> Result<(), &'static str> {
    submit(
        kernel,
        2,
        id,
        IntentBody::ShopItemOrder {
            module: 0,
            offer: OFFER,
        },
    )
}

fn held(kernel: &Kernel, location: &ItemLocation) -> usize {
    kernel
        .personal_items()
        .instances()
        .filter(|item| item.location == *location)
        .count()
}

/// The captain standing in a shop with this many credits, already holding `items` items.
fn customer(credits: i64, items: u64, limits: Option<(u32, u32)>, present: bool) -> Kernel {
    // An item of somebody else makes the item type known without filling the captain's hands.
    let mut seeds = vec![ItemSeed {
        id: 900,
        owner: NPC,
        location: ItemLocation::Carried(NPC),
        quantity: 1,
    }];
    seeds.extend((0..items).map(|rank| ItemSeed {
        id: FIRST_ITEM + rank,
        owner: CAPTAIN,
        location: ItemLocation::Carried(CAPTAIN),
        quantity: 1,
    }));
    let mut kernel = cabin::kernel_with_items_and_limits(&seeds, limits);
    let mut types = market_support::credit_types();
    types.push(market_support::fact_type("station.shop.item.purchased"));
    types.push(market_support::fact_type("station.presence.reported"));
    kernel.record_rules(1, types, Vec::new()).unwrap();
    let facts = vec![
        FactPayload::LedgerReasonDefined {
            ledger_reason: "credit.initial".into(),
            designation: "test".into(),
            direction: LedgerDirection::Creation,
            reason: common::reason(),
        },
        FactPayload::LedgerUnitDefined {
            unit: "credit".into(),
            designation: "credit".into(),
            decimals: 3,
            reason: common::reason(),
        },
        market_support::credit_convention(common::reason()),
        FactPayload::PlaceAuthorityDeclared {
            place: BASE,
            organization: "Test crew".into(),
        },
        FactPayload::PersonalItemOfferDefined {
            offer: OFFER,
            item_type: ITEM_TYPE,
            shop: SHOP.into(),
            price_credits: PRICE as u64,
        },
    ];
    for fact in facts {
        kernel.record_world_fact(1, fact).unwrap();
    }
    let FactPayload::Declared(opening) = Credit::owner_opening(CAPTAIN.0 as i64, credits * 1000)
    else {
        unreachable!()
    };
    kernel
        .inject_source_fact(1, Emitter::WorldEngine, opening.fact, opening.fields)
        .unwrap();
    kernel
        .materialize_place_layout(
            1,
            BASE,
            "shop-test".into(),
            format!(
                r#"{{"public_hall":0,"modules":[{{"id":0,"function":"{SHOP}","rect":[0,0,6000,6000]}}]}}"#
            ),
        )
        .unwrap();
    if present {
        submit(
            &mut kernel,
            1,
            "arrival",
            IntentBody::StationPresence {
                module: 0,
                x_mm: 1000,
                y_mm: 1000,
                armed: false,
                present: true,
            },
        )
        .unwrap();
    }
    kernel
}

#[test]
fn co_t07_a_purchase_moves_the_credits_and_puts_the_item_in_the_hands() {
    let mut kernel = customer(10, 0, Some((2, 8)), true);
    let hands = ItemLocation::Carried(CAPTAIN);
    buy(&mut kernel, "first").expect("item sold");
    buy(&mut kernel, "second").expect("item sold");
    assert_eq!(
        kernel.credit_balance(CAPTAIN),
        Some((10 - 2 * PRICE) * 1000)
    );
    assert_eq!(kernel.credit_balance(ORGANIZATION), Some(2 * PRICE * 1000));
    // Two distinct items of the type sold, owned by the buyer.
    let bought: Vec<_> = kernel
        .personal_items()
        .instances()
        .filter(|item| item.location == hands)
        .collect();
    assert_eq!(bought.len(), 2);
    assert!(
        bought
            .iter()
            .all(|item| item.item_type == ITEM_TYPE && item.owner == CAPTAIN && item.quantity == 1)
    );
}

#[test]
fn co_t07_an_order_already_paid_is_recognised() {
    let mut kernel = customer(10, 0, None, true);
    buy(&mut kernel, "order").expect("item sold");
    let order = |offer| Intent {
        intent_id: "order".into(),
        character: CAPTAIN,
        session_character: CAPTAIN,
        body: IntentBody::ShopItemOrder { module: 0, offer },
    };
    assert!(matches!(
        kernel.intent_status(&order(OFFER)),
        IntentStatus::Same(_)
    ));
    assert!(matches!(
        kernel.intent_status(&order(OFFER + 1)),
        IntentStatus::Different(_)
    ));
}

#[test]
fn co_t08_a_refused_purchase_changes_nothing() {
    for (mut kernel, reason) in [
        (
            customer(PRICE - 1, 0, None, true),
            "shop.insufficient_funds",
        ),
        (customer(10, 0, None, false), "shop.not_present"),
        (
            customer(10, 2, Some((2, 8)), true),
            "personal_item.hands_full",
        ),
    ] {
        let (facts, items) = (
            kernel.fact_log().facts().len(),
            kernel.personal_items().clone(),
        );
        assert_eq!(buy(&mut kernel, "order"), Err(reason));
        assert_eq!(kernel.fact_log().facts().len(), facts);
        assert_eq!(*kernel.personal_items(), items);
        assert!(kernel.debts(CAPTAIN).is_empty());
    }
    let mut kernel = customer(10, 0, None, true);
    let unknown = IntentBody::ShopItemOrder {
        module: 0,
        offer: OFFER + 1,
    };
    assert_eq!(
        submit(&mut kernel, 2, "unknown", unknown),
        Err("shop.unknown_offer")
    );
}

#[test]
fn co_t09_the_hands_take_items_up_to_the_limit() {
    let mut kernel = customer(10, 2, Some((2, 8)), true);
    let hands = ItemLocation::Carried(CAPTAIN);
    let floor = kernel.floor_of(CAPTAIN).expect("on the port floor");
    let transfer = |item: u64, destination: &ItemLocation| IntentBody::PersonalItemTransfer {
        item: ItemId(item),
        destination: destination.clone(),
    };
    submit(&mut kernel, 2, "drop", transfer(FIRST_ITEM, &floor)).expect("item put down");
    buy(&mut kernel, "order").expect("room for one");
    assert_eq!(
        submit(&mut kernel, 2, "take", transfer(FIRST_ITEM, &hands)),
        Err("personal_item.hands_full")
    );
    submit(
        &mut kernel,
        2,
        "drop-other",
        transfer(FIRST_ITEM + 1, &floor),
    )
    .expect("put down");
    submit(&mut kernel, 2, "take-again", transfer(FIRST_ITEM, &hands)).expect("room again");
    assert_eq!(held(&kernel, &hands), 2);
}

#[test]
fn co_t07_the_purchases_survive_a_replay() {
    let mut kernel = customer(10, 0, Some((2, 8)), true);
    let snapshot = kernel.snapshot(1).unwrap();
    buy(&mut kernel, "order").expect("item sold");
    let log = kernel.fact_log().clone();
    let head = log.head();
    let mut restored = Kernel::restore(&snapshot, log, head).expect("replayed world");
    assert_eq!(restored.personal_items(), kernel.personal_items());
    // The next purchase takes a fresh identifier and the limit still holds.
    buy(&mut restored, "second").expect("item sold");
    assert_eq!(held(&restored, &ItemLocation::Carried(CAPTAIN)), 2);
    assert_eq!(buy(&mut restored, "third"), Err("personal_item.hands_full"));
}
