//! The fact of the radar convention (specs/noyau/radar-de-bord.md, section 3.1): viewing genre
//! and range. No genre nor range is named here: the data says which ones.

use kernel::FactPayload;
use serde_json::json;

use crate::error::LoadError;
use crate::facts::{each, typed};
use crate::sources::Sources;

/// The radar convention, when the data gives one.
pub(crate) fn convention(src: &Sources, reason: &str) -> Result<Vec<FactPayload>, LoadError> {
    let Some(row) = each(&src.catalogue, "convention_de_radar").next() else {
        return Ok(Vec::new());
    };
    Ok(vec![typed(
        "radar.convention.defined",
        json!({
            "viewing_genre": row.text("genre_de_consultation")?,
            "range_m": row.number("portee")?,
            "reason": reason,
        }),
    )?])
}
