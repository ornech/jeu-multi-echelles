//! The zero state of the starting world (`specs/noyau/genese-du-monde-de-depart.md`): the rows
//! `starting_world` develops are checked, then imported without any fact of creation; the
//! checkpoint of tick 0 carries a fingerprint the audit compares (GE-T01, GE-T02, GE-T04,
//! GE-T07 and the audit of section 4).

#[path = "common/crewed.rs"]
mod crewed;

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use kernel::{EntityId, Intent, IntentBody, Kernel, KernelSnapshot, Payload, RoomOf, VesselState};
use serde_json::Value;
use world::{Layout, LoadError, Sources, audit_zero_state, load_zero_state, read_sources};

const ROOT: u64 = 42;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The files of the starting world, as `starting_world` reads them.
fn starting_files() -> starting_world::Sources {
    starting_world::Sources::read(
        &repo().join("data/monde-depart"),
        &repo().join("data/catalogue"),
    )
    .expect("the starting-world files")
}

/// The catalogue of the repository and the rows of the starting world drawn from `root`.
fn sources(root: u64) -> Sources {
    let rows = starting_world::load(&starting_files(), root).expect("the starting world develops");
    read_sources(&Layout::under(&repo()))
        .expect("the files are readable")
        .with_world_rows(rows)
}

fn rows(sources: &Sources, table: &str) -> Vec<Value> {
    sources
        .world
        .get(table)
        .map(|t| t.rows.clone())
        .unwrap_or_default()
}

/// The starting world, imported once for the tests that only read it.
fn imported() -> &'static (Sources, Kernel, KernelSnapshot) {
    static WORLD: OnceLock<(Sources, Kernel, KernelSnapshot)> = OnceLock::new();
    WORLD.get_or_init(|| {
        let sources = sources(ROOT);
        let (kernel, snapshot) = load_zero_state("r1", &sources).expect("the zero state enters");
        (sources, kernel, snapshot)
    })
}

/// GE-T02: the definitions of the catalogue, then one checkpoint, and no creation.
#[test]
fn ge_t02_the_log_holds_the_definitions_then_one_checkpoint() {
    let (_, kernel, snapshot) = imported();
    let facts = kernel.fact_log().facts();
    let last = facts.last().expect("a checkpoint");
    assert!(last.payload().as_checkpoint().is_some());
    assert_eq!(last.id(), snapshot.checkpoint_id());
    let objects = [
        "organization.declared",
        "place.authority.declared",
        "place.body.declared",
        "vessel.crew.member.assigned",
        "character.initial_affiliation.assigned",
        "vessel.tank.filled",
        "vessel.holding.started",
    ];
    for fact in &facts[..facts.len() - 1] {
        assert!(!fact.payload().is_creation(), "{}", fact.fact_type());
        assert!(!objects.contains(&fact.fact_type()), "{}", fact.fact_type());
        assert!(fact.payload().as_checkpoint().is_none());
    }
    assert!(facts.iter().all(|f| f.tick() == 0));
}

/// A port's effective plan is a fact of the shared world: the same content survives replay,
/// and a second visit cannot replace it with a new draw.
#[test]
fn a_materialized_place_keeps_its_layout_after_replay() {
    let (sources, zero, snapshot) = imported();
    let place = rows(sources, "lieu")
        .into_iter()
        .find(|row| row["etablissement"] == "kourou")
        .expect("the establishment");
    let place = EntityId(place["id"].as_u64().unwrap());
    let mut kernel = zero.clone();
    let layout = r#"{"id":"kourou","modules":[{"id":0}]}"#;
    assert!(kernel.place_layout(place).is_none());
    let before = kernel.fact_log().len();
    assert_eq!(
        kernel.materialize_place_layout(1, EntityId(u64::MAX), "places/1".into(), layout.into()),
        Err(kernel::SubmitError::PlaceUnknown)
    );
    assert_eq!(kernel.fact_log().len(), before);
    let recorded = kernel
        .materialize_place_layout(1, place, "places/1".into(), layout.into())
        .expect("first detail is recorded");
    assert_eq!(recorded.fact_type(), "place.layout.materialized");
    assert_eq!(kernel.place_layout(place), Some(("places/1", layout)));
    let before_repeat = kernel.fact_log().len();
    assert_eq!(
        kernel.materialize_place_layout(2, place, "places/2".into(), "{}".into()),
        Err(kernel::SubmitError::PlaceAlreadyMaterialized)
    );
    assert_eq!(kernel.fact_log().len(), before_repeat);
    let log = kernel.fact_log().clone();
    let head = log.head();
    let replayed = Kernel::restore(snapshot, log, head).expect("the run resumes");
    assert_eq!(replayed.place_layout(place), Some(("places/1", layout)));
    // The plan every view reads is the one recorded, before and after the replay.
    let plan: Value = serde_json::from_str(layout).unwrap();
    assert_eq!(kernel.place_plan(place), Some(&plan));
    assert_eq!(replayed.place_plan(place), Some(&plan));
}

#[test]
fn every_starting_place_controller_reaches_the_kernel() {
    let (sources, kernel, _) = imported();
    let organization_rows = rows(sources, "organisation");
    let organizations: std::collections::BTreeMap<&str, EntityId> = organization_rows
        .iter()
        .map(|row| {
            (
                row["nom"].as_str().expect("an organization name"),
                EntityId(row["id"].as_u64().expect("an organization id")),
            )
        })
        .collect();
    let base = starting_world::ORBIT_ID_BASE as u64;
    for place in rows(sources, "lieu") {
        let id = EntityId(place["id"].as_u64().expect("a place id"));
        // Nobody holds the empty centre of a body to orbit.
        if id.0 >= base {
            assert_eq!(kernel.station_organization(id), None);
            continue;
        }
        let authority = place["organisation_au_pouvoir"]
            .as_str()
            .expect("a place controller");
        assert_eq!(
            kernel.station_organization(id),
            Some(organizations[authority])
        );
    }
}

#[test]
fn a_reported_hit_records_one_fact_for_a_crew_member_in_the_same_room() {
    // The full starting world, the player among a crew: the played character carries its starting weapon.
    let world = world::starting::load_files(&repo(), &crewed::sources(&repo()))
        .expect("the starting world loads");
    let sources = &world.sources;
    let mut kernel = world.kernel;
    let attacker = kernel
        .controlled_character("compte-test")
        .expect("played character");
    let RoomOf::InRoom { vessel, room } = kernel.room_of(attacker) else {
        panic!("the played character is aboard")
    };
    let place = rows(sources, "vaisseau")
        .iter()
        .find(|ship| ship["id"] == vessel.0)
        .expect("the vessel")["constituer_lieu"]
        .as_u64()
        .unwrap();
    let crew: Vec<EntityId> = rows(sources, "personnage")
        .iter()
        .filter(|person| person["se_trouver_personnage"].as_u64() == Some(place))
        .map(|person| EntityId(person["id"].as_u64().unwrap()))
        .collect();
    let (member, target) = crew
        .iter()
        .enumerate()
        .find(|(_, id)| {
            **id != attacker
                && kernel.room_of(**id)
                    == (RoomOf::InRoom {
                        vessel,
                        room: room.clone(),
                    })
        })
        .map(|(index, id)| (index as u64 + 1, *id))
        .expect("a crew member in the same room");
    let intent = Intent {
        intent_id: "hit-1".into(),
        character: attacker,
        session_character: attacker,
        body: IntentBody::ProjectileHit { member },
    };
    let fact = kernel.submit_intent(1, &intent).expect("hit accepted");
    assert_eq!(fact.fact_type(), "character.projectile.hit");
    assert_eq!(fact.tick(), 1);
    match fact.payload() {
        kernel::FactPayload::Declared(hit) => {
            assert_eq!(hit.fields["target"], target.0 as i64);
            assert_eq!(hit.fields["attacker"], attacker.0 as i64);
        }
        other => panic!("{other:?}"),
    }
    assert!(matches!(
        kernel.intent_status(&intent),
        kernel::IntentStatus::Same(_)
    ));

    let before = kernel.fact_log().len();
    for (name, member, reason) in [
        (
            "unknown",
            crew.len() as u64 + 1,
            "projectile.unknown_target",
        ),
        (
            "self",
            crew.iter().position(|id| *id == attacker).unwrap() as u64 + 1,
            "projectile.self_target",
        ),
    ] {
        let refused = Intent {
            intent_id: format!("hit-{name}"),
            character: attacker,
            session_character: attacker,
            body: IntentBody::ProjectileHit { member },
        };
        assert_eq!(
            kernel.submit_intent(1, &refused).unwrap_err().reason(),
            reason
        );
        assert_eq!(kernel.fact_log().len(), before);
    }
    let elsewhere = crew
        .iter()
        .position(|id| {
            *id != attacker
                && kernel.room_of(*id)
                    != (RoomOf::InRoom {
                        vessel,
                        room: room.clone(),
                    })
        })
        .expect("a crew member in another room") as u64
        + 1;
    let refused = Intent {
        intent_id: "hit-elsewhere".into(),
        character: attacker,
        session_character: attacker,
        body: IntentBody::ProjectileHit { member: elsewhere },
    };
    assert_eq!(
        kernel.submit_intent(1, &refused).unwrap_err().reason(),
        "projectile.target_elsewhere"
    );
    assert_eq!(kernel.fact_log().len(), before);
}

#[test]
fn a_counter_clerk_dies_after_three_hits_and_stays_dead_after_rebuild() {
    let (sources, world, snapshot) = imported();
    let mut kernel = world.clone();
    let attacker = kernel
        .controlled_character("compte-test")
        .expect("played character");
    let station = kernel
        .delivery_station_for_character(attacker)
        .expect("station");
    let counter = kernel.station_counter(station).expect("station counter");
    assert_eq!(kernel.clerk_hp(counter), Some(3));
    let foreign = rows(sources, "lieu")
        .iter()
        .filter_map(|row| row["id"].as_u64().map(EntityId))
        .find(|id| *id != station && kernel.station_counter(*id).is_some())
        .and_then(|id| kernel.station_counter(id))
        .expect("another station counter");
    let wrong = Intent {
        intent_id: "wrong-clerk".into(),
        character: attacker,
        session_character: attacker,
        body: IntentBody::ClerkHit { counter: foreign },
    };
    assert_eq!(
        kernel.submit_intent(1, &wrong).unwrap_err().reason(),
        "projectile.unknown_target"
    );
    assert_eq!(kernel.clerk_hp(foreign), Some(3));
    for (number, expected) in [(1, 2), (2, 1), (3, 0)] {
        let intent = Intent {
            intent_id: format!("clerk-hit-{number}"),
            character: attacker,
            session_character: attacker,
            body: IntentBody::ClerkHit { counter },
        };
        let fact = kernel
            .submit_intent(number, &intent)
            .expect("clerk hit accepted");
        assert_eq!(fact.fact_type(), "commerce.clerk.hit");
        assert_eq!(kernel.clerk_hp(counter), Some(expected));
        assert!(matches!(
            kernel.intent_status(&intent),
            kernel::IntentStatus::Same(_)
        ));
    }
    let refused = Intent {
        intent_id: "clerk-hit-four".into(),
        character: attacker,
        session_character: attacker,
        body: IntentBody::ClerkHit { counter },
    };
    let before = kernel.fact_log().len();
    assert_eq!(
        kernel.submit_intent(4, &refused).unwrap_err().reason(),
        "projectile.target_dead"
    );
    assert_eq!(kernel.fact_log().len(), before);
    let log = kernel.fact_log().clone();
    let restored = Kernel::restore(snapshot, log.clone(), log.head()).expect("restored world");
    assert_eq!(restored.clerk_hp(counter), Some(0));
}

/// GE-T04: every vessel where its row says, moored at its dock or holding.
#[test]
fn ge_t04_every_vessel_is_where_its_row_says() {
    let (sources, kernel, _) = imported();
    let vessels = rows(sources, "vaisseau");
    assert!(!vessels.is_empty());
    let mut moored = 0;
    for v in &vessels {
        let id = EntityId(v["id"].as_u64().expect("an id"));
        match (v["amarrer"].as_u64(), v["attendre"].as_u64()) {
            (Some(station), None) => {
                moored += 1;
                assert_eq!(kernel.moored_at(id), Some(EntityId(station)));
                let dock = v["amarrer_numero_de_dock"].as_u64().expect("a dock");
                assert_eq!(kernel.dock_of(id).map(u64::from), Some(dock));
            }
            (None, Some(station)) => assert_eq!(
                kernel.vessel_state(id),
                Ok(VesselState::Holding {
                    station: EntityId(station)
                })
            ),
            _ => panic!("vessel {id:?} is not in one position"),
        }
    }
    assert!(moored > 0 && moored < vessels.len());
}

/// GE-T04, GE-T05: each tank full, each member aboard and in its trade.
#[test]
fn ge_t05_tanks_are_full_and_members_aboard() {
    let (sources, kernel, _) = imported();
    for tank in rows(sources, "plein_initial") {
        let vessel = EntityId(tank["vaisseau"].as_u64().expect("a vessel"));
        let quantity = tank["quantite"].as_i64().expect("a quantity");
        assert_eq!(kernel.fuel_on_board(vessel, 0), Ok(quantity));
    }
    let crews: Vec<Value> = rows(sources, "equipage");
    for member in rows(sources, "personnage") {
        let id = EntityId(member["id"].as_u64().expect("an id"));
        let place = member["se_trouver_personnage"].as_u64().expect("a place");
        assert_eq!(kernel.location_of(id), Some(EntityId(place)));
        let crew = crews
            .iter()
            .find(|c| c["id"] == member["appartenir_equipage"])
            .expect("a crew");
        let organization = EntityId(crew["preter_allegeance_equipage"].as_u64().expect("an org"));
        assert_eq!(
            kernel.initial_affiliation_of(id),
            Some((organization, member["metier"].as_str().expect("a trade")))
        );
    }
}

/// GE-T01 and the audit: the same files and root give the same fingerprint; files changed
/// since are refused with their reason.
#[test]
fn ge_t01_the_audit_compares_the_fingerprint() {
    let (_, _, snapshot) = imported();
    let recorded = snapshot.state_hash().to_hex();
    audit_zero_state("r1", &sources(ROOT), &recorded).expect("the same zero state");
    let mut changed = sources(ROOT);
    let vessel = &mut changed.world.get_mut("vaisseau").expect("vessels").rows[0];
    vessel["nom"] = Value::from(format!("{}-bis", vessel["nom"].as_str().expect("a name")));
    let refusal: LoadError =
        audit_zero_state("r1", &changed, &recorded).expect_err("another zero state");
    assert_eq!(refusal.cause.id(), "genesis.zero_state_mismatch");
}

/// GE-T07: a vessel of the zero state leaves by an ordinary fact.
#[test]
fn ge_t07_a_moored_vessel_of_the_zero_state_leaves_by_a_fact() {
    let (sources, kernel, _) = imported();
    let mut kernel = kernel.clone();
    let vessel = rows(sources, "vaisseau")
        .into_iter()
        .find(|v| v["amarrer"].is_u64())
        .expect("a moored vessel");
    let id = EntityId(vessel["id"].as_u64().expect("an id"));
    let station = vessel["amarrer"].as_i64().expect("a station");
    let before = kernel.fact_log().len();
    // A flight goes to another body around the same center: the first such establishment.
    let departed = rows(sources, "lieu")
        .iter()
        .filter(|p| p["se_rattacher"].is_string())
        .filter_map(|p| p["id"].as_i64())
        .filter(|p| *p != station)
        .find_map(|destination| {
            let mut fields = std::collections::BTreeMap::new();
            fields.insert("vessel_id".to_string(), i64::try_from(id.0).expect("an id"));
            fields.insert("destination".to_string(), destination);
            fields.insert("acceleration".to_string(), 1);
            kernel
                .inject_source_fact(
                    1,
                    kernel::Emitter::WorldEngine,
                    kernel::TypeRef {
                        name: "vessel.destination.programmed".to_string(),
                        version: 1,
                    },
                    fields,
                )
                .ok()
        });
    assert!(departed.is_some(), "a departure");
    assert_eq!(kernel.moored_at(id), None);
    assert!(kernel.fact_log().len() > before);
}

/// PE-T08 (`specs/noyau/positions-des-etablissements.md`, section 3.3): each establishment is
/// anchored as its `position` says, at the distance the row of its body gives, and the kernel
/// puts it there.
#[test]
fn pe_t08_every_establishment_stands_where_its_position_says() {
    let (sources, kernel, _) = imported();
    let text = std::fs::read_to_string(repo().join("data/monde-depart/lieux.toml"))
        .expect("the establishments");
    let file: toml::Table = text.parse().expect("a table");
    let bodies: Vec<Value> = serde_json::from_str(
        &std::fs::read_to_string(repo().join("data/catalogue/corps.json")).expect("the bodies"),
    )
    .expect("rows");
    let body_row = |id: &str| {
        bodies
            .iter()
            .find(|b| b["id"] == id)
            .unwrap_or_else(|| panic!("{id}"))
    };
    let places = rows(sources, "lieu");
    let establishments = file["etablissement"].as_array().expect("establishments");
    assert!(!establishments.is_empty());
    for e in establishments {
        let id = e["id"].as_str().expect("an id");
        let row = places
            .iter()
            .find(|p| p["etablissement"] == id)
            .unwrap_or_else(|| panic!("{id}: no place"));
        let body = body_row(row["se_rattacher"].as_str().expect("a body"));
        let position = e["position"].as_table().expect("a position");
        let (anchor, column, angle) = match position["forme"].as_str().expect("a form") {
            "sol" => ("rotation", "rayon_moyen", None),
            "synchrone" => ("rotation", "rayon_synchrone", None),
            "lagrange" if position["point"].as_str() == Some("L1") => {
                ("alignment", "distance_l1", Some(180_000_000_000_i64))
            }
            "lagrange" => ("alignment", "distance_l2", Some(0)),
            other => panic!("{id}: {other}"),
        };
        assert_eq!(row["se_rattacher_ancrage"], anchor, "{id}");
        let distance = body[column].as_i64().expect("a distance");
        assert_eq!(row["se_rattacher_distance"], distance, "{id}");
        if let Some(angle) = angle {
            assert_eq!(row["se_rattacher_angle"], angle, "{id}");
        } else {
            let longitude = position["longitude"].as_float().expect("a longitude");
            let expected = ((longitude * 1e9).round() as i64).rem_euclid(360_000_000_000);
            assert_eq!(row["se_rattacher_angle"], expected, "{id}");
        }
        // The kernel: from the centre of its body, at that distance, at any time.
        let place = EntityId(row["id"].as_u64().expect("an id"));
        for time in [0, 86_400_000 * 100 + 7] {
            let at = kernel.place_position(place, time).expect("a position");
            let centre = match body["orbiter"].as_str().map(body_row) {
                // A satellite of a system: on its circle around the system.
                Some(central) if central.get("orbiter").is_some() => {
                    let angle = (body["phase_initiale"].as_i64().unwrap() as f64
                        + body["mouvement_moyen"].as_i64().unwrap() as f64 * time as f64
                            / 86_400_000.0)
                        / 1e9;
                    let radius = body["rayon_d_orbite"].as_i64().unwrap() as f64;
                    (
                        radius * angle.to_radians().cos(),
                        radius * angle.to_radians().sin(),
                    )
                }
                _ => (0.0, 0.0),
            };
            let from = (at.x_m as f64 - centre.0).hypot(at.y_m as f64 - centre.1);
            assert!(
                (from - distance as f64).abs() < 5.0,
                "{id}: {from} for {distance}"
            );
        }
    }
}

/// MO-T01 (`specs/noyau/mise-en-orbite.md`): each body that can be orbited and has no
/// establishment has one place without dock at its centre, named by its label key; the others
/// have none.
#[test]
fn mo_t01_each_body_without_establishment_has_a_place_to_orbit() {
    let (sources, kernel, _) = imported();
    let base = starting_world::ORBIT_ID_BASE as u64;
    let (centres, settled): (Vec<Value>, Vec<Value>) = rows(sources, "lieu")
        .into_iter()
        .filter(|row| !row["se_rattacher"].is_null())
        .partition(|row| row["id"].as_u64() >= Some(base));
    let bodies = &sources.catalogue["corps"].rows;
    let mut orbited = 0;
    for body in bodies.iter().filter(|b| b["orbiter"].is_string()) {
        let at = |rows: &[Value]| {
            rows.iter()
                .filter(|r| r["se_rattacher"] == body["id"])
                .count()
        };
        assert_eq!(
            at(&centres),
            usize::from(at(&settled) == 0),
            "{}",
            body["id"]
        );
        orbited += at(&centres);
    }
    assert_eq!(orbited, centres.len());
    assert!(orbited > 0);
    for row in &centres {
        let body = bodies
            .iter()
            .find(|b| b["id"] == row["se_rattacher"])
            .expect("a body");
        assert_eq!(row["nom"], body["designation"]);
        let place = EntityId(row["id"].as_u64().expect("an id"));
        let orbits = kernel.orbits();
        assert!(
            orbits
                .iter()
                .any(|(at, name, _)| *at == place && body["designation"] == *name)
        );
        assert!(kernel.docks().iter().all(|(dock, ..)| *dock != place));
        kernel.place_position(place, 0).expect("attached");
    }
}
