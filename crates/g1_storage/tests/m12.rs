//! PROVISIONAL(g1-storage): BS-T03 (a), the acceptance harness counts the M12 scenarios that need
//! PostgreSQL and prints the exact line `tools/ligne_m12.sh` requires (plan section 6). No database.
use g1_storage::m12::{excluded_line, split_rule};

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
    let variable = ["G1_PG", "URL"].join("_");
    assert_eq!(
        excluded_line(6),
        format!("M12 non lancés : 6 scénario(s) (exige PostgreSQL ; {variable} absent)")
    );
}
