//! What the client shows of each catalogue object: its designation key, its sprite and the
//! functions it carries out itself. The kernel
//! keeps no display data; the server reads them here and sends them with each item.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::Sources;
use crate::facts::CLIENT_FUNCTIONS;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ItemLook {
    /// Translation key of the name, looked up by the client.
    pub designation: String,
    /// Sprite name, empty when the object has none yet.
    pub sprite: String,
    /// Names of the object's functions that the client carries out.
    pub functions: Vec<String>,
    /// Every function of the catalogue row, with its parameters, for the item's description.
    pub uses: Vec<(String, BTreeMap<String, Value>)>,
}

#[derive(Debug, Clone, Default)]
pub struct ItemLooks(BTreeMap<u64, ItemLook>);

impl ItemLooks {
    /// The looks of the `objet` catalogue; the loader has already checked its rows.
    pub fn load(sources: &Sources) -> Self {
        let rows = sources
            .catalogue
            .get("objet")
            .map(|table| table.rows.as_slice())
            .unwrap_or_default();
        ItemLooks(
            rows.iter()
                .filter_map(|row| {
                    let id = row["id"].as_str()?.parse().ok()?;
                    let text = |col: &str| row[col].as_str().unwrap_or_default().to_owned();
                    Some((
                        id,
                        ItemLook {
                            designation: text("designation"),
                            sprite: text("sprite"),
                            functions: client_functions(row),
                            uses: uses(row),
                        },
                    ))
                })
                .collect(),
        )
    }

    /// The look of an item type; an unknown type shows nothing.
    pub fn of(&self, item_type: u64) -> ItemLook {
        self.0.get(&item_type).cloned().unwrap_or_default()
    }
}

/// The client functions among the object's functions, in catalogue order.
fn client_functions(row: &Value) -> Vec<String> {
    row["fonctions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.as_object()?.keys().next().cloned())
        .filter(|name| CLIENT_FUNCTIONS.contains(&name.as_str()))
        .collect()
}

fn uses(row: &Value) -> Vec<(String, BTreeMap<String, Value>)> {
    row["fonctions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.as_object()?.iter().next())
        .map(|(name, params)| {
            let params = params
                .as_object()
                .map(|map| map.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
                .unwrap_or_default();
            (name.clone(), params)
        })
        .collect()
}
