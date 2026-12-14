//! The look of each port: a material, an accent colour and a wear, drawn from data so that no two
//! ports share their material and accent. Display only: the world knows nothing of it.

use crate::{Error, fingerprint, refuse};
use kernel::{Context, ContextKind, DrawKey, DrawType, EntityId, bounded};
use serde_json::Value;
use starting_world::settlements::Settlement;
use std::collections::BTreeSet;

/// The colours and wears a port may take.
#[derive(Clone, Debug)]
pub struct Styles {
    /// The colours of the walls and the floor.
    materials: Vec<(String, String)>,
    accents: Vec<String>,
    /// Stains per 100 m² of floor.
    wears: Vec<u64>,
}

/// The look of one port.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Style {
    pub walls: String,
    pub floor: String,
    pub accent: String,
    pub wear: u64,
}

fn colour(value: &Value) -> Option<String> {
    let text = value.as_str()?;
    let digits = text.strip_prefix('#')?;
    let valid = digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit());
    valid.then(|| text.to_string())
}

impl Styles {
    pub fn parse(text: &str) -> Result<Styles, Error> {
        let invalid = |field: &str| Error {
            reason: "places.style_invalid",
            detail: field.to_string(),
        };
        let file: Value = serde_json::from_str(text).map_err(|_| invalid("json"))?;
        let list = |field: &str| {
            file[field]
                .as_array()
                .filter(|items| !items.is_empty())
                .ok_or_else(|| invalid(field))
        };
        let materials = list("materiaux")?
            .iter()
            .map(|m| Some((colour(&m["murs"])?, colour(&m["sol"])?)))
            .collect::<Option<_>>();
        let accents = list("accents")?.iter().map(colour).collect::<Option<_>>();
        let wears = list("usures")?
            .iter()
            .map(Value::as_u64)
            .collect::<Option<_>>();
        Ok(Styles {
            materials: materials.ok_or_else(|| invalid("materiaux"))?,
            accents: accents.ok_or_else(|| invalid("accents"))?,
            wears: wears.ok_or_else(|| invalid("usures"))?,
        })
    }

    /// The style of each of `bases`, in their order. No two of the bases for which `unique`
    /// holds share their material and accent; the others draw freely.
    pub fn assign(
        &self,
        bases: &[&Settlement],
        root: u64,
        unique: impl Fn(&Settlement) -> bool,
    ) -> Result<Vec<Style>, Error> {
        let pairs = self.materials.len() * self.accents.len();
        let Ok(context) = Context::new(ContextKind::Region, 0) else {
            return refuse("places.style_invalid", "context");
        };
        let distinct = bases.iter().filter(|base| unique(base)).count();
        if distinct > pairs {
            return refuse("places.style_exhausted", distinct.to_string());
        }
        let mut taken = BTreeSet::new();
        let mut styles = Vec::new();
        for base in bases {
            let key = DrawKey {
                seed: root,
                entity: EntityId(fingerprint(&format!("style/{}", base.id))),
                context,
                local_tick: 0,
                draw_type: DrawType::PlaceLayout,
            };
            let below = |index: u64, range: usize| {
                bounded(&key, index, range as u64).map_or(0, |v| v as usize)
            };
            let mut pair = below(0, pairs);
            while unique(base) && !taken.insert(pair) {
                pair = (pair + 1) % pairs;
            }
            let (walls, floor) = self.materials[pair / self.accents.len()].clone();
            styles.push(Style {
                walls,
                floor,
                accent: self.accents[pair % self.accents.len()].clone(),
                wear: self.wears[below(1, self.wears.len())],
            });
        }
        Ok(styles)
    }
}
