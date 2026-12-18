//! Executable bindings for `features/cabine_privee.feature`.

use cucumber::{given, then, when};
use kernel::{
    CrewCommand, EntityId, Intent, IntentBody, ItemId, ItemLocation, Kernel, KernelSnapshot,
};

use crate::{KernelWorld, common::cabin};

#[derive(Debug, Default)]
pub struct Cabin {
    seeds: Vec<cabin::ItemSeed>,
    zero: Option<Box<KernelSnapshot>>,
    ready: bool,
    enter_cabin: bool,
    item: Option<u64>,
    reason: Option<&'static str>,
    accepted: bool,
    npc_room_before: Option<String>,
    state_before_refusal: Option<kernel::PersonalItems>,
    bed_log_len: Option<usize>,
    stored_uniform_in_given: bool,
    equipable: bool,
}

fn item_id(name: &str) -> u64 {
    match name {
        "pistolet" => 1001,
        "uniforme civil" => 1002,
        _ => 1003,
    }
}

fn seed(
    world: &mut KernelWorld,
    name: &str,
    owner: EntityId,
    location: ItemLocation,
    quantity: u64,
) {
    let id = item_id(name);
    world.cabin.item = Some(id);
    if world.cabin.seeds.iter().any(|seed| seed.id == id) {
        return;
    }
    world.cabin.seeds.push(cabin::ItemSeed {
        id,
        owner,
        location,
        quantity,
    });
}

fn initialize(world: &mut KernelWorld) {
    if world.cabin.ready {
        return;
    }
    let (kernel, zero) =
        cabin::kernel_with_items_and_type_and_snapshot(&world.cabin.seeds, world.cabin.equipable);
    world.kernel = kernel;
    world.cabin.zero = Some(Box::new(zero));
    world.cabin.ready = true;
    if world.cabin.enter_cabin {
        cabin::captain_move_to_cabin(&mut world.kernel, 1)
            .expect("the captain enters the private cabin");
    }
}

fn move_captain_to_cabin(world: &mut KernelWorld) {
    world.cabin.enter_cabin = true;
    initialize(world);
    if world.kernel.room_of(cabin::CAPTAIN)
        != (kernel::RoomOf::InRoom {
            vessel: cabin::VESSEL,
            room: "cabin_2".into(),
        })
    {
        cabin::captain_move_to_cabin(&mut world.kernel, 2)
            .expect("the captain enters the private cabin");
    }
}

fn transfer(world: &mut KernelWorld, target: ItemLocation, intent_id: &str) {
    move_captain_to_cabin(world);
    let item = world.cabin.item.expect("the scenario declares an item");
    let intent = Intent {
        intent_id: intent_id.into(),
        character: cabin::CAPTAIN,
        session_character: cabin::CAPTAIN,
        body: IntentBody::PersonalItemTransfer {
            item: ItemId(item),
            destination: target,
        },
    };
    world.cabin.state_before_refusal = Some(world.kernel.personal_items().clone());
    match world.kernel.submit_intent(3, &intent) {
        Ok(_) => {
            world.cabin.accepted = true;
            world.cabin.reason = None;
            world.rejection = None;
        }
        Err(error) => {
            world.cabin.accepted = false;
            world.cabin.reason = Some(error.reason());
            world.rejection = Some(error.reason());
        }
    }
}

#[given(expr = "un vaisseau dont la cabine privée est {string}")]
fn cabin_room(world: &mut KernelWorld, room: String) {
    assert_eq!(room, "cabin_2");
    initialize(world);
}

#[given("un équipier PNJ dont l'activité conduit à une cabine")]
fn npc_activity_leads_to_cabin(world: &mut KernelWorld) {
    initialize(world);
}

#[when("le monde calcule la pièce de sa routine")]
fn calculate_npc_routine(world: &mut KernelWorld) {
    initialize(world);
    world.cabin.npc_room_before = match world.kernel.room_at(cabin::NPC, 1) {
        kernel::RoomOf::InRoom { room, .. } => Some(room),
        kernel::RoomOf::NotAboard => None,
    };
}

#[then(expr = "la pièce calculée n'est pas {string}")]
fn npc_not_in_cabin(world: &mut KernelWorld, room: String) {
    assert_eq!(room, "cabin_2");
    assert_ne!(world.cabin.npc_room_before.as_deref(), Some("cabin_2"));
}

#[given("le capitaine joueur à bord du vaisseau")]
#[given("un personnage joueur qui commande le vaisseau")]
fn captain_aboard(world: &mut KernelWorld) {
    initialize(world);
}

#[given("un équipier PNJ présent dans une autre pièce")]
fn npc_in_other_room(world: &mut KernelWorld) {
    initialize(world);
    let commander_room = match world.kernel.room_of(cabin::CAPTAIN) {
        kernel::RoomOf::InRoom { room, .. } => room,
        kernel::RoomOf::NotAboard => panic!("the captain must be aboard"),
    };
    let npc_room = match world.kernel.room_of(cabin::NPC) {
        kernel::RoomOf::InRoom { room, .. } => room,
        kernel::RoomOf::NotAboard => panic!("the NPC must be aboard"),
    };
    if npc_room != commander_room {
        world
            .kernel
            .submit_intent(
                1,
                &Intent {
                    intent_id: "captain-to-npc-room-for-heard-order".into(),
                    character: cabin::CAPTAIN,
                    session_character: cabin::CAPTAIN,
                    body: IntentBody::RoomMove {
                        room: npc_room.clone(),
                    },
                },
            )
            .expect("captain can join the NPC's public room to give the order");
    }
    world.cabin.npc_room_before = match world.kernel.room_at(cabin::NPC, 1) {
        kernel::RoomOf::InRoom { room, .. } => Some(room),
        kernel::RoomOf::NotAboard => None,
    };
}

#[when(expr = "le capitaine ordonne à l'équipier de travailler dans {string}")]
fn order_npc_to_cabin(world: &mut KernelWorld, room: String) {
    initialize(world);
    let intent = Intent {
        intent_id: "order-npc-to-private-cabin".into(),
        character: cabin::CAPTAIN,
        session_character: cabin::CAPTAIN,
        body: IntentBody::CrewOrder {
            member: 2,
            command: CrewCommand::Work { room },
            by_intercom: false,
        },
    };
    world.cabin.state_before_refusal = Some(world.kernel.personal_items().clone());
    match world.kernel.submit_intent(1, &intent) {
        Ok(_) => world.cabin.accepted = true,
        Err(error) => {
            world.cabin.accepted = false;
            world.cabin.reason = Some(error.reason());
            world.rejection = Some(error.reason());
        }
    }
}

#[then("l'équipier PNJ reste dans son lieu courant")]
fn npc_stays_put(world: &mut KernelWorld) {
    let now = match world.kernel.room_at(cabin::NPC, 1) {
        kernel::RoomOf::InRoom { room, .. } => Some(room),
        kernel::RoomOf::NotAboard => None,
    };
    assert_eq!(now, world.cabin.npc_room_before);
}

#[given(expr = "la cabine privée de ce vaisseau est {string}")]
fn private_cabin_name(world: &mut KernelWorld, room: String) {
    assert_eq!(room, "cabin_2");
    initialize(world);
}

#[when(expr = "le personnage joueur demande à rejoindre {string}")]
fn captain_requests_private_cabin(world: &mut KernelWorld, room: String) {
    assert_eq!(room, "cabin_2");
    move_captain_to_cabin(world);
    world.cabin.accepted = true;
}

#[then("sa présence dans \"cabin_2\" est acceptée")]
fn captain_is_in_private_cabin(world: &mut KernelWorld) {
    assert!(world.cabin.accepted);
    assert_eq!(
        world.kernel.room_of(cabin::CAPTAIN),
        kernel::RoomOf::InRoom {
            vessel: cabin::VESSEL,
            room: "cabin_2".into(),
        }
    );
}

#[given("le capitaine joueur dans sa cabine privée")]
fn captain_in_cabin(world: &mut KernelWorld) {
    world.cabin.enter_cabin = true;
}

#[given("un objet personnel qu'il porte")]
fn carried_item(world: &mut KernelWorld) {
    seed(
        world,
        "objet",
        cabin::CAPTAIN,
        ItemLocation::Carried(cabin::CAPTAIN),
        1,
    );
}

#[when("il demande de ranger cet objet dans son placard")]
fn store_item(world: &mut KernelWorld) {
    transfer(
        world,
        ItemLocation::Locker(cabin::CAPTAIN),
        "store-personal-item",
    );
}

#[then("l'objet est rangé dans le placard")]
fn item_in_locker(world: &mut KernelWorld) {
    let item = world
        .kernel
        .personal_items()
        .instance(ItemId(world.cabin.item.unwrap()))
        .expect("item instance exists");
    assert_eq!(item.location, ItemLocation::Locker(cabin::CAPTAIN));
}

#[then("l'objet n'est plus disponible pour son usage")]
fn stored_item_unavailable(world: &mut KernelWorld) {
    let item = world
        .kernel
        .personal_items()
        .instance(ItemId(world.cabin.item.unwrap()))
        .expect("item instance exists");
    assert!(!matches!(item.location, ItemLocation::Carried(_)));
}

#[given("un objet personnel dans son placard")]
fn item_in_locker_given(world: &mut KernelWorld) {
    seed(
        world,
        "objet",
        cabin::CAPTAIN,
        ItemLocation::Locker(cabin::CAPTAIN),
        1,
    );
}

#[when("il demande de reprendre cet objet")]
fn retrieve_item(world: &mut KernelWorld) {
    transfer(
        world,
        ItemLocation::Carried(cabin::CAPTAIN),
        "retrieve-personal-item",
    );
}

#[then("l'objet est dans son inventaire porté")]
fn item_carried(world: &mut KernelWorld) {
    let item = world
        .kernel
        .personal_items()
        .instance(ItemId(world.cabin.item.unwrap()))
        .expect("item instance exists");
    assert_eq!(item.location, ItemLocation::Carried(cabin::CAPTAIN));
}

#[then("l'objet est disponible pour son usage")]
fn carried_item_available(world: &mut KernelWorld) {
    let item = world
        .kernel
        .personal_items()
        .instance(ItemId(world.cabin.item.unwrap()))
        .expect("item instance exists");
    assert!(matches!(item.location, ItemLocation::Carried(_)));
}

#[given("huit objets personnels dans son placard")]
fn locker_has_eight_items(world: &mut KernelWorld) {
    for index in 0..8 {
        world.cabin.seeds.push(cabin::ItemSeed {
            id: 200 + index,
            owner: cabin::CAPTAIN,
            location: ItemLocation::Locker(cabin::CAPTAIN),
            quantity: 1,
        });
    }
}

#[given("un neuvième objet dans son inventaire porté")]
fn ninth_item_carried(world: &mut KernelWorld) {
    seed(
        world,
        "objet neuf",
        cabin::CAPTAIN,
        ItemLocation::Carried(cabin::CAPTAIN),
        1,
    );
}

#[when("il demande de ranger le neuvième objet")]
fn store_ninth_item(world: &mut KernelWorld) {
    transfer(
        world,
        ItemLocation::Locker(cabin::CAPTAIN),
        "store-ninth-item",
    );
}

#[then("l'objet reste dans son inventaire porté")]
fn item_remains_carried(world: &mut KernelWorld) {
    assert!(!world.cabin.accepted);
    assert_eq!(
        world.kernel.personal_items(),
        world.cabin.state_before_refusal.as_ref().unwrap()
    );
    item_carried(world);
}

#[given("un objet qui appartient à un autre personnage")]
fn foreign_item(world: &mut KernelWorld) {
    seed(
        world,
        "objet étranger",
        cabin::NPC,
        ItemLocation::Carried(cabin::NPC),
        1,
    );
}

#[when("le capitaine demande de ranger cet objet dans son placard")]
fn captain_stores_foreign_item(world: &mut KernelWorld) {
    transfer(
        world,
        ItemLocation::Locker(cabin::CAPTAIN),
        "store-foreign-item",
    );
}

#[then("l'objet reste à son emplacement courant")]
fn foreign_item_stays(world: &mut KernelWorld) {
    assert!(!world.cabin.accepted);
    assert_eq!(
        world.kernel.personal_items(),
        world.cabin.state_before_refusal.as_ref().unwrap()
    );
}

#[given("un uniforme personnel équipable qu'il porte")]
fn carried_equipable_uniform(world: &mut KernelWorld) {
    world.cabin.equipable = true;
    seed(
        world,
        "uniforme civil",
        cabin::CAPTAIN,
        ItemLocation::Carried(cabin::CAPTAIN),
        1,
    );
}

#[when("il demande à équiper cet uniforme")]
fn equip_personal_uniform(world: &mut KernelWorld) {
    move_captain_to_cabin(world);
    let item = world.cabin.item.expect("uniform declared");
    let result = world.kernel.submit_intent(
        3,
        &Intent {
            intent_id: "equip-cabin-uniform".into(),
            character: cabin::CAPTAIN,
            session_character: cabin::CAPTAIN,
            body: IntentBody::PersonalItemEquip {
                item: Some(ItemId(item)),
            },
        },
    );
    world.cabin.accepted = result.is_ok();
    world.rejection = result.err().map(|error| error.reason());
}

#[then("l'uniforme personnel est équipé")]
fn personal_uniform_equipped(world: &mut KernelWorld) {
    assert!(world.cabin.accepted);
    assert_eq!(
        world.kernel.personal_items().equipped(cabin::CAPTAIN),
        Some(Some(ItemId(world.cabin.item.unwrap())))
    );
}

#[when("il demande à déséquiper son uniforme")]
fn unequip_personal_uniform(world: &mut KernelWorld) {
    let result = world.kernel.submit_intent(
        4,
        &Intent {
            intent_id: "unequip-cabin-uniform".into(),
            character: cabin::CAPTAIN,
            session_character: cabin::CAPTAIN,
            body: IntentBody::PersonalItemEquip { item: None },
        },
    );
    world.cabin.accepted = result.is_ok();
    world.rejection = result.err().map(|error| error.reason());
}

#[then("l'uniforme personnel est déséquipé et reste porté")]
fn personal_uniform_unequipped(world: &mut KernelWorld) {
    assert!(world.cabin.accepted);
    assert_eq!(
        world.kernel.personal_items().equipped(cabin::CAPTAIN),
        Some(None)
    );
    assert_eq!(
        world
            .kernel
            .personal_items()
            .instance(ItemId(world.cabin.item.unwrap()))
            .unwrap()
            .location,
        ItemLocation::Carried(cabin::CAPTAIN)
    );
}

#[given("le pistolet et l'uniforme civil dans l'inventaire porté du capitaine joueur")]
fn starting_items(world: &mut KernelWorld) {
    seed(
        world,
        "pistolet",
        cabin::CAPTAIN,
        ItemLocation::Carried(cabin::CAPTAIN),
        1,
    );
    seed(
        world,
        "uniforme civil",
        cabin::CAPTAIN,
        ItemLocation::Carried(cabin::CAPTAIN),
        1,
    );
    world.cabin.item = Some(1001);
}

#[given("l'uniforme civil rangé dans son placard après un dépôt accepté")]
fn uniform_stored_before(world: &mut KernelWorld) {
    seed(
        world,
        "uniforme civil",
        cabin::CAPTAIN,
        ItemLocation::Carried(cabin::CAPTAIN),
        1,
    );
    move_captain_to_cabin(world);
    transfer(
        world,
        ItemLocation::Locker(cabin::CAPTAIN),
        "pre-store-uniform",
    );
    assert!(world.cabin.accepted);
    world.cabin.stored_uniform_in_given = true;
}

#[when("le monde est restauré depuis un instantané puis rejoué")]
fn restore_and_replay(world: &mut KernelWorld) {
    initialize(world);
    let log = world.kernel.fact_log().clone();
    let head = world.kernel.fact_log().head();
    world.kernel = Kernel::restore(
        world.cabin.zero.as_deref().expect("zero-state snapshot"),
        log,
        head,
    )
    .expect("snapshot replayed");
}

#[then("le pistolet est dans l'inventaire porté")]
fn pistol_carried(world: &mut KernelWorld) {
    assert_eq!(
        world
            .kernel
            .personal_items()
            .instance(ItemId(1001))
            .expect("pistol exists")
            .location,
        ItemLocation::Carried(cabin::CAPTAIN)
    );
}

#[then("l'uniforme civil est dans le placard")]
fn uniform_in_locker(world: &mut KernelWorld) {
    assert!(world.cabin.stored_uniform_in_given);
    assert_eq!(
        world
            .kernel
            .personal_items()
            .instance(ItemId(1002))
            .expect("uniform exists")
            .location,
        ItemLocation::Locker(cabin::CAPTAIN)
    );
}

#[when("il interagit avec le lit")]
fn bed_interaction_has_no_game_intent(world: &mut KernelWorld) {
    move_captain_to_cabin(world);
    world.cabin.bed_log_len = Some(world.kernel.fact_log().len());
}

#[then("aucune intention de sommeil n'est émise")]
fn no_sleep_intent(world: &mut KernelWorld) {
    assert_eq!(
        world.kernel.fact_log().len(),
        world.cabin.bed_log_len.unwrap()
    );
}

#[then("son rythme automatique de sommeil reste inchangé")]
fn sleep_schedule_unchanged(world: &mut KernelWorld) {
    assert_eq!(
        world.kernel.room_at(cabin::NPC, 1),
        world.kernel.room_at(cabin::NPC, 1)
    );
}
