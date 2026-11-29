//! The retention of the facts at the start of the world
//! (`specs/noyau/suppression-des-faits.md`, section 3.2): SF-T12. The same FactLog from the
//! database and from the files is carried by WD-T01 (`crates/world_db/tests/database.rs`).

use std::path::Path;

use kernel::{Fact, FactPayload, Kernel};
use world::{Cause, KeptSort, Layout, LoadError, load, load_sources, read_sources};

const DURATION: &str = "duree_faits_ordinaires_jours_reels";

fn layout() -> Layout {
    Layout::under(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
}

/// The layout of the repository with its own parameter directory, holding `files`.
fn with_parameters(name: &str, files: &[(&str, &str)]) -> Layout {
    let dir = std::env::temp_dir().join(format!("world-retention-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a directory");
    for (file, content) in files {
        std::fs::write(dir.join(file), content).expect("a parameter file");
    }
    let mut layout = layout();
    layout.parameters = dir;
    layout
}

fn time(k: u64) -> String {
    format!(
        r#"{{"k": {k}, "duree_tick_region_ms": 60000,
            "statut": "DÉCISION DE CONCEPTION", "source": "aucune"}}"#
    )
}

fn definitions(kernel: &Kernel) -> Vec<FactPayload> {
    kernel
        .fact_log()
        .iter()
        .map(Fact::payload)
        .filter(|payload| payload.fact_type().starts_with("retention."))
        .cloned()
        .collect()
}

fn sort(fact_type: &str, ledger_reason: Option<&str>) -> KeptSort {
    KeptSort {
        fact_type: fact_type.into(),
        ledger_reason: ledger_reason.map(Into::into),
    }
}

/// SF-T12
#[test]
fn sf_t12_the_loader_gives_the_duration_in_world_time_and_the_sorts_of_the_file() {
    let sources = read_sources(&layout()).expect("the files are readable");
    let retention = sources.retention.as_ref().expect("a retention");
    // Seven real days with k = 24: 168 days of the world.
    assert_eq!(retention.duration_ms, 168 * 86_400_000);
    assert_eq!(
        retention.kept,
        [
            sort("logbook.entry.recorded", None),
            sort("cohort.members.left", Some("population.emigration")),
            sort("cohort.children.left", Some("population.emigration")),
            sort("cargo.container.purchased", None),
            sort("credit.bill.issued", None),
        ]
    );
    let kernel = load_sources("r1", &sources).expect("the reference world loads");
    let facts = definitions(&kernel);
    assert_eq!(facts.len(), 6);
    assert!(matches!(
        &facts[0],
        FactPayload::RetentionDurationDefined { duration_ms, .. }
            if *duration_ms == retention.duration_ms
    ));
    let sorts: Vec<KeptSort> = facts[1..]
        .iter()
        .map(|fact| match fact {
            FactPayload::RetentionKindDefined {
                fact_type,
                ledger_reason,
                ..
            } => sort(fact_type, ledger_reason.as_deref()),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(sorts, retention.kept);
}

/// SF-T12
#[test]
fn sf_t12_the_duration_follows_k_and_the_file_is_checked() {
    let valid = format!(
        r#"{{"{DURATION}": 2, "sortes_conservees": [],
            "statut": "DÉCISION DE CONCEPTION", "source": "aucune"}}"#
    );
    let read = |name: &str, conservation: &str| {
        let files = [
            ("temps.json", &*time(10)),
            ("conservation.json", conservation),
        ];
        read_sources(&with_parameters(name, &files))
    };
    let sources = read("valid", &valid).expect("valid parameters");
    let retention = sources.retention.expect("a retention");
    assert_eq!(retention.duration_ms, 2 * 10 * 86_400_000);
    assert!(retention.kept.is_empty());

    let refused =
        |name: &str, conservation: &str| -> LoadError { read(name, conservation).expect_err(name) };
    let anonymous = valid.replace(r#", "source": "aucune""#, "");
    assert_eq!(
        refused("anonymous", &anonymous).cause,
        Cause::ValueWithoutStatusOrSource
    );
    let zero = valid.replace(r#": 2,"#, ": 0,");
    assert_eq!(refused("zero", &zero).cause, Cause::SchemaViolation);
    let huge = valid.replace(r#": 2,"#, ": 999999999999,");
    assert_eq!(refused("huge", &huge).cause, Cause::FactMalformed);

    // Without the file, the world keeps every fact.
    let layout = with_parameters("absent", &[("temps.json", &time(10))]);
    let kernel = load("r1", &layout).expect("the world loads");
    assert!(definitions(&kernel).is_empty());
}
