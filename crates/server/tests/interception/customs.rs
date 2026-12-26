//! Goods without papers and the customs on the starting world
//! (`specs/noyau/contrebande-et-douane.md`, CD-T01 to CD-T08).

use kernel::{CustomsPolicy, InspectionView, QuestStage, Smuggled};
use server::world_port::WorldPort;

use super::*;

/// A run of smuggled goods, from the contact who offers them.
struct Run {
    voyage: Voyage,
    request: EntityId,
    goods: Smuggled,
    tick: u64,
}

impl Run {
    /// No pirate around, and the customs changed by a test.
    fn offered(change: impl Fn(&mut CustomsPolicy)) -> Self {
        Self::offered_under(|policies| change(policies.customs.as_mut().expect("customs")))
    }

    /// The same with any of the policies changed.
    fn offered_under(change: impl Fn(&mut Policies)) -> Self {
        let policies = |policies: &mut Policies| {
            patrolled(policies.interception.as_mut().unwrap());
            change(policies);
        };
        let kernel = world_defined(policies, Vec::new(), None);
        let voyage = Voyage::aboard(kernel, false);
        let (_, berth, _) = moored();
        let (request, goods) = voyage
            .kernel
            .quests()
            .requests()
            .filter(|(_, request)| request.station == berth)
            .find_map(|(id, request)| Some((id, request.smuggled?)))
            .expect("goods offered at the berth");
        Self {
            voyage,
            request,
            goods,
            tick: DEPARTURE,
        }
    }

    fn advance(&mut self, ticks: u64) {
        self.tick += ticks;
        self.voyage.kernel.advance_to(self.tick).unwrap();
    }

    fn submit(&mut self, body: IntentBody) {
        self.voyage.submit(self.tick, body).unwrap();
    }

    /// Goes to the hall of the port, takes the goods and comes back to the bridge.
    fn accept(&mut self) {
        let module = self.voyage.kernel.port_public_hall(moored().1);
        for present in [true, false] {
            self.submit(IntentBody::StationPresence {
                module,
                x_mm: 1000,
                y_mm: 1000,
                armed: false,
                present,
            });
            if present {
                let request = self.request.0;
                self.submit(IntentBody::QuestAccept { request });
            }
        }
        self.voyage.reach_bridge(self.tick);
    }

    fn part(&self) -> EntityId {
        let request = self.voyage.kernel.quests().request(self.request).unwrap();
        request.smuggled.unwrap().contract.expect("a contract")
    }

    fn containers(&self) -> Vec<EntityId> {
        let (kernel, part) = (&self.voyage.kernel, self.part());
        let carries = |id: &EntityId| {
            let container = kernel.cargo_container(*id).unwrap();
            container.lines.iter().any(|line| line.part == Some(part))
        };
        kernel.container_ids().filter(carries).collect()
    }

    /// Accepted, then loaded aboard.
    fn loaded(change: impl Fn(&mut CustomsPolicy)) -> Self {
        let mut run = Self::offered(change);
        run.accept();
        run.advance(60);
        run.handle(0);
        run
    }

    /// Moves the containers of the goods aboard (0), or out of the hold (1).
    fn handle(&mut self, direction: i64) {
        self.move_containers(&self.containers(), direction);
    }

    fn move_containers(&mut self, containers: &[EntityId], direction: i64) {
        self.submit(IntentBody::RampCommand { open: true });
        self.advance(5);
        for (container, slot) in containers.iter().copied().zip(1..) {
            self.submit(IntentBody::HandlingTransfer {
                container,
                direction,
                slot,
            });
        }
        self.submit(IntentBody::RampCommand { open: false });
        self.advance(5);
    }

    fn inspection(&self) -> Option<InspectionView> {
        let view = self
            .voyage
            .kernel
            .interception_of(self.voyage.player, self.tick);
        view?.inspection
    }

    fn stage(&self) -> QuestStage {
        self.voyage.stage(self.request)
    }

    /// Goes on until `seen`, within `ticks`.
    fn until(&mut self, ticks: u64, seen: impl Fn(&Self) -> bool) -> bool {
        (0..ticks).any(|_| {
            self.advance(1);
            seen(self)
        })
    }

    /// Jumps to the station that awaits the goods.
    fn jump(&mut self) {
        let destination = self.goods.destination;
        self.tick = self
            .voyage
            .jump_from(self.tick, |place| place == destination);
    }

    /// Jumps there and goes on to the berth.
    fn arrive(&mut self) {
        self.jump();
        assert!(self.until(5_000, Self::is_moored), "moored");
    }

    /// Jumps there and is stopped by a patrol on the way out of the jump.
    fn stopped(&mut self) {
        self.jump();
        let stopped = self.until(5_000, |run| run.voyage.under_attack(run.tick));
        assert!(stopped && !self.is_moored(), "stopped");
    }

    fn is_moored(&self) -> bool {
        self.voyage.kernel.moored_at(self.voyage.vessel) == Some(self.goods.destination)
    }
}

fn state_of(place: EntityId) -> Option<EntityId> {
    let policy = source().sources.interception.as_ref().unwrap();
    policy.territories.get(&place)?.state
}

/// CD-T01: a contact sends goods the State of the destination forbids, paid several times the
/// ordinary freight.
#[test]
fn a_contact_offers_goods_forbidden_where_they_go() {
    let run = Run::offered(|_| {});
    let goods = run.goods;
    assert_ne!(state_of(goods.destination), state_of(moored().1));
    let forbidden = run.voyage.kernel.prohibited_goods(goods.destination);
    assert!(forbidden.contains(&goods.good));
    assert!(goods.payment > 0 && goods.contract.is_none());
}

/// CD-T02: found at the berth, the goods are taken, the carrier owes what they would have paid,
/// at least the least fine, and the request fails.
#[test]
fn the_customs_seize_the_goods_at_the_berth() {
    let mut run = Run::loaded(|policy| (policy.patrol, policy.berth) = (0, 1000));
    let held = run.voyage.balance(run.voyage.player);
    run.arrive();
    assert!(run.until(3, |run| run.inspection().is_some()), "inspected");
    let found = run.inspection().unwrap();
    let (due, paid) = found.fine.expect("a fine");
    let least = source().sources.customs.as_ref().unwrap().fine;
    assert_eq!(found.seized, 1);
    assert_eq!(due, run.goods.payment.max(least));
    assert_eq!(paid, due.min(held));
    assert_eq!(run.voyage.balance(run.voyage.player), held - paid);
    assert_eq!(run.voyage.kernel.fines_owed(run.voyage.player), due - paid);
    assert!(run.containers().is_empty());
    assert_eq!(run.stage(), QuestStage::Failed);
}

/// CD-T03: goods that nobody inspects pay the whole price, without commission nor port fee.
#[test]
fn goods_that_go_through_pay_in_full() {
    let mut run = Run::loaded(|policy| (policy.patrol, policy.berth) = (0, 0));
    run.arrive();
    run.advance(10);
    assert_eq!(run.inspection(), None);
    let held = run.voyage.balance(run.voyage.player);
    run.handle(1);
    let delivered = |run: &Run| run.stage() == QuestStage::Delivered;
    assert!(run.until(100, delivered), "delivered");
    let earned = run.voyage.balance(run.voyage.player) - held;
    assert_eq!(earned, run.goods.payment);
}

/// CD-T04: a patrol stops a vessel out of its jump; whoever lets it aboard loses the goods, and
/// the customs do not come back at the berth.
#[test]
fn a_patrol_inspects_a_vessel_out_of_its_jump() {
    let mut run = Run::loaded(|policy| (policy.patrol, policy.berth) = (1000, 1000));
    run.stopped();
    let view = run
        .voyage
        .kernel
        .interception_of(run.voyage.player, run.tick);
    assert!(view.unwrap().encounter.unwrap().customs);
    run.voyage
        .resolve(run.tick, Outcome::Surrendered, Damage::default())
        .unwrap();
    let found = run.inspection().expect("inspected");
    assert_eq!(found.seized, 1);
    let told = run.voyage.aftermath(run.tick).unwrap();
    assert!(told.customs && told.navy.is_some() && told.bail.is_none());
    assert_eq!(run.stage(), QuestStage::Failed);
    assert!(run.until(5_000, Run::is_moored));
    run.advance(10);
    assert!(run.inspection().is_none_or(|last| last == found));
}

/// CD-T05: a mute vessel is no longer the customs' business in flight, only the navy's.
#[test]
fn a_mute_vessel_is_not_inspected_in_flight() {
    let mut run = Run::loaded(|policy| (policy.patrol, policy.berth) = (1000, 0));
    run.voyage.transponder(run.tick, false);
    run.jump();
    assert!(!run.until(2_000, |run| run.voyage.under_attack(run.tick)));
}

/// CD-T06: driving a patrol off costs the good name of the captain in that State, whose customs
/// distrust it at the berth.
#[test]
fn driving_a_patrol_off_makes_a_suspect() {
    for patrol in [1000, 0] {
        let mut run =
            Run::loaded(|policy| (policy.patrol, policy.berth, policy.suspect) = (patrol, 0, 1000));
        if patrol > 0 {
            run.stopped();
            run.voyage
                .resolve(run.tick, Outcome::Repelled, Damage::default())
                .unwrap();
            assert_eq!(run.voyage.aftermath(run.tick).unwrap().bounty, None);
            assert!(run.until(5_000, Run::is_moored));
        } else {
            run.arrive();
        }
        run.advance(3);
        assert_eq!(run.inspection().is_some(), patrol > 0);
    }
}

/// CD-T07: the customs leave alone a cargo that goes with its papers.
#[test]
fn a_cargo_with_its_papers_passes() {
    let (_, berth, _) = moored();
    let offers = source().kernel.local_delivery_contracts(berth);
    let offer = *offers.first().expect("an ordinary offer");
    // Its destination now belongs to another State, which forbids something else.
    let mut run = Run::offered_under(|policies| {
        let customs = policies.customs.as_mut().unwrap();
        customs.berth = 1000;
        let other = customs.prohibited.iter().find(|(state, goods)| {
            Some(**state) != state_of(berth) && !goods.contains(&offer.good)
        });
        let state = other.map(|(state, _)| *state);
        let interception = policies.interception.as_mut().unwrap();
        let place = interception.territories.get_mut(&offer.destination);
        place.unwrap().state = state;
    });
    let (kernel, vessel) = (&run.voyage.kernel, run.voyage.vessel);
    let capacity = kernel
        .vessel_property(vessel, "container_capacity")
        .unwrap();
    let counter = kernel.station_counter(berth).unwrap();
    run.submit(IntentBody::CounterEnter {
        counter,
        issuer: None,
    });
    run.submit(IntentBody::DeliveryContractAccept {
        contract: offer.contract,
        vessel,
        container: None,
        quantity: Some(capacity.min(offer.quantity)),
    });
    run.advance(60);
    let kernel = &run.voyage.kernel;
    let mine = kernel.container_ids().find(|id| {
        let container = kernel.cargo_container(*id).unwrap();
        container.carrier == Some(run.voyage.player)
    });
    let container = mine.expect("a container");
    run.move_containers(&[container], 0);
    run.goods.destination = offer.destination;
    run.arrive();
    run.advance(3);
    let found = run.inspection().expect("inspected");
    assert_eq!((found.seized, found.fine), (0, None));
    let container = run.voyage.kernel.cargo_container(container).unwrap();
    assert!(!container.lines.is_empty());
}

/// CD-T08: no ordinary offer sends a good to a State that forbids it.
#[test]
fn no_ordinary_offer_carries_a_forbidden_good() {
    let mut kernel = world_defined(|_| {}, Vec::new(), None);
    kernel.advance_to(2_000).unwrap();
    let listed = WorldPort::docks(&kernel);
    assert!(listed.iter().any(|dock| !dock.prohibited.is_empty()));
    let mut offers = 0;
    for (place, ..) in kernel.docks() {
        for offer in kernel.local_delivery_contracts(place) {
            let abroad = state_of(offer.offer_station) != state_of(offer.destination);
            let forbidden = kernel.prohibited_goods(offer.destination);
            assert!(!(abroad && forbidden.contains(&offer.good)), "{offer:?}");
            offers += 1;
        }
    }
    assert!(offers > 0);
}
