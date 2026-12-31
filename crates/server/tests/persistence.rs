#[path = "../../world/tests/common/crewed.rs"]
mod crewed;

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use kernel::{
    BOOTSTRAP_REASON, EntityId, FactPayload, Intent, IntentBody, ItemId, ItemLocation, ItemTypeId,
    Kernel, KernelSnapshot, WorldTime,
};
use server::persistence::Store;

fn zero_state() -> (Kernel, KernelSnapshot) {
    let mut kernel = Kernel::new("r1");
    let snapshot = kernel.import_zero_state(Vec::new()).expect("zero state");
    (kernel, snapshot)
}

fn state_dir() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system time")
        .as_nanos();
    std::env::temp_dir().join(format!(
        "sillage-persistence-{}-{nonce}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

#[test]
fn personal_item_transfer_survives_server_store_reopen_and_fact_replay() {
    let owner = EntityId(2);
    let place = EntityId(1);
    let item = ItemId(100);
    let item_type = ItemTypeId(10);
    let mut kernel = Kernel::from_genesis(
        "r1",
        vec![
            FactPayload::WorldCreationReasonDefined {
                creation_reason: "test".into(),
                designation: "reason.test".into(),
                genesis_admitted: true,
                reason: BOOTSTRAP_REASON.into(),
            },
            FactPayload::PersonalItemTypeDefined {
                item_type,
                equipable: false,
            },
        ],
    )
    .expect("item type defined");
    let snapshot = kernel
        .import_zero_state(vec![
            FactPayload::PlaceCreationCompleted {
                place,
                enclosing_place: None,
                name: Some("Test place".into()),
                docks: None,
                reason: "test".into(),
            },
            FactPayload::CharacterCreationCompleted {
                character: owner,
                name: "Player".into(),
                place,
                reason: "test".into(),
            },
            FactPayload::PersonalItemInstanceDeclared {
                item,
                item_type,
                owner,
                location: ItemLocation::Carried(owner),
                quantity: 3,
            },
        ])
        .expect("item added to the tick-zero snapshot");
    let state = state_dir();
    let (store, _, _) = Store::open(&state, kernel.clone(), &snapshot).expect("new run");
    let mut log = kernel.fact_log().clone();
    log.append_produced_by(
        1,
        Some(owner),
        "persist-personal-item-transfer".into(),
        FactPayload::PersonalItemTransferred {
            item,
            owner,
            from: ItemLocation::Carried(owner),
            to: ItemLocation::Locker(owner),
            quantity: 3,
        },
    )
    .expect("transfer fact appended");
    store.save(&log, Some(1)).expect("transfer fact persisted");
    drop(store);

    let (store, resumed, tick) = Store::open(&state, kernel, &snapshot).expect("reopen and replay");
    assert_eq!(tick, 1);
    assert_eq!(
        resumed.personal_items().instance(item).unwrap().location,
        ItemLocation::Locker(owner)
    );
    assert_eq!(resumed.personal_items().instance(item).unwrap().quantity, 3);
    drop(store);
    std::fs::remove_dir_all(state).expect("remove test run");
}

#[test]
fn personal_item_equipment_survives_server_store_reopen_and_fact_replay() {
    let owner = EntityId(2);
    let place = EntityId(1);
    let item = ItemId(101);
    let item_type = ItemTypeId(11);
    let mut kernel = Kernel::from_genesis(
        "r1",
        vec![
            FactPayload::WorldCreationReasonDefined {
                creation_reason: "test".into(),
                designation: "reason.test".into(),
                genesis_admitted: true,
                reason: BOOTSTRAP_REASON.into(),
            },
            FactPayload::PersonalItemTypeDefined {
                item_type,
                equipable: true,
            },
        ],
    )
    .expect("item type defined");
    let snapshot = kernel
        .import_zero_state(vec![
            FactPayload::PlaceCreationCompleted {
                place,
                enclosing_place: None,
                name: Some("Test place".into()),
                docks: None,
                reason: "test".into(),
            },
            FactPayload::CharacterCreationCompleted {
                character: owner,
                name: "Player".into(),
                place,
                reason: "test".into(),
            },
            FactPayload::PersonalItemInstanceDeclared {
                item,
                item_type,
                owner,
                location: ItemLocation::Carried(owner),
                quantity: 1,
            },
        ])
        .expect("uniform added to snapshot");
    let state = state_dir();
    let (store, _, _) = Store::open(&state, kernel.clone(), &snapshot).expect("new run");
    let mut log = kernel.fact_log().clone();
    log.append_produced_by(
        1,
        Some(owner),
        "persist-personal-item-equipment".into(),
        FactPayload::PersonalItemEquipmentChanged {
            wearer: owner,
            previous: None,
            current: Some(item),
        },
    )
    .expect("equipment fact appended");
    store.save(&log, Some(1)).expect("equipment fact persisted");
    drop(store);

    let (store, resumed, tick) = Store::open(&state, kernel, &snapshot).expect("reopen and replay");
    assert_eq!(tick, 1);
    assert_eq!(resumed.personal_items().equipped(owner), Some(Some(item)));
    assert_eq!(
        resumed.personal_items().instance(item).unwrap().location,
        ItemLocation::Carried(owner)
    );
    drop(store);
    std::fs::remove_dir_all(state).expect("remove test run");
}

#[test]
fn crew_death_and_uniform_survive_reopening_then_reset() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let loaded =
        server::starting::load_files(&root, &crewed::sources(&root)).expect("starting world");
    let character = loaded
        .kernel
        .controlled_character(&loaded.accounts[0])
        .expect("player");
    let room = loaded.kernel.room_of(character);
    let mut members = loaded.kernel.vessel_view(character).expect("vessel").crew;
    members.sort_by_key(|member| member.id);
    let (index, victim) = members
        .iter()
        .enumerate()
        .find(|(_, member)| member.id != character && loaded.kernel.room_of(member.id) == room)
        .map(|(index, member)| (index, member.id))
        .expect("member in room");
    let member = index as u64 + 1;
    let state = state_dir();
    let (store, mut kernel, _) =
        Store::open(&state, loaded.kernel.clone(), &loaded.zero_snapshot).expect("new run");
    // The carried weapon's damage decides how many hits kill (capacites-des-objets, rule 3).
    for tick in 1..=3 {
        if kernel.crew_hp(victim) == Some(0) {
            break;
        }
        kernel
            .submit_intent(
                tick,
                &Intent {
                    intent_id: format!("hit-{tick}"),
                    character,
                    session_character: character,
                    body: IntentBody::ProjectileHit { member },
                },
            )
            .expect("hit");
    }
    // The uniform is taken on the corpse before it expires.
    let take = kernel.crew_dead_at(victim).expect("victim dead") + 1;
    let uniform = kernel.crew_uniform_item(character, member).expect("corpse");
    kernel
        .submit_intent(
            take,
            &Intent {
                intent_id: "take-uniform".into(),
                character,
                session_character: character,
                body: IntentBody::PersonalItemTransfer {
                    item: uniform,
                    destination: kernel::ItemLocation::Carried(character),
                },
            },
        )
        .expect("take");
    let station = kernel
        .delivery_station_for_character(character)
        .expect("station");
    let counter = kernel.station_counter(station).expect("counter");
    for number in 1..=3 {
        if kernel.clerk_hp(counter) == Some(0) {
            break;
        }
        kernel
            .submit_intent(
                4,
                &Intent {
                    intent_id: format!("clerk-hit-{number}"),
                    character,
                    session_character: character,
                    body: IntentBody::ClerkHit { counter },
                },
            )
            .expect("seller hit");
    }
    // The kernel declares the types of these two facts itself, without a definition fact.
    kernel
        .submit_intent(
            4,
            &Intent {
                intent_id: "hall".into(),
                character,
                session_character: character,
                body: IntentBody::StationPresence {
                    module: 1,
                    x_mm: 0,
                    y_mm: 0,
                    armed: false,
                    present: true,
                },
            },
        )
        .expect("position in the station");
    kernel
        .submit_intent(
            4,
            &Intent {
                intent_id: "nap".into(),
                character,
                session_character: character,
                body: IntentBody::Rest {
                    rest: kernel::Rest::Asleep,
                },
            },
        )
        .expect("nap");
    store.save(kernel.fact_log(), Some(4)).expect("save");
    drop(store);
    let (store, resumed, tick) =
        Store::open(&state, loaded.kernel.clone(), &loaded.zero_snapshot).expect("reopen");
    assert_eq!(tick, 4);
    assert_eq!(resumed.fact_log().head(), kernel.fact_log().head());
    assert_eq!(resumed.crew_hp(victim), Some(0));
    assert_eq!(resumed.clerk_hp(counter), Some(0));
    assert!(!resumed.uniform_available(victim));
    assert!(!resumed.uniform_inventory(character).is_empty());
    drop(store);
    assert_eq!(
        Store::reset(&state, loaded.kernel.clone(), &loaded.zero_snapshot).expect("reset"),
        2
    );
    let (store, fresh, _) =
        Store::open(&state, loaded.kernel, &loaded.zero_snapshot).expect("fresh run");
    assert_eq!(fresh.crew_hp(victim), Some(3));
    assert_eq!(fresh.clerk_hp(counter), Some(3));
    assert!(!fresh.uniform_available(victim));
    drop(store);
    std::fs::remove_dir_all(state).expect("remove test run");
}

#[test]
fn saved_fact_log_resumes_and_reset_returns_to_t0() {
    let (zero, snapshot) = zero_state();
    let state = state_dir();
    let (store, _, _) = Store::open(&state, zero.clone(), &snapshot).expect("first run");
    let mut log = zero.fact_log().clone();
    log.checkpoint(3, WorldTime(0), snapshot.state_hash())
        .expect("later fact");
    let head = log.head();
    store.save(&log, None).expect("durable fact");
    assert!(
        matches!(Store::open(&state, zero.clone(), &snapshot), Err(error) if error == "world.persistence_in_use")
    );
    assert!(
        matches!(Store::reset(&state, zero.clone(), &snapshot), Err(error) if error == "world.persistence_in_use")
    );
    drop(store);

    let (store, resumed, tick) = Store::open(&state, zero.clone(), &snapshot).expect("resume");
    assert_eq!(tick, 3);
    assert_eq!(resumed.fact_log().head(), head);
    store
        .save_at(resumed.fact_log(), Some(10), Some(600_275))
        .expect("clean stop");
    drop(store);
    let (store, resumed, tick) =
        Store::open(&state, zero.clone(), &snapshot).expect("clean resume");
    assert_eq!(tick, 10);
    assert_eq!(store.resume_world_ms(), Some(600_275));
    store
        .save(resumed.fact_log(), None)
        .expect("crash after write");
    drop(store);
    let (store, _, tick) = Store::open(&state, zero.clone(), &snapshot).expect("crash resume");
    assert_eq!(tick, 3);
    assert_eq!(store.resume_world_ms(), None);
    drop(store);

    let current = state.join("current.json");
    let original = std::fs::read(&current).expect("saved run");
    let mut damaged: serde_json::Value = serde_json::from_slice(&original).expect("run JSON");
    damaged["head"] = serde_json::json!("00".repeat(32));
    std::fs::write(&current, serde_json::to_vec(&damaged).expect("JSON")).expect("damage");
    assert!(
        matches!(Store::open(&state, zero.clone(), &snapshot), Err(error) if error == "world.persistence_head")
    );
    std::fs::write(&current, original).expect("restore saved run");
    assert_eq!(
        Store::reset(&state, zero.clone(), &snapshot).expect("reset"),
        2
    );
    assert!(state.join("archives/run-1.json").exists());
    let (store, fresh, tick) = Store::open(&state, zero.clone(), &snapshot).expect("new run");
    assert_eq!(store.run_id(), 2);
    assert_eq!(tick, 0);
    assert_eq!(fresh.fact_log().head(), zero.fact_log().head());
    drop(store);

    let mut next: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&current).expect("new run")).expect("JSON");
    next["run"] = serde_json::json!(3);
    std::fs::write(
        state.join("reset-next.json"),
        serde_json::to_vec(&next).expect("JSON"),
    )
    .expect("staged reset");
    std::fs::rename(&current, state.join("archives/run-2.json")).expect("archived old run");
    let (store, _, tick) = Store::open(&state, zero.clone(), &snapshot).expect("recover reset");
    assert_eq!(store.run_id(), 3);
    assert_eq!(tick, 0);
    drop(store);
    std::fs::remove_file(state.join("current.json")).expect("simulate lost current run");
    assert!(
        matches!(Store::open(&state, zero, &snapshot), Err(error) if error == "world.persistence_missing")
    );
    std::fs::remove_dir_all(state).expect("remove test state");
}

#[test]
fn explicit_reset_archives_a_run_with_an_old_zero_state() {
    let (old, old_snapshot) = zero_state();
    let state = state_dir();
    let (store, _, _) = Store::open(&state, old, &old_snapshot).expect("first run");
    drop(store);

    let mut new = Kernel::new("r1");
    let new_snapshot = new
        .import_zero_state_with_health(Vec::new(), Some(core::num::NonZeroU32::new(3).unwrap()))
        .expect("new zero state");
    assert!(
        matches!(Store::open(&state, new.clone(), &new_snapshot), Err(error) if error == "world.zero_state_mismatch")
    );
    assert_eq!(
        Store::reset(&state, new.clone(), &new_snapshot).expect("explicit reset"),
        2
    );
    assert!(state.join("archives/run-1.json").exists());
    let (store, _, tick) = Store::open(&state, new, &new_snapshot).expect("new run");
    assert_eq!(store.run_id(), 2);
    assert_eq!(tick, 0);
    drop(store);
    std::fs::remove_dir_all(state).expect("remove test state");
}
