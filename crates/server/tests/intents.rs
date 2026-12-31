//! S2 (intents and queries): S4, S6, S7, S8, S10, S11 a-h and the translation to the kernel.
//! The world is the reference world loaded from `data/`; the clock is moved by hand.

mod common;

use std::sync::{Arc, Barrier};
use std::time::Duration;

use common::*;
use kernel::{EntityId, FactPayload};
use protocol::message::{
    Author, Frame, IntentBody, Outcome, ServerMessage, Signed, SubmitBody, ViewContent, reason,
};
use protocol::signing::sign;
use serde_json::{Value, json};
use server::connection::Reply;

fn accepted(request: u64) -> Option<ServerMessage> {
    Some(ServerMessage::IntentResult {
        request,
        outcome: Outcome::Accepted,
        reason: None,
    })
}

fn rejected(request: u64, why: &str) -> Option<ServerMessage> {
    Some(ServerMessage::IntentResult {
        request,
        outcome: Outcome::Rejected,
        reason: Some(why.to_owned()),
    })
}

fn refusal(request: u64, why: &str) -> Option<ServerMessage> {
    Some(ServerMessage::Refusal {
        request: Some(request),
        reason: why.to_owned(),
    })
}

fn entries(reply: &Reply) -> Vec<protocol::message::Entry> {
    match &reply.send {
        Some(ServerMessage::View {
            content: ViewContent::Logbook { entries },
            ..
        }) => entries.clone(),
        other => panic!("not a logbook view: {other:?}"),
    }
}

// ---- Translation: intent and queries ----

#[test]
fn an_accepted_intent_writes_one_entry_whose_author_is_the_character_of_the_account() {
    let r = world_rig();
    let mut c = open(&r.server, 1);
    let before = r.probe.fact_count();
    let reply = submit(&mut c, 7, "a1", departure("B1"));
    assert_eq!(reply.send, accepted(7));
    assert_eq!(r.probe.fact_count(), before + 1);
    let e = entries(&logbook(&mut c, 8, None));
    assert_eq!(e.len(), 1);
    match &e[0].author {
        Author::Character(a) => assert_eq!((a.character, a.name.as_str()), (ALMA, "Alma")),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_rejected_intent_answers_with_the_kernel_reason_and_writes_nothing() {
    let r = world_rig();
    let mut c = open(&r.server, 1);
    let before = r.probe.fact_count();
    let mut payload = departure("B1");
    payload["category"] = json!("no_such_category");
    let reply = submit(&mut c, 3, "a1", payload);
    assert_eq!(reply.send, rejected(3, "logbook.unknown_category"));
    assert_eq!(
        r.probe.fact_count(),
        before,
        "S11 e: a refusal is not recorded"
    );
}

#[test]
fn the_position_query_answers_with_a_view() {
    let r = world_rig();
    let mut c = open(&r.server, 1);
    let reply = position(&mut c, 4);
    assert_eq!(
        reply.send,
        Some(ServerMessage::View {
            request: 4,
            content: ViewContent::Position {
                place: AUBE_PLACE,
                name: "Aube".to_string()
            }
        })
    );
    assert!(!reply.close);
}

/// VV-T06 (`specs/noyau/vue-du-vaisseau.md`): the vessel query answers with the sheet of the
/// vessel whose place is the character's place, its screens and its deck plan, and writes nothing.
#[test]
fn the_vessel_query_answers_with_the_sheet_of_the_vessel_aboard() {
    let r = world_rig();
    let mut c = open(&r.server, 1);
    let before = r.probe.fact_count();
    let reply = vessel(&mut c, 4);
    assert_eq!(r.probe.fact_count(), before);
    let Some(ServerMessage::View {
        request: 4,
        content:
            ViewContent::Vessel {
                vessel: aboard,
                name,
                vessel_class,
                module_places,
                screens,
                plan,
                ..
            },
    }) = reply.send
    else {
        panic!("not a vessel view");
    };
    assert_eq!(
        (aboard, name.as_str(), vessel_class.as_str(), module_places),
        (5, "Aube", "light_freighter", 4)
    );
    let where_of = |screen: &str| {
        screens
            .iter()
            .find(|s| s.screen == screen)
            .map(|s| s.r#where.as_str())
    };
    assert_eq!(where_of("navigation"), Some("bridge"));
    assert_eq!(where_of("cargo"), Some("hold"));
    assert_eq!(plan.pieces.len(), 15);
}

/// VV-T06: the refusal of the kernel travels as its reason.
#[test]
fn the_vessel_query_refuses_a_character_not_aboard() {
    const GABRIEL: u64 = 4;
    let r = world_rig();
    *r.probe.control.lock().unwrap() = Some([(ACCOUNT.to_owned(), GABRIEL)].into());
    let mut c = open(&r.server, 1);
    assert_eq!(vessel(&mut c, 6).send, refusal(6, "vessel.not_aboard"));
}

#[test]
fn the_logbook_query_is_a_view_and_writes_nothing() {
    let r = world_rig();
    let mut c = open(&r.server, 1);
    submit(&mut c, 1, "a1", departure("B1"));
    let before = r.probe.fact_count();
    let named = logbook(&mut c, 2, Some(LOGBOOK));
    let unnamed = logbook(&mut c, 3, None);
    assert_eq!(entries(&named), entries(&unnamed));
    assert_eq!(entries(&named).len(), 1);
    assert_eq!(r.probe.fact_count(), before);
}

#[test]
fn a_query_refusal_carries_its_reason_only_and_keeps_the_connection() {
    let r = world_rig();
    let mut c = open(&r.server, 1);
    let reply = logbook(&mut c, 9, Some(999));
    assert_eq!(reply.send, refusal(9, "logbook.reader_not_rights_holder"));
    assert!(!reply.close);
}

#[test]
fn a_nonexistent_logbook_has_no_reason_of_its_own() {
    // M21: the refusal for a logbook that does not exist is the one for a foreign logbook.
    let r = world_rig();
    let mut c = open(&r.server, 1);
    let a = logbook(&mut c, 1, Some(999)).send;
    let b = logbook(&mut c, 1, Some(LOGBOOK + 1000)).send;
    assert_eq!(a, b);
}

// ---- S4: the character is the account's ----

#[test]
fn a_character_field_in_the_message_body_is_malformed() {
    let r = world_rig();
    let mut c = open(&r.server, 1);
    let msg = submit_body(1, "a1", departure("B1"));
    let before = r.probe.fact_count();
    let mut frame: Frame = serde_json::from_str(&c.next(&msg)).unwrap();
    frame.body["character"] = json!(4);
    let reply = c.conn.receive(&serde_json::to_string(&frame).unwrap());
    assert_eq!(reason_of(&reply), Some(reason::MALFORMED));
    assert_eq!(r.probe.fact_count(), before);
    assert!(!r.probe.calls().contains(&"submit_intent"));
}

#[test]
fn a_character_field_in_the_payload_is_malformed() {
    let r = world_rig();
    let mut c = open(&r.server, 1);
    let mut payload = departure("B1");
    payload["character"] = json!(4);
    let reply = submit(&mut c, 1, "a1", payload);
    assert_eq!(reply.send, refusal(1, reason::MALFORMED));
    assert!(!r.probe.calls().contains(&"submit_intent"));
}

#[test]
fn a_projectile_hit_report_uses_the_session_character_and_refuses_ashore() {
    let r = world_rig();
    let mut c = open(&r.server, 1);
    let before = r.probe.fact_count();
    let report = |request, id: &str, payload| {
        Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: id.into(),
            intent: IntentBody {
                kind: "character.projectile.hit.report".into(),
                type_version: 1,
                payload,
            },
        })
    };
    assert_eq!(
        send(&mut c, &report(1, "hit-1", json!({"member": 999}))).send,
        rejected(1, "projectile.not_aboard")
    );
    assert_eq!(r.probe.fact_count(), before);
    assert_eq!(
        send(
            &mut c,
            &report(2, "hit-2", json!({"member": 1, "character": 4}))
        )
        .send,
        refusal(2, reason::MALFORMED)
    );
    assert_eq!(r.probe.fact_count(), before);
}

// MM-4: the server refuses what it does not know before the kernel is called.
#[test]
fn an_unknown_intent_type_or_version_or_identifier_is_malformed() {
    let r = world_rig();
    let mut c = open(&r.server, 1);
    for (kind, version, id) in [
        ("logbook.entry.remove", 1, "a1"),
        ("logbook.entry.add", 2, "a1"),
        ("logbook.entry.add", 1, "a b"),
        ("logbook.entry.add", 1, ""),
    ] {
        let msg = Signed::IntentSubmit(SubmitBody {
            request: 1,
            intent_id: id.into(),
            intent: IntentBody {
                kind: kind.into(),
                type_version: version,
                payload: departure("B1"),
            },
        });
        let reply = send(&mut c, &msg);
        assert_eq!(
            reply.send,
            refusal(1, reason::MALFORMED),
            "{kind} {version} {id:?}"
        );
    }
    assert!(!r.probe.calls().contains(&"submit_intent"));
}

// MM-4 (docs/revue-litterature-mondes-massifs.md): the server is the authority; a client cannot
// have a fact recorded by naming a fact type as the kind of its intention.
#[test]
fn an_intent_whose_kind_is_a_fact_type_is_malformed() {
    let r = world_rig();
    let mut c = open(&r.server, 1);
    for kind in ["vessel.departure.occurred", "logbook.entry.recorded"] {
        let msg = Signed::IntentSubmit(SubmitBody {
            request: 1,
            intent_id: "a1".into(),
            intent: IntentBody {
                kind: kind.into(),
                type_version: 1,
                payload: departure("B1"),
            },
        });
        let reply = send(&mut c, &msg);
        assert_eq!(reply.send, refusal(1, reason::MALFORMED), "{kind}");
    }
    assert!(!r.probe.calls().contains(&"submit_intent"));
}

#[test]
fn a_payload_of_the_wrong_shape_is_malformed() {
    let r = world_rig();
    let mut c = open(&r.server, 1);
    for payload in [
        json!({}),
        json!({"logbook": "6", "category": "navigation", "claim": {"type": "x", "params": {}}}),
        json!({"logbook": 6, "category": "navigation", "claim": {"type": "x", "params": {"v": 1.5}}}),
    ] {
        let reply = submit(&mut c, 1, "a1", payload.clone());
        assert_eq!(reply.send, refusal(1, reason::MALFORMED), "{payload}");
    }
}

#[test]
fn an_account_without_a_character_is_refused_when_the_session_opens() {
    let r = world_rig();
    let mut c = Client::hello(&r.server, 3);
    let reply = c.authenticate();
    assert_eq!(reason_of(&reply), Some(reason::NO_CHARACTER));
    assert!(reply.close);
}

// ---- S6: the tick comes from the clock at ratio k ----

#[test]
fn the_tick_is_the_injected_clock_at_ratio_k() {
    // At k = 1, 30 seconds remain in the first minute-long business tick.
    let r = world_rig();
    let mut c = open(&r.server, 1);
    r.clock.advance(30_000);
    submit(&mut c, 1, "a1", departure("B1"));
    // At 62.5 seconds the clock has crossed exactly one business boundary.
    r.clock.advance(32_500);
    submit(&mut c, 2, "a2", departure("B2"));
    let e = entries(&logbook(&mut c, 3, None));
    assert_eq!((e[0].tick, e[1].tick), (0, 1));
}

#[test]
fn the_tick_follows_the_time_parameters_of_the_data() {
    // The same clock readings with k = 48 and a 30 000 ms region tick, written in a data file:
    // 30 000 ms -> 30 000 * 48 / 30 000 = 48; 62 500 ms -> 100. A hard-coded 24 / 60 000 gives
    // 12 and 25, so this test fails on any constant in the code.
    let dir = std::env::temp_dir().join(format!("jeu-temps-{}", std::process::id()));
    let (data, schemas) = (dir.join("data"), dir.join("schemas"));
    std::fs::create_dir_all(&data).unwrap();
    std::fs::create_dir_all(&schemas).unwrap();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::copy(
        root.join("schemas/parametres/temps.schema.json"),
        schemas.join("temps.schema.json"),
    )
    .unwrap();
    std::fs::write(
        data.join("temps.json"),
        r#"{"k": 48, "duree_tick_region_ms": 30000, "statut": "CHOIX FICTIF", "source": "aucune"}"#,
    )
    .unwrap();
    let mut layout = world::Layout::under(&root);
    layout.parameters = data;
    layout.parameter_schemas = schemas;
    let time = server::world_port::WorldTime::from(world::read_time(&layout).unwrap());
    std::fs::remove_dir_all(&dir).unwrap();

    let r = world_rig_timed(Probe::load(), time);
    let mut c = open(&r.server, 1);
    r.clock.advance(30_000);
    submit(&mut c, 1, "a1", departure("B1"));
    r.clock.advance(32_500);
    submit(&mut c, 2, "a2", departure("B2"));
    let e = entries(&logbook(&mut c, 3, None));
    assert_eq!((e[0].tick, e[1].tick), (48, 100));
}

// ---- S7: views carry no fact identifier and no causality ----

#[test]
fn a_view_has_only_the_fields_of_its_schema() {
    let r = world_rig();
    let mut c = open(&r.server, 1);
    submit(&mut c, 1, "a1", departure("B1"));
    let v: Value = serde_json::to_value(logbook(&mut c, 2, None).send.unwrap()).unwrap();
    let keys = |v: &Value| -> Vec<String> {
        let mut k: Vec<String> = v.as_object().unwrap().keys().cloned().collect();
        k.sort();
        k
    };
    assert_eq!(keys(&v), ["entries", "request", "type", "view"]);
    let entry = &v["entries"][0];
    assert_eq!(
        keys(entry),
        ["author", "category", "content", "index", "tick"]
    );
    let text = v.to_string();
    for forbidden in ["fact", "produced_by", "cause", "emitter", "intent_id"] {
        assert!(!text.contains(forbidden), "{forbidden} in {text}");
    }
    let p: Value = serde_json::to_value(position(&mut c, 3).send.unwrap()).unwrap();
    assert_eq!(keys(&p), ["name", "place", "request", "type", "view"]);
}

// ---- S8: the kernel is never called before the proof is verified ----

#[test]
fn the_kernel_is_not_called_before_the_proof_is_verified() {
    let r = world_rig();
    // Forged proof at the authentication step.
    let mut c = Client::hello(&r.server, 1);
    let mut frame: Frame = serde_json::from_str(&c.auth_frame(c.auth_body())).unwrap();
    frame.proof = sign(
        &key(9),
        1,
        &c.session,
        0,
        &Signed::AuthResponse(c.auth_body()),
    );
    let reply = c.conn.receive(&serde_json::to_string(&frame).unwrap());
    assert_eq!(reason_of(&reply), Some(reason::BAD_PROOF));
    assert_eq!(r.probe.calls(), Vec::<&str>::new());

    // An intent before authentication, then forged and replayed frames once open.
    let mut early = Client::hello(&r.server, 1);
    let frame = early.next(&submit_body(1, "a1", departure("B1")));
    early.conn.receive(&frame);
    assert_eq!(r.probe.calls(), Vec::<&str>::new());

    let mut c = open(&r.server, 1);
    let calls_after_open = r.probe.calls();
    let msg = submit_body(1, "a1", departure("B1"));
    let mut forged: Frame = serde_json::from_str(&c.next(&msg)).unwrap();
    forged.proof = sign(&key(9), 1, &c.session, c.counter, &msg);
    let reply = c.conn.receive(&serde_json::to_string(&forged).unwrap());
    assert_eq!(reason_of(&reply), Some(reason::BAD_PROOF));
    let replay = c.signed_at(0, &msg);
    assert_eq!(
        reason_of(&c.conn.receive(&replay)),
        Some(reason::REPLAYED_COUNTER)
    );
    assert_eq!(r.probe.calls(), calls_after_open);
}

// ---- S10: the account never leaves the server ----

#[test]
fn the_account_identifier_is_in_no_message_sent() {
    let r = world_rig();
    let mut sent: Vec<ServerMessage> = Vec::new();
    let mut c = Client::hello(&r.server, 1);
    let hello = c.conn.receive(&hello_json(
        &[protocol::message::VERSION],
        &["json"],
        &public(1),
    ));
    sent.extend(hello.send); // a second hello is a malformed frame: refusal
    let mut c2 = Client::hello(&r.server, 1);
    sent.extend(c2.authenticate().send);
    let mut payload_bad = departure("B1");
    payload_bad["category"] = json!("no_such_category");
    for reply in [
        submit(&mut c2, 1, "a1", departure("B1")),
        submit(&mut c2, 2, "a1", departure("B2")),
        submit(&mut c2, 3, "a2", payload_bad),
        submit(&mut c2, 4, "a b", departure("B1")),
        position(&mut c2, 5),
        logbook(&mut c2, 6, None),
        logbook(&mut c2, 7, Some(999)),
    ] {
        sent.extend(reply.send);
    }
    let mut orphan = Client::hello(&r.server, 3);
    sent.extend(orphan.authenticate().send);
    assert!(sent.len() >= 9);
    for message in &sent {
        let text = serde_json::to_string(message).unwrap();
        assert!(!text.contains(ACCOUNT), "{text}");
        assert!(!text.contains(&public(2)), "{text}");
    }
}

// ---- S11: intent identifier and idempotence ----

#[test]
fn s11a_the_intent_identifier_is_in_the_signed_object() {
    let r = world_rig();
    let mut c = open(&r.server, 1);
    let signed = submit_body(1, "a1", departure("B1"));
    let other = submit_body(1, "a2", departure("B1"));
    c.counter += 1;
    let proof = sign(&key(1), c.version, &c.session, c.counter, &signed);
    let frame = frame_json(&c.session, c.counter, &other, proof);
    let reply = c.conn.receive(&frame);
    assert_eq!(reason_of(&reply), Some(reason::BAD_PROOF));
}

#[test]
fn s11b_a_resubmission_in_another_session_is_accepted_without_a_second_fact() {
    let r = world_rig();
    let mut first = open(&r.server, 1);
    assert_eq!(
        submit(&mut first, 1, "a1", departure("B1")).send,
        accepted(1)
    );
    let after_first = r.probe.fact_count();
    drop(first);
    let mut second = open(&r.server, 1);
    // The answer carries the request of the current frame, not the first one.
    assert_eq!(
        submit(&mut second, 42, "a1", departure("B1")).send,
        accepted(42)
    );
    assert_eq!(r.probe.fact_count(), after_first);
}

#[test]
fn s11c_the_same_identifier_with_another_content_is_refused_and_the_log_is_unchanged() {
    let r = world_rig();
    let mut c = open(&r.server, 1);
    submit(&mut c, 1, "a1", departure("B1"));
    let after_first = r.probe.fact_count();
    let reply = submit(&mut c, 2, "a1", departure("B2"));
    assert_eq!(reply.send, refusal(2, reason::INTENT_ID_REUSED));
    assert_eq!(r.probe.fact_count(), after_first);
}

#[test]
fn a_personal_uniform_can_be_equipped_queried_and_resubmitted_idempotently() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let starting = server::starting::load_files(&root, &common::crews::crewed::sources(&root))
        .expect("starting world");
    let probe = Probe {
        kernel: Arc::new(std::sync::Mutex::new(starting.kernel)),
        ..Probe::load()
    };
    let r = world_rig_with(probe);
    let mut c = open(&r.server, 1);
    r.clock.advance(60_000);
    let intent = |request, id: &str, kind: &str, payload| {
        Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: id.into(),
            intent: IntentBody {
                kind: kind.into(),
                type_version: 1,
                payload,
            },
        })
    };
    assert_eq!(
        send(
            &mut c,
            &intent(
                1,
                "enter-private-cabin",
                "character.room.move",
                json!({"room": "cabin_2"})
            )
        )
        .send,
        accepted(1)
    );
    let initial_view = send(
        &mut c,
        &Signed::Query(protocol::message::QueryBody::PersonalItems { request: 2 }),
    );
    let Some(ServerMessage::View {
        content: ViewContent::PersonalItems { items, .. },
        ..
    }) = initial_view.send
    else {
        panic!(
            "expected initial personal item projection: {:?}",
            initial_view.send
        );
    };
    let uniform = items
        .iter()
        .find(|entry| entry.equipable)
        .expect("starting uniform is equipable")
        .id;

    let equip = intent(
        3,
        "equip-personal-uniform",
        "personal_item.equip",
        json!({"item": uniform}),
    );
    let before = r.probe.fact_count();
    assert_eq!(send(&mut c, &equip).send, accepted(3));
    assert_eq!(r.probe.fact_count(), before + 1);
    assert_eq!(
        send(
            &mut c,
            &intent(
                4,
                "equip-personal-uniform",
                "personal_item.equip",
                json!({"item": uniform})
            )
        )
        .send,
        accepted(4)
    );
    assert_eq!(r.probe.fact_count(), before + 1);
    assert_eq!(
        send(
            &mut c,
            &intent(
                5,
                "equip-personal-uniform",
                "personal_item.equip",
                json!({"item": 1})
            )
        )
        .send,
        refusal(5, reason::INTENT_ID_REUSED)
    );
    assert_eq!(r.probe.fact_count(), before + 1);

    let view = send(
        &mut c,
        &Signed::Query(protocol::message::QueryBody::PersonalItems { request: 6 }),
    );
    let Some(ServerMessage::View {
        content: ViewContent::PersonalItems {
            equipped, items, ..
        },
        ..
    }) = view.send
    else {
        panic!("expected personal item projection: {:?}", view.send);
    };
    assert_eq!(equipped, Some(uniform));
    assert!(
        items
            .iter()
            .any(|entry| entry.id == uniform && entry.equipable)
    );

    assert_eq!(
        send(
            &mut c,
            &intent(
                7,
                "unequip-personal-uniform",
                "personal_item.equip",
                json!({"item": null})
            )
        )
        .send,
        accepted(7)
    );
    let view = send(
        &mut c,
        &Signed::Query(protocol::message::QueryBody::PersonalItems { request: 8 }),
    );
    assert!(matches!(
        view.send,
        Some(ServerMessage::View {
            content: ViewContent::PersonalItems { equipped: None, .. },
            ..
        })
    ));
}

#[test]
fn s11d_a_resubmission_uses_a_fresh_counter_and_is_still_subject_to_replay() {
    let r = world_rig();
    let mut c = open(&r.server, 1);
    let msg = submit_body(1, "a1", departure("B1"));
    let frame = c.next(&msg);
    assert_eq!(c.conn.receive(&frame).send, accepted(1));
    let count = r.probe.fact_count();
    assert_eq!(
        reason_of(&c.conn.receive(&frame)),
        Some(reason::REPLAYED_COUNTER),
        "the same frame is a replay"
    );
    assert_eq!(
        send(&mut c, &msg).send,
        accepted(1),
        "a new frame, a new counter"
    );
    assert_eq!(r.probe.fact_count(), count);
}

#[test]
fn s11e_a_refusal_is_reexamined_and_accepted_if_the_world_changed() {
    let r = world_rig();
    let mut c = open(&r.server, 1);
    let mut payload = departure("B1");
    payload["category"] = json!("night_watch");
    let count = r.probe.fact_count();
    assert_eq!(
        submit(&mut c, 1, "a1", payload.clone()).send,
        rejected(1, "logbook.unknown_category")
    );
    assert_eq!(r.probe.fact_count(), count);
    // The world changes between the two: the category is defined, like navigation.
    {
        let mut k = r.probe.kernel.lock().unwrap();
        let navigation = k
            .fact_log()
            .iter()
            .find_map(|f| match f.payload() {
                FactPayload::LogbookEntryCategoryDefined {
                    category,
                    claimable,
                    reason,
                    ..
                } if category == "navigation" => Some((claimable.clone(), reason.clone())),
                _ => None,
            })
            .expect("navigation is defined");
        // Same tick as the clock (0): the log refuses a tick that goes back.
        k.record_world_fact(
            0,
            FactPayload::LogbookEntryCategoryDefined {
                category: "night_watch".into(),
                designation: "night_watch".into(),
                claimable: navigation.0,
                reason: navigation.1,
            },
        )
        .expect("defined");
    }
    assert_eq!(submit(&mut c, 2, "a1", payload).send, accepted(2));
}

#[test]
fn s11f_the_prefix_is_the_character_not_the_account() {
    let r = world_rig();
    let mut a = open(&r.server, 1);
    assert_eq!(submit(&mut a, 1, "a1", departure("B1")).send, accepted(1));
    let count = r.probe.fact_count();
    // Control of Alma passes from account A to account B.
    *r.probe.control.lock().unwrap() = Some([(BOB.to_owned(), ALMA)].into());
    let mut b = open(&r.server, 2);
    assert_eq!(submit(&mut b, 5, "a1", departure("B1")).send, accepted(5));
    assert_eq!(
        r.probe.fact_count(),
        count,
        "recognised as the same, not written again"
    );
}

#[test]
fn s11i_another_character_with_the_same_identifier_never_learns_that_it_was_used() {
    // Without the character prefix, Gabriel's "a1" would collide with Alma's and he would
    // receive `intent_id_reused`: an oracle between players. He gets his own result.
    let r = world_rig();
    let mut alma = open(&r.server, 1);
    assert_eq!(
        submit(&mut alma, 1, "a1", departure("B1")).send,
        accepted(1)
    );
    let count = r.probe.fact_count();
    const GABRIEL: u64 = 4;
    *r.probe.control.lock().unwrap() = Some([(BOB.to_owned(), GABRIEL)].into());
    let mut gabriel = open(&r.server, 2);
    let reply = submit(&mut gabriel, 7, "a1", departure("B1"));
    assert_eq!(
        reply.send,
        rejected(7, "logbook.author_not_rights_holder"),
        "his own result, never intent_id_reused"
    );
    assert_eq!(r.probe.fact_count(), count);
}

#[test]
fn s11g_two_sessions_with_the_same_identifier_write_one_entry() {
    let probe = Probe {
        pause: Duration::from_millis(50),
        ..Probe::load()
    };
    let r = world_rig_with(probe);
    let before = r.probe.fact_count();
    let barrier = Arc::new(Barrier::new(2));
    let handles: Vec<_> = (0..2)
        .map(|_| {
            let server = r.server.clone();
            let barrier = barrier.clone();
            std::thread::spawn(move || {
                let mut c = open(&server, 1);
                barrier.wait();
                submit(&mut c, 1, "a1", departure("B1")).send
            })
        })
        .collect();
    for h in handles {
        assert_eq!(h.join().unwrap(), accepted(1));
    }
    assert_eq!(r.probe.fact_count(), before + 1);
}

#[test]
fn s11h_the_server_keeps_no_table_of_intents() {
    // Behaviour: a new server over the same world recognises the identifier from the log.
    let r = world_rig();
    let mut c = open(&r.server, 1);
    submit(&mut c, 1, "a1", departure("B1"));
    let count = r.probe.fact_count();
    let restarted = world_rig_with(r.probe.clone());
    let mut c2 = open(&restarted.server, 1);
    assert_eq!(submit(&mut c2, 2, "a1", departure("B1")).send, accepted(2));
    assert_eq!(r.probe.fact_count(), count);
    // Structure: unrelated route caches may use collections; no table stores intents.
    for file in ["src/connection.rs", "src/service.rs"] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
        let text = std::fs::read_to_string(&path).unwrap();
        for forbidden in [
            "HashMap<Intent",
            "HashSet<Intent",
            "BTreeMap<Intent",
            "BTreeSet<Intent",
            "Vec<Intent",
        ] {
            assert!(!text.contains(forbidden), "{forbidden} in {file}");
        }
    }
}

// Kept for the type: the kernel identifier of the character in the reference world.
#[test]
fn alma_is_entity_3_in_the_reference_world() {
    let r = world_rig();
    assert_eq!(
        r.probe.kernel.lock().unwrap().controlled_character(ACCOUNT),
        Some(EntityId(ALMA))
    );
}

// ---- Startup: the enrollment file is checked against the world (S2, M16) ----

#[test]
fn an_enrolled_account_without_a_character_stops_the_startup() {
    let dir = std::env::temp_dir().join(format!("enrol-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("enrolments.jsonl");
    let line =
        |a: &str, s: u8| format!("{{\"account\":\"{a}\",\"public_key\":\"{}\"}}\n", public(s));
    let probe = Probe::load();
    std::fs::write(&path, format!("{}{}", line(ACCOUNT, 1), line(ORPHAN, 3))).unwrap();
    assert_eq!(
        server::enrollment::load_for_world(&path, &probe).err(),
        Some(server::enrollment::EnrollmentError::UnknownAccount { line: 2 })
    );
    std::fs::write(&path, line(ACCOUNT, 1)).unwrap();
    assert!(server::enrollment::load_for_world(&path, &probe).is_ok());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn losing_the_character_after_the_opening_is_refused_by_reason_only_and_writes_nothing() {
    // Control is checked at each message: the session stays open, the refusal names no account.
    let r = world_rig();
    let mut c = open(&r.server, 1);
    *r.probe.control.lock().unwrap() = Some(std::collections::HashMap::new());
    let before = r.probe.fact_count();
    let reply = submit(&mut c, 1, "a1", departure("B1"));
    assert_eq!(reply.send, refusal(1, reason::NO_CHARACTER));
    assert!(!reply.close);
    assert!(!r.probe.calls().contains(&"submit_intent"));
    assert_eq!(r.probe.fact_count(), before);
}

#[test]
fn s11g_the_world_lock_is_taken_once_per_message() {
    // Structure: two threads cannot show a gap of a few instructions between two lock
    // acquisitions, so the single guard is checked in the source (like S11h).
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/service.rs");
    let text = std::fs::read_to_string(&path).unwrap();
    // The persistence-error mutex is independent of the world. Count the world
    // acquisitions, including across whitespace, rather than every mutex.
    let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    assert_eq!(
        compact.matches(".port.lock()").count(),
        1,
        "one world guard per message"
    );
}

fn without_logbook() -> Value {
    let mut p = departure("B1");
    p.as_object_mut().unwrap().remove("logbook");
    p
}

// An intent without `logbook` goes to the logbook the character holds (same deduction as the read).
#[test]
fn an_intent_without_logbook_goes_to_the_logbook_the_character_holds() {
    let r = world_rig();
    let mut c = open(&r.server, 1);
    let before = r.probe.fact_count();
    assert_eq!(submit(&mut c, 1, "a1", without_logbook()).send, accepted(1));
    assert_eq!(r.probe.fact_count(), before + 1);
    assert_eq!(entries(&logbook(&mut c, 2, Some(LOGBOOK))).len(), 1);
}

// A character who holds no logbook gets the refusal of a foreign logbook: no oracle.
#[test]
fn an_intent_without_logbook_from_a_character_who_holds_none_is_refused_like_a_foreign_logbook() {
    let r = world_rig();
    let mut c = open(&r.server, 1);
    *r.probe.control.lock().unwrap() = Some([(ACCOUNT.to_owned(), 4)].into_iter().collect());
    let before = r.probe.fact_count();
    let implicit = submit(&mut c, 1, "a1", without_logbook());
    let foreign = submit(&mut c, 2, "a2", departure("B1"));
    assert_eq!(
        implicit.send,
        rejected(1, "logbook.author_not_rights_holder")
    );
    assert_eq!(
        foreign.send,
        rejected(2, "logbook.author_not_rights_holder")
    );
    assert_eq!(r.probe.fact_count(), before);
}

// The view carries the names: author, and entity parameters as {id, name}; a text stays text.
#[test]
fn the_logbook_view_carries_names_next_to_identifiers() {
    let r = world_rig();
    let mut c = open(&r.server, 1);
    submit(&mut c, 1, "a1", departure("B1"));
    let e = entries(&logbook(&mut c, 2, None));
    let Author::Character(a) = &e[0].author else {
        panic!("a character");
    };
    assert_eq!((a.character, a.name.as_str()), (ALMA, "Alma"));
    let protocol::message::Content::Claim(c) = &e[0].content else {
        panic!("a claim");
    };
    assert_eq!(c.claim.params["vessel"], json!({"id": 5, "name": "Aube"}));
    assert_eq!(c.claim.params["base"], json!("B1"));
}
