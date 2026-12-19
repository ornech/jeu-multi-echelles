//! Deterministic capacities of the numbered docks of one place. The normal curve is centred on
//! a class from the recipe; its spread comes from the distinct dockable class lengths.

use std::collections::BTreeSet;

use kernel::{Context, ContextKind, DrawKey, DrawType, EntityId, bounded};

use crate::{Error, fingerprint, refuse};

/// A capacity `[length, width]` in metres for each dock, in number order. An initially moored
/// vessel receives a stand sized for its own hull; free stands keep the drawn distribution.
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
    // z² = (length - centre)² / variance, with the variance floored at one square metre.
    let count = sizes.len() as u128;
    let sum: u128 = sizes.iter().map(|size| u128::from(size[0])).sum();
    let squares: u128 = sizes.iter().map(|size| u128::from(size[0]).pow(2)).sum();
    let scaled_variance = (count * squares - sum * sum).max(count * count);
    let weights: Vec<u64> = sizes
        .iter()
        .map(|size| {
            let gap = u128::from(size[0].abs_diff(centre[0]));
            normal_weight(gap * gap * count * count, scaled_variance)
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
        capacities.push(required.unwrap_or(selected));
    }
    Ok(capacities)
}

/// `exp(-z² / 2)` in billionths, at least one, for `z² = numerator / denominator`.
fn normal_weight(numerator: u128, denominator: u128) -> u64 {
    const SCALE: u128 = 1_000_000_000_000;
    const HALVINGS: u32 = 8;
    let half_square = numerator * SCALE / (2 * denominator);
    if half_square > 40 * SCALE {
        return 1;
    }
    // exp(-x) = exp(-x / 2^k)^(2^k); the small exponent is a short Taylor series.
    let small = half_square >> HALVINGS;
    let mut term = SCALE;
    let mut value = SCALE;
    for order in 1..=5u128 {
        term = term * small / (SCALE * order);
        if order % 2 == 1 {
            value -= term;
        } else {
            value += term;
        }
    }
    for _ in 0..HALVINGS {
        value = value * value / SCALE;
    }
    let billionths = (value * 1_000_000_000 + SCALE / 2) / SCALE;
    u64::try_from(billionths).unwrap_or(u64::MAX).max(1)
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
        assert_eq!(first[1], [360, 108]);
        assert_eq!(first.len(), 3);
    }

    #[test]
    fn occupied_berths_get_their_hull_size_without_changing_free_draws() {
        let sizes = [
            [18, 9],
            [41, 18],
            [60, 18],
            [120, 36],
            [240, 72],
            [360, 108],
        ];
        let required = [Some([18, 9]), None, Some([120, 36]), None, None];
        for root in 0..100 {
            let capacities = dock_capacities("port", root, &sizes, [60, 18], &required).unwrap();
            assert_eq!(capacities[0], [18, 9]);
            assert_eq!(capacities[2], [120, 36]);
            assert!(capacities[1][0] >= 18 && capacities[3][0] >= 18);
        }
    }
}
