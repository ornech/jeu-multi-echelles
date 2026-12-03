//! Skeleton client: device key handling and intent identifiers. No game rule here.
//! Specification: `specs/noyau/squelette.md`.

pub mod intent_id;
pub mod key;
pub mod params;
pub mod render;
pub mod session;

#[cfg(test)]
mod locale_tests {
    /// The client translates the claimable facts of the demo (A12).
    #[test]
    fn the_french_catalogue_translates_departure_and_arrival() {
        let po =
            std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../locale/fr.po"))
                .unwrap();
        for id in [
            "fact.vessel.departure.occurred",
            "fact.vessel.arrival.occurred",
        ] {
            assert!(po.contains(&format!("msgid \"{id}\"")), "{id}");
        }
    }
}
