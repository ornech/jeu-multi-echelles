mod support;

use starting_world::{LoadError, Sources, load};
use support::{replace_once, sources};

fn refusal(sources: &Sources) -> LoadError {
    match load(sources, 42) {
        Err(error) => error,
        Ok(_) => panic!("expected a profession profile refusal"),
    }
}

#[test]
fn valid_profession_profiles_load() {
    assert!(load(&sources(), 42).is_ok());
}

#[test]
fn unusable_name_lists_are_refused() {
    for names in [
        "prenoms = []\nnoms = [\"Martin\"]",
        "prenoms = [\"Alma\"]\nnoms = []",
        "prenoms = [\"Alma\"]",
        "prenoms = [\" \"]\nnoms = [\"Martin\"]",
        "prenoms = [\"Alma\"]\nnoms = [\"Martin2\"]",
        "prenoms = [4]\nnoms = [\"Martin\"]",
    ] {
        let mut data = sources();
        data.names = names.into();
        let error = load(&data, 42).expect_err("unusable names must be refused");
        assert_eq!(error.reason, "genesis.unusable_names");
    }
}

#[test]
fn unreadable_name_data_is_refused() {
    let mut data = sources();
    data.names = "prenoms = [".into();
    let error = load(&data, 42).expect_err("invalid TOML must be refused");
    assert_eq!(error.reason, "genesis.unreadable_file");
    assert!(error.detail.contains("noms-pnj"));
}

#[test]
fn missing_profiles_are_refused() {
    let mut without_org_profile = sources();
    without_org_profile.settlement = replace_once(
        &without_org_profile.settlement,
        "metiers = { commandant",
        "# metiers = { commandant",
    );
    let error = refusal(&without_org_profile);
    assert_eq!(error.reason, "genesis.missing_professions");
    assert!(error.detail.contains("equipage_independant"));

    let mut without_navy_profile = sources();
    without_navy_profile.states = replace_once(
        &without_navy_profile.states,
        "marine_metiers = {",
        "# marine_metiers = {",
    );
    let error = refusal(&without_navy_profile);
    assert_eq!(error.reason, "genesis.missing_professions");
    assert!(error.detail.contains("marine"));
}

#[test]
fn incorrect_or_invalid_profession_counts_are_refused() {
    let mut incorrect_org = sources();
    incorrect_org.settlement = replace_once(
        &incorrect_org.settlement,
        "commandant = 1",
        "commandant = 2",
    );
    let error = refusal(&incorrect_org);
    assert_eq!(error.reason, "genesis.professions_mismatch");
    assert!(error.detail.contains("equipage_independant"));

    let mut incorrect_navy = sources();
    incorrect_navy.states = replace_once(
        &incorrect_navy.states,
        "membre_equipage = 600",
        "membre_equipage = 599",
    );
    let error = refusal(&incorrect_navy);
    assert_eq!(error.reason, "genesis.professions_mismatch");
    assert!(error.detail.contains("marine"));

    let mut negative_count = sources();
    negative_count.settlement = replace_once(
        &negative_count.settlement,
        "commandant = 1",
        "commandant = -1",
    );
    negative_count.settlement = replace_once(
        &negative_count.settlement,
        "navigateur_communicant = 1",
        "navigateur_communicant = 3",
    );
    let error = refusal(&negative_count);
    assert_eq!(error.reason, "genesis.professions_mismatch");

    let mut overflow = sources();
    overflow.settlement = replace_once(
        &overflow.settlement,
        "commandant = 1",
        "commandant = 9223372036854775807",
    );
    assert_eq!(refusal(&overflow).reason, "genesis.professions_mismatch");
}
