//! Steps of `socle-monetaire-des-contrats.feature`: a world of two stations and a carrier is
//! built from the figures the scenario states, a delivery contract is declared, and the
//! delivery is driven either by the intents of a character or by the autonomous cycle of the
//! kernel. Money is read from the accounts and the debts of the kernel only.

use cucumber::{given, then, when};
use kernel::{EntityId, FactPayload, Intent, IntentBody, Kernel, Owner};

use crate::supply_support::{
    self, A, B, C, CARRIER, CONTAINERS, LIMIT, Setup, UNATTACHED, accept, bare_world,
    bare_world_owned, berth, entries, send,
};
use crate::{KernelWorld, common, market_support};

/// The good of the scenarios, counted in kilograms.
const METAL: i64 = 10;
const PILOT: EntityId = EntityId(6_001);
const ORGANISATION: EntityId = EntityId(6_002);
const CREW: EntityId = EntityId(6_003);
/// The players who join the crew of the carrier.
const GUESTS: [EntityId; 2] = [EntityId(6_004), EntityId(6_005)];
const CONTRACT: i64 = 7_001;
/// The counter of station A, where its offers are taken.
const COUNTER: i64 = 7_500;
/// The hull of the carrier: the place where its character stands.
const HULL: u64 = 100 * CARRIER + 99;
/// One credit, in thousandths.
const CREDIT: i64 = 1_000;
/// Late enough for a flight from A to B to be over.
const ARRIVED: u64 = 400;

/// What the scenario states, and the worlds built from it.
#[derive(Debug)]
pub struct Payment {
    /// Freight tariff of the good, in credits per kilogram.
    tariff: i64,
    /// Cash of the destination station, in credits.
    cash: i64,
    /// Balance of the character, in credits.
    balance: i64,
    quantity: i64,
    /// Nobody serves aboard the carrier.
    alone: bool,
    kernel: Option<Kernel>,
    twin: Option<Kernel>,
    /// Sum of all the accounts once the contract is accepted.
    total_before: i64,
    /// Number of payment bills once the contract is accepted.
    bills_before: usize,
}

impl Default for Payment {
    fn default() -> Self {
        Payment {
            tariff: 2,
            cash: 1_000,
            balance: 0,
            quantity: 100,
            alone: false,
            kernel: None,
            twin: None,
            total_before: 0,
            bills_before: 0,
        }
    }
}

fn thousandths(credits: i64) -> i64 {
    credits * CREDIT
}

fn raw(id: EntityId) -> i64 {
    i64::try_from(id.0).expect("a small identifier")
}

fn bills(kernel: &Kernel) -> usize {
    entries(kernel, &["credit.bill.issued"]).len()
}

/// All the accounts of the world.
fn total(kernel: &Kernel) -> i64 {
    [A, B, C, UNATTACHED]
        .into_iter()
        .map(|station| raw_balance(kernel, EntityId(u64::try_from(station).unwrap())))
        .chain(
            [PILOT, ORGANISATION, GUESTS[0], GUESTS[1]].map(|holder| raw_balance(kernel, holder)),
        )
        .sum()
}

fn raw_balance(kernel: &Kernel, holder: EntityId) -> i64 {
    kernel.credit_balance(holder).unwrap_or(0)
}

fn character(character: EntityId) -> FactPayload {
    FactPayload::CharacterCreationCompleted {
        character,
        name: format!("character {}", character.0),
        place: EntityId(HULL),
        reason: common::reason(),
    }
}

fn open(kernel: &mut Kernel, owner: EntityId, balance: i64) {
    let values = [("owner", raw(owner)), ("initial_balance", balance)];
    send(kernel, 0, "credit.owner_account.opened", &values).expect("opened");
}

/// The world of the scenario at tick 0: the good, the accounts, the character (or the crew
/// of a carrier owned by an organisation), and no contract yet.
fn build_world(config: &Payment, autonomous: bool) -> Kernel {
    let setup = Setup {
        balances: [1_000_000_000_000, thousandths(config.cash)],
        ..Setup::default()
    };
    let mut kernel = if autonomous {
        bare_world_owned(&setup, Owner::Organisation(ORGANISATION))
    } else {
        bare_world(&setup)
    };
    kernel
        .record_rules(0, market_support::delivery_types(), Vec::new())
        .expect("admitted batch");
    accept(
        &mut kernel,
        vec![FactPayload::MarketGoodDefined {
            good: METAL,
            designation: "good.metal".to_string(),
            unit: "unit.test".to_string(),
            freight_tariff: thousandths(config.tariff),
            reason: common::reason(),
        }],
    );
    for station in [A, B] {
        let stock = 10_000;
        let line = supply_support::line(station, METAL, stock, 0, 0);
        market_support::declare(&mut kernel, 0, &line).expect("a line");
    }
    if autonomous && config.alone {
        open(&mut kernel, ORGANISATION, 0);
    } else if autonomous {
        accept(
            &mut kernel,
            vec![
                character(CREW),
                FactPayload::VesselCrewMemberAssigned {
                    vessel: EntityId(CARRIER),
                    character: CREW,
                    role: None,
                    reason: common::reason(),
                },
            ],
        );
        open(&mut kernel, ORGANISATION, 0);
    } else {
        accept(&mut kernel, vec![character(PILOT)]);
        open(&mut kernel, PILOT, thousandths(config.balance));
    }
    kernel
}

/// The contract is declared with its amount: quantity times tariff.
fn declare(kernel: &mut Kernel, tick: u64, config: &Payment) {
    let values = [
        ("contract", CONTRACT),
        ("offer_station", A),
        ("destination", B),
        ("good", METAL),
        ("quantity", config.quantity),
        ("payment", config.quantity * thousandths(config.tariff)),
    ];
    send(kernel, tick, "delivery.contract.declared", &values).expect("declared");
}

fn schedule(
    kernel: &mut Kernel,
    tick: u64,
    published_at: i64,
    acceptance_deadline: i64,
    expires_at: i64,
) {
    let values = [
        ("contract", CONTRACT),
        ("published_at", published_at),
        ("acceptance_deadline", acceptance_deadline),
        ("expires_at", expires_at),
    ];
    send(kernel, tick, "delivery.contract.scheduled", &values).expect("scheduled");
}

fn intent(id: &str, body: IntentBody) -> Intent {
    Intent {
        intent_id: id.to_string(),
        character: PILOT,
        session_character: PILOT,
        body,
    }
}

fn contract_id() -> EntityId {
    EntityId(u64::try_from(CONTRACT).unwrap())
}

/// The character takes the contract at A, in the first container of the carrier.
fn accept_by_character(kernel: &mut Kernel, tick: u64) {
    // An offer is taken at the counter of its station.
    let counter = EntityId(u64::try_from(COUNTER).unwrap());
    if kernel.counter_of_character(PILOT).is_none() {
        send(
            kernel,
            tick,
            "commerce.counter.declared",
            &[("counter", COUNTER), ("station", A)],
        )
        .expect("a counter");
        kernel
            .submit_intent(
                tick,
                &intent(
                    "enter",
                    IntentBody::CounterEnter {
                        counter,
                        issuer: None,
                    },
                ),
            )
            .expect("entered the counter");
    }
    let body = IntentBody::DeliveryContractAccept {
        contract: contract_id(),
        vessel: EntityId(CARRIER),
        container: Some(EntityId(u64::try_from(CONTAINERS[0]).unwrap())),
        quantity: None,
    };
    kernel
        .submit_intent(tick, &intent("accept", body))
        .expect("an accepted contract");
}

/// Records what the accounts hold once the contract is accepted.
fn mark(payment: &mut Payment) {
    let kernel = payment.kernel.as_ref().expect("a world");
    payment.total_before = total(kernel);
    payment.bills_before = bills(kernel);
}

/// A contract declared and accepted by the character, in a world built from the scenario.
fn accepted_by_character(payment: &mut Payment) {
    let mut kernel = build_world(payment, false);
    declare(&mut kernel, 1, payment);
    accept_by_character(&mut kernel, 2);
    payment.kernel = Some(kernel);
    mark(payment);
}

/// The carrier flies to B; the character unloads the container, which receives and pays the contract.
fn deliver_by_character(kernel: &mut Kernel) {
    kernel.advance_to(3).expect("advanced");
    send(
        kernel,
        3,
        "vessel.destination.programmed",
        &[
            ("vessel_id", i64::try_from(CARRIER).unwrap()),
            ("destination", B),
            ("acceleration", LIMIT),
        ],
    )
    .expect("programmed");
    kernel.advance_to(ARRIVED).expect("advanced");
    assert_eq!(berth(kernel), Some(B), "the carrier is moored at B");
    let container = EntityId(u64::try_from(CONTAINERS[0]).unwrap());
    // The goods of the contract belong to the destination once they are in its hold.
    let load = IntentBody::CargoLoad {
        container,
        good: METAL,
        quantity: 100,
        executor: None,
    };
    kernel
        .submit_intent(ARRIVED, &intent("load", load))
        .expect("goods owned by the destination");
    let unload = IntentBody::CargoUnload {
        container,
        quantity: 100,
        executor: None,
    };
    kernel
        .submit_intent(ARRIVED + 1, &intent("unload", unload))
        .expect("an unloaded container, received and paid");
}

fn kernel(world: &KernelWorld) -> &Kernel {
    world.payment.kernel.as_ref().expect("a world")
}

#[given(regex = r#"^le tarif de fret de "metal" fixé à (\d+) crédits? par kg$"#)]
fn set_tariff(world: &mut KernelWorld, tariff: i64) {
    world.payment.tariff = tariff;
}

#[given(regex = r"^une station de destination dont la caisse contient (\d+) crédits?$")]
fn destination_cash(world: &mut KernelWorld, cash: i64) {
    world.payment.cash = cash;
}

#[given(regex = r"^un personnage dont le compte contient (\d+) crédits?$")]
fn character_balance(world: &mut KernelWorld, balance: i64) {
    world.payment.balance = balance;
}

#[given(regex = r#"^un contrat de (\d+) kg de "metal" accepté par le personnage$"#)]
fn contract_accepted(world: &mut KernelWorld, quantity: i64) {
    world.payment.quantity = quantity;
    accepted_by_character(&mut world.payment);
}

#[given(regex = r#"^un contrat de (\d+) kg de "metal" accepté au tarif de (\d+) crédits par kg$"#)]
fn contract_accepted_at_tariff(world: &mut KernelWorld, quantity: i64, tariff: i64) {
    world.payment.quantity = quantity;
    world.payment.tariff = tariff;
    accepted_by_character(&mut world.payment);
}

#[given("un contrat accepté par le personnage")]
fn some_contract_accepted(world: &mut KernelWorld) {
    let payment = &mut world.payment;
    let mut kernel = build_world(payment, false);
    declare(&mut kernel, 1, payment);
    // The acceptance of the autonomous cycle falls due at tick 10, after the character's.
    schedule(&mut kernel, 1, 1, 10, 20);
    accept_by_character(&mut kernel, 2);
    payment.kernel = Some(kernel);
    mark(payment);
}

#[given("un vaisseau autonome appartenant à une organisation")]
fn autonomous_vessel(_world: &mut KernelWorld) {
    // The world is built once the contract is known: the carrier is registered under the
    // organisation, and a member of its crew stands at the hull.
}

#[given(regex = r#"^un contrat de (\d+) kg de "metal" accepté par ce vaisseau$"#)]
fn contract_accepted_by_vessel(world: &mut KernelWorld, quantity: i64) {
    let payment = &mut world.payment;
    payment.quantity = quantity;
    let mut kernel = build_world(payment, true);
    declare(&mut kernel, 1, payment);
    schedule(&mut kernel, 1, 1, 5, 1_000);
    kernel.advance_to(6).expect("advanced");
    let item = kernel
        .delivery_contract(contract_id())
        .expect("a declared contract");
    assert_eq!(
        item.vessel,
        Some(EntityId(CARRIER)),
        "the autonomous cycle gave the contract to the carrier"
    );
    payment.kernel = Some(kernel);
    mark(payment);
}

#[given("deux mondes de même racine de hasard")]
fn two_worlds(world: &mut KernelWorld) {
    let payment = &mut world.payment;
    let build = |payment: &Payment| {
        let mut kernel = build_world(payment, false);
        declare(&mut kernel, 1, payment);
        accept_by_character(&mut kernel, 2);
        kernel
    };
    payment.kernel = Some(build(payment));
    payment.twin = Some(build(payment));
    mark(payment);
}

#[when(regex = r#"^le tarif de fret de "metal" passe à (\d+) crédits par kg$"#)]
fn tariff_changes(world: &mut KernelWorld, tariff: i64) {
    // A good of the catalogue is defined once: the kernel refuses a second definition, so
    // the tariff of the catalogue cannot move under a contract. The refusal is the point.
    let refused = world
        .payment
        .kernel
        .as_mut()
        .expect("a world")
        .record_world_fact(
            3,
            FactPayload::MarketGoodDefined {
                good: METAL,
                designation: "good.metal".to_string(),
                unit: "unit.test".to_string(),
                freight_tariff: thousandths(tariff),
                reason: common::reason(),
            },
        )
        .is_err();
    assert!(refused, "the catalogue does not redefine a good");
}

#[when("le personnage livre le contrat")]
fn character_delivers(world: &mut KernelWorld) {
    deliver_by_character(world.payment.kernel.as_mut().expect("a world"));
}

#[when("le vaisseau livre le contrat")]
fn vessel_delivers(world: &mut KernelWorld) {
    world
        .payment
        .kernel
        .as_mut()
        .expect("a world")
        .advance_to(ARRIVED)
        .expect("advanced");
}

#[when("le contrat expire sans livraison")]
fn contract_expires(world: &mut KernelWorld) {
    world
        .payment
        .kernel
        .as_mut()
        .expect("a world")
        .advance_to(ARRIVED)
        .expect("advanced");
}

#[when("le même contrat est livré dans les deux")]
fn same_delivery(world: &mut KernelWorld) {
    let payment = &mut world.payment;
    deliver_by_character(payment.kernel.as_mut().expect("a world"));
    deliver_by_character(payment.twin.as_mut().expect("a twin"));
}

#[then(regex = r"^la caisse de la station contient (\d+) crédits?$")]
fn station_cash(world: &mut KernelWorld, expected: i64) {
    let held = kernel(world).credit_balance(EntityId(u64::try_from(B).unwrap()));
    assert_eq!(held, Some(thousandths(expected)));
}

#[then(regex = r"^le compte du personnage contient (\d+) crédits?$")]
fn character_account(world: &mut KernelWorld, expected: i64) {
    assert_eq!(
        kernel(world).credit_balance(PILOT),
        Some(thousandths(expected))
    );
}

#[then(regex = r"^la station doit (\d+) crédits? au personnage$")]
fn station_owes(world: &mut KernelWorld, expected: i64) {
    let debts = kernel(world).debts(EntityId(u64::try_from(B).unwrap()));
    assert_eq!(debts.len(), 1, "one debt: {debts:?}");
    assert_eq!(debts[0].creditor, PILOT);
    assert_eq!(debts[0].amount, thousandths(expected));
}

#[then("le compte de l'organisation est crédité du montant du contrat")]
fn organisation_paid(world: &mut KernelWorld) {
    let payment = &world.payment;
    let amount = payment.quantity * thousandths(payment.tariff);
    assert_eq!(kernel(world).credit_balance(ORGANISATION), Some(amount));
    assert_eq!(bills(kernel(world)), payment.bills_before + 1);
}

#[then(regex = r"^le compte du personnage est crédité de (\d+) crédits?$")]
fn character_credited(world: &mut KernelWorld, expected: i64) {
    let before = thousandths(world.payment.balance);
    assert_eq!(
        kernel(world).credit_balance(PILOT),
        Some(before + thousandths(expected))
    );
}

#[then("aucun paiement n'est enregistré")]
fn no_payment(world: &mut KernelWorld) {
    let payment = &world.payment;
    assert_eq!(bills(kernel(world)), payment.bills_before);
    assert_eq!(
        kernel(world).credit_balance(PILOT),
        Some(thousandths(payment.balance))
    );
    assert!(
        kernel(world)
            .debts(EntityId(u64::try_from(B).unwrap()))
            .is_empty()
    );
}

/// The step "le total des crédits est inchangé", which `credit_steps` shares.
pub fn total_unchanged(world: &KernelWorld) {
    assert_eq!(total(kernel(world)), world.payment.total_before);
}

#[then("les faits et les soldes sont identiques")]
fn identical(world: &mut KernelWorld) {
    let payment = &world.payment;
    let (first, second) = (
        payment.kernel.as_ref().expect("a world"),
        payment.twin.as_ref().expect("a twin"),
    );
    let log = |kernel: &Kernel| {
        kernel
            .fact_log()
            .iter()
            .map(|fact| format!("{fact:?}"))
            .collect::<Vec<_>>()
    };
    assert_eq!(log(first), log(second));
    assert!(bills(first) > bills(&world_before(payment)));
    for holder in [PILOT, ORGANISATION] {
        assert_eq!(first.credit_balance(holder), second.credit_balance(holder));
    }
    for station in [A, B, C, UNATTACHED] {
        let holder = EntityId(u64::try_from(station).unwrap());
        assert_eq!(first.credit_balance(holder), second.credit_balance(holder));
    }
}

/// A world of the same scenario before any delivery, to tell that a payment was made.
fn world_before(payment: &Payment) -> Kernel {
    let mut kernel = build_world(payment, false);
    declare(&mut kernel, 1, payment);
    accept_by_character(&mut kernel, 2);
    kernel
}

#[given("un contrat personnel avec une commission de 9 pour cent pour le vendeur")]
fn seller_commission(world: &mut KernelWorld) {
    commission_world(world, false);
}

#[given(
    "un contrat personnel avec une commission de 9 pour cent pour le vendeur, sans équipage à bord"
)]
fn seller_commission_alone(world: &mut KernelWorld) {
    commission_world(world, true);
}

fn commission_world(world: &mut KernelWorld, alone: bool) {
    let config = Payment {
        quantity: 100,
        alone,
        ..Payment::default()
    };
    let mut kernel = build_world(&config, true);
    accept(&mut kernel, vec![character(PILOT)]);
    open(&mut kernel, PILOT, 0);
    declare(&mut kernel, 1, &config);
    accept_by_character(&mut kernel, 2);
    kernel
        .inject_source_fact(
            2,
            kernel::Emitter::IntentValidator,
            kernel::TypeRef {
                name: "commerce.commission.assigned".into(),
                version: 1,
            },
            [
                ("contract".into(), CONTRACT),
                ("issuer".into(), raw(ORGANISATION)),
                ("rate".into(), 9),
            ]
            .into_iter()
            .collect(),
        )
        .expect("separate commission assignment");
    world.payment = config;
    world.payment.kernel = Some(kernel);
    mark(&mut world.payment);
}

#[given(
    regex = r"^des frais de trajet de (\d+) crédits? et une part d'équipage de (\d+) pour mille entre les deux stations$"
)]
fn trip_expenses(world: &mut KernelWorld, trip: i64, crew: i64) {
    let kernel = world.payment.kernel.as_mut().expect("a world");
    for station in [A, B] {
        let values = [("station", station), ("zone", 1)];
        send(kernel, 2, "delivery.freight_zone.assigned", &values).expect("a zone");
    }
    let values = [
        ("first_zone", 1),
        ("second_zone", 1),
        ("tariff", 100),
        ("trip_expense", thousandths(trip)),
        ("full_load", 100),
        ("crew_share", crew),
    ];
    send(kernel, 2, "delivery.zone_tariff.declared", &values).expect("a tariff");
}

#[given("deux joueurs ont rejoint l'équipage")]
fn guests_aboard(world: &mut KernelWorld) {
    let kernel = world.payment.kernel.as_mut().expect("a world");
    let joined = vec![market_support::fact_type("crew.guest.joined")];
    kernel
        .record_rules(2, joined, Vec::new())
        .expect("admitted batch");
    for guest in GUESTS {
        let assigned = FactPayload::VesselCrewMemberAssigned {
            vessel: EntityId(CARRIER),
            character: guest,
            role: None,
            reason: common::reason(),
        };
        for fact in [character(guest), assigned] {
            kernel.record_world_fact(2, fact).expect("an accepted fact");
        }
        let account = [("owner", raw(guest)), ("initial_balance", 0)];
        send(kernel, 2, "credit.owner_account.opened", &account).expect("opened");
        let fields = [
            ("guest".into(), raw(guest)),
            ("vessel".into(), i64::try_from(CARRIER).unwrap()),
            ("former".into(), 0),
        ];
        let joined = ::kernel::TypeRef {
            name: "crew.guest.joined".into(),
            version: 1,
        };
        kernel
            .inject_source_fact(
                2,
                ::kernel::Emitter::IntentValidator,
                joined,
                fields.into_iter().collect(),
            )
            .expect("joined");
    }
}

#[then(regex = r"^chaque joueur de l'équipage reçoit (\d+) crédits$")]
fn guests_paid(world: &mut KernelWorld, share: i64) {
    for guest in GUESTS {
        assert_eq!(
            kernel(world).credit_balance(guest),
            Some(thousandths(share))
        );
    }
}

#[then("le vendeur reçoit 18 crédits de commission")]
fn seller_received_commission(world: &mut KernelWorld) {
    assert_eq!(
        kernel(world).credit_balance(ORGANISATION),
        Some(thousandths(18))
    );
    assert_eq!(
        kernel(world)
            .delivery_contract(contract_id())
            .unwrap()
            .payment,
        thousandths(200)
    );
}

#[given("une commission due avec une station sans crédits et un transporteur sans crédits")]
fn commission_with_empty_accounts(world: &mut KernelWorld) {
    let config = Payment {
        quantity: 100,
        cash: 0,
        ..Payment::default()
    };
    let mut kernel = build_world(&config, true);
    accept(&mut kernel, vec![character(PILOT)]);
    open(&mut kernel, PILOT, 0);
    declare(&mut kernel, 1, &config);
    accept_by_character(&mut kernel, 2);
    kernel
        .inject_source_fact(
            2,
            kernel::Emitter::IntentValidator,
            kernel::TypeRef {
                name: "commerce.commission.assigned".into(),
                version: 1,
            },
            [
                ("contract".into(), CONTRACT),
                ("issuer".into(), raw(ORGANISATION)),
                ("rate".into(), 9),
            ]
            .into_iter()
            .collect(),
        )
        .unwrap();
    world.payment = config;
    world.payment.kernel = Some(kernel);
    mark(&mut world.payment);
}

#[then("le transporteur doit 18 crédits au vendeur sans création de monnaie")]
fn commission_is_debt(world: &mut KernelWorld) {
    assert_eq!(kernel(world).credit_balance(ORGANISATION), Some(0));
    let debts = kernel(world).debts(PILOT);
    assert_eq!(debts.len(), 1);
    assert_eq!(debts[0].creditor, ORGANISATION);
    assert_eq!(debts[0].amount, thousandths(18));
    total_unchanged(world);
}
