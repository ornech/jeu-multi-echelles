//! The fact of the presence convention (specs/noyau/presence-a-bord.md, section 3.1): starting
//! genre, walking speed and crew-only genres, each from its own table with its own status. No
//! genre nor speed is named here: the data says which ones.

use kernel::FactPayload;
use serde_json::json;

use crate::error::{Cause, LoadError};
use crate::facts::{each, typed};
use crate::sources::Sources;

/// The presence convention, when the data gives one; refused if its starting genre is not
/// exactly once in the plan of every class `defined` holds.
pub(crate) fn convention(
    src: &Sources,
    reason: &str,
    defined: &[FactPayload],
) -> Result<Vec<FactPayload>, LoadError> {
    let Some(row) = each(&src.catalogue, "convention_de_presence").next() else {
        return Ok(Vec::new());
    };
    let starting_genre = row.text("genre_de_depart")?;
    for fact in defined {
        if let FactPayload::VesselClassDefined { plan, .. } = fact
            && plan
                .pieces
                .iter()
                .filter(|p| p.kind == starting_genre)
                .count()
                != 1
        {
            return Err(LoadError::new(Cause::PresenceStartAmbiguous));
        }
    }
    let speed = each(&src.catalogue, "vitesse_de_marche")
        .next()
        .ok_or_else(|| row.bad("genre_de_depart"))?;
    let crew_only = each(&src.catalogue, "genre_reserve")
        .map(|r| r.text("id"))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(vec![typed(
        "presence.convention.defined",
        json!({
            "starting_genre": starting_genre,
            "walking_speed": speed.number("vitesse")?,
            "crew_only_genres": crew_only,
            "reason": reason,
        }),
    )?])
}
