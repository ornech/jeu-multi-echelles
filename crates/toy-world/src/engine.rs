// PROVISIONAL(toy-world): scripted-free random economy used to exercise the kernel ; exit: gate G1 passed (see PROVISIONAL.md).
use crate::authorization::{Authorization, AuthorizationError};
use crate::params::{Params, ParamsError};
use crate::payload::ToyPayload;
use crate::state::{REASON_GENESIS, REASONS, ToyState, UNITS};
use kernel::{
    Context, ContextKind, DrawKey, DrawType, EntityId, FactLog, FactLogError, JournalHeader,
    LedgerError, RegionClock, RngError, Snapshot, SnapshotError, TickDuration, TimeError, bounded,
    chance_ppm, draw, tick_order,
};

/// The only emitter of the toy facts (decision D2: no intention).
pub const EMITTER: &str = "world-engine";

// Draw indices. All the draws use `DrawType::Breakdown` (see PROVISIONAL.md).
const DRAW_ACTIVE: u64 = 0;
const DRAW_ACTION: u64 = 1;
const DRAW_UNIT: u64 = 2;
const DRAW_DEST: u64 = 3;
const DRAW_AMOUNT: u64 = 4;
const DRAW_REASON: u64 = 5;
const PPM: u64 = 1_000_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ToyError {
    Params(ParamsError),
    Rng(RngError),
    Time(TimeError),
    Log(FactLogError),
    Snapshot(SnapshotError),
    Ledger(LedgerError),
    Authorization(AuthorizationError),
}

macro_rules! from_error {
    ($($t:ty => $v:ident),*) => {$(
        impl From<$t> for ToyError {
            fn from(e: $t) -> Self { ToyError::$v(e) }
        }
    )*};
}
from_error!(ParamsError => Params, RngError => Rng, TimeError => Time, FactLogError => Log,
    SnapshotError => Snapshot, LedgerError => Ledger, AuthorizationError => Authorization);

/// One recorded draw: (tick, holder, index, raw value). HC-T09 compares these.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawRecord {
    pub tick: u64,
    pub entity: u64,
    pub index: u64,
    pub raw: u64,
}

/// Identifier of holder `index` (0-based) of region `region` (1-based):
/// independent of the number of holders (MJ-I7).
pub fn holder_id(region: u64, index: u64) -> u64 {
    (region << 32) | (index + 1)
}

/// A region of the toy world, with everything its run produced.
pub struct Region {
    params: Params,
    region_id: u64,
    holders: Vec<u64>,
    log: FactLog<ToyPayload>,
    state: ToyState,
    clock: RegionClock,
    snapshots: Vec<Snapshot<ToyState>>,
    auth: Authorization,
    draws: Vec<DrawRecord>,
    times: Vec<(u64, i64)>,
}

/// The result of a run, kept for the tests.
pub type RegionRun = Region;

impl Region {
    pub fn new(params: &Params, region_id: u64) -> Result<Region, ToyError> {
        params.validate()?;
        if region_id == 0 || region_id > params.regions {
            return Err(ParamsError::Invalid("region out of range").into());
        }
        let header = JournalHeader {
            seed: params.seed,
            schema_version: 1,
            rules_hash: [0; 32],
            draw_algorithm_version: 1,
        };
        Ok(Region {
            params: params.clone(),
            region_id,
            holders: (0..params.holders_per_region)
                .map(|i| holder_id(region_id, i))
                .collect(),
            log: FactLog::with_header(&format!("toy-r{region_id}"), header),
            state: ToyState::new(),
            clock: RegionClock::new(TickDuration::new(params.tick_duration_ms)?),
            snapshots: Vec::new(),
            auth: Authorization::from_schemas(),
            draws: Vec::new(),
            times: Vec::new(),
        })
    }

    pub fn log(&self) -> &FactLog<ToyPayload> {
        &self.log
    }
    pub fn state(&self) -> &ToyState {
        &self.state
    }
    pub fn snapshots(&self) -> &[Snapshot<ToyState>] {
        &self.snapshots
    }
    pub fn draws(&self) -> &[DrawRecord] {
        &self.draws
    }
    /// (tick, world time in ms) for every tick run, in order (TL-T09).
    pub fn times(&self) -> &[(u64, i64)] {
        &self.times
    }
    pub fn holders(&self) -> &[u64] {
        &self.holders
    }

    fn key(&self, holder: u64, tick: u64, draw_type: DrawType) -> Result<DrawKey, ToyError> {
        Ok(DrawKey {
            seed: self.params.seed,
            entity: EntityId(holder),
            context: Context::new(ContextKind::Region, self.region_id)?,
            local_tick: tick,
            draw_type,
        })
    }

    /// Records the raw draw for the trace and returns the bounded value.
    fn bounded(&mut self, holder: u64, tick: u64, index: u64, bound: u64) -> Result<u64, ToyError> {
        let key = self.key(holder, tick, DrawType::Breakdown)?;
        let raw = draw(&key, index)?;
        self.draws.push(DrawRecord {
            tick,
            entity: holder,
            index,
            raw,
        });
        Ok(bounded(&key, index, bound)?)
    }

    /// Applies a payload to a copy of the state, then writes the fact, then
    /// keeps the copy: a refusal leaves the region identical (MJ-I3).
    pub fn apply(
        &mut self,
        tick: u64,
        executor: u64,
        payload: ToyPayload,
        emitter: &str,
    ) -> Result<(), ToyError> {
        self.auth.check(&payload, emitter)?;
        let mut next = self.state.clone();
        next.apply_payload(&payload)?;
        self.log.append(tick, Some(EntityId(executor)), payload)?;
        self.state = next;
        Ok(())
    }

    fn snapshot(&mut self, tick: u64) -> Result<(), ToyError> {
        let snap = Snapshot::take(&mut self.log, tick, self.clock.time(), &self.state)?;
        self.snapshots.push(snap);
        Ok(())
    }

    fn genesis(&mut self) -> Result<(), ToyError> {
        self.times.push((0, self.clock.time().0));
        if self.params.initial_balance > 0 {
            for holder in self.holders.clone() {
                for unit in UNITS {
                    self.apply(
                        0,
                        holder,
                        ToyPayload::Created {
                            holder,
                            unit: unit.into(),
                            amount: self.params.initial_balance,
                            reason: REASON_GENESIS.into(),
                        },
                        EMITTER,
                    )?;
                }
            }
        }
        self.snapshot(0)
    }

    fn step(&mut self, tick: u64) -> Result<(), ToyError> {
        self.clock.advance(1)?;
        self.times.push((tick, self.clock.time().0));
        let mut active = Vec::new();
        for &holder in &self.holders {
            let key = self.key(holder, tick, DrawType::Breakdown)?;
            let raw = draw(&key, DRAW_ACTIVE)?;
            self.draws.push(DrawRecord {
                tick,
                entity: holder,
                index: DRAW_ACTIVE,
                raw,
            });
            if chance_ppm(&key, DRAW_ACTIVE, self.params.activity_ppm)? {
                active.push(EntityId(holder));
            }
        }
        let order = tick_order(self.params.seed, self.region_id, tick, &active)?;
        for EntityId(holder) in order {
            self.act(tick, holder)?;
        }
        if tick.is_multiple_of(self.params.checkpoint_every) || tick == self.params.ticks {
            self.snapshot(tick)?;
        }
        Ok(())
    }

    /// One active holder acts: transfer, creation, destruction or nothing.
    /// Every action is a combination of ledger primitives, drawn from the key.
    fn act(&mut self, tick: u64, holder: u64) -> Result<(), ToyError> {
        let p = self.params.clone();
        let choice = self.bounded(holder, tick, DRAW_ACTION, PPM)?;
        let unit = {
            let i = self.bounded(holder, tick, DRAW_UNIT, UNITS.len() as u64)?;
            UNITS[i as usize]
        };
        let balance = self.state.ledger().balance(unit, &holder.to_string());
        let payload = if choice < p.transfer_ppm {
            let others: Vec<u64> = self
                .holders
                .iter()
                .copied()
                .filter(|&h| h != holder)
                .collect();
            if others.is_empty() || balance == 0 {
                return Ok(());
            }
            let to = others[self.bounded(holder, tick, DRAW_DEST, others.len() as u64)? as usize];
            let amount = 1 + self.bounded(holder, tick, DRAW_AMOUNT, balance)?;
            ToyPayload::Transferred {
                from: holder,
                to,
                unit: unit.into(),
                amount,
            }
        } else if choice < p.transfer_ppm + p.create_ppm {
            let amount = 1 + self.bounded(holder, tick, DRAW_AMOUNT, p.max_create)?;
            let reason = self.reason(holder, tick)?;
            ToyPayload::Created {
                holder,
                unit: unit.into(),
                amount,
                reason,
            }
        } else if choice < p.transfer_ppm + p.create_ppm + p.destroy_ppm {
            if balance == 0 {
                return Ok(());
            }
            let amount = 1 + self.bounded(holder, tick, DRAW_AMOUNT, balance)?;
            let reason = self.reason(holder, tick)?;
            ToyPayload::Destroyed {
                holder,
                unit: unit.into(),
                amount,
                reason,
            }
        } else {
            return Ok(());
        };
        self.apply(tick, holder, payload, EMITTER)
    }

    fn reason(&mut self, holder: u64, tick: u64) -> Result<String, ToyError> {
        let i = self.bounded(holder, tick, DRAW_REASON, REASONS.len() as u64)?;
        Ok(REASONS[i as usize].into())
    }

    fn run(&mut self) -> Result<(), ToyError> {
        self.genesis()?;
        for tick in 1..=self.params.ticks {
            self.step(tick)?;
        }
        Ok(())
    }
}

/// Runs one region (1-based) from genesis to the last tick (MJ-I8: it needs
/// no other region).
pub fn run_region(params: &Params, region_id: u64) -> Result<RegionRun, ToyError> {
    let mut region = Region::new(params, region_id)?;
    region.run()?;
    Ok(region)
}

/// Runs every region, one after the other: no exchange between regions (D3).
pub fn run_all(params: &Params) -> Result<Vec<RegionRun>, ToyError> {
    (1..=params.regions)
        .map(|r| run_region(params, r))
        .collect()
}
