//! Acceptance tests of the G1 bench: runs `tests/features/`. Step definitions
//! contain no measuring logic; they call the public API of `g1_bench`
//! (see docs/decisions/2026-11-22-workflow-gherkin.md).
//!
//! Traceability of `specs/noyau/banc-g1.md` (the validated feature carries no test
//! identifier): scenario of `banc_g1.feature` that proves each identifier.
//! - BG-T03 (M8): "Une exécution saine est retenue" (one profile, not N seeds: partial).
//! - BG-T04 (M9): same scenario, and "Une exécution parallèle qui diffère ... est exclue".
//! - BG-T05 (M3): "Le rejeu complet reproduit l'état".
//! - BG-T06 (M4): "Le rejeu depuis un instantané égale le rejeu complet".
//! - BG-T07 (BG-I3): "Le rapport consigne profil, machine, version et dispersion" and
//!   "Un profil modifié change le rapport".
//! - BG-T08 (BG-I4): "Une exécution dont la conservation est faussée est exclue".
//! - BG-T09 (M10): "Le débit nécessaire en temps réel est comparé au débit mesuré".
//! - BG-T10 (EN-T28): "Le coût mémoire par entité détruite est rapporté".
//! - BG-T11 (M10): "Chaque palier nomme son facteur limitant".
//! - BG-T12 (BG-I5): "Le rapport ne prononce aucun verdict".

use cucumber::{World as _, given, then, when};
use g1_bench::{BenchError, Fault, Level, Profile, report, run_level, run_scale};
use serde_json::Value;

#[global_allocator]
static ALLOCATOR: g1_bench::CountingAllocator = g1_bench::CountingAllocator;

#[derive(Debug, Default, cucumber::World)]
struct BenchWorld {
    profile_text: String,
    other_text: Option<String>,
    fault: Option<Fault>,
    repetitions: Option<u64>,
    outcome: Option<Result<(Level, Value), BenchError>>,
    other_report: Option<Value>,
    scale: Vec<(Level, Value)>,
    scale_names: Vec<String>,
    memory_limit: Option<u64>,
}

/// A debug build is too slow for the full profiles: the scenarios then read
/// the reduced profile of the same name (the real measures use `--release`).
fn profile_text(name: &str) -> String {
    let dir = if cfg!(debug_assertions) {
        "reduit/"
    } else {
        ""
    };
    std::fs::read_to_string(format!("../../tests/g1-bench/{dir}{name}.json"))
        .unwrap_or_else(|e| panic!("profile {name}: {e}"))
}

fn with_limit(text: &str, limit: Option<u64>) -> String {
    let mut raw: Value = serde_json::from_str(text).unwrap_or(Value::Null);
    if let (Some(n), Some(object)) = (limit, raw.as_object_mut()) {
        object.insert("memory_limit_bytes".into(), n.into());
    }
    raw.to_string()
}

fn run(text: &str, fault: Fault, repetitions: Option<u64>) -> Result<(Level, Value), BenchError> {
    let mut raw: Value = serde_json::from_str(text).unwrap_or(Value::Null);
    if let (Some(n), Some(object)) = (repetitions, raw.as_object_mut()) {
        object.insert("repetitions".into(), n.into());
    }
    let profile = Profile::from_json(&raw.to_string())?;
    let level = run_level(&profile, fault)?;
    let rep = report(&profile, &level);
    Ok((level, rep))
}

impl BenchWorld {
    fn level(&self) -> &Level {
        &self
            .outcome
            .as_ref()
            .expect("a run")
            .as_ref()
            .expect("accepted profile")
            .0
    }
    fn report(&self) -> &Value {
        &self
            .outcome
            .as_ref()
            .expect("a run")
            .as_ref()
            .expect("accepted profile")
            .1
    }
}

#[given(expr = "le profil de charge {string}")]
fn given_profile(world: &mut BenchWorld, name: String) {
    world.profile_text = profile_text(&name);
}

#[given("la conservation volontairement faussée")]
fn given_conservation_fault(world: &mut BenchWorld) {
    world.fault = Some(Fault::Conservation);
}

#[given("un résultat parallèle volontairement différent du résultat séquentiel")]
fn given_determinism_fault(world: &mut BenchWorld) {
    world.fault = Some(Fault::Determinism);
}

#[given("le même profil avec une autre racine de hasard")]
fn given_other_seed(world: &mut BenchWorld) {
    let mut raw: Value = serde_json::from_str(&world.profile_text).expect("profile");
    raw["params"]["seed"] = 2.into();
    world.other_text = Some(raw.to_string());
}

#[given(expr = "les profils de charge {string}, {string} et {string}")]
fn given_three_profiles(world: &mut BenchWorld, a: String, b: String, c: String) {
    world.scale_names = vec![a, b, c];
}

#[given("une limite de mémoire inférieure au besoin du palier")]
fn given_memory_limit(world: &mut BenchWorld) {
    world.memory_limit = Some(1024);
}

#[given("des entités détruites au cours de l'exécution")]
fn given_destroyed_entities(world: &mut BenchWorld) {
    let raw: Value = serde_json::from_str(&world.profile_text).expect("profile");
    assert!(raw["tombstones"]["destroyed_per_region"].as_u64().unwrap() > 0);
}

#[then("le rapport donne le coût mémoire mesuré des pierres tombales par entité détruite")]
fn then_tombstone_cost(world: &mut BenchWorld) {
    let t = &world.report()["tombstones"];
    assert!(t["destroyed"].as_u64().unwrap() > 0);
    let bytes = t["bytes_per_tombstone"].as_i64().expect("measured");
    assert!(bytes > 0, "{bytes}");
}

#[given("un profil de charge sans racine de hasard")]
fn given_profile_without_seed(world: &mut BenchWorld) {
    let mut raw: Value = serde_json::from_str(&profile_text("p1-petit")).expect("profile");
    raw["params"]
        .as_object_mut()
        .expect("params")
        .remove("seed");
    world.profile_text = raw.to_string();
}

#[when("le banc exécute le palier")]
fn when_run(world: &mut BenchWorld) {
    let fault = world.fault.unwrap_or(Fault::None);
    let text = with_limit(&world.profile_text, world.memory_limit);
    world.outcome = Some(run(&text, fault, None));
}

#[when("le banc exécute les trois paliers")]
fn when_run_scale(world: &mut BenchWorld) {
    let profiles: Vec<Profile> = world
        .scale_names
        .iter()
        .map(|n| Profile::from_json(&profile_text(n)).expect("profile"))
        .collect();
    let levels = run_scale(&profiles, Fault::None).expect("scale");
    world.scale = levels
        .into_iter()
        .zip(&profiles)
        .map(|(l, p)| {
            let r = report(p, &l);
            (l, r)
        })
        .collect();
}

#[then(
    "le rapport donne le débit nécessaire en temps réel pour 100 000 entités, avec le facteur de perception"
)]
fn then_required_rate(world: &mut BenchWorld) {
    let load = &world.report()["load"];
    assert!(load["required_milli_facts_per_s"].as_u64().unwrap() > 0);
    assert_eq!(load["perception_factor"], 4);
    assert!(load["entities"].as_u64().is_some());
}

#[then("le rapport donne le rapport entre le débit mesuré en parallèle et ce débit nécessaire")]
fn then_load_ratio(world: &mut BenchWorld) {
    let load = &world.report()["load"];
    assert!(load["measured_parallel_facts_per_s"].as_u64().unwrap() > 0);
    assert!(load["ratio_ppm"].as_u64().unwrap() > 0);
}

#[then(
    "le rapport nomme, pour chaque palier, un facteur limitant parmi calcul, mémoire, stockage et monde jouet"
)]
fn then_limiting(world: &mut BenchWorld) {
    assert_eq!(world.scale.len(), 3);
    for (_, r) in &world.scale {
        let f = r["limiting_factor"].as_str().expect("a limiting factor");
        assert!(
            ["compute", "memory", "storage", "toy_world"].contains(&f),
            "{f}"
        );
    }
}

#[then("le banc s'arrête proprement")]
fn then_stops_cleanly(world: &mut BenchWorld) {
    assert!(world.level().stopped.is_some());
    assert!(world.level().generation.is_none());
}

#[then("le rapport consigne le pic de mémoire et le palier atteint")]
fn then_peak(world: &mut BenchWorld) {
    let r = world.report();
    assert!(r["peak_resident_bytes"].as_u64().is_some());
    assert_eq!(r["stopped"]["reason"], "memory_limit");
    assert!(r["stopped"].get("reached_level").is_some());
}

#[then("l'arrêt n'est pas compté comme un échec du noyau")]
fn then_not_a_failure(world: &mut BenchWorld) {
    assert!(world.level().exclusions.is_empty());
    assert!(world.outcome.as_ref().expect("a run").is_ok());
}

#[when(expr = "le banc exécute le palier avec {int} répétitions")]
fn when_run_repetitions(world: &mut BenchWorld, n: u64) {
    world.repetitions = Some(n);
    world.outcome = Some(run(&world.profile_text, Fault::None, Some(n)));
}

#[when("le banc exécute le palier pour chacun des deux profils")]
fn when_run_both(world: &mut BenchWorld) {
    world.outcome = Some(run(&world.profile_text, Fault::None, None));
    let other = world.other_text.clone().expect("second profile");
    world.other_report = Some(run(&other, Fault::None, None).expect("accepted").1);
}

#[then("le bilan de chaque unité est nul à chaque tick")]
fn then_conserves(world: &mut BenchWorld) {
    assert!(!world.level().exclusions.contains(&"conservation"));
}

#[then("deux exécutions de même racine de hasard donnent des FactLog identiques octet par octet")]
fn then_deterministic(world: &mut BenchWorld) {
    assert!(!world.level().exclusions.contains(&"determinism"));
}

#[then("les durées de l'exécution sont retenues")]
fn then_kept(world: &mut BenchWorld) {
    assert!(world.level().generation.is_some());
}

#[then("les durées de l'exécution sont exclues des mesures")]
fn then_excluded(world: &mut BenchWorld) {
    assert!(world.level().generation.is_none());
    assert!(world.report()["generation"].is_null());
}

#[then("le rapport signale l'échec de conservation")]
fn then_reports_conservation(world: &mut BenchWorld) {
    assert!(
        world.report()["exclusions"]
            .to_string()
            .contains("conservation")
    );
}

#[then("le rapport signale l'échec de déterminisme")]
fn then_reports_determinism(world: &mut BenchWorld) {
    assert!(
        world.report()["exclusions"]
            .to_string()
            .contains("determinism")
    );
}

#[then("le rapport contient le profil, la machine, la version du dépôt et la racine de hasard")]
fn then_report_content(world: &mut BenchWorld) {
    let r = world.report();
    assert_eq!(r["profile"]["name"], "p1-petit");
    assert!(r["profile"]["params"]["seed"].is_u64());
    assert!(r["machine"]["processor"].is_string());
    assert!(r["version"]["commit"].is_string());
}

#[then("chaque mesure de durée porte sa médiane, son minimum et son maximum")]
fn then_stats(world: &mut BenchWorld) {
    let g = &world.report()["generation"];
    let mut stats = vec![&g["sequential"]];
    stats.extend(
        g["parallel_by_threads"]
            .as_object()
            .expect("by threads")
            .values(),
    );
    for s in stats {
        let (min, med, max) = (&s["min_ns"], &s["median_ns"], &s["max_ns"]);
        assert!(min.as_u64() <= med.as_u64() && med.as_u64() <= max.as_u64());
        assert!(min.as_u64().is_some());
    }
}

#[then("une dispersion supérieure à 20 % entre minimum et maximum est signalée")]
fn then_dispersion(world: &mut BenchWorld) {
    let g = &world.report()["generation"]["sequential"];
    let (min, max) = (g["min_ns"].as_u64().unwrap(), g["max_ns"].as_u64().unwrap());
    let flagged = g["dispersion_above_20_percent"].as_bool().expect("flag");
    assert_eq!(flagged, u128::from(max - min) * 100 > 20 * u128::from(min));
}

#[then("le rapport compare chaque mesure à la cible de la feuille de route")]
fn then_targets(world: &mut BenchWorld) {
    let targets = world.report()["targets"]
        .as_array()
        .expect("targets")
        .clone();
    assert!(!targets.is_empty());
    for t in targets {
        assert!(t["target"].is_u64() && t["measured"].is_u64() && t["relation"].is_string());
    }
}

#[then("le rapport ne contient aucun verdict de franchissement de porte")]
fn then_no_verdict(world: &mut BenchWorld) {
    let text = world.report().to_string().to_lowercase();
    for word in ["verdict", "franchi", "passed", "reached_gate", "crossed"] {
        assert!(!text.contains(word), "{word}");
    }
}

#[given("un instantané confronté au FactLog d'une autre région")]
fn given_snapshot_fault(world: &mut BenchWorld) {
    world.fault = Some(Fault::Snapshot);
}

#[then("l'empreinte d'état du rejeu complet égale celle de la génération")]
fn then_full_replay(world: &mut BenchWorld) {
    assert!(!world.level().exclusions.contains(&"replay"));
    assert!(world.level().replay.is_some());
}

#[then("l'empreinte d'état du rejeu depuis un instantané égale celle du rejeu complet")]
fn then_snapshot_replay(world: &mut BenchWorld) {
    assert!(!world.level().exclusions.contains(&"snapshot"));
    assert!(world.level().replay.is_some());
}

#[then("le rapport donne la vitesse de vérification de la chaîne et celle d'application, séparées")]
fn then_verify_apply(world: &mut BenchWorld) {
    let r = &world.report()["replay"];
    assert!(r["verify"]["median_ns"].is_u64() && r["apply"]["median_ns"].is_u64());
    let facts = world.report()["facts"].as_u64().unwrap();
    assert!(facts > 0);
    // Applying a fact copies the region state: it cannot cost nothing, even in the optimized
    // test build, where it takes about 100 ns.
    assert!(r["apply"]["median_ns"].as_u64().unwrap() > facts * 10);
}

#[then(
    "le rapport donne la durée de charge de l'instantané et la vitesse d'application de la suite"
)]
fn then_snapshot_load(world: &mut BenchWorld) {
    let r = &world.report()["replay"];
    assert!(r["snapshot_load"]["median_ns"].is_u64());
    assert!(r["snapshot_suffix_apply"]["median_ns"].is_u64());
    let suffix_facts = r["snapshot_suffix_facts"].as_u64().unwrap();
    assert!(suffix_facts > 0);
    assert!(r["snapshot_suffix_apply"]["median_ns"].as_u64().unwrap() > suffix_facts * 10);
}

#[then("le rejeu depuis l'instantané est refusé")]
fn then_snapshot_refused(world: &mut BenchWorld) {
    assert!(world.level().exclusions.contains(&"snapshot"));
    assert!(!world.level().exclusions.contains(&"replay"));
}

fn prefix_report(world: &BenchWorld) -> &Value {
    &world.report()["replay"]["prefix_verify"]
}

#[then("le rapport donne le nombre de faits du préfixe vérifiés")]
fn then_prefix_facts(world: &mut BenchWorld) {
    let facts = prefix_report(world)["facts"]
        .as_u64()
        .expect("prefix facts");
    assert!(facts > 0);
    assert!(facts < world.report()["facts"].as_u64().unwrap());
}

#[then(
    "le rapport donne la durée de vérification du préfixe en séquentiel et pour chaque nombre de threads du profil"
)]
fn then_prefix_durations(world: &mut BenchWorld) {
    let r = prefix_report(world);
    for key in ["median_ns", "min_ns", "max_ns"] {
        assert!(r["sequential"][key].is_u64(), "sequential {key}");
    }
    let raw: Value = serde_json::from_str(&world.profile_text).expect("profile");
    let counts = raw["thread_counts"].as_array().expect("thread counts");
    assert!(!counts.is_empty());
    for count in counts {
        let entry = &r["parallel_by_threads"][count.to_string()];
        for key in ["median_ns", "min_ns", "max_ns"] {
            assert!(entry[key].is_u64(), "{count} threads {key}");
        }
    }
}

#[then("le rapport donne le facteur d'accélération de la vérification du préfixe")]
fn then_prefix_speedup(world: &mut BenchWorld) {
    let r = prefix_report(world);
    assert!(r["best_threads"].as_u64().unwrap() > 0);
    assert!(r["speedup_ppm"].as_u64().unwrap() > 0);
}

#[then("la vérification du préfixe est refusée")]
fn then_prefix_refused(world: &mut BenchWorld) {
    assert!(world.level().exclusions.contains(&"prefix"));
}

#[then("les durées de la vérification du préfixe sont exclues des mesures")]
fn then_prefix_excluded(world: &mut BenchWorld) {
    assert!(world.level().replay.is_none());
}

#[then("les deux rapports diffèrent par leur profil")]
fn then_reports_differ(world: &mut BenchWorld) {
    let first = world.report()["profile"].clone();
    let second = world.other_report.as_ref().expect("second report")["profile"].clone();
    assert_ne!(first, second);
}

#[then(expr = "le banc refuse avec le motif {string}")]
fn then_refused(world: &mut BenchWorld, reason: String) {
    match world.outcome.as_ref().expect("a run") {
        Err(BenchError::InvalidProfile(_)) => assert_eq!(reason, "profil invalide"),
        other => panic!("expected a refusal, got {:?}", other.as_ref().map(|_| ())),
    }
}

#[then("aucune mesure n'est produite")]
fn then_no_measure(world: &mut BenchWorld) {
    assert!(world.outcome.as_ref().expect("a run").is_err());
}

#[tokio::main]
async fn main() {
    let mut cli = cucumber::cli::Opts::<_, _, _, cucumber::cli::Empty>::parsed();
    if cli.tags_filter.is_none() && cli.re_filter.is_none() {
        cli.tags_filter = Some("not @wip".parse().expect("valid tag expression"));
    }
    BenchWorld::cucumber()
        .fail_on_skipped()
        .with_cli(cli)
        .run_and_exit("tests/features")
        .await;
}
