//! PD-T01 and PD-T06 (`specs/noyau/comptes-des-proprietaires.md`, section 3.1): the reference
//! world opens the accounts of the owners of its vessels, and account data that breaks a rule
//! of the model is refused.

use std::path::Path;

use kernel::{EntityId, GenesisError};
use serde_json::{Value, json};
use world::{Cause, Layout, LoadError, Sources, load_sources, read_sources};

const ALMA: u64 = 3;
const BOARD: u64 = 35;
/// A station, which is no owner.
const B1: u64 = 1;
const BALANCE: i64 = 100_000_000;
/// The table, its holder column and its holder in the reference world.
const TABLES: [(&str, &str, u64); 2] = [
    ("caisse_de_personnage", "personnage", ALMA),
    ("caisse_d_organisation", "organisation", BOARD),
];

fn sources() -> Sources {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    read_sources(&Layout::under(&root)).expect("the files are readable")
}

fn rows<'a>(s: &'a mut Sources, table: &str) -> &'a mut Vec<Value> {
    &mut s.world.get_mut(table).expect("the table").rows
}

/// PD-T01: Alma and the board that owns the shuttle each open an account.
#[test]
fn pd_t01_the_reference_world_opens_the_accounts_of_the_owners() {
    let kernel = load_sources("r1", &sources()).expect("the reference world loads");
    for owner in [ALMA, BOARD] {
        assert_eq!(kernel.credit_balance(EntityId(owner)), Some(BALANCE));
        assert!(kernel.debts(EntityId(owner)).is_empty());
    }
}

fn refusal(s: &Sources) -> LoadError {
    load_sources("r1", s).expect_err("the data must be refused")
}

fn assert_refused_at(s: &Sources, cause: Cause, table: &str, column: &str) {
    let error = refusal(s);
    assert_eq!(error.cause, cause, "{error:?}");
    let at = error.location.expect("a location");
    assert!(at.file.ends_with(&format!("{table}.json")), "{}", at.file);
    assert_eq!(at.line, Some(1));
    assert_eq!(at.column.as_deref(), Some(column));
}

/// PD-T06: no status, a negative or decimal balance, an unknown holder, a place as holder and
/// two accounts for one holder.
#[test]
fn pd_t06_broken_account_data_is_refused() {
    for (table, column, holder) in TABLES {
        let mut s = sources();
        rows(&mut s, table)[0]
            .as_object_mut()
            .expect("a row")
            .remove("statut");
        assert_refused_at(&s, Cause::ValueWithoutStatusOrSource, table, "statut");
        for balance in [json!(-1), json!(10.5)] {
            let mut s = sources();
            rows(&mut s, table)[0]["solde_initial"] = balance;
            assert_refused_at(&s, Cause::SchemaViolation, table, "solde_initial");
        }
        let mut s = sources();
        rows(&mut s, table)[0][column] = json!(9_999);
        assert_refused_at(&s, Cause::DanglingReference, table, column);
        let mut s = sources();
        rows(&mut s, table)[0][column] = json!(B1);
        assert_refused_at(&s, Cause::WrongTable, table, column);
        let mut s = sources();
        assert_eq!(rows(&mut s, table)[0][column], json!(holder));
        let again = rows(&mut s, table)[0].clone();
        rows(&mut s, table).push(again);
        let error = refusal(&s);
        let Cause::Genesis(refused @ GenesisError::Submission { .. }) = &error.cause else {
            panic!("{error:?}");
        };
        assert_eq!(refused.code(), Some("credit_account_exists"));
    }
}
