//! MM-5 (`docs/revue-litterature-mondes-massifs.md`, section 4; conservative synchronization of
//! Chandy and Misra, Fujimoto): a log never records a fact older than a fact already recorded.
//! Property checked over many seeded random tick sequences; the draws come from the kernel's
//! counter-based generator, never from a global state.

use kernel::{
    Context, ContextKind, DrawKey, DrawType, EntityId, EntryContent, FactLog, FactLogError,
    FactPayload, MessageParams, bounded,
};

const SEQUENCES: u64 = 200;
const STEPS: u64 = 40;
const MAX_TICK: u64 = 12;

fn entry() -> FactPayload {
    FactPayload::LogbookEntryRecorded {
        logbook: EntityId(1),
        category: String::from("navigation"),
        author: EntityId(10),
        content: EntryContent::Robot {
            message_id: String::from("takeoff"),
            params: MessageParams::new(),
        },
    }
}

fn tick_for(seed: u64, step: u64) -> u64 {
    let key = DrawKey {
        seed,
        entity: EntityId(0),
        context: Context::new(ContextKind::Region, 1).unwrap(),
        local_tick: step,
        draw_type: DrawType::OrderTick,
    };
    bounded(&key, 0, MAX_TICK + 1).unwrap()
}

#[test]
fn mm5_a_fact_is_accepted_if_and_only_if_its_tick_is_not_below_the_last_tick() {
    for seed in 0..SEQUENCES {
        let mut log = FactLog::<FactPayload>::new("r1");
        let mut last: Option<u64> = None;
        for step in 0..STEPS {
            let tick = tick_for(seed, step);
            let before = log.clone();
            let result = log.append(tick, None, entry()).map(|f| f.tick());
            match last {
                Some(l) if tick < l => {
                    assert_eq!(
                        result,
                        Err(FactLogError::TickWentBackwards {
                            last: l,
                            given: tick
                        }),
                        "seed {seed} step {step}"
                    );
                    assert_eq!(log, before, "a refusal leaves the log unchanged");
                }
                _ => {
                    assert_eq!(result, Ok(tick), "seed {seed} step {step}");
                    last = Some(tick);
                }
            }
        }
    }
}

#[test]
fn mm5_the_ticks_of_a_log_never_decrease_and_the_chain_stays_valid() {
    for seed in 0..SEQUENCES {
        let mut log = FactLog::<FactPayload>::new("r1");
        for step in 0..STEPS {
            let _ = log.append(tick_for(seed, step), None, entry());
        }
        let ticks: Vec<u64> = log.iter().map(|f| f.tick()).collect();
        assert!(ticks.windows(2).all(|w| w[0] <= w[1]), "seed {seed}");
        assert_eq!(log.verify(), Ok(()), "seed {seed}");
    }
}
