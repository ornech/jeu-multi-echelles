//! The facts of the rescue services (specs/noyau/service-de-depannage.md, section 3.1). No
//! vessel, place, nature nor value is named here: the data says which ones.

use kernel::{FactPayload, Rescue};

use crate::error::LoadError;
use crate::facts::{Row, each};
use crate::sources::Sources;

/// The responses of the column `reponse`, as the facts number them: a convention with the
/// kernel. A nature without response has no fact.
const RESPONSES: [(&str, Option<i64>); 3] = [
    ("transfert", Some(1)),
    ("remorquage", Some(2)),
    ("aucune", None),
];

fn number(row: &Row, column: &str) -> Result<i64, LoadError> {
    i64::try_from(row.number(column)?).map_err(|_| row.bad(column))
}

/// The response to each distress nature, in file order.
pub(crate) fn responses(src: &Sources, reason: &str) -> Result<Vec<FactPayload>, LoadError> {
    let mut responses = Vec::new();
    for row in each(&src.catalogue, "nature_de_detresse") {
        let named = row.text("reponse")?;
        let (_, response) = RESPONSES
            .iter()
            .find(|(name, _)| *name == named)
            .ok_or_else(|| row.bad("reponse"))?;
        if let Some(response) = *response {
            responses.push(Rescue::response(number(&row, "code")?, response, reason));
        }
    }
    Ok(responses)
}

/// The services, by ascending vessel.
pub(crate) fn services(src: &Sources) -> Result<Vec<FactPayload>, LoadError> {
    let mut services = each(&src.world, "service_de_depannage")
        .map(|row| {
            Ok([
                number(&row, "vaisseau")?,
                number(&row, "base")?,
                number(&row, "acceleration")?,
                number(&row, "prix_du_carburant")?,
                number(&row, "marge_de_carburant")?,
                number(&row, "duree_du_plein")?,
            ])
        })
        .collect::<Result<Vec<_>, LoadError>>()?;
    services.sort_unstable();
    Ok(services
        .into_iter()
        .map(|[vessel, base, acceleration, price, margin, duration]| {
            // Without a duration, a tank is filled at once.
            let duration = Some(duration).filter(|ms| *ms > 0);
            Rescue::declaration(vessel, base, acceleration, price, margin, duration)
        })
        .collect())
}

/// Whether the data declares a service, hence needs the fact types of the component.
pub(crate) fn has_services(src: &Sources) -> bool {
    each(&src.world, "service_de_depannage").next().is_some()
}
