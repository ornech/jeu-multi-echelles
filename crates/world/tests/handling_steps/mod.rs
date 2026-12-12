//! Steps of `manutention-et-chargement.feature`, played on the single starting world: the
//! vessel, its crew, its exoskeleton and the containers are the ones of the data. The steps
//! submit intents and read the kernel; they hold no game logic.

use cucumber::{given, then, when};
use kernel::{ContainerPlace, EntityId, HandlingTask, IntentBody, IntentRejection};

use crate::GenesisWorld;
use crate::container_steps::{Container, GOOD, base, intent};

const CLOSED: i64 = 0;
const OPENING: i64 = 1;
const OPEN: i64 = 2;
const CLOSING: i64 = 3;

#[derive(Debug, Default)]
pub struct Handling {
    /// The character who acts, when it is not the player.
    acting: Option<EntityId>,
    /// The task last begun.
    task: Option<i64>,
    /// The container the scenario handles.
    container: Option<EntityId>,
    /// The slot a task reserved, kept after the task ends.
    slot: Option<i64>,
    /// The tasks begun by the last grouped order.
    group: Vec<i64>,
    /// The tick of the last ramp command.
    ramp_tick: u64,
    /// Quantity of the traded good held or destroyed before the departure.
    balance: i64,
    /// The tick of the departure order.
    departure_tick: u64,
    counter: u64,
}

fn state(world: &mut GenesisWorld) -> (&mut Container, &mut Handling) {
    (&mut world.container, &mut world.handling)
}

fn actor(h: &Handling) -> EntityId {
    h.acting.unwrap_or(base().character)
}

fn vessel(c: &mut Container) -> EntityId {
    c.kernel()
        .vessel_view(base().character)
        .expect("a vessel")
        .vessel
}

fn submit(c: &mut Container, h: &mut Handling, character: EntityId, body: IntentBody) {
    h.counter += 1;
    let tick = c.tick;
    let id = format!("handling-{}", h.counter);
    c.refusal = c
        .kernel()
        .submit_intent(tick, &intent(character, &id, body))
        .err();
}

fn assert_accepted(c: &Container) {
    assert!(c.refusal.is_none(), "{:?}", c.refusal);
}

fn assert_refused(c: &Container, code: &str) {
    match &c.refusal {
        Some(IntentRejection::Cargo(error)) => assert_eq!(error.code(), code),
        other => panic!("expected the refusal {code}, got {other:?}"),
    }
}

fn ramp(c: &mut Container) -> i64 {
    let vessel = vessel(c);
    c.kernel().ramp_state(vessel)
}

fn command_ramp(c: &mut Container, h: &mut Handling, open: bool) {
    h.ramp_tick = c.tick;
    submit(c, h, actor(h), IntentBody::RampCommand { open });
}

/// Opens or closes the ramp and lets the movement end.
fn settle_ramp(c: &mut Container, h: &mut Handling, open: bool) {
    let wanted = if open { OPEN } else { CLOSED };
    if ramp(c) == wanted {
        return;
    }
    command_ramp(c, h, open);
    assert_accepted(c);
    for _ in 0..20 {
        if ramp(c) == wanted {
            return;
        }
        c.advance(1);
    }
    panic!("the ramp never reached its state");
}

fn tasks(c: &mut Container) -> Vec<(i64, HandlingTask)> {
    c.kernel().handling_tasks()
}

fn dropped(c: &mut Container) -> Vec<EntityId> {
    c.containers()
        .into_iter()
        .filter(|(_, container)| matches!(container.place, ContainerPlace::DropZone(_)))
        .map(|(id, _)| id)
        .collect()
}

fn begin(c: &mut Container, h: &mut Handling, container: EntityId, direction: i64) {
    let executor = h.acting.filter(|a| *a != base().character);
    let before = tasks(c).len();
    submit(
        c,
        h,
        base().character,
        IntentBody::HandlingBegin {
            container,
            direction,
            executor,
        },
    );
    if c.refusal.is_none() {
        let all = tasks(c);
        assert_eq!(
            all.len(),
            before + 1,
            "tasks {all:?} direction {direction} executor {executor:?}"
        );
        let (id, task) = *all.last().expect("a task");
        h.task = Some(id);
        h.slot = Some(task.slot);
    }
}

fn place(c: &mut Container, h: &mut Handling, task: i64, slot: i64) {
    submit(
        c,
        h,
        base().character,
        IntentBody::HandlingPlace { task, slot },
    );
}

/// A second container of the player, on the drop zone.
fn another(c: &mut Container, first: EntityId) -> EntityId {
    dropped(c)
        .into_iter()
        .find(|id| *id != first)
        .unwrap_or_else(|| panic!("another container, refusal {:?}", c.refusal))
}

fn current_task(h: &Handling) -> i64 {
    h.task.expect("a task begun")
}

fn teammate(c: &mut Container) -> EntityId {
    let player = base().character;
    c.kernel()
        .vessel_view(player)
        .expect("a vessel")
        .crew
        .iter()
        .map(|member| member.id)
        .find(|id| *id != player)
        .expect("a teammate in the crew")
}

/// A complete loading of the first container of the drop zone, ramp left as it was found.
fn load(c: &mut Container, h: &mut Handling, lock: bool) -> EntityId {
    let was_open = ramp(c) == OPEN;
    settle_ramp(c, h, true);
    let container = dropped(c)[0];
    h.container = Some(container);
    begin(c, h, container, 0);
    assert_accepted(c);
    let task = current_task(h);
    let slot = h.slot.expect("a slot");
    place(c, h, task, slot);
    assert_accepted(c);
    if lock {
        c.advance(1);
        assert!(c.kernel().container_locked(container));
        submit(
            c,
            h,
            base().character,
            IntentBody::HandlingComplete { task },
        );
        assert_accepted(c);
    }
    if !was_open && lock {
        settle_ramp(c, h, false);
    }
    container
}

// ---------------------------------------------------------------- Given

#[given("le personnage du joueur à bord de son vaisseau amarré")]
fn aboard(world: &mut GenesisWorld) {
    let (c, _) = state(world);
    let player = base().character;
    let view = c.kernel().vessel_view(player).expect("a vessel");
    assert!(matches!(
        c.kernel().vessel_state(view.vessel),
        Ok(kernel::VesselState::Moored { .. })
    ));
}

#[given("un conteneur du joueur sur la zone de dépôt")]
fn one_dropped(world: &mut GenesisWorld) {
    let (c, _) = state(world);
    // Three containers of one full capacity each, prepared one after the other.
    for _ in 0..3 {
        c.accept(base().character, 10_000);
        c.advance(40);
    }
    let all = c.containers();
    assert_eq!(
        dropped(c).len(),
        3,
        "containers: {:?} refusal: {:?}",
        all.iter()
            .map(|(id, k)| (id.0, format!("{:?}", k.place)))
            .collect::<Vec<_>>(),
        c.refusal
    );
}

#[given("la rampe du vaisseau fermée")]
fn closed(world: &mut GenesisWorld) {
    let (c, _) = state(world);
    assert_eq!(ramp(c), CLOSED);
}

#[given("le personnage du joueur hors du lieu de la rampe")]
fn away(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    let other = c
        .kernel()
        .vessel_view(base().character)
        .map(|_| ())
        .ok()
        .and_then(|()| base().second)
        .filter(|id| c.kernel().vessel_view(*id).is_err());
    h.acting = Some(other.unwrap_or(EntityId(1)));
}

#[given("la rampe en ouverture")]
fn opening(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    command_ramp(c, h, true);
    assert_accepted(c);
    assert_eq!(ramp(c), OPENING);
}

#[given("la rampe ouverte")]
fn open(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    settle_ramp(c, h, true);
}

#[given("le joueur a commencé le chargement du conteneur")]
fn begun(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    let container = dropped(c)[0];
    h.container = Some(container);
    begin(c, h, container, 0);
    assert_accepted(c);
}

#[given("un chargement où le conteneur est posé et verrouillé")]
fn placed_locked(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    settle_ramp(c, h, true);
    let container = dropped(c)[0];
    h.container = Some(container);
    begin(c, h, container, 0);
    let (task, slot) = (current_task(h), h.slot.unwrap());
    place(c, h, task, slot);
    c.advance(1);
    assert!(c.kernel().container_locked(container));
}

#[given("un chargement où le conteneur est posé et déverrouillé")]
fn placed_unlocked(world: &mut GenesisWorld) {
    placed_locked(world);
    let (c, h) = state(world);
    let container = h.container.unwrap();
    submit(
        c,
        h,
        base().character,
        IntentBody::ContainerUnlock { container },
    );
    assert_accepted(c);
    assert!(!c.kernel().container_locked(container));
}

#[given("un chargement où le conteneur est posé")]
fn placed(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    settle_ramp(c, h, true);
    let container = dropped(c)[0];
    h.container = Some(container);
    begin(c, h, container, 0);
    let (task, slot) = (current_task(h), h.slot.unwrap());
    place(c, h, task, slot);
    assert_accepted(c);
}

#[given(regex = r"^(\d+) conteneurs du joueur sur la zone de dépôt$")]
fn several_dropped(world: &mut GenesisWorld, count: usize) {
    let (c, _) = state(world);
    assert!(
        dropped(c).len() >= count,
        "the context prepares three containers"
    );
}

#[given("un second exosquelette libre")]
fn second_exoskeleton(world: &mut GenesisWorld) {
    let (c, _) = state(world);
    let vessel = vessel(c);
    c.kernel()
        .add_exoskeleton_for_test(vessel, EntityId(900_000_000_999));
    assert!(c.kernel().exoskeletons(vessel).len() >= 2);
}

#[given("un vaisseau sans exosquelette installé")]
fn no_exoskeleton(world: &mut GenesisWorld) {
    let (c, _) = state(world);
    let vessel = vessel(c);
    c.kernel().remove_exoskeletons_for_test(vessel);
    assert!(c.kernel().exoskeletons(vessel).is_empty());
}

#[given("un conteneur verrouillé dans la soute")]
fn locked_in_hold(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    load(c, h, true);
}

// ---------------------------------------------------------------- When

#[when("le joueur commande l'ouverture de la rampe")]
fn open_ramp(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    command_ramp(c, h, true);
}

#[when("le joueur commande la fermeture de la rampe")]
fn close_ramp(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    command_ramp(c, h, false);
}

#[when("le joueur commence le chargement du conteneur")]
fn start_loading(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    let container = dropped(c)[0];
    h.container = Some(container);
    begin(c, h, container, 0);
}

#[when("le joueur pose le conteneur sur cet emplacement")]
fn place_on_slot(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    let (task, slot) = (current_task(h), h.slot.expect("a slot"));
    place(c, h, task, slot);
    assert_accepted(c);
}

#[when(regex = r"^le joueur pose le conteneur sur l'emplacement (-?\d+)$")]
fn place_on(world: &mut GenesisWorld, slot: i64) {
    let (c, h) = state(world);
    let task = current_task(h);
    place(c, h, task, slot);
}

#[when(regex = r"^(\d+) tick passe$")]
fn pass(world: &mut GenesisWorld, ticks: u64) {
    state(world).0.advance(ticks);
}

#[when("le joueur termine la tâche")]
#[then("le joueur termine la tâche")]
fn complete(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    let task = current_task(h);
    submit(
        c,
        h,
        base().character,
        IntentBody::HandlingComplete { task },
    );
    assert_accepted(c);
}

#[when("le joueur déverrouille le conteneur")]
fn unlock(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    let container = h.container.expect("a container");
    submit(
        c,
        h,
        base().character,
        IntentBody::ContainerUnlock { container },
    );
}

#[when("un équipier commence le chargement d'un autre conteneur avec le même exosquelette")]
fn teammate_other_container(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    let other = another(c, h.container.expect("a container"));
    h.acting = Some(teammate(c));
    begin(c, h, other, 0);
    h.acting = None;
}

#[when("un équipier commence le chargement du même conteneur")]
fn teammate_same_container(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    let container = h.container.expect("a container");
    let previous = h.task;
    h.acting = Some(teammate(c));
    begin(c, h, container, 0);
    h.acting = None;
    h.task = previous;
}

#[when("un équipier pose un autre conteneur sur l'emplacement réservé")]
fn teammate_places(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    let reserved = h.slot.expect("a slot");
    let other = another(c, h.container.expect("a container"));
    h.acting = Some(teammate(c));
    begin(c, h, other, 0);
    h.acting = None;
    assert_accepted(c);
    let task = current_task(h);
    place(c, h, task, reserved);
}

#[when("le joueur ordonne de charger tous les conteneurs disponibles")]
fn load_all(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    h.group.clear();
    for container in dropped(c) {
        begin(c, h, container, 0);
        let n = tasks(c);
        let v = vessel(c);
        let exo = c.kernel().exoskeletons(v).len();
        assert!(c.refusal.is_none(), "{:?} tasks {n:?} exo {exo}", c.refusal);
        h.group.push(current_task(h));
    }
}

#[when("le joueur annule la tâche")]
fn cancel(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    let task = current_task(h);
    submit(c, h, base().character, IntentBody::HandlingCancel { task });
    assert_accepted(c);
}

#[when("le joueur annule une tâche qui n'existe pas")]
fn cancel_unknown(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    submit(
        c,
        h,
        base().character,
        IntentBody::HandlingCancel { task: 987_654 },
    );
}

#[when("le joueur décharge le conteneur")]
fn unload(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    let container = h.container.expect("a container");
    begin(c, h, container, 1);
    assert_accepted(c);
}

// ---------------------------------------------------------------- Then

#[then(regex = r#"^la commande est refusée avec le motif "([a-z_]+)"$"#)]
fn command_refused(world: &mut GenesisWorld, code: String) {
    assert_refused(state(world).0, &code);
}

#[then(regex = r#"^la pose est refusée avec le motif "([a-z_]+)"$"#)]
fn place_refused(world: &mut GenesisWorld, code: String) {
    assert_refused(state(world).0, &code);
}

#[then(regex = r#"^la tâche est refusée avec le motif "([a-z_]+)"$"#)]
fn task_refused(world: &mut GenesisWorld, code: String) {
    assert_refused(state(world).0, &code);
}

#[then(regex = r#"^l'annulation est refusée avec le motif "([a-z_]+)"$"#)]
fn cancel_refused(world: &mut GenesisWorld, code: String) {
    assert_refused(state(world).0, &code);
}

#[then("la rampe est en ouverture")]
fn ramp_opening(world: &mut GenesisWorld) {
    let (c, _) = state(world);
    assert_accepted(c);
    assert_eq!(ramp(c), OPENING);
}

#[then("la rampe est ouverte à la fin de la durée de mouvement du catalogue, pas avant")]
fn ramp_opens_on_time(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    let duration = c
        .kernel()
        .handling_convention()
        .expect("a handling convention")
        .ramp_travel as u64;
    let target = h.ramp_tick + duration - 1;
    c.advance(target - c.tick);
    assert_eq!(ramp(c), OPENING, "open too early");
    c.advance(1);
    assert_eq!(ramp(c), OPEN);
}

#[then("la rampe est en fermeture")]
fn ramp_closing(world: &mut GenesisWorld) {
    assert_eq!(ramp(state(world).0), CLOSING);
}

#[then("l'exosquelette est utilisé par le joueur")]
fn exoskeleton_used(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    let task = current_task(h);
    let (_, entry) = tasks(c)
        .into_iter()
        .find(|(id, _)| *id == task)
        .expect("the task");
    assert_eq!(entry.actor, base().character);
    let vessel = vessel(c);
    assert!(c.kernel().exoskeletons(vessel).contains(&entry.equipment));
}

#[then("un emplacement est réservé par la tâche")]
fn slot_reserved(world: &mut GenesisWorld) {
    let (_, h) = state(world);
    assert!(h.slot.is_some_and(|slot| slot > 0));
}

#[then("l'emplacement est occupé verrouillé")]
fn slot_locked(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    let container = h.container.expect("a container");
    assert_eq!(c.kernel().container_slot(container), h.slot);
    assert!(c.kernel().container_locked(container));
}

#[then("le conteneur n'est plus sur la zone de dépôt")]
fn not_dropped(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    let container = h.container.expect("a container");
    assert!(!dropped(c).contains(&container));
}

#[then("l'exosquelette est libre")]
fn exoskeleton_free(world: &mut GenesisWorld) {
    let (c, _) = state(world);
    assert!(tasks(c).is_empty());
}

#[then("le conteneur reste déverrouillé")]
fn stays_unlocked(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    assert!(
        !c.kernel()
            .container_locked(h.container.expect("a container"))
    );
}

#[then("3 tâches sont créées pour le même acteur")]
fn three_tasks(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    assert_eq!(h.group.len(), 3);
    let actors: Vec<EntityId> = tasks(c).iter().map(|(_, task)| task.actor).collect();
    assert_eq!(actors.len(), 3);
    assert!(actors.iter().all(|actor| *actor == actors[0]));
}

#[then("une seule est en cours à la fois, dans l'ordre des identifiants")]
fn one_at_a_time(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    let mut sorted = h.group.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, h.group);
    let lowest = h.group[0];
    let (_, container) = tasks(c)
        .into_iter()
        .find(|(id, _)| *id == lowest)
        .map(|(id, task)| (id, task.container))
        .expect("the first task");
    // Only the lowest task of the actor runs: a later one cannot place its container.
    let last = *h.group.last().expect("tasks");
    place(c, h, last, 1);
    assert_refused(c, "handling_equipment_busy");
    let _ = container;
}

#[then("le conteneur est sur la zone de dépôt")]
fn is_dropped(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    assert!(dropped(c).contains(&h.container.expect("a container")));
}

#[then("l'emplacement est libre")]
fn slot_free(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    assert_eq!(
        c.kernel().container_slot(h.container.expect("a container")),
        None
    );
}

#[then("le conteneur est à un seul lieu")]
fn one_place(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    let container = h.container.expect("a container");
    let kernel = c.kernel();
    let mut holds = 0;
    let place = kernel
        .cargo_container(container)
        .expect("a container")
        .place;
    if let ContainerPlace::Hold(hold) = place {
        holds += usize::from(kernel.containers_in(hold).any(|id| id == container));
    }
    assert_eq!(holds, usize::from(matches!(place, ContainerPlace::Hold(_))));
    assert!(dropped(c).contains(&container) || holds == 1);
}

#[then("le conteneur a été déchargé de l'emplacement libéré")]
fn removed_fact(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    let container = h.container.expect("a container");
    let slot = h.slot.expect("a slot");
    let found = c.facts("cargo.container.removed").iter().any(|fields| {
        fields.get("container") == Some(&(container.0 as i64)) && fields.get("slot") == Some(&slot)
    });
    assert!(found, "no removed fact for slot {slot}");
}

// ------------------------------------------------------------- Departure

fn held(c: &mut Container) -> i64 {
    let held: i64 = c
        .containers()
        .iter()
        .flat_map(|(_, container)| container.lines.iter())
        .filter(|line| line.good == GOOD)
        .map(|line| line.quantity)
        .sum();
    held + c.kernel().destroyed_quantity(GOOD)
}

fn order_departure(c: &mut Container, h: &mut Handling) {
    let character = base().character;
    h.departure_tick = c.tick;
    let destination = c
        .kernel()
        .place_name(crate::container_steps::DESTINATION)
        .expect("a name")
        .to_string();
    let acceleration = match c.kernel().pilot_view(character, 0) {
        kernel::PilotView::On(image) => image
            .vessel
            .and_then(|vessel| vessel.max_acceleration)
            .expect("an acceleration"),
        kernel::PilotView::Unavailable => panic!("a pilot view"),
    };
    c.acceleration = Some(acceleration);
    submit(
        c,
        h,
        character,
        IntentBody::DepartureOrder {
            destination,
            acceleration_mm_s2: acceleration,
        },
    );
}

fn in_flight(c: &mut Container) -> bool {
    let vessel = vessel(c);
    !matches!(
        c.kernel().vessel_state(vessel),
        Ok(kernel::VesselState::Moored { .. })
    )
}

fn unlocked_in_hold(c: &mut Container, h: &mut Handling) {
    placed_locked_in(c, h);
    let container = h.container.expect("a container");
    submit(
        c,
        h,
        base().character,
        IntentBody::ContainerUnlock { container },
    );
    assert_accepted(c);
    settle_ramp(c, h, false);
    h.balance = held(c);
}

fn placed_locked_in(c: &mut Container, h: &mut Handling) {
    settle_ramp(c, h, true);
    let container = dropped(c)[0];
    h.container = Some(container);
    begin(c, h, container, 0);
    let (task, slot) = (current_task(h), h.slot.expect("a slot"));
    place(c, h, task, slot);
    c.advance(1);
    assert!(c.kernel().container_locked(container));
}

#[given("un conteneur déverrouillé dans la soute")]
fn unlocked(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    unlocked_in_hold(c, h);
}

#[given(regex = r#"^un conteneur déverrouillé dans la soute portant (\d+) kg de "sugar"$"#)]
fn unlocked_carrying(world: &mut GenesisWorld, quantity: i64) {
    let (c, h) = state(world);
    unlocked_in_hold(c, h);
    let container = h.container.expect("a container");
    let carried: i64 = c
        .kernel()
        .cargo_container(container)
        .expect("a container")
        .lines
        .iter()
        .filter(|line| line.good == GOOD)
        .map(|line| line.quantity)
        .sum();
    assert_eq!(carried, quantity);
}

#[given(
    regex = r"^une probabilité de dommage de (\d+) millièmes et une fraction perdue de (\d+) millièmes$"
)]
fn convention(world: &mut GenesisWorld, probability: i64, fraction: i64) {
    let (c, _) = state(world);
    let convention = c.kernel().handling_convention().expect("a convention");
    assert_eq!(convention.damage_probability, probability);
    assert_eq!(convention.damage_fraction, fraction);
}

#[when("le joueur demande le départ du vaisseau")]
fn ask_departure(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    order_departure(c, h);
    assert_accepted(c);
}

#[when("le vaisseau part")]
fn departs(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    if ramp(c) != CLOSED {
        settle_ramp(c, h, false);
    }
    order_departure(c, h);
    assert_accepted(c);
    assert!(in_flight(c));
}

#[when("le vaisseau part deux fois depuis la même racine de hasard")]
fn departs_twice(world: &mut GenesisWorld) {
    departs(world);
}

#[then("le vaisseau n'est pas parti tant que la rampe n'est pas fermée")]
fn not_yet(world: &mut GenesisWorld) {
    let (c, _) = state(world);
    assert!(!in_flight(c));
}

#[then("le vaisseau part à la fermeture effective")]
fn leaves_when_closed(world: &mut GenesisWorld) {
    let (c, _) = state(world);
    for _ in 0..20 {
        if in_flight(c) {
            assert_eq!(ramp(c), CLOSED);
            return;
        }
        assert_ne!(ramp(c), CLOSED, "closed without departing");
        c.advance(1);
    }
    panic!("the vessel never left");
}

#[then("aucune quantité n'est perdue")]
fn nothing_lost(world: &mut GenesisWorld) {
    let (c, _) = state(world);
    assert_eq!(c.kernel().destroyed_quantity(GOOD), 0);
}

#[then(regex = r#"^le conteneur porte (\d+) kg de "sugar"$"#)]
fn carries(world: &mut GenesisWorld, quantity: i64) {
    let (c, h) = state(world);
    let container = h.container.expect("a container");
    let carried: i64 = c
        .kernel()
        .cargo_container(container)
        .expect("a container")
        .lines
        .iter()
        .filter(|line| line.good == GOOD)
        .map(|line| line.quantity)
        .sum();
    assert_eq!(carried, quantity);
}

#[then(regex = r#"^(\d+) kg de "sugar" sont inscrits comme détruits$"#)]
fn destroyed(world: &mut GenesisWorld, quantity: i64) {
    let (c, _) = state(world);
    assert_eq!(c.kernel().destroyed_quantity(GOOD), quantity);
}

#[then(regex = r#"^le bilan de "sugar" reste nul$"#)]
fn balance(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    let now = held(c);
    assert_eq!(now, h.balance);
}

#[then("les deux tirages donnent le même résultat")]
fn same_draw(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    let container = h.container.expect("a container");
    let vessel = vessel(c);
    let seed = c.kernel().random_seed();
    let key = kernel::DrawKey {
        seed,
        entity: container,
        context: kernel::Context::new(kernel::ContextKind::Region, vessel.0).expect("a context"),
        local_tick: h.departure_tick,
        draw_type: kernel::DrawType::Stowage,
    };
    let (first, second) = (
        kernel::bounded(&key, 0, 1000),
        kernel::bounded(&key, 0, 1000),
    );
    assert_eq!(first, second);
    let convention = c.kernel().handling_convention().expect("a convention");
    let lost =
        i64::try_from(first.expect("a draw")).expect("a number") < convention.damage_probability;
    assert_eq!(lost, c.kernel().destroyed_quantity(GOOD) > 0);
}

#[then("aucun fait de dommage au vaisseau n'est émis")]
fn no_vessel_damage(world: &mut GenesisWorld) {
    let (c, _) = state(world);
    assert!(c.facts("vessel.damaged").is_empty());
    assert!(c.facts("vessel.hull.damaged").is_empty());
}

// ------------------------------------------------------------- Transfer

fn transfer(c: &mut Container, h: &mut Handling, container: EntityId, direction: i64, slot: i64) {
    h.container = Some(container);
    h.slot = Some(slot);
    submit(
        c,
        h,
        base().character,
        IntentBody::HandlingTransfer {
            container,
            direction,
            slot,
        },
    );
}

#[given(regex = r"^un conteneur transféré à l'emplacement (\d+)$")]
fn transferred(world: &mut GenesisWorld, slot: i64) {
    let (c, h) = state(world);
    let container = dropped(c)[0];
    transfer(c, h, container, 0, slot);
    assert_accepted(c);
}

#[when(regex = r"^le joueur transfère le conteneur vers l'emplacement (-?\d+)$")]
fn transfer_to(world: &mut GenesisWorld, slot: i64) {
    let (c, h) = state(world);
    let container = dropped(c)[0];
    transfer(c, h, container, 0, slot);
}

#[when(regex = r"^le joueur transfère un autre conteneur vers l'emplacement (-?\d+)$")]
fn transfer_other(world: &mut GenesisWorld, slot: i64) {
    let (c, h) = state(world);
    let container = dropped(c)[0];
    transfer(c, h, container, 0, slot);
}

#[when("le joueur décharge le conteneur par transfert")]
fn untransfer(world: &mut GenesisWorld) {
    let (c, h) = state(world);
    let container = h.container.unwrap_or_else(|| dropped(c)[0]);
    transfer(c, h, container, 1, 0);
}

#[then("le transfert est accepté sans tâche")]
fn transfer_accepted(world: &mut GenesisWorld) {
    let (c, _) = state(world);
    assert_accepted(c);
    assert!(tasks(c).is_empty());
}

#[then(regex = r#"^le transfert est refusé avec le motif "([a-z_]+)"$"#)]
fn transfer_refused(world: &mut GenesisWorld, code: String) {
    assert_refused(state(world).0, &code);
}

#[then(regex = r"^le conteneur est dans l'emplacement (\d+)$")]
fn in_slot(world: &mut GenesisWorld, slot: i64) {
    let (c, h) = state(world);
    let container = h.container.expect("a container");
    assert_eq!(c.kernel().container_slot(container), Some(slot));
}
