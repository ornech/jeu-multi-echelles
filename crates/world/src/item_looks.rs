//! What the client shows of each catalogue object: its designation key and its sprite. The kernel
//! keeps no display data; the server reads them here and sends them with each item.

use std::collections::BTreeMap;

use crate::Sources;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ItemLook {
    /// Translation key of the name, looked up by the client.
    pub designation: String,
    /// Sprite name, empty when the object has none yet.
    pub sprite: String,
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
