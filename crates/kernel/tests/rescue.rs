//! Technical guarantees of `specs/noyau/service-de-depannage.md`, section 6, DE-T02 to DE-T08
//! and DE-T11. DE-T01 and DE-T10 belong to the loader, and DE-T09 is carried by the frozen
//! reference hashes (`live_state_reference.rs`, `canonical_reference.rs`), which this
//! component leaves unchanged. The world is that of the flight tests; owners, prices and
//! natures are those of the tests.

mod common;
mod flight_support;
mod market_support;

use std::collections::BTreeMap;

use flight_support::*;
use kernel::{
    AdmissionCause, DefinitionError, EntityId, Fact, FactPayload, Kernel, Rescue, SubmitError,
    TypeRef, VesselState, philox4x64_10,
};
use market_support::TICK_MS;

const DECLARED: &str = "vessel.distress.declared";
const SERVICE: &str = "rescue.service.declared";
const STARTED: &str = "rescue.mission.started";
const BILLED: &str = "credit.bill.issued";
const COMPLETED: &str = "vessel.rendezvous.completed";
const DOCKED: &str = "vessel.docking.completed";
const REFUELLED: &str = "vessel.refuel.completed";
const TRANSFERRED: &str = "vessel.fuel.transferred";
const ARRIVED: &str = "vessel.flight.arrived";
const EXHAUSTED: &str = "vessel.flight.exhausted";

/// Natures answered by a transfer, by a tow and by nothing.
const DRY: i64 = 1;
const BROKEN: i64 = 2;
const BOARDED: i64 = 3;
const NATURES: [(&str, i64); 3] = [
    ("fuel_exhaustion", DRY),
    ("test_failure", BROKEN),
    ("test_boarding", BOARDED),
];

const RESCUERS: [u64; 2] = [41, 42];
const CLIENTS: [u64; 4] = [11, 12, 13, 14];
/// Thousandths of credit per kilogram; per mille.
const PRICE: i64 = 10_000;
const MARGIN: i64 = 100;

fn number(vessel: u64) -> i64 {
    i64::try_from(vessel).unwrap()
}

/// The owner of a vessel: each vessel has its own.
fn owner(vessel: u64) -> i64 {
    6_000 + number(vessel)
}

/// Registers `vessel` at `station` for an owner of its own: a drive and a hold.
fn register_owned(kernel: &mut Kernel, vessel: u64, station: i64) {
    let vessel_class = format!("test_type.{vessel}");
    let hull = EntityId(100 * vessel + 99);
    accept(
        kernel,
        vec![
            FactPayload::CharacterCreationCompleted {
                character: id(owner(vessel)),
                name: format!("owner {vessel}"),
                place: id(station),
                reason: common::reason(),
            },
            FactPayload::VesselClassDefined {
                vessel_class: vessel_class.clone(),
                designation: format!("vessel.{vessel}"),
                categories: vec!["test_fitting".to_string()],
                slots: vec![kernel::SystemSlot {
                    sort: DRIVE.to_string(),
                    category: "test_fitting".to_string(),
                    count: 1,
                }],
                module_places: 1,
                plan: common::plan(),
                reason: common::reason(),
                dockable: None,
            },
            FactPayload::VesselClassPropertyDeclared {
                vessel_class: vessel_class.clone(),
                property: "container_slots".to_string(),
                value: 4,
                reason: common::reason(),
            },
            place(i64::try_from(hull.0).unwrap()),
            FactPayload::VesselRegistrationCompleted {
                vessel: EntityId(vessel),
                owner: kernel::Owner::Character(id(owner(vessel))),
                vessel_class,
                place: hull,
                moored_at: id(station),
                permanent_identity: format!("PI-{vessel}"),
                name: format!("vessel {vessel}"),
                flag: "reference_flag".to_string(),
                categories: vec!["test_fitting".to_string()],
                systems: vec![kernel::SystemSpec {
                    system: EntityId(100 * vessel + 98),
                    category: "test_fitting".to_string(),
                    components: vec![kernel::ComponentSpec {
                        component: EntityId(100 * vessel + 1),
                        onboard_system: DRIVE.to_string(),
                        state: "test_state".to_string(),
                    }],
                }],
                modules: vec![kernel::ModuleSpec {
                    installed_module: EntityId(100 * vessel + 2),
                    module: HOLD.to_string(),
                    state: "test_state".to_string(),
                }],
                reason: common::reason(),
                dock: None,
            },
        ],
    );
}

fn nature(name: &str, code: i64) -> FactPayload {
    FactPayload::DistressNatureDefined {
        nature: name.to_string(),
        code,
        designation: format!("distress.{name}"),
        transponder_code: 7_700,
        reason: common::reason(),
    }
}

fn account(kernel: &mut Kernel, vessel: u64, balance: i64) {
    let values = [("owner", owner(vessel)), ("initial_balance", balance)];
    send(kernel, 0, "credit.owner_account.opened", &values).expect("opened");
}

/// The flight world with the clients and the rescuers moored at B1, their owners' accounts,
/// the natures and their responses; full tanks for the rescuers; no service.
fn bare_world() -> Kernel {
    let mut kernel = world_of(SETUP);
    for vessel in CLIENTS.into_iter().chain(RESCUERS) {
        register_owned(&mut kernel, vessel, B1);
    }
    let mut types = market_support::distress_types();
    types.extend(market_support::credit_types());
    types.extend(market_support::rescue_types());
    kernel
        .record_rules(0, types, Vec::new())
        .expect("admitted types");
    accept(
        &mut kernel,
        vec![
            FactPayload::LedgerUnitDefined {
                unit: "credit".to_string(),
                designation: "unit.credit".to_string(),
                decimals: 3,
                reason: common::reason(),
            },
            FactPayload::LedgerReasonDefined {
                ledger_reason: "credit.initial".to_string(),
                designation: "ledger_reason.credit.initial".to_string(),
                direction: kernel::LedgerDirection::Creation,
                reason: common::reason(),
            },
            market_support::credit_convention(common::reason()),
        ],
    );
    accept(
        &mut kernel,
        NATURES.map(|(name, code)| nature(name, code)).to_vec(),
    );
    accept(
        &mut kernel,
        vec![
            Rescue::response(DRY, 1, &common::reason()),
            Rescue::response(BROKEN, 2, &common::reason()),
        ],
    );
    for vessel in CLIENTS.into_iter().chain(RESCUERS) {
        account(&mut kernel, vessel, 1_000_000);
    }
    for vessel in RESCUERS {
        fill(&mut kernel, 0, vessel, TANK).expect("filled");
    }
    kernel
}

fn declare(
    kernel: &mut Kernel,
    tick: u64,
    vessel: i64,
    base: i64,
    values: [i64; 3],
) -> Result<(), SubmitError> {
    let [acceleration, price, margin] = values;
    let values = [
        ("vessel_id", vessel),
        ("base", base),
        ("acceleration", acceleration),
        ("fuel_price", price),
        ("fuel_margin", margin),
    ];
    kernel.advance_to(tick).expect("advanced");
    send(kernel, tick, SERVICE, &values)
}

/// The bare world with the services of `rescuers` at B1.
fn world_with(rescuers: &[u64]) -> Kernel {
    let mut kernel = bare_world();
    for &vessel in rescuers {
        declare(&mut kernel, 0, number(vessel), B1, [LIMIT, PRICE, MARGIN]).expect("declared");
    }
    kernel
}

fn call(kernel: &mut Kernel, tick: u64, vessel: u64, nature: i64) -> Result<(), SubmitError> {
    let values = [("vessel_id", number(vessel)), ("nature", nature)];
    send(kernel, tick, DECLARED, &values)
}

fn cut(kernel: &mut Kernel, tick: u64, vessel: u64) -> Result<(), SubmitError> {
    let values = [("vessel_id", number(vessel))];
    send(kernel, tick, "vessel.engine.cut", &values)
}

fn state(kernel: &Kernel, vessel: u64) -> VesselState {
    kernel.vessel_state(EntityId(vessel)).expect("a vessel")
}

fn state_hash(kernel: &Kernel, tick: u64) -> kernel::Hash {
    kernel.clone().snapshot(tick).expect("taken").state_hash()
}

/// The declared facts of the log with the fact that caused each.
fn declared(kernel: &Kernel) -> Vec<(&Fact, &str, &BTreeMap<String, i64>)> {
    kernel
        .fact_log()
        .iter()
        .filter_map(|fact| match fact.payload() {
            FactPayload::Declared(d) => Some((fact, d.fact.name.as_str(), &d.fields)),
            _ => None,
        })
        .collect()
}

fn between(seed: u64, i: u64, low: i64, high: i64) -> i64 {
    let sample = philox4x64_10([i, 0, 0, 0], [seed, 29])[0];
    low + i64::try_from(sample % u64::try_from(high - low + 1).unwrap()).unwrap()
}

/// A mission as the log tells it.
#[derive(Debug)]
struct Told {
    rescuer: i64,
    target: i64,
    response: i64,
    /// Fuel burned to join the target and on the way back; fuel given.
    burned: [i64; 2],
    delivered: i64,
    target_home: bool,
    rescuer_home: bool,
    /// The target was kept off the ground meanwhile, by itself or by a tug: the rescuer goes home by itself.
    recalled: bool,
    bills: Vec<i64>,
}

impl Told {
    fn over(&self) -> bool {
        self.target_home && self.rescuer_home
    }
}

/// The missions of a log without injected flight fact, checking as they are read that no
/// vessel serves two at once (DE-I1) and that none runs dry (DE-I3).
fn told(kernel: &Kernel) -> Vec<Told> {
    let mut missions: Vec<Told> = Vec::new();
    // The consumption of the flight under way of each vessel, by vessel.
    let mut flown: BTreeMap<i64, i64> = BTreeMap::new();
    let mut bases: BTreeMap<i64, i64> = BTreeMap::new();
    // The vessels a tug kept off the ground: it is billed apart, without a mission.
    let mut tugged: Vec<&str> = Vec::new();
    for (fact, name, fields) in declared(kernel) {
        let vessel = fields.get("vessel_id").copied();
        let open = |m: &Told| !m.over();
        match name {
            SERVICE => {
                bases.insert(fields["vessel_id"], fields["base"]);
            }
            STARTED => {
                let (rescuer, target) = (fields["vessel_id"], fields["target"]);
                for other in missions.iter().filter(|m| open(m)) {
                    assert!(
                        other.rescuer != rescuer && other.target != target,
                        "{other:?}"
                    );
                    assert!(
                        other.target != rescuer && other.rescuer != target,
                        "{other:?}"
                    );
                }
                missions.push(Told {
                    rescuer,
                    target,
                    response: fields["response"],
                    burned: [0; 2],
                    delivered: 0,
                    target_home: false,
                    rescuer_home: false,
                    recalled: false,
                    bills: Vec::new(),
                });
            }
            COMPLETED => {
                let found = missions
                    .iter_mut()
                    .rev()
                    .find(|m| Some(m.rescuer) == vessel);
                if let Some(mission) = found {
                    mission.burned[0] = fields["burned"];
                }
            }
            TRANSFERRED => {
                let found = missions
                    .iter_mut()
                    .rev()
                    .find(|m| Some(m.rescuer) == vessel);
                found.expect("a mission").delivered = fields["quantity"];
            }
            ARRIVED => {
                flown.insert(fields["vessel_id"], fields["burned"]);
            }
            DOCKED => {
                let vessel = fields["vessel_id"];
                let found = missions
                    .iter_mut()
                    .rev()
                    .filter(|m| open(m))
                    .find(|m| m.rescuer == vessel || m.target == vessel);
                if let Some(mission) = found {
                    if mission.rescuer == vessel {
                        mission.rescuer_home = true;
                        mission.burned[1] = flown[&vessel];
                    } else {
                        mission.target_home = true;
                    }
                }
            }
            market_support::GROUND_AVOIDED => {
                if fields["assisted"] == 1 {
                    tugged.push(fact.id());
                }
                let served = missions.iter_mut().filter(|m| !m.over());
                for mission in served.filter(|m| Some(m.target) == vessel) {
                    mission.target_home = true;
                    mission.rescuer_home = true;
                    mission.recalled = true;
                }
            }
            BILLED
                if fact
                    .causation()
                    .is_some_and(|cause| tugged.contains(&cause)) => {}
            BILLED => {
                // Paid to the owner of the rescuer by that of the target.
                let found = missions.iter_mut().rev().find(|m| {
                    owner(m.target.unsigned_abs()) == fields["debtor"]
                        && owner(m.rescuer.unsigned_abs()) == fields["creditor"]
                        && m.bills.is_empty()
                });
                let mission = found.unwrap_or_else(|| panic!("{}: no mission", fact.id()));
                mission.bills.push(fields["amount"]);
            }
            EXHAUSTED => {
                for mission in missions.iter().filter(|m| open(m)) {
                    assert!(
                        Some(mission.rescuer) != vessel && Some(mission.target) != vessel,
                        "{mission:?} runs dry"
                    );
                }
            }
            _ => {}
        }
    }
    missions
}

/// DE-I2: what the tanks hold is what entered less what burned, and no credit is created.
fn check_balances(kernel: &Kernel, tick: u64) {
    let vessels: Vec<u64> = CLIENTS.into_iter().chain(RESCUERS).collect();
    let credits: i64 = vessels
        .iter()
        .map(|&v| kernel.credit_balance(id(owner(v))).expect("an account"))
        .sum();
    assert_eq!(credits, 6_000_000, "tick {tick}");
    assert_eq!(kernel.check_live_state(), Ok(()), "tick {tick}");
    let time_ms = i64::try_from(tick).unwrap() * TICK_MS;
    for vessel in vessels {
        let held = kernel
            .fuel_on_board(EntityId(vessel), time_ms)
            .expect("fuel on board");
        assert!((0..=TANK).contains(&held), "tick {tick}: {vessel} {held}");
    }
}

/// Calls and failures drawn at random: the clients leave, refuel, cut their engine and call;
/// nothing else moves a rescuer than the component. Returns the kernel and its last tick.
fn random_run(seed: u64, watched: bool, check: &mut impl FnMut(&Kernel, u64)) -> (Kernel, u64) {
    let mut kernel = world_with(&RESCUERS);
    if watched {
        watch_the_ground(&mut kernel);
    }
    for vessel in CLIENTS {
        fill(&mut kernel, 0, vessel, between(seed, vessel, 500, TANK)).expect("filled");
    }
    let mut tick = 0;
    for i in 0..220 {
        let draw = |k: u64, low, high| between(seed, 100 + 10 * i + k, low, high);
        let next = tick + u64::try_from(draw(0, 1, 12)).unwrap();
        // One tick at a time, so that each is checked.
        while tick < next {
            tick += 1;
            kernel.advance_to(tick).expect("advanced");
            check(&kernel, tick);
        }
        let vessel = CLIENTS[usize::try_from(draw(1, 0, 3)).unwrap()];
        // A vessel a mission is under way for is left to it: no injected flight fact.
        let busy = told_targets(&kernel).contains(&number(vessel));
        let before = kernel.fact_log().len();
        let outcome = match draw(2, 0, 6) {
            0 | 1 if !busy => {
                let station = STATIONS[usize::try_from(draw(3, 0, 2)).unwrap()];
                program(&mut kernel, tick, vessel, station, draw(4, 2_000, LIMIT))
            }
            2 if !busy => {
                let berth = kernel.moored_at(EntityId(vessel));
                let values = [
                    ("vessel_id", number(vessel)),
                    ("station", berth.map_or(B1, |b| number(b.0))),
                    ("quantity", draw(3, 1, 12_000)),
                ];
                send(&mut kernel, tick, REFUELLED, &values)
            }
            3 if !busy => cut(&mut kernel, tick, vessel),
            4 | 5 => call(&mut kernel, tick, vessel, draw(3, DRY, BOARDED)),
            _ => send(
                &mut kernel,
                tick,
                "vessel.distress.cancelled",
                &[("vessel_id", number(vessel))],
            ),
        };
        if outcome.is_err() {
            assert_eq!(kernel.fact_log().len(), before);
        }
        check(&kernel, tick);
    }
    for _ in 0..2_000 {
        tick += 1;
        kernel.advance_to(tick).expect("advanced");
        check(&kernel, tick);
    }
    (kernel, tick)
}

fn told_targets(kernel: &Kernel) -> Vec<i64> {
    told(kernel)
        .into_iter()
        .filter(|m| !m.over())
        .map(|m| m.target)
        .collect()
}

/// DE-T02 (DE-I1 to I4): on random runs, the invariants hold after each tick, every mission
/// brings both vessels home and has the bill of section 3.7.
#[test]
fn de_t02_the_invariants_hold_on_random_runs() {
    let (mut transfers, mut tows, mut tugged) = (0, 0, 0);
    // The second half with the ground watched: a tug may end a mission before its time.
    for seed in 0..12 {
        let mut seen = 0;
        let (kernel, last) = random_run(seed, seed >= 6, &mut |kernel, tick| {
            // The log is read again only once it has grown.
            if kernel.fact_log().len() != seen {
                seen = kernel.fact_log().len();
                check_balances(kernel, tick);
                told(kernel);
            }
        });
        check_balances(&kernel, last);
        let missions = told(&kernel);
        for mission in &missions {
            assert!(mission.over(), "seed {seed}: {mission:?}");
            let fuel = mission.burned[0] + mission.burned[1] + mission.delivered;
            if !mission.recalled {
                assert_eq!(mission.bills, [fuel * PRICE], "seed {seed}: {mission:?}");
            }
            match mission.response {
                1 => transfers += 1,
                _ => tows += 1,
            }
        }
        let tugs = facts(&kernel, market_support::GROUND_AVOIDED)
            .iter()
            .filter(|(_, fields)| fields["assisted"] == 1)
            .count();
        let of_missions: usize = missions.iter().map(|m| m.bills.len()).sum();
        assert_eq!(
            facts(&kernel, BILLED).len(),
            of_missions + tugs,
            "seed {seed}"
        );
        for rescuer in RESCUERS {
            let state = state(&kernel, rescuer);
            assert!(
                matches!(state, VesselState::Moored { .. }),
                "seed {seed}: {state:?}"
            );
        }
        tugged += tugs;
    }
    assert!(
        transfers > 5 && tows > 5 && tugged > 0,
        "{transfers} {tows} {tugged}"
    );
}

/// DE-T04 (DE-I5): the same facts give the same missions, replayed in full or from a snapshot
/// taken during a mission.
#[test]
fn de_t04_a_replay_gives_the_same_missions() {
    for seed in 0..3 {
        let [first, second] = [0, 1].map(|_| random_run(seed, seed == 2, &mut |_, _| {}));
        assert_eq!(first.0.fact_log(), second.0.fact_log(), "seed {seed}");
        assert_eq!(
            state_hash(&first.0, first.1),
            state_hash(&second.0, second.1)
        );
        let mut rebuilt = first.0.clone();
        rebuilt.rebuild_live_state();
        assert_eq!(
            state_hash(&rebuilt, first.1),
            state_hash(&first.0, first.1),
            "seed {seed}"
        );
    }
    // Before the departure, on the way out, alongside, on the way back and once home.
    for tick in [20, 25, 30, 60, 100, 115, 150, 250, 400] {
        let mut kernel = stranded();
        kernel.advance_to(tick).expect("advanced");
        let snapshot = kernel.snapshot(tick).expect("taken");
        let log = kernel.fact_log().clone();
        let head = log.head();
        let mut restored = Kernel::restore(&snapshot, log, head).expect("restored");
        for kernel in [&mut kernel, &mut restored] {
            kernel.advance_to(800).expect("advanced");
            assert_eq!(kernel.check_live_state(), Ok(()), "tick {tick}");
        }
        assert_eq!(restored.fact_log(), kernel.fact_log(), "tick {tick}");
        assert_eq!(
            state_hash(&restored, 801),
            state_hash(&kernel, 801),
            "tick {tick}"
        );
    }
}

/// A client that has left for P1 with little fuel, one rescuer at B1: it runs dry during
/// tick 29, the engine calls for it and its call is answered.
fn stranded() -> Kernel {
    let mut kernel = world_with(&RESCUERS[..1]);
    fill(&mut kernel, 0, CLIENTS[0], 1_000).expect("filled");
    program(&mut kernel, 0, CLIENTS[0], P1, LIMIT).expect("programmed");
    kernel
}

/// The refusal of `attempt` has `code`, and neither the log nor the state changes.
fn assert_refused(
    kernel: &mut Kernel,
    tick: u64,
    code: &str,
    attempt: impl FnOnce(&mut Kernel) -> Result<(), SubmitError>,
) {
    kernel.advance_to(tick).expect("advanced");
    let log = kernel.fact_log().clone();
    let before = state_hash(kernel, tick);
    let found = match attempt(kernel).expect_err(code) {
        SubmitError::Rescue(error) => error.code(),
        SubmitError::Definition(DefinitionError::Rescue(error)) => error.code(),
        SubmitError::Definition(DefinitionError::UnknownReason) => "unknown_reason",
        other => panic!("{code}: {other:?}"),
    };
    assert_eq!(found, code);
    assert_eq!(kernel.fact_log(), &log, "{code}");
    assert_eq!(state_hash(kernel, tick), before, "{code}");
}

/// DE-T03 (section 3.9): a response refused.
#[test]
fn de_t03_each_refused_response_changes_nothing() {
    let mut kernel = world_with(&RESCUERS);
    for (code, payload) in [
        (
            "unknown_reason",
            Rescue::response(BOARDED, 1, "test_no_such_reason"),
        ),
        (
            "rescue_unknown_nature",
            Rescue::response(9, 1, &common::reason()),
        ),
        (
            "rescue_response_exists",
            Rescue::response(DRY, 2, &common::reason()),
        ),
        (
            "rescue_bad_response",
            Rescue::response(BOARDED, 0, &common::reason()),
        ),
        (
            "rescue_bad_response",
            Rescue::response(BOARDED, 3, &common::reason()),
        ),
    ] {
        assert_refused(&mut kernel, 1, code, |k| {
            k.record_world_fact(1, payload).map(drop)
        });
    }
}

/// DE-T03 (section 3.9): a service refused, then the facts no source may write.
#[test]
fn de_t03_each_refused_service_changes_nothing() {
    const CARRIER: u64 = 51;
    const UNPAID: u64 = 52;
    let mut kernel = world_with(&RESCUERS[..1]);
    for vessel in [CARRIER, UNPAID] {
        register_owned(&mut kernel, vessel, B1);
    }
    account(&mut kernel, CARRIER, 0);
    supply(&mut kernel, CARRIER);
    let fine = [LIMIT, PRICE, MARGIN];
    let free = number(RESCUERS[1]);
    for (code, vessel, base, values) in [
        ("rescue_unknown_vessel", 77, B1, fine),
        ("rescue_unknown_vessel", -1, B1, fine),
        ("rescue_service_exists", number(RESCUERS[0]), P1, fine),
        ("rescue_has_supply_service", number(CARRIER), B1, fine),
        ("rescue_unknown_station", free, 77, fine),
        ("rescue_unattached_station", free, NOWHERE, fine),
        ("rescue_no_account", number(UNPAID), B1, fine),
        ("rescue_bad_value", free, B1, [0, PRICE, MARGIN]),
        ("rescue_bad_value", free, B1, [-1, PRICE, MARGIN]),
        ("rescue_bad_value", free, B1, [LIMIT, -1, MARGIN]),
        ("rescue_bad_value", free, B1, [LIMIT, PRICE, -1]),
    ] {
        assert_refused(&mut kernel, 1, code, |k| {
            declare(k, 1, vessel, base, values)
        });
    }
    // A free fuel and no margin are values, not refusals.
    declare(&mut kernel, 1, free, B1, [LIMIT, 0, 0]).expect("declared");
    let values = [
        ("vessel_id", free),
        ("target", number(CLIENTS[0])),
        ("response", 1),
    ];
    let injected = send(&mut kernel, 1, STARTED, &values);
    assert!(
        matches!(injected, Err(SubmitError::EmitterNotAllowed)),
        "{injected:?}"
    );
}

/// Gives `vessel` a container in its hold and a supply service between B1 and P1.
fn supply(kernel: &mut Kernel, vessel: u64) {
    kernel
        .record_rules(1, market_support::supply_types(), Vec::new())
        .expect("admitted types");
    let values = [
        ("container", 9_001),
        ("hold_module", 100 * number(vessel) + 2),
    ];
    send(kernel, 1, "cargo.container.declared", &values).expect("declared");
    for station in [B1, P1] {
        let values = [("station", station), ("initial_balance", 0)];
        send(kernel, 1, "credit.account.opened", &values).expect("opened");
    }
    let values = [
        ("vessel_id", number(vessel)),
        ("first_station", B1),
        ("second_station", P1),
        ("acceleration", LIMIT),
        ("handling_ms", 15 * TICK_MS),
    ];
    send(kernel, 1, "supply.service.declared", &values).expect("served");
}

/// DE-T05 (section 3.2): no rule writes a fact of the component.
#[test]
fn de_t05_no_rule_writes_a_fact_of_the_component() {
    let mut kernel = world_with(&RESCUERS);
    for name in [SERVICE, STARTED] {
        let mut definition = market_support::rules().remove(0);
        definition.key = "test_declaring".to_string();
        definition.emissions[0].fact = TypeRef {
            name: name.to_string(),
            version: 1,
        };
        let refused = kernel.record_rules(0, Vec::new(), vec![definition]);
        match refused {
            Err(SubmitError::Admission(error)) => {
                assert_eq!(error.cause, AdmissionCause::UnhandledType, "{name}");
            }
            other => panic!("{name}: {other:?}"),
        }
    }
}

/// The tick and the vessels of each mission started.
fn started(kernel: &Kernel) -> Vec<(u64, i64, i64)> {
    facts(kernel, STARTED)
        .into_iter()
        .map(|(tick, fields)| (tick, fields["vessel_id"], fields["target"]))
        .collect()
}

/// DE-T06 (section 3.8): an injected fact that diverts the rescuer ends its mission without a
/// bill, and another rescuer answers the call.
#[test]
fn de_t06_a_diverted_rescuer_leaves_the_call_to_another() {
    let mut kernel = world_with(&RESCUERS);
    let [first, second] = RESCUERS;
    let client = CLIENTS[0];
    fill(&mut kernel, 0, client, 1_000).expect("filled");
    program(&mut kernel, 0, client, P1, LIMIT).expect("programmed");
    kernel.advance_to(40).expect("advanced");
    // At equal rendezvous, the smallest identifier leaves.
    assert_eq!(started(&kernel), [(19, number(first), number(client))]);
    cut(&mut kernel, 40, first).expect("diverted");
    kernel.advance_to(41).expect("advanced");
    assert_eq!(
        started(&kernel),
        [
            (19, number(first), number(client)),
            (40, number(second), number(client)),
        ]
    );
    kernel.advance_to(1_000).expect("advanced");
    // The diverted rescuer drifts: it is not free, and nothing more is written for it.
    assert_eq!(state(&kernel, first), VesselState::Adrift);
    assert_eq!(started(&kernel).len(), 2);
    let bills = facts(&kernel, BILLED);
    assert_eq!(bills.len(), 1, "{bills:?}");
    assert_eq!(bills[0].1["creditor"], owner(second));
    for vessel in [client, second] {
        assert_eq!(kernel.moored_at(EntityId(vessel)), Some(id(B1)));
    }
    assert!(kernel.distress_calls().is_empty());
    assert_eq!(kernel.check_live_state(), Ok(()));
}

/// DE-T07 (section 3.4): a rescuer whose tank does not cover the mission stays, and no fact is
/// written; the call waits for a rescuer that can answer it.
#[test]
fn de_t07_a_rescuer_short_of_fuel_stays() {
    const SHORT: u64 = 43;
    let mut kernel = bare_world();
    let client = CLIENTS[0];
    register_owned(&mut kernel, SHORT, B1);
    account(&mut kernel, SHORT, 0);
    fill(&mut kernel, 0, SHORT, 2_000).expect("filled");
    declare(&mut kernel, 0, number(SHORT), B1, [LIMIT, PRICE, MARGIN]).expect("declared");
    fill(&mut kernel, 0, client, 1_000).expect("filled");
    program(&mut kernel, 0, client, P1, LIMIT).expect("programmed");
    kernel.advance_to(13).expect("advanced");
    let before = kernel.fact_log().len();
    kernel.advance_to(40).expect("advanced");
    assert_eq!(state(&kernel, client), VesselState::Adrift);
    // The exhaustion and the call, nothing else.
    let written: Vec<_> = kernel
        .fact_log()
        .iter()
        .skip(before)
        .map(Fact::fact_type)
        .collect();
    assert_eq!(written, [EXHAUSTED, DECLARED]);
    assert_eq!(kernel.moored_at(EntityId(SHORT)), Some(id(B1)));
    // A rescuer that can answer does as soon as it is free.
    let able = number(RESCUERS[0]);
    declare(&mut kernel, 40, able, B1, [LIMIT, PRICE, MARGIN]).expect("declared");
    kernel.advance_to(41).expect("advanced");
    assert_eq!(started(&kernel), [(40, able, number(client))]);
}

/// DE-T08 (section 3.7): once old facts are deleted, the bills are still read.
#[test]
fn de_t08_the_bills_remain_readable_after_the_deletion_of_old_facts() {
    let mut kernel = stranded();
    accept_retention(&mut kernel);
    kernel.advance_to(800).expect("advanced");
    let before = facts(&kernel, BILLED);
    assert_eq!(before.len(), 1);
    let snapshot = kernel.snapshot(800).expect("taken");
    let verified = kernel.verify_snapshot(&snapshot).expect("verified");
    let deletion = kernel.delete_old_facts(&verified).expect("deleted");
    assert!(deletion.removed > 0);
    assert_eq!(facts(&kernel, BILLED), before);
    assert!(facts(&kernel, STARTED).is_empty());
}

/// Keeps bills for good and the other ordinary facts a hundred ticks.
fn accept_retention(kernel: &mut Kernel) {
    for payload in [
        FactPayload::RetentionDurationDefined {
            duration_ms: 100 * TICK_MS,
            reason: common::reason(),
        },
        FactPayload::RetentionKindDefined {
            fact_type: BILLED.to_string(),
            ledger_reason: None,
            reason: common::reason(),
        },
    ] {
        kernel.record_world_fact(0, payload).expect("accepted");
    }
}

/// DE-T11 (DE-I7): the component names no identifier of the data, and no value of the
/// reference service.
#[test]
fn de_t11_the_component_names_no_data_identifier() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let rows = |file: &str| {
        let path = root.join("../../data").join(file);
        let text = std::fs::read_to_string(&path).expect("readable data file");
        let rows: Vec<serde_json::Value> = serde_json::from_str(&text).expect("JSON rows");
        assert!(!rows.is_empty(), "{file}");
        rows
    };
    let mut names = Vec::new();
    for (file, column) in [
        ("catalogue/nature_de_detresse.json", "id"),
        ("monde-reference/organisation.json", "nom"),
        ("monde-reference/vaisseau.json", "identite_permanente"),
        ("monde-reference/vaisseau.json", "nom"),
        ("monde-reference/lieu.json", "nom"),
    ] {
        let before = names.len();
        names.extend(
            rows(file)
                .iter()
                .filter_map(|row| row[column].as_str().map(str::to_string)),
        );
        assert!(names.len() > before, "{file}: {column}");
    }
    let values: Vec<String> = rows("monde-reference/service_de_depannage.json")
        .iter()
        .flat_map(|row| {
            ["acceleration", "prix_du_carburant"]
                .map(|column| row[column].as_i64().expect("a value").to_string())
        })
        .collect();
    let mut literals = 0;
    for file in ["src/rescue.rs", "src/flight/mission.rs"] {
        let source = std::fs::read_to_string(root.join(file)).expect("readable source");
        for line in source.lines() {
            let line = line.split("//").next().unwrap_or("");
            for literal in line.split('"').skip(1).step_by(2) {
                literals += 1;
                // The response of a nature names the facts, not a nature.
                assert!(!names.contains(&literal.to_string()), "{file}: {literal}");
            }
            let digits: String = line.chars().filter(|c| *c != '_').collect();
            for value in &values {
                assert!(!digits.contains(value.as_str()), "{file}: {line}");
            }
        }
    }
    assert!(literals > 10, "the guard must read the component");
}

fn watch_the_ground(kernel: &mut Kernel) {
    let types = vec![market_support::fact_type(market_support::GROUND_AVOIDED)];
    kernel
        .record_rules(0, types, Vec::new())
        .expect("admitted type");
}

/// A vessel run dry on its way down: a tug keeps it off the ground and brings it back. Its call
/// is lifted, its owner pays the fuel of the tug, into debt if need be, and the rescuer that was
/// coming goes home.
#[test]
fn a_vessel_kept_off_the_ground_by_a_tug_is_billed() {
    let vessel = CLIENTS[0];
    let mut kernel = world_with(&RESCUERS);
    watch_the_ground(&mut kernel);
    fill(&mut kernel, 0, vessel, 1_300).expect("filled");
    program(&mut kernel, 0, vessel, P1, LIMIT / 2).expect("programmed");
    kernel.advance_to(300).expect("advanced");
    assert_eq!(facts(&kernel, STARTED).len(), 1, "a rescuer had left");
    let avoided = facts(&kernel, market_support::GROUND_AVOIDED);
    assert_eq!(avoided.len(), 1);
    let (tick, avoided) = &avoided[0];
    assert_eq!(avoided["assisted"], 1);
    let amount = avoided["fuel_kg"] * PRICE;
    assert!(amount > 1_000_000, "more than the owner has");
    let bills = facts(&kernel, BILLED);
    assert_eq!(bills.len(), 1);
    assert_eq!(bills[0].0, *tick);
    assert_eq!(bills[0].1["debtor"], owner(vessel));
    assert_eq!(bills[0].1["amount"], amount);
    assert_eq!(kernel.credit_balance(id(owner(vessel))), Some(0));
    let owed: i64 = kernel
        .debts(id(owner(vessel)))
        .iter()
        .map(|d| d.amount)
        .sum();
    assert_eq!(owed, amount - 1_000_000);
    let lifted = facts(&kernel, "vessel.distress.cancelled");
    assert_eq!(
        lifted.iter().map(|(at, _)| *at).collect::<Vec<_>>(),
        [*tick]
    );
    assert_eq!(
        state(&kernel, vessel),
        VesselState::Moored { station: id(P1) }
    );
    for rescuer in RESCUERS {
        assert_eq!(
            state(&kernel, rescuer),
            VesselState::Moored { station: id(B1) }
        );
        assert_eq!(
            kernel.fuel_on_board(EntityId(rescuer), 300 * TICK_MS),
            Ok(TANK)
        );
    }
    assert_eq!(kernel.check_live_state(), Ok(()));
}
