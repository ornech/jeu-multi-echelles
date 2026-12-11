//! Steps of `comptoir_et_terminal_commercial.feature`, played on the single starting world
//! (`data/monde-depart`): its offer, its stations, their counters, the carrier and its vessel.
//! A second offer, when a scenario needs one, is published by the world engine through a
//! source fact. The steps submit intents and read the kernel; they hold no game logic.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use cucumber::{given, then, when};
use kernel::{
    BasketLine, ContractStatus, DeliveryContract, EntityId, Intent, IntentBody, IntentRejection,
    Kernel, LineVerdict, PilotView, Reading, VesselState,
};

use crate::{GenesisWorld, repo};

const OFFER: EntityId = EntityId(900_000_000_000);
/// The offer the world engine publishes for the scenarios that need two.
const SECOND: EntityId = EntityId(900_000_100_000);
const ORIGIN: EntityId = EntityId(1);
const DESTINATION: EntityId = EntityId(2);
/// The good of the offers: sugar.
const GOOD: i64 = 2;
const START: u64 = 10;

struct Base {
    kernel: Kernel,
    character: EntityId,
    vessel: EntityId,
    /// The containers of the vessel with their capacity.
    containers: Vec<(EntityId, i64)>,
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
        let view = loaded.kernel.vessel_view(character).expect("the vessel");
        Base {
            vessel: view.vessel,
            containers: view.containers.iter().map(|c| (c.id, c.capacity)).collect(),
            kernel: loaded.kernel,
            character,
        }
    })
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

#[derive(Debug, Default)]
pub struct Commerce {
    kernel: Option<Kernel>,
    tick: u64,
    counter: usize,
    lines: Vec<BasketLine>,
    refusal: Option<IntentRejection>,
    view: Vec<DeliveryContract>,
    remote: Vec<(EntityId, i64, Reading)>,
    remainders: BTreeMap<EntityId, i64>,
    accepted_before: Vec<EntityId>,
    /// The summaries of the runs of the reproducibility scenario.
    runs: Vec<String>,
}

impl Commerce {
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

    fn submit(&mut self, body: IntentBody) -> Result<(), IntentRejection> {
        self.counter += 1;
        let (tick, id) = (self.tick, format!("commerce-{}", self.counter));
        self.kernel()
            .submit_intent(tick, &intent(&id, body))
            .map(|_| ())
    }

    fn enter_counter(&mut self, station: EntityId) {
        let counter = self
            .kernel()
            .station_counter(station)
            .expect("a counter at the station");
        self.submit(IntentBody::CounterEnter { counter })
            .expect("entered the counter");
    }

    fn open_terminal(&mut self) {
        self.submit(IntentBody::TerminalOpen)
            .expect("terminal opened");
    }

    /// The world engine publishes a second offer between the same stations.
    fn publish_second(&mut self) {
        // The kernel first, so that `self.tick` is the tick it was advanced to.
        self.kernel();
        let tick = self.tick;
        let fields: BTreeMap<String, i64> = [
            ("contract", SECOND.0 as i64),
            ("offer_station", ORIGIN.0 as i64),
            ("destination", DESTINATION.0 as i64),
            ("good", GOOD),
            ("quantity", 5_000),
            ("payment", 75_000),
        ]
        .into_iter()
        .map(|(key, value)| (key.to_string(), value))
        .collect();
        let injection = self
            .kernel()
            .inject_source_fact(
                tick,
                kernel::Emitter::WorldEngine,
                kernel::TypeRef {
                    name: "delivery.contract.declared".to_string(),
                    version: 1,
                },
                fields,
            )
            .expect("injected");
        assert!(injection.errors.is_empty(), "{:?}", injection.errors);
    }

    fn accepted(&mut self) -> Vec<EntityId> {
        let character = base().character;
        self.kernel()
            .visible_delivery_contracts(character)
            .expect("a station")
            .into_iter()
            .filter(|c| c.accepted_by == Some(character))
            .map(|c| c.contract)
            .collect()
    }

    /// Submits the basket of `self.lines`, recording the remainders and contracts before.
    fn submit_basket(&mut self) {
        self.accepted_before = self.accepted();
        self.remainders = [OFFER, SECOND]
            .into_iter()
            .map(|offer| (offer, self.kernel().delivery_remainder(offer)))
            .collect();
        let body = IntentBody::BasketSubmit {
            vessel: base().vessel,
            lines: self.lines.clone(),
        };
        self.refusal = self.submit(body).err();
    }

    fn created(&mut self) -> Vec<EntityId> {
        let before = self.accepted_before.clone();
        self.accepted()
            .into_iter()
            .filter(|c| !before.contains(c))
            .collect()
    }

    fn verdict(&self, index: usize) -> LineVerdict {
        match &self.refusal {
            Some(IntentRejection::Basket(reviews)) => reviews[index].verdict,
            other => panic!("no revised basket: {other:?}"),
        }
    }

    /// The vessel leaves for `station` and moors there; returns the tick of arrival.
    fn fly_to(&mut self, station: EntityId) -> u64 {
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
            .place_name(station)
            .expect("a station name")
            .to_string();
        self.submit(IntentBody::DepartureOrder {
            destination,
            acceleration_mm_s2: acceleration,
        })
        .expect("departed");
        let vessel = base().vessel;
        let mut now = self.tick;
        loop {
            now += 10;
            assert!(now < 1_000_000, "the vessel never arrived");
            self.advance(now);
            if matches!(
                self.kernel().vessel_state(vessel),
                Ok(VesselState::Moored { station: at }) if at == station
            ) {
                return now;
            }
        }
    }

    fn summary(&mut self) -> String {
        let created = self.created();
        let kernel = self.kernel();
        let parts: Vec<String> = created
            .iter()
            .map(|c| {
                format!(
                    "{:?} {:?}",
                    kernel.delivery_contract(*c),
                    kernel.delivery_part(*c)
                )
            })
            .collect();
        let facts = kernel.fact_log().len();
        format!(
            "{parts:?} {} {} {facts} {:?}",
            kernel.delivery_remainder(OFFER),
            kernel.delivery_remainder(SECOND),
            kernel.fact_log().head()
        )
    }
}

fn commerce(world: &mut GenesisWorld) -> &mut Commerce {
    &mut world.commerce
}

fn line(offer: EntityId, container: usize, quantity: i64) -> BasketLine {
    BasketLine {
        contract: offer,
        container: Some(base().containers[container].0),
        quantity: Some(quantity),
    }
}

// ----------------------------------------------------------------- Given

#[given("un personnage présent dans le comptoir d'une station qui publie une offre")]
#[given("un personnage présent dans un comptoir")]
fn at_counter(world: &mut GenesisWorld) {
    commerce(world).enter_counter(ORIGIN);
}

#[given("un personnage à bord de son vaisseau, à quai")]
fn aboard(world: &mut GenesisWorld) {
    let c = commerce(world);
    let character = base().character;
    assert!(c.kernel().counter_of_character(character).is_none());
    assert!(matches!(
        c.kernel().vessel_state(base().vessel),
        Ok(VesselState::Moored { .. })
    ));
}

#[given(regex = r"^un personnage qui a ouvert le terminal d'une première station au tick (\d+)$")]
fn opened_first(world: &mut GenesisWorld, tick: u64) {
    let c = commerce(world);
    c.advance(tick);
    c.enter_counter(ORIGIN);
    c.open_terminal();
}

#[given(regex = r"^qui a ouvert le terminal d'une seconde station au tick (\d+)$")]
fn opened_second(world: &mut GenesisWorld, tick: u64) {
    let c = commerce(world);
    c.submit(IntentBody::CounterLeave)
        .expect("left the counter");
    let arrival = c.fly_to(DESTINATION);
    assert!(arrival <= tick, "arrived at {arrival}, after {tick}");
    c.advance(tick);
    c.enter_counter(DESTINATION);
    c.open_terminal();
}

#[given("un personnage qui n'a jamais ouvert le terminal d'une station distante")]
fn never_read(world: &mut GenesisWorld) {
    let c = commerce(world);
    c.enter_counter(ORIGIN);
    c.open_terminal();
}

#[given("un panier de deux offres ouvertes compatibles avec la capacité du vaisseau")]
fn two_offers(world: &mut GenesisWorld) {
    let c = commerce(world);
    c.publish_second();
    c.enter_counter(ORIGIN);
    c.lines = vec![line(OFFER, 0, 1_000), line(SECOND, 1, 1_000)];
}

#[given(
    "un panier de deux offres dont la première est prise par un autre transporteur avant la validation"
)]
fn first_taken(world: &mut GenesisWorld) {
    let c = commerce(world);
    c.publish_second();
    c.enter_counter(ORIGIN);
    c.lines = vec![line(OFFER, 0, 1_000), line(SECOND, 1, 1_000)];
    // An autonomous carrier of the world, given an account, takes the first offer when its
    // acceptance deadline passes.
    let owner = c
        .kernel()
        .vessel_owner(EntityId(27_539))
        .map_or(75_096, |owner| owner.0 as i64);
    let tick = c.tick;
    let fields: BTreeMap<String, i64> = [("owner", owner), ("initial_balance", 100_000)]
        .into_iter()
        .map(|(key, value)| (key.to_string(), value))
        .collect();
    c.kernel()
        .inject_source_fact(
            tick,
            kernel::Emitter::WorldEngine,
            kernel::TypeRef {
                name: "credit.owner_account.opened".to_string(),
                version: 1,
            },
            fields,
        )
        .expect("an account");
    c.advance(10_200);
    let offer = c.kernel().delivery_contract(OFFER).expect("the offer");
    assert_ne!(
        offer.status,
        ContractStatus::Available,
        "the offer was not taken"
    );
}

#[given("un panier dont une ligne dépasse le reste de son offre au moment de la validation")]
fn line_over_remainder(world: &mut GenesisWorld) {
    let c = commerce(world);
    c.enter_counter(ORIGIN);
    let remainder = c.kernel().delivery_remainder(OFFER);
    c.lines = vec![line(OFFER, 0, remainder + 1)];
}

#[given("un vaisseau dont la capacité cargo est déjà engagée par un contrat accepté")]
fn capacity_committed(world: &mut GenesisWorld) {
    let c = commerce(world);
    c.publish_second();
    c.enter_counter(ORIGIN);
    let capacity = base().containers[0].1;
    let taken = (capacity - 1_000).min(c.kernel().delivery_remainder(OFFER));
    c.lines = vec![line(OFFER, 0, taken)];
    c.submit_basket();
    assert!(c.refusal.is_none(), "{:?}", c.refusal);
}

#[given("deux mondes identiques et le même panier")]
fn two_worlds(world: &mut GenesisWorld) {
    let c = commerce(world);
    c.publish_second();
    c.enter_counter(ORIGIN);
    c.lines = vec![line(OFFER, 0, 1_000), line(SECOND, 1, 1_000)];
}

// ----------------------------------------------------------------- When

#[when("il ouvre le terminal commercial")]
fn opens_terminal(world: &mut GenesisWorld) {
    let c = commerce(world);
    c.open_terminal();
    let character = base().character;
    c.view = c
        .kernel()
        .visible_delivery_contracts(character)
        .expect("a station");
}

#[when("il demande la vue des offres")]
fn asks_offers(world: &mut GenesisWorld) {
    let c = commerce(world);
    let character = base().character;
    c.view = c
        .kernel()
        .visible_delivery_contracts(character)
        .expect("a station");
}

#[when("il soumet un panier contenant une offre ouverte")]
fn submits_aboard(world: &mut GenesisWorld) {
    let c = commerce(world);
    c.lines = vec![line(OFFER, 0, 1_000)];
    c.submit_basket();
}

#[when("il valide un panier contenant cette offre")]
fn submits_offer(world: &mut GenesisWorld) {
    let c = commerce(world);
    c.lines = vec![line(OFFER, 0, 1_000)];
    c.submit_basket();
}

#[when("la vue du terminal de la seconde station est produite")]
#[when("la vue du terminal est produite")]
fn terminal_view(world: &mut GenesisWorld) {
    let c = commerce(world);
    let character = base().character;
    let counter = c
        .kernel()
        .counter_of_character(character)
        .expect("a counter");
    let here = [ORIGIN, DESTINATION]
        .into_iter()
        .find(|station| c.kernel().station_counter(*station) == Some(counter))
        .expect("the station of the counter");
    c.remote = c.kernel().remote_prices(character, here);
}

#[when("le personnage valide le panier")]
fn validates(world: &mut GenesisWorld) {
    commerce(world).submit_basket();
}

#[when("le personnage valide un panier qui dépasse la capacité restante")]
fn validates_over_capacity(world: &mut GenesisWorld) {
    let c = commerce(world);
    c.lines = vec![line(SECOND, 0, 2_000)];
    c.submit_basket();
}

#[when("le panier est validé dans chacun")]
fn validates_twice(world: &mut GenesisWorld) {
    let c = commerce(world);
    let start = c.kernel.clone();
    for _ in 0..2 {
        c.kernel = start.clone();
        c.counter = 2;
        c.submit_basket();
        assert!(c.refusal.is_none(), "{:?}", c.refusal);
        let summary = c.summary();
        c.runs.push(summary);
    }
}

// ----------------------------------------------------------------- Then

#[then("la vue contient l'offre, son comptoir destinataire, sa rémunération et sa caution")]
fn view_has_offer(world: &mut GenesisWorld) {
    let c = commerce(world);
    let offer = *c
        .view
        .iter()
        .find(|o| o.contract == OFFER)
        .expect("the offer in the view");
    assert!(c.kernel().station_counter(offer.destination).is_some());
    let tick = c.tick;
    let quote = c.kernel().offer_quote(OFFER, tick).expect("a quote");
    assert!(quote.payment > 0 && quote.deposit > 0, "{quote:?}");
}

#[then("la vue des offres est vide")]
fn view_empty(world: &mut GenesisWorld) {
    assert!(commerce(world).view.is_empty());
}

#[then(regex = r#"^l'intention est refusée avec le motif "([a-z_]+)"$"#)]
fn refused(world: &mut GenesisWorld, key: String) {
    let refusal = commerce(world).refusal.clone().expect("a refusal");
    assert_eq!(refusal.reason(), key);
}

#[then("aucun contrat n'est créé")]
fn none_created(world: &mut GenesisWorld) {
    let c = commerce(world);
    assert!(c.created().is_empty());
    let remainders = c.remainders.clone();
    for (offer, before) in remainders {
        assert_eq!(c.kernel().delivery_remainder(offer), before, "{offer:?}");
    }
}

#[then("le contrat créé porte le comptoir destinataire de l'offre")]
fn names_counter(world: &mut GenesisWorld) {
    let c = commerce(world);
    assert!(c.refusal.is_none(), "{:?}", c.refusal);
    let created = c.created();
    assert_eq!(created.len(), 1);
    let contract = c
        .kernel()
        .delivery_contract(created[0])
        .expect("the contract");
    let offer = c.kernel().delivery_contract(OFFER).expect("the offer");
    assert_eq!(
        c.kernel().station_counter(contract.destination),
        c.kernel().station_counter(offer.destination)
    );
    assert!(c.kernel().station_counter(contract.destination).is_some());
}

#[then("un relevé de prix est enregistré pour chaque bien de la station au tick courant")]
fn readings_recorded(world: &mut GenesisWorld) {
    let c = commerce(world);
    let (tick, character) = (c.tick, base().character);
    // The market of the moored station, as the vessel view reads it.
    let goods: Vec<i64> = c
        .kernel()
        .vessel_view(character)
        .expect("the vessel")
        .market
        .iter()
        .map(|line| line.good)
        .collect();
    assert!(!goods.is_empty());
    for good in goods {
        let series = c.kernel().price_readings(character, ORIGIN, good);
        assert_eq!(series.last().map(|r| r.tick), Some(tick), "good {good}");
    }
}

#[then(regex = r"^le prix de la première station est présenté avec le tick (\d+)$")]
fn remote_dated(world: &mut GenesisWorld, tick: u64) {
    let c = commerce(world);
    assert!(!c.remote.is_empty());
    assert!(
        c.remote
            .iter()
            .all(|(station, _, reading)| *station == ORIGIN && reading.tick == tick),
        "{:?}",
        c.remote
    );
}

#[then("cette station n'apparaît pas dans les prix distants")]
fn station_absent(world: &mut GenesisWorld) {
    assert!(commerce(world).remote.is_empty());
}

#[then("deux contrats indépendants sont créés")]
fn two_created(world: &mut GenesisWorld) {
    let c = commerce(world);
    assert!(c.refusal.is_none(), "{:?}", c.refusal);
    assert_eq!(c.created().len(), 2);
}

#[then("le reste de chaque offre est diminué de la quantité acceptée")]
fn remainders_lowered(world: &mut GenesisWorld) {
    let c = commerce(world);
    let lines = c.lines.clone();
    for l in lines {
        let before = c.remainders[&l.contract];
        assert_eq!(
            c.kernel().delivery_remainder(l.contract),
            before - l.quantity.unwrap()
        );
    }
}

#[then("la réponse est un panier révisé qui signale la première offre comme indisponible")]
fn first_unavailable(world: &mut GenesisWorld) {
    assert_eq!(commerce(world).verdict(0), LineVerdict::Unavailable);
}

#[then("la seconde offre reste inchangée")]
fn second_unchanged(world: &mut GenesisWorld) {
    let c = commerce(world);
    let before = c.remainders[&SECOND];
    assert_eq!(c.kernel().delivery_remainder(SECOND), before);
    assert_eq!(c.verdict(1), LineVerdict::Accepted);
}

#[then("le panier révisé propose le reste disponible pour cette ligne")]
fn proposes_remainder(world: &mut GenesisWorld) {
    let c = commerce(world);
    let available = c.remainders[&OFFER];
    assert_eq!(c.verdict(0), LineVerdict::Reduced { available });
}

#[then("le panier révisé signale l'incompatibilité de capacité")]
fn capacity_signalled(world: &mut GenesisWorld) {
    assert!(matches!(
        commerce(world).verdict(0),
        LineVerdict::Capacity { .. }
    ));
}

#[then("les contrats et les faits produits sont identiques")]
fn identical(world: &mut GenesisWorld) {
    let runs = &commerce(world).runs;
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[0], runs[1]);
}
