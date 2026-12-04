//! The presence convention of the loader (`specs/noyau/presence-a-bord.md`, section 3.2): PA-T10.
//! No genre is named: the absent one is made up from the plans, the repeated one found in them.

use std::collections::BTreeMap;
use std::path::Path;

use kernel::FactPayload;
use serde_json::Value;
use world::{Cause, Layout, Sources, build_facts, load_sources, read_sources};

fn sources() -> Sources {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    read_sources(&Layout::under(&root)).expect("the files are readable")
}

fn starting_genre(s: &mut Sources) -> &mut Value {
    &mut s
        .catalogue
        .get_mut("convention_de_presence")
        .expect("the presence convention")
        .rows[0]["genre_de_depart"]
}

/// The genres of the plans of the reference classes, with their count in each plan.
fn genres(s: &Sources) -> Vec<BTreeMap<String, usize>> {
    build_facts(s)
        .expect("the reference data loads")
        .iter()
        .filter_map(|fact| match fact {
            FactPayload::VesselClassDefined { plan, .. } => {
                let mut counts = BTreeMap::new();
                for piece in &plan.pieces {
                    *counts.entry(piece.kind.clone()).or_insert(0) += 1;
                }
                Some(counts)
            }
            _ => None,
        })
        .collect()
}

fn refusal(s: &Sources) -> Cause {
    load_sources("r1", s).expect_err("refused").cause
}

/// PA-T10: a starting genre absent from the plan of a class, or there twice, is refused.
#[test]
fn pa_t10_an_ambiguous_starting_genre_is_refused() {
    let mut s = sources();
    let plans = genres(&s);
    assert!(!plans.is_empty(), "the reference data defines classes");
    let absent: String = plans
        .iter()
        .flat_map(BTreeMap::keys)
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join("_");
    *starting_genre(&mut s) = Value::from(absent);
    assert_eq!(refusal(&s), Cause::PresenceStartAmbiguous);
    let repeated = plans
        .iter()
        .flat_map(|counts| counts.iter().filter(|(_, n)| **n > 1).map(|(g, _)| g))
        .next()
        .expect("a genre present twice in a plan")
        .clone();
    *starting_genre(&mut s) = Value::from(repeated);
    assert_eq!(refusal(&s), Cause::PresenceStartAmbiguous);
    assert_eq!(
        Cause::PresenceStartAmbiguous.id(),
        "world.presence_start_ambiguous"
    );
}
