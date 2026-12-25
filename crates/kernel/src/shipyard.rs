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

/// Receipt of an onboard system fitted at a shipyard.
pub(crate) const EQUIPMENT_PURCHASED: &str = "station.shop.equipment.purchased";

/// First identifier of the parts put in slots that were empty, and room left to each order.
const PARTS_NAMESPACE: u64 = 1 << 53;
const PARTS_PER_ORDER: u64 = 64;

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

/// An onboard system the shipyards of the ports fit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EquipmentOffer {
    pub shop: String,
    pub onboard_system: String,
    /// For each part.
    pub price_credits: u64,
    pub fitting_ticks: u32,
    /// Sold one by one, each in a free slot, instead of all those of a sort at once.
    pub by_unit: bool,
}

/// An onboard system being put aboard a vessel.
pub(crate) struct Fitting {
    pub vessel: EntityId,
    pub onboard_system: String,
    /// The first identifier left to the parts of slots that were empty.
    pub first_part: EntityId,
    /// Whether it takes one free slot, beside the parts already there.
    pub by_unit: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShipyardError {
    OfferInvalid,
    OfferAlreadyDefined,
    UnknownPreset,
    UnknownOnboardSystem,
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
    #[serde(serialize_with = "crate::market::as_pairs")]
    equipment: BTreeMap<u64, EquipmentOffer>,
    /// Orders of equipment already served.
    fitted: u64,
    /// The tick at which the shipyard hands back each vessel it works on.
    #[serde(serialize_with = "crate::market::as_pairs")]
    fitting: BTreeMap<EntityId, u64>,
}

impl Shipyard {
    pub(crate) fn is_unused(&self) -> bool {
        self.offers.is_empty() && self.equipment.is_empty()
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

    pub(crate) fn equipment(&self) -> impl Iterator<Item = (u64, &EquipmentOffer)> {
        self.equipment.iter().map(|(id, offer)| (*id, offer))
    }

    pub(crate) fn equipment_offer(&self, id: u64) -> Option<&EquipmentOffer> {
        self.equipment.get(&id)
    }

    /// What a shipyard gives for a part: half of what it sells for new, nothing for a part no
    /// shipyard sells.
    pub(crate) fn part_trade_in(&self, onboard_system: &str) -> u64 {
        self.equipment
            .values()
            .find(|offer| offer.onboard_system == onboard_system)
            .map_or(0, |offer| offer.price_credits / 2)
    }

    pub(crate) fn check_equipment_definition(
        &self,
        id: u64,
        offer: &EquipmentOffer,
        catalog: &Catalog,
    ) -> Result<(), ShipyardError> {
        if self.equipment.contains_key(&id) {
            return Err(ShipyardError::OfferAlreadyDefined);
        }
        if offer.shop.is_empty() || offer.price_credits == 0 {
            return Err(ShipyardError::OfferInvalid);
        }
        if catalog.onboard_system(&offer.onboard_system).is_none() {
            return Err(ShipyardError::UnknownOnboardSystem);
        }
        Ok(())
    }

    /// The tick at which `vessel` leaves the shipyard, while it is still worked on.
    pub(crate) fn fitting_until(&self, vessel: EntityId, tick: u64) -> Option<u64> {
        self.fitting
            .get(&vessel)
            .copied()
            .filter(|until| tick < *until)
    }

    /// The work the receipt of an equipment order starts, `None` for any other fact. To be read
    /// before the shipyard follows it.
    pub(crate) fn fitting(&self, payload: &FactPayload) -> Option<Fitting> {
        let FactPayload::Declared(receipt) = payload else {
            return None;
        };
        if receipt.fact.name != EQUIPMENT_PURCHASED {
            return None;
        }
        let value = |field: &str| u64::try_from(*receipt.fields.get(field)?).ok();
        let sold = self.equipment.get(&value("offer")?)?;
        Some(Fitting {
            vessel: EntityId(value("vessel_id")?),
            onboard_system: sold.onboard_system.clone(),
            by_unit: sold.by_unit,
            first_part: EntityId(PARTS_NAMESPACE + self.fitted * PARTS_PER_ORDER),
        })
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
        if let FactPayload::EquipmentOfferDefined {
            offer,
            shop,
            onboard_system,
            price_credits,
            fitting_ticks,
            by_unit,
        } = fact.payload()
        {
            self.equipment.insert(
                *offer,
                EquipmentOffer {
                    shop: shop.clone(),
                    onboard_system: onboard_system.clone(),
                    price_credits: *price_credits,
                    fitting_ticks: *fitting_ticks,
                    by_unit: *by_unit,
                },
            );
        }
        if Self::sale(fact.payload()).is_some() {
            self.sold += 1;
        }
        if let FactPayload::Declared(receipt) = fact.payload()
            && receipt.fact.name == EQUIPMENT_PURCHASED
        {
            let value = |field: &str| u64::try_from(*receipt.fields.get(field)?).ok();
            self.fitted += 1;
            self.fitting.retain(|_, until| fact.tick() < *until);
            if let (Some(vessel), Some(until)) = (value("vessel_id"), value("until")) {
                self.fitting.insert(EntityId(vessel), until);
            }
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
