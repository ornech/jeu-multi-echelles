//! The facts of the module properties and of the containers (specs/noyau/cargaison.md,
//! sections 3.1 and 3.4). No property nor model is named here: the data says which ones.

use kernel::{Cargo, FactPayload};
use serde_json::json;

use crate::error::LoadError;
use crate::facts::{Row, by_id, each, typed};
use crate::sources::Sources;

/// Aggregation as the data writes it, and as the fact carries it.
const AGGREGATIONS: [(&str, &str); 3] = [
    ("somme", "sum"),
    ("minimum", "minimum"),
    ("maximum", "maximum"),
];

fn aggregation(row: &Row) -> Result<&'static str, LoadError> {
    let written = row.text("agregation")?;
    AGGREGATIONS
        .iter()
        .find(|(data, _)| *data == written)
        .map(|(_, fact)| *fact)
        .ok_or_else(|| row.bad("agregation"))
}

/// The properties, then the values the equipment models declare, in file order.
pub(crate) fn definitions(src: &Sources, reason: &str) -> Result<Vec<FactPayload>, LoadError> {
    let c = &src.catalogue;
    let mut out = Vec::new();
    for r in each(c, "propriete") {
        let required = match r.number("exigee")? {
            0 => false,
            1 => true,
            _ => return Err(r.bad("exigee")),
        };
        out.push(typed(
            "catalog.property.defined",
            json!({"property": r.text("id")?, "designation": r.text("designation")?,
                   "unit": r.text("unite")?, "aggregation": aggregation(&r)?,
                   "required": required, "reason": reason}),
        )?);
    }
    for r in each(c, "declarer") {
        out.push(typed(
            "equipment.property.declared",
            json!({"equipment_model": r.text("modele_d_equipement")?,
                   "property": r.text("propriete")?, "value": r.number("valeur")?,
                   "reason": reason}),
        )?);
    }
    Ok(out)
}

/// The declarations of the starting containers, all empty, by ascending identifier.
pub(crate) fn containers(src: &Sources) -> Result<Vec<FactPayload>, LoadError> {
    let number =
        |row: &Row, column: &str| i64::try_from(row.id(column)?).map_err(|_| row.bad(column));
    by_id(&src.world, "caisson")
        .iter()
        .map(|row| {
            Ok(Cargo::declaration(
                number(row, "id")?,
                number(row, "ranger")?,
            ))
        })
        .collect()
}

/// Whether the data holds a container, hence needs the fact types of the component.
pub(crate) fn has_containers(src: &Sources) -> bool {
    each(&src.world, "caisson").next().is_some()
}
