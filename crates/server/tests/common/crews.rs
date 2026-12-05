//! The starting world and what its zero state says of its crews, loaded once: no room, genre
//! nor class is named, all are read from the loaded data.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use kernel::{DeckPlan, EntityId, FactPayload, Kernel, VesselState};
use server::starting::{self, StartingWorld};

pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The starting world, loaded once.
pub fn world() -> &'static StartingWorld {
    static WORLD: OnceLock<StartingWorld> = OnceLock::new();
    WORLD.get_or_init(|| starting::load(&root()).expect("the starting world loads"))
}

/// What the zero state of the starting world says of its crews: each crew member with its
/// vessel, the plan of each vessel, and the starting genre.
pub struct Crews {
    pub members: Vec<(EntityId, EntityId)>,
    /// The members an account controls: they follow no routine and start in the starting room.
    pub players: Vec<(EntityId, EntityId)>,
    pub plans: BTreeMap<EntityId, DeckPlan>,
    pub starting_genre: String,
    /// Each character's starting profession.
    pub professions: BTreeMap<EntityId, String>,
    /// The professions that command a crew.
    pub commanding_professions: Vec<String>,
}

pub fn crews() -> &'static Crews {
    static CREWS: OnceLock<Crews> = OnceLock::new();
    CREWS.get_or_init(|| {
        let files = starting_world::Sources::read(
            &root().join("data/monde-depart"),
            &root().join("data/catalogue"),
        )
        .expect("the starting files");
        let game = starting_world::game_root(&files).expect("the game root");
        let rows = starting_world::load(&files, game).expect("the starting rows");
        let sources = world::read_sources(&world::Layout::under(&root()))
            .expect("the sources")
            .with_world_rows(rows);
        let (definitions, objects) = world::build_zero_state(&sources).expect("the zero state");
        let mut class_plans = HashMap::new();
        let mut starting_genre = None;
        let mut commanding_professions = Vec::new();
        for fact in &definitions {
            match fact {
                FactPayload::VesselClassDefined {
                    vessel_class, plan, ..
                } => {
                    class_plans.insert(vessel_class.clone(), plan.clone());
                }
                FactPayload::PresenceConventionDefined {
                    starting_genre: genre,
                    ..
                } => starting_genre = Some(genre.clone()),
                FactPayload::CrewRoutineDefined {
                    commanding_professions: commanding,
                    ..
                } => commanding_professions.extend(commanding.iter().cloned()),
                _ => {}
            }
        }
        let mut plans = BTreeMap::new();
        let mut members = Vec::new();
        let mut controlled = Vec::new();
        let mut professions = BTreeMap::new();
        for fact in &objects {
            match fact {
                FactPayload::VesselRegistrationCompleted {
                    vessel,
                    vessel_class,
                    ..
                } => {
                    plans.insert(*vessel, class_plans[vessel_class].clone());
                }
                FactPayload::VesselCrewMemberAssigned {
                    vessel, character, ..
                } => members.push((*character, *vessel)),
                FactPayload::CharacterControlAssigned { character, .. } => {
                    controlled.push(*character);
                }
                FactPayload::CharacterInitialAffiliationAssigned {
                    character,
                    profession,
                    ..
                } => {
                    professions.insert(*character, profession.clone());
                }
                _ => {}
            }
        }
        let players = members
            .iter()
            .filter(|(character, _)| controlled.contains(character))
            .copied()
            .collect();
        Crews {
            members,
            players,
            plans,
            starting_genre: starting_genre.expect("a presence convention"),
            professions,
            commanding_professions,
        }
    })
}

/// The room of the starting genre in `plan`.
pub fn starting_room(plan: &DeckPlan, genre: &str) -> String {
    let rooms: Vec<_> = plan.pieces.iter().filter(|p| p.kind == genre).collect();
    assert_eq!(rooms.len(), 1);
    rooms[0].piece.clone()
}

/// Three hours of the world: the first departures have taken place (AV-T02).
pub fn three_hours() -> u64 {
    3 * 3_600_000 / world().time.region_tick_ms
}

/// The starting world advanced three hours, and a crew member of a vessel then in flight.
pub fn underway() -> (Kernel, EntityId) {
    let mut kernel = world().kernel.clone();
    kernel
        .advance_to(three_hours())
        .expect("the world advances");
    let (character, _) = *crews()
        .members
        .iter()
        .find(|(_, vessel)| {
            matches!(
                kernel.vessel_state(*vessel),
                Ok(VesselState::InFlight { .. })
            )
        })
        .expect("a crew in flight");
    (kernel, character)
}
