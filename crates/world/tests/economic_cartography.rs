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
    let loaded = starting::load(&repository()).expect("starting world");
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
}
