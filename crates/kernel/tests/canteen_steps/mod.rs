//! The paid meal's economic boundary; the visible gesture is tested in Godot.
use crate::{KernelWorld, common, market_support};
use common::cabin::{BASE, CAPTAIN};
use cucumber::{given, then, when};
use kernel::{Credit, Emitter, FactPayload, Intent, IntentBody, LedgerDirection};

#[given(expr = "un client de cantine avec {int} crédits disponibles")]
fn customer(world: &mut KernelWorld, credits: i64) {
    enter_counter(world, credits, "cantine", "canteen_price_credits", 1);
}

#[given(
    expr = "un patient à la clinique avec {int} crédits disponibles pour un soin à {int} crédits"
)]
fn patient(world: &mut KernelWorld, credits: i64, price: i64) {
    enter_counter(world, credits, "clinique", "clinic_price_credits", price);
}

fn enter_counter(world: &mut KernelWorld, credits: i64, function: &str, key: &str, price: i64) {
    world.kernel = common::cabin::kernel_with_items(&[]);
    world.tick = 1;
    let mut types = market_support::credit_types();
    types.push(market_support::fact_type("station.canteen.meal.purchased"));
    types.push(market_support::fact_type("station.clinic.care.purchased"));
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
    ] {
        world.kernel.record_world_fact(1, fact).unwrap();
    }
    for opening in [
        Credit::owner_opening(CAPTAIN.0 as i64, credits * 1000),
        Credit::opening(BASE.0 as i64, 0),
    ] {
        let FactPayload::Declared(opening) = opening else {
            unreachable!()
        };
        world
            .kernel
            .inject_source_fact(1, Emitter::WorldEngine, opening.fact, opening.fields)
            .unwrap();
    }
    world.kernel.materialize_place_layout(1, BASE, "canteen-test".into(),
        format!(r#"{{"{key}":{price},"public_hall":0,"modules":[{{"id":0,"function":"{function}","rect":[0,0,6000,6000]}}]}}"#)).unwrap();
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

#[when("le patient demande un soin")]
fn care(world: &mut KernelWorld) {
    world.rejection = world
        .kernel
        .submit_intent(
            1,
            &Intent {
                intent_id: "care".into(),
                character: CAPTAIN,
                session_character: CAPTAIN,
                body: IntentBody::ClinicCareOrder { module: 0 },
            },
        )
        .err()
        .map(|error| error.reason());
}

#[then(expr = "le soin est donné et il reste {int} crédits au patient")]
fn treated(world: &mut KernelWorld, credits: i64) {
    assert_eq!(world.rejection, None);
    assert_eq!(world.kernel.credit_balance(CAPTAIN), Some(credits * 1000));
    assert!(world.kernel.debts(CAPTAIN).is_empty());
    let facts = &world.kernel.fact_log().facts()[world.entries_before..];
    assert!(
        facts
            .iter()
            .any(|fact| fact.fact_type() == "station.clinic.care.purchased")
    );
}

#[then(expr = "le solde cantine du joueur est {int} crédits")]
fn payer(world: &mut KernelWorld, credits: i64) {
    assert_eq!(world.kernel.credit_balance(CAPTAIN), Some(credits * 1000));
}

#[then(expr = "le compte de la station reçoit {int} crédits")]
fn beneficiary(world: &mut KernelWorld, credits: i64) {
    assert_eq!(world.rejection, None);
    assert_eq!(world.kernel.credit_balance(BASE), Some(credits * 1000));
}

#[then("ce repas ne produit aucun prélèvement individuel de denrées")]
fn no_food_debit(world: &mut KernelWorld) {
    assert!(
        world.kernel.fact_log().facts()[world.entries_before..]
            .iter()
            .all(|fact| matches!(
                fact.fact_type(),
                "station.canteen.meal.purchased" | "credit.bill.issued"
            ))
    );
}

#[then("la commande de repas est refusée sans créer de dette ni de plateau")]
fn refused(world: &mut KernelWorld) {
    assert_eq!(world.rejection, Some("canteen.insufficient_funds"));
    assert!(world.kernel.debts(CAPTAIN).is_empty());
    assert_eq!(world.kernel.fact_log().facts().len(), world.entries_before);
}
