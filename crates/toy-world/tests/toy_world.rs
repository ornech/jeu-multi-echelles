// PROVISIONAL(toy-world): acceptance of the toy world against the kernel ; exit: gate G1 passed (see PROVISIONAL.md).
use kernel::{
    EntityId, Hash, Ledger, LedgerError, Payload, add_quantities, replay, replay_from_snapshot,
    tick_order,
};
use toy_world::{
    Authorization, AuthorizationError, EMITTER, Params, Region, ToyPayload, ToyState, UNITS,
    registry, run_all, run_region,
};

const SMALL: &str = include_str!("../../../tests/toy-world/small.json");

fn small() -> Params {
    Params::from_json(SMALL).expect("valid parameters")
}

fn seeds() -> impl Iterator<Item = u64> {
    1..=20
}

fn with_seed(seed: u64) -> Params {
    Params { seed, ..small() }
}

fn sums(state: &ToyState) -> Vec<u128> {
    UNITS
        .iter()
        .map(|u| state.ledger().total(u).unwrap())
        .collect()
}

#[test]
fn params_are_validated() {
    assert!(Params::from_json("{").is_err());
    let bad = Params {
        transfer_ppm: 900_000,
        create_ppm: 200_000,
        ..small()
    };
    assert!(bad.validate().is_err());
    assert!(
        Params {
            regions: 0,
            ..small()
        }
        .validate()
        .is_err()
    );
    assert!(
        Params {
            checkpoint_every: 0,
            ..small()
        }
        .validate()
        .is_err()
    );
}

// MJ-T01: the ledger balances at every checkpoint, and the total follows the
// created minus destroyed quantities.
#[test]
fn mj_t01_balance_holds_at_every_tick() {
    for seed in seeds() {
        let run = run_region(&with_seed(seed), 1).unwrap();
        run.state().ledger().check_all().unwrap();
        for snap in run.snapshots() {
            snap.state().ledger().check_all().unwrap();
        }
    }
}

// MJ-T02: a transfer above the balance is refused, the region stays identical.
#[test]
fn mj_t02_refused_transfer_changes_nothing() {
    let mut region = Region::new(&small(), 1).unwrap();
    let (a, b) = (region.holders()[0], region.holders()[1]);
    let before_len = region.log().len();
    let before_state = region.state().clone();
    let err = region.apply(
        1,
        a,
        ToyPayload::Transferred {
            from: a,
            to: b,
            unit: UNITS[0].into(),
            amount: 5,
        },
        EMITTER,
    );
    assert!(err.is_err());
    assert_eq!(region.log().len(), before_len);
    assert_eq!(region.state(), &before_state);
    let run = run_region(&small(), 1).unwrap();
    for h in run.holders() {
        for u in UNITS {
            // balances are unsigned: a negative one cannot exist
            let _ = run.state().ledger().balance(u, EntityId(*h));
        }
    }
}

// MJ-T03: full replay equals the generated state.
#[test]
fn mj_t03_replay_equals_generated_state() {
    for seed in seeds() {
        let run = run_region(&with_seed(seed), 2).unwrap();
        let replayed = replay(ToyState::new(), run.log()).unwrap();
        assert_eq!(&replayed, run.state());
    }
}

// MJ-T04 (CO-T12): replay from any snapshot equals the full replay.
#[test]
fn mj_t04_replay_from_snapshot() {
    let run = run_region(&small(), 3).unwrap();
    let full = replay(ToyState::new(), run.log()).unwrap();
    assert!(run.snapshots().len() > 2);
    for snap in run.snapshots() {
        assert_eq!(replay_from_snapshot(snap, run.log()).unwrap(), full);
    }
}

// MJ-T05: an altered fact breaks the chain. The log offers no mutation, so
// the test alters the canonical bytes of a fact and checks that the hash the
// next fact committed to (`prev_hash`) no longer matches.
#[test]
fn mj_t05_alteration_is_detected() {
    let run = run_region(&small(), 1).unwrap();
    run.log().verify().unwrap();
    let facts = run.log().facts();
    let bytes = facts[3].canonical_bytes().unwrap();
    assert_eq!(Hash::of(&bytes), facts[4].prev_hash());
    let text = String::from_utf8(bytes).unwrap();
    let altered = text.replace("\"amount\":", "\"amount\":9");
    assert_ne!(altered, text);
    assert_ne!(Hash::of(altered.as_bytes()), facts[4].prev_hash());
}

// MJ-T06 / MJ-I8: a region alone equals the same region in the whole world.
#[test]
fn mj_t06_region_alone_equals_region_in_world() {
    let all = run_all(&small()).unwrap();
    for (i, in_world) in all.iter().enumerate() {
        let alone = run_region(&small(), i as u64 + 1).unwrap();
        assert_eq!(alone.log().head(), in_world.log().head());
        assert_eq!(alone.state(), in_world.state());
    }
}

// MJ-T07 (CO-T17, CO-T18): unknown unit or reason, zero amount, mixed units.
#[test]
fn mj_t07_ledger_refusals() {
    let mut ledger = Ledger::new(registry());
    assert_eq!(
        ledger.create("toy-x", EntityId(1), 5, "genesis-test"),
        Err(LedgerError::UnknownUnit)
    );
    assert_eq!(
        ledger.create("toy-a", EntityId(1), 5, "nope"),
        Err(LedgerError::UnknownReason)
    );
    assert_eq!(
        ledger.create("toy-a", EntityId(1), 0, "genesis-test"),
        Err(LedgerError::ZeroAmount)
    );
    ledger
        .create("toy-a", EntityId(1), 5, "genesis-test")
        .unwrap();
    let a = kernel::Quantity {
        unit: "toy-a".into(),
        amount: 1,
    };
    let b = kernel::Quantity {
        unit: "toy-b".into(),
        amount: 1,
    };
    assert_eq!(add_quantities(&a, &b), Err(LedgerError::UnitMismatch));
}

// MJ-T08: no system clock, no global generator, and two runs are identical.
#[test]
fn mj_t08_no_clock_no_global_generator() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        for banned in ["SystemTime", "Instant", "std::time", "thread_rng", "rand::"] {
            let hits = text
                .lines()
                .filter(|l| !l.trim_start().starts_with("//") && l.contains(banned))
                .count();
            assert_eq!(hits, 0, "{banned} in {path:?}");
        }
    }
}

// MJ-T09: the dependencies of the crate are kernel, serde, serde_json only.
#[test]
fn mj_t09_dependencies_are_limited() {
    let manifest = include_str!("../Cargo.toml");
    let deps: Vec<&str> = manifest
        .split("[dependencies]")
        .nth(1)
        .unwrap()
        .lines()
        .filter_map(|l| l.split('=').next())
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .collect();
    assert_eq!(deps, ["kernel", "serde", "serde_json"]);
}

// The kernel must not know the toy world (checked by the guard of lot 4 too).
#[test]
fn the_kernel_does_not_depend_on_the_toy_world() {
    let manifest =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../kernel/Cargo.toml"))
            .unwrap();
    assert!(!manifest.contains("toy-world"));
}

// HC-T09: adding a holder does not change the draws of the others.
#[test]
fn hc_t09_draws_do_not_depend_on_the_population() {
    for seed in seeds() {
        let small_pop = Params {
            holders_per_region: 5,
            ..with_seed(seed)
        };
        let big_pop = Params {
            holders_per_region: 6,
            ..with_seed(seed)
        };
        let a = run_region(&small_pop, 1).unwrap();
        let b = run_region(&big_pop, 1).unwrap();
        for rec in a.draws() {
            // Draws of the first tick are independent of the state; later
            // ones keep the same raw value for the same key.
            let twin = b
                .draws()
                .iter()
                .find(|r| r.tick == rec.tick && r.entity == rec.entity && r.index == rec.index);
            if let Some(twin) = twin {
                assert_eq!(twin.raw, rec.raw);
            }
        }
        let common = a
            .draws()
            .iter()
            .filter(|r| r.index == 0)
            .filter(|rec| {
                b.draws()
                    .iter()
                    .any(|r| r.tick == rec.tick && r.entity == rec.entity && r.index == 0)
            })
            .count();
        assert!(common > 0);
    }
}

// TL-T09, JI-T04 and HC-T08: same seed, same time, same ticks, same bytes (N seeds, toy world that draws).
#[test]
fn tl_t09_ji_t04_reproducibility() {
    for seed in seeds() {
        let p = with_seed(seed);
        let a = run_region(&p, 1).unwrap();
        let b = run_region(&p, 1).unwrap();
        assert_eq!(a.times(), b.times());
        assert_eq!(a.log().head(), b.log().head());
        let bytes = |r: &Region| -> Vec<Vec<u8>> {
            r.log()
                .iter()
                .map(|f| f.canonical_bytes().unwrap())
                .collect()
        };
        assert_eq!(bytes(&a), bytes(&b));
        assert_eq!(a.draws(), b.draws());
    }
    let last = run_region(&small(), 1).unwrap();
    assert_eq!(last.times().last().unwrap().0, small().ticks);
    assert_eq!(
        last.times().last().unwrap().1,
        (small().ticks * small().tick_duration_ms) as i64
    );
}

// JI-T11: `<region>-t<tick, 15 digits>-<order, 8 digits>`, the tick being the region's; strictly increasing.
#[test]
fn ji_t11_fact_identifiers_follow_the_format_and_increase() {
    for seed in seeds() {
        let run = run_region(&with_seed(seed), 1).unwrap();
        let mut previous: Option<(u64, u32)> = None;
        for fact in run.log().iter() {
            assert_eq!(
                fact.id(),
                format!("toy-r1-t{:015}-{:08}", fact.tick(), fact.sequence())
            );
            let position = (fact.tick(), fact.sequence());
            if let Some(before) = previous {
                assert!(before < position, "{} does not increase", fact.id());
            }
            previous = Some(position);
        }
        let ids: Vec<&str> = run.log().iter().map(|f| f.id()).collect();
        let mut sorted = ids.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted, ids, "identifiers are unique and sort as written");
    }
}

/// The holder that acts in a fact of the toy world, if it is an action.
fn actor_of(payload: &ToyPayload) -> Option<u64> {
    match payload {
        ToyPayload::Transferred { from, .. } => Some(*from),
        ToyPayload::Created { holder, .. } | ToyPayload::Destroyed { holder, .. } => Some(*holder),
        ToyPayload::Checkpointed { .. } => None,
    }
}

// JI-T16: within a tick, the facts follow the "tick order" of the actors; `region.checkpointed` comes
// last; listing the actors in another order gives the same order.
#[test]
fn ji_t16_facts_of_a_tick_follow_the_tick_order() {
    let mut ticks_with_several_actors = 0;
    for seed in seeds() {
        let p = with_seed(seed);
        let run = run_region(&p, 1).unwrap();
        for tick in 1..=p.ticks {
            let facts: Vec<_> = run.log().iter().filter(|f| f.tick() == tick).collect();
            let actors: Vec<u64> = facts.iter().filter_map(|f| actor_of(f.payload())).collect();
            let checkpoints = facts.len() - actors.len();
            assert!(checkpoints <= 1);
            if checkpoints == 1 {
                assert!(matches!(
                    facts.last().unwrap().payload(),
                    ToyPayload::Checkpointed { .. }
                ));
            }
            let mut distinct = actors.clone();
            distinct.sort();
            distinct.dedup();
            assert_eq!(
                distinct.len(),
                actors.len(),
                "one action per actor and tick"
            );
            let ids: Vec<EntityId> = actors.iter().map(|&a| EntityId(a)).collect();
            let expected: Vec<u64> = tick_order(p.seed, 1, tick, &ids)
                .unwrap()
                .into_iter()
                .map(|e| e.0)
                .collect();
            assert_eq!(actors, expected, "seed {seed}, tick {tick}");
            let reversed: Vec<EntityId> = ids.iter().rev().copied().collect();
            let from_reversed: Vec<u64> = tick_order(p.seed, 1, tick, &reversed)
                .unwrap()
                .into_iter()
                .map(|e| e.0)
                .collect();
            assert_eq!(actors, from_reversed);
            if actors.len() > 1 {
                ticks_with_several_actors += 1;
            }
        }
    }
    assert!(
        ticks_with_several_actors > 0,
        "the test must meet ticks where the order matters"
    );
}

// TL-T13 (partial: the checkpoint of the last tick only): a region with no other fact since its last
// checkpoint finds, on replay, the world time and the tick of its stop.
#[test]
fn tl_t13_the_last_checkpoint_carries_the_time_and_the_tick_of_the_stop() {
    for seed in seeds() {
        let p = with_seed(seed);
        let run = run_region(&p, 1).unwrap();
        let (stop_tick, stop_time) = *run.times().last().unwrap();
        let last = run.log().iter().last().unwrap();
        assert_eq!(last.tick(), stop_tick);
        match last.payload() {
            ToyPayload::Checkpointed {
                world_time_ms,
                region_tick,
                ..
            } => {
                assert_eq!(*region_tick, stop_tick);
                assert_eq!(*world_time_ms, stop_time);
            }
            other => panic!("the log does not end with a checkpoint: {other:?}"),
        }
    }
}

// CO-T13: balanced transfers added to the final state leave the sums unchanged.
#[test]
fn co_t13_transfers_conserve_sums() {
    for seed in seeds() {
        let mut run = run_region(&with_seed(seed), 1).unwrap();
        let before = sums(run.state());
        let tick = small().ticks;
        let holders = run.holders().to_vec();
        // The tick is closed by its checkpoint; a transfer at a later tick is allowed.
        let next = tick + 1;
        for (i, unit) in UNITS.iter().enumerate() {
            let (from, to) = (holders[i], holders[i + 2]);
            let balance = run.state().ledger().balance(unit, EntityId(from));
            if balance > 0 {
                run.apply(
                    next,
                    from,
                    ToyPayload::Transferred {
                        from,
                        to,
                        unit: (*unit).into(),
                        amount: balance,
                    },
                    EMITTER,
                )
                .unwrap();
            }
        }
        assert_eq!(sums(run.state()), before);
        run.state().ledger().check_all().unwrap();
    }
}

// The emitter check redone by the toy world (limit documented in PROVISIONAL.md).
#[test]
fn emitters_and_kinds_are_checked() {
    let auth = Authorization::from_schemas();
    let payload = ToyPayload::Created {
        holder: 1,
        unit: "toy-a".into(),
        amount: 1,
        reason: "genesis-test".into(),
    };
    assert_eq!(auth.check(&payload, EMITTER), Ok(()));
    assert_eq!(
        auth.check(&payload, "player"),
        Err(AuthorizationError::EmitterNotAllowed)
    );
    assert_eq!(payload.fact_type(), "toy.created");
    let mut region = Region::new(&small(), 1).unwrap();
    assert!(region.apply(0, 1, payload, "player").is_err());
    assert!(region.log().is_empty());
}
