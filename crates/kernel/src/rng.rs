//! Counter-based randomness (`specs/noyau/hasard-a-compteur.md`).
//!
//! A draw is a pure function of its key and of an explicit draw index
//! (HC-I1): Philox 4x64-10, integers only, no state, no clock. A field value
//! out of its width is refused, never truncated (HC-I7).
//!
//! Counter layout (4 words of 64 bits, injective by construction):
//! `[entity, genre(8) | context id(56), local tick, draw type(32) | index(32)]`;
//! Philox key: `[seed, 0]`.

use crate::fact::EntityId;
use alloc::vec::Vec;

const MULT_0: u64 = 0xD2E7_470E_E14C_6C93;
const MULT_1: u64 = 0xCA5A_8263_9512_1157;
const WEYL_0: u64 = 0x9E37_79B9_7F4A_7C15;
const WEYL_1: u64 = 0xBB67_AE85_84CA_A73B;
const ROUNDS: usize = 10;

const CONTEXT_ID_BITS: u32 = 56;
const INDEX_BITS: u32 = 32;
const PPM_ONE: u64 = 1_000_000;

/// Why a draw was refused. No value is ever produced with an error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RngError {
    /// A context identifier needs more than 56 bits.
    ContextIdOutOfWidth,
    /// A draw index needs more than 32 bits.
    IndexOutOfWidth,
    /// A draw type absent from the registry.
    UnknownDrawType(u32),
    /// A probability above 1 000 000 ppm.
    PpmOutOfRange,
    /// A bound of zero.
    EmptyBound,
}

/// The registry of draw types: engine data, not game rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawType {
    /// Processing order of the active entities of a tick.
    OrderTick,
    /// Breakdown of a machine (first consumer: the mine drill).
    Breakdown,
    /// Variant of a crew member's utterance (`specs/noyau/paroles-de-l-equipage.md`, 3.3).
    Utterance,
    /// Kind and start of a crew member's break out of the room
    /// (`specs/noyau/routine-de-l-equipage.md`, 3.7).
    Pause,
    /// Damage to the unsecured containers of a departing vessel
    /// (`specs/noyau/manutention-et-chargement.md`).
    Stowage,
    /// Shape of the port plan of a ground base (`specs/noyau/plans-des-lieux.md`, 3.3).
    PlaceLayout,
    DoorRepair,
    /// Publication of a quest request at a station and choice of its people
    /// (`specs/noyau/quete-du-colis-personnel.md`, QC-R3 and QC-R4).
    Quest,
    /// Choice of the reward of a delivered quest (QC-R13).
    QuestReward,
    /// Attack of a vessel by pirates, and which of them (`specs/noyau/interception.md`).
    Interception,
    /// Wounds of the people aboard a vessel hit by pirates.
    Wound,
    /// Inspection of a vessel at its berth (`specs/noyau/contrebande-et-douane.md`).
    Customs,
}

impl DrawType {
    /// The 32-bit identifier written in the counter.
    pub fn id(self) -> u32 {
        match self {
            DrawType::OrderTick => 1,
            DrawType::Breakdown => 2,
            DrawType::Utterance => 3,
            DrawType::Pause => 4,
            DrawType::Stowage => 5,
            DrawType::PlaceLayout => 6,
            DrawType::DoorRepair => 7,
            DrawType::Quest => 8,
            DrawType::QuestReward => 9,
            DrawType::Interception => 10,
            DrawType::Wound => 11,
            DrawType::Customs => 12,
        }
    }

    /// A type from its identifier; an absent one is refused (HC-T12).
    pub fn from_id(id: u32) -> Result<DrawType, RngError> {
        match id {
            1 => Ok(DrawType::OrderTick),
            2 => Ok(DrawType::Breakdown),
            3 => Ok(DrawType::Utterance),
            4 => Ok(DrawType::Pause),
            5 => Ok(DrawType::Stowage),
            6 => Ok(DrawType::PlaceLayout),
            7 => Ok(DrawType::DoorRepair),
            8 => Ok(DrawType::Quest),
            9 => Ok(DrawType::QuestReward),
            10 => Ok(DrawType::Interception),
            11 => Ok(DrawType::Wound),
            12 => Ok(DrawType::Customs),
            other => Err(RngError::UnknownDrawType(other)),
        }
    }
}

/// Kind of the owner whose context is written in the key (`regions-et-bulles.md` §2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextKind {
    Region,
    Bubble,
}

/// The context field: a pair (kind, identifier), 8 + 56 bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Context {
    kind: ContextKind,
    id: u64,
}

impl Context {
    /// A context; an identifier of more than 56 bits is refused.
    pub fn new(kind: ContextKind, id: u64) -> Result<Context, RngError> {
        if id >> CONTEXT_ID_BITS != 0 {
            return Err(RngError::ContextIdOutOfWidth);
        }
        Ok(Context { kind, id })
    }

    fn word(self) -> u64 {
        let genre: u64 = match self.kind {
            ContextKind::Region => 0,
            ContextKind::Bubble => 1,
        };
        (genre << CONTEXT_ID_BITS) | self.id
    }
}

/// The key of a draw: seed, entity, context, local tick, draw type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawKey {
    pub seed: u64,
    pub entity: EntityId,
    pub context: Context,
    pub local_tick: u64,
    pub draw_type: DrawType,
}

/// One Philox 4x64-10 block.
pub fn philox4x64_10(counter: [u64; 4], key: [u64; 2]) -> [u64; 4] {
    let mut c = counter;
    let mut k = key;
    for round in 0..ROUNDS {
        if round > 0 {
            k[0] = k[0].wrapping_add(WEYL_0);
            k[1] = k[1].wrapping_add(WEYL_1);
        }
        let p0 = u128::from(MULT_0) * u128::from(c[0]);
        let p1 = u128::from(MULT_1) * u128::from(c[2]);
        let (hi0, lo0) = ((p0 >> 64) as u64, p0 as u64);
        let (hi1, lo1) = ((p1 >> 64) as u64, p1 as u64);
        c = [hi1 ^ c[1] ^ k[0], lo1, hi0 ^ c[3] ^ k[1], lo0];
    }
    c
}

/// The four raw words of the block `f(key, index)`; an index above 32 bits is refused.
pub fn draw_block(key: &DrawKey, index: u64) -> Result<[u64; 4], RngError> {
    if index >> INDEX_BITS != 0 {
        return Err(RngError::IndexOutOfWidth);
    }
    let counter = [
        key.entity.0,
        key.context.word(),
        key.local_tick,
        (u64::from(key.draw_type.id()) << INDEX_BITS) | index,
    ];
    Ok(philox4x64_10(counter, [key.seed, 0]))
}

/// The raw value `f(key, index)`: the first word of the block.
pub fn draw(key: &DrawKey, index: u64) -> Result<u64, RngError> {
    Ok(draw_block(key, index)?[0])
}

/// An integer in `0..bound` by multiply-shift. The bias is below
/// `bound / 2^64` (for a bound of one million, under 6e-14).
pub fn bounded(key: &DrawKey, index: u64, bound: u64) -> Result<u64, RngError> {
    if bound == 0 {
        return Err(RngError::EmptyBound);
    }
    let raw = draw(key, index)?;
    Ok(((u128::from(raw) * u128::from(bound)) >> 64) as u64)
}

/// A boolean of probability `ppm` per million: 0 never, 1 000 000 always (HC-I4).
pub fn chance_ppm(key: &DrawKey, index: u64, ppm: u64) -> Result<bool, RngError> {
    if ppm > PPM_ONE {
        return Err(RngError::PpmOutOfRange);
    }
    Ok(bounded(key, index, PPM_ONE)? < ppm)
}

/// Processing order of the active entities of one tick of one region: sort by
/// the "order-tick" key, ties broken by ascending entity identifier (D2).
pub fn tick_order(
    seed: u64,
    region_id: u64,
    local_tick: u64,
    active: &[EntityId],
) -> Result<Vec<EntityId>, RngError> {
    let context = Context::new(ContextKind::Region, region_id)?;
    let mut keyed: Vec<(u64, EntityId)> = Vec::with_capacity(active.len());
    for &entity in active {
        let key = DrawKey {
            seed,
            entity,
            context,
            local_tick,
            draw_type: DrawType::OrderTick,
        };
        keyed.push((draw(&key, 0)?, entity));
    }
    keyed.sort();
    Ok(keyed.into_iter().map(|(_, e)| e).collect())
}

#[cfg(test)]
mod statistics;

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    const KAT: &str = include_str!("../tests/data/philox-kat.txt");

    fn hex(word: &str) -> u64 {
        u64::from_str_radix(word, 16).unwrap()
    }

    fn key(seed: u64, entity: u64, tick: u64) -> DrawKey {
        DrawKey {
            seed,
            entity: EntityId(entity),
            context: Context::new(ContextKind::Region, 7).unwrap(),
            local_tick: tick,
            draw_type: DrawType::Breakdown,
        }
    }

    // HC-T11
    #[test]
    fn philox_matches_the_random123_reference_vectors() {
        let mut checked = 0;
        for line in KAT.lines().filter(|l| !l.starts_with('#')) {
            let w: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(&w[..2], ["philox4x64", "10"]);
            let v: Vec<u64> = w[2..].iter().map(|x| hex(x)).collect();
            let out = philox4x64_10([v[0], v[1], v[2], v[3]], [v[4], v[5]]);
            assert_eq!(out, [v[6], v[7], v[8], v[9]]);
            checked += 1;
        }
        assert_eq!(checked, 3);
    }

    // HC-T01
    #[test]
    fn same_key_same_value() {
        for seed in [1, 2, 3, 5] {
            for i in 0..10_000 {
                let k = key(seed, i, i * 7);
                assert_eq!(draw(&k, 0), draw(&k, 0), "seed {seed} key {i}");
            }
        }
        let k = key(42, 9, 1000);
        assert_eq!(draw_block(&k, 3), draw_block(&k, 3));
    }

    // HC-T02
    #[test]
    fn evaluation_order_does_not_matter() {
        for seed in [1, 2, 3, 5] {
            let keys: Vec<DrawKey> = (0..10_000).map(|i| key(seed, i, i * 3)).collect();
            let forward: Vec<u64> = keys.iter().map(|k| draw(k, 0).unwrap()).collect();
            let mut backward: Vec<u64> = keys.iter().rev().map(|k| draw(k, 0).unwrap()).collect();
            backward.reverse();
            assert_eq!(forward, backward, "descending, seed {seed}");
            // Shuffled by a fixed stride coprime with the length: a permutation, no random state.
            let mut shuffled = vec![0u64; keys.len()];
            for step in 0..keys.len() {
                let i = (step * 7_919) % keys.len();
                shuffled[i] = draw(&keys[i], 0).unwrap();
            }
            assert_eq!(forward, shuffled, "shuffled, seed {seed}");
        }
    }

    // HC-T04 (partial: one base key, no N seeds; see the statistical module)
    #[test]
    fn each_key_field_changes_the_value() {
        let base = key(1, 2, 3);
        let v = draw(&base, 0).unwrap();
        let variants = [
            DrawKey { seed: 2, ..base },
            DrawKey {
                entity: EntityId(3),
                ..base
            },
            DrawKey {
                context: Context::new(ContextKind::Region, 8).unwrap(),
                ..base
            },
            DrawKey {
                local_tick: 4,
                ..base
            },
            DrawKey {
                draw_type: DrawType::OrderTick,
                ..base
            },
        ];
        for variant in variants {
            assert_ne!(draw(&variant, 0).unwrap(), v);
        }
        assert_ne!(draw(&base, 1).unwrap(), v);
    }

    // HC-T14
    #[test]
    fn region_and_bubble_of_the_same_number_differ() {
        let region = key(1, 2, 3);
        let bubble = DrawKey {
            context: Context::new(ContextKind::Bubble, 7).unwrap(),
            ..region
        };
        assert_ne!(draw(&region, 0), draw(&bubble, 0));
    }

    // HC-T17
    #[test]
    fn widths_are_enforced_without_truncation() {
        let max = (1u64 << 56) - 1;
        assert!(Context::new(ContextKind::Region, max).is_ok());
        assert_eq!(
            Context::new(ContextKind::Region, max + 1),
            Err(RngError::ContextIdOutOfWidth)
        );
        let k = key(0, 0, 0);
        assert!(draw(&k, u64::from(u32::MAX)).is_ok());
        assert_eq!(
            draw(&k, u64::from(u32::MAX) + 1),
            Err(RngError::IndexOutOfWidth)
        );
    }

    #[test]
    fn extreme_values_are_accepted() {
        let k = DrawKey {
            seed: u64::MAX,
            entity: EntityId(u64::MAX),
            context: Context::new(ContextKind::Bubble, (1 << 56) - 1).unwrap(),
            local_tick: u64::MAX,
            draw_type: DrawType::Breakdown,
        };
        assert!(draw(&k, u64::from(u32::MAX)).is_ok());
        assert!(draw(&key(0, 0, 0), 0).is_ok());
    }

    #[test]
    fn unknown_draw_type_is_refused() {
        assert_eq!(DrawType::from_id(0), Err(RngError::UnknownDrawType(0)));
        assert_eq!(DrawType::from_id(1), Ok(DrawType::OrderTick));
    }

    #[test]
    fn bounded_stays_in_range_and_refuses_zero() {
        for i in 0..1000 {
            assert!(bounded(&key(5, i, 0), 0, 6).unwrap() < 6);
        }
        assert_eq!(bounded(&key(5, 0, 0), 0, 0), Err(RngError::EmptyBound));
        assert_eq!(bounded(&key(5, 0, 0), 0, 1), Ok(0));
    }

    #[test]
    fn ppm_edges() {
        for i in 0..1000 {
            let k = key(9, i, 0);
            assert!(!chance_ppm(&k, 0, 0).unwrap());
            assert!(chance_ppm(&k, 0, 1_000_000).unwrap());
        }
        assert_eq!(
            chance_ppm(&key(9, 0, 0), 0, 1_000_001),
            Err(RngError::PpmOutOfRange)
        );
    }

    // HC-T13: the order is total, stable, and independent of the order in which the active set is listed.
    #[test]
    fn tick_order_is_total_and_stable() {
        let active: Vec<EntityId> = (1..=50).map(EntityId).collect();
        let reversed: Vec<EntityId> = active.iter().rev().copied().collect();
        let strided: Vec<EntityId> = (0..50).map(|i| EntityId(1 + (i * 17) % 50)).collect();
        for seed in [1u64, 2, 3, 5] {
            for region in [1u64, 3, 7] {
                for tick in 1..=20u64 {
                    let a = tick_order(seed, region, tick, &active).unwrap();
                    assert_eq!(a, tick_order(seed, region, tick, &active).unwrap());
                    assert_eq!(a, tick_order(seed, region, tick, &reversed).unwrap());
                    assert_eq!(a, tick_order(seed, region, tick, &strided).unwrap());
                    let mut sorted = a.clone();
                    sorted.sort();
                    assert_eq!(sorted, active);
                }
            }
        }
    }

    // HC-T16: adding or removing other active entities leaves the relative order of the rest unchanged.
    #[test]
    fn tick_order_ignores_other_entities() {
        let all: Vec<EntityId> = (1..=50).map(EntityId).collect();
        let without: Vec<EntityId> = all.iter().copied().filter(|e| e.0 % 5 != 0).collect();
        for seed in [1u64, 2, 3, 5] {
            for tick in 1..=20u64 {
                let full = tick_order(seed, 3, tick, &all).unwrap();
                let reduced = tick_order(seed, 3, tick, &without).unwrap();
                let filtered: Vec<EntityId> = full.into_iter().filter(|e| e.0 % 5 != 0).collect();
                assert_eq!(filtered, reduced);
            }
        }
    }

    // HC-T07 (partial: the key rule only; no bubble exists yet, so no entity actually moves):
    // an entity that leaves a region for a bubble and comes back draws different values in the
    // bubble, and finds again those of the region.
    #[test]
    fn leaving_for_a_bubble_and_coming_back_restores_the_region_draws() {
        for seed in [1u64, 2, 3, 5] {
            for tick in 1..=20u64 {
                let in_region = key(seed, 42, tick);
                let in_bubble = DrawKey {
                    context: Context::new(ContextKind::Bubble, 7).unwrap(),
                    ..in_region
                };
                let before: Vec<u64> = (0..4).map(|i| draw(&in_region, i).unwrap()).collect();
                let inside: Vec<u64> = (0..4).map(|i| draw(&in_bubble, i).unwrap()).collect();
                let after: Vec<u64> = (0..4).map(|i| draw(&in_region, i).unwrap()).collect();
                assert_ne!(before, inside);
                assert_eq!(before, after);
            }
        }
    }

    // HC-T18 (partial: the tie-break is checked on the tuple sort; a real collision of 64-bit keys cannot be built)
    #[test]
    fn equal_order_keys_are_broken_by_ascending_identifier() {
        // The same entity listed twice has the same key: forced tie.
        let ties = tick_order(1, 1, 1, &[EntityId(9), EntityId(9)]).unwrap();
        assert_eq!(ties, [EntityId(9), EntityId(9)]);
        // The tuple sort breaks ties by identifier: check on the comparison itself.
        let mut pairs = [(5u64, EntityId(8)), (5, EntityId(2)), (1, EntityId(9))];
        pairs.sort();
        assert_eq!(pairs.map(|p| p.1), [EntityId(9), EntityId(2), EntityId(8)]);
    }
}
