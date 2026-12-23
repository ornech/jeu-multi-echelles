//! The starting files with the played account aboard a vessel that has a crew: the game starts
//! alone aboard, and some tests need crew mates. No vessel nor class is named.

use std::path::Path;
use std::sync::OnceLock;

use starting_world::Sources;

/// The starting files under the repository root `root`, the played vessel replaced by the one
/// with the smallest crew moored at the same place.
pub fn sources(root: &Path) -> Sources {
    static GAME: OnceLock<String> = OnceLock::new();
    let mut files = Sources::read(
        &root.join("data/monde-depart"),
        &root.join("data/catalogue"),
    )
    .expect("the starting files");
    files.game = GAME.get_or_init(|| crewed_game(&files)).clone();
    files
}

fn crewed_game(files: &Sources) -> String {
    let game = starting_world::game_root(files).expect("the game root");
    let rows = starting_world::load(files, game).expect("the starting rows");
    let people = &rows["personnage"];
    let vessels = &rows["vaisseau"];
    let aboard = |vessel: &serde_json::Value| {
        people
            .iter()
            .filter(|person| person["se_trouver_personnage"] == vessel["constituer_lieu"])
            .count()
    };
    let played = people
        .iter()
        .find(|person| person["controler"].is_string())
        .expect("a played character");
    let own = vessels
        .iter()
        .find(|vessel| vessel["constituer_lieu"] == played["se_trouver_personnage"])
        .expect("the played vessel");
    let (_, crewed) = vessels
        .iter()
        .filter(|vessel| !own["amarrer"].is_null() && vessel["amarrer"] == own["amarrer"])
        .map(|vessel| (aboard(vessel), vessel))
        .filter(|(count, _)| *count > 1)
        .min_by_key(|(count, _)| *count)
        .expect("a vessel with a crew at the same place");
    let quoted = |vessel: &serde_json::Value| format!("{}", vessel["identite_permanente"]);
    let replaced = files.game.replace(&quoted(own), &quoted(crewed));
    assert_ne!(
        replaced, files.game,
        "the played vessel is named by the game file"
    );
    replaced
}
