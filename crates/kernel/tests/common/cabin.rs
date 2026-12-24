use kernel::{
    DaySegment, DeckDoor, DeckPiece, DeckPlan, EntityId, FactPayload, Intent, IntentBody, ItemId,
    ItemLocation, ItemTypeId, Kernel, Owner, SegmentPart, Workplace,
};

use super::{definitions, reason, systems, vessel_class};

pub const BASE: EntityId = EntityId(1);
pub const VESSEL_PLACE: EntityId = EntityId(2);
pub const CAPTAIN: EntityId = EntityId(3);
pub const NPC: EntityId = EntityId(4);
pub const VESSEL: EntityId = EntityId(5);
pub const ORGANIZATION: EntityId = EntityId(6);
/// A character ashore, owner of errand items.
pub const ASHORE: EntityId = EntityId(7);
pub const ITEM_TYPE: ItemTypeId = ItemTypeId(1);

#[derive(Clone, Debug)]
pub struct ItemSeed {
    pub id: u64,
    pub owner: EntityId,
    pub location: ItemLocation,
    pub quantity: u64,
}

pub fn plan() -> DeckPlan {
    let piece = |piece: &str, kind: &str, private_to_captain| DeckPiece {
        piece: piece.into(),
        kind: kind.into(),
        rect: [0, 0, 10, 10],
        category: None,
        private_to_captain,
    };
    DeckPlan {
        hull: [40, 20],
        pieces: vec![
            piece("hall", "hall", false),
            piece("helm", "helm", false),
            piece("workshop", "workshop", false),
            piece("cabin_2", "quarters", true),
        ],
        doors: vec![
            DeckDoor {
                between: ["hall".into(), "helm".into()],
                rect: [0, 0, 1, 1],
                cost_mm: 1000,
            },
            DeckDoor {
                between: ["hall".into(), "workshop".into()],
                rect: [0, 0, 1, 1],
                cost_mm: 1000,
            },
            DeckDoor {
                between: ["hall".into(), "cabin_2".into()],
                rect: [0, 0, 1, 1],
                cost_mm: 1000,
            },
        ],
        exterior_doors: Vec::new(),
    }
}

pub fn kernel_with_items(items: &[ItemSeed]) -> Kernel {
    kernel_with_items_and_snapshot(items).0
}

pub fn kernel_with_items_and_snapshot(items: &[ItemSeed]) -> (Kernel, kernel::KernelSnapshot) {
    kernel_with_items_and_type_and_snapshot(items, false)
}

pub fn kernel_with_items_and_type_and_snapshot(
    items: &[ItemSeed],
    equipable: bool,
) -> (Kernel, kernel::KernelSnapshot) {
    kernel_with_items_at_port(items, equipable, Vec::new(), Some((20, 8)), None)
}

/// The cabin world with the given limits of the hands and of the locker, or none.
pub fn kernel_with_items_and_limits(items: &[ItemSeed], limits: Option<(u32, u32)>) -> Kernel {
    kernel_with_items_at_port(items, false, Vec::new(), limits, None).0
}

/// The cabin world whose mooring station `BASE` has a one-module port plan, for what happens on
/// its floor.
pub fn kernel_with_items_and_port(items: &[ItemSeed]) -> (Kernel, kernel::KernelSnapshot) {
    let layout = r#"{"public_hall":1,"modules":[{"id":1,"rect":[0,0,10000,10000]}]}"#;
    kernel_with_items_at_port(
        items,
        false,
        vec![(BASE, "test-layout".into(), layout.into())],
        Some((20, 8)),
        None,
    )
}

/// The cabin world whose characters have three hit points, and whose played character gets
/// hungry and tired.
pub fn kernel_with_needs(needs: kernel::NeedsPolicy) -> Kernel {
    kernel_with_items_at_port(&[], false, Vec::new(), None, Some(needs)).0
}

fn kernel_with_items_at_port(
    items: &[ItemSeed],
    equipable: bool,
    layouts: Vec<(EntityId, String, String)>,
    limits: Option<(u32, u32)>,
    needs: Option<kernel::NeedsPolicy>,
) -> (Kernel, kernel::KernelSnapshot) {
    let mut facts = definitions();
    let (_, categories) = vessel_class();
    let (slots, module_places, dockable) = definitions()
        .into_iter()
        .find_map(|fact| match fact {
            FactPayload::VesselClassDefined {
                slots,
                module_places,
                dockable,
                ..
            } => Some((slots, module_places, dockable)),
            _ => None,
        })
        .expect("a vessel class");
    facts.push(FactPayload::VesselClassDefined {
        vessel_class: "cabin_test_class".into(),
        designation: "test.vessel".into(),
        categories,
        slots,
        module_places,
        plan: plan(),
        dockable,
        reason: reason(),
    });
    if !items.is_empty() {
        facts.push(FactPayload::PersonalItemTypeDefined {
            item_type: ITEM_TYPE,
            equipable,
        });
    }
    facts.extend(
        limits.map(|(carried, locker)| FactPayload::PersonalItemLimitsDefined { carried, locker }),
    );
    facts.push(FactPayload::PresenceConventionDefined {
        starting_genre: "hall".into(),
        crew_only_genres: vec!["helm".into()],
        reason: reason(),
    });
    facts.push(FactPayload::CrewRoutineDefined {
        segments: vec![
            DaySegment {
                activity: "watch".into(),
                minutes: None,
                part: Some(SegmentPart::Watch),
                genre: Some("helm".into()),
            },
            DaySegment {
                activity: "rest".into(),
                minutes: None,
                part: Some(SegmentPart::Rest),
                genre: Some("hall".into()),
            },
        ],
        workplaces: vec![Workplace {
            profession: "worker".into(),
            rooms: vec!["workshop".into()],
        }],
        watch_cap_minutes: 420,
        fallback_genre: "helm".into(),
        relief_wait_minutes: 60,
        ship_time_offset_minutes: 0,
        ordered_work_minutes: 120,
        pause_minutes: 30,
        pause_genre: "hall".into(),
        commanding_professions: vec!["commander".into()],
        no_order_activities: vec!["rest".into()],
        breaks: Vec::new(),
        break_every_minutes: 120,
        break_activities: Vec::new(),
        reason: reason(),
    });
    let mut kernel = Kernel::from_genesis("r1", facts).expect("test kernel initialized");
    let place = |id| FactPayload::PlaceCreationCompleted {
        place: id,
        enclosing_place: None,
        name: Some(format!("Place {}", id.0)),
        docks: None,
        reason: reason(),
    };
    let character = |id, place| FactPayload::CharacterCreationCompleted {
        character: id,
        name: format!("Character {}", id.0),
        place,
        reason: reason(),
    };
    let mut next = 99;
    let object_systems = systems(|| {
        next += 1;
        EntityId(next)
    });
    let mut objects = vec![
        place(BASE),
        place(VESSEL_PLACE),
        character(CAPTAIN, VESSEL_PLACE),
        character(NPC, VESSEL_PLACE),
        character(ASHORE, BASE),
        FactPayload::OrganizationDeclared {
            organization: ORGANIZATION,
            name: "Test crew".into(),
            organization_type: "test".into(),
        },
        FactPayload::VesselRegistrationCompleted {
            vessel: VESSEL,
            owner: Owner::Character(CAPTAIN),
            vessel_class: "cabin_test_class".into(),
            place: VESSEL_PLACE,
            moored_at: BASE,
            permanent_identity: "CABIN-TEST".into(),
            name: "Cabin test".into(),
            flag: "test".into(),
            systems: object_systems,
            categories: vessel_class().1,
            modules: Vec::new(),
            reason: reason(),
            dock: None,
        },
        FactPayload::CharacterInitialAffiliationAssigned {
            character: CAPTAIN,
            organization: ORGANIZATION,
            profession: "commander".into(),
            reason: reason(),
        },
        FactPayload::CharacterInitialAffiliationAssigned {
            character: NPC,
            organization: ORGANIZATION,
            profession: "worker".into(),
            reason: reason(),
        },
        FactPayload::VesselCrewMemberAssigned {
            vessel: VESSEL,
            character: CAPTAIN,
            role: Some("captain".into()),
            reason: reason(),
        },
        FactPayload::VesselCrewMemberAssigned {
            vessel: VESSEL,
            character: NPC,
            role: None,
            reason: reason(),
        },
        FactPayload::CharacterControlAssigned {
            character: CAPTAIN,
            account: "captain".into(),
            reason: reason(),
        },
    ];
    objects.extend(
        items
            .iter()
            .map(|item| FactPayload::PersonalItemInstanceDeclared {
                item: ItemId(item.id),
                item_type: ITEM_TYPE,
                owner: item.owner,
                location: item.location.clone(),
                quantity: item.quantity,
            }),
    );
    let snapshot = kernel
        .import_zero_state_with_layouts(
            objects,
            kernel::Policies {
                crew_max_hp: needs.and(std::num::NonZeroU32::new(3)),
                needs,
                ..Default::default()
            },
            layouts,
        )
        .expect("test zero state imported");
    (kernel, snapshot)
}

pub fn captain_move_to_cabin(
    kernel: &mut Kernel,
    tick: u64,
) -> Result<(), kernel::IntentRejection> {
    kernel
        .submit_intent(
            tick,
            &Intent {
                intent_id: format!("captain-enter-{tick}"),
                character: CAPTAIN,
                session_character: CAPTAIN,
                body: IntentBody::RoomMove {
                    room: "cabin_2".into(),
                },
            },
        )
        .map(|_| ())
}
