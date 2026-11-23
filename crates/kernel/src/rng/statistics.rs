//! Statistical and concurrency properties of the counter-based draws
//! (`specs/noyau/hasard-a-compteur.md`: HC-T03, HC-T05, HC-T06, HC-T10).
//!
//! The seed list is fixed and versioned (Q3): a failure is a defect of the
//! generator, never bad luck. Thresholds are set for a false-alarm
//! probability near 1e-6 per check; they are test parameters, not game rules.

extern crate std;

use super::*;

const SEEDS: [u64; 4] = [1, 2, 3, 5];
const SAMPLES: u64 = 1_000_000;

fn key(seed: u64, entity: u64, tick: u64) -> DrawKey {
    DrawKey {
        seed,
        entity: EntityId(entity),
        context: Context::new(ContextKind::Region, 7).unwrap(),
        local_tick: tick,
        draw_type: DrawType::Breakdown,
    }
}

fn table(seed: u64, from: u64, to: u64) -> Vec<u64> {
    (from..to)
        .map(|i| draw(&key(seed, i % 97, i), 0).unwrap())
        .collect()
}

// HC-T03: the same keys on several threads give the same table as on one.
#[test]
fn hc_t03_threads_give_the_same_table_as_one_thread() {
    const KEYS: u64 = 40_000;
    const THREADS: u64 = 4;
    for seed in SEEDS {
        let single = table(seed, 0, KEYS);
        let chunk = KEYS / THREADS;
        let parts: Vec<Vec<u64>> = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..THREADS)
                .map(|t| scope.spawn(move || table(seed, t * chunk, (t + 1) * chunk)))
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        assert_eq!(parts.concat(), single, "seed {seed}");
    }
}

// HC-T05: chi-square uniformity of 10^6 consecutive local ticks over 1000 bins.
#[test]
fn hc_t05_bounded_values_are_uniform() {
    const BINS: usize = 1000;
    let expected = SAMPLES as f64 / BINS as f64;
    // Chi-square with 999 degrees of freedom: mean 999, deviation sqrt(1998);
    // six deviations above the mean.
    let limit = 999.0 + 6.0 * 1998f64.sqrt();
    for seed in SEEDS {
        let mut counts = [0u64; BINS];
        for tick in 0..SAMPLES {
            counts[bounded(&key(seed, 3, tick), 0, BINS as u64).unwrap() as usize] += 1;
        }
        let chi2: f64 = counts
            .iter()
            .map(|&c| (c as f64 - expected).powi(2) / expected)
            .sum();
        assert!(chi2 < limit, "seed {seed}: chi-square {chi2} above {limit}");
    }
}

// HC-T06: no correlation between the sequences of two neighbouring entities.
#[test]
fn hc_t06_neighbouring_entities_are_not_correlated() {
    const RANGE: u64 = 1 << 20;
    for seed in SEEDS {
        let (mut sx, mut sy, mut sxx, mut syy, mut sxy) = (0f64, 0f64, 0f64, 0f64, 0f64);
        for tick in 0..SAMPLES {
            let x = bounded(&key(seed, 10, tick), 0, RANGE).unwrap() as f64;
            let y = bounded(&key(seed, 11, tick), 0, RANGE).unwrap() as f64;
            sx += x;
            sy += y;
            sxx += x * x;
            syy += y * y;
            sxy += x * y;
        }
        let n = SAMPLES as f64;
        let cov = sxy / n - (sx / n) * (sy / n);
        let var_x = sxx / n - (sx / n).powi(2);
        let var_y = syy / n - (sy / n).powi(2);
        let r = cov / (var_x * var_y).sqrt();
        // Under independence r is close to a normal of deviation 1/sqrt(n).
        assert!(r.abs() * n.sqrt() < 5.0, "seed {seed}: correlation {r}");
    }
}

// HC-T10: frequency of a draw of probability p ppm over 10^6 keys.
#[test]
fn hc_t10_frequency_matches_the_probability() {
    for seed in SEEDS {
        for ppm in [1u64, 1_000, 250_000, 500_000, 999_000] {
            let hits = (0..SAMPLES)
                .filter(|&tick| chance_ppm(&key(seed, 5, tick), 0, ppm).unwrap())
                .count() as f64;
            let p = ppm as f64 / 1_000_000.0;
            let mean = SAMPLES as f64 * p;
            let deviation = (SAMPLES as f64 * p * (1.0 - p)).sqrt();
            // Five deviations, at least three hits of slack for rare events.
            let slack = (5.0 * deviation).max(3.0);
            assert!(
                (hits - mean).abs() <= slack,
                "seed {seed}, {ppm} ppm: {hits} hits, expected {mean} +- {slack}"
            );
        }
    }
}
