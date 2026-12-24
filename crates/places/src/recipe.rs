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
    pub(crate) compact: Option<Compact>,
    /// The function every wing hangs from.
    pub(crate) centre: String,
    pub(crate) gallery: String,
    /// The short galleries of places leaving the centre.
    pub(crate) concourse: String,
    /// The functions of one dock, from the gallery outwards; the last one is the landing pad.
    pub(crate) berth: Vec<String>,
    pub(crate) berths_per_wing: u64,
    /// The length, in metres, from which a dock is one of the large carriers, in galleries of
    /// their own; `None` when the sizes are not told apart.
    pub(crate) large_from: Option<u64>,
    /// The functions of one dock in orbit, from the gallery outwards.
    pub(crate) orbit_berth: Vec<String>,
    /// Effective walking gravity in the rotating ring, in thousandths of terrestrial gravity.
    pub(crate) orbit_gravity_milli_g: u32,
    /// The ground kept free around the end of every dock.
    pub(crate) clearance: Clearance,
    /// The centre of the hub of a station, where its docks are.
    pub(crate) hub: String,
    /// The place of the ring that leads to the hub.
    pub(crate) lift: String,
    pub(crate) per_port: Vec<String>,
    /// Services whose public counter is inside the central hall.
    pub(crate) hall_services: Vec<String>,
    /// Number of anonymous pedestrians in the central hall for the first playable slice.
    pub(crate) hall_passers: u64,
    pub(crate) passers_per_dock: u64,
    /// One information kiosk near each group of this many docks; zero disables dock kiosks.
    pub(crate) information_docks_per_terminal: u64,
    pub(crate) passer_corpse_real_ms: u64,
    pub(crate) knockout_real_ms: u64,
    pub(crate) knockout_punches: u64,
    pub(crate) decor_punches: u64,
    pub(crate) police_arrival_real_ms: u64,
    pub(crate) police_warning_interval_real_ms: u64,
    pub(crate) police_warning_count: u64,
    pub(crate) police_bail_credits: u64,
    pub(crate) police_repeat_fine_credits: u64,
    pub(crate) police_violence_fine_credits: u64,
    pub(crate) police_expulsion_world_ms: u64,
    pub(crate) police_inhabitants_per_officer: u64,
    pub(crate) police_relief_world_ms: u64,
    /// The officers and the warnings of each reinforcement, in order.
    pub(crate) police_reinforcements: Vec<(u64, u64)>,
    pub(crate) canteen_price_credits: u64,
    pub(crate) clinic_price_credits: u64,
    pub(crate) maintenance_hp: u64,
    pub(crate) maintenance_resume_real_ms: u64,
    pub(crate) repair_max_real_ms: u64,
    pub(crate) repair_min_real_ms: u64,
    /// One where an organisation controls the place.
    pub(crate) counter: String,
    /// For each kind of establishment under a state.
    pub(crate) per_kind: BTreeMap<String, Vec<String>>,
    /// For each kind of establishment large enough for them, whoever controls it.
    pub(crate) large_ports: BTreeMap<String, Vec<String>>,
    /// One of each, everywhere.
    pub(crate) core: Vec<String>,
    /// Each base draws some of these, more where more people live.
    pub(crate) pool: Vec<String>,
    pool_at_least: u64,
    pool_one_more_per: u64,
    pub(crate) per_wing: Vec<String>,
    /// (function, slice): one for each started slice of inhabitants.
    pub(crate) per_inhabitants: Vec<(String, u64)>,
    pub(crate) attempts: u64,
    /// The kinds of establishment that have a recipe of their own.
    own: BTreeMap<String, Recipe>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Compact {
    pub(crate) halls: Vec<(usize, String)>,
    pub(crate) rooms: BTreeMap<String, String>,
    pub(crate) plaza: String,
    pub(crate) courts: BTreeMap<String, (String, usize)>,
    pub(crate) central: Vec<String>,
    pub(crate) shops: Vec<String>,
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
        let by_kind = |field: &str| -> Result<BTreeMap<String, Vec<String>>, Error> {
            file[field]
                .as_object()
                .ok_or_else(|| invalid(field))?
                .iter()
                .map(|(kind, entry)| Ok((kind.clone(), list(entry, field)?)))
                .collect()
        };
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
        let orbit_gravity_milli_g = file["orbite"]["pesanteur_milli_g"].as_u64().unwrap_or(1000);
        let orbit_gravity_milli_g = u32::try_from(orbit_gravity_milli_g)
            .map_err(|_| invalid("orbite.pesanteur_milli_g"))?;
        let side = |name: &str| {
            let value = positive(&file["degagement_mm"][name], "degagement_mm")?;
            i64::try_from(value).map_err(|_| invalid("degagement_mm"))
        };
        let compact = file
            .get("implantation_compacte")
            .map(|compact| {
                let module_name = |value: &Value| -> Result<String, Error> {
                    let name = value
                        .as_str()
                        .ok_or_else(|| invalid("implantation_compacte"))?;
                    if modules.iter().any(|m| m.name == name) {
                        Ok(name.to_owned())
                    } else {
                        refuse("places.no_module", name)
                    }
                };
                let halls = compact["halls"]
                    .as_array()
                    .ok_or_else(|| invalid("halls"))?
                    .iter()
                    .map(|hall| {
                        Ok((
                            usize::try_from(positive(&hall["au_plus"], "au_plus")?)
                                .map_err(|_| invalid("au_plus"))?,
                            module_name(&hall["module"])?,
                        ))
                    })
                    .collect::<Result<Vec<_>, Error>>()?;
                if halls.is_empty() || halls.windows(2).any(|p| p[0].0 >= p[1].0) {
                    return Err(invalid("halls"));
                }
                let rooms = compact["locaux"]
                    .as_object()
                    .ok_or_else(|| invalid("locaux"))?
                    .iter()
                    .map(|(function, name)| {
                        let name = module_name(name)?;
                        if !modules
                            .iter()
                            .any(|m| m.name == name && m.function == *function)
                        {
                            return Err(invalid("locaux"));
                        }
                        Ok((function.clone(), name))
                    })
                    .collect::<Result<_, Error>>()?;
                Ok(Compact {
                    halls,
                    rooms,
                    plaza: function(&compact["place"], "place")?,
                    central: list(&compact["services_interieurs"], "services_interieurs")?,
                    shops: list(&compact["boutiques_interieures"], "boutiques_interieures")?,
                    courts: compact["halls"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|hall| {
                            let name = module_name(&hall["module"])?;
                            let court = module_name(&hall["place_module"])?;
                            let count = usize::try_from(positive(&hall["places"], "places")?)
                                .map_err(|_| invalid("places"))?;
                            Ok((name, (court, count)))
                        })
                        .collect::<Result<_, Error>>()?,
                })
            })
            .transpose()?;
        Ok(Recipe {
            compact,
            clearance: Clearance {
                width: side("largeur")?,
                back: side("recul")?,
                forward: side("avancee")?,
                far_end: false,
            },
            orbit_berth,
            orbit_gravity_milli_g,
            hub: function(&file["orbite"]["moyeu"], "orbite")?,
            lift: function(&file["orbite"]["liaison"], "orbite")?,
            centre: function(&file["centre"], "centre")?,
            gallery: function(&file["galerie"], "galerie")?,
            berth,
            berths_per_wing: positive(&file["postes_par_aile"], "postes_par_aile")?,
            large_from: None,
            concourse: function(&file["allee"], "allee")?,
            per_port: functions("par_port")?,
            hall_services: functions("accueil_hall")?,
            hall_passers: file["passants_hall"]
                .as_u64()
                .ok_or_else(|| invalid("passants_hall"))?,
            passers_per_dock: file["passants_par_quai"]
                .as_u64()
                .ok_or_else(|| invalid("passants_par_quai"))?,
            information_docks_per_terminal: file["quais_par_borne_information"]
                .as_u64()
                .ok_or_else(|| invalid("quais_par_borne_information"))?,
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
            canteen_price_credits: file
                .get("cantine_prix_credits")
                .map(|value| positive(value, "cantine_prix_credits"))
                .transpose()?
                .unwrap_or(0),
            clinic_price_credits: file
                .get("clinique_prix_credits")
                .map(|value| positive(value, "clinique_prix_credits"))
                .transpose()?
                .unwrap_or(0),
            police_bail_credits: positive(
                &file["police_caution_credits"],
                "police_caution_credits",
            )?,
            police_repeat_fine_credits: positive(
                &file["police_amende_recidive_credits"],
                "police_amende_recidive_credits",
            )?,
            police_violence_fine_credits: positive(
                &file["police_amende_violence_credits"],
                "police_amende_violence_credits",
            )?,
            police_expulsion_world_ms: positive(
                &file["police_expulsion_monde_ms"],
                "police_expulsion_monde_ms",
            )?,
            police_inhabitants_per_officer: positive(
                &file["police_habitants_par_agent"],
                "police_habitants_par_agent",
            )?,
            police_relief_world_ms: positive(
                &file["police_releve_monde_ms"],
                "police_releve_monde_ms",
            )?,
            police_reinforcements: file["police_renforts"]
                .as_array()
                .ok_or_else(|| invalid("police_renforts"))?
                .iter()
                .map(|wave| {
                    Ok((
                        positive(&wave["agents"], "police_renforts")?,
                        wave["sommations"]
                            .as_u64()
                            .ok_or_else(|| invalid("police_renforts"))?,
                    ))
                })
                .collect::<Result<_, _>>()?,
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
            per_kind: by_kind("par_genre")?,
            large_ports: by_kind("grands_ports")?,
            core: functions("socle")?,
            pool: list(&file["tirage"]["fonctions"], "tirage")?,
            pool_at_least: positive(&file["tirage"]["au_moins"], "tirage")?,
            pool_one_more_per: positive(&file["tirage"]["un_de_plus_par"], "tirage")?,
            per_wing: functions("par_aile")?,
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

    /// Gives the docks of `metres` and more galleries of their own, in every kind of port.
    pub fn with_large_docks_from(mut self, metres: u64) -> Recipe {
        for own in self.own.values_mut() {
            own.large_from = Some(metres);
        }
        self.large_from = Some(metres);
        self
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

    /// What a function is for, as the page colours it.
    pub(crate) fn role(&self, function: &str) -> &'static str {
        let is = |name: &String| name == function;
        if self.berth.iter().chain(&self.orbit_berth).any(is) {
            "berth"
        } else if self.compact.as_ref().is_some_and(|c| c.plaza == function)
            || [
                &self.centre,
                &self.gallery,
                &self.concourse,
                &self.hub,
                &self.lift,
            ]
            .into_iter()
            .any(is)
        {
            "circulation"
        } else if is(&self.counter)
            || self.per_port.iter().any(is)
            || self.per_kind.values().flatten().any(is)
        {
            "authority"
        } else {
            "service"
        }
    }
}
