use std::path::Path;

use kernel::EntityId;

fn repository() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
// RO-T01
fn starting_attitudes_reach_the_kernel_relation_state() {
    let repository = repository();
    let starting = starting_world::Sources::read(
        &repository.join("data/monde-depart"),
        &repository.join("data/catalogue"),
    )
    .expect("starting-world data");
    let rows = starting_world::load(&starting, 42).expect("starting-world rows");
    let sources = world::read_sources(&world::Layout::under(&repository))
        .expect("world sources")
        .with_world_rows(rows.clone());
    let (kernel, _) = world::load_zero_state("r1", &sources).expect("zero state");

    let attitude = rows["etre_envers"].first().expect("an initial attitude");
    let source = EntityId(attitude["de"].as_u64().expect("source id"));
    let target = EntityId(attitude["envers"].as_u64().expect("target id"));
    let expected = match attitude["niveau"].as_str().expect("attitude level") {
        "alliance" => 0,
        "amitie" => 1,
        "neutralite" => 2,
        "mefiance" => 3,
        "rivalite" => 4,
        "hostilite" => 5,
        "conflit_ouvert" => 6,
        level => panic!("unknown attitude level: {level}"),
    };

    assert_eq!(kernel.relations().attitude(source, target), Some(expected));
}

#[test]
fn no_player_affiliation_starts_in_open_conflict() {
    let repository = repository();
    let starting = starting_world::Sources::read(
        &repository.join("data/monde-depart"),
        &repository.join("data/catalogue"),
    )
    .expect("starting-world data");
    let rows = starting_world::load(&starting, 42).expect("starting-world rows");
    let sources = world::read_sources(&world::Layout::under(&repository))
        .expect("world sources")
        .with_world_rows(rows.clone());
    let (kernel, _) = world::load_zero_state("r1", &sources).expect("zero state");

    let players: Vec<_> = rows["personnage"]
        .iter()
        .filter(|person| person.get("controler").is_some())
        .map(|person| EntityId(person["id"].as_u64().expect("character id")))
        .collect();
    assert!(
        !players.is_empty(),
        "the starting world has no player characters"
    );
    for player in players {
        let (organization, _) = kernel
            .initial_affiliation_of(player)
            .expect("a player's organization");
        assert!(
            kernel
                .relations()
                .attitudes()
                .filter(|relation| relation.source == organization)
                .all(|relation| relation.level != 6),
            "player {player:?} starts in open conflict"
        );
    }
    assert!(
        kernel
            .relations()
            .attitudes()
            .all(|relation| relation.level != 6),
        "no faction may start in open conflict"
    );
}

#[test]
// SI-T01, SI-T02, SI-T03, SI-T06, SI-T07
fn a_local_delivery_contract_becomes_an_actionable_situation() {
    let repository = repository();
    let starting = starting_world::Sources::read(
        &repository.join("data/monde-depart"),
        &repository.join("data/catalogue"),
    )
    .expect("starting-world data");
    let mut rows = starting_world::load(&starting, 42).expect("starting-world rows");
    let character_id = rows["personnage"][0]["id"].as_u64().expect("character id");
    let offer_station = rows["lieu"]
        .iter()
        .find(|place| place["archetype"] == starting_world::COUNTER_ARCHETYPE)
        .and_then(|place| place["contenir_lieu"].as_u64())
        .expect("counter station");
    // This local-projection fixture places its character in the station, rather than aboard.
    rows.get_mut("personnage").unwrap()[0]["se_trouver_personnage"] = offer_station.into();
    let counter_in = |inside: &dyn Fn(u64) -> bool| {
        rows["lieu"]
            .iter()
            .filter(|place| place["archetype"] == starting_world::COUNTER_ARCHETYPE)
            .find(|place| place["contenir_lieu"].as_u64().is_some_and(inside))
            .and_then(|place| place["id"].as_u64())
    };
    let offer_counter = counter_in(&|station| station == offer_station).expect("offer counter");
    let destination = counter_in(&|station| station != offer_station).expect("another counter");
    let issuer = rows["organisation"][0]["id"].clone();
    rows.entry("contrat_de_livraison")
        .or_default()
        .push(serde_json::json!({
            "id": 900000000001u64,
            "comptoir_offre": offer_counter,
            "emetteur": issuer,
            "comptoir_destination": destination,
            "bien": 2,
            "quantite": 10000,
            "paiement": 150000,
            "statut": "CHOIX FICTIF",
            "source": "aucune"
        }));
    let sources = world::read_sources(&world::Layout::under(&repository))
        .expect("world sources")
        .with_world_rows(rows.clone());
    let (kernel, _) = world::load_zero_state("r1", &sources).expect("zero state");
    let contract_id = EntityId(900000000001);
    let before = kernel.fact_log().len();
    let projection = kernel
        .macroscopic_projection(EntityId(character_id))
        .expect("local projection");
    let situation = projection
        .situations
        .iter()
        .find(|situation| situation.situation == contract_id)
        .expect("the local contract situation");

    assert_eq!(situation.place, EntityId(offer_station));
    assert_eq!(situation.parties.len(), 2);
    assert_eq!(situation.actions.len(), 1);
    assert_eq!(situation.constraints.len(), 1);
    assert_eq!(situation.consequences.len(), 2);

    assert_eq!(kernel.fact_log().len(), before);
}
