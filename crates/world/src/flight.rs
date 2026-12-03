//! The facts of the flight convention, of the flight limit and of the starting tanks
//! (specs/noyau/vol-et-carburant.md, section 3.1). No acceleration, vessel nor quantity is
//! named here: the data says which ones.

use kernel::{FactPayload, Flight};
use serde_json::json;

use crate::error::LoadError;
use crate::facts::{Row, each, typed};
use crate::sources::Sources;

/// The columns of a flight convention and the fields of its fact.
const CONVENTION: [(&str, &str); 9] = [
    ("unite", "unit"),
    ("motif_initial", "initial_reason"),
    ("motif_de_plein", "refuel_reason"),
    ("motif_de_combustion", "burn_reason"),
    ("masse", "mass_property"),
    ("poussee", "thrust_property"),
    ("vitesse_d_ejection", "exhaust_velocity_property"),
    ("capacite_du_reservoir", "tank_capacity_property"),
    ("capacite_de_caisson", "container_capacity_property"),
];

/// The flight conventions, in file order: the kernel accepts one.
pub(crate) fn conventions(src: &Sources, reason: &str) -> Result<Vec<FactPayload>, LoadError> {
    each(&src.catalogue, "convention_de_vol")
        .map(|r| {
            let mut fields = serde_json::Map::new();
            for (column, field) in CONVENTION {
                fields.insert(field.to_string(), json!(r.text(column)?));
            }
            fields.insert("reason".to_string(), json!(reason));
            typed("flight.convention.defined", fields.into())
        })
        .collect()
}

/// The flight limits, in file order: the kernel accepts one.
pub(crate) fn limits(src: &Sources, reason: &str) -> Result<Vec<FactPayload>, LoadError> {
    each(&src.catalogue, "limite_de_vol")
        .map(|r| {
            typed(
                "flight.limit.defined",
                json!({"max_acceleration": r.number("acceleration_maximale")?, "reason": reason}),
            )
        })
        .collect()
}

/// The fillings of the starting tanks, by ascending vessel.
pub(crate) fn tanks(src: &Sources) -> Result<Vec<FactPayload>, LoadError> {
    let number =
        |row: &Row, column: &str| i64::try_from(row.number(column)?).map_err(|_| row.bad(column));
    let units = each(&src.catalogue, "convention_de_vol")
        .map(|r| r.text("unite"))
        .collect::<Result<Vec<_>, LoadError>>()?;
    let mut fillings = each(&src.world, "plein_initial")
        .map(|row| {
            if !units.contains(&row.text("unite")?) {
                return Err(row.bad("unite"));
            }
            Ok((number(&row, "vaisseau")?, number(&row, "quantite")?))
        })
        .collect::<Result<Vec<_>, LoadError>>()?;
    fillings.sort_unstable();
    Ok(fillings
        .into_iter()
        .map(|(vessel, quantity)| Flight::tank_filling(vessel, quantity))
        .collect())
}

/// Whether the data lets a vessel fly or fills a tank, hence needs the fact types of the
/// component.
pub(crate) fn has_flights(src: &Sources) -> bool {
    each(&src.catalogue, "limite_de_vol").next().is_some()
        || each(&src.catalogue, "convention_de_vol").next().is_some()
        || each(&src.world, "plein_initial").next().is_some()
}
