//! J1: personal item definitions and zero-state instances.

mod common;

use std::collections::BTreeMap;

use kernel::{
    EntityId, FactPayload, Intent, IntentBody, IntentRejection, IntentStatus, ItemId, ItemLocation,
    ItemTypeId, Kernel, PersonalItemInstance, ZeroStateError,
};

const HOME: EntityId = EntityId(1);
const OWNER: EntityId = EntityId(2);
const HOLDER: EntityId = EntityId(3);
const ITEM_TYPE: ItemTypeId = ItemTypeId(40);
const ORGANIZATION: EntityId = EntityId(20);

fn place() -> FactPayload {
    FactPayload::PlaceCreationCompleted {
        place: HOME,
        enclosing_place: None,
        name: Some("Home".into()),
        docks: None,
        reason: common::reason(),
    }
}

fn character(character: EntityId) -> FactPayload {
    FactPayload::CharacterCreationCompleted {
        character,
        name: format!("Character {}", character.0),
        place: HOME,
        reason: common::reason(),
    }
}

fn instance(item: u64, owner: EntityId, location: ItemLocation) -> FactPayload {
    FactPayload::PersonalItemInstanceDeclared {
        item: ItemId(item),
        item_type: ITEM_TYPE,
        owner,
        location,
        quantity: 3,
    }
}

fn kernel_with_item_type() -> Kernel {
    let mut definitions = common::definitions();
    definitions.push(FactPayload::PersonalItemTypeDefined {
        item_type: ITEM_TYPE,
        equipable: false,
    });
    Kernel::from_genesis("r1", definitions).expect("catalogue and item type defined")
}

fn transfer(item: u64, destination: ItemLocation, intent_id: &str) -> Intent {
    Intent {
        intent_id: intent_id.into(),
        character: common::cabin::CAPTAIN,
        session_character: common::cabin::CAPTAIN,
        body: IntentBody::PersonalItemTransfer {
            item: ItemId(item),
            destination,
        },
    }
}

#[test]
fn pi_j2_t01_transfer_is_atomic_preserves_the_instance_and_replays() {
    use common::cabin::{self, ItemSeed};

    let (mut kernel, zero) = cabin::kernel_with_items_and_snapshot(&[ItemSeed {
        id: 100,
        owner: cabin::CAPTAIN,
        location: ItemLocation::Carried(cabin::CAPTAIN),
        quantity: 5,
    }]);
    cabin::captain_move_to_cabin(&mut kernel, 1).expect("captain entered private cabin");
    let before = kernel.personal_items().clone();
    let facts_before_transfer = kernel.fact_log().len();
    let accepted = transfer(100, ItemLocation::Locker(cabin::CAPTAIN), "store-item-100");
    let transfer_fact = kernel
        .submit_intent(2, &accepted)
        .expect("authorized transfer accepted");
    assert!(matches!(
        transfer_fact.payload(),
        FactPayload::PersonalItemTransferred {
            item: ItemId(100),
            owner,
            from: ItemLocation::Carried(holder),
            to: ItemLocation::Locker(destination),
            quantity: 5,
        } if *owner == cabin::CAPTAIN && *holder == cabin::CAPTAIN && *destination == cabin::CAPTAIN
    ));
    assert_eq!(kernel.fact_log().len(), facts_before_transfer + 1);
    let moved = kernel
        .personal_items()
        .instance(ItemId(100))
        .expect("item remains")
        .clone();
    assert_eq!(
        moved.item_type,
        before.instance(ItemId(100)).unwrap().item_type
    );
    assert_eq!(moved.owner, cabin::CAPTAIN);
    assert_eq!(moved.location, ItemLocation::Locker(cabin::CAPTAIN));
    assert_eq!(moved.quantity, 5);
    assert!(matches!(
        kernel.intent_status(&accepted),
        IntentStatus::Same(_)
    ));
    let reused_id_with_different_target =
        transfer(100, ItemLocation::Carried(cabin::CAPTAIN), "store-item-100");
    assert!(matches!(
        kernel.intent_status(&reused_id_with_different_target),
        IntentStatus::Different(_)
    ));

    let after = kernel.personal_items().clone();
    let rejected = transfer(
        100,
        ItemLocation::Locker(cabin::CAPTAIN),
        "store-item-100-again",
    );
    assert_eq!(
        kernel.submit_intent(2, &rejected).unwrap_err().reason(),
        "personal_storage.not_owner"
    );
    assert_eq!(kernel.personal_items(), &after);
    assert_eq!(kernel.fact_log().len(), facts_before_transfer + 1);

    let log = kernel.fact_log().clone();
    let head = kernel.fact_log().head();
    let restored = Kernel::restore(&zero, log, head).expect("replayed world");
    assert_eq!(restored.personal_items(), kernel.personal_items());
    assert_eq!(
        restored.personal_storage_view(cabin::CAPTAIN).unwrap(),
        vec![moved]
    );
}

#[test]
fn pi_j2_t02_owner_authorization_and_capacity_refusals_do_not_mutate_items() {
    use common::cabin::{self, ItemSeed};

    let mut seeds: Vec<_> = (0..8)
        .map(|index| ItemSeed {
            id: 200 + index,
            owner: cabin::CAPTAIN,
            location: ItemLocation::Locker(cabin::CAPTAIN),
            quantity: index + 1,
        })
        .collect();
    seeds.push(ItemSeed {
        id: 300,
        owner: cabin::CAPTAIN,
        location: ItemLocation::Carried(cabin::CAPTAIN),
        quantity: 9,
    });
    seeds.push(ItemSeed {
        id: 301,
        owner: cabin::NPC,
        location: ItemLocation::Carried(cabin::NPC),
        quantity: 11,
    });
    let mut kernel = cabin::kernel_with_items(&seeds);
    cabin::captain_move_to_cabin(&mut kernel, 1).expect("captain entered private cabin");
    let before = kernel.personal_items().clone();
    let head = kernel.fact_log().head();

    let full = transfer(300, ItemLocation::Locker(cabin::CAPTAIN), "ninth-item");
    assert_eq!(
        kernel.submit_intent(2, &full).unwrap_err().reason(),
        "personal_storage.full"
    );
    let foreign = transfer(301, ItemLocation::Locker(cabin::CAPTAIN), "foreign-item");
    assert_eq!(
        kernel.submit_intent(2, &foreign).unwrap_err().reason(),
        "personal_storage.not_owner"
    );
    assert_eq!(kernel.personal_items(), &before);
    assert_eq!(kernel.fact_log().head(), head);

    let unknown = transfer(999, ItemLocation::Locker(cabin::CAPTAIN), "unknown-item");
    assert_eq!(
        kernel.submit_intent(2, &unknown).unwrap_err().reason(),
        "personal_item.unknown_item"
    );
    assert_eq!(kernel.personal_items(), &before);
    assert_eq!(kernel.fact_log().head(), head);

    let mut wrong_session = transfer(300, ItemLocation::Locker(cabin::CAPTAIN), "wrong-session");
    wrong_session.session_character = cabin::NPC;
    assert_eq!(
        kernel.submit_intent(2, &wrong_session).unwrap_err(),
        IntentRejection::CharacterSessionMismatch
    );
    assert_eq!(kernel.personal_items(), &before);
    assert_eq!(kernel.fact_log().head(), head);
}

/// A quest parcel is owned by its requester and carried by the character: the character stows
/// and takes it back like its own items, and it keeps its owner.
#[test]
fn pi_j2_t05_an_item_carried_for_someone_else_is_stowed_and_keeps_its_owner() {
    use common::cabin::{self, ItemSeed};

    let (mut kernel, zero) = cabin::kernel_with_items_and_snapshot(&[ItemSeed {
        id: 400,
        owner: cabin::NPC,
        location: ItemLocation::Carried(cabin::CAPTAIN),
        quantity: 1,
    }]);
    cabin::captain_move_to_cabin(&mut kernel, 1).expect("captain entered private cabin");
    let carried = kernel
        .personal_items()
        .instance(ItemId(400))
        .unwrap()
        .clone();
    assert_eq!(
        kernel.personal_storage_view(cabin::CAPTAIN).unwrap(),
        vec![carried]
    );
    let store = transfer(400, ItemLocation::Locker(cabin::CAPTAIN), "stow-parcel");
    kernel
        .submit_intent(2, &store)
        .expect("carried item stowed");
    let stored = kernel
        .personal_items()
        .instance(ItemId(400))
        .unwrap()
        .clone();
    assert_eq!(stored.owner, cabin::NPC);
    assert_eq!(stored.location, ItemLocation::Locker(cabin::CAPTAIN));
    assert!(matches!(
        kernel.intent_status(&store),
        IntentStatus::Same(_)
    ));
    let take = transfer(400, ItemLocation::Carried(cabin::CAPTAIN), "take-parcel");
    kernel
        .submit_intent(3, &take)
        .expect("stowed item taken back");
    assert_eq!(
        kernel
            .personal_items()
            .instance(ItemId(400))
            .unwrap()
            .location,
        ItemLocation::Carried(cabin::CAPTAIN)
    );
    let log = kernel.fact_log().clone();
    let head = kernel.fact_log().head();
    let restored = Kernel::restore(&zero, log, head).expect("replayed world");
    assert_eq!(restored.personal_items(), kernel.personal_items());
}

#[test]
fn pi_j2_t03_the_eighth_item_is_accepted_and_the_ninth_is_refused() {
    use common::cabin::{self, ItemSeed};

    let mut seeds: Vec<_> = (0..7)
        .map(|index| ItemSeed {
            id: 400 + index,
            owner: cabin::CAPTAIN,
            location: ItemLocation::Locker(cabin::CAPTAIN),
            quantity: 1,
        })
        .collect();
    seeds.extend([4000, 4001].into_iter().map(|id| ItemSeed {
        id,
        owner: cabin::CAPTAIN,
        location: ItemLocation::Carried(cabin::CAPTAIN),
        quantity: 1,
    }));
    let mut kernel = cabin::kernel_with_items(&seeds);
    cabin::captain_move_to_cabin(&mut kernel, 1).expect("captain entered private cabin");

    kernel
        .submit_intent(
            2,
            &transfer(4000, ItemLocation::Locker(cabin::CAPTAIN), "eighth-item"),
        )
        .expect("the eighth instance fits");
    assert_eq!(
        kernel
            .personal_items()
            .instance(ItemId(4000))
            .unwrap()
            .location,
        ItemLocation::Locker(cabin::CAPTAIN)
    );
    let before_ninth = kernel.personal_items().clone();
    let log_head = kernel.fact_log().head();
    assert_eq!(
        kernel
            .submit_intent(
                3,
                &transfer(4001, ItemLocation::Locker(cabin::CAPTAIN), "ninth-item"),
            )
            .unwrap_err()
            .reason(),
        "personal_storage.full"
    );
    assert_eq!(kernel.personal_items(), &before_ninth);
    assert_eq!(kernel.fact_log().head(), log_head);
}

#[test]
fn pi_j2_t04_transfer_conserves_multiple_instance_identities_and_quantities() {
    use common::cabin::{self, ItemSeed};

    let seeds = [
        (500, ItemLocation::Carried(cabin::CAPTAIN), 2),
        (501, ItemLocation::Carried(cabin::CAPTAIN), 7),
        (502, ItemLocation::Locker(cabin::CAPTAIN), 11),
    ]
    .map(|(id, location, quantity)| ItemSeed {
        id,
        owner: cabin::CAPTAIN,
        location,
        quantity,
    });
    let mut kernel = cabin::kernel_with_items(&seeds);
    cabin::captain_move_to_cabin(&mut kernel, 1).expect("captain entered private cabin");
    let before: Vec<_> = kernel.personal_items().instances().cloned().collect();
    let total_before: u64 = before.iter().map(|item| item.quantity).sum();
    for (id, name) in [(500, "move-500"), (501, "move-501")] {
        kernel
            .submit_intent(2, &transfer(id, ItemLocation::Locker(cabin::CAPTAIN), name))
            .expect("transfer accepted");
    }
    let after: Vec<_> = kernel.personal_items().instances().cloned().collect();
    let total_after: u64 = after.iter().map(|item| item.quantity).sum();
    assert_eq!(after.len(), before.len());
    assert_eq!(total_after, total_before);
    for original in before {
        let current = kernel.personal_items().instance(original.id).unwrap();
        assert_eq!(current.id, original.id);
        assert_eq!(current.item_type, original.item_type);
        assert_eq!(current.owner, original.owner);
        assert_eq!(current.quantity, original.quantity);
    }
}

#[test]
fn pi_j3_t01_equipment_is_atomic_and_equipped_items_cannot_be_stored() {
    use common::cabin::{self, ItemSeed};

    let seeds = [
        ItemSeed {
            id: 600,
            owner: cabin::CAPTAIN,
            location: ItemLocation::Carried(cabin::CAPTAIN),
            quantity: 1,
        },
        ItemSeed {
            id: 601,
            owner: cabin::CAPTAIN,
            location: ItemLocation::Carried(cabin::CAPTAIN),
            quantity: 1,
        },
    ];
    let (mut kernel, snapshot) = cabin::kernel_with_items_and_type_and_snapshot(&seeds, true);
    cabin::captain_move_to_cabin(&mut kernel, 1).expect("captain entered private cabin");
    let before_equip = kernel.fact_log().len();
    let equip_first = Intent {
        intent_id: "equip-first-uniform".into(),
        character: cabin::CAPTAIN,
        session_character: cabin::CAPTAIN,
        body: IntentBody::PersonalItemEquip {
            item: Some(ItemId(600)),
        },
    };
    kernel
        .submit_intent(2, &equip_first)
        .expect("first uniform equipped");
    assert!(matches!(
        kernel.intent_status(&equip_first),
        kernel::IntentStatus::Same(_)
    ));
    let reused_id_with_other_item = Intent {
        intent_id: equip_first.intent_id.clone(),
        character: cabin::CAPTAIN,
        session_character: cabin::CAPTAIN,
        body: IntentBody::PersonalItemEquip {
            item: Some(ItemId(601)),
        },
    };
    assert!(matches!(
        kernel.intent_status(&reused_id_with_other_item),
        kernel::IntentStatus::Different(_)
    ));
    assert_eq!(kernel.fact_log().len(), before_equip + 1);
    assert_eq!(
        kernel.personal_items().equipped(cabin::CAPTAIN),
        Some(Some(ItemId(600)))
    );

    let replacement = Intent {
        intent_id: "replace-with-second-uniform".into(),
        character: cabin::CAPTAIN,
        session_character: cabin::CAPTAIN,
        body: IntentBody::PersonalItemEquip {
            item: Some(ItemId(601)),
        },
    };
    let replacement_fact = kernel
        .submit_intent(3, &replacement)
        .expect("second uniform atomically replaces the first");
    assert!(matches!(
        replacement_fact.payload(),
        FactPayload::PersonalItemEquipmentChanged {
            wearer,
            previous: Some(ItemId(600)),
            current: Some(ItemId(601)),
        } if *wearer == cabin::CAPTAIN
    ));
    assert_eq!(
        kernel.personal_items().equipped(cabin::CAPTAIN),
        Some(Some(ItemId(601)))
    );

    let before_refusal = kernel.personal_items().clone();
    let log_head = kernel.fact_log().head();
    assert_eq!(
        kernel
            .submit_intent(
                4,
                &transfer(601, ItemLocation::Locker(cabin::CAPTAIN), "store-equipped"),
            )
            .unwrap_err()
            .reason(),
        "personal_item.item_equipped"
    );
    assert_eq!(kernel.personal_items(), &before_refusal);
    assert_eq!(kernel.fact_log().head(), log_head);

    kernel
        .submit_intent(
            4,
            &Intent {
                intent_id: "unequip-second-uniform".into(),
                character: cabin::CAPTAIN,
                session_character: cabin::CAPTAIN,
                body: IntentBody::PersonalItemEquip { item: None },
            },
        )
        .expect("uniform unequipped");
    assert_eq!(kernel.personal_items().equipped(cabin::CAPTAIN), Some(None));
    kernel
        .submit_intent(
            5,
            &transfer(
                601,
                ItemLocation::Locker(cabin::CAPTAIN),
                "store-unequipped",
            ),
        )
        .expect("unequipped uniform can be stored");
    let restored = Kernel::restore(
        &snapshot,
        kernel.fact_log().clone(),
        kernel.fact_log().head(),
    )
    .expect("equipment and transfer replay");
    assert_eq!(restored.personal_items(), kernel.personal_items());
}

#[test]
fn pi_j3_t03_equipment_works_anywhere_aboard() {
    use common::cabin::{self, ItemSeed};

    let seeds = [ItemSeed {
        id: 602,
        owner: cabin::CAPTAIN,
        location: ItemLocation::Carried(cabin::CAPTAIN),
        quantity: 1,
    }];
    let (mut kernel, _) = cabin::kernel_with_items_and_type_and_snapshot(&seeds, true);
    kernel
        .submit_intent(
            1,
            &Intent {
                intent_id: "equip-outside-cabin".into(),
                character: cabin::CAPTAIN,
                session_character: cabin::CAPTAIN,
                body: IntentBody::PersonalItemEquip {
                    item: Some(ItemId(602)),
                },
            },
        )
        .expect("equipped outside the private cabin");
    assert_eq!(
        kernel.personal_items().equipped(cabin::CAPTAIN),
        Some(Some(ItemId(602)))
    );
}

#[test]
fn pi_j3_t04_equipment_checks_identity_ownership_location_and_capability() {
    use common::cabin::{self, ItemSeed};

    let cases = [
        ("personal_item.unknown_item", true, None),
        (
            "personal_item.not_carried",
            true,
            Some(ItemSeed {
                id: 603,
                owner: cabin::NPC,
                location: ItemLocation::Carried(cabin::NPC),
                quantity: 1,
            }),
        ),
        (
            "personal_item.not_carried",
            true,
            Some(ItemSeed {
                id: 603,
                owner: cabin::CAPTAIN,
                location: ItemLocation::Locker(cabin::CAPTAIN),
                quantity: 1,
            }),
        ),
        (
            "personal_item.not_equipable",
            false,
            Some(ItemSeed {
                id: 603,
                owner: cabin::CAPTAIN,
                location: ItemLocation::Carried(cabin::CAPTAIN),
                quantity: 1,
            }),
        ),
    ];
    for (index, (reason, equipable, item)) in cases.into_iter().enumerate() {
        let seeds: Vec<_> = item.into_iter().collect();
        let (mut kernel, _) = cabin::kernel_with_items_and_type_and_snapshot(&seeds, equipable);
        cabin::captain_move_to_cabin(&mut kernel, 1).expect("captain entered private cabin");
        let before = kernel.personal_items().clone();
        let log_head = kernel.fact_log().head();
        let result = kernel.submit_intent(
            2,
            &Intent {
                intent_id: format!("invalid-equipment-{index}"),
                character: cabin::CAPTAIN,
                session_character: cabin::CAPTAIN,
                body: IntentBody::PersonalItemEquip {
                    item: Some(ItemId(603)),
                },
            },
        );
        assert_eq!(result.unwrap_err().reason(), reason);
        assert_eq!(kernel.personal_items(), &before);
        assert_eq!(kernel.fact_log().head(), log_head);
    }
}

#[test]
fn pi_j3_t02_legacy_uniform_facts_migrate_to_one_personal_instance() {
    use common::cabin;

    let (kernel, snapshot) = cabin::kernel_with_items_and_type_and_snapshot(&[], false);
    let mut log = kernel.fact_log().clone();
    let legacy_uniform = 700_u64;
    let victim = 701;
    let mut fields = BTreeMap::new();
    fields.insert("taker".into(), cabin::CAPTAIN.0 as i64);
    fields.insert("victim".into(), victim as i64);
    fields.insert("uniform".into(), legacy_uniform as i64);
    fields.insert("vessel".into(), cabin::VESSEL.0 as i64);
    fields.insert("place".into(), cabin::VESSEL_PLACE.0 as i64);
    log.append_produced_by(
        1,
        Some(cabin::CAPTAIN),
        "legacy-take-uniform".into(),
        FactPayload::Declared(kernel::DeclaredFact {
            fact: kernel::TypeRef {
                name: "character.uniform.taken".into(),
                version: 1,
            },
            fields,
        }),
    )
    .expect("legacy uniform fact appended");
    let instance_id = ItemId((1_u64 << 63) | victim);
    let fields = [
        ("wearer".into(), cabin::CAPTAIN.0 as i64),
        ("uniform".into(), legacy_uniform as i64),
        ("number".into(), 1),
    ]
    .into_iter()
    .collect();
    log.append_produced_by(
        2,
        Some(cabin::CAPTAIN),
        "legacy-wear-uniform".into(),
        FactPayload::Declared(kernel::DeclaredFact {
            fact: kernel::TypeRef {
                name: "character.outfit.changed".into(),
                version: 1,
            },
            fields,
        }),
    )
    .expect("legacy outfit fact appended");
    let head = log.head();
    let restored = Kernel::restore(&snapshot, log, head).expect("legacy facts replay");
    let migrated = restored
        .personal_items()
        .instance(instance_id)
        .expect("legacy uniform projected to a personal instance");
    assert_eq!(migrated.owner, cabin::CAPTAIN);
    assert_eq!(
        migrated.item_type,
        ItemTypeId((1_u64 << 63) | legacy_uniform)
    );
    assert_eq!(migrated.location, ItemLocation::Carried(cabin::CAPTAIN));
    assert_eq!(migrated.quantity, 1);
    assert!(restored.personal_item_equipable(migrated.item_type));
    assert_eq!(
        restored.personal_items().equipped(cabin::CAPTAIN),
        Some(Some(instance_id))
    );
    assert_eq!(restored.personal_items().instances().count(), 1);
    assert!(restored.initial_affiliation_of(cabin::CAPTAIN).is_some());
    assert_eq!(
        restored.worn_uniform(cabin::CAPTAIN),
        Some(EntityId(legacy_uniform))
    );
    assert_eq!(
        restored
            .initial_affiliation_of(cabin::CAPTAIN)
            .map(|(id, _)| id),
        Some(cabin::ORGANIZATION)
    );
}

#[test]
fn pi_j1_t01_instances_of_one_type_have_distinct_ids_and_independent_owner_location() {
    let mut kernel = kernel_with_item_type();
    let snapshot = kernel
        .import_zero_state(vec![
            place(),
            character(OWNER),
            character(HOLDER),
            instance(100, OWNER, ItemLocation::Carried(OWNER)),
            instance(101, OWNER, ItemLocation::Locker(HOLDER)),
        ])
        .expect("valid zero state imported");

    assert!(kernel.personal_items().type_exists(ITEM_TYPE));
    assert_eq!(kernel.personal_items().instances().count(), 2);
    let carried = kernel
        .personal_items()
        .instance(ItemId(100))
        .expect("first item");
    let stored = kernel
        .personal_items()
        .instance(ItemId(101))
        .expect("second item");
    assert_eq!(carried.item_type, stored.item_type);
    assert_ne!(carried.id, stored.id);
    assert_eq!(stored.owner, OWNER);
    assert_eq!(stored.location, ItemLocation::Locker(HOLDER));
    assert_eq!(stored.quantity, 3);

    let head = kernel.fact_log().head();
    let fact_log = kernel.fact_log().clone();
    let restored = Kernel::restore(&snapshot, fact_log, head).expect("zero state restored");
    assert_eq!(restored.personal_items(), kernel.personal_items());
}

#[test]
fn pi_j1_t02_duplicate_instance_ids_refuse_the_whole_zero_state_batch() {
    let mut kernel = kernel_with_item_type();
    let fact_count = kernel.fact_log().len();
    let result = kernel.import_zero_state(vec![
        place(),
        character(OWNER),
        instance(100, OWNER, ItemLocation::Carried(OWNER)),
        instance(100, OWNER, ItemLocation::Locker(OWNER)),
    ]);

    assert!(matches!(result, Err(ZeroStateError::Object { .. })));
    assert_eq!(kernel.personal_items().instances().count(), 0);
    assert_eq!(kernel.fact_log().len(), fact_count);
}

#[test]
fn pi_j1_t03_instances_cannot_reference_an_undefined_type() {
    let mut kernel = Kernel::from_genesis("r1", common::definitions()).expect("catalogue loaded");
    let result = kernel.import_zero_state(vec![
        place(),
        character(OWNER),
        FactPayload::PersonalItemInstanceDeclared {
            item: ItemId(100),
            item_type: ItemTypeId(999),
            owner: OWNER,
            location: ItemLocation::Carried(OWNER),
            quantity: 1,
        },
    ]);
    assert!(matches!(result, Err(ZeroStateError::Object { .. })));
    assert_eq!(kernel.personal_items().instances().count(), 0);
}

#[test]
fn pi_j1_t04_invalid_zero_quantity_is_rejected_without_partial_import() {
    let mut kernel = kernel_with_item_type();
    let mut item = instance(100, OWNER, ItemLocation::Carried(OWNER));
    if let FactPayload::PersonalItemInstanceDeclared { quantity, .. } = &mut item {
        *quantity = 0;
    }
    let result = kernel.import_zero_state(vec![place(), character(OWNER), item]);
    assert!(matches!(result, Err(ZeroStateError::Object { .. })));
    assert_eq!(kernel.personal_items().instances().count(), 0);
}

#[test]
fn pi_j1_t05_the_zero_state_item_snapshot_is_stable_across_restore() {
    let mut kernel = kernel_with_item_type();
    let snapshot = kernel
        .import_zero_state(vec![
            place(),
            character(OWNER),
            instance(100, OWNER, ItemLocation::Carried(OWNER)),
        ])
        .expect("valid zero state imported");
    let current = kernel.personal_items().clone();
    kernel
        .record_world_fact(
            1,
            FactPayload::PersonalItemTypeDefined {
                item_type: ItemTypeId(41),
                equipable: false,
            },
        )
        .expect("later catalogue definition accepted");
    let fact_log = kernel.fact_log().clone();
    let head = kernel.fact_log().head();
    let mut first = Kernel::restore(&snapshot, fact_log.clone(), head).expect("first restore");
    let mut second = Kernel::restore(&snapshot, fact_log, head).expect("second restore");
    assert_eq!(first.personal_items(), second.personal_items());
    assert!(first.personal_items().type_exists(ItemTypeId(41)));
    assert!(current.type_exists(ITEM_TYPE));
    assert_eq!(
        first.personal_items().instance(ItemId(100)),
        Some(&PersonalItemInstance {
            id: ItemId(100),
            item_type: ITEM_TYPE,
            owner: OWNER,
            location: ItemLocation::Carried(OWNER),
            quantity: 3,
        })
    );
    assert_eq!(
        first.snapshot(1).expect("first checkpoint").state_hash(),
        second.snapshot(1).expect("second checkpoint").state_hash()
    );
}

#[test]
fn pi_j1_t06_item_payloads_round_trip_by_their_envelope_type() {
    let payloads = [
        FactPayload::PersonalItemTypeDefined {
            item_type: ITEM_TYPE,
            equipable: false,
        },
        instance(100, OWNER, ItemLocation::Locker(HOLDER)),
        FactPayload::PersonalItemTransferred {
            item: ItemId(100),
            owner: OWNER,
            from: ItemLocation::Carried(OWNER),
            to: ItemLocation::Locker(OWNER),
            quantity: 3,
        },
    ];
    let types = [
        "personal_item.type.defined",
        "personal_item.instance.declared",
        "personal_item.transferred",
    ];
    for (payload, fact_type) in payloads.into_iter().zip(types) {
        let json = serde_json::to_value(&payload).expect("payload serialized");
        let decoded = FactPayload::deserialize_typed(fact_type, 1, &json)
            .expect("payload decoded by envelope type");
        assert_eq!(decoded, payload);
        assert_eq!(payload.fact_type(), fact_type);
    }
}

#[test]
fn pi_j1_t07_legacy_uniform_is_not_duplicated_as_a_personal_item_in_j1() {
    let mut facts = common::definitions();
    facts.extend([
        place(),
        character(OWNER),
        FactPayload::OrganizationDeclared {
            organization: ORGANIZATION,
            name: "test_organization".into(),
            organization_type: "test".into(),
        },
        FactPayload::CharacterInitialAffiliationAssigned {
            character: OWNER,
            organization: ORGANIZATION,
            profession: "crew".into(),
            reason: common::reason(),
        },
    ]);
    let kernel = Kernel::from_genesis("r1", facts).expect("legacy uniform world loaded");

    assert_eq!(kernel.uniform_inventory(OWNER), vec![ORGANIZATION]);
    assert_eq!(kernel.personal_items().instances().count(), 0);
}

fn captain_to(kernel: &mut Kernel, tick: u64, room: &str) {
    kernel
        .submit_intent(
            tick,
            &Intent {
                intent_id: format!("captain-to-{room}-{tick}"),
                character: common::cabin::CAPTAIN,
                session_character: common::cabin::CAPTAIN,
                body: IntentBody::RoomMove { room: room.into() },
            },
        )
        .expect("captain moved");
}

/// An item put down stays on the floor of that room: it is seen and taken only there, and
/// putting it down and taking it back keep its owner.
#[test]
fn pi_j4_t01_an_item_put_down_lies_in_the_room_and_is_taken_back_there() {
    use common::cabin::{self, ItemSeed};

    let (mut kernel, zero) = cabin::kernel_with_items_and_snapshot(&[ItemSeed {
        id: 500,
        owner: cabin::CAPTAIN,
        location: ItemLocation::Carried(cabin::CAPTAIN),
        quantity: 1,
    }]);
    let hall = ItemLocation::Floor {
        vessel: cabin::VESSEL,
        room: "hall".into(),
    };
    let workshop = ItemLocation::Floor {
        vessel: cabin::VESSEL,
        room: "workshop".into(),
    };
    let head = kernel.fact_log().head();
    assert_eq!(
        kernel
            .submit_intent(1, &transfer(500, workshop, "drop-elsewhere"))
            .unwrap_err()
            .reason(),
        "personal_item.invalid_destination"
    );
    assert_eq!(kernel.fact_log().head(), head);

    kernel
        .submit_intent(1, &transfer(500, hall.clone(), "drop"))
        .expect("item put down in the hall");
    let lying = kernel
        .personal_items()
        .instance(ItemId(500))
        .unwrap()
        .clone();
    assert_eq!(lying.location, hall);
    assert_eq!(lying.owner, cabin::CAPTAIN);
    assert_eq!(kernel.floor_items(cabin::CAPTAIN), vec![lying]);

    captain_to(&mut kernel, 2, "workshop");
    assert!(kernel.floor_items(cabin::CAPTAIN).is_empty());
    assert_eq!(
        kernel
            .submit_intent(
                3,
                &transfer(500, ItemLocation::Carried(cabin::CAPTAIN), "take-far")
            )
            .unwrap_err()
            .reason(),
        "personal_item.not_reachable"
    );

    captain_to(&mut kernel, 4, "hall");
    kernel
        .submit_intent(
            5,
            &transfer(500, ItemLocation::Carried(cabin::CAPTAIN), "take"),
        )
        .expect("item taken from the floor");
    let taken = kernel.personal_items().instance(ItemId(500)).unwrap();
    assert_eq!(taken.location, ItemLocation::Carried(cabin::CAPTAIN));
    assert_eq!(taken.owner, cabin::CAPTAIN);
    assert!(kernel.floor_items(cabin::CAPTAIN).is_empty());

    let log = kernel.fact_log().clone();
    let head = kernel.fact_log().head();
    let restored = Kernel::restore(&zero, log, head).expect("replayed world");
    assert_eq!(restored.personal_items(), kernel.personal_items());
}

/// At a port, an item put down lies on the floor of the port module the character stands in: it is
/// seen and taken back there only, not from the vessel.
#[test]
fn pi_j4_t03_an_item_put_down_at_the_port_lies_in_the_port_module() {
    use common::cabin::{self, ItemSeed};

    let (mut kernel, zero) = cabin::kernel_with_items_and_port(&[ItemSeed {
        id: 501,
        owner: cabin::CAPTAIN,
        location: ItemLocation::Carried(cabin::CAPTAIN),
        quantity: 1,
    }]);
    let presence = |kernel: &mut Kernel, tick: u64, present: bool| {
        kernel
            .submit_intent(
                tick,
                &Intent {
                    intent_id: format!("presence-{tick}"),
                    character: cabin::CAPTAIN,
                    session_character: cabin::CAPTAIN,
                    body: IntentBody::StationPresence {
                        module: 1,
                        x_mm: 500,
                        y_mm: 500,
                        armed: false,
                        present,
                    },
                },
            )
            .expect("presence reported");
    };
    let port_floor = ItemLocation::StationFloor {
        station: cabin::BASE,
        module: 1,
    };
    presence(&mut kernel, 1, true);
    assert_eq!(kernel.floor_of(cabin::CAPTAIN), Some(port_floor.clone()));
    kernel
        .submit_intent(2, &transfer(501, port_floor.clone(), "drop-at-port"))
        .expect("item put down in the port module");
    let lying = kernel
        .personal_items()
        .instance(ItemId(501))
        .unwrap()
        .clone();
    assert_eq!(lying.location, port_floor);
    assert_eq!(kernel.floor_items(cabin::CAPTAIN), vec![lying]);

    presence(&mut kernel, 3, false);
    assert!(kernel.floor_items(cabin::CAPTAIN).is_empty());
    assert_eq!(
        kernel
            .submit_intent(
                4,
                &transfer(
                    501,
                    ItemLocation::Carried(cabin::CAPTAIN),
                    "take-from-vessel"
                )
            )
            .unwrap_err()
            .reason(),
        "personal_item.not_reachable"
    );

    presence(&mut kernel, 5, true);
    kernel
        .submit_intent(
            6,
            &transfer(501, ItemLocation::Carried(cabin::CAPTAIN), "take-at-port"),
        )
        .expect("item taken back in the port module");
    assert_eq!(
        kernel
            .personal_items()
            .instance(ItemId(501))
            .unwrap()
            .location,
        ItemLocation::Carried(cabin::CAPTAIN)
    );

    let log = kernel.fact_log().clone();
    let head = kernel.fact_log().head();
    let restored = Kernel::restore(&zero, log, head).expect("replayed world");
    assert_eq!(restored.personal_items(), kernel.personal_items());
}

/// Giving hands the item to a character in the same room; ownership follows only when the giver
/// owned it, so an errand parcel keeps its requester as owner.
#[test]
fn pi_j4_t02_giving_moves_the_item_and_ownership_only_from_its_owner() {
    use common::cabin::{self, ItemSeed};

    let mut kernel = cabin::kernel_with_items(&[
        ItemSeed {
            id: 600,
            owner: cabin::CAPTAIN,
            location: ItemLocation::Carried(cabin::CAPTAIN),
            quantity: 1,
        },
        ItemSeed {
            id: 601,
            owner: cabin::ASHORE,
            location: ItemLocation::Carried(cabin::CAPTAIN),
            quantity: 1,
        },
    ]);
    let to_npc = ItemLocation::Carried(cabin::NPC);
    assert_eq!(
        kernel
            .submit_intent(1, &transfer(600, to_npc.clone(), "give-far"))
            .unwrap_err()
            .reason(),
        "personal_item.receiver_unavailable"
    );

    captain_to(&mut kernel, 2, "helm");
    kernel
        .submit_intent(3, &transfer(600, to_npc.clone(), "give-own"))
        .expect("own item given");
    kernel
        .submit_intent(3, &transfer(601, to_npc.clone(), "give-errand"))
        .expect("errand item handed over");
    let own = kernel.personal_items().instance(ItemId(600)).unwrap();
    assert_eq!(
        (own.location.clone(), own.owner),
        (to_npc.clone(), cabin::NPC)
    );
    let errand = kernel.personal_items().instance(ItemId(601)).unwrap();
    assert_eq!(
        (errand.location.clone(), errand.owner),
        (to_npc, cabin::ASHORE)
    );

    assert_eq!(
        kernel
            .submit_intent(
                4,
                &transfer(600, ItemLocation::Carried(cabin::CAPTAIN), "take-back")
            )
            .unwrap_err()
            .reason(),
        "personal_item.not_reachable"
    );
}
