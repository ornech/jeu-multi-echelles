//! The facts of the distress natures (specs/noyau/appels-de-detresse.md, section 3.1). No
//! nature nor code is named here: the data says which ones.

use kernel::FactPayload;
use serde_json::json;

use crate::error::LoadError;
use crate::facts::{each, typed};
use crate::sources::Sources;

/// The distress natures, in file order.
pub(crate) fn natures(src: &Sources, reason: &str) -> Result<Vec<FactPayload>, LoadError> {
    each(&src.catalogue, "nature_de_detresse")
        .map(|r| {
            typed(
                "distress.nature.defined",
                json!({"nature": r.text("id")?, "code": r.number("code")?,
                       "designation": r.text("designation")?,
                       "transponder_code": r.number("code_de_transpondeur")?, "reason": reason}),
            )
        })
        .collect()
}

/// Whether the data lets a vessel call for help, hence needs the fact types of the component.
pub(crate) fn has_natures(src: &Sources) -> bool {
    each(&src.catalogue, "nature_de_detresse").next().is_some()
}
