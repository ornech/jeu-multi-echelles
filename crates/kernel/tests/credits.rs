//! Technical guarantees of `specs/noyau/credits-et-achats.md`, section 6, CA-T03 to CA-T09 and
//! CA-T12. CA-T02 is the scenario CA-S1 (`features/achats_en_credits.feature`), CA-T01 and
//! CA-T11 belong to the loader, and CA-T10 is carried by the frozen reference hashes
//! (`live_state_reference.rs`, `canonical_reference.rs`), which this component leaves unchanged.
//! Stations, goods, prices and balances are those of the tests.

mod cargo_support;
mod common;
mod market_support;

use std::collections::{BTreeMap, BTreeSet};

use cargo_support::*;
use kernel::{
    AdmissionCause, DefinitionError, EntityId, FactPayload, Kernel, LedgerDirection, Market,
    SubmitError, TypeRef,
};
use market_support::{Line, declare, fields, inject, market};

const THIRD: i64 = 5_004;
const THIRD_PLACE: EntityId = EntityId(5_004);

fn id(station: i64) -> EntityId {
    EntityId(station.unsigned_abs())
}

fn creation_motive(direction: LedgerDirection) -> FactPayload {
    FactPayload::LedgerReasonDefined {
        ledger_reason: "credit.initial".to_string(),
        designation: "ledger_reason.credit.initial".to_string(),
        direction,
        reason: common::reason(),
    }
}

fn unit(name: &str, decimals: i64) -> FactPayload {
    FactPayload::LedgerUnitDefined {
        unit: name.to_string(),
        designation: format!("unit.{name}"),
        decimals,
        reason: common::reason(),
    }
}

/// The world of the cargo tests, a third station where no vessel is berthed, and the credit
/// types; neither the unit nor the opening reason.
fn bare_world() -> Kernel {
    let mut kernel = world();
    accept(&mut kernel, vec![place(THIRD_PLACE)]);
    kernel
        .record_rules(1, market_support::credit_types(), Vec::new())
        .expect("admitted types");
    kernel
}

fn credit_world() -> Kernel {
    let mut kernel = bare_world();
    let facts = vec![
        creation_motive(LedgerDirection::Creation),
        unit("credit", 3),
        market_support::credit_convention(common::reason()),
    ];
    accept(&mut kernel, facts);
    kernel
}

fn open(kernel: &mut Kernel, tick: u64, station: i64, balance: i64) -> Result<(), SubmitError> {
    let values = [("station", station), ("initial_balance", balance)];
    inject(kernel, tick, "credit.account.opened", fields(&values)).map(drop)
}

#[derive(Clone, Copy)]
struct Purchase {
    container: i64,
    seller: i64,
    buyer: i64,
    good: i64,
    quantity: i64,
    unit_price: i64,
}

fn purchase(kernel: &mut Kernel, tick: u64, p: Purchase) -> Result<(), SubmitError> {
    let values = [
        ("container", p.container),
        ("seller", p.seller),
        ("buyer", p.buyer),
        ("good", p.good),
        ("quantity", p.quantity),
        ("unit_price", p.unit_price),
    ];
    inject(kernel, tick, "cargo.container.purchased", fields(&values)).map(drop)
}

fn balance(kernel: &Kernel, station: i64) -> i64 {
    kernel.credit_balance(id(station)).expect("an account")
}

fn price(kernel: &Kernel, station: i64, good: i64) -> i64 {
    market(kernel).line(station, good).expect("a line").price
}

fn owner(kernel: &Kernel, container: i64) -> Option<EntityId> {
    let held = kernel.cargo_container(id(container)).expect("declared");
    held.content().map(|content| content.owner)
}

const VESSELS: u64 = 8;
const CONTAINERS: i64 = 48;
const FIRST_CONTAINER: i64 = 6_000;

struct Run {
    kernel: Kernel,
    lines: Vec<Line>,
    openings: [i64; 2],
    unaffordable: usize,
}

/// Two stations with accounts and sixteen holds between them, lines whose goods are produced and
/// consumed, then random container declarations, loadings, purchases and unloadings between
/// deadlines. The refused attempts are part of the draw. After every attempt and every
/// deadline, the sum of the balances is the sum of the openings and none is negative (CA-I1,
/// CA-I2).
fn random_run(seed: u64, last: u64) -> Run {
    let mut kernel = credit_world();
    let mut holds = Vec::new();
    for vessel in 0..2 * VESSELS {
        let port = PORTS[usize::from(vessel >= VESSELS)];
        holds.push(register(&mut kernel, 10 + vessel, port, &[(HOLD, 1)])[0]);
    }
    let mut lines = Vec::new();
    for (i, (station, good)) in [PORT_A, PORT_B]
        .into_iter()
        .flat_map(|s| GOODS.map(|g| (s, g)))
        .enumerate()
    {
        let i = u64::try_from(i).unwrap();
        let drawn = Line {
            initial_price: between(seed, 600 + i, 0, 1_500),
            production: between(seed, 100 + i, 0, 300),
            reference_demand: between(seed, 200 + i, 0, 300),
            demand_sensitivity: between(seed, 300 + i, 0, 500),
            price_sensitivity: between(seed, 400 + i, 0, 500),
            coverage: 4,
            ..line(station, good, between(seed, 500 + i, 500, 8_000))
        };
        declare(&mut kernel, 1, &drawn).expect("accepted line");
        lines.push(drawn);
    }
    let openings = [
        between(seed, 700, 0, 3_000_000),
        between(seed, 701, 0, 3_000_000),
    ];
    open(&mut kernel, 1, PORT_A, openings[0]).expect("opened");
    open(&mut kernel, 1, PORT_B, openings[1]).expect("opened");
    let total = openings[0] + openings[1];
    let check = |kernel: &Kernel, tick: u64| {
        let [a, b] = [PORT_A, PORT_B].map(|station| balance(kernel, station));
        assert!(a >= 0 && b >= 0, "seed {seed}, tick {tick}: {a}, {b}");
        assert_eq!(a + b, total, "seed {seed}, tick {tick}");
    };
    let mut unaffordable = 0;
    for tick in 2..=last {
        let draw = |i, low, high| between(seed, 1_000 * tick + i, low, high);
        // Displayed prices change at the deadlines only.
        let displayed = market(&kernel);
        for turn in 0..4 {
            let base = 10 * turn;
            let container_id = FIRST_CONTAINER + draw(base, 1, CONTAINERS);
            let good = draw(base + 4, GOODS[0], GOODS[1]);
            let held = kernel.cargo_container(id(container_id)).cloned();
            // The station where the vessel of the container is berthed.
            let berth = held.as_ref().map_or(PORT_A, |c| {
                let first = holds[..usize::try_from(VESSELS).unwrap()].contains(&c.hold().unwrap());
                if first { PORT_A } else { PORT_B }
            });
            // Sometimes the other station.
            let at = if draw(base + 3, 0, 9) == 0 {
                PORT_A + PORT_B - berth
            } else {
                berth
            };
            let attempt = match draw(base + 1, 0, 5) {
                0 => {
                    let hold = draw(base + 2, 0, i64::try_from(holds.len()).unwrap() - 1);
                    let hold = holds[usize::try_from(hold).unwrap()];
                    container(&mut kernel, tick, container_id, hold)
                }
                1 => {
                    let m = (
                        container_id,
                        at,
                        good,
                        draw(base + 5, -1, HOLD_CAPACITY + 1),
                    );
                    load(&mut kernel, tick, m)
                }
                2..=4 => {
                    // Sometimes a price one thousandth off, sometimes the seller buying.
                    let shown = displayed.line(at, good).expect("a line").price;
                    let buyer = if draw(base + 6, 0, 19) == 0 {
                        at
                    } else {
                        PORT_A + PORT_B - at
                    };
                    let p = Purchase {
                        container: container_id,
                        seller: at,
                        buyer,
                        good,
                        quantity: draw(base + 5, 1, HOLD_CAPACITY),
                        unit_price: shown + i64::from(draw(base + 7, 0, 19) == 0),
                    };
                    purchase(&mut kernel, tick, p)
                }
                _ => {
                    let content = held.as_ref().and_then(|c| c.content());
                    let (good, quantity) = content.map_or((GOODS[0], 1), |c| (c.good, c.quantity));
                    unload(&mut kernel, tick, (container_id, at, good, quantity))
                }
            };
            match attempt {
                Ok(()) | Err(SubmitError::Cargo(_)) => {}
                Err(SubmitError::Credit(error)) => {
                    unaffordable += usize::from(error.code() == "purchase_unaffordable");
                }
                Err(other) => panic!("seed {seed}, tick {tick}: {other:?}"),
            }
            check(&kernel, tick);
        }
        let reactions = kernel.advance_to(tick).expect("advance");
        assert!(reactions.refusals.is_empty(), "{reactions:?}");
        check(&kernel, tick);
    }
    Run {
        kernel,
        lines,
        openings,
        unaffordable,
    }
}

/// CA-T03 (CA-I1, CA-I2), CA-T04 (CG-I1) and CA-I4: after every fact of a random run, the books
/// of each good and of the credits balance, and every content goes back to its owner only.
#[test]
fn ca_t03_and_t04_credits_and_goods_are_conserved_after_every_fact() {
    let (mut purchases, mut unloadings, mut unaffordable) = (0, 0, 0);
    for seed in 0..8 {
        let run = random_run(seed, 120);
        unaffordable += run.unaffordable;
        let mut state = Market::default();
        // Contents as (good, quantity, owner), by container, as the facts of the log say.
        let mut contents: BTreeMap<i64, (i64, i64, i64)> = BTreeMap::new();
        let mut balances: BTreeMap<i64, i64> =
            [(PORT_A, run.openings[0]), (PORT_B, run.openings[1])].into();
        let mut books: BTreeMap<i64, i64> = BTreeMap::new();
        for line in &run.lines {
            *books.entry(line.good).or_default() += line.initial_stock;
        }
        let mut declared = 0;
        for fact in run.kernel.fact_log().iter() {
            kernel::RegionState::apply(&mut state, fact).expect("replayable");
            let FactPayload::Declared(payload) = fact.payload() else {
                continue;
            };
            let f = &payload.fields;
            match payload.fact.name.as_str() {
                "market.line.declared" => declared += 1,
                "market.flows.applied" => {
                    *books.get_mut(&f["good"]).unwrap() += f["produced"] - f["consumed"];
                }
                "cargo.container.loaded" => {
                    let content = (f["good"], f["quantity"], f["station"]);
                    assert!(contents.insert(f["container"], content).is_none());
                }
                "cargo.container.purchased" => {
                    let content = (f["good"], f["quantity"], f["buyer"]);
                    assert!(contents.insert(f["container"], content).is_none());
                    let amount = f["quantity"] * f["unit_price"];
                    *balances.get_mut(&f["buyer"]).unwrap() -= amount;
                    *balances.get_mut(&f["seller"]).unwrap() += amount;
                    assert!(balances.values().all(|b| *b >= 0), "fact {}", fact.id());
                    purchases += 1;
                }
                "cargo.container.unloaded" => {
                    let held = contents.remove(&f["container"]);
                    let named = (f["good"], f["quantity"], f["station"]);
                    assert_eq!(held, Some(named), "fact {}", fact.id());
                    unloadings += 1;
                }
                _ => {}
            }
            if declared < run.lines.len() {
                continue;
            }
            for (good, expected) in &books {
                let in_stations: i64 = [PORT_A, PORT_B]
                    .iter()
                    .map(|station| {
                        let stock = state.line(*station, *good).unwrap().stock;
                        assert!(stock >= 0);
                        stock
                    })
                    .sum();
                let in_containers: i64 = contents
                    .values()
                    .filter(|c| c.0 == *good)
                    .map(|c| c.1)
                    .sum();
                let held = in_stations + in_containers;
                assert_eq!(held, *expected, "seed {seed}, fact {}", fact.id());
            }
        }
        for (station, expected) in balances {
            assert_eq!(balance(&run.kernel, station), expected, "seed {seed}");
        }
        for number in FIRST_CONTAINER + 1..=FIRST_CONTAINER + CONTAINERS {
            let found = run
                .kernel
                .cargo_container(id(number))
                .and_then(|c| c.content())
                .map(|c| (c.good, c.quantity, c.owner));
            let expected = contents.get(&number).map(|c| (c.0, c.1, id(c.2)));
            assert_eq!(found, expected, "seed {seed}, container {number}");
        }
        assert_eq!(market(&run.kernel), state);
        assert_eq!(run.kernel.check_live_state(), Ok(()));
    }
    // The runs exercise what they check.
    assert!(purchases > 100, "{purchases} purchases");
    assert!(unloadings > 30, "{unloadings} unloadings");
    assert!(unaffordable > 15, "{unaffordable} unaffordable purchases");
}

/// A seller at the first port with a large stock, a buyer at the third station, one vessel and
/// one empty container at the first port.
fn shop(price: i64, buyer_balance: i64) -> Kernel {
    let mut kernel = credit_world();
    let hold = register(&mut kernel, 10, PORTS[0], &[(HOLD, 1)])[0];
    for station in [PORT_A, THIRD] {
        let line = Line {
            initial_price: price,
            ..line(station, GOODS[0], 10_000)
        };
        declare(&mut kernel, 1, &line).expect("accepted line");
    }
    open(&mut kernel, 1, PORT_A, 0).expect("opened");
    open(&mut kernel, 1, THIRD, buyer_balance).expect("opened");
    container(&mut kernel, 1, 1, hold).expect("declared");
    kernel
}

fn order(quantity: i64, unit_price: i64) -> Purchase {
    Purchase {
        container: 1,
        seller: PORT_A,
        buyer: THIRD,
        good: GOODS[0],
        quantity,
        unit_price,
    }
}

fn code_of(error: SubmitError) -> &'static str {
    match error {
        SubmitError::Cargo(error) => error.code(),
        SubmitError::Credit(error) => error.code(),
        SubmitError::Definition(DefinitionError::Cargo(error)) => error.code(),
        SubmitError::Definition(DefinitionError::Credit(error)) => error.code(),
        SubmitError::Definition(DefinitionError::UnknownReason) => "unknown_reason",
        other => panic!("{other:?}"),
    }
}

/// CA-T05 (section 3.5).
#[test]
fn ca_t05_the_affordable_quantity_is_accepted_and_one_unit_more_is_refused() {
    let (mut limited, mut nothing) = (0, 0);
    for seed in 0..200 {
        let price = between(seed, 800, 1, 5_000);
        // Below what a full container costs.
        let funds = between(seed, 801, 0, price * HOLD_CAPACITY - 1);
        let mut kernel = shop(price, funds);
        let affordable = kernel
            .affordable_quantity(id(THIRD), id(PORT_A), GOODS[0])
            .expect("both known");
        assert_eq!(affordable, funds / price, "seed {seed}");
        let refused = purchase(&mut kernel, 1, order(affordable + 1, price));
        let refused = refused.expect_err("beyond the balance");
        assert_eq!(code_of(refused), "purchase_unaffordable", "seed {seed}");
        if affordable == 0 {
            nothing += 1;
            continue;
        }
        limited += 1;
        purchase(&mut kernel, 1, order(affordable, price)).expect("affordable");
        assert_eq!(balance(&kernel, THIRD), funds - affordable * price);
        assert_eq!(balance(&kernel, PORT_A), affordable * price);
    }
    assert!(limited > 100 && nothing > 0, "{limited}, {nothing}");
    // A good displayed at zero is affordable without limit, even with an empty account.
    let mut free = shop(0, 0);
    let affordable = free.affordable_quantity(id(THIRD), id(PORT_A), GOODS[0]);
    assert_eq!(affordable, Ok(i64::MAX));
    purchase(&mut free, 1, order(HOLD_CAPACITY, 0)).expect("free");
    assert_eq!(balance(&free, THIRD), 0);
}

/// Section 3.5: a query about a station without account or line is refused.
#[test]
fn the_affordable_quantity_is_refused_without_account_or_line() {
    let kernel = shop(10, 100);
    let ask = |buyer, seller, good| {
        kernel
            .affordable_quantity(id(buyer), id(seller), good)
            .map_err(|error| error.code())
    };
    assert_eq!(ask(PORT_B, PORT_A, GOODS[0]), Err("credit_unknown_account"));
    assert_eq!(ask(THIRD, PORT_A, GOODS[1]), Err("market_unknown_line"));
    assert_eq!(kernel.credit_balance(id(PORT_B)), None);
}

/// CA-T06 (CA-I4, section 3.4). The reception of a purchase at its buyer awaits the arrival of a
/// vessel: here, no station but the owner may receive.
#[test]
fn ca_t06_a_content_is_received_by_its_owner_only() {
    let mut kernel = shop(10, 100_000);
    load(&mut kernel, 1, (1, PORT_A, GOODS[0], 100)).expect("loaded");
    assert_eq!(owner(&kernel, 1), Some(id(PORT_A)));
    unload(&mut kernel, 1, (1, PORT_A, GOODS[0], 100)).expect("received by its owner");
    assert_eq!(owner(&kernel, 1), None);
    purchase(&mut kernel, 1, order(100, 10)).expect("bought");
    assert_eq!(owner(&kernel, 1), Some(id(THIRD)));
    for (station, code) in [(PORT_A, "cargo_not_owner"), (THIRD, "cargo_not_docked")] {
        let refused = unload(&mut kernel, 1, (1, station, GOODS[0], 100));
        assert_eq!(code_of(refused.expect_err(code)), code);
    }
    assert_eq!(owner(&kernel, 1), Some(id(THIRD)));
}

fn assert_refused(
    kernel: &mut Kernel,
    code: &str,
    write: impl FnOnce(&mut Kernel) -> Result<(), SubmitError>,
) {
    let accounts =
        |kernel: &Kernel| [PORT_A, PORT_B, THIRD].map(|station| kernel.credit_balance(id(station)));
    let before = (kernel.fact_log().clone(), accounts(kernel));
    assert_eq!(code_of(write(kernel).expect_err(code)), code);
    assert_eq!(
        (kernel.fact_log().clone(), accounts(kernel)),
        before,
        "{code}"
    );
    assert_eq!(kernel.check_live_state(), Ok(()), "{code}");
}

/// CA-T07 (CA-I3, section 3.6), definitions and openings.
#[test]
fn ca_t07_each_refused_unit_or_opening_leaves_the_log_and_the_state_unchanged() {
    let mut kernel = bare_world();
    assert_refused(&mut kernel, "credit_unit_undefined", |k| {
        open(k, 1, PORT_A, 1)
    });
    for decimals in [-1, 19] {
        assert_refused(&mut kernel, "ledger_bad_unit", |k| {
            record(k, unit("credit", decimals))
        });
    }
    assert_refused(&mut kernel, "unknown_reason", |k| {
        let mut fact = unit("credit", 3);
        if let FactPayload::LedgerUnitDefined { reason, .. } = &mut fact {
            *reason = "test_unknown".to_string();
        }
        record(k, fact)
    });
    // The two bounds of the display scale are admitted.
    accept(
        &mut kernel,
        vec![unit("test_whole", 0), unit("test_fine", 18)],
    );
    accept(&mut kernel, vec![unit("credit", 3)]);
    assert_refused(&mut kernel, "ledger_unit_exists", |k| {
        record(k, unit("credit", 3))
    });
    // No convention names the unit of the accounts yet.
    assert_refused(&mut kernel, "credit_unit_undefined", |k| {
        open(k, 1, PORT_A, 1)
    });
    // The convention needs a defined unit and a creation reason, and is defined once.
    let convention = || market_support::credit_convention(common::reason());
    assert_refused(&mut kernel, "unknown_reason", |k| record(k, convention()));
    let mut destroying = bare_world();
    let facts = vec![
        creation_motive(LedgerDirection::Destruction),
        unit("credit", 3),
    ];
    accept(&mut destroying, facts);
    assert_refused(&mut destroying, "unknown_reason", |k| {
        record(k, convention())
    });
    let mut unitless = bare_world();
    accept(
        &mut unitless,
        vec![creation_motive(LedgerDirection::Creation)],
    );
    assert_refused(&mut unitless, "credit_unit_undefined", |k| {
        record(k, convention())
    });
    accept(
        &mut kernel,
        vec![creation_motive(LedgerDirection::Creation), convention()],
    );
    assert_refused(&mut kernel, "credit_convention_exists", |k| {
        record(k, convention())
    });

    let mut kernel = credit_world();
    let character = i64::try_from(OWNER.0).unwrap();
    for station in [9_999, character, -1] {
        assert_refused(&mut kernel, "credit_unknown_station", |k| {
            open(k, 1, station, 1)
        });
    }
    assert_refused(&mut kernel, "credit_bad_amount", |k| open(k, 1, PORT_A, -1));
    open(&mut kernel, 1, PORT_A, i64::MAX).expect("the largest balance");
    assert_refused(&mut kernel, "credit_account_exists", |k| {
        open(k, 1, PORT_A, 0)
    });
    assert_refused(&mut kernel, "depassement", |k| open(k, 1, PORT_B, 1));
    open(&mut kernel, 1, PORT_B, 0).expect("an empty account");
    assert_eq!(balance(&kernel, PORT_B), 0);
}

/// CA-T07 (CA-I3, section 3.6), purchases and unloadings.
#[test]
fn ca_t07_each_refused_purchase_leaves_the_log_and_the_state_unchanged() {
    let mut kernel = credit_world();
    let hold = register(&mut kernel, 10, PORTS[0], &[(HOLD, 1)])[0];
    let lines = [
        (PORT_A, GOODS[0], 1_000),
        (PORT_A, GOODS[1], 5),
        (PORT_A, OTHER_UNIT_GOOD, 1_000),
        (PORT_B, GOODS[0], 1_000),
        (THIRD, GOODS[0], 0),
        (THIRD, GOODS[1], 0),
        (THIRD, OTHER_UNIT_GOOD, 0),
    ];
    for (station, good, stock) in lines {
        let line = Line {
            initial_price: 10,
            ..line(station, good, stock)
        };
        declare(&mut kernel, 1, &line).expect("accepted line");
    }
    open(&mut kernel, 1, PORT_A, 0).expect("opened");
    open(&mut kernel, 1, PORT_B, 100_000).expect("opened");
    container(&mut kernel, 1, 1, hold).expect("declared");
    container(&mut kernel, 1, 2, hold).expect("declared");
    // A vessel at the second port, for a seller without a line for the good.
    let distant = register(&mut kernel, 11, PORTS[1], &[(HOLD, 1)])[0];
    container(&mut kernel, 1, 3, distant).expect("declared");
    load(&mut kernel, 1, (2, PORT_A, GOODS[0], 100)).expect("loaded");
    let base = order(100, 10);
    // The third station has no account yet, as buyer then as seller.
    assert_refused(&mut kernel, "credit_unknown_account", |k| {
        purchase(k, 1, base)
    });
    assert_refused(&mut kernel, "credit_unknown_account", |k| {
        let p = Purchase {
            seller: THIRD,
            buyer: PORT_B,
            ..base
        };
        purchase(k, 1, p)
    });
    open(&mut kernel, 1, THIRD, 999).expect("opened");
    let refusals = [
        (
            "purchase_same_station",
            Purchase {
                buyer: PORT_A,
                ..base
            },
        ),
        // The buyer, then the seller, without a line for the good.
        (
            "market_unknown_line",
            Purchase {
                buyer: PORT_B,
                good: GOODS[1],
                quantity: 1,
                ..base
            },
        ),
        (
            "market_unknown_line",
            Purchase {
                container: 3,
                seller: PORT_B,
                buyer: THIRD,
                good: GOODS[1],
                ..base
            },
        ),
        (
            "purchase_price_mismatch",
            Purchase {
                unit_price: 9,
                ..base
            },
        ),
        (
            "purchase_price_mismatch",
            Purchase {
                unit_price: 11,
                ..base
            },
        ),
        // 1 000 thousandths for a balance of 999.
        ("purchase_unaffordable", base),
        (
            "cargo_unknown_container",
            Purchase {
                container: 9,
                ..base
            },
        ),
        (
            "cargo_container_not_empty",
            Purchase {
                container: 2,
                ..base
            },
        ),
        (
            "cargo_not_docked",
            Purchase {
                seller: PORT_B,
                buyer: THIRD,
                ..base
            },
        ),
        (
            "cargo_bad_quantity",
            Purchase {
                quantity: 0,
                ..base
            },
        ),
        (
            "cargo_bad_quantity",
            Purchase {
                quantity: HOLD_CAPACITY + 1,
                ..base
            },
        ),
        (
            "cargo_unit_mismatch",
            Purchase {
                good: OTHER_UNIT_GOOD,
                ..base
            },
        ),
        (
            "cargo_stock_insufficient",
            Purchase {
                good: GOODS[1],
                quantity: 6,
                ..base
            },
        ),
    ];
    for (code, p) in refusals {
        assert_refused(&mut kernel, code, |k| purchase(k, 1, p));
    }
    purchase(&mut kernel, 1, order(99, 10)).expect("990 thousandths of 999");
    assert_refused(&mut kernel, "cargo_not_owner", |k| {
        unload(k, 1, (1, PORT_A, GOODS[0], 99))
    });
    // An amount that no integer holds.
    let mut dear = shop(i64::MAX, 100);
    assert_refused(&mut dear, "depassement", |k| {
        purchase(k, 1, order(2, i64::MAX))
    });
}

/// CA-T08 (section 3.3).
#[test]
fn ca_t08_a_deadline_changes_the_displayed_price_and_no_balance() {
    let mut kernel = credit_world();
    let hold = register(&mut kernel, 10, PORTS[0], &[(HOLD, 1)])[0];
    for station in [PORT_A, THIRD] {
        let selling = Line {
            reference_demand: 200,
            price_sensitivity: 500,
            coverage: 4,
            ..line(station, GOODS[0], 800)
        };
        declare(&mut kernel, 1, &selling).expect("accepted line");
    }
    open(&mut kernel, 1, PORT_A, 0).expect("opened");
    open(&mut kernel, 1, THIRD, 1_000_000).expect("opened");
    container(&mut kernel, 1, 1, hold).expect("declared");
    let before = price(&kernel, PORT_A, GOODS[0]);
    purchase(&mut kernel, 2, order(300, before)).expect("bought");
    let accounts = [PORT_A, THIRD].map(|station| balance(&kernel, station));
    assert_eq!(accounts, [300 * before, 1_000_000 - 300 * before]);
    kernel.advance_to(4).expect("advance");
    assert_ne!(price(&kernel, PORT_A, GOODS[0]), before);
    assert_eq!(
        [PORT_A, THIRD].map(|station| balance(&kernel, station)),
        accounts
    );
}

/// CA-T13: an account with a declared level comes back to it at the market deadline of
/// its station, never above, and one without a level keeps its balance.
#[test]
fn ca_t13_a_station_account_is_refilled_to_its_level_at_each_market_deadline() {
    let mut kernel = credit_world();
    for station in [PORT_A, PORT_B, THIRD] {
        declare(&mut kernel, 1, &line(station, GOODS[0], 800)).expect("accepted line");
        open(&mut kernel, 1, station, 700).expect("opened");
    }
    let level = |station, level| fields(&[("station", station), ("level", level)]);
    let declared = "credit.refill.declared";
    inject(&mut kernel, 1, declared, level(PORT_A, 1_000)).expect("declared");
    inject(&mut kernel, 1, declared, level(PORT_B, 500)).expect("declared");
    assert_refused(&mut kernel, "credit_refill_exists", |k| {
        inject(k, 1, declared, level(PORT_A, 2_000)).map(|_| ())
    });
    assert_refused(&mut kernel, "credit_bad_amount", |k| {
        inject(k, 1, declared, level(THIRD, -1)).map(|_| ())
    });
    assert_eq!(balance(&kernel, PORT_A), 700);
    kernel.advance_to(4).expect("advance");
    let balances = [PORT_A, PORT_B, THIRD].map(|station| balance(&kernel, station));
    assert_eq!(balances, [1_000, 700, 700]);
    assert_eq!(kernel.check_live_state(), Ok(()));
}

/// CA-T09 (CA-I5).
#[test]
fn ca_t09_replay_and_snapshot_give_the_same_balances_owners_and_next_fact() {
    let mut after_snapshot = 0;
    for seed in 0..4 {
        let mut kernel = random_run(seed, 40).kernel;
        let snapshot = kernel.snapshot(40).expect("taken");
        // Facts after the snapshot: the restart replays them.
        let numbers = FIRST_CONTAINER + 1..=FIRST_CONTAINER + CONTAINERS;
        for number in numbers.clone() {
            for (seller, buyer) in [(PORT_A, PORT_B), (PORT_B, PORT_A)] {
                let p = Purchase {
                    container: number,
                    seller,
                    buyer,
                    good: GOODS[0],
                    quantity: 1,
                    unit_price: price(&kernel, seller, GOODS[0]),
                };
                // An undeclared or full container, a distant seller or an empty account
                // refuses.
                after_snapshot += usize::from(purchase(&mut kernel, 41, p).is_ok());
            }
        }
        assert_eq!(kernel.check_live_state(), Ok(()));
        let log = kernel.fact_log().clone();
        let head = log.head();
        let mut restored = Kernel::restore(&snapshot, log, head).expect("restored");
        assert_eq!(restored.check_live_state(), Ok(()));
        let state = |k: &Kernel| {
            let balances = [PORT_A, PORT_B].map(|station| k.credit_balance(id(station)));
            let contents: Vec<_> = numbers
                .clone()
                .map(|number| k.cargo_container(id(number)).cloned())
                .collect();
            (balances, contents)
        };
        assert_eq!(state(&restored), state(&kernel), "seed {seed}");
        let owners: BTreeSet<_> = state(&restored)
            .1
            .iter()
            .filter_map(|c| {
                c.as_ref()
                    .and_then(|c| c.content())
                    .map(|content| content.owner)
            })
            .collect();
        assert!(owners.len() == 2, "seed {seed}: {owners:?}");
        let [first, second] = [&mut kernel, &mut restored].map(|k| {
            let outcome = open(k, 42, PORT_A, 1);
            let loaded = numbers.clone().find_map(|number| {
                let content = k.cargo_container(id(number))?.content()?;
                let owner = i64::try_from(content.owner.0).ok()?;
                let m = (number, owner, content.good, content.quantity);
                unload(k, 42, m).ok()
            });
            let next = k.fact_log().iter().next_back().cloned();
            (outcome, loaded, next)
        });
        assert_eq!(first, second, "seed {seed}");
        let [a, b] = [kernel, restored].map(|mut k| k.snapshot(43).expect("taken").state_hash());
        assert_eq!(a, b, "seed {seed}");
    }
    assert!(after_snapshot > 0, "no purchase replayed");
}

/// Section 3.3: no rule buys yet, so none may emit a credit fact.
#[test]
fn a_rule_that_emits_a_credit_fact_is_refused_at_admission() {
    let mut kernel = credit_world();
    for emitted in ["credit.account.opened", "cargo.container.purchased"] {
        let mut definition = market_support::rules().remove(0);
        definition.key = "test_credit".to_string();
        definition.emissions[0].fact = TypeRef {
            name: emitted.to_string(),
            version: 1,
        };
        let before = kernel.fact_log().clone();
        let refused = kernel
            .record_rules(2, Vec::new(), vec![definition])
            .expect_err("refused");
        let SubmitError::Admission(error) = refused else {
            panic!("{emitted}: {refused:?}");
        };
        assert_eq!(error.cause, AdmissionCause::UnhandledType, "{emitted}");
        assert_eq!(kernel.fact_log(), &before);
    }
}

/// CA-T12 (CA-I7): no unit, ledger reason nor good of the game data is named in the kernel,
/// not even the unit of the accounts and the reasons the conventions give it.
#[test]
fn ca_t12_no_unit_reason_nor_good_of_the_game_data_is_a_literal_of_the_kernel() {
    // The conventions of the credit and of the population, which the catalogue gives.
    let convention = ["credit", "credit.initial", "population.initial"];
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut ids = Vec::new();
    for file in ["unite.json", "motif_comptable.json", "bien.json"] {
        let path = root.join("../../data/catalogue").join(file);
        let text = std::fs::read_to_string(&path).expect("readable catalogue file");
        let rows: Vec<serde_json::Value> = serde_json::from_str(&text).expect("JSON rows");
        assert!(!rows.is_empty(), "{file}");
        for row in rows {
            ids.push(row["id"].as_str().expect("an identifier").to_string());
        }
    }
    for name in convention {
        assert!(ids.iter().any(|id| id == name), "{name} is not in the data");
    }
    ids.retain(|id| !market_support::REASONS.contains(&id.as_str()));
    assert!(!ids.is_empty(), "the guard must know the goods");
    let mut sources = 0;
    for entry in std::fs::read_dir(root.join("src")).expect("src is readable") {
        let path = entry.expect("an entry").path();
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        sources += 1;
        let text = std::fs::read_to_string(&path).expect("readable source");
        let code = &text[..text.find("#[cfg(test)]").unwrap_or(text.len())];
        for line in code.lines() {
            let line = line.split("//").next().unwrap_or("");
            for literal in line.split('"').skip(1).step_by(2) {
                assert!(
                    !ids.iter().any(|id| id == literal),
                    "{}: {literal}",
                    path.display()
                );
            }
        }
    }
    assert!(sources > 10);
}
