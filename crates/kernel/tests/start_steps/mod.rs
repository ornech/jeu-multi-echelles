//! Steps of `monde_de_depart.feature`. The base of every scenario is the real
//! `data/monde-depart/` files; a variant is the same text with one change.

use std::fs;

use cucumber::{given, then, when};
use starting_world::{Amendment, AmendmentLog, Fact, LoadError, Sources, load};

use crate::KernelWorld;

const ROOT: u64 = 42;
const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/monde-depart");
const TYCHO_NAVY: &str = "marine-tycho";

/// State of the starting-world scenarios.
#[derive(Debug, Default)]
pub struct Start {
    sources: Option<Sources>,
    outcome: Option<Result<Vec<Fact>, LoadError>>,
    twice: Option<(Vec<Fact>, Vec<Fact>)>,
    rule_key: Option<(String, String)>,
    amendments: AmendmentLog,
    amendment_refusal: Option<&'static str>,
}

fn read(name: &str) -> String {
    fs::read_to_string(format!("{DATA}/{name}.toml")).expect("starting-world file")
}

fn real_sources() -> Sources {
    Sources {
        places: read("lieux"),
        states: read("etats"),
        families: read("familles"),
        settlement: read("peuplement"),
        attitudes: read("attitudes"),
        names: read("noms-pnj"),
    }
}

/// Replaces `from` by `to`, and fails if the real file no longer contains `from`.
fn replace(text: &str, from: &str, to: &str) -> String {
    assert!(text.contains(from), "the real file has no {from:?}");
    text.replacen(from, to, 1)
}

fn loaded(w: &KernelWorld) -> &[Fact] {
    match w.start.outcome.as_ref().expect("no load") {
        Ok(facts) => facts,
        Err(e) => panic!("load refused: {} ({})", e.reason, e.detail),
    }
}

fn level_name(label: &str) -> &'static str {
    match label {
        "rivalité" => "rivalite",
        "méfiance" => "mefiance",
        "neutralité" => "neutralite",
        "hostilité" => "hostilite",
        "conflit ouvert" => "conflit_ouvert",
        other => panic!("unknown level {other}"),
    }
}

fn level_of(facts: &[Fact], from: &str, to: &str) -> String {
    let fact = facts
        .iter()
        .find(|f| f.kind == "attitude.set" && f.id == format!("{from}>{to}"))
        .unwrap_or_else(|| panic!("no attitude {from}>{to}"));
    fact.fields
        .iter()
        .find(|(k, _)| *k == "level")
        .map(|(_, v)| v.clone())
        .expect("level field")
}

#[given(
    regex = r"^des fichiers de départ où la Lune, Mars, l'orbite terrestre, la ceinture et les vaisseaux totalisent (\d+) habitants$"
)]
#[given(regex = r"^des fichiers de départ où les lieux totalisent (\d+) habitants$")]
fn total_of_places(w: &mut KernelWorld, total: u64) {
    let mut s = real_sources();
    s.places = replace(&s.places, "total = 300000", &format!("total = {total}"));
    w.start.sources = Some(s);
}

#[given(regex = r"^un fichier de peuplement annonçant (\d+) organisations$")]
fn settlement_announcing(w: &mut KernelWorld, total: u64) {
    let mut s = real_sources();
    s.settlement = replace(
        &s.settlement,
        "total_organisations = 2351",
        &format!("total_organisations = {total}"),
    );
    w.start.sources = Some(s);
}

#[given("un type d'organisation sans lieu de siège")]
fn type_without_seat(w: &mut KernelWorld) {
    let mut s = real_sources();
    s.settlement = replace(
        &s.settlement,
        "sieges = { vaisseaux = 1000 }",
        "sieges = {}",
    );
    w.start.sources = Some(s);
}

#[given("un équipage indépendant sans vaisseau")]
fn independent_crew_without_vessel(w: &mut KernelWorld) {
    let mut s = real_sources();
    s.settlement = replace(
        &s.settlement,
        "vaisseaux_total = 1493",
        "vaisseaux_total = 0",
    );
    w.start.sources = Some(s);
}

#[given("une rivalité de Tharsis envers Hellas et une méfiance de Hellas envers Tharsis")]
fn asymmetric_attitudes(w: &mut KernelWorld) {
    w.start.sources = Some(real_sources());
}

#[given("une attitude de Tycho envers Tycho")]
fn attitude_towards_self(w: &mut KernelWorld) {
    let mut s = real_sources();
    s.attitudes
        .push_str("\n[[attitude]]\nde = \"tycho\"\nenvers = \"tycho\"\nniveau = \"neutralite\"\n");
    w.start.sources = Some(s);
}

fn tycho_rule(w: &mut KernelWorld, target: Option<&str>, condition: &str, posture: &str) {
    let mut s = real_sources();
    let target = target
        .map(|t| format!("cible = \"{t}\"\n"))
        .unwrap_or_default();
    s.families.push_str(&format!(
        "\n[[regle_nominative]]\norganisation = \"{TYCHO_NAVY}\"\n{target}condition = \"{condition}\"\nposture = \"{posture}\"\nseuil = 500\n"
    ));
    w.start.sources = Some(s);
    w.start.rule_key = Some((condition.to_string(), posture.to_string()));
}

#[given(
    regex = r"^une règle de la Garde de Tycho : ouvrir le feu face à toute organisation en (hostilité|neutralité)$"
)]
fn fire_rule(w: &mut KernelWorld, level: String) {
    tycho_rule(w, Some(level_name(&level)), "approche", "ouvrir_le_feu");
}

#[given("une règle de la Garde de Tycho : riposter à un tir reçu, quelle que soit l'attitude")]
fn return_fire_rule(w: &mut KernelWorld) {
    tycho_rule(w, None, "tir_recu", "riposter");
}

#[given(regex = r"^un monde chargé où la République de Tycho fixe un droit de douane de (\d+) %$")]
fn loaded_with_duty(w: &mut KernelWorld, percent: i64) {
    loaded_world(w);
    let first = Amendment {
        entity: "tycho".into(),
        field: "customs_duty_permille".into(),
        value: percent * 10,
        author: "chargeur".into(),
        reason: "valeur de départ".into(),
    };
    w.start.amendments.record(first).expect("initial duty");
}

#[given("un monde chargé")]
fn loaded_world(w: &mut KernelWorld) {
    let s = real_sources();
    w.start.outcome = Some(load(&s, ROOT));
    w.start.sources = Some(s);
    loaded(w);
}

#[when("le chargeur traduit les fichiers en faits")]
fn load_once(w: &mut KernelWorld) {
    let s = w.start.sources.as_ref().expect("no sources");
    w.start.outcome = Some(load(s, ROOT));
}

#[when("le monde de départ est chargé")]
fn load_starting_world(w: &mut KernelWorld) {
    let s = w.start.sources.as_ref().expect("no sources");
    let outcome = load(s, ROOT);
    if outcome.is_ok() {
        panic!("starting-world facts are not yet connected to the kernel");
    }
    w.start.outcome = Some(outcome);
}

#[when("le chargeur traduit les fichiers deux fois avec la même racine de hasard")]
fn load_twice(w: &mut KernelWorld) {
    let s = w.start.sources.as_ref().expect("no sources");
    let first = load(s, ROOT).expect("first load");
    let second = load(s, ROOT).expect("second load");
    w.start.twice = Some((first, second));
}

#[when("un fait de modification fixe ce droit à 8 % avec un auteur et un motif")]
fn amend_duty(w: &mut KernelWorld) {
    let amendment = Amendment {
        entity: "tycho".into(),
        field: "customs_duty_permille".into(),
        value: 80,
        author: "JF".into(),
        reason: "test de l'outil".into(),
    };
    w.start.amendment_refusal = w.start.amendments.record(amendment).err();
}

#[when("un fait de modification est soumis sans motif")]
fn amend_without_reason(w: &mut KernelWorld) {
    let amendment = Amendment {
        entity: "tycho".into(),
        field: "customs_duty_permille".into(),
        value: 80,
        author: "JF".into(),
        reason: String::new(),
    };
    w.start.amendment_refusal = w.start.amendments.record(amendment).err();
}

#[then(regex = r#"^le chargement est refusé avec le motif "([^"]+)"$"#)]
fn load_refused(w: &mut KernelWorld, reason: String) {
    match w.start.outcome.as_ref().expect("no load") {
        Ok(_) => panic!("load accepted, refusal {reason} expected"),
        Err(e) => assert_eq!(e.reason, reason, "detail: {}", e.detail),
    }
}

#[then("le chargement du monde est refusé")]
fn starting_world_refused(w: &mut KernelWorld) {
    match w.start.outcome.as_ref().expect("no load") {
        Ok(_) => panic!("a starting world without a vessel was accepted"),
        Err(error) => assert_eq!(error.reason, "affectation-vaisseau-manquant"),
    }
}

#[then("les deux séries de faits sont identiques")]
fn series_identical(w: &mut KernelWorld) {
    let (a, b) = w.start.twice.as_ref().expect("no twice");
    assert_eq!(a, b);
}

#[then(regex = r"^(\d+) organisations sont créées$")]
fn organizations_created(w: &mut KernelWorld, count: usize) {
    let (facts, _) = w.start.twice.as_ref().expect("no twice");
    let n = facts
        .iter()
        .filter(|f| f.kind == "organization.creation")
        .count();
    assert_eq!(n, count);
}

#[then(regex = r#"^l'attitude de (Tharsis|Hellas) envers (Tharsis|Hellas) est "([^"]+)"$"#)]
fn attitude_is(w: &mut KernelWorld, from: String, to: String, level: String) {
    let facts = loaded(w);
    let (from, to) = (from.to_lowercase(), to.to_lowercase());
    assert_eq!(level_of(facts, &from, &to), level_name(&level));
}

#[then(regex = r#"^aucune attitude n'est "conflit ouvert"$"#)]
fn no_open_conflict(w: &mut KernelWorld) {
    let open = loaded(w)
        .iter()
        .filter(|f| f.kind == "attitude.set")
        .any(|f| {
            f.fields
                .iter()
                .any(|(k, v)| *k == "level" && v == "conflit_ouvert")
        });
    assert!(!open);
}

#[then("la règle d'engagement est enregistrée")]
fn rule_recorded(w: &mut KernelWorld) {
    let (condition, posture) = w.start.rule_key.clone().expect("no rule");
    let facts = loaded(w);
    let found = facts.iter().any(|f| {
        f.kind == "engagement_rule.set"
            && f.fields.contains(&("organization", TYCHO_NAVY.to_string()))
            && f.fields.contains(&("condition", condition.clone()))
            && f.fields.contains(&("posture", posture.clone()))
    });
    assert!(found, "no rule {condition}/{posture} for {TYCHO_NAVY}");
}

#[then(regex = r"^le droit de douane lu est de (\d+) %$")]
fn duty_read(w: &mut KernelWorld, percent: i64) {
    assert_eq!(w.start.amendment_refusal, None);
    let value = w.start.amendments.value("tycho", "customs_duty_permille");
    assert_eq!(value, Some(percent * 10));
}

#[then("le fait de modification est dans le journal")]
fn amendment_logged(w: &mut KernelWorld) {
    let entry = w.start.amendments.entries().last().expect("empty log");
    assert_eq!((entry.author.as_str(), entry.value), ("JF", 80));
    assert!(!entry.reason.is_empty());
}

#[then(regex = r#"^il est rejeté avec le motif "([^"]+)"$"#)]
fn amendment_rejected(w: &mut KernelWorld, reason: String) {
    assert_eq!(w.start.amendment_refusal, Some(reason.as_str()));
}
