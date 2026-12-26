//! What a rescue mission needs of the flights
//! (specs/noyau/service-de-depannage.md, sections 3.4 and 3.5): whether a rescuer can do one,
//! computed as the facts it will write will be.

use super::*;

/// What a rescuer does once it has joined a vessel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub(crate) enum Answer {
    /// It gives it the fuel to fly back.
    Transfer,
    Tow,
    /// It fills its tank and leaves it there: a player asked for it.
    Refuel,
}

/// What a rescue service asks of its flights.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Order {
    pub base: EntityId,
    pub acceleration_mm_s2: i64,
    /// Added to the fuel a vessel needs to fly back, per mille.
    pub margin: i64,
    /// Time a rescuer stays alongside to fill a tank, in ticks.
    pub refuelling_ticks: u64,
}

/// The two vessels of a mission.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pair {
    pub rescuer: EntityId,
    pub target: EntityId,
}

/// How a rescuer joins a vessel.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Approach {
    pub acceleration_mm_s2: i64,
    pub end_ms: i64,
    /// Fuel the rescuer gives once there.
    pub transfer: i64,
}

/// How the two vessels of a mission fly back.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Return {
    /// Fuel the rescuer gives first; none for a tow.
    pub transfer: i64,
    /// Of the rescuer, towing or not.
    pub rescuer_mm_s2: i64,
}

impl Flight {
    pub(crate) fn is_flying(&self, vessel: EntityId) -> bool {
        matches!(self.courses.get(&vessel), Some(Course::Flying(_)))
    }

    /// For a vessel that can be joined, as it is or once its thrust is cut, whether it is in
    /// flight.
    pub(crate) fn joinable(&self, vessel: EntityId) -> Option<bool> {
        match self.courses.get(&vessel)? {
            Course::Flying(_) | Course::Beside { .. } => Some(true),
            Course::Adrift(_) => Some(false),
            _ => None,
        }
    }

    /// What a vessel in space holds at `tick`, and the drift cutting its thrust would leave it
    /// on: the tank recorded in flight is still that of the departure.
    fn once_cut(&self, vessel: EntityId, tick: u64, around: &Around) -> Option<(i64, Drift)> {
        match self.courses.get(&vessel)? {
            Course::Adrift(drift) => Some((self.tank(vessel), *drift)),
            Course::Flying(_) | Course::Beside { .. } => {
                let (burned, drift) = self.if_cut(vessel, tick, around).ok()?;
                Some((self.tank(vessel) - burned, drift))
            }
            _ => None,
        }
    }

    /// Whether a vessel in space has no room for fuel at `tick`.
    pub(crate) fn is_full(&self, vessel: EntityId, tick: u64, around: &Around) -> bool {
        let used = self
            .once_cut(vessel, tick, around)
            .map(|(held, _)| self.tank(vessel) - held);
        matches!((self.room(vessel, around), used), (Ok(room), Some(used)) if room + used == 0)
    }

    pub(crate) fn is_alongside(&self, vessel: EntityId, target: EntityId) -> bool {
        self.alongside(vessel, target).is_ok()
    }

    /// When the flight of a vessel ends, as fixed at its departure.
    pub(crate) fn arrives_ms(&self, vessel: EntityId) -> Option<i64> {
        match self.courses.get(&vessel)? {
            Course::Flying(trip) => Some(trip.end_ms),
            _ => None,
        }
    }

    /// What the flight of a vessel burns, as fixed at its departure.
    pub(crate) fn planned_burn(&self, vessel: EntityId) -> Option<i64> {
        let Some(Course::Flying(trip)) = self.courses.get(&vessel) else {
            return None;
        };
        trip.burned(trip.end_ms).ok()
    }

    /// The consumption of a leg of a mission by `vessel`: at the acceleration wanted, or the
    /// highest the flight allows.
    fn leg(&self, vessel: EntityId, wanted: i64, around: &Around) -> Result<Burn, FlightError> {
        self.burn(
            vessel,
            wanted.min(self.acceleration_cap(vessel, around.cargo)?),
            around,
        )
    }

    /// The rendezvous of a rescuer leaving at `tick`, when its tank covers it and the flight
    /// back.
    pub(crate) fn mission(
        &self,
        pair: Pair,
        answer: Answer,
        order: Order,
        tick: u64,
        around: &Around,
    ) -> Option<Approach> {
        let Pair { rescuer, target } = pair;
        let (held, drift) = self.once_cut(target, tick, around)?;
        let origin = around.entities.moored_at(rescuer)?;
        let fuel = self.tank(rescuer);
        let burn = self.leg(rescuer, order.acceleration_mm_s2, around).ok()?;
        let acceleration_mm_s2 = burn.acceleration_mm_s2;
        let leg = Leg {
            vessel_to: target,
            burn,
            fuel,
            tick,
            cause: "",
        };
        // An empty tank flies no rendezvous.
        let trip = Some(leg)
            .filter(|leg| leg.fuel > 0)
            .and_then(|leg| {
                Self::interception_trip((origin, None), drift, Manner::Gentle(None), &leg, around)
                    .ok()
            })
            .filter(|trip| !trip.runs_dry)?;
        let out = trip.burned(trip.end_ms).ok()?;
        let left = fuel - out;
        let leaves_at = match answer {
            Answer::Refuel => trip
                .reached_after(tick)?
                .checked_add(order.refuelling_ticks)?,
            Answer::Transfer | Answer::Tow => trip.reached_after(tick)?,
        };
        // The target keeps what it holds: only its drift matters from the arrival on.
        let back = self.way_back(pair, answer, order, (drift, left, held), leaves_at, around)?;
        // A tanker does not come for nothing.
        if answer == Answer::Refuel && back.transfer == 0 {
            return None;
        }
        Some(Approach {
            acceleration_mm_s2,
            end_ms: trip.end_ms,
            transfer: back.transfer,
        })
    }

    /// The way back of a mission whose rescuer is alongside at `tick`.
    pub(crate) fn mission_return(
        &self,
        pair: Pair,
        answer: Answer,
        order: Order,
        tick: u64,
        around: &Around,
    ) -> Option<Return> {
        let time_ms = time_of(tick).ok()?;
        let drift = self.drifting(pair.target, around, time_ms).ok()??;
        let on_board = (drift, self.tank(pair.rescuer), self.tank(pair.target));
        self.way_back(pair, answer, order, on_board, tick, around)
    }

    /// The flights back from a drift at `tick`, with what each vessel has on board.
    fn way_back(
        &self,
        pair: Pair,
        answer: Answer,
        order: Order,
        (drift, rescuer_fuel, held): (Drift, i64, i64),
        tick: u64,
        around: &Around,
    ) -> Option<Return> {
        let Pair { rescuer, target } = pair;
        let wanted = order.acceleration_mm_s2;
        // The flight home of a vessel with `fuel`.
        let home = |vessel, fuel| {
            let burn = self.leg(vessel, wanted, around).ok()?;
            let acceleration = burn.acceleration_mm_s2;
            let leg = Leg {
                vessel_to: order.base,
                burn,
                fuel,
                tick,
                cause: "",
            };
            let trip = Self::trip_home(drift, &leg, around).ok()?;
            Some((acceleration, trip))
        };
        // The fuel of a flight with the margin of the service, rounded up.
        let with_margin = |flown| {
            let needed = i128::try_from(flown)
                .ok()?
                .checked_mul(i128::from(order.margin) + 1_000)?;
            i64::try_from((needed + 999) / 1_000).ok()
        };
        let transfer = match answer {
            Answer::Transfer => {
                let capacity = self.room(target, around).ok()? + self.tank(target);
                // The least quantity on board that covers the flight home.
                let mut on_board = held;
                loop {
                    if on_board > capacity || on_board - held >= rescuer_fuel {
                        return None;
                    }
                    // A tank that never runs dry, to read the whole consumption.
                    let (_, trip) = home(target, on_board.max(1))?;
                    let flown = trip.kilograms(trip.trajectory.duration_ms);
                    let needed = with_margin(flown)?;
                    if needed <= on_board {
                        break;
                    }
                    on_board = needed;
                }
                on_board - held
            }
            Answer::Tow => 0,
            Answer::Refuel => {
                let room = self.room(target, around).ok()? + self.tank(target) - held;
                // What the rescuer flies home with, were it to give nothing: it needs less once
                // lighter.
                let (_, trip) = home(rescuer, rescuer_fuel.max(1))?;
                let flown = trip.kilograms(trip.trajectory.duration_ms);
                let kept = with_margin(flown)?;
                room.min(rescuer_fuel.checked_sub(kept)?).max(0)
            }
        };
        let left = rescuer_fuel - transfer;
        if left < 1 {
            return None;
        }
        let (rescuer_mm_s2, trip) = home(rescuer, left)?;
        if trip.runs_dry {
            return None;
        }
        Some(Return {
            transfer,
            rescuer_mm_s2,
        })
    }
}
