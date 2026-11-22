//! Signature guarantees: what a proof covers, and what the canonical form does not depend on.

use ed25519_dalek::{SigningKey, VerifyingKey};
use protocol::message::{AuthBody, Frame, IntentBody, QueryBody, Signed, SubmitBody};
use protocol::signing::{
    DOMAIN_PREFIX, Error, canonical_bytes, device_key, encode_device_key, sign, signing_input,
    verify,
};
use serde_json::json;

/// Deterministic key from a fixed seed: no random generator anywhere in the tests.
fn key(seed: u8) -> SigningKey {
    SigningKey::from_bytes(&[seed; 32])
}

fn submit() -> Signed {
    Signed::IntentSubmit(SubmitBody {
        request: 7,
        intent_id: "i-1".into(),
        intent: IntentBody {
            kind: "logbook.entry.add".into(),
            type_version: 1,
            payload: json!({"logbook": 3, "category": "note", "claim": {"type": "x.y", "params": {"a": 1}}}),
        },
    })
}

fn query() -> Signed {
    Signed::Query(QueryBody {
        request: 7,
        view: "position".into(),
        logbook: None,
    })
}

fn auth() -> Signed {
    Signed::AuthResponse(AuthBody {
        challenge: "ch".into(),
        device: "dev".into(),
        versions: vec![1],
        formats: vec!["json".into()],
    })
}

const V: u32 = 1;
const SESSION: &str = "session-a";

fn ok(k: &SigningKey, v: u32, s: &str, c: u64, m: &Signed, proof: &str) -> bool {
    verify(&k.verifying_key(), v, s, c, m, proof).is_ok()
}

#[test]
fn a_correct_proof_verifies() {
    let k = key(1);
    let proof = sign(&k, V, SESSION, 1, &submit());
    assert!(ok(&k, V, SESSION, 1, &submit(), &proof));
}

#[test]
fn a_proof_is_not_valid_for_another_type() {
    // Same session, counter and request number; only the message type (and body) differ.
    let k = key(1);
    let proof = sign(&k, V, SESSION, 1, &submit());
    assert!(!ok(&k, V, SESSION, 1, &query(), &proof));
    // Same body shape, different type name: the type alone is covered.
    let a = canonical_bytes(V, SESSION, 1, &query());
    let b = canonical_bytes(V, SESSION, 1, &auth());
    assert_ne!(a, b);
}

#[test]
fn a_proof_is_not_valid_for_another_session() {
    let k = key(1);
    let proof = sign(&k, V, SESSION, 1, &submit());
    assert!(!ok(&k, V, "session-b", 1, &submit(), &proof));
}

#[test]
fn a_proof_is_not_valid_for_another_counter() {
    let k = key(1);
    let proof = sign(&k, V, SESSION, 1, &submit());
    assert!(!ok(&k, V, SESSION, 2, &submit(), &proof));
}

#[test]
fn a_proof_is_not_valid_for_another_version() {
    let k = key(1);
    let proof = sign(&k, V, SESSION, 1, &submit());
    assert!(!ok(&k, 2, SESSION, 1, &submit(), &proof));
}

#[test]
fn a_proof_is_not_valid_for_another_body() {
    let k = key(1);
    let proof = sign(&k, V, SESSION, 1, &submit());
    let Signed::IntentSubmit(mut body) = submit() else {
        unreachable!()
    };
    body.intent_id = "i-2".into();
    assert!(!ok(&k, V, SESSION, 1, &Signed::IntentSubmit(body), &proof));
}

#[test]
fn a_proof_is_not_valid_for_another_key() {
    let proof = sign(&key(1), V, SESSION, 1, &submit());
    assert!(!ok(&key(2), V, SESSION, 1, &submit(), &proof));
}

#[test]
fn a_proof_is_not_valid_under_another_prefix() {
    // The same canonical bytes signed with a different prefix (another use of the key), and with
    // no prefix at all, must not be accepted as a proof for this protocol.
    use base64::Engine;
    use ed25519_dalek::Signer;
    let k = key(1);
    let canonical = canonical_bytes(V, SESSION, 1, &submit());
    for prefix in [&b"jdme/1/other\n"[..], &b""[..], &b"jdme/2/frame\n"[..]] {
        let mut bytes = prefix.to_vec();
        bytes.extend(&canonical);
        let proof =
            base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(k.sign(&bytes).to_bytes());
        assert!(
            !ok(&k, V, SESSION, 1, &submit(), &proof),
            "prefix {prefix:?}"
        );
    }
    // Control: with the protocol prefix, the same bytes are accepted.
    let mut bytes = DOMAIN_PREFIX.to_vec();
    bytes.extend(&canonical);
    assert_eq!(bytes, signing_input(V, SESSION, 1, &submit()));
}

#[test]
fn a_malformed_proof_is_an_encoding_error_not_a_panic() {
    let k = key(1).verifying_key();
    for bad in ["", "!!!", "AAAA", &"A".repeat(86)] {
        let r = verify(&k, V, SESSION, 1, &submit(), bad);
        assert!(
            matches!(r, Err(Error::BadEncoding | Error::BadSignature)),
            "{bad}"
        );
    }
}

#[test]
fn the_device_key_round_trips() {
    let public: VerifyingKey = key(9).verifying_key();
    assert_eq!(device_key(&encode_device_key(&public)).unwrap(), public);
    assert_eq!(device_key("AAAA"), Err(Error::BadEncoding));
}

#[test]
fn the_canonical_form_does_not_depend_on_the_order_of_received_fields() {
    // Same frame, fields in two different orders and layouts, at the envelope and in the body.
    let a = r#"{"type":"intent.submit","session":"s","counter":4,"proof":"p","body":
        {"request":7,"intent_id":"i-1","intent":{"type":"logbook.entry.add","type_version":1,
        "payload":{"logbook":3,"category":"note"}}}}"#;
    let b = r#"{ "proof":"p", "body":{"intent":{"payload":{"category":"note","logbook":3},
        "type_version":1,"type":"logbook.entry.add"},"intent_id":"i-1","request":7},
        "counter":4,"session":"s","type":"intent.submit" }"#;
    let fa: Frame = serde_json::from_str(a).unwrap();
    let fb: Frame = serde_json::from_str(b).unwrap();
    let (ma, mb) = (fa.message().unwrap(), fb.message().unwrap());
    assert_eq!(
        canonical_bytes(V, "s", 4, &ma),
        canonical_bytes(V, "s", 4, &mb)
    );
    // And a proof made over one verifies the other.
    let k = key(3);
    let proof = sign(&k, V, "s", 4, &ma);
    assert!(ok(&k, V, "s", 4, &mb, &proof));
}

#[test]
fn the_canonical_form_is_sorted_and_contains_exactly_the_five_fields() {
    let bytes = canonical_bytes(V, "s", 4, &query());
    assert_eq!(
        String::from_utf8(bytes).unwrap(),
        r#"{"body":{"request":7,"view":"position"},"counter":4,"session":"s","type":"query","v":1}"#
    );
}

#[test]
fn the_proof_is_not_part_of_the_signed_object() {
    let k = key(1);
    let m = submit();
    let proof = sign(&k, V, SESSION, 1, &m);
    let frame = Frame::new(SESSION, 1, &m, proof.clone());
    let text = serde_json::to_string(&frame).unwrap();
    let again: Frame = serde_json::from_str(&text).unwrap();
    assert_eq!(again.proof, proof);
    assert!(ok(
        &k,
        V,
        SESSION,
        1,
        &again.message().unwrap(),
        &again.proof
    ));
}

#[test]
fn a_frame_with_an_extra_field_or_unknown_type_is_malformed() {
    let extra = r#"{"type":"query","session":"s","counter":1,"body":{"request":1,"view":"position"},"proof":"p","x":1}"#;
    assert!(serde_json::from_str::<Frame>(extra).is_err());
    let unknown = r#"{"type":"nope","session":"s","counter":1,"body":{},"proof":"p"}"#;
    assert!(
        serde_json::from_str::<Frame>(unknown)
            .unwrap()
            .message()
            .is_none()
    );
    let extra_body = r#"{"type":"query","session":"s","counter":1,"body":{"request":1,"view":"position","z":1},"proof":"p"}"#;
    assert!(
        serde_json::from_str::<Frame>(extra_body)
            .unwrap()
            .message()
            .is_none()
    );
}
