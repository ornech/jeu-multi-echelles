//! What a port holds (section 3.2), read from data: the code knows roles, never names.

use crate::{Error, Module, refuse};
use serde_json::Value;
use std::collections::BTreeMap;

/// In millimetres, around the face where the ship's door meets the dock: `width` across, centred
/// on the door, from `back` on the port side of the face to `forward` beyond it. The cargo ramp of
/// a docked ship comes down there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Clearance {
    pub(crate) width: i64,
    pub(crate) back: i64,
    pub(crate) forward: i64,
    /// In orbit the ship meets the far end of the last module; on the ground it stands on the
    /// pad, its door at the near end.
    pub(crate) far_end: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recipe {
    /// The first module of every port, from which the plan grows.
    pub(crate) centre: String,
    /// The small square that joins circulations.
    pub(crate) node: String,
    /// The short corridor between two nodes or places.
    pub(crate) segment: String,
    /// The functions of one dock, from the corridor outwards; the last one is the landing pad.
    pub(crate) berth: Vec<String>,
    /// The functions of one dock in orbit, from the corridor outwards.
    pub(crate) orbit_berth: Vec<String>,
    /// The ground kept free around the end of every dock.
    pub(crate) clearance: Clearance,
    /// Each started block of this many docks brings the places of `per_block`.
    pub(crate) docks_per_block: u64,
    pub(crate) per_block: Vec<String>,
    /// (docks at most, centre, any place, per-block place), walking distances in millimetres
    /// from the door of an airlock.
    pub(crate) caps: Vec<(u64, i64, i64, i64)>,
    /// The largest floor of a circulation module, in square metres.
    pub(crate) circulation_max_m2: u64,
    /// The module that fills a function, when one is named.
    pub(crate) rooms: BTreeMap<String, String>,
    /// Whether the centre holds an information terminal.
    pub(crate) reception_terminal: bool,
    pub(crate) per_port: Vec<String>,
    /// The control rooms that open on the centre.
    pub(crate) control: Vec<String>,
    /// The room next to the centre where the police receives, where a state polices the port.
    pub(crate) police_reception: String,
    /// Number of anonymous pedestrians in the centre for the first playable slice.
    pub(crate) hall_passers: u64,
    pub(crate) passers_per_dock: u64,
    pub(crate) passer_corpse_real_ms: u64,
    pub(crate) knockout_real_ms: u64,
    pub(crate) knockout_punches: u64,
    pub(crate) decor_punches: u64,
    pub(crate) police_arrival_real_ms: u64,
    pub(crate) police_warning_interval_real_ms: u64,
    pub(crate) police_warning_count: u64,
    pub(crate) police_bail_credits: u64,
    pub(crate) maintenance_hp: u64,
    pub(crate) maintenance_resume_real_ms: u64,
    pub(crate) repair_max_real_ms: u64,
    pub(crate) repair_min_real_ms: u64,
    /// One where an organisation controls the place.
    pub(crate) counter: String,
    /// For each kind of establishment under a state.
    pub(crate) per_kind: BTreeMap<String, Vec<String>>,
    /// One of each, everywhere.
    pub(crate) core: Vec<String>,
    /// Each base draws some of these, more where more people live.
    pub(crate) pool: Vec<String>,
    pool_at_least: u64,
    pool_one_more_per: u64,
    /// (function, slice): one for each started slice of inhabitants.
    pub(crate) per_inhabitants: Vec<(String, u64)>,
    pub(crate) attempts: u64,
    /// The kinds of establishment that have a recipe of their own.
    own: BTreeMap<String, Recipe>,
}

impl Recipe {
    /// Reads a recipe; every function it names must be filled by one of `modules`.
    pub fn parse(text: &str, modules: &[Module]) -> Result<Recipe, Error> {
        let invalid = |field: &str| Error {
            reason: "places.recipe_invalid",
            detail: field.to_string(),
        };
        let file: Value = serde_json::from_str(text).map_err(|_| invalid("json"))?;
        let mut recipe = Recipe::read(&file, modules)?;
        if let Some(own) = file.get("recettes_propres") {
            let own = own.as_object().ok_or_else(|| invalid("recettes_propres"))?;
            for (kind, changes) in own {
                let changes = changes
                    .as_object()
                    .ok_or_else(|| invalid("recettes_propres"))?;
                // The keys of a kind replace those of the port; the others are kept.
                let mut merged = file.clone();
                for (key, value) in changes {
                    merged[key.as_str()] = value.clone();
                }
                let read = Recipe::read(&merged, modules)?;
                recipe.own.insert(kind.clone(), read);
            }
        }
        Ok(recipe)
    }

    fn read(file: &Value, modules: &[Module]) -> Result<Recipe, Error> {
        let invalid = |field: &str| Error {
            reason: "places.recipe_invalid",
            detail: field.to_string(),
        };
        let function = |value: &Value, field: &str| {
            let name = value.as_str().ok_or_else(|| invalid(field))?;
            if modules.iter().any(|module| module.function == name) {
                Ok(name.to_string())
            } else {
                refuse("places.no_module", name)
            }
        };
        let list = |value: &Value, field: &str| -> Result<Vec<String>, Error> {
            let entries = value.as_array().ok_or_else(|| invalid(field))?;
            entries.iter().map(|v| function(v, field)).collect()
        };
        let functions = |field: &str| list(&file[field], field);
        let positive = |value: &Value, field: &str| {
            value
                .as_u64()
                .filter(|n| *n > 0)
                .ok_or_else(|| invalid(field))
        };
        let berth = functions("poste")?;
        if berth.is_empty() {
            return Err(invalid("poste"));
        }
        let orbit_berth = list(&file["orbite"]["poste"], "orbite")?;
        if orbit_berth.is_empty() {
            return Err(invalid("orbite"));
        }
        let side = |name: &str| {
            let value = positive(&file["degagement_mm"][name], "degagement_mm")?;
            i64::try_from(value).map_err(|_| invalid("degagement_mm"))
        };
        let module_name = |value: &Value, field: &str| -> Result<String, Error> {
            let name = value.as_str().ok_or_else(|| invalid(field))?;
            if modules.iter().any(|m| m.name == name) {
                Ok(name.to_owned())
            } else {
                refuse("places.no_module", name)
            }
        };
        let rooms: BTreeMap<String, String> = file["locaux"]
            .as_object()
            .ok_or_else(|| invalid("locaux"))?
            .iter()
            .map(|(function, name)| {
                let name = module_name(name, "locaux")?;
                if !modules
                    .iter()
                    .any(|m| m.name == name && m.function == *function)
                {
                    return Err(invalid("locaux"));
                }
                Ok((function.clone(), name))
            })
            .collect::<Result<_, Error>>()?;
        let millimetres = |value: &Value, field: &str| {
            i64::try_from(positive(value, field)?).map_err(|_| invalid(field))
        };
        let caps = file["plafonds_mm"]
            .as_array()
            .ok_or_else(|| invalid("plafonds_mm"))?
            .iter()
            .map(|cap| {
                Ok((
                    positive(&cap["quais_au_plus"], "plafonds_mm")?,
                    millimetres(&cap["accueil"], "plafonds_mm")?,
                    millimetres(&cap["lieu"], "plafonds_mm")?,
                    millimetres(&cap["comptoir"], "plafonds_mm")?,
                ))
            })
            .collect::<Result<Vec<_>, Error>>()?;
        if caps.is_empty() || caps.windows(2).any(|p| p[0].0 >= p[1].0) {
            return Err(invalid("plafonds_mm"));
        }
        let circulation_max_m2 =
            positive(&file["circulation_au_plus_m2"], "circulation_au_plus_m2")?;
        let node = function(&file["noeud"], "noeud")?;
        let segment = function(&file["troncon"], "troncon")?;
        let too_big = |name: &str| {
            modules.iter().filter(|m| m.function == name).any(|m| {
                let area = u64::try_from(m.width.saturating_mul(m.height)).unwrap_or(u64::MAX);
                area > circulation_max_m2.saturating_mul(1_000_000)
            })
        };
        if too_big(&node) || too_big(&segment) {
            return Err(invalid("circulation_au_plus_m2"));
        }
        Ok(Recipe {
            node,
            segment,
            docks_per_block: positive(&file["quais_par_tranche"], "quais_par_tranche")?,
            per_block: functions("par_tranche")?,
            caps,
            circulation_max_m2,
            rooms,
            reception_terminal: file["borne_accueil"]
                .as_bool()
                .ok_or_else(|| invalid("borne_accueil"))?,
            clearance: Clearance {
                width: side("largeur")?,
                back: side("recul")?,
                forward: side("avancee")?,
                far_end: false,
            },
            orbit_berth,
            centre: function(&file["centre"], "centre")?,
            berth,
            per_port: functions("par_port")?,
            control: functions("controle")?,
            police_reception: function(&file["accueil_police"], "accueil_police")?,
            hall_passers: file["passants_hall"]
                .as_u64()
                .ok_or_else(|| invalid("passants_hall"))?,
            passers_per_dock: file["passants_par_quai"]
                .as_u64()
                .ok_or_else(|| invalid("passants_par_quai"))?,
            passer_corpse_real_ms: positive(
                &file["corps_passant_duree_reelle_ms"],
                "corps_passant_duree_reelle_ms",
            )?,
            knockout_real_ms: positive(&file["ko_duree_reelle_ms"], "ko_duree_reelle_ms")?,
            knockout_punches: positive(&file["ko_coups_de_poing"], "ko_coups_de_poing")?,
            decor_punches: positive(&file["decor_coups_de_poing"], "decor_coups_de_poing")?,
            police_arrival_real_ms: positive(
                &file["police_arrivee_reelle_ms"],
                "police_arrivee_reelle_ms",
            )?,
            police_warning_interval_real_ms: positive(
                &file["police_intervalle_sommation_reelle_ms"],
                "police_intervalle_sommation_reelle_ms",
            )?,
            police_bail_credits: positive(
                &file["police_caution_credits"],
                "police_caution_credits",
            )?,
            repair_min_real_ms: positive(
                &file["maintenance_reparation_min_reelle_ms"],
                "maintenance_reparation_min_reelle_ms",
            )?,
            repair_max_real_ms: positive(
                &file["maintenance_reparation_max_reelle_ms"],
                "maintenance_reparation_max_reelle_ms",
            )?,
            maintenance_resume_real_ms: positive(
                &file["maintenance_reprise_reelle_ms"],
                "maintenance_reprise_reelle_ms",
            )?,
            maintenance_hp: positive(
                &file["maintenance_points_de_vie"],
                "maintenance_points_de_vie",
            )?,
            police_warning_count: positive(&file["police_sommations"], "police_sommations")?,
            counter: function(&file["guichet"], "guichet")?,
            per_kind: file["par_genre"]
                .as_object()
                .ok_or_else(|| invalid("par_genre"))?
                .iter()
                .map(|(kind, entry)| Ok((kind.clone(), list(entry, "par_genre")?)))
                .collect::<Result<_, Error>>()?,
            core: functions("socle")?,
            pool: list(&file["tirage"]["fonctions"], "tirage")?,
            pool_at_least: positive(&file["tirage"]["au_moins"], "tirage")?,
            pool_one_more_per: positive(&file["tirage"]["un_de_plus_par"], "tirage")?,
            per_inhabitants: file["par_habitants"]
                .as_array()
                .ok_or_else(|| invalid("par_habitants"))?
                .iter()
                .map(|entry| {
                    Ok((
                        function(&entry["fonction"], "par_habitants")?,
                        positive(&entry["tranche"], "par_habitants")?,
                    ))
                })
                .collect::<Result<_, Error>>()?,
            attempts: positive(&file["essais_au_plus"], "essais_au_plus")?,
            own: BTreeMap::new(),
        })
    }

    /// The recipe of an establishment of this kind.
    pub(crate) fn of(&self, kind: &str) -> &Recipe {
        self.own.get(kind).unwrap_or(self)
    }

    /// Whether this kind has a recipe of its own.
    pub(crate) fn has_own(&self, kind: &str) -> bool {
        self.own.contains_key(kind)
    }

    /// How many places of the pool a base of `population` draws.
    pub(crate) fn pool_size(&self, population: u64) -> usize {
        let more = population.div_ceil(self.pool_one_more_per);
        let size = self.pool_at_least.saturating_add(more);
        usize::try_from(size).map_or(self.pool.len(), |n| n.min(self.pool.len()))
    }

    /// The modules that may fill a function: the one named for it, or else every module of it.
    pub(crate) fn candidates<'m>(&self, function: &str, modules: &'m [Module]) -> Vec<&'m Module> {
        let named = self.rooms.get(function);
        modules
            .iter()
            .filter(|m| m.function == function && named.is_none_or(|name| m.name == *name))
            .collect()
    }

    /// The walking caps of a port of `docks` docks: (centre, any place, per-block place).
    pub(crate) fn caps_for(&self, docks: u64) -> (i64, i64, i64) {
        self.caps
            .iter()
            .find(|cap| docks <= cap.0)
            .or(self.caps.last())
            .map_or((i64::MAX, i64::MAX, i64::MAX), |c| (c.1, c.2, c.3))
    }

    /// What a function is for, as the page colours it.
    pub(crate) fn role(&self, function: &str) -> &'static str {
        let is = |name: &String| name == function;
        if self.berth.iter().chain(&self.orbit_berth).any(is) {
            "berth"
        } else if [&self.centre, &self.node, &self.segment]
            .into_iter()
            .any(is)
        {
            "circulation"
        } else if is(&self.counter)
            || is(&self.police_reception)
            || self.control.iter().any(is)
            || self.per_port.iter().any(is)
            || self.per_kind.values().flatten().any(is)
        {
            "authority"
        } else {
            "service"
        }
    }

    /// Whether the function is a circulation, where places attach.
    pub(crate) fn is_circulation(&self, function: &str) -> bool {
        [&self.centre, &self.node, &self.segment]
            .into_iter()
            .any(|name| name == function)
    }
}
