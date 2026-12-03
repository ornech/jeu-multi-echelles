mod support;

use starting_world::load;
use support::{replace_once, sources};

#[test]
fn independent_crews_without_enough_vessels_are_refused() {
    let mut data = sources();
    data.settlement = replace_once(
        &data.settlement,
        "vaisseaux_total = 1493",
        "vaisseaux_total = 1492",
    );
    let error = match load(&data, 42) {
        Err(error) => error,
        Ok(_) => panic!("a crew without a vessel must be refused"),
    };
    assert_eq!(error.reason, "genesis.independent_crew_without_vessel");
    assert!(error.detail.contains("equipage_independant"));
}

#[test]
fn missing_simplification_metadata_is_refused() {
    let mut data = sources();
    data.settlement = replace_once(
        &data.settlement,
        "provisoire = \"affectation_par_siege_et_vaisseau_independant\"",
        "# provisoire = \"affectation_par_siege_et_vaisseau_independant\"",
    );
    let error = match load(&data, 42) {
        Err(error) => error,
        Ok(_) => panic!("missing provisional metadata must be refused"),
    };
    assert_eq!(error.reason, "genesis.missing_field");
    assert_eq!(error.detail, "provisoire");
}

#[test]
fn unknown_location_mode_is_refused() {
    let mut data = sources();
    data.settlement = replace_once(
        &data.settlement,
        "equipage_independant = \"vaisseau_de_l_equipage\"",
        "equipage_independant = \"inconnu\"",
    );
    let error = match load(&data, 42) {
        Err(error) => error,
        Ok(_) => panic!("unknown location mode must be refused"),
    };
    assert_eq!(error.reason, "genesis.invalid_location_mode");
    assert!(error.detail.contains("equipage_independant"));
}
