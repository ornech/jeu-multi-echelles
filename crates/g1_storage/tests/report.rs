//! PROVISIONAL(g1-storage): shape of the report (BS-T12, BS-I2, plan section 7): machine,
//! `server_version`, settings and commit are given; no field of conclusion; every value of the
//! storage carries its origin. Built from synthetic results, no database.
use g1_storage::grid::{Combination, Form, Organisation, Summary, SyncCommit, Writing};
use g1_storage::profile::Profile;
use g1_storage::report::{
    CombinationResult, Database, Measures, Report, ReportError, Settings, State, machine, to_json,
    to_markdown, to_text, version,
};
use g1_storage::storage::{Field, Origin, StorageInfo};
use g1_storage::verify::{FactKey, Reason, Verdict};
use serde_json::Value;

const FORBIDDEN: [&str; 4] = ["verdict", "conclusion", "recommend", "recommand"];

fn profile_raw() -> Value {
    let text = std::fs::read_to_string("../../tests/g1-storage/stockage-p1.json")
        .expect("the storage profile");
    Profile::from_json(&text).expect("valid").raw
}

fn combination(parallel: u64) -> Combination {
    Combination {
        form: Form::Bytea,
        organisation: Organisation::SingleTable,
        writing: Writing::CopyPerTick,
        synchronous_commit: SyncCommit::On,
        parallel_regions: parallel,
    }
}

fn summary(median: u64, min: u64, max: u64) -> Summary {
    Summary { median, min, max }
}

fn measures(throughput: Summary) -> Measures {
    Measures {
        throughput,
        tick_median_ns: summary(2_000, 1_900, 2_100),
        tick_max_ns: summary(9_000, 8_000, 9_500),
        table_bytes_per_million: 700_000_000,
        index_bytes_per_million: 60_000_000,
    }
}

fn field(value: &str, origin: Origin) -> Field {
    Field {
        value: value.into(),
        origin,
    }
}

fn report(combinations: Vec<CombinationResult>, witness: Verdict) -> Report {
    Report {
        profile: profile_raw(),
        machine: machine(),
        version: version(),
        database: Database {
            server_version: "19.0 (Ubuntu 19.0-1.pgdg22.04+1)".into(),
            settings: Settings {
                shared_buffers: "128MB".into(),
                wal_level: "replica".into(),
                fsync: "on".into(),
                synchronous_commit: "on".into(),
                full_page_writes: "on".into(),
                wal_compression: "off".into(),
                checkpoint_timeout: "5min".into(),
                max_wal_size: "1GB".into(),
                wal_buffers: "4MB".into(),
                commit_delay: "0".into(),
                wal_sync_method: "fdatasync".into(),
            },
        },
        storage: StorageInfo {
            disk_type: field("SSD NVMe", Origin::Read),
            filesystem: field("ext4", Origin::Declared),
        },
        copy_format: "binary".into(),
        facts_written: 20_000,
        combinations,
        witness,
        autovacuum_witness: autovacuum_witness(),
    }
}

/// The witness outside the grid: bytea, single table, COPY per tick, synchronous commit on, 16 threads.
fn autovacuum_witness() -> CombinationResult {
    CombinationResult {
        combination: combination(16),
        repetitions: 3,
        state: State::Retained(measures(summary(900, 880, 920))),
    }
}

fn retained(parallel: u64, throughput: Summary) -> CombinationResult {
    CombinationResult {
        combination: combination(parallel),
        repetitions: 3,
        state: State::Retained(measures(throughput)),
    }
}

fn simple() -> Report {
    report(
        vec![retained(1, summary(100, 95, 105))],
        Verdict::ExpectedGap {
            first: FactKey {
                region: 1,
                tick: 0,
                sequence: 0,
            },
        },
    )
}

fn json(r: &Report) -> Value {
    to_json(r).expect("a valid report")
}

fn keys(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                out.push(k.to_lowercase());
                keys(v, out);
            }
        }
        Value::Array(items) => items.iter().for_each(|v| keys(v, out)),
        _ => {}
    }
}

#[test]
fn the_report_gives_machine_server_version_settings_and_commit() {
    let v = json(&simple());
    assert!(v["machine"]["processor"].is_string() || v["machine"]["processor"].is_null());
    assert!(v["machine"].get("logical_threads").is_some());
    assert!(v["version"].get("commit").is_some());
    assert!(v["version"].get("modified").is_some());
    assert!(v["version"].get("reproducible").is_some());
    let db = &v["database"];
    assert!(db.get("image_label").is_none() && db.get("image_digest").is_none());
    assert_eq!(db["server_version"], "19.0 (Ubuntu 19.0-1.pgdg22.04+1)");
    for setting in [
        "shared_buffers",
        "wal_level",
        "fsync",
        "synchronous_commit",
        "full_page_writes",
        "wal_compression",
        "checkpoint_timeout",
        "max_wal_size",
        "wal_buffers",
        "commit_delay",
        "wal_sync_method",
    ] {
        assert!(db["settings"][setting].is_string(), "setting {setting}");
    }
    assert_eq!(db["settings"].as_object().unwrap().len(), 11);
    assert_eq!(v["profile"], profile_raw());
    assert_eq!(v["copy_format"], "binary");
    assert_eq!(v["facts_written"], 20_000);
}

#[test]
fn no_field_of_the_report_is_a_verdict_a_conclusion_or_a_recommendation() {
    let mut found = Vec::new();
    keys(&json(&simple()), &mut found);
    assert!(found.len() > 30, "the walk visits the whole report");
    for key in &found {
        assert!(
            !FORBIDDEN.iter().any(|w| key.contains(w)),
            "forbidden field name: {key}"
        );
    }
}

#[test]
fn the_markdown_summary_holds_no_conclusion_wording_either() {
    let text = to_markdown(&simple()).expect("markdown").to_lowercase();
    for word in FORBIDDEN {
        assert!(
            !text.contains(word),
            "forbidden word in the summary: {word}"
        );
    }
    assert!(text.contains("19.0 (ubuntu 19.0-1.pgdg22.04+1)"));
}

#[test]
fn every_storage_value_carries_its_origin() {
    let v = json(&simple());
    assert_eq!(v["storage"]["disk_type"]["value"], "SSD NVMe");
    assert_eq!(v["storage"]["disk_type"]["origin"], "relevé");
    assert_eq!(v["storage"]["filesystem"]["origin"], "déclaré");
    let unreadable = {
        let mut r = simple();
        r.storage.filesystem = field("non lisible", Origin::Unreadable);
        json(&r)
    };
    assert_eq!(unreadable["storage"]["filesystem"]["origin"], "non lisible");
    let md = to_markdown(&simple()).expect("markdown");
    assert!(md.contains("SSD NVMe") && md.contains("relevé") && md.contains("déclaré"));
}

#[test]
fn a_retained_combination_gives_its_parameters_and_its_measures() {
    let v = json(&simple());
    let entry = &v["combinations"][0];
    assert_eq!(entry["form"], "bytea");
    assert_eq!(entry["organisation"], "single_table");
    assert_eq!(entry["writing"], "copy_per_tick");
    assert_eq!(entry["synchronous_commit"], "on");
    assert_eq!(entry["parallel_regions"], 1);
    assert_eq!(entry["repetitions"], 3);
    assert_eq!(entry["state"], "retenue");
    assert_eq!(entry["m12a_facts_per_second"]["median"], 100);
    assert_eq!(entry["m12a_facts_per_second"]["min"], 95);
    assert_eq!(entry["m12a_facts_per_second"]["max"], 105);
    assert_eq!(entry["m12b_tick_median_ns"]["median"], 2_000);
    assert_eq!(entry["m12b_tick_max_ns"]["max"], 9_500);
    assert_eq!(entry["m12c_table_bytes_per_million"], 700_000_000u64);
    assert_eq!(entry["m12c_index_bytes_per_million"], 60_000_000u64);
    assert_eq!(entry["m12d_round_trip"], "réussite");
}

#[test]
fn a_failed_combination_names_its_first_fact_and_gives_no_duration() {
    let failed = CombinationResult {
        combination: combination(4),
        repetitions: 3,
        state: State::Failed {
            first: FactKey {
                region: 2,
                tick: 7,
                sequence: 1,
            },
            reason: Reason::BytesDiffer,
        },
    };
    let v = json(&report(vec![failed], Verdict::ExpectedGapAbsent));
    let entry = &v["combinations"][0];
    assert_eq!(entry["state"], "échouée");
    assert_eq!(entry["m12d_round_trip"], "échec");
    assert_eq!(entry["first_differing_fact"]["region"], 2);
    assert_eq!(entry["first_differing_fact"]["tick"], 7);
    assert_eq!(entry["first_differing_fact"]["sequence"], 1);
    assert_eq!(entry["first_differing_fact"]["reason"], "bytes_differ");
    assert!(entry.get("m12a_facts_per_second").is_none());
    assert!(entry.get("m12b_tick_median_ns").is_none());
    assert!(entry.get("m12c_table_bytes_per_million").is_none());
}

#[test]
fn the_dispersion_lists_the_combinations_above_twenty_percent() {
    let results = vec![
        retained(1, summary(100, 100, 120)),
        retained(4, summary(100, 100, 121)),
        retained(16, summary(100, 100, 100)),
    ];
    let v = json(&report(results, Verdict::ExpectedGapAbsent));
    let listed = v["dispersion"].as_array().expect("a list");
    assert_eq!(listed.len(), 1, "exactly 20 % is not above 20 %");
    assert_eq!(listed[0]["parallel_regions"], 4);
}

#[test]
fn a_failed_combination_is_not_in_the_dispersion() {
    let failed = CombinationResult {
        combination: combination(1),
        repetitions: 3,
        state: State::Failed {
            first: FactKey {
                region: 1,
                tick: 0,
                sequence: 0,
            },
            reason: Reason::Missing,
        },
    };
    let v = json(&report(vec![failed], Verdict::ExpectedGapAbsent));
    assert!(v["dispersion"].as_array().unwrap().is_empty());
}

#[test]
fn the_witness_is_an_expected_gap_and_never_a_failure() {
    let gap = json(&simple());
    assert_eq!(gap["witness_jsonb"]["classement"], "écart attendu");
    assert_eq!(gap["witness_jsonb"]["first_differing_fact"]["region"], 1);
    let absent = json(&report(vec![], Verdict::ExpectedGapAbsent));
    assert_eq!(
        absent["witness_jsonb"]["classement"],
        "écart attendu absent"
    );
    assert!(
        absent["witness_jsonb"]
            .get("first_differing_fact")
            .is_none()
    );
    assert!(
        gap["combinations"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["state"] == "retenue")
    );
}

#[test]
fn a_verdict_of_the_grid_is_refused_as_the_witness() {
    for verdict in [
        Verdict::Passed,
        Verdict::Failed {
            first: FactKey {
                region: 1,
                tick: 0,
                sequence: 0,
            },
            reason: Reason::Missing,
        },
    ] {
        let r = report(vec![], verdict);
        assert!(matches!(to_json(&r), Err(ReportError(_))));
        assert!(to_markdown(&r).is_err());
    }
}

#[test]
fn the_text_is_the_report_in_sorted_keys_and_ends_with_a_newline() {
    let r = simple();
    let text = to_text(&json(&r));
    assert!(text.ends_with("}\n"));
    let back: Value = serde_json::from_str(&text).expect("JSON");
    assert_eq!(back, json(&r));
    let first = text.find("\"combinations\"").unwrap();
    let last = text.find("\"witness_jsonb\"").unwrap();
    assert!(first < last, "keys in alphabetical order");
}

#[test]
fn the_markdown_has_one_row_per_combination() {
    let results = vec![
        retained(1, summary(100, 95, 105)),
        retained(4, summary(300, 290, 310)),
    ];
    let md = to_markdown(&report(results, Verdict::ExpectedGapAbsent)).expect("markdown");
    let rows = md.lines().filter(|l| l.contains("copy_per_tick")).count();
    assert_eq!(rows, 2);
}

#[test]
fn machine_and_version_are_read_with_the_fields_of_the_bench() {
    let m = machine();
    for key in [
        "processor",
        "physical_cores_per_socket",
        "logical_threads",
        "memory",
        "system",
    ] {
        assert!(m.get(key).is_some(), "machine.{key}");
    }
    let v = version();
    for key in ["reproducible", "commit", "modified"] {
        assert!(v.get(key).is_some(), "version.{key}");
    }
}

const AUTOVACUUM_SENTENCE: &str =
    "coût réel sous-estimé : l'autovacuum est désactivé pendant la mesure";

#[test]
fn the_report_says_explicitly_that_the_real_cost_is_underestimated() {
    let r = simple();
    let v = json(&r);
    assert_eq!(v["autovacuum_during_measure"], "désactivé");
    assert_eq!(v["autovacuum_note"], AUTOVACUUM_SENTENCE);
    assert!(to_text(&v).contains(AUTOVACUUM_SENTENCE));
    assert!(
        to_markdown(&r)
            .expect("markdown")
            .contains(AUTOVACUUM_SENTENCE)
    );
}

#[test]
fn the_autovacuum_witness_is_outside_the_grid_and_gives_its_measures() {
    let v = json(&simple());
    let w = &v["witness_autovacuum"];
    assert_eq!(w["autovacuum"], "actif");
    assert_eq!(w["form"], "bytea");
    assert_eq!(w["organisation"], "single_table");
    assert_eq!(w["writing"], "copy_per_tick");
    assert_eq!(w["synchronous_commit"], "on");
    assert_eq!(w["parallel_regions"], 16);
    assert_eq!(w["m12a_facts_per_second"]["median"], 900);
    let grid = v["combinations"].as_array().unwrap();
    assert_eq!(
        grid.len(),
        1,
        "the witness is not a combination of the grid"
    );
    assert!(
        v["dispersion"].as_array().unwrap().is_empty(),
        "nor in the dispersion"
    );
}

#[test]
fn a_failed_autovacuum_witness_names_its_first_fact() {
    let mut r = simple();
    r.autovacuum_witness.state = State::Failed {
        first: FactKey {
            region: 3,
            tick: 1,
            sequence: 0,
        },
        reason: Reason::Missing,
    };
    let w = &json(&r)["witness_autovacuum"];
    assert_eq!(w["state"], "échouée");
    assert_eq!(w["first_differing_fact"]["region"], 3);
    assert!(w.get("m12a_facts_per_second").is_none());
}

#[test]
fn the_markdown_gives_the_autovacuum_witness_row() {
    let md = to_markdown(&simple()).expect("markdown");
    assert!(md.contains("## Témoin autovacuum actif"));
}
