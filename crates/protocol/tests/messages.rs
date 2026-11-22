//! Message types agree with the examples that the JSON schemas validate (checked by
//! `tools/check_protocol_examples.py`): each example parses, and serializes back unchanged.

use protocol::message::{Frame, Hello, ServerMessage};
use serde_json::Value;

fn examples() -> Vec<(String, Value)> {
    let text = include_str!("../../../tests/protocol_examples/examples.json");
    let list: Vec<(String, Value)> = serde_json::from_str(text).unwrap();
    list
}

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
