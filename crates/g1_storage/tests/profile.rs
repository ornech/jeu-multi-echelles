//! PROVISIONAL(g1-storage): validation of the storage profile (BS-T09, plan section 4).
use g1_storage::profile::Profile;
use serde_json::{Value, json};

fn valid() -> Value {
    let text = std::fs::read_to_string("../../tests/g1-storage/stockage-p1.json").expect("profile");
    serde_json::from_str(&text).expect("json")
}

fn refused(mutate: impl FnOnce(&mut Value), word: &str) {
    let mut value = valid();
    mutate(&mut value);
    let err = Profile::from_json(&value.to_string()).expect_err("must be refused");
    assert!(err.to_string().contains(word), "{err} must name {word}");
}

#[test]
fn the_shipped_profile_is_accepted_and_gives_72_combinations() {
    let profile = Profile::from_json(&valid().to_string()).expect("accepted");
    assert_eq!(profile.name, "stockage-p1");
    assert_eq!(profile.repetitions, 3);
    assert_eq!(profile.grid.combinations().len(), 72);
    assert!(profile.params.regions >= 16);
    assert_eq!(profile.insert_parameter_limit, 65_535);
    assert_eq!(profile.docker_volume, "g1-storage-data");
    assert!(profile.facts_target > 0);
}

#[test]
fn fewer_than_16_regions_are_refused() {
    refused(|v| v["params"]["regions"] = json!(15), "regions");
}

#[test]
fn fewer_than_3_repetitions_are_refused() {
    refused(|v| v["repetitions"] = json!(2), "repetitions");
}

#[test]
fn a_grid_that_is_not_72_combinations_is_refused() {
    refused(|v| v["grid"]["parallel_regions"] = json!([1, 4]), "72");
}

#[test]
fn more_parallel_regions_than_regions_are_refused() {
    refused(
        |v| v["grid"]["parallel_regions"] = json!([1, 4, 32]),
        "parallel_regions",
    );
}

#[test]
fn a_zero_fact_target_is_refused() {
    refused(|v| v["facts_target"] = json!(0), "facts_target");
}

#[test]
fn only_the_binary_copy_format_is_accepted() {
    refused(|v| v["copy_format"] = json!("text"), "copy_format");
}

#[test]
fn a_parameter_limit_under_the_four_columns_is_refused() {
    refused(
        |v| v["insert_parameter_limit"] = json!(3),
        "insert_parameter_limit",
    );
    refused(
        |v| v["insert_parameter_limit"] = json!(65_536),
        "insert_parameter_limit",
    );
}

#[test]
fn a_profile_without_the_mark_is_refused() {
    refused(
        |v| v["_provisional"] = json!("no mark here"),
        "PROVISIONAL(g1-storage)",
    );
}

#[test]
fn a_profile_that_is_not_json_or_lacks_a_field_is_refused() {
    assert!(Profile::from_json("not json").is_err());
    refused(
        |v| {
            v.as_object_mut().unwrap().remove("docker_volume");
        },
        "docker_volume",
    );
    refused(
        |v| {
            v["params"].as_object_mut().unwrap().remove("seed");
        },
        "params",
    );
}

#[test]
fn the_declared_storage_is_read() {
    let profile = Profile::from_json(&valid().to_string()).expect("accepted");
    assert_eq!(profile.storage_declared.disk_type, "not declared");
    assert_eq!(profile.storage_declared.filesystem, "not declared");
    assert_eq!(profile.storage_declared.docker_mode, "not declared");
}
