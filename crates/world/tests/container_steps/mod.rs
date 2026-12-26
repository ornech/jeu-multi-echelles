//! Steps of `conteneurs.feature`, played on the single starting world (`data/monde-depart`):
//! the offer, the stations, the carriers and their vessels are the ones of the data. The steps
//! submit intents and read the kernel; they hold no game logic.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use cucumber::{given, then, when};
use kernel::{
    ContainerPlace, ContractStatus, EntityId, FactPayload, Intent, IntentBody, IntentRejection,
    Kernel, PilotView,
};

use crate::{GenesisWorld, repo};

const OFFER: EntityId = EntityId(900_000_000_000);
pub(crate) const ORIGIN: EntityId = EntityId(1);
pub(crate) const DESTINATION: EntityId = EntityId(2);
/// The good of the offer: sugar.
pub(crate) const GOOD: i64 = 2;
pub(crate) const START: u64 = 10;

pub(crate) struct Base {
    pub(crate) kernel: Kernel,
    pub(crate) character: EntityId,
    /// Another character whose vessel is moored at the origin, when the data has one.
    pub(crate) second: Option<EntityId>,
}

pub(crate) fn base() -> &'static Base {
    static BASE: OnceLock<Base> = OnceLock::new();
    BASE.get_or_init(|| {
        let files = crate::empties::carrier_files(&repo());
        let loaded = world::starting::load_files(&repo(), &files).expect("the starting world");
        let root = starting_world::game_root(&files).expect("a root");
        let rows = starting_world::load(&files, root).expect("the rows");
        let character = rows["personnage"]
            .iter()
            .find_map(|p| p["controler"].as_str().map(|_| p["id"].as_u64().unwrap()))
            .map(EntityId)
            .expect("the controlled character");
        let mut kernel = loaded.kernel.clone();
        kernel.advance_to(START).expect("advanced");
        let second = rows["personnage"]
            .iter()
            .filter_map(|p| p["id"].as_u64().map(EntityId))
            .filter(|id| *id != character)
            .find(|id| {
                kernel.vessel_view(*id).is_ok_and(|view| {
                    matches!(
                        kernel.vessel_state(view.vessel),
                        Ok(kernel::VesselState::Moored { station }) if station == ORIGIN
                    )
                })
            });
        Base {
            kernel: loaded.kernel,
            character,
            second,
        }
    })
}

#[derive(Debug, Default)]
pub struct Container {
    pub(crate) kernel: Option<Box<Kernel>>,
    pub(crate) tick: u64,
    first_accept_tick: u64,
    stock_before: i64,
    pub(crate) refusal: Option<IntentRejection>,
    /// The acceleration the vessel of the player was last ordered to fly at.
    pub(crate) acceleration: Option<i64>,
    /// Parts accepted, with the character who took them.
    parts: Vec<(EntityId, EntityId)>,
}

pub(crate) fn intent(character: EntityId, id: &str, body: IntentBody) -> Intent {
    Intent {
        intent_id: id.to_string(),
        character,
        session_character: character,
        body,
    }
}

impl Container {
    pub(crate) fn kernel(&mut self) -> &mut Kernel {
        if self.kernel.is_none() {
            let mut kernel = base().kernel.clone();
            kernel.advance_to(START).expect("advanced");
            self.kernel = Some(Box::new(kernel));
            self.tick = START;
        }
        self.kernel.as_mut().expect("a kernel")
    }

    pub(crate) fn advance(&mut self, ticks: u64) {
        let tick = self.tick + ticks;
        self.kernel().advance_to(tick).expect("advanced");
        self.tick = tick;
    }

    pub(crate) fn at_counter(&mut self, character: EntityId) {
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
                    character,
                    "enter-counter",
                    IntentBody::CounterEnter {
                        counter,
                        issuer: None,
                    },
                ),
            )
            .expect("entered the counter");
    }

    /// `character` accepts `quantity` of the offer; the kernel fills the containers.
    pub(crate) fn accept(&mut self, character: EntityId, quantity: i64) {
        self.at_counter(character);
        let tick = self.tick;
        let vessel = self
            .kernel()
            .vessel_view(character)
            .expect("a vessel")
            .vessel;
        let body = IntentBody::DeliveryContractAccept {
            contract: OFFER,
            vessel,
            container: None,
            quantity: Some(quantity),
        };
        let id = format!("accept-{}", self.parts.len());
        let known: Vec<EntityId> = self.parts.iter().map(|(part, _)| *part).collect();
        let result = self
            .kernel()
            .submit_intent(tick, &intent(character, &id, body))
            .map(|_| ());
        if self.parts.is_empty() {
            self.first_accept_tick = tick;
        }
        match result {
            Ok(()) => {
                self.refusal = None;
                let kernel = self.kernel();
                let part = (1..1_000)
                    .map(|offset| EntityId(OFFER.0 + offset))
                    .find(|id| !known.contains(id) && kernel.delivery_part(*id).is_some())
                    .expect("the part");
                self.parts.push((part, character));
            }
            Err(refusal) => self.refusal = Some(refusal),
        }
    }

    pub(crate) fn containers(&mut self) -> Vec<(EntityId, kernel::CargoContainer)> {
        let kernel = self.kernel();
        let ids: Vec<EntityId> = kernel.container_ids().collect();
        ids.into_iter()
            .filter_map(|id| {
                let c = kernel.cargo_container(id)?.clone();
                // Only the containers filled by contract parts: the world's own
                // holds come from the data of the starting world.
                (!c.lines.is_empty() && c.lines.iter().all(|line| line.part.is_some()))
                    .then_some((id, c))
            })
            .collect()
    }

    pub(crate) fn facts(&mut self, name: &str) -> Vec<BTreeMap<String, i64>> {
        self.kernel()
            .fact_log()
            .iter()
            .filter_map(|fact| match fact.payload() {
                FactPayload::Declared(d) if d.fact.name == name => Some(d.fields.clone()),
                _ => None,
            })
            .collect()
    }
}

fn state(world: &mut GenesisWorld) -> &mut Container {
    &mut world.container
}

// ---------------------------------------------------------------- Given

#[given("le monde de départ")]
fn the_world(world: &mut GenesisWorld) {
    state(world).kernel();
}

#[given(regex = r#"^le format standard de conteneur de (\d+) kg préparé en (\d+) ticks$"#)]
fn format(world: &mut GenesisWorld, capacity: i64, preparation: i64) {
    let format = state(world)
        .kernel()
        .container_format()
        .cloned()
        .expect("the format");
    assert_eq!(
        (format.capacity, format.preparation),
        (capacity, preparation)
    );
}

#[given(regex = r#"^l'offre de (\d+) kg de "sugar" au comptoir d'offre$"#)]
fn the_offer(world: &mut GenesisWorld, quantity: i64) {
    let kernel = state(world).kernel();
    assert_eq!(kernel.delivery_remainder(OFFER), quantity);
}

#[given("le personnage du joueur au comptoir d'offre, son vaisseau amarré")]
fn player_at_counter(world: &mut GenesisWorld) {
    let c = state(world);
    c.at_counter(base().character);
}

#[given("un second personnage au comptoir d'offre, son vaisseau amarré")]
fn second_at_counter(world: &mut GenesisWorld) {
    let second = base().second.expect("a second carrier in the data");
    let c = state(world);
    if c.kernel().credit_balance(second).is_none() {
        let tick = c.tick;
        let kernel::FactPayload::Declared(opening) =
            kernel::Credit::owner_opening(second.0 as i64, 100_000_000)
        else {
            unreachable!("an opening is a declared fact")
        };
        let injection = c
            .kernel()
            .inject_source_fact(
                tick,
                kernel::Emitter::WorldEngine,
                opening.fact,
                opening.fields,
            )
            .expect("injected");
        assert!(injection.errors.is_empty(), "{:?}", injection.errors);
    }
    state(world).at_counter(second);
}

#[given(regex = r#"^un stock de "sugar" de la station d'offre inférieur à (\d+) kg$"#)]
fn low_stock(world: &mut GenesisWorld, quantity: i64) {
    let c = state(world);
    let stock = c.kernel().station_stock(ORIGIN, GOOD);
    let tick = c.tick;
    let remove = stock - (quantity - 1);
    if remove > 0 {
        c.kernel()
            .consume_station_stock(tick, ORIGIN, GOOD, remove)
            .expect("stock consumed");
    }
    assert!(c.kernel().station_stock(ORIGIN, GOOD) < quantity);
}

#[given(regex = r"^le joueur a accepté (\d+) kg et son conteneur est sur la zone de dépôt$")]
fn accepted_and_dropped(world: &mut GenesisWorld, quantity: i64) {
    let c = state(world);
    c.accept(base().character, quantity);
    c.advance(30);
    let containers = c.containers();
    assert!(matches!(
        containers.as_slice(),
        [(_, container)] if matches!(container.place, ContainerPlace::DropZone(_))
    ));
}

#[given("le conteneur du joueur au stockage après son départ")]
fn stored_after_departure(world: &mut GenesisWorld) {
    accepted_and_dropped(world, 10_000);
    depart(world);
}

#[given("son vaisseau de nouveau amarré")]
fn moored_again(world: &mut GenesisWorld) {
    let c = state(world);
    let vessel = c
        .kernel()
        .vessel_view(base().character)
        .expect("a vessel")
        .vessel;
    let mut now = c.tick;
    loop {
        now += 50;
        assert!(now < 1_000_000, "the vessel never arrived");
        c.advance(50);
        if matches!(
            c.kernel().vessel_state(vessel),
            Ok(kernel::VesselState::Moored { station }) if station == DESTINATION
        ) {
            break;
        }
    }
    // The vessel flies back to the station of the offer.
    let origin = c.kernel().place_name(ORIGIN).expect("a name").to_string();
    order_departure(c, origin);
    loop {
        c.advance(50);
        assert!(c.tick < 1_000_000, "the vessel never came back");
        if matches!(
            c.kernel().vessel_state(vessel),
            Ok(kernel::VesselState::Moored { station }) if station == ORIGIN
        ) {
            break;
        }
    }
}

#[given(regex = r"^2 conteneurs portant chacun une part de 5000 kg du joueur$")]
fn two_parts(world: &mut GenesisWorld) {
    let c = state(world);
    c.accept(base().character, 5_000);
    c.advance(10);
    c.accept(base().character, 5_000);
}

pub(crate) fn order_departure(c: &mut Container, destination: String) {
    let character = base().character;
    let tick = c.tick;
    let acceleration = match c.acceleration {
        Some(acceleration) => acceleration,
        None => match c.kernel().pilot_view(character, 0) {
            PilotView::On(image) => image
                .vessel
                .and_then(|vessel| vessel.max_acceleration)
                .expect("an acceleration"),
            PilotView::Unavailable => panic!("a pilot view"),
        },
    };
    c.acceleration = Some(acceleration);
    let body = IntentBody::DepartureOrder {
        destination,
        acceleration_mm_s2: acceleration,
    };
    let id = format!("depart-{tick}");
    c.kernel()
        .submit_intent(tick, &intent(character, &id, body))
        .expect("departed");
}

pub(crate) fn depart(world: &mut GenesisWorld) {
    let c = state(world);
    let destination = c
        .kernel()
        .place_name(DESTINATION)
        .expect("a name")
        .to_string();
    order_departure(c, destination);
}

// ---------------------------------------------------------------- When

#[when(regex = r"^le joueur accepte (\d+) kg de l'offre$")]
fn player_accepts(world: &mut GenesisWorld, quantity: i64) {
    let c = state(world);
    c.stock_before = c.kernel().station_stock(ORIGIN, GOOD);
    c.accept(base().character, quantity);
}

#[when(regex = r"^(\d+) ticks plus tard le joueur accepte (\d+) kg de l'offre$")]
fn later_accepts(world: &mut GenesisWorld, ticks: u64, quantity: i64) {
    let c = state(world);
    c.advance(ticks);
    c.accept(base().character, quantity);
}

#[when(regex = r"^le second personnage accepte (\d+) kg de l'offre$")]
fn second_accepts(world: &mut GenesisWorld, quantity: i64) {
    let second = base().second.expect("a second carrier");
    state(world).accept(second, quantity);
}

#[when(regex = r"^(\d+) ticks passent$")]
fn ticks_pass(world: &mut GenesisWorld, ticks: u64) {
    state(world).advance(ticks);
}

#[when("le joueur quitte la station à bord de son vaisseau")]
fn player_departs(world: &mut GenesisWorld) {
    depart(world);
}

#[when("le joueur demande au terminal la remise à disposition")]
fn player_restages(world: &mut GenesisWorld) {
    let c = state(world);
    let character = base().character;
    c.at_counter(character);
    let tick = c.tick;
    let result = c
        .kernel()
        .submit_intent(
            tick,
            &intent(character, "restage", IntentBody::ContainersRestage),
        )
        .map(|_| ());
    c.refusal = result.err();
}

#[when("la première part devient défaillante")]
fn first_part_defaults(world: &mut GenesisWorld) {
    let c = state(world);
    let (first, _) = c.parts[0];
    let due = c.kernel().delivery_part(first).expect("a part").due_at;
    let mut now = due.max(c.tick);
    c.advance(now - c.tick);
    loop {
        let status = c.kernel().delivery_contract(first).expect("a part").status;
        if status == ContractStatus::Defaulted {
            break;
        }
        now += 1;
        assert!(now < due + 100_000, "the part never defaulted");
        c.advance(1);
    }
}

// ---------------------------------------------------------------- Then

#[then(regex = r"^(\d+) conteneurs? appartenant à la station destinataire est au stockage$")]
fn stored_owned(world: &mut GenesisWorld, count: usize) {
    let containers = state(world).containers();
    assert_eq!(containers.len(), count, "{containers:?}");
    for (_, container) in containers {
        assert!(matches!(container.place, ContainerPlace::Storage(_)));
        assert_eq!(container.owner, Some(DESTINATION));
    }
}

#[then(regex = r#"^il porte une ligne de (\d+) kg de "sugar" pour la part acceptée$"#)]
fn one_line(world: &mut GenesisWorld, quantity: i64) {
    let c = state(world);
    let part = c.parts[0].0;
    let containers = c.containers();
    let lines = &containers[0].1.lines;
    assert_eq!(lines.len(), 1);
    assert_eq!(
        (lines[0].good, lines[0].quantity, lines[0].part),
        (GOOD, quantity, Some(part))
    );
}

#[then(regex = r#"^le stock de "sugar" de la station d'offre a baissé de (\d+) kg$"#)]
fn stock_dropped(world: &mut GenesisWorld, quantity: i64) {
    let c = state(world);
    let stock = c.kernel().station_stock(ORIGIN, GOOD);
    assert_eq!(c.stock_before - stock, quantity);
}

#[then(regex = r"^2 conteneurs portent chacun une ligne de 5000 kg, un par part$")]
fn one_container_per_part(world: &mut GenesisWorld) {
    let c = state(world);
    let parts: Vec<EntityId> = c.parts.iter().map(|(part, _)| *part).collect();
    let containers = c.containers();
    assert_eq!(containers.len(), 2, "{containers:?}");
    for ((_, container), part) in containers.iter().zip(parts) {
        let [line] = container.lines.as_slice() else {
            panic!("{container:?}");
        };
        assert_eq!((line.quantity, line.part), (5_000, Some(part)));
    }
}

#[then("le second conteneur est prêt 30 ticks après le premier")]
fn ready_after_the_first(world: &mut GenesisWorld) {
    let c = state(world);
    let first = c.first_accept_tick;
    let containers = c.containers();
    let ready: Vec<_> = containers.iter().map(|(_, c)| c.ready_at).collect();
    assert_eq!(ready, [Some(first + 30), Some(first + 60)]);
}

#[then(regex = r"^2 conteneurs sont au stockage, un par transporteur$")]
fn one_per_carrier(world: &mut GenesisWorld) {
    let c = state(world);
    let refusal = c.refusal.clone();
    let containers = c.containers();
    assert_eq!(containers.len(), 2, "{containers:?} {refusal:?}");
    let (a, b) = (&containers[0].1, &containers[1].1);
    assert!(a.carrier.is_some() && a.carrier != b.carrier);
    assert!(
        containers
            .iter()
            .all(|(_, c)| matches!(c.place, ContainerPlace::Storage(_)))
    );
}

#[then(regex = r#"^l'acceptation est refusée avec le motif "([a-z_]+)"$"#)]
fn refused_accept(world: &mut GenesisWorld, code: String) {
    refused(world, code);
}

#[then(regex = r#"^la demande est refusée avec le motif "([a-z_]+)"$"#)]
fn refused_request(world: &mut GenesisWorld, code: String) {
    refused(world, code);
}

fn refused(world: &mut GenesisWorld, code: String) {
    match &state(world).refusal {
        Some(IntentRejection::Cargo(error)) => assert_eq!(error.code(), code),
        other => panic!("expected {code}, got {other:?}"),
    }
}

#[then("aucun conteneur n'est ouvert")]
fn no_container(world: &mut GenesisWorld) {
    let c = state(world);
    assert!(c.containers().is_empty());
    assert!(c.facts("cargo.container.preparation.started").is_empty());
}

#[then("le conteneur est sur la zone de dépôt de la station d'offre")]
fn on_drop_zone(world: &mut GenesisWorld) {
    let containers = state(world).containers();
    assert!(
        matches!(
            containers.as_slice(),
            [(_, c)] if c.place == ContainerPlace::DropZone(ORIGIN)
        ),
        "{containers:?}"
    );
    // R17: the character's view shows that container on the drop zone, and nothing more.
    let character = base().character;
    let view = state(world)
        .kernel()
        .vessel_view(character)
        .expect("a vessel");
    let shown: Vec<EntityId> = view.drop_zone.iter().map(|c| c.id).collect();
    assert_eq!(shown, vec![containers[0].0]);
    // The player who joined the crew sees it too: loading is the work of all aboard.
    let mut aboard = state(world).kernel().clone();
    let tick = state(world).tick;
    let guest = base().second.expect("a second character");
    let assigned = FactPayload::VesselCrewMemberAssigned {
        vessel: view.vessel,
        character: guest,
        role: None,
        reason: "crew_service".into(),
    };
    aboard.record_world_fact(tick, assigned).expect("assigned");
    let seen = aboard.vessel_view(guest).expect("the same vessel");
    assert_eq!(seen.vessel, view.vessel);
    let seen: Vec<EntityId> = seen.drop_zone.iter().map(|c| c.id).collect();
    assert_eq!(seen, shown);
}

#[then(regex = r"^le joueur reçoit la notification de (\d+) conteneurs? disponibles?$")]
fn notified(world: &mut GenesisWorld, expected: i64) {
    let facts = state(world).facts("logistics.containers.available");
    assert_eq!(facts.len(), 1);
    assert_eq!(facts[0]["character"], base().character.0 as i64);
    assert_eq!(facts[0]["station"], ORIGIN.0 as i64);
    assert_eq!(facts[0]["count"], expected);
}

#[then(regex = r"^(\d+) conteneurs du joueur sont ensemble sur la zone de dépôt$")]
fn containers_together_on_drop_zone(world: &mut GenesisWorld, expected: usize) {
    let c = state(world);
    let containers = c.containers();
    assert_eq!(containers.len(), expected, "{containers:?}");
    assert!(
        containers
            .iter()
            .all(|(_, container)| { matches!(container.place, ContainerPlace::DropZone(ORIGIN)) })
    );
    let staged = c.facts("cargo.container.staged");
    assert_eq!(staged.len(), expected, "{staged:?}");
}

#[then("le conteneur est au stockage avec le même identifiant")]
fn back_in_storage(world: &mut GenesisWorld) {
    let c = state(world);
    let containers = c.containers();
    assert_eq!(containers.len(), 1, "{containers:?}");
    assert!(matches!(containers[0].1.place, ContainerPlace::Storage(_)));
    assert_eq!(c.facts("cargo.container.stored").len(), 1);
}

#[then("la part reste acceptée")]
fn part_accepted(world: &mut GenesisWorld) {
    let c = state(world);
    let (part, _) = c.parts[0];
    let status = c.kernel().delivery_contract(part).expect("a part").status;
    assert_eq!(status, ContractStatus::Accepted);
}

#[then("le conteneur est sur la zone de dépôt avec le même identifiant")]
fn dropped_again(world: &mut GenesisWorld) {
    let c = state(world);
    let containers = c.containers();
    assert_eq!(containers.len(), 1, "{containers:?}");
    assert!(matches!(containers[0].1.place, ContainerPlace::DropZone(_)));
    assert_eq!(c.facts("cargo.container.packed").len(), 1);
}

#[then("chaque conteneur porte toujours sa ligne")]
fn still_one_line_each(world: &mut GenesisWorld) {
    let containers = state(world).containers();
    assert_eq!(containers.len(), 2, "{containers:?}");
    assert!(containers.iter().all(|(_, c)| c.lines.len() == 1));
}

#[then("seule la seconde ligne est active")]
fn only_second_active(world: &mut GenesisWorld) {
    let c = state(world);
    let lines: Vec<_> = c
        .containers()
        .into_iter()
        .flat_map(|(_, container)| container.lines.clone())
        .collect();
    let active: Vec<bool> = lines
        .iter()
        .map(|line| {
            let part = line.part.expect("a part");
            matches!(
                c.kernel().delivery_contract(part).expect("a part").status,
                ContractStatus::Accepted
            )
        })
        .collect();
    assert_eq!(active, [false, true]);
}
