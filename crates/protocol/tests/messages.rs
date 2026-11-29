//! Message types agree with the examples that the JSON schemas validate (checked by
//! `tools/check_protocol_examples.py`): each example parses, and serializes back unchanged.

use protocol::message::{Frame, Hello, ServerMessage};
use serde_json::Value;

fn examples() -> Vec<(String, Value)> {
    let text = include_str!("../../../tests/protocol_examples/examples.json");
    let list: Vec<(String, Value)> = serde_json::from_str(text).unwrap();
    list
}

/// Every example parses and serializes back unchanged, checked against its schema by
/// `tools/check_protocol_examples.py` (VV-T05, `specs/noyau/vue-du-vaisseau.md`).
#[test]
fn every_example_round_trips_through_its_rust_type() {
    for (name, value) in examples() {
        let back: Value = match name.as_str() {
            "hello" => {
                serde_json::to_value(serde_json::from_value::<Hello>(value.clone()).unwrap())
            }
            "auth.response" | "intent.submit" | "query" => {
                let frame: Frame = serde_json::from_value(value.clone()).unwrap();
                assert!(frame.message().is_some(), "{name}");
                serde_json::to_value(frame)
            }
            _ => serde_json::to_value(
                serde_json::from_value::<ServerMessage>(value.clone()).unwrap(),
            ),
        }
        .unwrap();
        assert_eq!(back, value, "{name}");
    }
}

#[test]
fn unknown_fields_are_refused_on_client_messages() {
    let hello = r#"{"type":"hello","versions":[1],"formats":["json"],"device":"d","x":1}"#;
    assert!(serde_json::from_str::<Hello>(hello).is_err());
}

fn rejects<T: serde::de::DeserializeOwned>(text: &str) -> bool {
    serde_json::from_str::<T>(text).is_err()
}

#[test]
fn a_view_content_with_both_claim_and_message_id_is_refused() {
    use protocol::message::Content;
    let both = r#"{"claim":{"type":"x.y","params":{}},"message_id":"m","params":{}}"#;
    assert!(rejects::<Content>(both));
    // Each valid shape still reads, to the right variant.
    let claim: Content = serde_json::from_str(r#"{"claim":{"type":"x.y","params":{}}}"#).unwrap();
    assert!(matches!(claim, Content::Claim(_)));
    let message: Content = serde_json::from_str(r#"{"message_id":"m","params":{}}"#).unwrap();
    assert!(matches!(message, Content::Message(_)));
    // Neither shape: refused.
    assert!(rejects::<Content>(r#"{"params":{}}"#));
}

#[test]
fn an_author_with_an_extra_field_is_refused() {
    use protocol::message::Author;
    assert!(rejects::<Author>(r#"{"character":1,"name":"Alma","x":2}"#));
    assert!(rejects::<Author>(r#""human""#));
    assert!(serde_json::from_str::<Author>(r#""robot""#).is_ok());
    assert!(serde_json::from_str::<Author>(r#"{"character":1,"name":"Alma"}"#).is_ok());
    // The name is part of the view: an author without a name is refused.
    assert!(rejects::<Author>(r#"{"character":1}"#));
}

#[test]
fn the_query_body_is_an_enumeration_on_view() {
    use protocol::message::QueryBody;
    let position: QueryBody = serde_json::from_str(r#"{"request":1,"view":"position"}"#).unwrap();
    assert_eq!(position, QueryBody::Position { request: 1 });
    let own: QueryBody = serde_json::from_str(r#"{"request":2,"view":"logbook"}"#).unwrap();
    assert_eq!(
        own,
        QueryBody::Logbook {
            request: 2,
            logbook: None
        }
    );
    let named: QueryBody =
        serde_json::from_str(r#"{"request":3,"view":"logbook","logbook":9}"#).unwrap();
    assert_eq!(
        named,
        QueryBody::Logbook {
            request: 3,
            logbook: Some(9)
        }
    );
    // Free text, a logbook number on position, an unknown field: all refused.
    assert!(rejects::<QueryBody>(r#"{"request":1,"view":"inventory"}"#));
    assert!(rejects::<QueryBody>(
        r#"{"request":1,"view":"position","logbook":9}"#
    ));
    assert!(rejects::<QueryBody>(
        r#"{"request":1,"view":"logbook","x":1}"#
    ));
    assert!(rejects::<QueryBody>(r#"{"request":1}"#));
}

/// VV-T04 (`specs/noyau/vue-du-vaisseau.md`): `{"request":1,"view":"vessel"}` reads, and a
/// field in excess is refused.
#[test]
fn the_vessel_query_reads_and_refuses_any_other_field() {
    use protocol::message::QueryBody;
    let vessel: QueryBody = serde_json::from_str(r#"{"request":1,"view":"vessel"}"#).unwrap();
    assert_eq!(vessel, QueryBody::Vessel { request: 1 });
    assert!(rejects::<QueryBody>(
        r#"{"request":1,"view":"vessel","logbook":9}"#
    ));
    assert!(rejects::<QueryBody>(
        r#"{"request":1,"view":"vessel","x":1}"#
    ));
}
