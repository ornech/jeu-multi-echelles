//! Which facts are kept for good and how long the others are
//! (`data/monde-reference/parametres/conservation.json`,
//! `specs/noyau/suppression-des-faits.md`). The file counts real days; the kernel receives
//! world time only.

use kernel::FactPayload;
use serde_json::{Value, json};

use crate::error::{Cause, LoadError};
use crate::facts::typed;
use crate::sources::{Layout, Sources, check_parameter, read_json};
use crate::time::read_time;

const REAL_DAY_MS: u64 = 86_400_000;

/// A sort of facts kept for good.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptSort {
    pub fact_type: String,
    /// The ledger reason the sort is restricted to; `None`: every fact of the type.
    pub ledger_reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetentionParameters {
    /// World time an ordinary fact is kept, in milliseconds.
    pub duration_ms: i64,
    pub kept: Vec<KeptSort>,
}

/// Reads and checks `conservation.json` of `layout`; `None` when the file is not there.
pub(crate) fn read_retention(layout: &Layout) -> Result<Option<RetentionParameters>, LoadError> {
    let file = layout.parameters.join("conservation.json");
    if !file.exists() {
        return Ok(None);
    }
    let data = read_json(&file)?;
    let k = read_time(layout)?.k;
    check_retention(layout, &data, &file.display().to_string(), k).map(Some)
}

/// Checks retention parameters already read against the schema of `layout`, and converts the
/// duration with `k`; `file` names their origin in errors.
pub fn check_retention(
    layout: &Layout,
    data: &Value,
    file: &str,
    k: u64,
) -> Result<RetentionParameters, LoadError> {
    check_parameter(layout, "conservation.schema.json", data, file)?;
    let days = "duree_faits_ordinaires_jours_reels";
    let malformed = |key: &str| LoadError::at(Cause::FactMalformed, file, None, Some(key));
    let duration_ms = data[days]
        .as_u64()
        .and_then(|days| days.checked_mul(REAL_DAY_MS))
        .and_then(|real| real.checked_mul(k))
        .and_then(|world| i64::try_from(world).ok())
        .ok_or_else(|| malformed(days))?;
    let sorts = "sortes_conservees";
    let kept = data[sorts]
        .as_array()
        .ok_or_else(|| malformed(sorts))?
        .iter()
        .map(|sort| {
            Ok(KeptSort {
                fact_type: sort["type_de_fait"]
                    .as_str()
                    .ok_or_else(|| malformed(sorts))?
                    .to_string(),
                ledger_reason: sort["motif_comptable"].as_str().map(str::to_string),
            })
        })
        .collect::<Result<_, LoadError>>()?;
    Ok(RetentionParameters { duration_ms, kept })
}

/// The definition facts of the retention of the world.
pub(crate) fn definitions(src: &Sources, reason: &str) -> Result<Vec<FactPayload>, LoadError> {
    let Some(retention) = &src.retention else {
        return Ok(Vec::new());
    };
    let mut facts = vec![typed(
        "retention.duration.defined",
        json!({"duration_ms": retention.duration_ms, "reason": reason}),
    )?];
    for sort in &retention.kept {
        facts.push(typed(
            "retention.kind.defined",
            json!({"fact_type": sort.fact_type, "ledger_reason": sort.ledger_reason,
                   "reason": reason}),
        )?);
    }
    Ok(facts)
}
