//! The starting world as the server runs it (`specs/noyau/serveur-sur-le-monde-de-depart.md`)
//! and as its history is computed (`specs/noyau/histoire-du-monde-de-depart.md`): developed
//! from `data/monde-depart/` with the root of its game file, imported as the zero state.

use std::num::NonZeroU32;
use std::path::Path;

use kernel::{FactPayload, Kernel, KernelSnapshot};
use serde_json::{Value, json};

use crate::{
    Layout, LoadError, Sources, build_zero_state, read_sources,
    sources::{check_parameter, read_json},
};

/// The region of the starting world.
const REGION: &str = "r1";

/// The starting world loaded: its kernel, the objects of its zero state in their import order,
/// and the sources it was loaded from.
pub struct StartingWorld {
    pub kernel: Kernel,
    pub zero_snapshot: KernelSnapshot,
    pub objects: Vec<FactPayload>,
    pub sources: Sources,
    pub layouts: crate::place_layouts::PlaceLayouts,
    /// The accounts of the game file, in its order.
    pub accounts: Vec<String>,
}

/// Why the starting world was not loaded.
#[derive(Debug)]
pub enum StartingError {
    /// The genesis refused the files of the starting world.
    Genesis(starting_world::LoadError),
    /// The loader or the kernel refused the world.
    World(LoadError),
    Layout(String),
}

/// Loads the starting world under the repository root `data`. Nothing is loaded in part.
pub fn load(data: &Path) -> Result<StartingWorld, StartingError> {
    let files = starting_world::Sources::read(
        &data.join("data/monde-depart"),
        &data.join("data/catalogue"),
    )
    .map_err(StartingError::Genesis)?;
    let root = starting_world::game_root(&files).map_err(StartingError::Genesis)?;
    let accounts = starting_world::game_accounts(&files).map_err(StartingError::Genesis)?;
    let mut rows = starting_world::load(&files, root).map_err(StartingError::Genesis)?;
    let (given_names, family_names) =
        starting_world::inhabitant_names(&files).map_err(StartingError::Genesis)?;
    add_personal_loadouts(&mut rows);
    let contracts = read_json(&data.join("data/monde-depart/contrat_de_livraison.json"))
        .map_err(StartingError::World)?;
    let health_file = data.join("data/monde-depart/sante.json");
    let health = read_json(&health_file).map_err(StartingError::World)?;
    check_parameter(
        &Layout::under(data),
        "sante.schema.json",
        &health,
        &health_file.display().to_string(),
    )
    .map_err(StartingError::World)?;
    let crew_max_hp = health["points_de_vie_equipier"]
        .as_u64()
        .and_then(|value| u32::try_from(value).ok())
        .and_then(NonZeroU32::new)
        .ok_or_else(|| StartingError::World(LoadError::new(crate::Cause::FactMalformed)))?;
    let contracts = contracts
        .as_array()
        .cloned()
        .ok_or_else(|| StartingError::World(LoadError::new(crate::Cause::NotAnArray)))?;
    rows.insert("contrat_de_livraison", contracts);
    let mut sources = read_sources(&Layout::under(data))
        .map_err(StartingError::World)?
        .with_world_rows(rows)
        .with_crew_max_hp(crew_max_hp)
        .with_inhabitant_names(given_names, family_names);
    crate::validate(&sources).map_err(StartingError::World)?;
    let layouts =
        crate::place_layouts::PlaceLayouts::load(data, &sources).map_err(StartingError::Layout)?;
    let mut placed = Vec::new();
    for place in layouts.places() {
        let json = layouts
            .layout(place)
            .map_err(StartingError::Layout)?
            .ok_or_else(|| StartingError::Layout("places.initial_layout_missing".into()))?;
        let layout: Value = serde_json::from_str(&json)
            .map_err(|_| StartingError::Layout("places.invalid_layout".into()))?;
        if layout["hall_services"]
            .as_array()
            .is_some_and(|services| services.iter().any(|service| service == "police"))
        {
            add_police_officers(&mut sources, place.0)?;
        }
        placed.push((place, places::GENERATOR_VERSION.to_owned(), json));
    }
    crate::validate(&sources).map_err(StartingError::World)?;
    let (definitions, objects) = build_zero_state(&sources).map_err(StartingError::World)?;
    let mut kernel = Kernel::from_genesis(REGION, definitions)
        .map_err(|error| StartingError::World(LoadError::new(crate::Cause::Genesis(error))))?;
    let zero_snapshot = kernel
        .import_zero_state_with_layouts(objects.clone(), sources.crew_max_hp, placed)
        .map_err(|error| StartingError::World(LoadError::new(crate::Cause::ZeroState(error))))?;
    crate::constraints::check(&sources)
        .map_err(|error| StartingError::World(sources.locate(error)))?;
    // The import succeeded: the same sources give the same objects.
    Ok(StartingWorld {
        kernel,
        zero_snapshot,
        objects,
        sources,
        layouts,
        accounts,
    })
}

/// Initial personal equipment is generated for each account-controlled character: one pistol
/// and one civilian uniform, both carried. Item identifiers use their own sequence, independent
/// of entity identifiers in the world.
fn add_personal_loadouts(rows: &mut starting_world::Rows) {
    let players: Vec<u64> = rows
        .get("personnage")
        .into_iter()
        .flatten()
        .filter(|row| row.get("controler").is_some())
        .filter_map(|row| row.get("id").and_then(serde_json::Value::as_u64))
        .collect();
    let mut next_id = rows
        .iter()
        .flat_map(|(_, table)| table)
        .filter_map(|row| row.get("id").and_then(serde_json::Value::as_u64))
        .max()
        .unwrap_or(0)
        .saturating_add(1);
    let items = rows.entry("objet_personnel").or_default();
    for owner in players {
        for item_type in [1, 2] {
            items.push(json!({
                "id": next_id,
                "etre_de_type": item_type.to_string(),
                "etre_possede_par_personnage": owner,
                "emplacement": "porte",
                "quantite": 1,
            }));
            next_id = next_id.saturating_add(1);
        }
    }
}

/// A port officer is a world character, not a local decoration. Both are drawn from the
/// establishment's population and receive stable identifiers in place order.
fn add_police_officers(sources: &mut Sources, place: u64) -> Result<(), StartingError> {
    let invalid = || StartingError::Layout("places.police_population_invalid".into());
    let places = &sources.world.get("lieu").ok_or_else(invalid)?.rows;
    let row = places
        .iter()
        .find(|row| row["id"].as_u64() == Some(place))
        .ok_or_else(invalid)?;
    let name = row["nom"].as_str().ok_or_else(invalid)?.to_owned();
    let authority = row["organisation_au_pouvoir"]
        .as_str()
        .ok_or_else(invalid)?;
    let organization = sources
        .world
        .get("organisation")
        .ok_or_else(invalid)?
        .rows
        .iter()
        .find(|row| row["nom"].as_str() == Some(authority))
        .and_then(|row| row["id"].as_u64())
        .ok_or_else(invalid)?;
    let population = sources
        .world
        .get_mut("cohorte")
        .ok_or_else(invalid)?
        .rows
        .iter_mut()
        .find(|row| row["habiter"].as_u64() == Some(place))
        .ok_or_else(invalid)?;
    let count = population["effectif"]
        .as_u64()
        .filter(|count| *count >= 2)
        .ok_or_else(invalid)?;
    population["effectif"] = json!(count - 2);
    let mut next = sources
        .world
        .values()
        .flat_map(|table| table.rows.iter())
        .filter_map(|row| row["id"].as_u64())
        .max()
        .ok_or_else(invalid)?;
    for ordinal in 1..=2 {
        next = next.checked_add(1).ok_or_else(invalid)?;
        sources
            .world
            .get_mut("personnage")
            .ok_or_else(invalid)?
            .rows
            .push(json!({
                "id": next,
                "nom": format!("Agent de police {ordinal} — {name}"),
                "statut": "DÉCISION DE CONCEPTION",
                "metier": "agent_securite",
                "se_trouver_personnage": place,
                "preter_allegeance_personnage": organization,
            }));
    }
    Ok(())
}
