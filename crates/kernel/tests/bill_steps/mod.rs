//! Steps of `factures_et_dettes.feature`: the accounts of the owners are opened and bills
//! issued as facts, then the kernel is asked. Accounts are read by the steps of the purchases.

use cucumber::gherkin::Step;
use cucumber::{given, then, when};
use kernel::{EntityId, FactPayload};

use crate::KernelWorld;
use crate::cargo_steps::{accepted, attempt, number, record};
use crate::credit_steps::{amount, open_credits};

#[given(expr = "l'organisation {string}")]
fn organisation(world: &mut KernelWorld, name: String) {
    let organization = world.id_of(&name);
    record(
        world,
        FactPayload::OrganizationDeclared {
            organization,
            name,
            organization_type: "test".to_string(),
        },
    );
}

#[given(expr = "la caisse du propriétaire {string} ouverte avec {word} crédits")]
fn opened_owner_account(world: &mut KernelWorld, owner: String, balance: String) {
    open_credits(world);
    let owner = number(world, &owner);
    world.cargo.accounts.push(EntityId(owner.unsigned_abs()));
    attempt(
        world,
        "credit.owner_account.opened",
        &[("owner", owner), ("initial_balance", amount(&balance))],
    );
    accepted(world);
}

fn bill(world: &mut KernelWorld, billed: &str, creditor: &str, debtor: &str) {
    let fields = [
        ("debtor", number(world, debtor)),
        ("creditor", number(world, creditor)),
        ("amount", amount(billed)),
    ];
    attempt(world, "credit.bill.issued", &fields);
}

#[given(expr = "la facture de {word} crédits adressée par {string} à {string} enregistrée")]
fn issued(world: &mut KernelWorld, billed: String, creditor: String, debtor: String) {
    bill(world, &billed, &creditor, &debtor);
    accepted(world);
}

#[when(expr = "la facture de {word} crédits adressée par {string} à {string} est enregistrée")]
fn issuing(world: &mut KernelWorld, billed: String, creditor: String, debtor: String) {
    bill(world, &billed, &creditor, &debtor);
}

/// The debts of a holder, as creditor and amount, in order.
fn debts(world: &mut KernelWorld, debtor: &str) -> Vec<(EntityId, i64)> {
    let debtor = world.id_of(debtor);
    world
        .kernel
        .debts(debtor)
        .iter()
        .map(|debt| (debt.creditor, debt.amount))
        .collect()
}

#[then(expr = "{string} n'a aucune dette")]
fn owes_nothing(world: &mut KernelWorld, debtor: String) {
    accepted(world);
    assert_eq!(debts(world, &debtor), []);
}

#[then(expr = "les dettes de {string} sont")]
fn owes(world: &mut KernelWorld, debtor: String, step: &Step) {
    let table = step.table.as_ref().expect("a table of debts");
    let expected: Vec<_> = table
        .rows
        .iter()
        .skip(1)
        .map(|row| (world.id_of(&row[0]), amount(&row[1])))
        .collect();
    assert_eq!(debts(world, &debtor), expected);
}

#[then(expr = "la facture est refusée avec le motif {string}")]
fn bill_refused(world: &mut KernelWorld, reason: String) {
    assert_eq!(world.cargo.refusal, Some(reason.as_str()));
    assert_eq!(world.kernel.fact_log().len(), world.cargo.facts_before);
}
