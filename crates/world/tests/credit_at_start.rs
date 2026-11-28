//! CA-T01 and CA-T11 (`specs/noyau/credits-et-achats.md`, sections 3.1 and 3.2): the reference
//! world opens the account of B1, and account data that breaks a rule of the model is refused.

use std::path::Path;

use kernel::{EntityId, FactPayload, GenesisError, Kernel};
use serde_json::{Value, json};
use world::{Cause, Layout, LoadError, Sources, load_sources, read_sources};

const B1: u64 = 1;
/// A vessel, which is no place.
const AUBE: u64 = 5;
const B1_BALANCE: i64 = 10_000_000_000;

fn sources() -> Sources {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    read_sources(&Layout::under(&root)).expect("the files are readable")
}

fn world() -> Kernel {
    load_sources("r1", &sources()).expect("the reference world loads")
}

fn accounts(s: &mut Sources) -> &mut Vec<Value> {
    &mut s.world.get_mut("caisse").expect("the table").rows
}

/// CA-T01: the accounts of B1 and of the colony, with their balance, opened for the reason of
/// the data.
#[test]
fn ca_t01_the_reference_world_opens_the_accounts_of_its_stations() {
    let kernel = world();
    assert_eq!(kernel.credit_balance(EntityId(B1)), Some(B1_BALANCE));
    let opened: Vec<_> = kernel
        .fact_log()
        .iter()
        .filter_map(|fact| match fact.payload() {
            FactPayload::Declared(d) if d.fact.name == "credit.account.opened" => {
                Some((d.fields["station"], d.fields["initial_balance"]))
            }
            _ => None,
        })
        .collect();
    assert_eq!(opened, [(1, B1_BALANCE), (42, B1_BALANCE)]);
    let creation = kernel.fact_log().iter().any(|fact| {
        matches!(
            fact.payload(),
            FactPayload::LedgerReasonDefined { ledger_reason, .. }
                if ledger_reason == "credit.initial"
        )
    });
    assert!(creation);
}

fn refusal(s: &Sources) -> LoadError {
    load_sources("r1", s).expect_err("the data must be refused")
}

fn assert_refused_at(s: &Sources, cause: Cause, line: usize, column: &str) {
    let error = refusal(s);
    assert_eq!(error.cause, cause, "{error:?}");
    let at = error.location.expect("a location");
    assert!(at.file.ends_with("caisse.json"), "{}", at.file);
    assert_eq!(at.line, Some(line));
    assert_eq!(at.column.as_deref(), Some(column));
}

fn kernel_code(s: &Sources) -> Option<&'static str> {
    let error = refusal(s);
    let Cause::Genesis(refused @ GenesisError::Submission { .. }) = &error.cause else {
        panic!("{error:?}");
    };
    refused.code()
}

/// CA-T11: an account without status.
#[test]
fn ca_t11_an_account_without_status_is_refused() {
    let mut s = sources();
    accounts(&mut s)[0]
        .as_object_mut()
        .expect("a row")
        .remove("statut");
    assert_refused_at(&s, Cause::ValueWithoutStatusOrSource, 1, "statut");
}

/// CA-T11: a negative or decimal balance.
#[test]
fn ca_t11_a_negative_or_decimal_balance_is_refused() {
    for balance in [json!(-1), json!(10.5)] {
        let mut s = sources();
        accounts(&mut s)[0]["solde_initial"] = balance;
        assert_refused_at(&s, Cause::SchemaViolation, 1, "solde_initial");
    }
}

/// CA-T11: an unknown place, and an entity that is no place.
#[test]
fn ca_t11_an_unknown_place_is_refused() {
    let mut s = sources();
    accounts(&mut s)[0]["lieu"] = json!(9_999);
    assert_refused_at(&s, Cause::DanglingReference, 1, "lieu");
    let mut s = sources();
    accounts(&mut s)[0]["lieu"] = json!(AUBE);
    assert_refused_at(&s, Cause::WrongTable, 1, "lieu");
}

/// CA-T11: two accounts for one place, refused by the kernel with its code.
#[test]
fn ca_t11_two_accounts_for_one_place_are_refused() {
    let mut s = sources();
    let again = accounts(&mut s)[0].clone();
    accounts(&mut s).push(again);
    assert_eq!(kernel_code(&s), Some("credit_account_exists"));
}
