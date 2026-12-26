//! S1, S2, S3, S5, S13 and the session rules: connection and authentication, no kernel, fake clock.

mod common;

use common::*;
use protocol::message::VERSION;
use protocol::message::{AuthBody, QueryBody, ServerMessage, Signed, reason};
use protocol::signing::sign;

fn query() -> Signed {
    Signed::Query(QueryBody::Position { request: 1 })
}

// ---- S5: negotiation, before any challenge ----

#[test]
fn the_highest_common_version_and_the_first_common_format_are_chosen() {
    let r = rig();
    let mut c = r.server.connect();
    let reply = c.receive(&hello_json(&[3, VERSION, 2], &["cbor", "json"], &public(1)));
    match reply.send {
        Some(ServerMessage::HelloAccepted {
            version,
            format,
            session,
            challenge,
        }) => {
            assert_eq!((version, format.as_str()), (VERSION, "json"));
            assert_eq!(session.len(), 22, "128 bits, base64url without padding");
            assert_eq!(challenge.len(), 43, "256 bits, base64url without padding");
        }
        other => panic!("{other:?}"),
    }
    assert!(!reply.close);
}

#[test]
fn no_common_version_is_refused_before_any_challenge_and_closes() {
    let r = rig();
    // Regression: 1 was the version of every program, whatever its messages. A game played on a
    // server built before it, without its destination nor the state of its jump.
    for versions in [vec![2, 3], vec![1]] {
        let mut c = r.server.connect();
        let reply = c.receive(&hello_json(&versions, &["json"], &public(1)));
        assert_eq!(reason_of(&reply), Some(reason::UNSUPPORTED_VERSION));
        assert!(reply.close);
    }
}

#[test]
fn no_common_format_is_refused_before_any_challenge_and_closes() {
    let r = rig();
    let mut c = r.server.connect();
    let reply = c.receive(&hello_json(&[VERSION], &["cbor"], &public(1)));
    assert_eq!(reason_of(&reply), Some(reason::UNSUPPORTED_FORMAT));
    assert!(reply.close);
}

#[test]
fn an_unsupported_offer_is_refused_even_by_an_unknown_device() {
    // The negotiation comes first: nothing is learnt about enrollment from a bad offer.
    let r = rig();
    let mut c = r.server.connect();
    let reply = c.receive(&hello_json(&[9], &["json"], &public(7)));
    assert_eq!(reason_of(&reply), Some(reason::UNSUPPORTED_VERSION));
}

#[test]
fn an_unenrolled_device_is_refused_and_closes() {
    let r = rig();
    let mut c = r.server.connect();
    let reply = c.receive(&hello_json(&[VERSION], &["json"], &public(7)));
    assert_eq!(reason_of(&reply), Some(reason::UNKNOWN_DEVICE));
    assert!(reply.close);
}

#[test]
fn a_hello_that_is_not_a_hello_is_malformed_and_closes() {
    let r = rig();
    for text in [
        "not json",
        "{}",
        r#"{"type":"hello","versions":[1],"formats":["json"]}"#,
        &hello_json(&[VERSION], &["json"], "AAAA"),
        r#"{"type":"hello","versions":[],"formats":["json"],"device":"x"}"#,
    ] {
        let mut c = r.server.connect();
        let reply = c.receive(text);
        assert_eq!(reason_of(&reply), Some(reason::MALFORMED), "{text}");
        assert!(reply.close, "{text}");
    }
}

#[test]
fn a_frame_in_place_of_the_hello_is_malformed_and_closes() {
    let r = rig();
    let mut c = r.server.connect();
    let reply = c.receive(&frame_json("s", 1, &query(), "p".into()));
    assert_eq!(reason_of(&reply), Some(reason::MALFORMED));
    assert!(reply.close);
}

#[test]
fn two_connections_get_distinct_sessions_and_challenges() {
    let r = rig();
    let a = Client::hello(&r.server, 1);
    let b = Client::hello(&r.server, 1);
    assert_ne!(a.session, b.session);
    assert_ne!(a.challenge, b.challenge);
}

// ---- S1: challenge and proof ----

#[test]
fn a_correct_response_opens_the_session() {
    let r = rig();
    let mut c = Client::hello(&r.server, 1);
    let reply = c.authenticate();
    assert_eq!(reply.send, Some(ServerMessage::AuthAccepted {}));
    assert!(!reply.close);
}

#[test]
fn a_response_signed_by_another_key_is_a_bad_proof_and_closes() {
    let r = rig();
    let mut c = Client::hello(&r.server, 1);
    let message = Signed::AuthResponse(c.auth_body());
    let proof = sign(&key(2), c.version, &c.session, 0, &message);
    let reply = c.conn.receive(&frame_json(&c.session, 0, &message, proof));
    assert_eq!(reason_of(&reply), Some(reason::BAD_PROOF));
    assert!(reply.close);
}

#[test]
fn a_response_to_another_challenge_is_a_bad_challenge_and_closes() {
    let r = rig();
    let mut c = Client::hello(&r.server, 1);
    let other = Client::hello(&r.server, 1);
    let body = AuthBody {
        challenge: other.challenge.clone(),
        ..c.auth_body()
    };
    let reply = c.conn.receive(&c.auth_frame(body));
    assert_eq!(reason_of(&reply), Some(reason::BAD_CHALLENGE));
    assert!(reply.close);
}

#[test]
fn a_response_signed_for_another_session_is_a_bad_proof() {
    let r = rig();
    let mut c = Client::hello(&r.server, 1);
    let message = Signed::AuthResponse(c.auth_body());
    let proof = sign(&key(1), c.version, "another-session", 0, &message);
    let reply = c.conn.receive(&frame_json(&c.session, 0, &message, proof));
    assert_eq!(reason_of(&reply), Some(reason::BAD_PROOF));
}

#[test]
fn a_response_carrying_another_session_identifier_is_malformed() {
    let r = rig();
    let mut c = Client::hello(&r.server, 1);
    let message = Signed::AuthResponse(c.auth_body());
    let proof = sign(&key(1), c.version, "another-session", 0, &message);
    let reply = c
        .conn
        .receive(&frame_json("another-session", 0, &message, proof));
    assert_eq!(reason_of(&reply), Some(reason::MALFORMED));
    assert!(reply.close);
}

#[test]
fn a_response_naming_another_device_than_the_hello_is_a_bad_proof() {
    let r = rig();
    let mut c = Client::hello(&r.server, 1);
    let body = AuthBody {
        device: public(2),
        ..c.auth_body()
    };
    let reply = c.conn.receive(&c.auth_frame(body));
    assert_eq!(reason_of(&reply), Some(reason::BAD_PROOF));
}

#[test]
fn the_challenge_is_valid_for_30_seconds_of_server_clock() {
    let r = rig();
    let mut c = Client::hello(&r.server, 1);
    r.clock.advance(30_000);
    let reply = c.authenticate();
    assert_eq!(
        reply.send,
        Some(ServerMessage::AuthAccepted {}),
        "exactly 30 s is still valid"
    );
}

#[test]
fn an_expired_challenge_is_a_bad_challenge_and_closes() {
    let r = rig();
    let mut c = Client::hello(&r.server, 1);
    r.clock.advance(30_001);
    let reply = c.authenticate();
    assert_eq!(reason_of(&reply), Some(reason::BAD_CHALLENGE));
    assert!(reply.close);
}

#[test]
fn the_lifetime_is_configurable() {
    let r = rig();
    let server = server::connection::Server::new_with_challenge_ttl_ms(
        enrolments_of(&[(ACCOUNT, 1)]),
        r.clock.clone(),
        Box::new(CountingEntropy::default()),
        1_000,
    );
    let mut c = Client::hello(&server, 1);
    r.clock.advance(1_001);
    assert_eq!(reason_of(&c.authenticate()), Some(reason::BAD_CHALLENGE));
}

#[test]
fn a_challenge_is_used_once_even_when_the_first_use_fails() {
    let r = rig();
    let mut c = Client::hello(&r.server, 1);
    let bad = {
        let message = Signed::AuthResponse(c.auth_body());
        let proof = sign(&key(2), c.version, &c.session, 0, &message);
        frame_json(&c.session, 0, &message, proof)
    };
    assert_eq!(reason_of(&c.conn.receive(&bad)), Some(reason::BAD_PROOF));
    // The connection is closed: a correct answer afterwards gets nothing.
    let reply = c.authenticate();
    assert!(reply.send.is_none() && reply.close);
}

#[test]
fn a_challenge_cannot_be_used_in_another_connection() {
    let r = rig();
    let a = Client::hello(&r.server, 1);
    let mut b = Client::hello(&r.server, 1);
    let message = Signed::AuthResponse(a.auth_body());
    let proof = sign(&key(1), a.version, &b.session, 0, &message);
    let reply = b.conn.receive(&frame_json(&b.session, 0, &message, proof));
    assert_eq!(reason_of(&reply), Some(reason::BAD_CHALLENGE));
}

#[test]
fn a_message_other_than_the_response_is_malformed_and_closes() {
    let r = rig();
    let mut c = Client::hello(&r.server, 1);
    let frame = c.next(&query());
    let reply = c.conn.receive(&frame);
    assert_eq!(reason_of(&reply), Some(reason::MALFORMED));
    assert!(reply.close);
}

#[test]
fn the_response_has_counter_zero() {
    let r = rig();
    let mut c = Client::hello(&r.server, 1);
    let message = Signed::AuthResponse(c.auth_body());
    let proof = sign(&key(1), c.version, &c.session, 1, &message);
    let reply = c.conn.receive(&frame_json(&c.session, 1, &message, proof));
    assert_eq!(reason_of(&reply), Some(reason::MALFORMED));
}

// ---- S13: offer repeated from the hello ----

#[test]
fn an_offer_different_from_the_hello_is_refused_whatever_the_difference() {
    for (versions, formats) in [
        (vec![VERSION, 2], vec!["json".to_string()]),
        (vec![VERSION], vec!["json".to_string(), "cbor".to_string()]),
        (vec![VERSION], vec!["cbor".to_string()]),
    ] {
        let r = rig();
        let mut c = Client::hello(&r.server, 1);
        let body = AuthBody {
            versions,
            formats,
            ..c.auth_body()
        };
        let reply = c.conn.receive(&c.auth_frame(body));
        assert_eq!(reason_of(&reply), Some(reason::OFFER_MISMATCH));
        assert!(reply.close);
    }
}

#[test]
fn the_offer_is_compared_after_the_signature() {
    // A forged response with a different offer learns only "bad proof".
    let r = rig();
    let mut c = Client::hello(&r.server, 1);
    let message = Signed::AuthResponse(AuthBody {
        versions: vec![VERSION, 2],
        ..c.auth_body()
    });
    let proof = sign(&key(2), c.version, &c.session, 0, &message);
    let reply = c.conn.receive(&frame_json(&c.session, 0, &message, proof));
    assert_eq!(reason_of(&reply), Some(reason::BAD_PROOF));
}

// ---- S2, S3: counter and session after opening ----

#[test]
fn a_verified_message_is_handed_over_with_its_account_and_gets_no_answer_here() {
    let r = rig();
    let mut c = open(&r.server, 1);
    let frame = c.next(&query());
    let reply = c.conn.receive(&frame);
    assert!(reply.send.is_none() && !reply.close);
    let v = reply.verified.expect("verified");
    assert_eq!((v.account.as_str(), v.message), (ACCOUNT, query()));
}

#[test]
fn a_replayed_frame_is_refused_and_hands_nothing_over() {
    let r = rig();
    let mut c = open(&r.server, 1);
    let frame = c.next(&query());
    assert!(c.conn.receive(&frame).verified.is_some());
    let again = c.conn.receive(&frame);
    assert_eq!(reason_of(&again), Some(reason::REPLAYED_COUNTER));
    assert!(again.verified.is_none());
}

#[test]
fn a_counter_below_or_equal_to_the_last_accepted_is_refused() {
    let r = rig();
    let mut c = open(&r.server, 1);
    let f5 = c.signed_at(5, &query());
    assert!(c.conn.receive(&f5).verified.is_some());
    for n in [0, 1, 4, 5] {
        let reply = c.conn.receive(&c.signed_at(n, &query()));
        assert_eq!(
            reason_of(&reply),
            Some(reason::REPLAYED_COUNTER),
            "counter {n}"
        );
    }
    assert!(c.conn.receive(&c.signed_at(6, &query())).verified.is_some());
}

#[test]
fn the_counter_moves_only_after_the_signature_is_verified() {
    let r = rig();
    let mut c = open(&r.server, 1);
    // A forged frame with a huge counter must not burn the legitimate counters.
    let forged = {
        let proof = sign(&key(2), c.version, &c.session, 1_000, &query());
        frame_json(&c.session, 1_000, &query(), proof)
    };
    assert_eq!(reason_of(&c.conn.receive(&forged)), Some(reason::BAD_PROOF));
    assert!(c.conn.receive(&c.signed_at(1, &query())).verified.is_some());
}

#[test]
fn the_counter_is_checked_before_the_signature() {
    let r = rig();
    let mut c = open(&r.server, 1);
    assert!(c.conn.receive(&c.signed_at(3, &query())).verified.is_some());
    let proof = sign(&key(2), c.version, &c.session, 3, &query());
    let reply = c.conn.receive(&frame_json(&c.session, 3, &query(), proof));
    assert_eq!(reason_of(&reply), Some(reason::REPLAYED_COUNTER));
}

#[test]
fn a_frame_of_another_session_is_refused() {
    let r = rig();
    let mut a = open(&r.server, 1);
    let mut b = open(&r.server, 1);
    let from_a = a.next(&query());
    let reply = b.conn.receive(&from_a);
    assert_eq!(reason_of(&reply), Some(reason::MALFORMED));
    assert!(reply.verified.is_none());
}

#[test]
fn a_signature_made_for_another_session_does_not_hold() {
    let r = rig();
    let mut c = open(&r.server, 1);
    let proof = sign(&key(1), c.version, "another-session", 1, &query());
    let reply = c.conn.receive(&frame_json(&c.session, 1, &query(), proof));
    assert_eq!(reason_of(&reply), Some(reason::BAD_PROOF));
}

#[test]
fn a_malformed_frame_after_opening_is_refused_with_its_reason_only() {
    let r = rig();
    let mut c = open(&r.server, 1);
    for text in ["not json", r#"{"type":"query"}"#] {
        let reply = c.conn.receive(text);
        assert_eq!(reason_of(&reply), Some(reason::MALFORMED), "{text}");
        assert!(reply.verified.is_none());
    }
    let mut c = open(&r.server, 1);
    let mut frame: serde_json::Value = serde_json::from_str(&c.next(&query())).unwrap();
    frame["body"]["character"] = 3.into();
    let reply = c.conn.receive(&frame.to_string());
    assert_eq!(
        reason_of(&reply),
        Some(reason::MALFORMED),
        "an extra field in the body"
    );
}

#[test]
fn a_second_auth_response_in_an_open_session_is_malformed() {
    let r = rig();
    let mut c = open(&r.server, 1);
    let message = Signed::AuthResponse(c.auth_body());
    let frame = c.next(&message);
    assert_eq!(reason_of(&c.conn.receive(&frame)), Some(reason::MALFORMED));
}

// ---- S10 (part): nothing the client receives carries the account ----

#[test]
fn no_message_sent_to_the_client_carries_the_account_or_a_key() {
    let r = rig();
    let mut sent: Vec<ServerMessage> = Vec::new();
    let mut c = r.server.connect();
    sent.extend(
        c.receive(&hello_json(&[VERSION], &["json"], &public(1)))
            .send,
    );
    sent.extend(c.receive("not json").send);
    let mut d = r.server.connect();
    sent.extend(
        d.receive(&hello_json(&[VERSION], &["json"], &public(7)))
            .send,
    );
    let mut e = open(&r.server, 1);
    sent.extend(e.conn.receive(&e.signed_at(0, &query())).send);
    let text = serde_json::to_string(&sent).unwrap();
    assert!(!text.contains(ACCOUNT));
    assert!(!text.contains(&public(1)) && !text.contains(&public(7)));
}
