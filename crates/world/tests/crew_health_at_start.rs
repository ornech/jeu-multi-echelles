#[path = "common/crewed.rs"]
mod crewed;

use std::path::{Path, PathBuf};

use kernel::{Intent, IntentBody, ItemLocation, RoomOf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn two_pistol_hits_kill_one_crew_member_and_later_hits_are_refused() {
    let loaded =
        world::starting::load_files(&root(), &crewed::sources(&root())).expect("starting world");
    let mut kernel = loaded.kernel;
    let character = kernel
        .controlled_character(&loaded.accounts[0])
        .expect("player");
    let player_room = kernel.room_of(character);
    let mut members = kernel.vessel_view(character).expect("vessel").crew;
    members.sort_by_key(|member| member.id);
    let (index, target) = members
        .iter()
        .enumerate()
        .find(|(_, member)| member.id != character && kernel.room_of(member.id) == player_room)
        .map(|(index, member)| (index, member.id))
        .expect("another crew member in the room");
    assert!(matches!(player_room, RoomOf::InRoom { .. }));
    assert_eq!(kernel.crew_hp(target), Some(3));
    // The starting pistol removes 2 points: 3, then 1, then dead (CO-T01).
    for (tick, hp) in [(1, 1), (2, 0)] {
        kernel
            .submit_intent(
                tick,
                &Intent {
                    intent_id: format!("crew-hit-{tick}"),
                    character,
                    session_character: character,
                    body: IntentBody::ProjectileHit {
                        member: index as u64 + 1,
                    },
                },
            )
            .expect("hit");
        assert_eq!(kernel.crew_hp(target), Some(hp));
    }
    assert_eq!(kernel.crew_dead_at(target), Some(2));
    assert_eq!(kernel.room_of(target), player_room);
    let before = kernel.fact_log().len();
    let rejected = kernel
        .submit_intent(
            3,
            &Intent {
                intent_id: "crew-hit-3".into(),
                character,
                session_character: character,
                body: IntentBody::ProjectileHit {
                    member: index as u64 + 1,
                },
            },
        )
        .expect_err("dead target");
    assert_eq!(rejected.reason(), "projectile.target_dead");
    assert_eq!(kernel.fact_log().len(), before);
}

#[test]
fn dead_crews_uniform_can_be_taken_once_and_worn_after_reconnection_state() {
    let loaded =
        world::starting::load_files(&root(), &crewed::sources(&root())).expect("starting world");
    let mut kernel = loaded.kernel;
    let character = kernel
        .controlled_character(&loaded.accounts[0])
        .expect("player");
    let room = kernel.room_of(character);
    let mut members = kernel.vessel_view(character).expect("vessel").crew;
    members.sort_by_key(|member| member.id);
    let (index, victim) = members
        .iter()
        .enumerate()
        .find(|(_, member)| member.id != character && kernel.room_of(member.id) == room)
        .map(|(index, member)| (index, member.id))
        .expect("member in room");
    let member = index as u64 + 1;
    let victim_uniform = kernel.initial_affiliation_of(victim).expect("faction").0;
    let intent = |tick: u64, body| Intent {
        intent_id: format!("uniform-{tick}"),
        character,
        session_character: character,
        body,
    };
    for tick in 1..=2 {
        kernel
            .submit_intent(tick, &intent(tick, IntentBody::ProjectileHit { member }))
            .expect("hit");
    }
    assert!(kernel.uniform_available(victim));
    let take = IntentBody::PersonalItemTransfer {
        item: kernel.crew_uniform_item(character, member).expect("corpse"),
        destination: ItemLocation::Carried(character),
    };
    kernel
        .submit_intent(3, &intent(4, take.clone()))
        .expect("take");
    assert!(!kernel.uniform_available(victim));
    assert!(
        kernel
            .uniform_inventory(character)
            .contains(&victim_uniform)
    );
    let before = kernel.fact_log().len();
    let refused = kernel
        .submit_intent(3, &intent(5, take.clone()))
        .expect_err("taken once");
    assert_eq!(refused.reason(), "personal_item.invalid_destination");
    assert_eq!(kernel.fact_log().len(), before);
    let civilian = kernel.uniform_choice(character, 0).expect("civilian");
    kernel
        .submit_intent(
            3,
            &intent(6, IntentBody::PersonalItemEquip { item: civilian }),
        )
        .expect("civilian clothes");
    assert_eq!(kernel.worn_uniform(character), None);
    let number = kernel
        .uniform_inventory(character)
        .iter()
        .position(|id| *id == victim_uniform)
        .expect("owned") as u64
        + 1;
    let stolen = kernel.uniform_choice(character, number).expect("uniform");
    kernel
        .submit_intent(
            3,
            &intent(7, IntentBody::PersonalItemEquip { item: stolen }),
        )
        .expect("stolen uniform");
    assert_eq!(kernel.worn_uniform(character), Some(victim_uniform));
}
