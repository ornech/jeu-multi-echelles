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

type Opening = fn(i64, i64) -> FactPayload;

/// The tables of the starting accounts, the column that names the holder and the opening of
/// such a holder: stations first, then characters, then organisations.
const ACCOUNTS: [(&str, &str, Opening); 3] = [
    ("caisse", "lieu", Credit::opening),
    ("caisse_de_personnage", "personnage", Credit::owner_opening),
    (
        "caisse_d_organisation",
        "organisation",
        Credit::owner_opening,
    ),
];

/// The openings of the starting accounts, by table, then by ascending holder; then the refill
/// levels of the stations that declare one.
pub(crate) fn accounts(src: &Sources) -> Result<Vec<FactPayload>, LoadError> {
    let number =
        |row: &Row, column: &str| i64::try_from(row.number(column)?).map_err(|_| row.bad(column));
    let mut facts = Vec::new();
    for (table, holder, opening) in ACCOUNTS {
        let mut openings = each(&src.world, table)
            .map(|row| Ok((number(&row, holder)?, number(&row, "solde_initial")?)))
            .collect::<Result<Vec<_>, LoadError>>()?;
        openings.sort_unstable();
        facts.extend(
            openings
                .into_iter()
                .map(|(holder, balance)| opening(holder, balance)),
        );
    }
    let mut refills = each(&src.world, "caisse")
        .filter(|row| !row.row["niveau_de_renflouement"].is_null())
        .map(|row| {
            Ok((
                number(&row, "lieu")?,
                number(&row, "niveau_de_renflouement")?,
            ))
        })
        .collect::<Result<Vec<_>, LoadError>>()?;
    refills.sort_unstable();
    facts.extend(
        refills
            .into_iter()
            .map(|(station, level)| Credit::refill(station, level)),
    );
    Ok(facts)
}

/// Whether the data opens an account, hence needs the fact types of the component.
pub(crate) fn has_accounts(src: &Sources) -> bool {
    ACCOUNTS
        .iter()
        .any(|(table, ..)| each(&src.world, table).next().is_some())
}
