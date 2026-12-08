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
