//! Guard of the loading chain (plan of 2026-12-03, `docs/feuille-de-route.md`, step 6): every
//! fact the world loader submits to the kernel has its schema in `schemas/facts/`, at its version.

use std::collections::BTreeSet;
use std::path::Path;

use kernel::Fact;
use world::{Layout, load};

#[test]
fn every_loaded_fact_type_has_its_schema() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let kernel = load("r1", &Layout::under(&root)).expect("the reference world loads");
    let missing: BTreeSet<String> = kernel
        .fact_log()
        .iter()
        .map(Fact::payload)
        .map(|payload| format!("{}.v{}", payload.fact_type(), payload.type_version()))
        .filter(|name| {
            !root
                .join(format!("schemas/facts/{name}.schema.json"))
                .is_file()
        })
        .collect();
    assert!(
        missing.is_empty(),
        "fact types without a schema: {missing:?}"
    );
}
