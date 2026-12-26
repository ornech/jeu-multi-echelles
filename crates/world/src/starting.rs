//! The starting world as the server runs it (`specs/noyau/serveur-sur-le-monde-de-depart.md`)
//! and as its history is computed (`specs/noyau/histoire-du-monde-de-depart.md`): developed
//! from `data/monde-depart/` with the root of its game file, imported as the zero state.

use std::collections::BTreeMap;
use std::num::NonZeroU32;
use std::path::Path;

use kernel::{EntityId, FactPayload, Kernel, KernelSnapshot};
use serde_json::{Value, json};
use starting_world::settlements::{Settlement, settlements};

use crate::{
    Layout, LoadError, Sources, build_zero_state, read_sources,
    sources::{Table, check_parameter, read_json},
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
    load_files(data, &files)
}

/// Who a captain may take aboard, from the parameters of the crews and the class sheets.
fn guest_policy(crew: &Value, places: BTreeMap<String, i64>) -> Option<kernel::GuestPolicy> {
    Some(kernel::GuestPolicy {
        places: places
            .into_iter()
            .map(|(class, places)| Some((class, u32::try_from(places).ok()?)))
            .collect::<Option<_>>()?,
        reason: crew["motif_d_embarquement"].as_str()?.into(),
    })
}

/// Loads the starting world from the genesis `files` already read, the other files under the
/// repository root `data`.
pub fn load_files(
    data: &Path,
    files: &starting_world::Sources,
) -> Result<StartingWorld, StartingError> {
    let root = starting_world::game_root(files).map_err(StartingError::Genesis)?;
    let accounts = starting_world::game_accounts(files).map_err(StartingError::Genesis)?;
    let mut rows = starting_world::load(files, root).map_err(StartingError::Genesis)?;
    let (given_names, family_names) =
        starting_world::inhabitant_names(files).map_err(StartingError::Genesis)?;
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
    let needs = needs_policy(&health["besoins"])
        .ok_or_else(|| StartingError::World(LoadError::new(crate::Cause::FactMalformed)))?;
    let pirates_file = data.join("data/monde-depart/pirates.json");
    let pirates = read_json(&pirates_file).map_err(StartingError::World)?;
    check_parameter(
        &Layout::under(data),
        "pirates.schema.json",
        &pirates,
        &pirates_file.display().to_string(),
    )
    .map_err(StartingError::World)?;
    let navy_file = data.join("data/monde-depart/marine.json");
    let navy = read_json(&navy_file).map_err(StartingError::World)?;
    check_parameter(
        &Layout::under(data),
        "marine.schema.json",
        &navy,
        &navy_file.display().to_string(),
    )
    .map_err(StartingError::World)?;
    let contracts = contracts
        .as_array()
        .cloned()
        .ok_or_else(|| StartingError::World(LoadError::new(crate::Cause::NotAnArray)))?;
    rows.insert("contrat_de_livraison", contracts);
    let mut sources = read_sources(&Layout::under(data))
        .map_err(StartingError::World)?
        .with_world_rows(rows)
        .with_crew_max_hp(crew_max_hp)
        .with_needs(needs)
        .with_inhabitant_names(given_names, family_names);
    let bases = settlements(files).map_err(StartingError::Genesis)?;
    let interception = interception_policy(&pirates, &navy, &sources, &bases)
        .ok_or_else(|| StartingError::World(LoadError::new(crate::Cause::FactMalformed)))?;
    let reputation_file = data.join("data/monde-depart/reputation.json");
    let reputation = read_json(&reputation_file).map_err(StartingError::World)?;
    check_parameter(
        &Layout::under(data),
        "reputation.schema.json",
        &reputation,
        &reputation_file.display().to_string(),
    )
    .map_err(StartingError::World)?;
    let reputation = reputation_policy(&reputation)
        .ok_or_else(|| StartingError::World(LoadError::new(crate::Cause::FactMalformed)))?;
    let customs_file = data.join("data/monde-depart/douane.json");
    let customs = read_json(&customs_file).map_err(StartingError::World)?;
    check_parameter(
        &Layout::under(data),
        "douane.schema.json",
        &customs,
        &customs_file.display().to_string(),
    )
    .map_err(StartingError::World)?;
    let customs = customs_policy(&customs, &sources)
        .ok_or_else(|| StartingError::World(LoadError::new(crate::Cause::FactMalformed)))?;
    let crew_file = data.join("data/monde-depart/equipage.json");
    let crew = read_json(&crew_file).map_err(StartingError::World)?;
    check_parameter(
        &Layout::under(data),
        "equipage.schema.json",
        &crew,
        &crew_file.display().to_string(),
    )
    .map_err(StartingError::World)?;
    let places = starting_world::crew_places(files).map_err(StartingError::Genesis)?;
    let guests = guest_policy(&crew, places)
        .ok_or_else(|| StartingError::World(LoadError::new(crate::Cause::FactMalformed)))?;
    sources = sources
        .with_guests(guests)
        .with_interception(interception)
        .with_reputation(reputation)
        .with_customs(customs);
    add_personal_loadouts(&mut sources).map_err(StartingError::World)?;
    crate::validate(&sources).map_err(StartingError::World)?;
    let layouts =
        crate::place_layouts::PlaceLayouts::load(data, &sources).map_err(StartingError::Layout)?;
    let mut placed = Vec::new();
    for (rank, place) in layouts.places().enumerate() {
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
        add_found_items(&mut sources, place.0, rank as u64, &layout)?;
        placed.push((place, places::GENERATOR_VERSION.to_owned(), json));
    }
    crate::validate(&sources).map_err(StartingError::World)?;
    let (definitions, objects) = build_zero_state(&sources).map_err(StartingError::World)?;
    let mut kernel = Kernel::from_genesis(REGION, definitions)
        .map_err(|error| StartingError::World(LoadError::new(crate::Cause::Genesis(error))))?;
    let zero_snapshot = kernel
        .import_zero_state_with_layouts(objects.clone(), sources.policies(), placed)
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

/// Each account-controlled character receives the starting loadout of the catalogue
/// (`dotation_de_depart`), carried (`specs/noyau/capacites-des-objets.md`). Item identifiers
/// follow the identifiers already written in the world, which are unique across its tables.
fn add_personal_loadouts(sources: &mut Sources) -> Result<(), LoadError> {
    let malformed = || LoadError::new(crate::Cause::FactMalformed);
    let loadout: Vec<(String, u64)> = sources
        .catalogue
        .get("dotation_de_depart")
        .map(|table| table.rows.as_slice())
        .unwrap_or_default()
        .iter()
        .map(|row| {
            let item_type = row["doter"].as_str().ok_or_else(malformed)?;
            let quantity = row["quantite"].as_u64().unwrap_or(1);
            Ok((item_type.to_owned(), quantity))
        })
        .collect::<Result<_, LoadError>>()?;
    let players: Vec<u64> = sources
        .world
        .get("personnage")
        .map(|table| table.rows.as_slice())
        .unwrap_or_default()
        .iter()
        .filter(|row| row.get("controler").is_some())
        .filter_map(|row| row["id"].as_u64())
        .collect();
    let mut next_id = next_world_id(sources);
    let items = personal_item_rows(sources);
    for owner in players {
        for (item_type, quantity) in &loadout {
            items.push(json!({
                "id": next_id,
                "appartenir_au_type": item_type,
                "etre_possede_par_personnage": owner,
                "emplacement": "porte",
                "quantite": quantity,
            }));
            next_id = next_id.saturating_add(1);
        }
    }
    Ok(())
}

fn next_world_id(sources: &Sources) -> u64 {
    sources
        .world
        .values()
        .flat_map(|table| &table.rows)
        .filter_map(|row| row["id"].as_u64())
        .max()
        .unwrap_or(0)
        .saturating_add(1)
}

fn personal_item_rows(sources: &mut Sources) -> &mut Vec<Value> {
    &mut sources
        .world
        .entry("objet_personnel".to_owned())
        .or_insert_with(|| Table {
            file: "monde-depart/objet_personnel".to_owned(),
            rows: Vec::new(),
        })
        .rows
}

/// The items left lying in a place (`objet_trouvable`,
/// `specs/noyau/capacites-des-objets.md`): each lies in one place out of its interval, in the
/// first room of its function. It belongs to a character of the place; a place without any
/// character holds none.
fn add_found_items(
    sources: &mut Sources,
    place: u64,
    rank: u64,
    layout: &Value,
) -> Result<(), StartingError> {
    let invalid = || StartingError::Layout("places.found_item_invalid".into());
    let Some(owner) = sources.world.get("personnage").and_then(|table| {
        table
            .rows
            .iter()
            .filter(|row| {
                row["se_trouver_personnage"].as_u64() == Some(place)
                    && row.get("controler").is_none()
            })
            .find_map(|row| row["id"].as_u64())
    }) else {
        return Ok(());
    };
    let modules = layout["modules"].as_array().ok_or_else(invalid)?;
    let mut found = Vec::new();
    let findable = sources
        .catalogue
        .get("objet_trouvable")
        .map(|table| table.rows.as_slice())
        .unwrap_or_default();
    for (index, row) in findable.iter().enumerate() {
        let interval = row["intervalle"].as_u64().ok_or_else(invalid)?;
        let turn = rank
            .saturating_add(index as u64)
            .checked_rem(interval)
            .ok_or_else(invalid)?;
        let room = modules
            .iter()
            .find(|module| module["function"] == row["fonction_de_salle"]);
        if let (0, Some(room)) = (turn, room) {
            found.push((
                row["trouver_objet"].clone(),
                room["id"].as_u64().ok_or_else(invalid)?,
            ));
        }
    }
    let first_id = next_world_id(sources);
    let items = personal_item_rows(sources);
    for (id, (item_type, module)) in (first_id..).zip(found) {
        items.push(json!({
            "id": id,
            "appartenir_au_type": item_type,
            "etre_possede_par_personnage": owner,
            "emplacement": "sol",
            "reposer_dans_lieu": place,
            "module": module,
            "quantite": 1,
        }));
    }
    Ok(())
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

/// The encounters with pirates and the vessels that attack: those of the given classes that
/// an organisation of the given type owns. The danger around a place follows its zone, its kind
/// and who controls it.
fn interception_policy(
    row: &Value,
    navy: &Value,
    sources: &Sources,
    settlements: &[Settlement],
) -> Option<kernel::InterceptionPolicy> {
    let ticks = |name: &str| u32::try_from(row[name].as_u64()?).ok();
    let share = |name: &str| u32::try_from(row["discretion"][name].as_u64()?).ok();
    let classes = row["classes"].as_array()?;
    // Each band with its seat, a place or a vessel.
    let bands: BTreeMap<u64, Option<u64>> = sources
        .world
        .get("organisation")?
        .rows
        .iter()
        .filter(|organisation| organisation["type"] == row["type_d_organisation"])
        .filter_map(|band| Some((band["id"].as_u64()?, band["sieger"].as_u64())))
        .collect();
    let attackers: BTreeMap<u64, u64> = sources
        .world
        .get("vaisseau")?
        .rows
        .iter()
        .filter(|vessel| classes.contains(&vessel["etre_de_classe"]))
        .filter_map(|vessel| {
            let owner = vessel["posseder_par_organisation"].as_u64()?;
            Some((vessel["id"].as_u64()?, owner))
        })
        .filter(|(_, owner)| bands.contains_key(owner))
        .collect();
    let organisations: BTreeMap<&str, u64> = sources
        .world
        .get("organisation")?
        .rows
        .iter()
        .filter_map(|row| Some((row["nom"].as_str()?, row["id"].as_u64()?)))
        .collect();
    let dangers = row["dangers"].as_array()?;
    let mut territories = BTreeMap::new();
    for place in &sources.world.get("lieu")?.rows {
        let Some(id) = place["etablissement"].as_str() else {
            continue;
        };
        let settlement = settlements.iter().find(|settlement| settlement.id == id)?;
        let state = settlement
            .under_state
            .then(|| {
                let power = place["organisation_au_pouvoir"].as_str()?;
                organisations.get(power).copied().map(EntityId)
            })
            .flatten();
        let place = place["id"].as_u64()?;
        let danger = dangers.iter().find(|danger| applies(danger, settlement))?;
        let seated = bands.iter().filter(|(_, seat)| **seat == Some(place));
        territories.insert(
            EntityId(place),
            kernel::Territory {
                chance: u32::try_from(danger["rencontres_pour_mille"].as_u64()?).ok()?,
                bands: seated.map(|(band, _)| EntityId(*band)).collect(),
                state,
            },
        );
    }
    let prey = row["proies"].as_array()?.iter().map(|prey| {
        let share = u32::try_from(prey["part_pour_cent"].as_u64()?).ok()?;
        Some((prey["classe"].as_str()?.to_string(), share))
    });
    let effect = |name: &str| Some(row["effets_des_equipements"][name].as_str()?.to_string());
    Some(kernel::InterceptionPolicy {
        attackers: attackers
            .into_iter()
            .map(|(vessel, band)| kernel::Attacker {
                vessel: EntityId(vessel),
                band: EntityId(band),
            })
            .collect(),
        territories,
        prey: prey.collect::<Option<_>>()?,
        fittings: kernel::FittingProperties {
            armor: effect("protection")?,
            cannon: effect("canon")?,
            cannon_rate: effect("cadence")?,
            detection: effect("detection")?,
            evasion: effect("esquive")?,
            torpedoes: effect("torpilles")?,
        },
        delay: ticks("delai")?,
        duration: ticks("duree")?,
        grace: ticks("delai_de_reponse")?,
        approach: ticks("approche")?,
        surprise: ticks("surprise")?,
        flees: ticks("fuite_pour_mille")?,
        discretion: kernel::Discretion {
            engines: share("moteurs_coupes_pour_cent")?,
            transponder: share("transpondeur_coupe_pour_cent")?,
            radar: share("radar_coupe_pour_cent")?,
        },
        passes: ticks("passages_au_depart")?,
        loses_track: ticks("perte_de_trace_pour_mille")?,
        onward: ticks("vol_apres_la_chasse")?,
        respite: ticks("repit")?,
        repair: ticks("reparation")?,
        bounty: thousandths(&row["prime_credits"])?,
        wounded: ticks("blesses_pour_mille")?,
        navy: Some(navy_policy(navy, sources)?),
    })
}

/// The navies after the wanted characters: each serves the State in power at its seat.
fn navy_policy(row: &Value, sources: &Sources) -> Option<kernel::NavyPolicy> {
    let number = |name: &str| u32::try_from(row[name].as_u64()?).ok();
    let organisations = &sources.world.get("organisation")?.rows;
    let state_at = |seat: u64| {
        let places = &sources.world.get("lieu")?.rows;
        let place = places.iter().find(|place| place["id"] == seat)?;
        let state = organisations
            .iter()
            .find(|organisation| organisation["nom"] == place["organisation_au_pouvoir"])?;
        state["id"].as_u64()
    };
    let states: BTreeMap<u64, u64> = organisations
        .iter()
        .filter(|organisation| organisation["type"] == row["type_d_organisation"])
        .filter_map(|navy| Some((navy["id"].as_u64()?, state_at(navy["sieger"].as_u64()?)?)))
        .collect();
    let mut fleets: BTreeMap<EntityId, Vec<EntityId>> = BTreeMap::new();
    for vessel in &sources.world.get("vaisseau")?.rows {
        if let Some(owner) = vessel["posseder_par_organisation"].as_u64()
            && let Some(state) = states.get(&owner)
        {
            let vessel = EntityId(vessel["id"].as_u64()?);
            fleets.entry(EntityId(*state)).or_default().push(vessel);
        }
    }
    Some(kernel::NavyPolicy {
        fleets,
        seen: number("transpondeur_actif_pour_mille")?,
        silent: number("transpondeur_coupe_pour_mille")?,
        warning: number("sommation")?,
        respite: number("repit")?,
        answer: number("delai_de_rallumage")?,
        fine: thousandths(&row["amende_credits"])?,
    })
}

/// An amount given in whole credits, in thousandths of a credit.
fn thousandths(credits: &Value) -> Option<i64> {
    credits.as_i64()?.checked_mul(1000)
}

fn reputation_policy(row: &Value) -> Option<kernel::ReputationPolicy> {
    let deed = |name: &str| {
        Some(kernel::Deed {
            everywhere: row[name]["partout"].as_i64()?,
            client: row[name]["client"].as_i64()?,
        })
    };
    let tiers = row["paliers"].as_array()?.iter().map(|tier| {
        Some(kernel::Tier {
            payment: thousandths(&tier["paiement_credits"])?,
            points: tier["points"].as_i64()?,
        })
    });
    Some(kernel::ReputationPolicy {
        delivered: deed("livraison")?,
        defaulted: deed("defaut")?,
        repelled: deed("pirate_repousse")?,
        surrendered: deed("cargaison_cedee")?,
        hunted: deed("chasse_remplie")?,
        smuggled: deed("contrebande_saisie")?,
        limit: row["borne"].as_i64()?,
        tiers: tiers.collect::<Option<_>>()?,
    })
}

/// The customs of each State; `None` for a State or a good the world does not know.
fn customs_policy(row: &Value, sources: &Sources) -> Option<kernel::CustomsPolicy> {
    let number = |name: &str| u32::try_from(row[name].as_u64()?).ok();
    let organisations = &sources.world.get("organisation")?.rows;
    let goods = &sources.catalogue.get("bien")?.rows;
    let prohibited = row["interdits"].as_array()?.iter().map(|entry| {
        let state = organisations
            .iter()
            .find(|organisation| organisation["nom"] == entry["etat"])?;
        let codes = entry["biens"].as_array()?.iter().map(|good| {
            let known = goods.iter().find(|known| known["id"] == *good)?;
            known["code"].as_i64()
        });
        let codes = codes.collect::<Option<_>>()?;
        Some((EntityId(state["id"].as_u64()?), codes))
    });
    let smuggling = &row["contrebande"];
    Some(kernel::CustomsPolicy {
        prohibited: prohibited.collect::<Option<_>>()?,
        berth: number("controle_a_quai_pour_mille")?,
        suspect: number("controle_si_suspect_pour_mille")?,
        threshold: row["suspect_a_partir_de_points"].as_i64()?,
        patrol: number("controle_en_vol_pour_mille")?,
        fine: thousandths(&row["amende_minimale_credits"])?,
        window: number("recidive")?,
        closure: number("fermeture_des_ports")?,
        notice: number("avis")?,
        smuggling: kernel::SmugglingTerms {
            containers: u32::try_from(smuggling["conteneurs"].as_u64()?).ok()?,
            load: smuggling["charge_par_conteneur"].as_i64()?,
            freights: smuggling["paiement_en_frets"].as_i64()?,
        },
    })
}

/// Whether an establishment meets every condition of a line of the dangers.
fn applies(danger: &Value, settlement: &Settlement) -> bool {
    let among = |name: &str, value: &str| {
        danger[name]
            .as_array()
            .is_none_or(|known| known.iter().any(|known| known == value))
    };
    among("zones", settlement.zone.as_deref().unwrap_or_default())
        && among("genres", &settlement.kind)
        && danger["sous_un_etat"]
            .as_bool()
            .is_none_or(|under_state| under_state == settlement.under_state)
}

fn needs_policy(row: &Value) -> Option<kernel::NeedsPolicy> {
    let ticks = |name: &str| u32::try_from(row[name].as_u64()?).ok();
    Some(kernel::NeedsPolicy {
        tired_uneasy: ticks("fatigue_genante")?,
        tired_critical: ticks("fatigue_critique")?,
        hunger_uneasy: ticks("faim_genante")?,
        hunger_critical: ticks("faim_critique")?,
        recovery: ticks("recuperation_par_tick")?,
        coffee: ticks("cafe")?,
        coffee_interval: ticks("intervalle_de_cafe")?,
        healing: ticks("sommeil_par_point_de_vie")?,
        down: ticks("duree_hors_de_combat")?,
    })
}
