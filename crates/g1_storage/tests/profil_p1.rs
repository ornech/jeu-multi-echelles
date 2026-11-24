//! PROVISIONAL(g1-storage): the data file of the storage profile exists and is well formed
//! (plan §4 of specs/noyau/banc-g1-stockage-plan-de-code.md, step 2).
use serde_json::Value;

fn read() -> (String, Value) {
    let text = std::fs::read_to_string("../../tests/g1-storage/stockage-p1.json")
        .unwrap_or_else(|e| panic!("profile stockage-p1: {e}"));
    let value = serde_json::from_str(&text).expect("the profile is valid JSON");
    (text, value)
}

#[test]
fn the_profile_carries_its_mark_and_its_name() {
    let (text, profile) = read();
    assert!(
        text.lines()
            .take(5)
            .any(|l| l.contains("PROVISIONAL(g1-storage)")),
        "mark in the first 5 lines"
    );
    assert_eq!(profile["name"], "stockage-p1");
}

#[test]
fn the_profile_world_parameters_are_accepted_by_the_toy_world() {
    let (_, profile) = read();
    let params = toy_world::Params::from_json(&profile["params"].to_string())
        .expect("toy-world accepts the parameters");
    assert!(params.regions >= 16, "at least 16 regions (BS spec, grid)");
}

#[test]
fn the_profile_declares_every_field_of_plan_section_4() {
    let (_, profile) = read();
    for key in [
        "repetitions",
        "facts_target",
        "facts_target_status",
        "grid",
        "copy_format",
        "insert_parameter_limit",
        "docker_volume",
        "storage_declared",
        "statuses",
    ] {
        assert!(!profile[key].is_null(), "field {key}");
    }
    assert_eq!(profile["docker_volume"], "g1-storage-data");
    for key in ["disk_type", "filesystem", "docker_mode"] {
        assert!(
            profile["storage_declared"][key].is_string(),
            "storage_declared.{key}"
        );
    }
}
