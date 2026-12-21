//! The paid meal's economic boundary; the visible gesture is tested in Godot.
use crate::{KernelWorld, common, market_support};
use common::cabin::{BASE, CAPTAIN, ORGANIZATION};
use cucumber::{given, then, when};
use kernel::{Credit, Emitter, FactPayload, Intent, IntentBody, LedgerDirection};

#[given(expr = "un client de cantine avec {int} crédits disponibles")]
fn customer(world: &mut KernelWorld, credits: i64) {
    world.kernel = common::cabin::kernel_with_items(&[]);
    world.tick = 1;
    let mut types = market_support::credit_types();
    types.push(market_support::fact_type("station.canteen.meal.purchased"));
    types.push(market_support::fact_type("station.presence.reported"));
    world.kernel.record_rules(1, types, Vec::new()).unwrap();
    for fact in [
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
    ] {
        world.kernel.record_world_fact(1, fact).unwrap();
    }
    let FactPayload::Declared(opening) = Credit::owner_opening(CAPTAIN.0 as i64, credits * 1000)
    else {
        unreachable!()
    };
    world
        .kernel
        .inject_source_fact(1, Emitter::WorldEngine, opening.fact, opening.fields)
        .unwrap();
    world.kernel.materialize_place_layout(1, BASE, "canteen-test".into(),
        r#"{"canteen_price_credits":1,"public_hall":0,"modules":[{"id":0,"function":"cantine","rect":[0,0,6000,6000]}]}"#.into()).unwrap();
    world
        .kernel
        .submit_intent(
            1,
            &Intent {
                intent_id: "arrival".into(),
                character: CAPTAIN,
                session_character: CAPTAIN,
                body: IntentBody::StationPresence {
                    module: 0,
                    x_mm: 1000,
                    y_mm: 1000,
                    armed: false,
                    present: true,
                },
            },
        )
        .unwrap();
    world.entries_before = world.kernel.fact_log().facts().len();
}

#[when("le client commande son plateau à la cantine")]
fn order(world: &mut KernelWorld) {
    world.rejection = world
        .kernel
        .submit_intent(
            1,
            &Intent {
                intent_id: "meal".into(),
                character: CAPTAIN,
                session_character: CAPTAIN,
                body: IntentBody::CanteenMealOrder { module: 0 },
            },
        )
        .err()
        .map(|error| error.reason());
}

#[then(expr = "le solde cantine du joueur est {int} crédits")]
fn payer(world: &mut KernelWorld, credits: i64) {
    assert_eq!(world.kernel.credit_balance(CAPTAIN), Some(credits * 1000));
}

#[then(expr = "la faction contrôlant la cantine reçoit {int} crédits")]
fn beneficiary(world: &mut KernelWorld, credits: i64) {
    assert_eq!(world.rejection, None);
    assert_eq!(
        world.kernel.credit_balance(ORGANIZATION),
        Some(credits * 1000)
    );
}

#[then("ce repas ne produit aucun prélèvement individuel de denrées")]
fn no_food_debit(world: &mut KernelWorld) {
    assert!(
        world.kernel.fact_log().facts()[world.entries_before..]
            .iter()
            .all(|fact| matches!(
                fact.fact_type(),
                "station.canteen.meal.purchased"
                    | "credit.bill.issued"
                    | "credit.owner_account.opened"
            ))
    );
}

#[then("la commande de repas est refusée sans créer de dette ni de plateau")]
fn refused(world: &mut KernelWorld) {
    assert_eq!(world.rejection, Some("canteen.insufficient_funds"));
    assert!(world.kernel.debts(CAPTAIN).is_empty());
    assert_eq!(world.kernel.fact_log().facts().len(), world.entries_before);
}
