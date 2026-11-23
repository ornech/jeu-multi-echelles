//! Temporal regimes: decay (half-life, read-time evaluation) and accumulation
//! (`specs/noyau/regimes-temporels.md`; TL-T04, TL-T05, TL-T06, TL-T12 of
//! `specs/noyau/temps-logique-et-ticks.md`). Test values (half-lives, deltas) are test choices,
//! not world values. The generator below is a local counter-style mixer of (seed, index): no global
//! state, same input same output.

use kernel::{
    Accumulation, AccumulationError, DECAY_TABLE, DECAY_VALUE_MAX, DecayError, DecayState,
    EvaluationCounter, HalfLife, RegionClock, TickDuration, WorldTime,
};

const SEEDS: u64 = 300;
const TEN_YEARS_MS: u64 = 10 * 365 * 24 * 3600 * 1000;

/// SplitMix64 finalizer of (seed, index).
fn mix(seed: u64, index: u64) -> u64 {
    let mut z = seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(index.wrapping_mul(0xD1B5_4A32_D192_ED03))
        .wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn below(seed: u64, index: u64, bound: u64) -> u64 {
    ((u128::from(mix(seed, index)) * u128::from(bound)) >> 64) as u64
}

fn half_life(ms: u64) -> HalfLife {
    HalfLife::new(ms).expect("half-life is positive")
}

fn state(value: i64, at: i64, h_ms: u64) -> DecayState {
    DecayState::new(value, WorldTime(at), half_life(h_ms)).expect("anchor is in range")
}

fn read(s: &DecayState, at: i64) -> i64 {
    s.value_at(WorldTime(at), &mut EvaluationCounter::new())
        .expect("read is admitted")
}

// ---- Arbitrary-precision reference (independent of the kernel method) ------------------------
// Fixed point Q0.128 in u128. 2^(-f) = exp(-f ln 2), exp by its alternating series; ln 2 by
// sum 1/(k 2^k). Errors are of the order of 2^-120, against a bound of one unit on 2^40.

fn mulhi(a: u128, b: u128) -> u128 {
    let (a1, a0) = (a >> 64, a & u128::from(u64::MAX));
    let (b1, b0) = (b >> 64, b & u128::from(u64::MAX));
    let mid = a1 * b0 + ((a0 * b0) >> 64);
    let mid2 = a0 * b1 + (mid & u128::from(u64::MAX));
    a1 * b1 + (mid >> 64) + (mid2 >> 64)
}

fn ln2_q128() -> u128 {
    (1..=127u32)
        .map(|k| (1u128 << (128 - k)) / u128::from(k))
        .sum()
}

/// `r / h` in Q0.128 by long division (r < h <= 2^63).
fn fraction_q128(r: u64, h: u64) -> u128 {
    let (h, mut rem, mut out) = (u128::from(h), u128::from(r), 0u128);
    for _ in 0..128 {
        rem <<= 1;
        out <<= 1;
        if rem >= h {
            rem -= h;
            out |= 1;
        }
    }
    out
}

/// 2^(-r/h) in Q0.128 for 0 < r < h.
fn exp2_neg_q128(r: u64, h: u64) -> u128 {
    let x = mulhi(ln2_q128(), fraction_q128(r, h));
    let (mut pos, mut neg, mut term) = (0u128, 0u128, x);
    for k in 1..=60u128 {
        if k % 2 == 1 {
            pos += term;
        } else {
            neg += term;
        }
        term = mulhi(term, x) / (k + 1);
    }
    0u128.wrapping_sub(pos - neg)
}

/// Bounds `(lo, hi)` of the admitted integers for `|v0| * 2^(-delta/h)`: the exact value is
/// `e + frac`; an integer `m` is within one unit of it iff `lo <= m <= hi`.
fn reference_bounds(v0: i64, delta: u64, h: u64) -> (u64, u64) {
    let (n, r) = (delta / h, delta % h);
    let v = v0.unsigned_abs();
    let (int_part, frac_nonzero) = if r == 0 {
        let shifted = if n >= 64 { 0 } else { v >> n };
        let lost = if n >= 64 {
            v != 0
        } else {
            v & ((1u64 << n) - 1) != 0
        };
        (shifted, lost)
    } else {
        let res = exp2_neg_q128(r, h);
        let (rh, rl) = (res >> 64, res & u128::from(u64::MAX));
        let a = u128::from(v) * rh;
        let (low, carry) = (a << 64).overflowing_add(u128::from(v) * rl);
        let high = (a >> 64) + u128::from(carry);
        let shifted = high.checked_shr(n as u32).unwrap_or(0);
        let lost_bits = if n >= 128 {
            high != 0
        } else {
            high & ((1u128 << n) - 1) != 0
        };
        (shifted as u64, low != 0 || lost_bits || r != 0)
    };
    let lo = if frac_nonzero {
        int_part
    } else {
        int_part.saturating_sub(1)
    };
    (lo, int_part + 1)
}

fn assert_within_one_unit(v0: i64, delta: u64, h: u64) {
    let got = read(&state(v0, 0, h), delta as i64);
    let (lo, hi) = reference_bounds(v0, delta, h);
    assert!(
        got.signum() * v0.signum() >= 0,
        "sign of {v0} at {delta}/{h}"
    );
    let m = got.unsigned_abs();
    assert!(
        (lo..=hi).contains(&m),
        "v0={v0} delta={delta} h={h}: got {got}, admitted {lo}..={hi}"
    );
}

// ---- TL-T12, RT-I4: error at most one unit ---------------------------------------------------

#[test]
fn tl_t12_error_is_at_most_one_unit_against_the_reference() {
    // TL-T12: random values, half-lives and instants.
    for seed in 0..SEEDS {
        let v0 = below(seed, 0, 2 * DECAY_VALUE_MAX as u64 + 1) as i64 - DECAY_VALUE_MAX;
        let h = 1 + below(seed, 1, TEN_YEARS_MS);
        let delta = below(seed, 2, 70 * h);
        assert_within_one_unit(v0, delta, h);
    }
}

#[test]
fn tl_t12_error_is_at_most_one_unit_at_the_corner_cases() {
    // TL-T12: V_max, delta = 0, delta = H, delta = n*H, delta = H - 1, H = 1, H of ten years.
    for h in [1, 2, 3, 1_000, 86_400_000, TEN_YEARS_MS, 1 << 40] {
        for v0 in [0, 1, -1, 3, 1_000_003, DECAY_VALUE_MAX, -DECAY_VALUE_MAX] {
            for delta in [
                0,
                1,
                h - 1,
                h,
                h + 1,
                2 * h,
                10 * h,
                39 * h,
                40 * h,
                63 * h,
                64 * h,
                100 * h,
            ] {
                assert_within_one_unit(v0, delta, h);
            }
        }
    }
}

#[test]
fn tl_t12_rounding_is_to_nearest_with_ties_away_from_zero() {
    // TL-T12 (examples): half of 3 is 1.5 and rounds to 2; a quarter of 1 rounds to 0.
    assert_eq!(read(&state(1_000, 0, 100), 100), 500);
    assert_eq!(read(&state(3, 0, 100), 100), 2);
    assert_eq!(read(&state(-3, 0, 100), 100), -2);
    assert_eq!(read(&state(1, 0, 100), 100), 1);
    assert_eq!(read(&state(1, 0, 100), 200), 0);
    assert_eq!(read(&state(DECAY_VALUE_MAX, 0, 100), 64 * 100), 0);
}

// ---- TL-T04, RT-I1: reading writes nothing, reading history is irrelevant -------------------

#[test]
fn tl_t04_reading_every_tick_or_once_gives_the_same_integer() {
    // TL-T04 (metamorphic).
    for seed in 0..SEEDS {
        let v0 = below(seed, 0, 2_000_001) as i64 - 1_000_000;
        let h = 1 + below(seed, 1, 5_000);
        let anchor = below(seed, 2, 1_000) as i64;
        let s = state(v0, anchor, h);
        let before = s.clone();
        let end = anchor + below(seed, 3, 20 * h) as i64;
        let mut counter = EvaluationCounter::new();
        let mut last = 0;
        for t in anchor..=end {
            last = s.value_at(WorldTime(t), &mut counter).unwrap();
        }
        let once = s
            .value_at(WorldTime(end), &mut EvaluationCounter::new())
            .unwrap();
        assert_eq!(last, once, "seed {seed}");
        assert_eq!(s, before, "reads must write nothing (seed {seed})");
    }
}

// ---- TL-T05, RT-I1 and A4: nothing is evaluated without a read -----------------------------

#[test]
fn tl_t05_advancing_the_clock_evaluates_nothing() {
    // TL-T05 (partial: the counter belongs to reads by construction; the test checks that ten
    // years of clock advance with 10 000 variables triggers no evaluation).
    let states: Vec<DecayState> = (0..10_000u64)
        .map(|i| state(1 + i as i64, 0, 1 + 3_600_000 * (1 + i % 50)))
        .collect();
    let mut counter = EvaluationCounter::new();
    let mut clock = RegionClock::new(TickDuration::new(TickDuration::REGION_DEFAULT_MS).unwrap());
    clock
        .advance(TEN_YEARS_MS / TickDuration::REGION_DEFAULT_MS)
        .unwrap();
    assert_eq!(counter.count(), 0);
    let at = clock.time();
    states[7].value_at(at, &mut counter).unwrap();
    assert_eq!(counter.count(), 1);
}

// ---- TL-T06, RT-I3: an accumulation changes only by a fact ----------------------------------

#[test]
fn tl_t06_an_accumulation_changes_only_when_a_fact_modifies_it() {
    // TL-T06 (partial: the type has no time input; the test checks the value across clock ticks
    // and that the final value is the sum of the facts).
    for seed in 0..SEEDS {
        let mut acc = Accumulation::new(below(seed, 0, 1_000) as i64);
        let mut sum = acc.value();
        let mut clock = RegionClock::new(TickDuration::new(60_000).unwrap());
        for tick in 0..100u64 {
            clock.advance(1).unwrap();
            let before = acc.value();
            if below(seed, 1 + tick, 4) == 0 {
                let delta = below(seed, 1_000 + tick, 2_001) as i64 - 1_000;
                acc.apply(delta).unwrap();
                sum += delta;
                assert_eq!(acc.value(), before + delta);
            } else {
                assert_eq!(acc.value(), before, "no fact at tick {tick} (seed {seed})");
            }
        }
        assert_eq!(acc.value(), sum, "seed {seed}");
    }
}

// ---- RT-T01: the table ------------------------------------------------------------------------

#[test]
fn rt_t01_each_table_constant_squares_to_the_previous_one() {
    // RT-T01: |c_j^2 - c_(j-1) * 2^64| <= 1.5 * 2^64 in Q0.128, with c_0 = 1/2 (each constant is
    // rounded to nearest: 2*c_j*0.5 ulp + 0.5 ulp of c_(j-1) < 1.5 * 2^64).
    let mut previous: u128 = 1 << 63;
    for (j, &c) in DECAY_TABLE.iter().enumerate() {
        let square = u128::from(c) * u128::from(c);
        let target = previous << 64;
        let diff = square.abs_diff(target);
        assert!(
            diff <= 3 << 63,
            "c_{} breaks the squaring chain by {diff}",
            j + 1
        );
        previous = u128::from(c);
    }
    assert_eq!(DECAY_TABLE.len(), 48);
}

// ---- RT-T02, RT-I5: sign and magnitude -------------------------------------------------------

#[test]
fn rt_t02_sign_is_symmetric_and_magnitude_never_grows() {
    for seed in 0..SEEDS {
        let v0 = below(seed, 0, DECAY_VALUE_MAX as u64 + 1) as i64;
        let h = 1 + below(seed, 1, 100_000);
        let at = below(seed, 2, 30 * h) as i64;
        let (pos, neg) = (read(&state(v0, 0, h), at), read(&state(-v0, 0, h), at));
        assert_eq!(pos, -neg, "seed {seed}");
        assert!((0..=v0).contains(&pos), "seed {seed}");
    }
    assert_eq!(read(&state(0, 0, 10), 1_000), 0);
}

// ---- RT-T03, RT-I2: re-anchoring only by a fact ---------------------------------------------

#[test]
fn rt_t03_a_fact_re_anchors_at_the_value_read_plus_the_variation() {
    for seed in 0..SEEDS {
        let v0 = below(seed, 0, 2_000_001) as i64 - 1_000_000;
        let h = 1 + below(seed, 1, 10_000);
        let s = state(v0, 0, h);
        let at = below(seed, 2, 12 * h) as i64;
        let delta = below(seed, 3, 2_001) as i64 - 1_000;
        let mut counter = EvaluationCounter::new();
        let next = s.modified(WorldTime(at), delta, &mut counter).unwrap();
        assert_eq!(next.anchor_value(), read(&s, at) + delta, "seed {seed}");
        assert_eq!(next.anchor_time(), WorldTime(at));
        assert_eq!(next.half_life(), s.half_life());
        assert_eq!(counter.count(), 1);
        // The original is untouched: a modification builds a new state.
        assert_eq!(s.anchor_time(), WorldTime(0));
    }
}

// ---- RT-T04, RT-I6 and RT-I7: typed refusals -------------------------------------------------

#[test]
fn rt_t04_invalid_inputs_are_refused_not_corrected() {
    assert_eq!(HalfLife::new(0), Err(DecayError::ZeroHalfLife));
    let h = half_life(1_000);
    assert_eq!(
        DecayState::new(DECAY_VALUE_MAX + 1, WorldTime(0), h),
        Err(DecayError::ValueOutOfRange)
    );
    assert_eq!(
        DecayState::new(-DECAY_VALUE_MAX - 1, WorldTime(0), h),
        Err(DecayError::ValueOutOfRange)
    );
    assert_eq!(
        DecayState::new(i64::MIN, WorldTime(0), h),
        Err(DecayError::ValueOutOfRange)
    );
    assert!(DecayState::new(DECAY_VALUE_MAX, WorldTime(0), h).is_ok());
    assert!(DecayState::new(-DECAY_VALUE_MAX, WorldTime(0), h).is_ok());

    let s = state(100, 50, 1_000);
    let mut counter = EvaluationCounter::new();
    assert_eq!(
        s.value_at(WorldTime(49), &mut counter),
        Err(DecayError::ReadBeforeAnchor)
    );
    assert_eq!(
        s.modified(WorldTime(49), 1, &mut counter),
        Err(DecayError::ReadBeforeAnchor)
    );
    assert_eq!(
        s.modified(WorldTime(50), DECAY_VALUE_MAX, &mut counter),
        Err(DecayError::ValueOutOfRange)
    );
    let far = state(1, i64::MIN, 1_000);
    assert_eq!(
        far.value_at(WorldTime(i64::MAX), &mut counter),
        Err(DecayError::Overflow)
    );

    let mut acc = Accumulation::new(i64::MAX - 1);
    assert_eq!(acc.apply(2), Err(AccumulationError::Overflow));
    assert_eq!(acc.value(), i64::MAX - 1, "a refused fact changes nothing");
    let mut low = Accumulation::new(i64::MIN + 1);
    assert_eq!(low.apply(-2), Err(AccumulationError::Overflow));
    assert_eq!(low.value(), i64::MIN + 1);
}

// ---- RT-T05, RT-I8: replay -------------------------------------------------------------------

#[test]
fn rt_t05_replay_from_the_start_and_from_a_saved_state_agree() {
    // Fixture events (time, variation); real facts come with the first rule (spec §7, Q4).
    for seed in 0..SEEDS {
        let h = 1 + below(seed, 0, 2_000);
        let events: Vec<(i64, i64)> = (0..12u64)
            .map(|i| {
                (
                    100 * (i as i64 + 1),
                    below(seed, 10 + i, 2_001) as i64 - 1_000,
                )
            })
            .collect();
        let mut counter = EvaluationCounter::new();
        let apply = |from: DecayState, evs: &[(i64, i64)], counter: &mut EvaluationCounter| {
            evs.iter().fold(from, |s, &(t, d)| {
                s.modified(WorldTime(t), d, counter).unwrap()
            })
        };
        let genesis = state(500, 0, h);
        let full = apply(genesis.clone(), &events, &mut counter);
        let saved = apply(genesis, &events[..5], &mut counter);
        let resumed = apply(saved.clone(), &events[5..], &mut counter);
        assert_eq!(full, resumed, "seed {seed}");
        assert_eq!(read(&full, 5_000), read(&resumed, 5_000));
        // The state keeps the anchor, never a read result: a copy of the saved state is equal.
        assert_eq!(saved.clone(), saved);
    }
}

// ---- RT-T06, RT-I6: reproducibility ----------------------------------------------------------

#[test]
fn rt_t06_same_inputs_same_reads() {
    for seed in 0..SEEDS {
        let run = || {
            let h = 1 + below(seed, 0, 50_000);
            let s = state(below(seed, 1, 1_000_000) as i64, 0, h);
            (0..20u64)
                .map(|i| read(&s, below(seed, 2 + i, 30 * h) as i64))
                .collect::<Vec<i64>>()
        };
        assert_eq!(run(), run(), "seed {seed}");
    }
}
