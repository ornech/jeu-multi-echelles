//! PROVISIONAL(g1-storage): BS-T03 (a), the acceptance harness counts the M12 scenarios that need
//! PostgreSQL and prints the exact line `tools/ligne_m12.sh` requires (plan section 6). No database.
use cucumber::cli::Parser as _;
use g1_storage::m12::{Exclusion, excluded_line, exclusion, split_rule, without_libtest_options};

const FEATURE: &str = "# language: fr\nFonctionnalité: X\n  Contexte ignoré\n\n  @wip\n  Règle: L'écriture durable des faits dans PostgreSQL est mesurée, sans conclure (M12, BG-I5)\n\n    Exemple: A\n      Étant donné une base PostgreSQL jetable nommée \"g1_bench\" sur la boucle locale\n\n    Exemple: B\n      Étant donné des faits écrits dont un octet est altéré\n\n    Exemple: C\n      Étant donné une adresse de base hors de la boucle locale\n      Quand le banc de stockage démarre\n\n    Exemple: D\n      Étant donné une base PostgreSQL nommée \"production\" sur la boucle locale\n      Quand le banc de stockage démarre\n";

#[test]
fn without_a_database_the_scenarios_needing_it_are_counted_not_run() {
    let split = split_rule(FEATURE, false).expect("the rule is found");
    assert_eq!(split.excluded, 2);
    assert!(split.feature.contains("Exemple: C") && split.feature.contains("Exemple: D"));
    assert!(!split.feature.contains("Exemple: A") && !split.feature.contains("Exemple: B"));
    assert!(split.feature.contains("@wip"), "the rule keeps its tag");
    assert!(!split.feature.contains("Contexte ignoré"));
}

#[test]
fn with_a_database_every_scenario_of_the_rule_is_kept() {
    let split = split_rule(FEATURE, true).expect("the rule is found");
    assert_eq!(split.excluded, 0);
    assert!(split.feature.contains("Exemple: A") && split.feature.contains("Exemple: D"));
}

#[test]
fn a_feature_without_the_rule_is_an_error_not_an_empty_run() {
    assert!(split_rule("Fonctionnalité: X\n", false).is_err());
}

#[test]
fn the_line_has_the_exact_wording_the_verifier_copies() {
    assert_eq!(
        excluded_line(&Exclusion::NoConfiguration(6)),
        "M12 non lancés : 6 scénario(s) (exige PostgreSQL ; fichier de configuration absent)"
    );
}

#[test]
fn the_rule_tags_are_read_without_the_at_sign() {
    let split = split_rule(FEATURE, true).expect("the rule is found");
    assert_eq!(split.tags, vec!["wip".to_string()]);
    assert_eq!(split.total, 4);
}

#[test]
fn a_tag_filter_that_drops_the_rule_excludes_every_scenario_of_it() {
    // The default run (`not @wip`) runs none of the 4 scenarios: the line says 4, never 0.
    let split = split_rule(FEATURE, true).expect("the rule is found");
    assert_eq!(exclusion(&split, false), Exclusion::TagFilter(4));
    assert_eq!(
        excluded_line(&Exclusion::TagFilter(4)),
        "M12 non lancés : 4 scénario(s) (écartés par le filtre d'étiquettes)"
    );
}

#[test]
fn a_selected_rule_without_the_database_excludes_the_scenarios_needing_it() {
    let split = split_rule(FEATURE, false).expect("the rule is found");
    assert_eq!(exclusion(&split, true), Exclusion::NoConfiguration(2));
}

#[test]
fn a_selected_rule_with_the_database_excludes_nothing_and_says_so() {
    let split = split_rule(FEATURE, true).expect("the rule is found");
    assert_eq!(exclusion(&split, true), Exclusion::None);
    assert_eq!(
        excluded_line(&Exclusion::None),
        "M12 non lancés : 0 scénario(s) (tous lancés)"
    );
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|a| a.to_string()).collect()
}

#[test]
fn the_libtest_options_the_harness_does_not_know_are_dropped() {
    let given = args(&[
        "acceptance",
        "--ignored",
        "--include-ignored",
        "--nocapture",
        "--test-threads",
        "1",
        "--test-threads=4",
        "--tags",
        "@wip",
    ]);
    assert_eq!(
        without_libtest_options(given),
        args(&["acceptance", "--tags", "@wip"])
    );
}

#[test]
fn the_harness_options_are_kept_in_order() {
    let given = args(&["acceptance", "--tags", "not @wip", "--name", "x"]);
    assert_eq!(without_libtest_options(given.clone()), given);
}

#[test]
fn the_cucumber_parser_accepts_what_remains_of_the_libtest_command() {
    let given = args(&[
        "acceptance",
        "--ignored",
        "--nocapture",
        "--test-threads",
        "1",
    ]);
    let kept = without_libtest_options(given.clone());
    type Opts = cucumber::cli::Opts<
        cucumber::parser::basic::Cli,
        cucumber::runner::basic::Cli,
        cucumber::writer::basic::Cli,
        cucumber::cli::Empty,
    >;
    assert!(Opts::try_parse_from(&kept).is_ok());
    assert!(
        Opts::try_parse_from(&given).is_err(),
        "the raw command is what failed before"
    );
}
