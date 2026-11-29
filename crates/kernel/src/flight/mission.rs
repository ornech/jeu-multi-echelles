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
}

/// What a rescue service asks of its flights.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Order {
    pub base: EntityId,
    pub acceleration_mm_s2: i64,
    /// Added to the fuel a vessel needs to fly back, per mille.
    pub margin: i64,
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
            Course::Flying(_) => Some(true),
            Course::Adrift(_) => Some(false),
            _ => None,
        }
    }

    pub(crate) fn is_alongside(&self, vessel: EntityId, target: EntityId) -> bool {
        self.alongside(vessel, target).is_ok()
    }

    /// What the flight of a vessel burns, as fixed at its departure.
    pub(crate) fn planned_burn(&self, vessel: EntityId) -> Option<i64> {
        let Some(Course::Flying(trip)) = self.courses.get(&vessel) else {
            return None;
        };
        trip.burned(trip.end_ms).ok()
    }

    /// The consumption of a leg of a mission by `vessel` with `fuel` on board, pushing
    /// `towed_mass` besides: at the acceleration wanted, or the highest the mass allows.
    fn leg(
        &self,
        vessel: EntityId,
        fuel: i64,
        towed_mass: i64,
        wanted: i64,
        around: &Around,
    ) -> Result<Burn, FlightError> {
        let besides = towed_mass
            .checked_add(fuel - self.tank(vessel))
            .ok_or(FlightError::Overflow)?;
        let (_, pushed) = self.thrust_over_mass(vessel, besides, around)?;
        let limit = self
            .max_acceleration_mm_s2
            .ok_or(FlightError::LimitUndefined)?;
        self.burn_of(vessel, besides, wanted.min(pushed).min(limit), around)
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
        // A vessel in flight is joined where cutting its thrust now would leave it.
        let (held, drift) = match self.courses.get(&target)? {
            Course::Adrift(drift) => (self.tank(target), *drift),
            Course::Flying(_) => {
                let (burned, drift) = self.if_cut(target, tick).ok()?;
                (self.tank(target) - burned, drift)
            }
            _ => return None,
        };
        let origin = around.entities.moored_at(rescuer)?;
        let fuel = self.tank(rescuer);
        let burn = self
            .leg(rescuer, fuel, 0, order.acceleration_mm_s2, around)
            .ok()?;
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
            .and_then(|leg| Self::interception_trip(origin, drift, leg, around).ok())
            .filter(|trip| !trip.runs_dry)?;
        let left = fuel - trip.burned(trip.end_ms).ok()?;
        // The target keeps what it holds: only its drift matters from the arrival on.
        self.way_back(
            pair,
            answer,
            order,
            (drift, left, held),
            trip.reached_after(tick)?,
            around,
        )?;
        Some(Approach {
            acceleration_mm_s2,
            end_ms: trip.end_ms,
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
        let drift = self.drifting(pair.target)?;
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
        // The flight home of a vessel with `fuel`, pushing `towed_mass`.
        let home = |vessel, fuel, towed_mass| {
            let burn = self.leg(vessel, fuel, towed_mass, wanted, around).ok()?;
            let acceleration = burn.acceleration_mm_s2;
            let leg = Leg {
                vessel_to: order.base,
                burn,
                fuel,
                tick,
                cause: "",
            };
            let trip = Self::departure_trip(drift, leg, around).ok()?;
            Some((acceleration, trip))
        };
        let (transfer, towed_mass) = match answer {
            Answer::Transfer => {
                let capacity = self.room(target, around).ok()? + self.tank(target);
                // The least quantity on board that covers the flight it gives the mass of.
                let mut on_board = held;
                loop {
                    if on_board > capacity || on_board - held >= rescuer_fuel {
                        return None;
                    }
                    // A tank that never runs dry, to read the whole consumption.
                    let (acceleration, trip) = home(target, on_board.max(1), 0)?;
                    let flown = Burn {
                        mass: trip.mass,
                        acceleration_mm_s2: acceleration,
                        exhaust_m_s: trip.exhaust_m_s,
                    }
                    .exact(trip.trajectory.duration_ms)
                    .ok()?
                    .div_ceil(ONE);
                    let needed = i128::try_from(flown)
                        .ok()?
                        .checked_mul(i128::from(order.margin) + 1_000)?;
                    let needed = i64::try_from((needed + 999) / 1_000).ok()?;
                    if needed <= on_board {
                        break;
                    }
                    on_board = needed;
                }
                (on_board - held, 0)
            }
            Answer::Tow => {
                let (mass, _) = self.thrust_over_mass(target, 0, around).ok()?;
                (0, mass - self.tank(target) + held)
            }
        };
        let left = rescuer_fuel - transfer;
        if left < 1 {
            return None;
        }
        let (rescuer_mm_s2, trip) = home(rescuer, left, towed_mass)?;
        (!trip.runs_dry).then_some(Return {
            transfer,
            rescuer_mm_s2,
        })
    }
}
