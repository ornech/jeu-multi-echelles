//! The series of a rule file (`specs/noyau/series-des-regles.md`, SE-T09). Every name and value
//! here is test data.

use kernel::{Incomplete, SeriesDeclaration, TypeRef};
use rule_loader::load;

const RULE: &str = r#"key = "test_series"
version = 1
entry_tick = 0
type = "dynamic"
reads = ["asked_station"]
writes = ["mean"]
consumes = ["test.asked@1", "test.sold@1"]
trigger = "test.asked@1"
[source]
key = "test"
status = "DÉCISION DE CONCEPTION"
[[parameters]]
name = "week_ms"
value = 604800000
unit = "milliseconde du monde"
status = "DÉCISION DE CONCEPTION"
provisional = false
[[parameters]]
name = "year_weeks"
value = 52
unit = "semaine"
status = "DÉCISION DE CONCEPTION"
provisional = false
[[series]]
name = "year_price"
fact = "test.sold@1"
keys = ["station"]
value = "price"
weight = "quantity"
period = "week_ms"
window = "year_weeks"
incomplete = "wait"
[[steps]]
name = "mean"
expr = "floor_div(lookup(year_price_amount, asked_station), lookup(year_price_quantity, asked_station)) + year_price_periods"
[[emissions]]
fact = "test.computed@1"
fields = { mean = "mean" }
"#;

fn with(old: &str, new: &str) -> String {
    assert!(RULE.contains(old), "{old}");
    RULE.replacen(old, new, 1)
}

#[test]
fn se_t09_a_conforming_file_gives_its_series() {
    let rule = load(RULE).expect("loadable");
    let expected = SeriesDeclaration {
        name: "year_price".into(),
        fact: TypeRef {
            name: "test.sold".into(),
            version: 1,
        },
        keys: vec!["station".into()],
        value: "price".into(),
        weight: Some("quantity".into()),
        period: "week_ms".into(),
        window: "year_weeks".into(),
        incomplete: Incomplete::Wait,
    };
    assert_eq!(rule.series, vec![expected]);
    // The weight is optional, the other behaviour is `partial`.
    let text = with("weight = \"quantity\"\n", "").replace("\"wait\"", "\"partial\"");
    let rule = load(&text).expect("loadable");
    assert_eq!(rule.series[0].weight, None);
    assert_eq!(rule.series[0].incomplete, Incomplete::Partial);
}

#[test]
fn se_t09_each_refusal_names_its_cause() {
    let cases = [
        (with("incomplete = \"wait\"\n", ""), "champ_manquant"),
        (with("window = \"year_weeks\"\n", ""), "champ_manquant"),
        (
            with("keys = [\"station\"]", "keys = [\"station\"]\nother = 1"),
            "champ_inconnu",
        ),
        (with("\"wait\"", "\"never\""), "champ_invalide"),
        (with("keys = [\"station\"]", "keys = []"), "champ_invalide"),
        (
            with("keys = [\"station\"]", "keys = \"station\""),
            "champ_invalide",
        ),
        (
            with("name = \"year_price\"", "name = \"Year\""),
            "champ_invalide",
        ),
        (
            with("period = \"week_ms\"", "period = \"asked_station\""),
            "nom_non_declare",
        ),
        (
            with("window = \"year_weeks\"", "window = \"nowhere\""),
            "nom_non_declare",
        ),
        (
            with(
                "reads = [\"asked_station\"]",
                "reads = [\"asked_station\", \"year_price_periods\"]",
            ),
            "nom_en_double",
        ),
        (
            with("name = \"year_weeks\"", "name = \"year_price_amount\"")
                .replace("window = \"year_weeks\"", "window = \"year_price_amount\""),
            "nom_en_double",
        ),
        (
            with("name = \"mean\"", "name = \"year_price_quantity\""),
            "nom_en_double",
        ),
        (
            with(
                "[[steps]]",
                "[[series]]\nname = \"year_price\"\nfact = \"test.sold@1\"\n\
                 keys = [\"station\"]\nvalue = \"price\"\nperiod = \"week_ms\"\n\
                 window = \"year_weeks\"\nincomplete = \"wait\"\n[[steps]]",
            ),
            "nom_en_double",
        ),
        (
            with("[\"test.asked@1\", \"test.sold@1\"]", "[\"test.asked@1\"]"),
            "serie_type_non_lu",
        ),
        // An emission cites a series through a step only.
        (
            with(
                "fields = { mean = \"mean\" }",
                "fields = { mean = \"year_price_periods\" }",
            ),
            "sortie_inconnue",
        ),
    ];
    for (i, (text, code)) in cases.into_iter().enumerate() {
        let error = load(&text).expect_err("refused");
        assert_eq!(error.cause.code(), code, "case {i}: {error:?}");
    }
}
