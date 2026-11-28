//! The facts of the ledger units and of the starting accounts
//! (specs/noyau/credits-et-achats.md, section 3.1). No unit nor amount is named here: the data
//! says which ones.

use kernel::{Credit, FactPayload};
use serde_json::json;

use crate::error::LoadError;
use crate::facts::{Row, each, typed};
use crate::sources::Sources;

/// The units the ledger counts, in file order.
pub(crate) fn units(src: &Sources, reason: &str) -> Result<Vec<FactPayload>, LoadError> {
    each(&src.catalogue, "unite")
        .map(|r| {
            typed(
                "ledger.unit.defined",
                json!({"unit": r.text("id")?, "designation": r.text("designation")?,
                       "decimals": r.number("decimales")?, "reason": reason}),
            )
        })
        .collect()
}

/// The openings of the starting accounts, by ascending place.
pub(crate) fn accounts(src: &Sources) -> Result<Vec<FactPayload>, LoadError> {
    let number =
        |row: &Row, column: &str| i64::try_from(row.number(column)?).map_err(|_| row.bad(column));
    let mut openings = each(&src.world, "caisse")
        .map(|row| Ok((number(&row, "lieu")?, number(&row, "solde_initial")?)))
        .collect::<Result<Vec<_>, LoadError>>()?;
    openings.sort_unstable();
    Ok(openings
        .into_iter()
        .map(|(place, balance)| Credit::opening(place, balance))
        .collect())
}

/// Whether the data opens an account, hence needs the fact types of the component.
pub(crate) fn has_accounts(src: &Sources) -> bool {
    each(&src.world, "caisse").next().is_some()
}
