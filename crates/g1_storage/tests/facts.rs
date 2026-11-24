//! PROVISIONAL(g1-storage): facts of a region as canonical bytes, their digest and the per-region
//! quota cut at the end of a tick (plan section 4, BS-I7, BS-T14 without a database).
use g1_storage::facts::{region_digest, region_facts, region_quota, ticks_within};
use g1_storage::profile::Profile;
use g1_storage::verify::{FactKey, Written, sha256};

fn profile() -> Profile {
    let text = std::fs::read_to_string("../../tests/g1-storage/stockage-p1.json")
        .expect("the storage profile");
    Profile::from_json(&text).expect("the profile is valid")
}

fn synthetic(ticks: &[u64]) -> Vec<Written> {
    ticks
        .iter()
        .enumerate()
        .map(|(i, &tick)| Written {
            key: FactKey {
                region: 1,
                tick,
                sequence: i as u64,
            },
            bytes: vec![i as u8],
            hash: sha256(&[i as u8]),
        })
        .collect()
}

#[test]
fn a_region_gives_ordered_keys_with_its_own_region_number() {
    let p = profile();
    let facts = region_facts(&p.params, 3).expect("the region runs");
    assert!(!facts.is_empty());
    assert!(facts.iter().all(|f| f.key.region == 3));
    assert!(
        facts.windows(2).all(|w| w[0].key < w[1].key),
        "keys strictly increasing"
    );
}

#[test]
fn the_declared_hash_is_the_fact_hash_and_matches_the_bytes() {
    let p = profile();
    let facts = region_facts(&p.params, 1).expect("the region runs");
    for fact in &facts {
        assert_eq!(fact.hash, sha256(&fact.bytes), "hash of {:?}", fact.key);
    }
}

#[test]
fn the_bytes_are_canonical_json_text() {
    let p = profile();
    let facts = region_facts(&p.params, 1).expect("the region runs");
    let first = std::str::from_utf8(&facts[0].bytes).expect("UTF-8");
    assert!(first.starts_with("{\"causation_id\":"), "{first}");
    let value: serde_json::Value = serde_json::from_str(first).expect("JSON");
    assert_eq!(value["tick"].as_u64(), Some(facts[0].key.tick));
    assert_eq!(value["sequence"].as_u64(), Some(facts[0].key.sequence));
}

#[test]
fn two_runs_of_the_same_profile_give_the_same_digest() {
    let p = profile();
    let a = region_facts(&p.params, 2).expect("first run");
    let b = region_facts(&p.params, 2).expect("second run");
    assert_eq!(a, b);
    assert_eq!(region_digest(&a), region_digest(&b));
}

#[test]
fn two_regions_do_not_give_the_same_digest() {
    let p = profile();
    let a = region_facts(&p.params, 1).expect("region 1");
    let b = region_facts(&p.params, 2).expect("region 2");
    assert_ne!(region_digest(&a), region_digest(&b));
}

#[test]
fn the_digest_changes_with_one_byte_of_one_fact() {
    let p = profile();
    let mut facts = region_facts(&p.params, 1).expect("the region runs");
    let before = region_digest(&facts);
    let last = facts.len() - 1;
    facts[last].bytes[0] ^= 1;
    assert_ne!(before, region_digest(&facts));
}

#[test]
fn a_region_that_does_not_exist_is_refused() {
    let p = profile();
    assert!(region_facts(&p.params, 0).is_err());
    assert!(region_facts(&p.params, p.params.regions + 1).is_err());
}

#[test]
fn the_quota_is_the_target_shared_between_the_regions() {
    assert_eq!(region_quota(20_000, 16), 1_250);
    assert_eq!(region_quota(20_001, 16), 1_250);
    assert_eq!(region_quota(15, 16), 0);
}

#[test]
fn the_cut_falls_at_the_end_of_a_tick_never_inside() {
    let facts = synthetic(&[0, 0, 0, 1, 1, 2]);
    assert_eq!(
        ticks_within(&facts, 1),
        3,
        "one fact asked: the whole tick 0"
    );
    assert_eq!(ticks_within(&facts, 3), 3, "exactly the first tick");
    assert_eq!(
        ticks_within(&facts, 4),
        5,
        "tick 1 is started: it is finished"
    );
    assert_eq!(ticks_within(&facts, 6), 6);
}

#[test]
fn a_zero_quota_keeps_nothing_and_a_large_quota_keeps_everything() {
    let facts = synthetic(&[0, 0, 1]);
    assert_eq!(ticks_within(&facts, 0), 0);
    assert_eq!(ticks_within(&facts, 1_000), 3);
    assert_eq!(ticks_within(&[], 5), 0);
}
