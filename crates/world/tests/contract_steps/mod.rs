//! Steps of `contractualisation.feature`, played on the single starting world
//! (`data/monde-depart`): the offer, the carrier, its vessel and its two containers are the
//! ones of the data. The steps submit intents and read the kernel; they hold no game logic.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use cucumber::{given, then, when};
use kernel::{
    ContractStatus, DeliveryError, EntityId, Intent, IntentBody, IntentRejection, Kernel,
    PilotView, VesselState,
};

use crate::{GenesisWorld, repo};

const CREDIT: i64 = 1_000;
const OFFER: EntityId = EntityId(900_000_000_000);
const ORIGIN: EntityId = EntityId(1);
const DESTINATION: EntityId = EntityId(2);
/// The good of the offer: sugar.
const GOOD: i64 = 2;
/// The tick at which the carrier of the world acts unless a scenario says otherwise.
const START: u64 = 10;
/// Terms of the starting world (`convention_de_livraison`): a late period, in ticks, and the
/// maximum number of late periods.
const LATE_PERIOD: u64 = 1_440;
const MAX_LATE: u64 = 3;

/// The containers the scenarios put aboard: numbers the starting world does not reach.
const CONTAINERS: [u64; 2] = [9_000_000_001, 9_000_000_002];

struct Base {
    kernel: Kernel,
    character: EntityId,
    vessel: EntityId,
    containers: Vec<EntityId>,
    /// The rows of the starting world.
    rows: starting_world::Rows,
}

/// The scenarios follow one offer of the starting world: without an account, the other carriers
/// of the world cannot take what the scenario leaves of it. `kept` is the one that may.
fn idle_carriers(sources: &mut world::Sources, kept: Option<u64>) {
    let owners: BTreeSet<u64> = sources.world["vaisseau"]
        .rows
        .iter()
        .filter_map(|row| row["posseder_par_organisation"].as_u64())
        .filter(|owner| Some(*owner) != kept)
        .collect();
    sources
        .world
        .get_mut("caisse_d_organisation")
        .expect("organization accounts")
        .rows
        .retain(|row| {
            row["organisation"]
                .as_u64()
                .is_none_or(|organization| !owners.contains(&organization))
        });
}

/// Puts two empty containers in the hold of `vessel`: the vessel of the player starts without any.
pub fn empty_containers(sources: &mut world::Sources, vessel: u64) {
    let holds: BTreeSet<u64> = sources.world["caisson"]
        .rows
        .iter()
        .filter_map(|row| row["ranger"].as_u64())
        .collect();
    let modules = &sources.world["module_installe"].rows;
    let model = |row: &serde_json::Value| row["installer_module"].clone();
    let hold_models: Vec<_> = modules
        .iter()
        .filter(|row| row["id"].as_u64().is_some_and(|id| holds.contains(&id)))
        .map(model)
        .collect();
    let hold = modules
        .iter()
        .find(|row| {
            row["equiper_vaisseau"].as_u64() == Some(vessel) && hold_models.contains(&model(row))
        })
        .and_then(|row| row["id"].as_u64())
        .expect("a hold");
    let rows = &mut sources.world.get_mut("caisson").expect("containers").rows;
    for id in CONTAINERS {
        rows.push(serde_json::json!({ "id": id, "ranger": hold }));
    }
}

fn base() -> &'static Base {
    static BASE: OnceLock<Base> = OnceLock::new();
    BASE.get_or_init(|| {
        let loaded = world::starting::load(&repo()).expect("the starting world");
        let files = crate::starting_files();
        let root = starting_world::game_root(&files).expect("a root");
        let rows = starting_world::load(&files, root).expect("the rows");
        let character = rows["personnage"]
            .iter()
            .find_map(|p| p["controler"].as_str().map(|_| p["id"].as_u64().unwrap()))
            .map(EntityId)
            .expect("the controlled character");
        let mut sources = loaded.sources;
        idle_carriers(&mut sources, None);
        let vessel = loaded
            .kernel
            .vessel_view(character)
            .expect("the vessel")
            .vessel;
        empty_containers(&mut sources, vessel.0);
        let (kernel, _) = world::load_zero_state("r1", &sources).expect("the idle carriers");
        let view = kernel.vessel_view(character).expect("the vessel");
        Base {
            vessel: view.vessel,
            containers: view.containers.iter().map(|c| c.id).collect(),
            kernel,
            rows,
            character,
        }
    })
}

#[derive(Debug, Default)]
pub struct Contract {
    kernel: Option<Kernel>,
    tick: u64,
    children: Vec<EntityId>,
    refusal: Option<IntentRejection>,
    total_before: i64,
    /// Balances of the carrier and of the stations once the last child was accepted.
    carrier_after_accept: i64,
    destination_after_accept: i64,
    deposit: i64,
    due: u64,
    delivered: Option<Result<(), IntentRejection>>,
    /// The quantity the scenario unloads from the container.
    loaded: i64,
    /// The summaries of the runs of the reproducibility scenario.
    runs: Vec<String>,
}

fn intent(id: &str, body: IntentBody) -> Intent {
    let character = base().character;
    Intent {
        intent_id: id.to_string(),
        character,
        session_character: character,
        body,
    }
}

fn balance(kernel: &Kernel, holder: EntityId) -> i64 {
    kernel.credit_balance(holder).unwrap_or(0)
}

/// What the carrier pays the port of arrival out of the payment of `quantity`: its part of the
/// trip expense, never above the payment, then the crew's share of the rest.
fn expenses(payment: i64, quantity: i64) -> i64 {
    let rows = &base().rows;
    let zone = |station: EntityId| {
        rows["lieu_de_fret"]
            .iter()
            .find(|p| p["desservir_en_fret"].as_u64() == Some(station.0))
            .expect("a freight zone")["zone"]
            .as_i64()
            .expect("a zone")
    };
    let (from, to) = (zone(ORIGIN), zone(DESTINATION));
    let number = |row: &serde_json::Value, field: &str| row[field].as_i64().expect("a number");
    let tariff = rows["tarif_de_zone"]
        .iter()
        .find(|t| {
            let pair = (number(t, "premiere_zone"), number(t, "seconde_zone"));
            pair == (from, to) || pair == (to, from)
        })
        .expect("a zone tariff");
    let trip = number(tariff, "frais_de_trajet") * quantity / number(tariff, "charge_complete");
    let trip = trip.min(payment);
    trip + (payment - trip) * number(tariff, "part_equipage") / 1_000
}

/// The accounts a delivery moves money between.
fn total(kernel: &Kernel) -> i64 {
    [base().character, ORIGIN, DESTINATION]
        .into_iter()
        .map(|holder| balance(kernel, holder))
        .sum()
}

impl Contract {
    fn kernel(&mut self) -> &mut Kernel {
        if self.kernel.is_none() {
            let mut kernel = base().kernel.clone();
            kernel.advance_to(START).expect("advanced");
            self.kernel = Some(kernel);
            self.tick = START;
        }
        self.kernel.as_mut().expect("a kernel")
    }

    fn advance(&mut self, tick: u64) {
        self.kernel().advance_to(tick).expect("advanced");
        self.tick = tick;
    }

    fn inject(&mut self, name: &str, fields: &[(&str, i64)]) {
        let tick = self.tick;
        let fields: BTreeMap<String, i64> = fields
            .iter()
            .map(|(key, value)| ((*key).to_string(), *value))
            .collect();
        let injection = self
            .kernel()
            .inject_source_fact(
                tick,
                kernel::Emitter::WorldEngine,
                kernel::TypeRef {
                    name: name.to_string(),
                    version: 1,
                },
                fields,
            )
            .expect("injected");
        assert!(injection.errors.is_empty(), "{:?}", injection.errors);
    }

    /// The character walks up to the counter of the offer's station, as an offer can only be
    /// taken there.
    fn stand_at_counter(&mut self) {
        let character = base().character;
        let tick = self.tick;
        let kernel = self.kernel();
        if kernel.counter_of_character(character).is_some() {
            return;
        }
        let counter = kernel
            .station_counter(ORIGIN)
            .expect("a counter at the origin");
        kernel
            .submit_intent(
                tick,
                &intent(
                    "enter-counter",
                    IntentBody::CounterEnter {
                        counter,
                        issuer: None,
                    },
                ),
            )
            .expect("entered the counter");
    }

    /// The carrier of the world accepts `quantity` of the offer in its next free container.
    fn accept(&mut self, quantity: i64) {
        let container = base().containers[self.children.len()];
        let tick = self.tick;
        self.total_before = total(self.kernel());
        let body = IntentBody::DeliveryContractAccept {
            contract: OFFER,
            vessel: base().vessel,
            container: Some(container),
            quantity: Some(quantity),
        };
        self.stand_at_counter();
        let id = format!("accept-{}", self.children.len());
        let result = self
            .kernel()
            .submit_intent(tick, &intent(&id, body))
            .map(|_| ());
        match result {
            Ok(()) => {
                // The id of the child comes from the generator shared by the world: find it.
                let known = self.children.clone();
                let kernel = self.kernel();
                let child = (1..1_000)
                    .map(|offset| EntityId(OFFER.0 + offset))
                    .find(|id| !known.contains(id) && kernel.delivery_part(*id).is_some())
                    .expect("the child contract");
                self.children.push(child);
                self.refusal = None;
                let (carrier, destination) = (base().character, DESTINATION);
                let kernel = self.kernel();
                let part = kernel
                    .delivery_part(child)
                    .unwrap_or_else(|| panic!("no part for {child:?}"));
                let (carrier, destination) =
                    (balance(kernel, carrier), balance(kernel, destination));
                self.deposit = part.deposit;
                self.due = part.due_at;
                self.carrier_after_accept = carrier;
                self.destination_after_accept = destination;
            }
            Err(refusal) => self.refusal = Some(refusal),
        }
    }

    /// The child `index` is loaded at the origin (the goods then belong to the destination
    /// of its contract), the vessel flies to the destination and moors there.
    fn fly(&mut self, index: usize) {
        self.load(index, None);
        self.travel();
    }

    /// The container of the child `index` is loaded where the vessel is, with `quantity` of
    /// the good (the quantity of the contract when `None`).
    fn load(&mut self, index: usize, quantity: Option<i64>) {
        let child = self.children[index];
        let contracted = self
            .kernel()
            .delivery_contract(child)
            .expect("a child")
            .quantity;
        let quantity = quantity.unwrap_or(contracted);
        let tick = self.tick;
        let load = IntentBody::CargoLoad {
            container: base().containers[index],
            good: GOOD,
            quantity,
            executor: None,
        };
        self.loaded = quantity;
        self.kernel()
            .submit_intent(tick, &intent("load", load))
            .expect("loaded");
    }

    /// The vessel flies to the destination and moors there.
    fn travel(&mut self) {
        let tick = self.tick;
        let character = base().character;
        let acceleration = match self.kernel().pilot_view(character, 0) {
            PilotView::On(image) => image
                .vessel
                .and_then(|vessel| vessel.max_acceleration)
                .expect("an acceleration"),
            PilotView::Unavailable => panic!("a pilot view"),
        };
        let destination = self
            .kernel()
            .place_name(DESTINATION)
            .expect("a station name")
            .to_string();
        let depart = IntentBody::DepartureOrder {
            destination,
            acceleration_mm_s2: acceleration,
        };
        self.kernel()
            .submit_intent(tick, &intent("depart", depart))
            .expect("departed");
        let vessel = base().vessel;
        let mut now = tick;
        loop {
            now += 50;
            assert!(now < 1_000_000, "the vessel never arrived");
            self.advance(now);
            if matches!(
                self.kernel().vessel_state(vessel),
                Ok(VesselState::Moored { station }) if station == DESTINATION
            ) {
                break;
            }
        }
    }

    /// The container of the child `index` is unloaded at the current tick: the reception
    /// follows (`specs/noyau/reception-et-paiement.md`).
    fn present(&mut self, index: usize) {
        let child = self.children[index];
        let quantity = self.kernel().delivery_contract(child).unwrap().quantity;
        self.unload(index, quantity);
    }

    fn unload(&mut self, index: usize, quantity: i64) {
        let tick = self.tick;
        self.total_before = total(self.kernel());
        let unload = IntentBody::CargoUnload {
            container: base().containers[index],
            quantity,
            executor: None,
        };
        let result = self
            .kernel()
            .submit_intent(tick + 1, &intent("unload", unload))
            .map(|_| ());
        self.delivered = Some(result);
        self.tick = tick + 1;
    }

    fn status(&mut self, index: usize) -> ContractStatus {
        let child = self.children[index];
        self.kernel()
            .delivery_contract(child)
            .expect("a child")
            .status
    }

    fn summary(&mut self) -> String {
        let kernel = self.kernel();
        let balances = [base().character, ORIGIN, DESTINATION].map(|h| balance(kernel, h));
        let statuses: Vec<String> = (0..4u64)
            .filter_map(|i| kernel.delivery_contract(EntityId(OFFER.0 + i)))
            .map(|c| format!("{:?}", c.status))
            .collect();
        format!(
            "{balances:?} {statuses:?} {}",
            kernel.delivery_remainder(OFFER)
        )
    }
}

fn contract(world: &mut GenesisWorld) -> &mut Contract {
    &mut world.contract
}

fn refused_with(world: &mut GenesisWorld, expected: DeliveryError) {
    match &contract(world).refusal {
        Some(IntentRejection::Delivery(error)) => assert_eq!(*error, expected),
        other => panic!("expected {expected:?}, got {other:?}"),
    }
}

// ---------------------------------------------------------------- Given

#[given("le monde de départ et son offre de 30000 kg de sucre")]
fn world_and_offer(world: &mut GenesisWorld) {
    let c = contract(world);
    let offer = c.kernel().delivery_contract(OFFER).expect("the offer");
    assert_eq!((offer.good, offer.quantity), (GOOD, 30_000));
    assert_eq!(c.kernel().delivery_remainder(OFFER), 30_000);
}

#[given(regex = r"^(\d+) kg de l'offre déjà acceptés$")]
fn already_accepted(world: &mut GenesisWorld, quantity: i64) {
    let c = contract(world);
    c.accept(quantity);
    assert!(c.refusal.is_none(), "{:?}", c.refusal);
}

#[given(regex = r"^(\d+) kg de l'offre acceptés tard dans sa validité$")]
fn accepted_late_in_validity(world: &mut GenesisWorld, quantity: i64) {
    let c = contract(world);
    c.advance(10_000);
    c.accept(quantity);
    assert!(c.refusal.is_none(), "{:?}", c.refusal);
}

#[given(
    regex = r"^un lieu d'offre contrôlé par une organisation au taux de caution de (\d+) millièmes?$"
)]
fn deposit_rate(world: &mut GenesisWorld, rate: i64) {
    let c = contract(world);
    let organization = c
        .kernel()
        .station_organization(ORIGIN)
        .expect("the organization of the offer station");
    let organization = i64::try_from(organization.0).expect("an id");
    c.inject(
        "organization.deposit_rate.defined",
        &[("organization", organization), ("rate", rate)],
    );
}

#[given(regex = r"^un transporteur dont le solde est de (\d+) crédits?$")]
fn carrier_balance(world: &mut GenesisWorld, credits: i64) {
    let c = contract(world);
    let carrier = base().character;
    let current = balance(c.kernel(), carrier);
    let excess = current - credits * CREDIT;
    assert!(excess >= 0, "the carrier holds less than {credits} credits");
    if excess > 0 {
        c.inject(
            "credit.bill.issued",
            &[
                ("debtor", i64::try_from(carrier.0).expect("an id")),
                ("creditor", i64::try_from(DESTINATION.0).expect("an id")),
                ("amount", excess),
            ],
        );
    }
    assert_eq!(balance(c.kernel(), carrier), credits * CREDIT);
}

#[given(regex = r"^(\d+) kg de l'offre acceptés au taux de caution de (\d+) millièmes?$")]
fn accepted_at_rate(world: &mut GenesisWorld, quantity: i64, rate: i64) {
    deposit_rate(world, rate);
    accept_by_carrier(world, quantity);
    let c = contract(world);
    assert!(c.refusal.is_none(), "{:?}", c.refusal);
}

#[given("deux contrats fils de la même offre acceptés à des moments différents")]
fn two_children(world: &mut GenesisWorld) {
    let c = contract(world);
    c.accept(3_000);
    c.advance(5_000);
    c.accept(3_000);
    assert_eq!(c.children.len(), 2, "{:?}", c.refusal);
}

#[given("aucune acceptation de l'offre par un personnage")]
fn no_acceptance(world: &mut GenesisWorld) {
    let c = contract(world);
    assert_eq!(c.kernel().delivery_remainder(OFFER), 30_000);
}

#[given("un transporteur autonome disposant d'un compte")]
fn funded_autonomous_carrier(world: &mut GenesisWorld) {
    // In this scenario, leave the equipped player ship to its crew: it is
    // already at the offer station and gets two empty containers. Its owner gets
    // the balance the scenario asks for, above the one of the starting world.
    // This is a local fixture, not a change to the initial world.
    let loaded = world::starting::load(&repo()).expect("the starting world");
    let mut sources = loaded.sources;
    let vessel = base().vessel;
    let crew = sources.world["equipage"]
        .rows
        .iter()
        .find(|row| row["exploiter"].as_u64() == Some(vessel.0))
        .and_then(|row| row["id"].as_u64())
        .expect("the carrier crew");
    for member in &mut sources
        .world
        .get_mut("personnage")
        .expect("characters")
        .rows
    {
        if member["appartenir_equipage"].as_u64() == Some(crew) {
            member["controler"] = serde_json::Value::Null;
        }
    }
    let owner = sources.world["vaisseau"]
        .rows
        .iter()
        .find(|row| row["id"].as_u64() == Some(vessel.0))
        .and_then(|row| row["posseder_par_organisation"].as_u64())
        .expect("the carrier owner");
    let account = sources
        .world
        .get_mut("caisse_d_organisation")
        .expect("organization accounts")
        .rows
        .iter_mut()
        .find(|row| row["organisation"].as_u64() == Some(owner))
        .expect("the account of the carrier owner");
    account["solde_initial"] = serde_json::json!(100_000 * CREDIT);
    idle_carriers(&mut sources, Some(owner));
    empty_containers(&mut sources, vessel.0);
    // Let this offer fall due immediately after the fixture is ready. Otherwise
    // a week of unrelated autonomous trade can send the carrier elsewhere first.
    let offer = sources
        .world
        .get_mut("contrat_de_livraison")
        .expect("delivery offers")
        .rows
        .iter_mut()
        .find(|row| row["id"].as_u64() == Some(OFFER.0))
        .expect("the test offer");
    offer["echeance_attribution"] = serde_json::json!(START + 1);
    let (mut kernel, _) =
        world::load_zero_state("r1", &sources).expect("the autonomous carrier fixture");
    kernel.advance_to(START).expect("advanced");
    assert_eq!(kernel.moored_at(vessel), Some(ORIGIN));
    assert!(base().containers.iter().all(|id| {
        kernel
            .cargo_container(*id)
            .is_some_and(|c| c.content().is_none())
    }));
    let beneficiary = kernel.vessel_owner(vessel).unwrap_or(base().character);
    let c = contract(world);
    c.kernel = Some(kernel);
    c.tick = START;
    assert!(
        c.kernel()
            .credit_available(beneficiary)
            .is_some_and(|available| available >= 100_000 * CREDIT)
    );
}

#[given("une offre acceptée par fractions puis livrée avec retard")]
fn run_once(world: &mut GenesisWorld) {
    let summary = late_run();
    contract(world).runs.push(summary);
}

/// A complete run: two parts accepted, the first delivered in its first late period.
fn late_run() -> String {
    let mut c = Contract::default();
    c.accept(3_000);
    c.accept(7_000);
    c.fly(0);
    let tick = c.due + 100;
    c.advance(tick);
    c.present(0);
    c.summary()
}

// ----------------------------------------------------------------- When

#[when(regex = r"^le transporteur du monde accepte (\d+) kg de l'offre$")]
fn accept_by_carrier(world: &mut GenesisWorld, quantity: i64) {
    contract(world).accept(quantity);
}

#[when("l'offre expire")]
fn offer_expires(world: &mut GenesisWorld) {
    contract(world).advance(20_200);
}

#[when("le transporteur livre avant l'échéance")]
fn delivers_on_time(world: &mut GenesisWorld) {
    let c = contract(world);
    c.fly(0);
    assert!(c.tick < c.due, "the flight ends after the due tick");
    c.present(0);
}

#[when(regex = r"^le transporteur livre au cours de la (\d+)(?:re|e) période de retard$")]
fn delivers_late(world: &mut GenesisWorld, period: u64) {
    let c = contract(world);
    c.fly(0);
    let tick = c.due + (period - 1) * LATE_PERIOD + 100;
    c.advance(tick);
    c.present(0);
}

#[when("le délai de retard maximal est dépassé sans livraison")]
fn default_passes(world: &mut GenesisWorld) {
    let c = contract(world);
    c.fly(0);
    let tick = c.due + (MAX_LATE + 1) * LATE_PERIOD;
    c.advance(tick);
    c.present(0);
}

#[when("le premier passe en défaut")]
fn first_defaults(world: &mut GenesisWorld) {
    let c = contract(world);
    let first = c.children[0];
    let due = c.kernel().delivery_part(first).expect("a part").due_at;
    let tick = due + (MAX_LATE + 1) * LATE_PERIOD;
    c.advance(tick);
}

#[when("le monde passe l'échéance d'attribution de l'offre")]
fn deadline_passes(world: &mut GenesisWorld) {
    let c = contract(world);
    let deadline = c
        .kernel()
        .delivery_schedule(OFFER)
        .expect("the offer schedule")
        .acceptance_deadline;
    c.advance(deadline);
}

#[when("le monde est rejoué avec la même racine de hasard")]
fn replay(world: &mut GenesisWorld) {
    let summary = late_run();
    contract(world).runs.push(summary);
}

// ----------------------------------------------------------------- Then

#[then(regex = r"^un contrat fils de (\d+) kg payé (\d+) crédits existe$")]
fn child_exists(world: &mut GenesisWorld, quantity: i64, credits: i64) {
    let c = contract(world);
    assert!(c.refusal.is_none(), "{:?}", c.refusal);
    let child = *c.children.last().expect("a child");
    let found = c
        .kernel()
        .delivery_contract(child)
        .expect("a child contract");
    assert_eq!(
        (found.quantity, found.payment),
        (quantity, credits * CREDIT)
    );
}

#[then(regex = r"^la quantité restante de l'offre est de (\d+) kg$")]
fn remainder(world: &mut GenesisWorld, quantity: i64) {
    assert_eq!(contract(world).kernel().delivery_remainder(OFFER), quantity);
}

#[then("l'acceptation est refusée pour quantité insuffisante")]
fn refused_quantity(world: &mut GenesisWorld) {
    refused_with(world, DeliveryError::InsufficientQuantity);
}

#[then("l'acceptation est refusée pour caution non couverte")]
fn refused_deposit(world: &mut GenesisWorld) {
    refused_with(world, DeliveryError::InsufficientDeposit);
}

#[then(regex = r"^le contrat fils de (\d+) kg est toujours accepté$")]
fn child_still_accepted(world: &mut GenesisWorld, quantity: i64) {
    let c = contract(world);
    let found = {
        let id = c.children[0];
        c.kernel().delivery_contract(id)
    }
    .expect("a child");
    assert_eq!(found.quantity, quantity);
    assert_eq!(found.status, ContractStatus::Accepted);
}

#[then(regex = r"^la caution du contrat fils est de (\d+) crédits?$")]
fn deposit_is(world: &mut GenesisWorld, credits: i64) {
    assert_eq!(contract(world).deposit, credits * CREDIT);
}

#[then(regex = r"^le solde disponible du transporteur est de (\d+) crédits?$")]
fn available_is(world: &mut GenesisWorld, credits: i64) {
    let c = contract(world);
    let available = c.kernel().credit_available(base().character);
    assert_eq!(available, Some(credits * CREDIT));
}

#[then("le total des crédits est inchangé")]
fn total_unchanged(world: &mut GenesisWorld) {
    let c = contract(world);
    let before = c.total_before;
    assert_eq!(total(c.kernel()), before);
}

fn delivered(world: &mut GenesisWorld) {
    let c = contract(world);
    assert_eq!(c.delivered, Some(Ok(())), "the delivery");
}

#[then(regex = r"^le transporteur a récupéré sa caution de (\d+) crédits$")]
fn deposit_returned(world: &mut GenesisWorld, credits: i64) {
    delivered(world);
    let c = contract(world);
    assert_eq!(c.deposit, credits * CREDIT);
    let carrier = base().character;
    let (balance, available) = (
        balance(c.kernel(), carrier),
        c.kernel().credit_available(carrier),
    );
    assert_eq!(available, Some(balance), "nothing stays blocked");
}

#[then("la station destinataire n'a reçu aucune pénalité")]
fn no_penalty(world: &mut GenesisWorld) {
    let c = contract(world);
    let part = {
        let id = c.children[0];
        c.kernel().delivery_contract(id)
    }
    .unwrap();
    let payment = part.payment;
    let delta = balance(c.kernel(), DESTINATION) - c.destination_after_accept;
    assert_eq!(delta, -payment + expenses(payment, part.quantity));
}

#[then(regex = r"^le transporteur a reçu le paiement de (\d+) crédits$")]
fn payment_received(world: &mut GenesisWorld, credits: i64) {
    delivered(world);
    let c = contract(world);
    let payment = {
        let id = c.children[0];
        c.kernel().delivery_contract(id)
    }
    .unwrap()
    .payment;
    assert_eq!(payment, credits * CREDIT);
}

#[then(regex = r"^la station destinataire a reçu une pénalité de (\d+) crédits$")]
fn penalty_received(world: &mut GenesisWorld, credits: i64) {
    delivered(world);
    let c = contract(world);
    let part = {
        let id = c.children[0];
        c.kernel().delivery_contract(id)
    }
    .unwrap();
    let payment = part.payment;
    let delta = balance(c.kernel(), DESTINATION) - c.destination_after_accept;
    assert_eq!(
        delta,
        -payment + expenses(payment, part.quantity) + credits * CREDIT
    );
}

#[then(regex = r"^le transporteur a récupéré (\d+) crédits? de sa caution de (\d+) crédits$")]
fn deposit_partly_returned(world: &mut GenesisWorld, returned: i64, deposit: i64) {
    let c = contract(world);
    assert_eq!(c.deposit, deposit * CREDIT);
    let part = {
        let id = c.children[0];
        c.kernel().delivery_contract(id)
    }
    .unwrap();
    let payment = part.payment;
    let carrier = base().character;
    let gain = balance(c.kernel(), carrier) - c.carrier_after_accept;
    // The carrier is paid net of the trip expenses, then loses the part of the deposit it did
    // not recover.
    assert_eq!(
        gain,
        payment - expenses(payment, part.quantity) - (deposit - returned) * CREDIT
    );
    assert_eq!(
        c.kernel().credit_available(carrier),
        Some(balance(c.kernel(), carrier))
    );
}

#[then("le contrat fils est en défaut")]
fn child_defaulted(world: &mut GenesisWorld) {
    assert_eq!(contract(world).status(0), ContractStatus::Defaulted);
}

#[then(regex = r"^la station destinataire a reçu les (\d+) crédits de caution$")]
fn deposit_seized(world: &mut GenesisWorld, credits: i64) {
    let c = contract(world);
    let delta = balance(c.kernel(), DESTINATION) - c.destination_after_accept;
    assert_eq!(delta, credits * CREDIT);
}

#[then("une livraison du contrat fils est refusée")]
fn delivery_refused(world: &mut GenesisWorld) {
    // The unloading is a cargo movement; the reception of a defaulted contract is ignored.
    assert_eq!(contract(world).status(0), ContractStatus::Defaulted);
}

#[then("aucun paiement n'a été émis pour ce contrat fils")]
fn no_payment(world: &mut GenesisWorld) {
    let c = contract(world);
    let carrier = base().character;
    let loss = c.carrier_after_accept - balance(c.kernel(), carrier);
    assert_eq!(loss, c.deposit, "the carrier only lost its deposit");
}

#[then("le second est toujours accepté")]
fn second_accepted(world: &mut GenesisWorld) {
    let c = contract(world);
    assert_eq!(c.status(0), ContractStatus::Defaulted);
    let second = c.children[1];
    let due = c.kernel().delivery_part(second).map(|p| p.due_at);
    assert_eq!(
        c.status(1),
        ContractStatus::Accepted,
        "{second:?} {due:?} at {}",
        c.tick
    );
}

#[then("sa caution est inchangée")]
fn deposit_unchanged(world: &mut GenesisWorld) {
    let c = contract(world);
    let part = {
        let id = c.children[1];
        c.kernel().delivery_part(id)
    }
    .expect("a part");
    assert_eq!(part.deposit, c.deposit);
}

#[then(regex = r"^chaque contrat fils attribué est de (\d+) kg au moins ou égal au reste$")]
fn autonomous_children(world: &mut GenesisWorld, minimum: i64) {
    let c = contract(world);
    for index in 1..=8u64 {
        if let Some(child) = c.kernel().delivery_contract(EntityId(OFFER.0 + index)) {
            assert!(child.quantity >= minimum || child.status == ContractStatus::Accepted);
        }
    }
}

#[then("les soldes et les contrats sont identiques")]
fn runs_equal(world: &mut GenesisWorld) {
    let runs = &contract(world).runs;
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[0], runs[1]);
}

// Steps of `reception-et-paiement.feature` (specs/noyau/reception-et-paiement.md).

/// The quantity of the contract of the scenarios of the reception, in kg.
const RECEIVED_LOT: i64 = 10_000;
/// What is left of it when a part was lost; enough for a payment above the trip expense.
const RECEIVED_PART: i64 = 9_000;

fn accepted_lot(world: &mut GenesisWorld) -> &mut Contract {
    world_and_offer(world);
    let c = contract(world);
    c.accept(RECEIVED_LOT);
    assert!(c.refusal.is_none(), "{:?}", c.refusal);
    c
}

#[given("un contrat accepté dont le conteneur est à bord, à la station destinataire")]
fn container_at_destination(world: &mut GenesisWorld) {
    let c = accepted_lot(world);
    c.load(0, None);
    c.travel();
}

#[given("un contrat accepté dont le conteneur est à bord, à une autre station")]
fn container_elsewhere(world: &mut GenesisWorld) {
    let c = accepted_lot(world);
    c.load(0, None);
}

#[given("un contrat accepté dont le conteneur a perdu une partie de son contenu")]
fn container_lost_part(world: &mut GenesisWorld) {
    let c = accepted_lot(world);
    c.load(0, Some(RECEIVED_PART));
    c.travel();
}

#[given("un contrat clôturé par réception")]
fn contract_closed_by_reception(world: &mut GenesisWorld) {
    container_at_destination(world);
    unloaded(world);
    let c = contract(world);
    assert_eq!(c.status(0), ContractStatus::Completed);
}

#[when(regex = r"^le conteneur est déchargé( à la station destinataire)?$")]
fn unloaded_when(world: &mut GenesisWorld, _at: String) {
    unloaded(world);
}

/// The player's own gesture: the container is taken out of its slot by one transfer.
#[when("le conteneur est sorti de la soute par un transfert")]
fn removed_by_transfer(world: &mut GenesisWorld) {
    let c = contract(world);
    let tick = c.tick;
    c.total_before = total(c.kernel());
    let body = IntentBody::HandlingTransfer {
        container: base().containers[0],
        direction: 1,
        slot: 0,
    };
    let result = c
        .kernel()
        .submit_intent(tick + 1, &intent("transfer-out", body))
        .map(|_| ());
    c.delivered = Some(result);
    c.tick = tick + 1;
}

fn unloaded(world: &mut GenesisWorld) {
    let c = contract(world);
    let quantity = c.loaded;
    c.unload(0, quantity);
}

#[when("le joueur déclare la livraison partielle définitive")]
fn declares_partial(world: &mut GenesisWorld) {
    let c = contract(world);
    let child = c.children[0];
    c.total_before = balance(c.kernel(), base().character);
    let tick = c.tick;
    let result = c
        .kernel()
        .submit_intent(
            tick,
            &intent(
                "close-partial",
                IntentBody::DeliveryContractClosePartial { contract: child },
            ),
        )
        .map(|_| ());
    c.delivered = Some(result);
}

#[then("le contrat est clôturé")]
fn contract_closed(world: &mut GenesisWorld) {
    let c = contract(world);
    assert!(c.delivered.as_ref().is_some_and(Result::is_ok));
    assert_eq!(c.status(0), ContractStatus::Completed);
}

#[then("le contrat reste actif")]
fn contract_active(world: &mut GenesisWorld) {
    let c = contract(world);
    assert_eq!(c.status(0), ContractStatus::Accepted);
}

#[then("aucun paiement n'est versé")]
fn nothing_paid(world: &mut GenesisWorld) {
    let c = contract(world);
    let paid = balance(c.kernel(), base().character);
    assert_eq!(paid, c.carrier_after_accept, "the carrier was paid");
}

#[then(
    "le paiement plein, frais de trajet et part d'équipage déduits, est versé une seule fois au compte personnel"
)]
fn full_payment_once(world: &mut GenesisWorld) {
    let c = contract(world);
    let child = c.children[0];
    let part = c.kernel().delivery_contract(child).unwrap();
    let payment = part.payment;
    let delta = balance(c.kernel(), base().character) - c.carrier_after_accept;
    let net = payment - expenses(payment, part.quantity);
    assert!(net > 0, "the lot must leave the carrier something");
    assert_eq!(delta, net);
}

#[then(
    "le paiement, frais de trajet et part d'équipage déduits, est proportionnel à la quantité reçue"
)]
fn proportional_payment(world: &mut GenesisWorld) {
    let c = contract(world);
    let child = c.children[0];
    let contract = c.kernel().delivery_contract(child).unwrap();
    let expected = contract.payment * RECEIVED_PART / contract.quantity;
    let delta = balance(c.kernel(), base().character) - c.carrier_after_accept;
    let net = expected - expenses(expected, RECEIVED_PART);
    assert!(net > 0, "the part must leave the carrier something");
    assert_eq!(delta, net);
}

#[then("l'intention est refusée")]
fn intention_refused(world: &mut GenesisWorld) {
    let c = contract(world);
    assert!(c.delivered.as_ref().is_some_and(Result::is_err));
}

#[then("le compte personnel est inchangé")]
fn account_unchanged(world: &mut GenesisWorld) {
    let c = contract(world);
    assert_eq!(balance(c.kernel(), base().character), c.total_before);
}
