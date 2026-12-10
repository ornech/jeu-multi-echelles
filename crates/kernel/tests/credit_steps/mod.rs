//! Steps of `achats_en_credits.feature`: accounts are opened and purchases recorded as facts,
//! beside those of the cargo. Amounts are written in credits, with at most three decimals.

use cucumber::{given, then, when};
use kernel::{EntityId, FactPayload, LedgerDirection};

use crate::cargo_steps::{
    SUGAR, accepted, attempt, content, number, open_market, record, sugar_line,
};
use crate::{KernelWorld, QueryResult, common, market_support};

/// Thousandths of a credit written as "15,3" or "200".
pub(crate) fn amount(written: &str) -> i64 {
    let (whole, decimals) = written.split_once(',').unwrap_or((written, ""));
    assert!(decimals.len() <= 3, "{written}: a thousandth at most");
    format!("{whole}{decimals:0<3}")
        .parse()
        .expect("an amount of credits")
}

/// The unit, the opening reason and the fact types accounts and purchases need.
pub(crate) fn open_credits(world: &mut KernelWorld) {
    open_market(world);
    if world.cargo.credits_open {
        return;
    }
    world.cargo.credits_open = true;
    record(
        world,
        FactPayload::LedgerReasonDefined {
            ledger_reason: "credit.initial".to_string(),
            designation: "ledger_reason.credit.initial".to_string(),
            direction: LedgerDirection::Creation,
            reason: common::reason(),
        },
    );
    record(
        world,
        FactPayload::LedgerUnitDefined {
            unit: "credit".to_string(),
            designation: "unit.credit".to_string(),
            decimals: 3,
            reason: common::reason(),
        },
    );
    record(world, market_support::credit_convention(common::reason()));
    let tick = world.tick;
    world
        .kernel
        .record_rules(tick, market_support::credit_types(), Vec::new())
        .expect("admitted types");
}

#[given(expr = "à {string} un stock de sucre de {int} affiché à {word} crédits")]
fn priced_stock(world: &mut KernelWorld, station: String, quantity: i64, price: String) {
    sugar_line(world, station, quantity, amount(&price));
}

#[given(expr = "la caisse de {string} ouverte avec {word} crédits")]
fn opened_account(world: &mut KernelWorld, station: String, balance: String) {
    open_credits(world);
    let station = number(world, &station);
    world.cargo.accounts.push(EntityId(station.unsigned_abs()));
    attempt(
        world,
        "credit.account.opened",
        &[("station", station), ("initial_balance", amount(&balance))],
    );
    accepted(world);
}

fn purchase(
    world: &mut KernelWorld,
    buyer: &str,
    quantity: i64,
    seller: &str,
    container: &str,
    price: &str,
) {
    open_credits(world);
    let fields = [
        ("container", number(world, container)),
        ("seller", number(world, seller)),
        ("buyer", number(world, buyer)),
        ("good", SUGAR),
        ("quantity", quantity),
        ("unit_price", amount(price)),
    ];
    attempt(world, "cargo.container.purchased", &fields);
}

#[given(
    expr = "l'achat par {string} de {int} de sucre à {string} dans {string} au prix de {word} crédits est enregistré"
)]
fn recorded_purchase(
    world: &mut KernelWorld,
    buyer: String,
    quantity: i64,
    seller: String,
    container: String,
    price: String,
) {
    purchase(world, &buyer, quantity, &seller, &container, &price);
    accepted(world);
}

#[when(
    expr = "l'achat par {string} de {int} de sucre à {string} dans {string} au prix de {word} crédits est enregistré"
)]
fn attempted_purchase(
    world: &mut KernelWorld,
    buyer: String,
    quantity: i64,
    seller: String,
    container: String,
    price: String,
) {
    purchase(world, &buyer, quantity, &seller, &container, &price);
}

#[when(expr = "la quantité de sucre que {string} peut payer à {string} est demandée")]
fn asks_affordable(world: &mut KernelWorld, buyer: String, seller: String) {
    let (buyer, seller) = (world.id_of(&buyer), world.id_of(&seller));
    world.facts_before_query = world.kernel.fact_log().len();
    let result = world.kernel.affordable_quantity(buyer, seller, SUGAR);
    world.query = Some(QueryResult::Affordable(result));
}

#[then(expr = "la quantité payable est {int}")]
fn affordable_is(world: &mut KernelWorld, expected: i64) {
    match world.query.as_ref().expect("no query made") {
        QueryResult::Affordable(found) => assert_eq!(*found, Ok(expected)),
        other => panic!("no affordable quantity: {other:?}"),
    }
}

#[given(expr = "le contenu du caisson {string} appartient à {string}")]
#[then(expr = "le contenu du caisson {string} appartient à {string}")]
fn content_owner(world: &mut KernelWorld, container: String, station: String) {
    let owner = content(world, &container).map(|content| content.owner);
    assert_eq!(owner, Some(world.id_of(&station)));
}

fn balance(world: &KernelWorld, station: EntityId) -> i64 {
    world
        .kernel
        .credit_balance(station)
        .expect("a station with an account")
}

#[then(expr = "la caisse de {string} contient {word} crédits")]
fn account_holds(world: &mut KernelWorld, station: String, expected: String) {
    let station = world.id_of(&station);
    assert_eq!(balance(world, station), amount(&expected));
}

#[then(expr = "le total des crédits est {word}")]
fn total_credits(world: &mut KernelWorld, expected: String) {
    if expected == "inchangé" {
        return crate::delivery_payment_steps::total_unchanged(world);
    }
    let total: i64 = world
        .cargo
        .accounts
        .iter()
        .map(|station| balance(world, *station))
        .sum();
    assert_eq!(total, amount(&expected));
}

#[then(expr = "l'achat est refusé avec le motif {string}")]
fn purchase_refused(world: &mut KernelWorld, reason: String) {
    assert_eq!(world.cargo.refusal, Some(reason.as_str()));
    assert_eq!(world.kernel.fact_log().len(), world.cargo.facts_before);
}
