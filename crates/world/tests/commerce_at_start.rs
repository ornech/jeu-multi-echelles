//! Technical tests CT-T01 to CT-T04 of `specs/noyau/comptoir-et-terminal-commercial.md`, on the
//! single starting world (`data/monde-depart`): its offer, its counters and its carrier.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use kernel::{
    BasketLine, EntityId, Fact, FactPayload, Intent, IntentBody, IntentRejection, Kernel,
    LineVerdict,
};
use serde_json::Value;
use world::starting;

#[path = "common/empties.rs"]
mod empties;

const OFFER: EntityId = EntityId(900_000_000_000);
const ORIGIN: EntityId = EntityId(1);
const START: u64 = 10;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

struct Base {
    kernel: Kernel,
    vessel: EntityId,
    container: EntityId,
}

/// The starting world at `START`, its controlled character at the counter of the origin.
fn base() -> &'static Base {
    static BASE: OnceLock<Base> = OnceLock::new();
    BASE.get_or_init(|| at_counter(|_| {}))
}

/// The same with the sources changed by a test.
fn at_counter(change: impl Fn(&mut world::Sources)) -> Base {
    let root = repository();
    let character = base_character();
    let loaded =
        starting::load_files(&root, &empties::carrier_files(&root)).expect("the starting world");
    let vessel = loaded
        .kernel
        .vessel_view(character)
        .expect("the vessel")
        .vessel;
    let mut sources = loaded.sources;
    empties::empty_containers(&mut sources, vessel.0);
    change(&mut sources);
    let (definitions, objects) = world::build_zero_state(&sources).expect("the starting world");
    let mut kernel = Kernel::from_genesis("r1", definitions).expect("the definitions");
    let policies = kernel::Policies {
        crew_max_hp: sources.crew_max_hp,
        reputation: sources.reputation,
        ..Default::default()
    };
    kernel
        .import_zero_state_with_layouts(objects, policies, Vec::new())
        .expect("the zero state");
    kernel.advance_to(START).expect("advanced");
    let view = kernel.vessel_view(character).expect("the vessel");
    let (vessel, container) = (view.vessel, view.containers[0].id);
    let counter = kernel.station_counter(ORIGIN).expect("a counter");
    let mut base = Base {
        kernel,
        vessel,
        container,
    };
    submit(
        &mut base.kernel,
        "enter",
        IntentBody::CounterEnter {
            counter,
            issuer: None,
        },
    )
    .expect("entered the counter");
    base
}

fn submit(kernel: &mut Kernel, id: &str, body: IntentBody) -> Result<(), IntentRejection> {
    let character = base_character();
    let intent = Intent {
        intent_id: id.to_string(),
        character,
        session_character: character,
        body,
    };
    kernel.submit_intent(START, &intent).map(|_| ())
}

/// The controlled character, read without the base when the base is being built.
fn base_character() -> EntityId {
    static CHARACTER: OnceLock<EntityId> = OnceLock::new();
    *CHARACTER.get_or_init(|| {
        let root = repository();
        let files = empties::carrier_files(&root);
        let rows = starting_world::load(&files, starting_world::game_root(&files).expect("a root"))
            .expect("the rows");
        rows["personnage"]
            .iter()
            .find_map(|p| p["controler"].as_str().map(|_| p["id"].as_u64().unwrap()))
            .map(EntityId)
            .expect("the controlled character")
    })
}

fn basket(quantity: i64) -> IntentBody {
    let base = base();
    IntentBody::BasketSubmit {
        vessel: base.vessel,
        lines: vec![BasketLine {
            contract: OFFER,
            container: Some(base.container),
            quantity: Some(quantity),
        }],
    }
}

fn ids(kernel: &Kernel) -> Vec<String> {
    kernel
        .fact_log()
        .iter()
        .map(|f| f.id().to_string())
        .collect()
}

// CT-T01: the same basket on the same state gives the same facts, the same identifiers and the
// same head of the FactLog.
#[test]
fn ct_t01_the_basket_validation_is_reproducible() {
    let run = || {
        let mut kernel = base().kernel.clone();
        let result = submit(&mut kernel, "basket", basket(1_000));
        (
            format!("{result:?}"),
            ids(&kernel),
            kernel.fact_log().head(),
        )
    };
    let (first, second) = (run(), run());
    assert!(
        first.0.starts_with("Ok"),
        "the basket is accepted: {}",
        first.0
    );
    assert_eq!(first, second);
}

// CT-T02: a refused basket changes no remainder and records no fact.
#[test]
fn ct_t02_a_refused_basket_keeps_every_remainder() {
    let mut kernel = base().kernel.clone();
    let remainder = kernel.delivery_remainder(OFFER);
    let facts = kernel.fact_log().len();
    let refusal = submit(&mut kernel, "too-much", basket(remainder + 1)).expect_err("refused");
    assert_eq!(refusal.reason(), "delivery_basket_revised");
    assert_eq!(kernel.delivery_remainder(OFFER), remainder);
    assert_eq!(kernel.fact_log().len(), facts);
}

#[test]
fn stock_shortage_revises_the_basket_without_accepting_any_part() {
    let mut kernel = base().kernel.clone();
    let good = kernel
        .local_delivery_contracts(ORIGIN)
        .into_iter()
        .find(|offer| offer.contract == OFFER)
        .unwrap()
        .good;
    let stock = kernel.station_stock(ORIGIN, good);
    assert!(stock >= 1_000);
    kernel
        .consume_station_stock(START, ORIGIN, good, stock - 600)
        .expect("stock consumed");
    let facts = kernel.fact_log().len();
    let body = IntentBody::BasketSubmit {
        vessel: base().vessel,
        lines: vec![BasketLine {
            contract: OFFER,
            container: None,
            quantity: Some(1_000),
        }],
    };
    let refusal = submit(&mut kernel, "stock-short", body).expect_err("revised basket");
    match refusal {
        IntentRejection::Basket(lines) => {
            assert_eq!(lines.len(), 1);
            assert_eq!(lines[0].verdict, LineVerdict::Reduced { available: 600 });
        }
        other => panic!("expected a revised basket, got {other:?}"),
    }
    assert_eq!(kernel.fact_log().len(), facts);
    assert_eq!(kernel.station_stock(ORIGIN, good), 600);
}

// A client that reserves its offer to better known carriers refuses it, alone or in a basket, and
// records nothing (interception spec, section 3).
#[test]
fn a_reserved_offer_is_refused() {
    let base = at_counter(|sources| {
        let policy = sources.reputation.as_mut().expect("the policy");
        policy.tiers = vec![kernel::Tier {
            payment: 0,
            points: 1,
        }];
    });
    let mut kernel = base.kernel;
    assert!(kernel.is_contract_reserved(base_character(), OFFER));
    let facts = kernel.fact_log().len();
    let accept = IntentBody::DeliveryContractAccept {
        contract: OFFER,
        vessel: base.vessel,
        container: Some(base.container),
        quantity: Some(1_000),
    };
    let refusal = submit(&mut kernel, "alone", accept.clone()).expect_err("refused");
    assert_eq!(refusal.reason(), "delivery_reputation_insufficient");
    let refusal = submit(&mut kernel, "basket", basket(1_000)).expect_err("refused");
    assert_eq!(refusal.reason(), "delivery_basket_revised");
    assert_eq!(kernel.fact_log().len(), facts);

    let mut open = self::base().kernel.clone();
    assert!(!open.is_contract_reserved(base_character(), OFFER));
    submit(&mut open, "alone", accept).expect("accepted");
}

// A part taken without naming a container is recorded under the second version of its fact: its
// deposit is blocked all the same (contracting spec, section 3.2).
#[test]
fn the_deposit_is_blocked_with_or_without_a_named_container() {
    for container in [Some(base().container), None] {
        let mut kernel = base().kernel.clone();
        let before = kernel.credit_available(base_character()).unwrap();
        let body = IntentBody::BasketSubmit {
            vessel: base().vessel,
            lines: vec![BasketLine {
                contract: OFFER,
                container,
                quantity: Some(1_000),
            }],
        };
        submit(&mut kernel, "deposit", body).expect("the basket is accepted");
        let deposit: i64 = kernel
            .fact_log()
            .iter()
            .filter_map(|fact| match fact.payload() {
                kernel::FactPayload::Declared(fact)
                    if fact.fact.name == "delivery.contract.part.accepted"
                        && fact.fields["beneficiary"] == base_character().0 as i64 =>
                {
                    Some(fact.fields["deposit"])
                }
                _ => None,
            })
            .sum();
        assert!(deposit > 0, "{container:?}: the offer asks for a deposit");
        assert_eq!(
            kernel.credit_available(base_character()),
            Some(before - deposit),
            "{container:?}"
        );
    }
}

// CT-T03: opening the terminal on the same state records readings with the same identifiers.
#[test]
fn ct_t03_the_reading_fact_ids_are_deterministic() {
    let run = || {
        let mut kernel = base().kernel.clone();
        let before = kernel.fact_log().len();
        submit(&mut kernel, "terminal", IntentBody::TerminalOpen).expect("opened");
        kernel
            .fact_log()
            .iter()
            .skip(before)
            .filter(|f| f.fact_type() == "market.price.observed")
            .map(Fact::id)
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    let first = run();
    assert!(!first.is_empty(), "the terminal records readings");
    assert_eq!(first, run());
}

// CT-T04: the reading fact declares its emitters and its kinds.
#[test]
fn ct_t04_the_reading_schema_declares_emitters_and_kinds() {
    let path = repository().join("schemas/facts/market.price.observed.v1.schema.json");
    let schema: Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("the schema")).expect("json");
    assert_eq!(
        schema["x-emitters"],
        serde_json::json!(["intent-validator"])
    );
    assert_eq!(schema["x-kinds"], serde_json::json!(["world"]));
}

#[test]
fn seller_commission_is_fixed_separately_from_the_contract() {
    let mut kernel = base().kernel.clone();
    let counter = kernel.station_counter(ORIGIN).unwrap();
    let faction = kernel.trade_factions_at(ORIGIN, START)[0].issuer;

    submit(
        &mut kernel,
        "seller-counter",
        IntentBody::CounterEnter {
            counter,
            issuer: Some(faction),
        },
    )
    .unwrap();
    assert!(kernel.credit_balance(faction).is_some());
    let snapshot = kernel.snapshot(START).unwrap();
    kernel
        .submit_intent(
            START + 1,
            &Intent {
                intent_id: "seller-basket".into(),
                character: base_character(),
                session_character: base_character(),
                body: basket(1_000),
            },
        )
        .unwrap();
    let assignments: Vec<_> = kernel
        .fact_log()
        .iter()
        .filter_map(|fact| match fact.payload() {
            kernel::FactPayload::Declared(fact)
                if fact.fact.name == "commerce.commission.assigned" =>
            {
                Some(fact)
            }
            _ => None,
        })
        .collect();
    assert_eq!(assignments.len(), 1);
    assert_eq!(assignments[0].fields["issuer"], faction.0 as i64);
    assert_eq!(
        assignments[0].fields["rate"],
        11 - kernel.trade_factions_at(ORIGIN, START).len() as i64
    );
    let accepted_contract = EntityId(assignments[0].fields["contract"] as u64);
    let rate = assignments[0].fields["rate"];
    let log = kernel.fact_log().clone();
    let head = log.head();
    let mut restored = Kernel::restore(&snapshot, log, head).unwrap();
    assert_eq!(restored.check_live_state(), kernel.check_live_state());
    assert_eq!(
        restored.credit_balance(faction),
        kernel.credit_balance(faction)
    );
    let retry = Intent {
        intent_id: "seller-basket".into(),
        character: base_character(),
        session_character: base_character(),
        body: basket(1_000),
    };
    assert!(
        matches!(kernel.intent_status(&retry), kernel::IntentStatus::Same(_)),
        "server must recognise a retry"
    );
    let other = restored.trade_factions_at(ORIGIN, START)[1].issuer;
    let character = base_character();
    let mut now = START + 2;
    let send = |kernel: &mut Kernel, tick, name: &str, body| {
        kernel
            .submit_intent(
                tick,
                &Intent {
                    intent_id: name.into(),
                    character,
                    session_character: character,
                    body,
                },
            )
            .map(|_| ())
    };
    send(
        &mut restored,
        now,
        "switch",
        IntentBody::CounterEnter {
            counter,
            issuer: Some(other),
        },
    )
    .unwrap();
    let contract = restored.delivery_contract(accepted_contract).unwrap();
    send(
        &mut restored,
        now,
        "load",
        IntentBody::CargoLoad {
            container: base().container,
            good: contract.good,
            quantity: contract.quantity,
            executor: None,
        },
    )
    .unwrap();
    let acceleration = match restored.pilot_view(character, 0) {
        kernel::PilotView::On(image) => image.vessel.unwrap().max_acceleration.unwrap(),
        _ => panic!("pilot view"),
    };
    let destination = restored
        .place_name(contract.destination)
        .unwrap()
        .to_string();
    send(
        &mut restored,
        now,
        "depart",
        IntentBody::DepartureOrder {
            destination,
            acceleration_mm_s2: acceleration,
        },
    )
    .unwrap();
    loop {
        now += 50;
        assert!(now < 1_000_000);
        restored.advance_to(now).unwrap();
        if matches!(restored.vessel_state(base().vessel), Ok(kernel::VesselState::Moored { station }) if station == contract.destination)
        {
            break;
        }
    }
    let seller_before = restored.credit_balance(faction).unwrap();
    let other_before = restored.credit_balance(other).unwrap();
    send(
        &mut restored,
        now + 1,
        "unload",
        IntentBody::CargoUnload {
            container: base().container,
            quantity: contract.quantity,
            executor: None,
        },
    )
    .unwrap();
    assert_eq!(
        restored.credit_balance(faction),
        Some(seller_before + contract.payment * rate / 100)
    );
    assert_eq!(restored.credit_balance(other), Some(other_before));
    assert_eq!(
        restored
            .delivery_contract(accepted_contract)
            .unwrap()
            .payment,
        contract.payment
    );
}

#[test]
fn a_split_basket_assigns_each_contract_and_a_refusal_assigns_nothing() {
    let mut kernel = base().kernel.clone();
    let counter = kernel.station_counter(ORIGIN).unwrap();
    let sellers = kernel.trade_factions_at(ORIGIN, START);
    submit(
        &mut kernel,
        "seller",
        IntentBody::CounterEnter {
            counter,
            issuer: Some(sellers[0].issuer),
        },
    )
    .unwrap();
    let mut lines = match basket(1_000) {
        IntentBody::BasketSubmit { lines, .. } => lines,
        _ => unreachable!(),
    };
    lines.push(lines[0]);
    submit(
        &mut kernel,
        "two-parts",
        IntentBody::BasketSubmit {
            vessel: base().vessel,
            lines,
        },
    )
    .unwrap();
    let assigned = |kernel: &Kernel| {
        kernel
            .fact_log()
            .iter()
            .filter(|fact| fact.fact_type() == "commerce.commission.assigned")
            .count()
    };
    assert_eq!(assigned(&kernel), 2);
    let remainder = kernel.delivery_remainder(OFFER);
    assert!(submit(&mut kernel, "too-much", basket(i64::MAX)).is_err());
    assert_eq!(kernel.delivery_remainder(OFFER), remainder);
    assert_eq!(assigned(&kernel), 2);
}

/// The hull, length and width, of each vessel of the world whose class can dock.
fn hulls(sources: &world::Sources) -> BTreeMap<i64, [u64; 2]> {
    let classes = &sources.catalogue["classe_de_vaisseau"].rows;
    let vessels = &sources.world["vaisseau"].rows;
    let hull = |vessel: &Value| {
        let class = classes
            .iter()
            .find(|class| class["id"] == vessel["etre_de_classe"])?;
        class["amarrable"].as_bool().unwrap_or(true).then_some(())?;
        Some((
            vessel["id"].as_i64()?,
            [class["longueur"].as_u64()?, class["largeur"].as_u64()?],
        ))
    };
    vessels.iter().filter_map(hull).collect()
}

/// The hull each dock of a station takes.
fn dock_sizes(layouts: &world::place_layouts::PlaceLayouts, station: i64) -> Vec<[u64; 2]> {
    let station = EntityId(u64::try_from(station).expect("a station id"));
    let layout = layouts.layout(station).expect("a plan").expect("a port");
    let layout: Value = serde_json::from_str(&layout).expect("a plan in JSON");
    serde_json::from_value(layout["dock_footprints"].clone()).expect("dock sizes")
}

/// The world trades without the players: its carriers accept freight offers, deliver them and
/// are paid, week after week, while the ship of the player never leaves on its own. They only
/// take goods that the stations hold: no stock is ever negative. A vessel parked near a station
/// since the zero state is never called to a freed dock (AD-T05), and none flies to a station
/// whose docks are all too small for it. Where no tank lasts, they jump as the players do
/// (specs/noyau/saut-et-emergence.md, rule 8), and what they carry is delivered.
#[test]
fn the_carriers_of_the_world_execute_freight_offers() {
    const WEEKS: u64 = 3;
    let root = repository();
    let world =
        starting::load_files(&root, &empties::carrier_files(&root)).expect("the starting world");
    let hulls = hulls(&world.sources);
    let mut docks = BTreeMap::new();
    let mut kernel = world.kernel;
    let player_vessel = i64::try_from(base().vessel.0).expect("a vessel id");
    let week = 604_800_000 / kernel::TickDuration::REGION_DEFAULT_MS;
    kernel.advance_to(WEEKS * week).expect("advanced");
    let mut settled_weeks = BTreeSet::new();
    let mut movers = BTreeSet::new();
    let mut flown = BTreeSet::new();
    let mut bound = BTreeMap::new();
    let mut jumped = BTreeSet::new();
    let mut delivered_by_jump = 0;
    for entry in kernel.fact_log().iter() {
        let FactPayload::Declared(fact) = entry.payload() else {
            continue;
        };
        if let Some(stock) = fact.fields.get("opening_stock") {
            assert!(
                *stock >= 0,
                "a station gave goods it does not hold: {fact:?}"
            );
        }
        let vessel = fact.fields.get("vessel_id").copied();
        if fact.fact.name == "vessel.flight.arrived" {
            flown.extend(vessel);
        }
        if fact.fact.name == "vessel.jump.emerged" {
            flown.extend(vessel);
            jumped.insert((vessel, fact.fields["station"]));
        }
        if fact.fact.name == "delivery.contract.completed" {
            let vessel = bound.get(&fact.fields["contract"]).copied().flatten();
            delivered_by_jump +=
                usize::from(jumped.contains(&(vessel, fact.fields["destination"])));
        }
        if [
            "vessel.destination.programmed",
            "vessel.clearance.programmed",
        ]
        .contains(&fact.fact.name.as_str())
        {
            let station = fact.fields["destination"];
            let docks = docks
                .entry(station)
                .or_insert_with(|| dock_sizes(&world.layouts, station));
            let hull = vessel.and_then(|vessel| hulls.get(&vessel));
            assert!(
                hull.is_some_and(|hull| docks
                    .iter()
                    .any(|dock| hull[0] <= dock[0] && hull[1] <= dock[1])),
                "a vessel flies where no dock can take it: {fact:?}"
            );
        }
        if fact.fact.name == "vessel.docking.completed" {
            assert!(
                vessel.is_some_and(|vessel| flown.contains(&vessel)),
                "a parked vessel docked without a flight: {fact:?}"
            );
        }
        if fact.fact.name == "delivery.contract.part.settled" {
            settled_weeks.insert(entry.tick().saturating_sub(1) / week);
        }
        if fact.fact.name == "delivery.contract.part.accepted" {
            let ship = fact.fields.get("ship").copied();
            movers.extend(ship);
            bound.insert(fact.fields["part"], ship);
        }
    }
    assert!(
        delivered_by_jump > 0,
        "no carrier of the world delivered from planet to planet"
    );
    assert_eq!(
        settled_weeks,
        (0..WEEKS).collect(),
        "a week without any delivery of the world"
    );
    assert!(!movers.is_empty(), "no vessel accepted an offer");
    assert!(
        !movers.contains(&player_vessel),
        "the ship of the player accepted an offer on its own"
    );
}

/// Regression: at a base without a market, the terminal said the character was not at the counter.
#[test]
fn a_terminal_without_a_market_gives_its_own_reason() {
    let mut base = at_counter(|sources| {
        let lines = sources.world.get_mut("ligne_de_marche").expect("lines");
        lines
            .rows
            .retain(|row| row["tenir_marche"].as_u64() != Some(ORIGIN.0));
    });
    let refusal = submit(&mut base.kernel, "terminal", IntentBody::TerminalOpen).unwrap_err();
    assert_eq!(refusal.reason(), "market_none_here");
}
