//! The facts of the supply services (specs/noyau/service-de-ravitaillement.md, section 3.1).
//! No vessel, place nor value is named here: the data says which ones.

use kernel::{FactPayload, Supply};

use crate::error::LoadError;
use crate::facts::{Row, each};
use crate::sources::Sources;

/// The services, by ascending vessel.
pub(crate) fn services(src: &Sources) -> Result<Vec<FactPayload>, LoadError> {
    let number =
        |row: &Row, column: &str| i64::try_from(row.number(column)?).map_err(|_| row.bad(column));
    let mut services = each(&src.world, "service_de_ravitaillement")
        .map(|row| {
            Ok((
                number(&row, "vaisseau")?,
                [number(&row, "premier_lieu")?, number(&row, "second_lieu")?],
                number(&row, "acceleration")?,
                number(&row, "duree_par_caisson")?,
            ))
        })
        .collect::<Result<Vec<_>, LoadError>>()?;
    services.sort_unstable();
    Ok(services
        .into_iter()
        .map(|(vessel, stations, acceleration, handling_ms)| {
            Supply::declaration(vessel, stations, acceleration, handling_ms)
        })
        .collect())
}

/// Whether the data declares a service, hence needs the fact types of the component.
pub(crate) fn has_services(src: &Sources) -> bool {
    each(&src.world, "service_de_ravitaillement")
        .next()
        .is_some()
}
