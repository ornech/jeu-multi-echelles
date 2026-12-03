//! Technical guarantees of `specs/noyau/comptes-des-proprietaires.md`, section 6, PD-T02 to
//! PD-T05. PD-T01 and PD-T06 belong to the loader, and PD-T07 is carried by the frozen
//! reference hashes (`live_state_reference.rs`, `canonical_reference.rs`), which this
//! component leaves unchanged. Holders and amounts are those of the tests.

mod cargo_support;
mod common;
mod market_support;

use std::collections::BTreeMap;

use cargo_support::*;
use kernel::{
    AdmissionCause, DefinitionError, EntityId, FactPayload, Kernel, LedgerDirection, SubmitError,
    TypeRef, philox4x64_10,
};
use market_support::{TICK_MS, fields, inject};

const OPENED: &str = "credit.owner_account.opened";
const BILLED: &str = "credit.bill.issued";
/// A station with an account, two characters and two organisations.
const STATION: i64 = 5_002;
const CHARACTER: i64 = 5_001;
const OTHER_CHARACTER: i64 = 5_010;
const ORGANISATIONS: [i64; 2] = [5_011, 5_012];
const OWNERS: [i64; 4] = [
    CHARACTER,
    OTHER_CHARACTER,
    ORGANISATIONS[0],
    ORGANISATIONS[1],
];

fn id(holder: i64) -> EntityId {
    EntityId(holder.unsigned_abs())
}

fn motive(direction: LedgerDirection) -> FactPayload {
    FactPayload::LedgerReasonDefined {
        ledger_reason: "credit.initial".to_string(),
        designation: "ledger_reason.credit.initial".to_string(),
        direction,
        reason: common::reason(),
    }
}

fn unit() -> FactPayload {
    FactPayload::LedgerUnitDefined {
        unit: "credit".to_string(),
        designation: "unit.credit".to_string(),
        decimals: 3,
        reason: common::reason(),
    }
}

/// The world of the cargo tests with its owners and the credit types; neither the unit nor the
/// opening reason.
fn bare_world() -> Kernel {
    let mut kernel = world();
    let mut facts = vec![FactPayload::CharacterCreationCompleted {
        character: id(OTHER_CHARACTER),
        name: "other".to_string(),
        place: PORTS[0],
        reason: common::reason(),
    }];
    facts.extend(
        ORGANISATIONS.map(|organisation| FactPayload::OrganizationDeclared {
            organization: id(organisation),
            name: format!("organisation_{organisation}"),
            organization_type: "test".to_string(),
        }),
    );
    accept(&mut kernel, facts);
    kernel
        .record_rules(1, market_support::credit_types(), Vec::new())
        .expect("admitted types");
    kernel
}

fn credit_world() -> Kernel {
    let mut kernel = bare_world();
    let convention = market_support::credit_convention(common::reason());
    accept(
        &mut kernel,
        vec![motive(LedgerDirection::Creation), unit(), convention],
    );
    kernel
}

fn open(kernel: &mut Kernel, tick: u64, owner: i64, balance: i64) -> Result<(), SubmitError> {
    let values = [("owner", owner), ("initial_balance", balance)];
    inject(kernel, tick, OPENED, fields(&values)).map(drop)
}

fn open_station(kernel: &mut Kernel, tick: u64, balance: i64) -> Result<(), SubmitError> {
    let values = [("station", STATION), ("initial_balance", balance)];
    inject(kernel, tick, "credit.account.opened", fields(&values)).map(drop)
}

fn bill(
    kernel: &mut Kernel,
    tick: u64,
    debtor: i64,
    creditor: i64,
    amount: i64,
) -> Result<(), SubmitError> {
    let values = [
        ("debtor", debtor),
        ("creditor", creditor),
        ("amount", amount),
    ];
    inject(kernel, tick, BILLED, fields(&values)).map(drop)
}

fn between(seed: u64, i: u64, low: i64, high: i64) -> i64 {
    let sample = philox4x64_10([i, 0, 0, 0], [seed, 23])[0];
    low + i64::try_from(sample % u64::try_from(high - low + 1).unwrap()).unwrap()
}

/// Balances and debts as (creditor, amount, since), by holder.
type Books = BTreeMap<i64, (i64, Vec<(EntityId, i64, i64)>)>;

fn books(kernel: &Kernel) -> Books {
    OWNERS
        .into_iter()
        .chain([STATION])
        .map(|holder| {
            let balance = kernel.credit_balance(id(holder)).expect("an account");
            let debts = kernel
                .debts(id(holder))
                .iter()
                .map(|debt| (debt.creditor, debt.amount, debt.since_ms))
                .collect();
            (holder, (balance, debts))
        })
        .collect()
}

/// Accounts for the four owners and the station, then random bills, refused ones included.
/// After every attempt, the books are those a model of section 3.2 gives (PD-I1 to I3).
/// Returns the kernel, its last tick and the number of debts.
fn random_run(seed: u64) -> (Kernel, u64, usize) {
    let mut kernel = credit_world();
    let holders: Vec<i64> = OWNERS.into_iter().chain([STATION]).collect();
    let mut model = Books::new();
    for (i, &holder) in (0u64..).zip(&holders) {
        let balance = between(seed, i, 0, 50_000);
        if holder == STATION {
            open_station(&mut kernel, 1, balance).expect("opened");
        } else {
            open(&mut kernel, 1, holder, balance).expect("opened");
        }
        model.insert(holder, (balance, Vec::new()));
    }
    let total: i64 = model.values().map(|(balance, _)| balance).sum();
    let (mut tick, mut debts) = (1, 0);
    for i in 0..300 {
        let draw = |k: u64, low, high| between(seed, 100 + 10 * i + k, low, high);
        tick += u64::try_from(draw(0, 0, 5)).unwrap();
        kernel.advance_to(tick).expect("advanced");
        // A holder without account is part of the draw.
        let pick = |k: u64| {
            let last = i64::try_from(holders.len()).unwrap();
            let drawn = usize::try_from(draw(k, 0, last)).unwrap();
            holders.get(drawn).copied().unwrap_or(9_999)
        };
        let (debtor, creditor) = (pick(1), pick(2));
        let amount = draw(3, 0, 30_000);
        let before = kernel.fact_log().len();
        let outcome = bill(&mut kernel, tick, debtor, creditor, amount);
        let accepted = debtor != creditor
            && model.contains_key(&debtor)
            && model.contains_key(&creditor)
            && amount > 0;
        assert_eq!(outcome.is_ok(), accepted, "seed {seed}: {outcome:?}");
        if accepted {
            let paid = amount.min(model[&debtor].0);
            model.get_mut(&debtor).unwrap().0 -= paid;
            model.get_mut(&creditor).unwrap().0 += paid;
            if paid < amount {
                assert_eq!(model[&debtor].0, 0);
                let since = i64::try_from(tick).unwrap() * TICK_MS;
                let owed = (id(creditor), amount - paid, since);
                model.get_mut(&debtor).unwrap().1.push(owed);
                debts += 1;
            }
        } else {
            assert_eq!(kernel.fact_log().len(), before);
        }
        let found = books(&kernel);
        assert_eq!(found, model, "seed {seed}, tick {tick}");
        assert_eq!(
            found.values().map(|(balance, _)| balance).sum::<i64>(),
            total
        );
    }
    (kernel, tick, debts)
}

/// PD-T02 (PD-I1 to I3): on random runs, no bill creates or destroys a credit, and what is not
/// paid is owed.
#[test]
fn pd_t02_each_bill_is_paid_or_owed() {
    let mut debts = 0;
    for seed in 0..12 {
        let (kernel, _, found) = random_run(seed);
        assert_eq!(kernel.check_live_state(), Ok(()), "seed {seed}");
        debts += found;
    }
    // The runs exercise what they check.
    assert!(debts > 200, "{debts}");
}

/// The fact is refused with `code`, and neither the log nor the state changes.
fn assert_refused(
    kernel: &mut Kernel,
    code: &str,
    attempt: impl FnOnce(&mut Kernel) -> Result<(), SubmitError>,
) {
    let log = kernel.fact_log().clone();
    let before = kernel.clone().snapshot(1).expect("taken").state_hash();
    let found = match attempt(kernel).expect_err("refused") {
        SubmitError::Credit(error) | SubmitError::Definition(DefinitionError::Credit(error)) => {
            error.code()
        }
        other => panic!("{code}: {other:?}"),
    };
    assert_eq!(found, code);
    assert_eq!(kernel.fact_log(), &log, "{code}");
    let after = kernel.clone().snapshot(1).expect("taken").state_hash();
    assert_eq!(after, before, "{code}");
}

/// PD-T03: each refusal of section 3.5.
#[test]
fn pd_t03_each_refusal_changes_nothing() {
    let mut kernel = bare_world();
    kernel.advance_to(1).expect("advanced");
    assert_refused(&mut kernel, "credit_unit_undefined", |k| {
        open(k, 1, CHARACTER, 1)
    });
    assert_refused(&mut kernel, "credit_unit_undefined", |k| {
        bill(k, 1, CHARACTER, STATION, 1)
    });
    accept(&mut kernel, vec![unit()]);
    // No convention names the unit of the accounts yet; it needs a defined opening reason.
    assert_refused(&mut kernel, "credit_unit_undefined", |k| {
        open(k, 1, CHARACTER, 1)
    });
    assert_refused(&mut kernel, "unknown_reason", |k| {
        let convention = market_support::credit_convention(common::reason());
        k.record_world_fact(1, convention).map(drop)
    });
    let convention = market_support::credit_convention(common::reason());
    accept(
        &mut kernel,
        vec![motive(LedgerDirection::Creation), convention],
    );
    // A station, an entity that is no owner, an unknown entity.
    for unknown in [STATION, 9_999, -1] {
        assert_refused(&mut kernel, "credit_unknown_owner", |k| {
            open(k, 1, unknown, 1)
        });
    }
    assert_refused(&mut kernel, "credit_bad_amount", |k| {
        open(k, 1, CHARACTER, -1)
    });
    open(&mut kernel, 1, CHARACTER, 0).expect("opened");
    open(&mut kernel, 1, ORGANISATIONS[0], i64::MAX).expect("opened");
    for owner in [CHARACTER, ORGANISATIONS[0]] {
        assert_refused(&mut kernel, "credit_account_exists", |k| {
            open(k, 1, owner, 1)
        });
    }
    assert_refused(&mut kernel, "depassement", |k| {
        open(k, 1, OTHER_CHARACTER, 1)
    });
    let rich = ORGANISATIONS[0];
    for party in [OTHER_CHARACTER, 9_999, -1] {
        for (debtor, creditor) in [(party, rich), (rich, party)] {
            assert_refused(&mut kernel, "credit_unknown_account", |k| {
                bill(k, 1, debtor, creditor, 1)
            });
        }
    }
    assert_refused(&mut kernel, "credit_same_holder", |k| {
        bill(k, 1, rich, rich, 1)
    });
    for amount in [0, -1] {
        assert_refused(&mut kernel, "credit_bad_amount", |k| {
            bill(k, 1, rich, CHARACTER, amount)
        });
    }
    // The debts of all debtors stay within an integer.
    bill(&mut kernel, 1, CHARACTER, rich, i64::MAX).expect("owed");
    assert_refused(&mut kernel, "depassement", |k| {
        bill(k, 1, CHARACTER, rich, 1)
    });
    assert_eq!(kernel.check_live_state(), Ok(()));
}

/// PD-T04 (PD-I4): the same draws give the same facts; a replay of the log and a restart from
/// a snapshot give the same balances and debts.
#[test]
fn pd_t04_replay_and_snapshot_give_the_same_books() {
    let (mut kernel, last, _) = random_run(5);
    assert_eq!(kernel.fact_log(), random_run(5).0.fact_log());
    let snapshot = kernel.snapshot(last).expect("taken");
    let log = kernel.fact_log().clone();
    let mut restored = Kernel::restore(&snapshot, log.clone(), log.head()).expect("restored");
    let mut replayed = kernel.clone();
    replayed.rebuild_live_state();
    assert_eq!(books(&restored), books(&kernel));
    assert_eq!(books(&replayed), books(&kernel));
    for other in [&mut kernel, &mut restored, &mut replayed] {
        bill(other, last + 1, CHARACTER, STATION, 100_000).expect("billed");
    }
    for other in [&restored, &replayed] {
        assert_eq!(other.fact_log(), kernel.fact_log());
        assert_eq!(books(other), books(&kernel));
        assert_eq!(other.check_live_state(), Ok(()));
    }
}

/// PD-T05 (section 3.2): no rule emits these facts.
#[test]
fn pd_t05_no_rule_emits_these_facts() {
    let mut kernel = credit_world();
    for emitted in [OPENED, BILLED] {
        let mut definition = market_support::rules().remove(0);
        definition.key = "test_bills".to_string();
        definition.emissions[0].fact = TypeRef {
            name: emitted.to_string(),
            version: 1,
        };
        let before = kernel.fact_log().clone();
        let refused = kernel
            .record_rules(1, Vec::new(), vec![definition])
            .expect_err("refused");
        let SubmitError::Admission(error) = refused else {
            panic!("{emitted}: {refused:?}");
        };
        assert_eq!(error.cause, AdmissionCause::UnhandledType, "{emitted}");
        assert_eq!(kernel.fact_log(), &before);
    }
}
