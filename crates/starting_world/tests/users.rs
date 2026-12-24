//! The users of the server: the vessels they are offered, and the seat they take with one.

use std::path::Path;

use starting_world::{Sources, game_accounts, game_root, load, offered_vessels, seat, with_users};

fn sources() -> Sources {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    Sources::read(
        &root.join("data/monde-depart"),
        &root.join("data/catalogue"),
    )
    .expect("starting-world files")
}

/// Each user commands and owns the vessel it chose, the account of the game file as another.
#[test]
fn each_user_owns_the_vessel_it_chose() {
    let mut src = sources();
    let offered = offered_vessels(&src).expect("offered vessels");
    let first = game_accounts(&src).expect("accounts")[0].clone();
    let mut users = Vec::new();
    let step = offered.len() / 5;
    for (rank, (account, offer)) in [first.as_str(), "user-a", "user-b", "user-c"]
        .iter()
        .zip(offered.iter().step_by(step))
        .enumerate()
    {
        assert!(offer.crew >= 1 && offer.places >= offer.crew);
        users.push(seat(&src, &users, account, &offer.vessel, rank % 2 == 1).expect("a seat"));
    }
    src.game = with_users(&src.game, &users).expect("game file");
    assert_eq!(game_accounts(&src).expect("accounts").len(), users.len());
    let rows = load(&src, game_root(&src).expect("root")).expect("starting world");
    for user in &users {
        let member = rows["personnage"]
            .iter()
            .find(|p| p["controler"] == user.account.as_str())
            .expect("a character");
        let vessel = rows["vaisseau"]
            .iter()
            .find(|v| v["nom"] == user.vessel.as_str())
            .expect("the vessel");
        assert_eq!(vessel["posseder_par_personnage"], member["id"]);
        assert_eq!(vessel["amarrer"].is_i64(), user.moored);
        let crew = rows["personnage"]
            .iter()
            .filter(|p| p["appartenir_equipage"] == member["appartenir_equipage"])
            .count();
        let offer = offered
            .iter()
            .find(|o| o.vessel == user.vessel)
            .expect("offered");
        let expected = if user.alone { 1 } else { offer.crew };
        assert_eq!(i64::try_from(crew), Ok(expected));
    }
}

/// A vessel already taken, or that nobody offers, is refused.
#[test]
fn a_taken_or_unknown_vessel_is_refused() {
    let src = sources();
    let vessel = offered_vessels(&src).expect("offered vessels")[0]
        .vessel
        .clone();
    let taken = [seat(&src, &[], "user-a", &vessel, false).expect("a seat")];
    for (users, vessel) in [(&taken[..], vessel.as_str()), (&[][..], "nobody")] {
        let refused = seat(&src, users, "user-b", vessel, false).expect_err("refused");
        assert_eq!(refused.reason, "genesis.unknown_vessel");
    }
}
