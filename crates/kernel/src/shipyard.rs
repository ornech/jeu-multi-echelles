//! The shipyards of the ports: the vessels they sell, and what a sale writes
//! (`docs/decisions/2026-12-23-chantier-naval.md`).

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Serialize;

use crate::catalog::Catalog;
use crate::fact::{ComponentSpec, EntityId, Fact, FactPayload, ModuleSpec, Owner, SystemSpec};

/// Receipt of a vessel bought at a shipyard.
pub(crate) const VESSEL_PURCHASED: &str = "station.shop.vessel.purchased";

/// First identifier of the entities a sale creates, above those of the quests and of the
/// personal items bought, and room left to each vessel sold.
const NAMESPACE: u64 = 1 << 52;
const ENTITIES_PER_VESSEL: u64 = 1024;

/// A vessel sold by the shipyards of the ports.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct VesselOffer {
    pub shop: String,
    pub vessel_preset: String,
    /// What the names of the vessels sold start with.
    pub name: String,
    pub flag: String,
    pub price_credits: u64,
    pub reason: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShipyardError {
    OfferInvalid,
    OfferAlreadyDefined,
    UnknownPreset,
    UnknownReason,
}

/// What a receipt says of a sale.
pub(crate) struct Sale {
    pub station: EntityId,
    /// Vessel left to the shipyard in part payment.
    pub traded: Option<EntityId>,
}

/// Berth, crew and tank of a vessel being sold.
pub(crate) struct Delivery {
    pub station: EntityId,
    pub dock: Option<u32>,
    pub buyer: EntityId,
    pub role: Option<String>,
    /// Quantity its tank is filled with, when the world counts fuel.
    pub fuel: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Shipyard {
    #[serde(serialize_with = "crate::market::as_pairs")]
    offers: BTreeMap<u64, VesselOffer>,
    sold: u64,
}

impl Shipyard {
    pub(crate) fn is_unused(&self) -> bool {
        self.offers.is_empty()
    }

    pub(crate) fn offers(&self) -> impl Iterator<Item = (u64, &VesselOffer)> {
        self.offers.iter().map(|(id, offer)| (*id, offer))
    }

    pub(crate) fn offer(&self, id: u64) -> Option<&VesselOffer> {
        self.offers.get(&id)
    }

    pub(crate) fn check_offer_definition(
        &self,
        id: u64,
        offer: &VesselOffer,
        catalog: &Catalog,
    ) -> Result<(), ShipyardError> {
        if self.offers.contains_key(&id) {
            return Err(ShipyardError::OfferAlreadyDefined);
        }
        if offer.shop.is_empty() || offer.name.is_empty() || offer.price_credits == 0 {
            return Err(ShipyardError::OfferInvalid);
        }
        if !catalog.has_preset(&offer.vessel_preset) {
            return Err(ShipyardError::UnknownPreset);
        }
        if !catalog.has_reason(&offer.reason) {
            return Err(ShipyardError::UnknownReason);
        }
        Ok(())
    }

    /// What the receipt of a sale says, `None` for any other fact.
    pub(crate) fn sale(payload: &FactPayload) -> Option<Sale> {
        let FactPayload::Declared(receipt) = payload else {
            return None;
        };
        if receipt.fact.name != VESSEL_PURCHASED {
            return None;
        }
        let entity = |field: &str| {
            receipt
                .fields
                .get(field)
                .and_then(|id| u64::try_from(*id).ok())
                .filter(|id| *id != 0)
                .map(EntityId)
        };
        Some(Sale {
            station: entity("station")?,
            traded: entity("traded_vessel"),
        })
    }

    pub(crate) fn follow(&mut self, fact: &Fact) {
        if let FactPayload::VesselOfferDefined {
            offer,
            shop,
            vessel_preset,
            name,
            flag,
            price_credits,
            reason,
        } = fact.payload()
        {
            self.offers.insert(
                *offer,
                VesselOffer {
                    shop: shop.clone(),
                    vessel_preset: vessel_preset.clone(),
                    name: name.clone(),
                    flag: flag.clone(),
                    price_credits: *price_credits,
                    reason: reason.clone(),
                },
            );
        }
        if Self::sale(fact.payload()).is_some() {
            self.sold += 1;
        }
    }

    /// The vessel the next sale creates.
    pub(crate) fn next_vessel(&self) -> EntityId {
        EntityId(NAMESPACE + self.sold * ENTITIES_PER_VESSEL)
    }

    /// The facts which put the next vessel sold at its berth, fitted as its preset says, with
    /// its buyer as its only crew. `None` when the catalogue cannot build it.
    pub(crate) fn build(
        &self,
        offer: &VesselOffer,
        catalog: &Catalog,
        delivery: Delivery,
    ) -> Option<Vec<FactPayload>> {
        let preset = catalog.preset(&offer.vessel_preset)?;
        let class = catalog.vessel_class(&preset.vessel_class)?;
        let vessel = self.next_vessel();
        let place = EntityId(vessel.0 + 1);
        let mut ids = (vessel.0 + 2..vessel.0 + ENTITIES_PER_VESSEL).map(EntityId);
        let mut systems = Vec::new();
        for category in &preset.systems {
            let system = ids.next()?;
            let mut components = Vec::new();
            for fitted in &category.onboard_systems {
                let state = &catalog
                    .onboard_system(&fitted.onboard_system)?
                    .initial_state;
                for _ in 0..fitted.quantity {
                    components.push(ComponentSpec {
                        component: ids.next()?,
                        onboard_system: fitted.onboard_system.clone(),
                        state: state.clone(),
                    });
                }
            }
            systems.push(SystemSpec {
                system,
                category: category.category.clone(),
                components,
            });
        }
        let mut modules = Vec::new();
        for module in &preset.modules {
            modules.push(ModuleSpec {
                installed_module: ids.next()?,
                module: module.clone(),
                state: catalog.module(module)?.initial_state.clone(),
            });
        }
        let number = self.sold + 1;
        let mut facts = alloc::vec![
            FactPayload::PlaceCreationCompleted {
                place,
                enclosing_place: None,
                name: None,
                docks: None,
                reason: offer.reason.clone(),
            },
            FactPayload::VesselRegistrationCompleted {
                vessel,
                owner: Owner::Character(delivery.buyer),
                vessel_class: preset.vessel_class.clone(),
                place,
                moored_at: delivery.station,
                dock: delivery.dock,
                permanent_identity: format!("CN{number:06}"),
                name: format!("{} {number}", offer.name),
                flag: offer.flag.clone(),
                categories: class.categories.clone(),
                systems,
                modules,
                reason: offer.reason.clone(),
            },
        ];
        if let Some(quantity) = delivery.fuel {
            facts.push(crate::flight::Flight::tank_filling(
                vessel.0 as i64,
                quantity,
            ));
        }
        facts.push(FactPayload::VesselCrewMemberAssigned {
            vessel,
            character: delivery.buyer,
            role: delivery.role,
            reason: offer.reason.clone(),
        });
        Some(facts)
    }
}
