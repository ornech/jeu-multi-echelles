use std::path::PathBuf;

use world::starting;

fn repository() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository")
}

#[test]
fn starting_world_imports_the_quantified_economic_cartography() {
    let mut loaded = starting::load(&repository()).expect("starting world");
    let places = loaded.sources.world["lieu"]
        .rows
        .iter()
        .filter(|row| row["etablissement"].is_string())
        .count();
    let market_lines = loaded.sources.world["ligne_de_marche"].rows.len();

    assert_eq!(places, 50);
    assert_eq!(loaded.sources.catalogue["bien"].rows.len(), 22);
    assert!(market_lines > 7, "the cartography must add market lines");
    assert!(
        loaded.sources.world["ligne_de_marche"]
            .rows
            .iter()
            .any(|row| row["source"] == "cartographie-economique-t0.json")
    );
    loaded.kernel.advance_to(10_080).expect("industrial cycle");
    let events: Vec<_> = loaded
        .kernel
        .fact_log()
        .iter()
        .filter_map(|fact| match fact.payload() {
            kernel::FactPayload::Declared(declared)
                if declared.fact.name.starts_with("industry.") =>
            {
                Some(declared.fact.name.as_str())
            }
            _ => None,
        })
        .collect();
    assert!(events.contains(&"industry.cycle.due"));
    assert!(events.contains(&"industry.input.consumed"));
    assert!(events.contains(&"industry.production.applied"));
    let production = loaded
        .kernel
        .fact_log()
        .iter()
        .filter_map(|fact| match fact.payload() {
            kernel::FactPayload::Declared(declared)
                if declared.fact.name == "industry.production.applied" =>
            {
                Some(declared)
            }
            _ => None,
        })
        .next()
        .expect("production projection");
    assert!(
        production.fields["effective_capacity"] <= production.fields["nominal_capacity"],
        "effective capacity cannot exceed nominal capacity"
    );
}
