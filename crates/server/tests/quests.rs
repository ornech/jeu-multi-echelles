//! The personal parcel quest through the server (`specs/noyau/quete-du-colis-personnel.md`,
//! QC-R6, QC-R7, QC-R9, section 4), on the starting world: the message `aboard` lists the
//! request of the public hall the character stands in, and `quest.accept` names it by its handle.

mod common;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::crews::world;
use common::{ACCOUNT, Probe, open, send, world_rig_timed};
use kernel::{EntityId, Intent, Kernel, QuestReward};
use protocol::message::{IntentBody, Outcome, ServerMessage, Signed, SubmitBody};
use server::advance::period_ms;

/// The starting world advanced until a request opens at the station of the controlled
/// character's vessel, the character standing in its public hall; with the tick reached.
fn hall_with_request() -> (Kernel, EntityId, u64) {
    let mut kernel = world().kernel.clone();
    let (character, _) = common::crews::crews().players[0];
    let vessel = kernel.vessel_view(character).unwrap().vessel;
    let station = kernel.moored_at(vessel).expect("the vessel is moored");
    let period = kernel
        .quests()
        .templates()
        .next()
        .expect("the catalogue holds a quest template")
        .period_ticks;
    let tick = (1..=120)
        .map(|n| n * period)
        .find(|&tick| {
            kernel.advance_to(tick).expect("the world advances");
            kernel
                .quests()
                .requests()
                .any(|(_, request)| request.station == station)
        })
        .expect("a request opens at the station");
    let module = kernel.port_public_hall(station);
    kernel
        .submit_intent(
            tick + 1,
            &Intent {
                intent_id: "quest-hall".into(),
                character,
                session_character: character,
                body: kernel::IntentBody::StationPresence {
                    module,
                    x_mm: 1000,
                    y_mm: 1000,
                    armed: false,
                    present: true,
                },
            },
        )
        .expect("the character enters the public hall");
    assert!(kernel.in_station_port(character, station));
    (kernel, character, tick + 1)
}

fn quest(kind: &str, request: u64, handle: u64) -> Signed {
    Signed::IntentSubmit(SubmitBody {
        request,
        intent_id: format!("quest-{request}"),
        intent: IntentBody {
            kind: kind.into(),
            type_version: 1,
            payload: serde_json::json!({ "quest": handle }),
        },
    })
}

#[test]
fn the_hall_request_is_perceived_and_accepted_by_its_handle() {
    let (kernel, character, tick) = hall_with_request();
    let probe = Probe {
        kernel: Arc::new(Mutex::new(kernel)),
        calls: Arc::default(),
        control: Arc::new(Mutex::new(Some(HashMap::from([(
            ACCOUNT.to_string(),
            character.0,
        )])))),
        pause: Duration::ZERO,
    };
    let rig = world_rig_timed(probe.clone(), world().time);
    rig.clock.advance(period_ms(world().time) * (tick + 1));
    let mut client = open(&rig.server, 1);
    let ServerMessage::Aboard { quests, .. } = client.conn.aboard(tick + 1).expect("a message")
    else {
        panic!("an aboard message");
    };
    let offered: Vec<_> = quests.iter().filter(|q| q.stage == "offered").collect();
    assert!(!offered.is_empty(), "the hall request is perceived");
    let first = offered[0];
    assert_eq!(first.handle, 1);
    assert!(first.here && first.due.is_none());
    for offer in &offered {
        assert!(!offer.requester.is_empty() && !offer.requester_station.is_empty());
        assert!(offer.delay_ms > 0);
        // A request is for an item to find or for a parcel to carry to someone.
        // The requester itself awaits the item.
        if offer.item.is_some() {
            assert_eq!(offer.recipient_station, offer.requester_station);
        }
        assert!(!offer.recipient.is_empty() && !offer.recipient_station.is_empty());
        // The reward is announced: an item or a sum.
        assert_ne!(offer.reward.is_some(), offer.reward_credits.is_some());
    }
    assert!(first.text.ends_with(".offered"), "{}", first.text);

    let unknown = send(&mut client, &quest("quest.accept", 1, 99));
    assert!(matches!(unknown.send, Some(ServerMessage::Refusal { .. })));
    let accepted = send(&mut client, &quest("quest.accept", 2, 1));
    assert_eq!(
        accepted.send,
        Some(ServerMessage::IntentResult {
            request: 2,
            outcome: Outcome::Accepted,
            reason: None,
        })
    );
    let ServerMessage::Aboard { quests, .. } = client.conn.aboard(tick + 2).expect("a message")
    else {
        panic!("an aboard message");
    };
    let mine: Vec<_> = quests.iter().filter(|q| q.stage == "accepted").collect();
    assert_eq!(mine.len(), 1, "the accepted quest is listed");
    assert!(mine[0].due.is_some());
    assert_eq!(mine[0].recipient, first.recipient);
}

// A sum promised is paid by the station of the requester: each station that makes requests has the
// account to pay it.
#[test]
fn every_requesting_station_can_pay_the_sums_it_promises() {
    let mut kernel = world().kernel.clone();
    let period = kernel
        .quests()
        .templates()
        .map(|template| template.period_ticks)
        .max()
        .expect("the catalogue holds quest templates");
    kernel.advance_to(period).expect("the world advances");
    let mut sums = 0;
    for (id, request) in kernel.quests().requests() {
        if matches!(kernel.quest_reward(id), Some(QuestReward::Sum(_))) {
            sums += 1;
            assert!(kernel.credit_balance(request.station).is_some());
        }
    }
    assert!(sums > 0, "some requests promise a sum");
}
