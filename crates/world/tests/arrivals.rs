//! A player joins the starting world under way (`specs/noyau/serveur-sur-le-monde-de-depart.md`,
//! section 8): it receives what a zero state with a seat for it would have given it.

use std::path::Path;
use std::sync::LazyLock;

use kernel::{ArrivalError, EntityId, FactPayload, Kernel, Owner, VesselState};
use world::starting::{self, StartingWorld};

const TICK: u64 = 3;

/// The starting world where each of `users`, an account and the rank of its vessel among those
/// offered, has a seat.
fn world(users: &[(&str, usize)]) -> StartingWorld {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = starting_world::Sources::read(
        &root.join("data/monde-depart"),
        &root.join("data/catalogue"),
    )
    .expect("the starting-world files");
    let offered = starting_world::offered_vessels(&files).expect("offered vessels");
    let users: Vec<starting_world::User> = users
        .iter()
        .map(|(account, rank)| {
            starting_world::seat(&files, &[], account, &offered[*rank].vessel, false).expect("seat")
        })
        .collect();
    files.game = starting_world::with_users(&files.game, &users).expect("game file");
    starting::load_files(&root, &files).expect("the starting world")
}

static START: LazyLock<StartingWorld> = LazyLock::new(|| world(&[]));
static FRIEND: LazyLock<StartingWorld> = LazyLock::new(|| world(&[("friend", 0)]));

fn under_way() -> Kernel {
    let mut kernel = START.kernel.clone();
    kernel.advance_to(TICK).expect("the world advances");
    kernel
}

fn vessel_of(kernel: &Kernel, character: EntityId) -> EntityId {
    kernel.vessel_view(character).expect("a vessel").vessel
}

/// The players are called by the name they connect under; the others keep that of their character,
/// and nothing of the world changes, so that a game started before resumes.
#[test]
fn the_users_bear_their_connection_name() {
    let mut kernel = FRIEND.kernel.clone();
    let friend = kernel.controlled_character("friend").expect("seated");
    let own = kernel.character_name(friend).expect("named").to_owned();
    let mut unnamed = kernel.clone();
    kernel.name_characters_after(["friend".to_owned(), "nobody".to_owned()].into());
    assert_eq!(kernel.character_name(friend), Some("friend"));
    let hash = |kernel: &mut Kernel| {
        kernel.advance_to(TICK).expect("the world advances");
        kernel.snapshot(TICK).expect("snapshot").state_hash()
    };
    assert_eq!(hash(&mut kernel.clone()), hash(&mut unnamed));
    let local = kernel.controlled_character("compte-test").expect("seated");
    assert_ne!(kernel.character_name(local), Some("compte-test"));
    kernel.name_characters_after([].into());
    assert_eq!(kernel.character_name(friend), Some(own.as_str()));
}

#[test]
fn a_late_player_receives_what_the_start_would_have_given_it() {
    let mut kernel = under_way();
    let before = kernel.fact_log().len();
    let character = kernel
        .welcome(TICK, "friend", &FRIEND.objects)
        .expect("welcome");
    assert_eq!(kernel.controlled_character("friend"), Some(character));

    let planned = &FRIEND.kernel;
    let there = planned.controlled_character("friend").expect("a seat");
    let (vessel, model) = (vessel_of(&kernel, character), vessel_of(planned, there));
    assert_ne!(vessel, model, "nobody loses a vessel");
    let views = [
        kernel.vessel_view(character).expect("view"),
        planned.vessel_view(there).expect("view"),
    ];
    assert_eq!(views[0].crew.len(), views[1].crew.len());
    assert_ne!(views[0].name, views[1].name, "a registration of its own");
    assert_eq!(
        kernel.credit_balance(character),
        planned.credit_balance(there),
        "the same account"
    );
    let now = i64::try_from(TICK * kernel::TickDuration::REGION_DEFAULT_MS).expect("a time");
    assert_eq!(
        kernel.fuel_on_board(vessel, now),
        planned.fuel_on_board(model, 0)
    );
    assert!(kernel.logbook_held_by(character).is_some());
    let items = |kernel: &Kernel, owner| {
        let items = kernel.personal_items().instances();
        items.filter(|item| item.owner == owner).count()
    };
    assert!(items(planned, there) > 0);
    assert_eq!(items(&kernel, character), items(planned, there));

    // The world goes on, and is rebuilt the same from its facts.
    kernel.advance_to(TICK + 60).expect("the world advances");
    assert!(kernel.fact_log().len() > before);
    let log = kernel.fact_log().clone();
    let head = log.head();
    let restored = Kernel::restore(&START.zero_snapshot, log, head).expect("rebuilt");
    assert_eq!(restored.controlled_character("friend"), Some(character));
    assert_eq!(
        restored.vessel_state(vessel),
        kernel.vessel_state(vessel),
        "the same place"
    );
}

#[test]
fn each_late_player_has_entities_of_its_own_and_the_same_arrivals_give_the_same_world() {
    let play = || {
        let mut kernel = under_way();
        let first = kernel
            .welcome(TICK, "friend", &FRIEND.objects)
            .expect("welcome");
        let second = world(&[("other", 0)]);
        let second = kernel
            .welcome(TICK, "other", &second.objects)
            .expect("welcome");
        assert_ne!(vessel_of(&kernel, first), vessel_of(&kernel, second));
        assert_eq!(
            kernel.welcome(TICK, "friend", &FRIEND.objects),
            Err(ArrivalError::AlreadyThere)
        );
        assert_eq!(
            kernel.welcome(TICK, "nobody", &FRIEND.objects),
            Err(ArrivalError::NoVessel)
        );
        kernel
    };
    let kernel = play();
    assert_eq!(kernel.fact_log().head(), play().fact_log().head());
    let mut names: Vec<&str> = kernel
        .fact_log()
        .iter()
        .filter_map(|fact| match fact.payload() {
            FactPayload::VesselRegistrationCompleted {
                name,
                owner: Owner::Character(_),
                ..
            } => Some(name.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(names.len(), 2);
    names.dedup();
    assert_eq!(names.len(), 2);
}

/// Every dock of the port ends up taken: the next vessel waits near the station.
#[test]
fn a_vessel_without_a_free_dock_waits_near_its_port() {
    let mut kernel = under_way();
    for rank in 0..200 {
        let account = format!("late-{rank}");
        let objects: Vec<FactPayload> = FRIEND
            .objects
            .iter()
            .cloned()
            .map(|object| match object {
                FactPayload::CharacterControlAssigned {
                    character,
                    account: holder,
                    reason,
                } if holder == "friend" => FactPayload::CharacterControlAssigned {
                    character,
                    account: account.clone(),
                    reason,
                },
                other => other,
            })
            .collect();
        let character = kernel.welcome(TICK, &account, &objects).expect("welcome");
        let vessel = vessel_of(&kernel, character);
        if let Ok(VesselState::Holding { .. }) = kernel.vessel_state(vessel) {
            assert_eq!(kernel.dock_of(vessel), None);
            return;
        }
    }
    panic!("no vessel had to wait");
}
