//! What the clients think of a carrier, drawn from what it did: deliveries, defaults, attackers
//! repelled, cargo given up, goods smuggled. The points stay out of the player's sight; only the
//! contracts a client reserves to better known carriers show.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use serde::Serialize;

use crate::cargo::Cargo;
use crate::delivery::{CONTRACT_COMPLETED, CONTRACT_FAILED, DeliveryContracts, PART_DEFAULTED};
use crate::fact::{EntityId, Fact, FactPayload};
use crate::interception::{self, Outcome};
use crate::quest::Quests;

/// Points a deed gives with every client, and with the client of the contract.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Deed {
    pub everywhere: i64,
    pub client: i64,
}

/// Contracts from a payment on, kept for the carriers with enough points.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Tier {
    /// Payment of the whole offer, in thousandths of a credit.
    pub payment: i64,
    pub points: i64,
}

/// The rules of the reputation, from the data of the starting world.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ReputationPolicy {
    pub delivered: Deed,
    pub defaulted: Deed,
    pub repelled: Deed,
    pub surrendered: Deed,
    /// A hunting contract fulfilled for a State, its client.
    pub hunted: Deed,
    /// Goods a State forbids, found aboard or taken out of its reach: the State is the client.
    pub smuggled: Deed,
    /// Neither count goes beyond this many points, up or down.
    pub limit: i64,
    pub tiers: Vec<Tier>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub(crate) struct Reputation {
    policy: Option<ReputationPolicy>,
    #[serde(serialize_with = "crate::market::as_pairs")]
    everywhere: BTreeMap<EntityId, i64>,
    /// By carrier, then client.
    #[serde(serialize_with = "crate::market::as_pairs")]
    clients: BTreeMap<(EntityId, EntityId), i64>,
}

impl Reputation {
    pub(crate) fn is_unused(&self) -> bool {
        self.policy.is_none()
    }

    pub(crate) fn set_policy(&mut self, policy: Option<ReputationPolicy>) {
        self.policy = policy;
    }

    /// Whether `client` keeps a contract of this payment for carriers it trusts more.
    pub(crate) fn refuses(
        &self,
        character: EntityId,
        client: Option<EntityId>,
        payment: i64,
    ) -> bool {
        let Some(policy) = &self.policy else {
            return false;
        };
        let points = match client {
            Some(client) => self.points(character, client),
            None => self.everywhere.get(&character).copied().unwrap_or(0),
        };
        policy
            .tiers
            .iter()
            .any(|tier| payment >= tier.payment && points < tier.points)
    }

    /// What an organisation thinks of a carrier.
    pub(crate) fn points(&self, character: EntityId, client: EntityId) -> i64 {
        let known = self.clients.get(&(character, client));
        self.everywhere.get(&character).copied().unwrap_or(0) + known.copied().unwrap_or(0)
    }

    /// Follows a fact already taken into account by the contracts, but not yet by the cargo a
    /// looter empties right after its encounter. Nobody hears of goods without papers, delivered
    /// or lost.
    pub(crate) fn follow(
        &mut self,
        fact: &Fact,
        delivery: &DeliveryContracts,
        cargo: &Cargo,
        quests: &Quests,
    ) {
        let Some(policy) = &self.policy else {
            return;
        };
        let FactPayload::Declared(declared) = fact.payload() else {
            return;
        };
        let id = |name: &str| {
            let id = declared.fields.get(name)?;
            u64::try_from(*id).ok().map(EntityId)
        };
        let deed = match declared.fact.name.as_str() {
            CONTRACT_COMPLETED => policy.delivered,
            CONTRACT_FAILED | PART_DEFAULTED => policy.defaulted,
            interception::ENDED => {
                let outcome = declared.fields.get("outcome").copied();
                let vessel = id("vessel_id");
                match outcome.and_then(Outcome::from_code) {
                    Some(Outcome::Repelled) => {
                        let deed = policy.repelled;
                        if let Some(gunner) = fact.executor() {
                            self.earn(gunner, None, deed);
                        }
                    }
                    Some(Outcome::Surrendered) => {
                        let deed = policy.surrendered;
                        let betrayed: BTreeMap<EntityId, EntityId> = vessel
                            .into_iter()
                            .flat_map(|vessel| cargo.containers_of(vessel))
                            .filter(|container| cargo.is_laden(*container))
                            .filter_map(|container| {
                                let contract = delivery.accepted_for_container(container)?;
                                Some((contract.contract, contract.accepted_by?))
                            })
                            .collect();
                        for (contract, carrier) in betrayed {
                            if !delivery.is_autonomous(contract)
                                && quests.smuggled_by(contract).is_none()
                            {
                                self.earn(carrier, delivery.issuer_of(contract), deed);
                            }
                        }
                    }
                    _ => {}
                }
                return;
            }
            _ => return,
        };
        let Some(contract) = id("contract").or_else(|| id("part")) else {
            return;
        };
        if delivery.is_autonomous(contract) || quests.smuggled_by(contract).is_some() {
            return;
        }
        if let Some(carrier) = delivery.contract(contract).and_then(|c| c.accepted_by) {
            self.earn(carrier, delivery.issuer_of(contract), deed);
        }
    }

    /// The State whose hunting contract `hunter` fulfilled thinks better of it.
    pub(crate) fn hunt_fulfilled(&mut self, hunter: EntityId, state: EntityId) {
        if let Some(policy) = &self.policy {
            let deed = policy.hunted;
            self.earn(hunter, Some(state), deed);
        }
    }

    /// The customs of `state` hold goods it forbids against `carrier`.
    pub(crate) fn smuggled(&mut self, carrier: EntityId, state: EntityId) {
        if let Some(policy) = &self.policy {
            let deed = policy.smuggled;
            self.earn(carrier, Some(state), deed);
        }
    }

    fn earn(&mut self, character: EntityId, client: Option<EntityId>, deed: Deed) {
        let Some(limit) = self.policy.as_ref().map(|policy| policy.limit) else {
            return;
        };
        let add = |points: &mut i64, more: i64| *points = (*points + more).clamp(-limit, limit);
        if deed.everywhere != 0 {
            add(
                self.everywhere.entry(character).or_default(),
                deed.everywhere,
            );
        }
        if let Some(client) = client
            && deed.client != 0
        {
            add(
                self.clients.entry((character, client)).or_default(),
                deed.client,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CARRIER: EntityId = EntityId(1);
    const CLIENT: EntityId = EntityId(2);
    const OTHER: EntityId = EntityId(3);

    fn reputation() -> Reputation {
        let deed = |everywhere, client| Deed { everywhere, client };
        let mut reputation = Reputation::default();
        reputation.set_policy(Some(ReputationPolicy {
            delivered: deed(1, 1),
            defaulted: deed(-1, -2),
            repelled: deed(2, 0),
            surrendered: deed(0, -1),
            hunted: deed(0, 3),
            smuggled: deed(0, -3),
            limit: 3,
            tiers: [(2_000, -2), (4_000, 3)]
                .map(|(payment, points)| Tier { payment, points })
                .to_vec(),
        }));
        reputation
    }

    #[test]
    fn a_default_closes_the_client_more_than_the_others() {
        let mut reputation = reputation();
        assert!(!reputation.refuses(CARRIER, Some(CLIENT), 2_000));
        let deed = reputation.policy.as_ref().unwrap().defaulted;
        reputation.earn(CARRIER, Some(CLIENT), deed);
        assert!(reputation.refuses(CARRIER, Some(CLIENT), 2_000));
        assert!(!reputation.refuses(CARRIER, Some(OTHER), 2_000));
        assert!(!reputation.refuses(CARRIER, Some(CLIENT), 1_999));
    }

    #[test]
    fn deliveries_open_the_best_paid_contracts() {
        let mut reputation = reputation();
        let deed = reputation.policy.as_ref().unwrap().delivered;
        assert!(reputation.refuses(CARRIER, Some(CLIENT), 4_000));
        reputation.earn(CARRIER, Some(CLIENT), deed);
        reputation.earn(CARRIER, Some(CLIENT), deed);
        assert!(!reputation.refuses(CARRIER, Some(CLIENT), 4_000));
        assert!(reputation.refuses(CARRIER, Some(OTHER), 4_000));
    }

    #[test]
    fn a_count_never_goes_beyond_the_limit() {
        let mut reputation = reputation();
        let deed = reputation.policy.as_ref().unwrap().defaulted;
        for _ in 0..20 {
            reputation.earn(CARRIER, Some(CLIENT), deed);
        }
        assert_eq!(reputation.everywhere[&CARRIER], -3);
        assert_eq!(reputation.clients[&(CARRIER, CLIENT)], -3);
    }
}
