//! What a port holds (section 3.2), read from data: the code knows roles, never names.

use crate::{Error, Module, refuse};
use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recipe {
    /// The function every wing hangs from.
    pub(crate) centre: String,
    pub(crate) gallery: String,
    /// The functions of one dock, from the gallery outwards; the last one is the landing pad.
    pub(crate) berth: Vec<String>,
    pub(crate) berths_per_wing: u64,
    pub(crate) per_port: Vec<String>,
    pub(crate) per_wing: Vec<String>,
    /// (function, slice): one for each started slice of inhabitants.
    pub(crate) per_inhabitants: Vec<(String, u64)>,
    pub(crate) attempts: u64,
}

impl Recipe {
    /// Reads a recipe; every function it names must be filled by one of `modules`.
    pub fn parse(text: &str, modules: &[Module]) -> Result<Recipe, Error> {
        let invalid = |field: &str| Error {
            reason: "places.recipe_invalid",
            detail: field.to_string(),
        };
        let file: Value = serde_json::from_str(text).map_err(|_| invalid("json"))?;
        let function = |value: &Value, field: &str| {
            let name = value.as_str().ok_or_else(|| invalid(field))?;
            if modules.iter().any(|module| module.function == name) {
                Ok(name.to_string())
            } else {
                refuse("places.no_module", name)
            }
        };
        let list = |field: &str| file[field].as_array().ok_or_else(|| invalid(field));
        let functions = |field: &str| -> Result<Vec<String>, Error> {
            list(field)?.iter().map(|v| function(v, field)).collect()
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
        Ok(Recipe {
            centre: function(&file["centre"], "centre")?,
            gallery: function(&file["galerie"], "galerie")?,
            berth,
            berths_per_wing: positive(&file["postes_par_aile"], "postes_par_aile")?,
            per_port: functions("par_port")?,
            per_wing: functions("par_aile")?,
            per_inhabitants: list("par_habitants")?
                .iter()
                .map(|entry| {
                    Ok((
                        function(&entry["fonction"], "par_habitants")?,
                        positive(&entry["tranche"], "par_habitants")?,
                    ))
                })
                .collect::<Result<_, Error>>()?,
            attempts: positive(&file["essais_au_plus"], "essais_au_plus")?,
        })
    }
}
