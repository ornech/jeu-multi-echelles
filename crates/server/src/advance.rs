//! The advance of the world by the server (`specs/noyau/avance-du-monde.md`): one task reads the
//! clock at each region tick and advances the world to the current tick, at most one catch-up
//! slice per hold of the world lock. The kernel never reads a clock: it receives ticks.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use crate::connection::Server;
use crate::logging::{Category, Level, Logs};
use crate::world_port::WorldTime;

/// The most region ticks advanced without giving the world lock back (section 3.2): a technical
/// parameter of the server, not a value of the world.
pub const CATCH_UP_SLICE: u64 = 60;

/// What one step of the advance task did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    /// The tick the world was advanced to.
    pub reached: u64,
    /// Whether the reached tick is the current tick: otherwise another step follows at once.
    pub caught_up: bool,
    /// The stable codes of the failures the kernel reported on the deadlines of the step.
    pub failures: Vec<&'static str>,
}

/// The real duration of a region tick, in milliseconds of server clock: the wake-up period of
/// the task.
pub fn period_ms(time: WorldTime) -> u64 {
    (time.region_tick_ms / time.k.max(1)).max(1)
}

impl Server {
    /// One step of the advance task: reads the clock, then advances the world to the current
    /// tick, at most one catch-up slice past the reached tick. A clock that has not changed
    /// tick writes nothing. A server without a world has nothing to advance.
    pub fn advance_step(&self) -> Result<Step, String> {
        if let Some(error) = self.world().and_then(|world| world.persistence_error()) {
            return Err(error);
        }
        if self.observatory_paused() {
            let reached = self.current_tick().unwrap_or(0);
            return Ok(Step {
                reached,
                caught_up: true,
                failures: Vec::new(),
            });
        }
        let Some(world) = self.world() else {
            return Ok(Step {
                reached: 0,
                caught_up: true,
                failures: Vec::new(),
            });
        };
        let clock_ms = self.clock().now_ms();
        let now = world.time.tick_at(clock_ms);
        let world_ms = world
            .time
            .simulation_ms(clock_ms)
            .and_then(|ms| i64::try_from(ms).ok())
            .ok_or_else(|| "world.time_overflow".to_owned())?;
        if now == u64::MAX {
            return Err("world.time_overflow".to_owned());
        }
        let mut port = world.port.lock().expect("world lock");
        let reached = world.reached.load(Ordering::SeqCst);
        if now <= reached {
            if port.advance_interactive_to(world_ms)? {
                world.persist(&**port, None)?;
                drop(port);
                self.reached_tick(reached);
            }
            return Ok(Step {
                reached,
                caught_up: true,
                failures: Vec::new(),
            });
        }
        let target = now.min(reached.saturating_add(CATCH_UP_SLICE));
        let failures = port.advance_to(target)?;
        port.advance_port_police(target, world.time)?;
        if target == now {
            port.advance_interactive_to(world_ms)?;
        }
        world.settle(&mut **port, target);
        world.persist(&**port, None)?;
        world.reached.store(target, Ordering::SeqCst);
        drop(port);
        if target == now {
            self.reached_tick(target);
        }
        Ok(Step {
            reached: target,
            caught_up: target == now,
            failures,
        })
    }

    fn next_interactive_wait_ms(&self) -> Option<u64> {
        if self.observatory_paused() {
            return None;
        }
        let world = self.world()?;
        let clock_ms = self.clock().now_ms();
        let current = world.time.simulation_ms(clock_ms)?;
        let due = world.port.lock().ok()?.next_interactive_due_ms()?;
        let due = u64::try_from(due).ok()?;
        Some(
            due.saturating_sub(current)
                .div_ceil(world.time.k.max(1))
                .max(1),
        )
    }

    fn next_business_wait_ms(&self, time: WorldTime) -> Option<u64> {
        let current = time.simulation_ms(self.clock().now_ms())?;
        let remaining = time.region_tick_ms - current % time.region_tick_ms;
        Some(remaining.div_ceil(time.k.max(1)).max(1))
    }
}

/// The advance task: steps until caught up, then sleeps one region tick. It returns only on an
/// error of the advance, which stops the server (section 3.4).
pub async fn run(server: Arc<Server>, logs: Logs) -> Result<(), String> {
    let Some(time) = server.world_time() else {
        return Ok(());
    };
    let period = Duration::from_millis(period_ms(time));
    loop {
        loop {
            let step = server.advance_step()?;
            for code in &step.failures {
                logs.write(
                    Category::World,
                    Level::Info,
                    format_args!("Échéance en échec ({code}), tick {}", step.reached),
                );
            }
            if step.caught_up {
                break;
            }
            tokio::task::yield_now().await;
        }
        let until_event = server.next_interactive_wait_ms().unwrap_or(u64::MAX);
        let until_business = server
            .next_business_wait_ms(time)
            .unwrap_or(period_ms(time));
        let delay = period.min(Duration::from_millis(until_event.min(until_business)));
        let Some(world) = server.world() else {
            return Ok(());
        };
        tokio::select! {
            _ = tokio::time::sleep(delay) => {},
            _ = world.interactive_changed.notified() => {},
        }
    }
}
