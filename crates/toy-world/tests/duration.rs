// PROVISIONAL(toy-world): long-run conservation and pinned fingerprints of the toy world ; exit: gate G1 passed (see PROVISIONAL.md).
//! Duration and determinism guarantees of gate G1 (`specs/noyau/garanties-de-duree-g1.md`,
//! GD-T01 to GD-T07). The parameter files and the reference file are read at run
//! time from `tests/toy-world/`: nothing of the world is hard-coded here.

use std::collections::BTreeMap;
use std::fs;

use kernel::{replay, replay_from_snapshot};
use toy_world::{Params, Region, ToyPayload, ToyState, run_region};

fn data(name: &str) -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/toy-world/");
    fs::read_to_string(format!("{path}{name}"))
        .unwrap_or_else(|e| panic!("cannot read tests/toy-world/{name}: {e}"))
}

fn params(file: &str, seed: u64) -> Params {
    Params {
        seed,
        ..Params::from_json(&data(file)).expect("valid parameters")
    }
}

fn seeds() -> impl Iterator<Item = u64> {
    1..=20
}

/// Every violation of the conservation laws found on one region. When
/// `ignore_creation` is `Some(n)`, the n-th `Created` fact is left out of the
/// recount (GD-T05: an injected anomaly the check must report).
fn violations(region: &Region, ignore_creation: Option<usize>) -> Vec<String> {
    let mut found = Vec::new();
    if let Err(e) = region.state().ledger().check_all() {
        found.push(format!("final ledger: {e:?}"));
    }
    let snapshots: BTreeMap<u64, _> = region
        .snapshots()
        .iter()
        .map(|s| (s.region_tick(), s))
        .collect();
    for (tick, snap) in &snapshots {
        if let Err(e) = snap.state().ledger().check_all() {
            found.push(format!("ledger at tick {tick}: {e:?}"));
        }
    }
    let mut expected: BTreeMap<String, i128> = BTreeMap::new();
    let mut creations = 0usize;
    let compare = |expected: &BTreeMap<String, i128>,
                   ledger: &kernel::Ledger,
                   what: &str,
                   found: &mut Vec<String>| {
        for (unit, want) in expected {
            let got = ledger.total(unit).ok().and_then(|t| i128::try_from(t).ok());
            if got != Some(*want) {
                found.push(format!(
                    "{what}: total of {unit} is {got:?}, facts say {want}"
                ));
            }
        }
    };
    for fact in region.log().iter() {
        match fact.payload() {
            ToyPayload::Created { unit, amount, .. } => {
                if ignore_creation != Some(creations) {
                    *expected.entry(unit.clone()).or_default() += i128::from(*amount);
                }
                creations += 1;
            }
            ToyPayload::Destroyed { unit, amount, .. } => {
                *expected.entry(unit.clone()).or_default() -= i128::from(*amount);
            }
            ToyPayload::Checkpointed { region_tick, .. } => match snapshots.get(region_tick) {
                Some(snap) => compare(
                    &expected,
                    snap.state().ledger(),
                    &format!("checkpoint {region_tick}"),
                    &mut found,
                ),
                None => found.push(format!("no snapshot for checkpoint {region_tick}")),
            },
            ToyPayload::Transferred { .. } => {}
        }
    }
    compare(
        &expected,
        region.state().ledger(),
        "final state",
        &mut found,
    );
    found
}

fn conservation_everywhere(file: &str) {
    let base = params(file, 1);
    for seed in seeds() {
        let p = Params {
            seed,
            ..base.clone()
        };
        for region_id in 1..=p.regions {
            let region = run_region(&p, region_id).unwrap();
            let found = violations(&region, None);
            assert!(
                found.is_empty(),
                "seed {seed}, region {region_id}: {found:?}"
            );
        }
    }
}

fn replays_everywhere(file: &str) {
    let base = params(file, 1);
    for seed in seeds() {
        let p = Params {
            seed,
            ..base.clone()
        };
        for region_id in 1..=p.regions {
            let region = run_region(&p, region_id).unwrap();
            region.log().verify().unwrap();
            let full = replay(ToyState::new(), region.log()).unwrap();
            assert_eq!(&full, region.state(), "seed {seed}, region {region_id}");
            let last = region.snapshots().last().expect("at least one snapshot");
            let from_snapshot = replay_from_snapshot(last, region.log()).unwrap();
            assert_eq!(from_snapshot, full, "seed {seed}, region {region_id}");
        }
    }
}

// GD-T01 (GD-I1): one year of the world, 20 seeds, every region.
#[test]
fn gd_t01_one_year_conserves() {
    conservation_everywhere("duree-1-an.json");
}

// GD-T02 (GD-I1): ten years of the world; blocking for G1, run in release by
// tools/verifier.sh.
#[test]
#[ignore = "ten years: run in release by tools/verifier.sh"]
fn gd_t02_ten_years_conserve() {
    conservation_everywhere("duree-10-ans.json");
}

// GD-T03 (GD-I2): one year, full replay = generation, snapshot replay = full replay.
#[test]
fn gd_t03_one_year_replays() {
    replays_everywhere("duree-1-an.json");
}

// GD-T04 (GD-I2): the same over ten years.
#[test]
#[ignore = "ten years: run in release by tools/verifier.sh"]
fn gd_t04_ten_years_replay() {
    replays_everywhere("duree-10-ans.json");
}

// GD-T05 (GD-I1): negative. A creation left out of the recount is reported.
#[test]
fn gd_t05_injected_anomaly_is_detected() {
    let region = run_region(&params("duree-1-an.json", 1), 1).unwrap();
    assert!(violations(&region, None).is_empty());
    let found = violations(&region, Some(0));
    assert!(
        !found.is_empty(),
        "the check did not see the injected anomaly"
    );
    let later = violations(&region, Some(region.log().len()));
    assert!(
        later.is_empty(),
        "an index past the end must change nothing"
    );
}

/// Heads of every region of one run, as hexadecimal text.
fn heads(p: &Params) -> Vec<String> {
    (1..=p.regions)
        .map(|r| run_region(p, r).unwrap().log().head().to_hex())
        .collect()
}

fn reference(name: &str) -> Vec<String> {
    let doc: serde_json::Value =
        serde_json::from_str(&data("empreintes-de-reference.json")).expect("valid JSON");
    let entry = &doc["references"][name];
    assert!(entry.is_object(), "no reference named {name}");
    entry["heads"]
        .as_array()
        .unwrap_or_else(|| panic!("reference {name} has no heads"))
        .iter()
        .map(|h| h.as_str().expect("head is text").to_owned())
        .collect()
}

// GD-T06 (GD-I3, GD-I5): the heads of the reference runs are pinned.
#[test]
fn gd_t06_reference_heads_are_pinned() {
    assert_eq!(heads(&params("small.json", 1)), reference("small"));
    assert_eq!(
        heads(&params("duree-1-an.json", 1)),
        reference("duree-1-an")
    );
}

// GD-T07 (GD-I3): negative. Another seed or another parameter gives other heads.
#[test]
fn gd_t07_reference_is_not_constant() {
    let pinned = reference("small");
    assert_ne!(heads(&params("small.json", 2)), pinned);
    let longer = Params {
        ticks: params("small.json", 1).ticks + 1,
        ..params("small.json", 1)
    };
    assert_ne!(heads(&longer), pinned);
}
