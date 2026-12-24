//! The place generator's data at server start. A place is assembled only when the world needs
//! its detailed geometry; the resulting JSON is then recorded in a world fact.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use kernel::EntityId;
use places::{Module, Recipe, Styles, dock_capacities, layout_for_capacities};
use starting_world::settlements::{Settlement, settlements};

pub struct PlaceLayouts {
    root: u64,
    by_place: BTreeMap<EntityId, String>,
    capacities: BTreeMap<EntityId, Vec<[u64; 2]>>,
    bases: Vec<Settlement>,
    modules: Vec<Module>,
    recipe: Recipe,
    styles: Styles,
}

impl PlaceLayouts {
    /// Loads the same establishments and root that formed the server's zero state. Mine plans
    /// remain outside the world until those sites have positions and world place identifiers.
    pub fn load(data: &Path, sources: &crate::Sources) -> Result<Self, String> {
        let files = starting_world::Sources::read(
            &data.join("data/monde-depart"),
            &data.join("data/catalogue"),
        )
        .map_err(|error| error.reason.to_string())?;
        let root = starting_world::game_root(&files).map_err(|error| error.reason.to_string())?;
        let bases = settlements(&files).map_err(|error| error.reason.to_string())?;
        let known: BTreeSet<&str> = bases.iter().map(|base| base.id.as_str()).collect();
        let mut by_place = BTreeMap::new();
        let mut matched = BTreeSet::new();
        let rows = &sources
            .world
            .get("lieu")
            .ok_or("places.missing_world_places")?
            .rows;
        for row in rows {
            let Some(id) = row.get("etablissement").and_then(|value| value.as_str()) else {
                continue;
            };
            if !known.contains(id) || !matched.insert(id) {
                return Err("places.place_identity_mismatch".into());
            }
            let place = row["id"]
                .as_u64()
                .filter(|id| *id > 0)
                .ok_or("places.place_identity_mismatch")?;
            by_place.insert(EntityId(place), id.to_owned());
        }
        if matched.len() != bases.len() {
            return Err("places.place_identity_mismatch".into());
        }
        let modules = places::read_sheets(&data.join("data/lieux/modules"))
            .map_err(|error| format!("{}: {}", error.reason, error.detail))?;
        let recipe_text = fs::read_to_string(data.join("data/lieux/port.json"))
            .map_err(|_| "places.recipe_unreadable")?;
        let recipe = Recipe::parse(&recipe_text, &modules)
            .map_err(|error| format!("{}: {}", error.reason, error.detail))?;
        let large_from =
            starting_world::large_hull_from(&files).map_err(|error| error.reason.to_string())?;
        let large_from = u64::try_from(large_from).map_err(|_| "places.invalid_large_dock")?;
        let recipe = recipe.with_large_docks_from(large_from);
        let styles_text = fs::read_to_string(data.join("data/lieux/styles.json"))
            .map_err(|_| "places.styles_unreadable")?;
        let styles = Styles::parse(&styles_text)
            .map_err(|error| format!("{}: {}", error.reason, error.detail))?;
        let classes = &sources
            .catalogue
            .get("classe_de_vaisseau")
            .ok_or("places.missing_vessel_classes")?
            .rows;
        let class_sizes: BTreeMap<&str, [u64; 2]> = classes
            .iter()
            .filter(|row| row["amarrable"].as_bool().unwrap_or(true))
            .filter_map(|row| {
                Some((
                    row["id"].as_str()?,
                    [row["longueur"].as_u64()?, row["largeur"].as_u64()?],
                ))
            })
            .collect();
        let centre_name = serde_json::from_str::<serde_json::Value>(&recipe_text)
            .map_err(|_| "places.recipe_unreadable")?["gabarit_central_classe"]
            .as_str()
            .ok_or("places.missing_dock_centre")?
            .to_owned();
        let centre = *class_sizes
            .get(centre_name.as_str())
            .ok_or("places.unknown_dock_centre")?;
        let vessels = &sources
            .world
            .get("vaisseau")
            .ok_or("places.missing_world_vessels")?
            .rows;
        let mut capacities = BTreeMap::new();
        for (place, id) in &by_place {
            let count = bases
                .iter()
                .find(|base| &base.id == id)
                .and_then(|base| base.docks)
                .unwrap_or(0) as usize;
            let mut required = vec![None; count];
            for vessel in vessels
                .iter()
                .filter(|row| row["amarrer"].as_u64() == Some(place.0))
            {
                let Some(number) = vessel["amarrer_numero_de_dock"]
                    .as_u64()
                    .and_then(|number| usize::try_from(number).ok())
                else {
                    continue;
                };
                let class = vessel["etre_de_classe"]
                    .as_str()
                    .ok_or("places.vessel_class_missing")?;
                let size = *class_sizes
                    .get(class)
                    .ok_or("places.vessel_class_not_dockable")?;
                let slot = required
                    .get_mut(number.saturating_sub(1))
                    .ok_or("places.initial_dock_out_of_range")?;
                *slot = Some(size);
            }
            let sizes: Vec<_> = class_sizes.values().copied().collect();
            capacities.insert(
                *place,
                dock_capacities(id, root, &sizes, centre, &required)
                    .map_err(|error| format!("{}: {}", error.reason, error.detail))?,
            );
        }
        Ok(Self {
            root,
            by_place,
            capacities,
            bases,
            modules,
            recipe,
            styles,
        })
    }

    pub fn known_places(&self) -> usize {
        self.by_place.len()
    }

    pub fn places(&self) -> impl Iterator<Item = EntityId> + '_ {
        self.by_place.keys().copied()
    }

    /// The latitude of the establishment `name`, when it stands on the ground.
    pub fn latitude_ndeg(&self, name: &str) -> Option<i64> {
        self.bases
            .iter()
            .find(|base| base.name == name)
            .and_then(|base| base.latitude_ndeg)
    }

    /// `None` for a world place that has no establishment port.
    pub fn layout(&self, place: EntityId) -> Result<Option<String>, String> {
        let Some(id) = self.by_place.get(&place) else {
            return Ok(None);
        };
        let data = layout_for_capacities(
            &self.bases,
            id,
            &self.recipe,
            &self.styles,
            &self.modules,
            self.root,
            &self.capacities[&place],
        )
        .map_err(|error| format!("{}: {}", error.reason, error.detail))?;
        Ok(Some(data.to_string()))
    }
}
