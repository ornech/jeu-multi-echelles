//! Technical guarantees of `specs/noyau/vue-du-solde.md`, VS-T01 to VS-T03. Stations and
//! balances are those of the tests.

mod cargo_support;
mod common;
mod market_support;

use cargo_support::*;
use kernel::{EntityId, FactPayload, Kernel, LedgerDirection, QueryRefusal, SubmitError};
use market_support::{fields, inject};

fn credit_world() -> Kernel {
    let mut kernel = world();
    kernel
        .record_rules(1, market_support::credit_types(), Vec::new())
        .expect("admitted types");
    let facts = vec![
        FactPayload::LedgerReasonDefined {
            ledger_reason: "credit.initial".to_string(),
            designation: "ledger_reason.credit.initial".to_string(),
            direction: LedgerDirection::Creation,
            reason: common::reason(),
        },
        FactPayload::LedgerUnitDefined {
            unit: "credit".to_string(),
            designation: "unit.credit".to_string(),
            decimals: 3,
            reason: common::reason(),
        },
        market_support::credit_convention(common::reason()),
    ];
    accept(&mut kernel, facts);
    kernel
}

fn open(kernel: &mut Kernel, holder: i64, balance: i64) -> Result<(), SubmitError> {
    let values = [("station", holder), ("initial_balance", balance)];
    inject(kernel, 1, "credit.account.opened", fields(&values)).map(drop)
}

/// VS-T01 (R2): the own balance and what can be spent, in thousandths of a credit.
#[test]
fn vs_t01_a_holder_reads_its_balance_and_what_it_can_spend() {
    let mut kernel = credit_world();
    open(&mut kernel, PORT_A, 12_345).expect("opened");
    let (balance, available) = kernel
        .balance_view(EntityId(PORT_A as u64))
        .expect("a balance");
    assert_eq!(balance, 12_345);
    assert_eq!(
        Some(available),
        kernel.credit_available(EntityId(PORT_A as u64))
    );
    assert_eq!(available, balance, "no deposit is blocked");
}

/// VS-T02 (R3): no account, no balance; the refusal is the same for any holder without one.
#[test]
fn vs_t02_a_holder_without_account_is_refused() {
    let mut kernel = credit_world();
    open(&mut kernel, PORT_A, 10).expect("opened");
    for holder in [PORT_B, 9_999] {
        assert_eq!(
            kernel.balance_view(EntityId(holder as u64)),
            Err(QueryRefusal::NoAccount)
        );
    }
    assert_eq!(QueryRefusal::NoAccount.reason(), "balance.no_account");
}

/// VS-T03 (R5): two reads at the same state agree and write no fact.
#[test]
fn vs_t03_reads_are_reproducible_and_write_nothing() {
    let mut kernel = credit_world();
    open(&mut kernel, PORT_A, 777).expect("opened");
    let len = kernel.fact_log().len();
    let head = kernel.fact_log().head();
    let first = kernel.balance_view(EntityId(PORT_A as u64));
    let second = kernel.balance_view(EntityId(PORT_A as u64));
    assert_eq!(first, second);
    assert_eq!(kernel.fact_log().len(), len);
    assert_eq!(kernel.fact_log().head(), head);
}
