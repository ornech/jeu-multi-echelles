//! CO-T02 to CO-T05: capabilities of personal items
//! (`specs/noyau/capacites-des-objets.md`).

mod common;

use std::collections::BTreeSet;

use common::cabin::{CAPTAIN, ITEM_TYPE, ItemSeed, NPC, kernel_with_items_and_type_and_snapshot};
use kernel::{
    FactPayload, Intent, IntentBody, IntentRejection, ItemCapability, ItemLocation, Kernel,
};

fn kernel_with(location: ItemLocation) -> Kernel {
    kernel_with_items_and_type_and_snapshot(
        &[ItemSeed {
            id: 900,
            owner: CAPTAIN,
            location,
            quantity: 1,
        }],
        false,
    )
    .0
}

fn define(kernel: &mut Kernel, tick: u64, capability: ItemCapability) {
    kernel
        .record_world_fact(
            tick,
            FactPayload::PersonalItemCapabilityDefined {
                item_type: ITEM_TYPE,
                capability,
            },
        )
        .expect("capability defined");
}

fn shoot(kernel: &mut Kernel, tick: u64) -> Result<(), IntentRejection> {
    kernel
        .submit_intent(
            tick,
            &Intent {
                intent_id: format!("shot-{tick}"),
                character: CAPTAIN,
                session_character: CAPTAIN,
                body: IntentBody::ProjectileHit { member: 2 },
            },
        )
        .map(|_| ())
}

#[test]
fn co_t02_an_unarmed_shooter_is_refused_without_fact() {
    let mut kernel = kernel_with(ItemLocation::Carried(CAPTAIN));
    let before = kernel.fact_log().len();
    assert_eq!(
        shoot(&mut kernel, 2),
        Err(IntentRejection::Projectile("projectile.no_weapon"))
    );
    assert_eq!(kernel.fact_log().len(), before);
}

#[test]
fn co_t03_a_weapon_in_the_locker_does_not_shoot() {
    let mut kernel = kernel_with(ItemLocation::Locker(CAPTAIN));
    define(&mut kernel, 1, ItemCapability::Shoot { damage: 2 });
    assert_eq!(kernel.personal_items().shot_damage(CAPTAIN), None);
    assert!(kernel.personal_items().carried_actions(CAPTAIN).is_empty());
    let before = kernel.fact_log().len();
    assert_eq!(
        shoot(&mut kernel, 2),
        Err(IntentRejection::Projectile("projectile.no_weapon"))
    );
    assert_eq!(kernel.fact_log().len(), before);
}

#[test]
fn co_t04_a_carried_card_opens_its_service_only() {
    let mut kernel = kernel_with(ItemLocation::Carried(CAPTAIN));
    define(
        &mut kernel,
        1,
        ItemCapability::Open {
            services: vec!["securite".into()],
        },
    );
    assert_eq!(
        kernel.personal_items().openable_services(CAPTAIN),
        BTreeSet::from(["securite".to_owned()])
    );
    assert!(kernel.personal_items().openable_services(NPC).is_empty());
}

#[test]
fn co_t05_a_capability_defined_during_play_applies_at_once() {
    let mut kernel = kernel_with(ItemLocation::Carried(CAPTAIN));
    assert_eq!(kernel.personal_items().shot_damage(CAPTAIN), None);
    define(&mut kernel, 5, ItemCapability::Shoot { damage: 3 });
    assert_eq!(kernel.personal_items().shot_damage(CAPTAIN), Some(3));
}

/// An action is offered only for an item that can be taken in hand: a carried one.
#[test]
fn a_carried_weapon_offers_the_shoot_action_in_hand() {
    let mut kernel = kernel_with(ItemLocation::Carried(CAPTAIN));
    assert!(kernel.personal_items().carried_actions(CAPTAIN).is_empty());
    define(&mut kernel, 1, ItemCapability::Shoot { damage: 2 });
    assert_eq!(
        kernel.personal_items().carried_actions(CAPTAIN),
        vec![(kernel::ItemId(900), vec!["shoot"])]
    );
    assert!(kernel.personal_items().carried_actions(NPC).is_empty());
}
