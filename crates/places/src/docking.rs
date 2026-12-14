//! Deterministic capacities of the numbered docks of one place. The normal curve is centred on
//! a class from the recipe; its spread comes from the distinct dockable class lengths.

use std::collections::BTreeSet;

use kernel::{Context, ContextKind, DrawKey, DrawType, EntityId, bounded};

use crate::{Error, fingerprint, refuse};

/// A capacity `[length, width]` in metres for each dock, in number order. An initially moored
/// vessel raises the capacity of its own dock to at least its hull size.
pub fn dock_capacities(
    place: &str,
    root: u64,
    class_sizes: &[[u64; 2]],
    centre: [u64; 2],
    mandatory: &[Option<[u64; 2]>],
) -> Result<Vec<[u64; 2]>, Error> {
    let sizes: Vec<[u64; 2]> = class_sizes
        .iter()
        .copied()
        .filter(|size| size[0] > 0 && size[1] > 0)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    if sizes.is_empty() || !sizes.contains(&centre) {
        return refuse("places.unknown_dock_centre", place);
    }
    let mean = sizes.iter().map(|size| size[0] as f64).sum::<f64>() / sizes.len() as f64;
    let variance = sizes
        .iter()
        .map(|size| (size[0] as f64 - mean).powi(2))
        .sum::<f64>()
        / sizes.len() as f64;
    let spread = variance.sqrt().max(1.0);
    let weights: Vec<u64> = sizes
        .iter()
        .map(|size| {
            let z = (size[0] as f64 - centre[0] as f64) / spread;
            ((-0.5 * z * z).exp() * 1_000_000_000.0).round().max(1.0) as u64
        })
        .collect();
    let total: u64 = weights.iter().sum();
    let key = DrawKey {
        seed: root,
        entity: EntityId(fingerprint(place)),
        context: Context::new(ContextKind::Region, 0).expect("region context"),
        local_tick: 1,
        draw_type: DrawType::PlaceLayout,
    };
    let mut capacities = Vec::with_capacity(mandatory.len());
    for (number, required) in mandatory.iter().enumerate() {
        let mut choice = bounded(&key, number as u64, total).map_err(|error| Error {
            reason: "places.dock_draw_failed",
            detail: format!("{place}: {error:?}"),
        })?;
        let mut selected = *sizes.last().expect("validated sizes");
        for (size, weight) in sizes.iter().zip(&weights) {
            if choice < *weight {
                selected = *size;
                break;
            }
            choice -= *weight;
        }
        if let Some(required) = required {
            selected[0] = selected[0].max(required[0]);
            selected[1] = selected[1].max(required[1]);
        }
        capacities.push(selected);
    }
    Ok(capacities)
}

#[cfg(test)]
mod tests {
    use super::dock_capacities;

    #[test]
    fn the_initial_vessel_fits_and_the_draw_is_local_to_its_place() {
        let sizes = [[18, 9], [60, 18], [120, 36], [360, 108]];
        let required = [None, Some([360, 108]), None];
        let first = dock_capacities("kourou", 42, &sizes, [60, 18], &required).unwrap();
        assert_eq!(
            first,
            dock_capacities("kourou", 42, &sizes, [60, 18], &required).unwrap()
        );
        assert!(first[1][0] >= 360 && first[1][1] >= 108);
        assert_eq!(first.len(), 3);
    }
}
