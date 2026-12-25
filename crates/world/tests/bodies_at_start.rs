//! PO-T11 (`specs/noyau/positions-orbitales.md`, sections 3.1 to 3.3): the reference world
//! loads its bodies and attaches B1, and a body row without status or source is refused.

use std::path::Path;

use kernel::{EntityId, FactPayload, Kernel};
use world::{Cause, Layout, Sources, load_sources, read_sources};

/// The station B1 of the reference world (`data/monde-reference/lieu.json`).
const B1: u64 = 1;

fn sources() -> Sources {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    read_sources(&Layout::under(&root)).expect("the files are readable")
}

fn world() -> Kernel {
    load_sources("r1", &sources()).expect("the reference world loads")
}

#[test]
fn po_t11_the_reference_world_loads_its_bodies_and_attaches_its_stations() {
    let kernel = world();
    let bodies: Vec<(&str, Option<&str>)> = kernel
        .fact_log()
        .iter()
        .filter_map(|f| match f.payload() {
            FactPayload::SpaceBodyDefined {
                body, central_body, ..
            } => Some((body.as_str(), central_body.as_deref())),
            _ => None,
        })
        .collect();
    // Each body after its central body, then by identifier
    // (specs/noyau/positions-des-etablissements.md, section 3.1).
    assert_eq!(
        bodies,
        [
            ("sun", None),
            ("ceres", Some("sun")),
            ("earth", Some("sun")),
            ("hygiea", Some("sun")),
            ("jupiter", Some("sun")),
            ("mars", Some("sun")),
            ("mercury", Some("sun")),
            ("neptune", Some("sun")),
            ("pallas", Some("sun")),
            ("saturn", Some("sun")),
            ("uranus", Some("sun")),
            ("venus", Some("sun")),
            ("vesta", Some("sun")),
            ("deimos", Some("mars")),
            ("moon", Some("earth")),
            ("phobos", Some("mars")),
            ("sat-501", Some("jupiter")),
            ("sat-502", Some("jupiter")),
            ("sat-503", Some("jupiter")),
            ("sat-504", Some("jupiter")),
            ("sat-606", Some("saturn")),
            ("sat-801", Some("neptune"))
        ]
    );
    let attached: Vec<(EntityId, &str)> = kernel
        .fact_log()
        .iter()
        .filter_map(|f| match f.payload() {
            FactPayload::PlaceBodyDeclared { place, body, .. } => Some((*place, body.as_str())),
            _ => None,
        })
        .collect();
    assert_eq!(attached, [(EntityId(B1), "deimos"), (EntityId(42), "mars")]);
    // At time 0, B1 stands where the circle of its moon puts it: at its radius of the centre.
    let point = kernel
        .place_position(EntityId(B1), 0)
        .expect("B1 is attached");
    let radius = i128::from(point.x_m).pow(2) + i128::from(point.y_m).pow(2);
    assert!(radius.isqrt().abs_diff(23_458_413) <= 10, "{point:?}");
}

#[test]
fn po_t11_a_body_row_without_status_or_source_is_refused() {
    for column in ["statut", "source"] {
        let mut sources = sources();
        let table = sources.catalogue.get_mut("corps").expect("the bodies");
        table.rows[0].as_object_mut().expect("a row").remove(column);
        let error = load_sources("r1", &sources).expect_err("refused");
        assert_eq!(error.cause, Cause::ValueWithoutStatusOrSource);
        let at = error.location.expect("a location");
        assert!(at.file.ends_with("corps.json"));
        assert_eq!(at.column.as_deref(), Some(column));
    }
}

/// VP-T01 (`specs/noyau/vue-pilote.md`, section 3.1): every body of the catalogue has a positive
/// mean radius, with its status and source, and its definition fact carries that radius.
#[test]
fn vp_t01_every_body_carries_its_mean_radius() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = std::fs::read_to_string(root.join("data/catalogue/corps.json")).expect("the bodies");
    let rows: Vec<serde_json::Value> = serde_json::from_str(&text).expect("a table");
    let kernel = world();
    let defined: Vec<(String, i64)> = kernel
        .fact_log()
        .iter()
        .filter_map(|f| match f.payload() {
            FactPayload::SpaceBodyDefined {
                body,
                mean_radius_m,
                ..
            } => Some((body.clone(), *mean_radius_m)),
            _ => None,
        })
        .collect();
    assert_eq!(defined.len(), rows.len());
    for row in &rows {
        let id = row["id"].as_str().expect("an id");
        let radius = row["rayon_moyen"].as_i64().expect("a mean radius");
        assert!(radius > 0, "{id}");
        assert!(
            row["statut"].is_string() && row["source"].is_string(),
            "{id}"
        );
        assert!(defined.contains(&(id.to_string(), radius)), "{id}");
    }
}
