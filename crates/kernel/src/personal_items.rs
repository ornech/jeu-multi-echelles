//! Canonical types and state-zero instances for personal items.
//!
//! Ownership and physical location are separate fields. J1 only imports and
//! projects the initial state; actions on these instances belong to later jalons.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

use crate::fact::{EntityId, Fact, FactPayload};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ItemTypeId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ItemId(pub u64);

/// A physical place: held by a character, or lying on the floor of a room aboard or of a
/// station's port module. The tagged
/// enum guarantees one physical location per instance while keeping its owner independent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "holder", rename_all = "snake_case")]
pub enum ItemLocation {
    Carried(EntityId),
    Locker(EntityId),
    Floor { vessel: EntityId, room: String },
    StationFloor { station: EntityId, module: u32 },
}

impl ItemLocation {
    /// The character holding the item, if a character holds it.
    pub fn holder(&self) -> Option<EntityId> {
        match self {
            Self::Carried(holder) | Self::Locker(holder) => Some(*holder),
            Self::Floor { .. } | Self::StationFloor { .. } => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonalItemInstance {
    pub id: ItemId,
    pub item_type: ItemTypeId,
    pub owner: EntityId,
    pub location: ItemLocation,
    /// Number of units represented by this identified instance. Stack
    /// splitting, merging and conservation rules are specified separately.
    pub quantity: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonalItemType {
    pub equipable: bool,
    pub uniform_affiliation: Option<EntityId>,
}

/// What an item type lets its carrier do (`specs/noyau/capacites-des-objets.md`): a primitive
/// the kernel already applies, with its parameters from the catalogue.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "primitive", rename_all = "snake_case", deny_unknown_fields)]
pub enum ItemCapability {
    /// Hit points removed by each accepted hit of its carrier.
    Shoot { damage: u32 },
    /// Services whose restricted doors its carrier may pass.
    Open { services: Vec<String> },
    /// Its carrier may repair a broken door.
    Repair,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PersonalItemError {
    TypeIdInvalid,
    TypeIdReserved,
    TypeAlreadyDefined,
    UnknownType,
    ItemIdInvalid,
    ItemIdReserved,
    ItemAlreadyExists,
    QuantityZero,
    CapabilityEmpty,
    OwnerUnknown,
    HolderUnknown,
    LimitInvalid,
    LimitsAlreadyDefined,
    OfferInvalid,
    OfferAlreadyDefined,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonalItems {
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        serialize_with = "crate::market::as_pairs"
    )]
    types: BTreeMap<ItemTypeId, PersonalItemType>,
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        serialize_with = "crate::market::as_pairs"
    )]
    instances: BTreeMap<ItemId, PersonalItemInstance>,
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        serialize_with = "crate::market::as_pairs"
    )]
    equipped: BTreeMap<EntityId, Option<ItemId>>,
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        serialize_with = "crate::market::as_pairs"
    )]
    capabilities: BTreeMap<ItemTypeId, Vec<ItemCapability>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    limits: Option<ItemLimits>,
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        serialize_with = "crate::market::as_pairs"
    )]
    offers: BTreeMap<u64, ItemOffer>,
    /// Number of items bought so far: the identity of the next one follows from it.
    #[serde(default, skip_serializing_if = "is_zero")]
    purchases: u64,
}

fn is_zero(value: &u64) -> bool {
    *value == 0
}

/// How many personal items a character carries and a locker holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemLimits {
    pub carried: u32,
    pub locker: u32,
}

/// A personal item sold by the shops of one function of the ports.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemOffer {
    pub item_type: ItemTypeId,
    pub shop: String,
    pub price_credits: u64,
}

/// Namespace of the identities of bought items, distinct from the quest parcels and below
/// 2^53 so that a client reading JSON numbers keeps them exact.
const PURCHASE_ITEM_NAMESPACE: u64 = 1 << 51;

/// Receipt of a personal item bought in a shop of a port.
pub const ITEM_PURCHASED: &str = "station.shop.item.purchased";

impl PersonalItems {
    pub fn is_empty(&self) -> bool {
        self.types.is_empty()
            && self.instances.is_empty()
            && self.limits.is_none()
            && self.offers.is_empty()
    }

    pub fn limits(&self) -> Option<ItemLimits> {
        self.limits
    }

    pub fn offer(&self, offer: u64) -> Option<&ItemOffer> {
        self.offers.get(&offer)
    }

    /// Everything the shops of the ports sell, by increasing identity.
    pub fn offers(&self) -> impl Iterator<Item = (u64, &ItemOffer)> {
        self.offers.iter().map(|(id, offer)| (*id, offer))
    }

    /// Whether one more item fits at this location. Floors have no limit, nor does a world
    /// that defines none.
    pub fn has_room(&self, location: &ItemLocation) -> bool {
        let limit = match (self.limits, location) {
            (Some(limits), ItemLocation::Carried(_)) => limits.carried,
            (Some(limits), ItemLocation::Locker(_)) => limits.locker,
            _ => return true,
        };
        let held = self
            .instances
            .values()
            .filter(|item| item.location == *location)
            .count();
        u64::try_from(held).is_ok_and(|held| held < u64::from(limit))
    }

    /// The identity the next bought item receives.
    pub(crate) fn next_purchase(&self) -> ItemId {
        ItemId(PURCHASE_ITEM_NAMESPACE + self.purchases)
    }

    pub(crate) fn check_limits_definition(
        &self,
        carried: u32,
        locker: u32,
    ) -> Result<(), PersonalItemError> {
        if carried == 0 || locker == 0 {
            return Err(PersonalItemError::LimitInvalid);
        }
        if self.limits.is_some() {
            return Err(PersonalItemError::LimitsAlreadyDefined);
        }
        Ok(())
    }

    pub(crate) fn check_offer_definition(
        &self,
        offer: u64,
        item_type: ItemTypeId,
        shop: &str,
        price_credits: u64,
    ) -> Result<(), PersonalItemError> {
        if !self.types.contains_key(&item_type) {
            return Err(PersonalItemError::UnknownType);
        }
        if self.offers.contains_key(&offer) {
            return Err(PersonalItemError::OfferAlreadyDefined);
        }
        if shop.is_empty() || price_credits == 0 {
            return Err(PersonalItemError::OfferInvalid);
        }
        Ok(())
    }

    #[cfg(test)]
    fn define_type(&mut self, item_type: ItemTypeId) -> Result<(), PersonalItemError> {
        if item_type.0 == 0 {
            return Err(PersonalItemError::TypeIdInvalid);
        }
        if item_type.0 & LEGACY_UNIFORM_TYPE_NAMESPACE != 0 {
            return Err(PersonalItemError::TypeIdReserved);
        }
        if self.types.contains_key(&item_type) {
            return Err(PersonalItemError::TypeAlreadyDefined);
        }
        self.types.insert(item_type, PersonalItemType::default());
        Ok(())
    }

    pub(crate) fn check_instance(
        &self,
        instance: &PersonalItemInstance,
    ) -> Result<(), PersonalItemError> {
        if instance.id.0 == 0 {
            return Err(PersonalItemError::ItemIdInvalid);
        }
        if instance.id.0 & LEGACY_UNIFORM_ITEM_NAMESPACE != 0 {
            return Err(PersonalItemError::ItemIdReserved);
        }
        if self.instances.contains_key(&instance.id) {
            return Err(PersonalItemError::ItemAlreadyExists);
        }
        if !self.types.contains_key(&instance.item_type) {
            return Err(PersonalItemError::UnknownType);
        }
        if instance.quantity == 0 {
            return Err(PersonalItemError::QuantityZero);
        }
        Ok(())
    }

    pub fn type_exists(&self, item_type: ItemTypeId) -> bool {
        self.types.contains_key(&item_type)
    }

    pub fn type_definition(&self, item_type: ItemTypeId) -> Option<PersonalItemType> {
        self.types.get(&item_type).copied()
    }

    pub fn equipped(&self, wearer: EntityId) -> Option<Option<ItemId>> {
        self.equipped.get(&wearer).copied()
    }

    /// Whether an item lies on the floor of `vessel`.
    pub(crate) fn lies_aboard(&self, vessel: EntityId) -> bool {
        self.instances.values().any(|instance| {
            matches!(&instance.location, ItemLocation::Floor { vessel: aboard, .. } if *aboard == vessel)
        })
    }

    pub fn instance(&self, item: ItemId) -> Option<&PersonalItemInstance> {
        self.instances.get(&item)
    }

    pub fn instances(&self) -> impl Iterator<Item = &PersonalItemInstance> {
        self.instances.values()
    }

    fn carried_capabilities(&self, carrier: EntityId) -> impl Iterator<Item = &ItemCapability> {
        self.instances
            .values()
            .filter(move |instance| instance.location == ItemLocation::Carried(carrier))
            .flat_map(|instance| {
                self.capabilities
                    .get(&instance.item_type)
                    .into_iter()
                    .flatten()
            })
    }

    /// Carried items with a capability, and the primitive each capability allows in hand.
    pub fn carried_actions(&self, carrier: EntityId) -> Vec<(ItemId, Vec<&'static str>)> {
        self.instances
            .values()
            .filter(|instance| instance.location == ItemLocation::Carried(carrier))
            .filter_map(|instance| {
                let actions: Vec<&'static str> = self
                    .capabilities
                    .get(&instance.item_type)?
                    .iter()
                    .map(|capability| match capability {
                        ItemCapability::Shoot { .. } => "shoot",
                        ItemCapability::Open { .. } => "open",
                        ItemCapability::Repair => "repair",
                    })
                    .collect();
                (!actions.is_empty()).then_some((instance.id, actions))
            })
            .collect()
    }

    /// Damage of the strongest shooting item carried by `shooter`, if any (rule 3).
    pub fn shot_damage(&self, shooter: EntityId) -> Option<u32> {
        self.carried_capabilities(shooter)
            .filter_map(|capability| match capability {
                ItemCapability::Shoot { damage } => Some(*damage),
                ItemCapability::Open { .. } | ItemCapability::Repair => None,
            })
            .max()
    }

    /// Whether `carrier` carries an item that repairs a broken door.
    pub fn can_repair(&self, carrier: EntityId) -> bool {
        self.carried_capabilities(carrier)
            .any(|capability| *capability == ItemCapability::Repair)
    }

    /// Services whose restricted doors `carrier` may pass, from the items it carries (rule 4).
    pub fn openable_services(&self, carrier: EntityId) -> BTreeSet<String> {
        self.carried_capabilities(carrier)
            .filter_map(|capability| match capability {
                ItemCapability::Open { services } => Some(services.iter().cloned()),
                ItemCapability::Shoot { .. } | ItemCapability::Repair => None,
            })
            .flatten()
            .collect()
    }

    /// Whether `carrier` holds the item in hand.
    pub fn carries(&self, carrier: EntityId, item: ItemId) -> bool {
        self.instances
            .get(&item)
            .is_some_and(|instance| instance.location == ItemLocation::Carried(carrier))
    }

    /// Whether a legacy corpse uniform has been migrated into its taker's inventory.
    pub(crate) fn legacy_uniform_taken(&self, victim: EntityId) -> bool {
        self.instances.contains_key(&initial_uniform_item(victim))
    }

    pub(crate) fn follow(&mut self, fact: &Fact) {
        match fact.payload() {
            FactPayload::PersonalItemTypeDefined {
                item_type,
                equipable,
            } => {
                // Admitted definitions have already passed `check_type_definition`.
                self.types.insert(
                    *item_type,
                    PersonalItemType {
                        equipable: *equipable,
                        uniform_affiliation: None,
                    },
                );
            }
            FactPayload::PersonalItemCapabilityDefined {
                item_type,
                capability,
            } => {
                self.capabilities
                    .entry(*item_type)
                    .or_default()
                    .push(capability.clone());
            }
            FactPayload::PersonalItemLimitsDefined { carried, locker } => {
                self.limits = Some(ItemLimits {
                    carried: *carried,
                    locker: *locker,
                });
            }
            FactPayload::PersonalItemOfferDefined {
                offer,
                item_type,
                shop,
                price_credits,
            } => {
                self.offers.insert(
                    *offer,
                    ItemOffer {
                        item_type: *item_type,
                        shop: shop.clone(),
                        price_credits: *price_credits,
                    },
                );
            }
            FactPayload::PersonalItemTransferred {
                item, owner, to, ..
            } => {
                // `owner` is the owner after the transfer: a gift changes it.
                if let Some(instance) = self.instances.get_mut(item) {
                    instance.location = to.clone();
                    instance.owner = *owner;
                }
            }
            FactPayload::PersonalItemEquipmentChanged {
                wearer, current, ..
            } => {
                if *current == Some(initial_uniform_item(*wearer))
                    && !self.instances.contains_key(&initial_uniform_item(*wearer))
                {
                    // The initial uniform is the absence of an override.
                    self.equipped.remove(wearer);
                } else {
                    self.equipped.insert(*wearer, *current);
                }
            }
            FactPayload::Declared(declared) if declared.fact.name == "character.uniform.taken" => {
                let id = |field: &str| {
                    declared
                        .fields
                        .get(field)
                        .and_then(|value| u64::try_from(*value).ok())
                };
                if let (Some(taker), Some(victim), Some(uniform)) =
                    (id("taker"), id("victim"), id("uniform"))
                {
                    let item_id = initial_uniform_item(EntityId(victim));
                    let item_type = ItemTypeId(LEGACY_UNIFORM_TYPE_NAMESPACE | uniform);
                    self.types.insert(
                        item_type,
                        PersonalItemType {
                            equipable: true,
                            uniform_affiliation: Some(EntityId(uniform)),
                        },
                    );
                    self.instances
                        .entry(item_id)
                        .or_insert(PersonalItemInstance {
                            id: item_id,
                            item_type,
                            owner: EntityId(taker),
                            location: ItemLocation::Carried(EntityId(taker)),
                            quantity: 1,
                        });
                }
            }
            FactPayload::Declared(declared) if declared.fact.name == "character.outfit.changed" => {
                let wearer = declared
                    .fields
                    .get("wearer")
                    .and_then(|value| u64::try_from(*value).ok())
                    .map(EntityId);
                let uniform = declared
                    .fields
                    .get("uniform")
                    .and_then(|value| u64::try_from(*value).ok());
                if let (Some(wearer), Some(uniform)) = (wearer, uniform) {
                    if uniform == 0 {
                        self.equipped.insert(wearer, None);
                    } else {
                        if let Some(item) = self
                            .instances
                            .values()
                            .find(|instance| {
                                instance.owner == wearer
                                    && self.types.get(&instance.item_type).is_some_and(
                                        |definition| {
                                            definition.uniform_affiliation
                                                == Some(EntityId(uniform))
                                        },
                                    )
                                    && instance.location == ItemLocation::Carried(wearer)
                            })
                            .map(|instance| instance.id)
                        {
                            self.equipped.insert(wearer, Some(item));
                        } else {
                            // No carried uniform of that organization: the initial uniform,
                            // represented by the absence of an override.
                            self.equipped.remove(&wearer);
                        }
                    }
                }
            }
            FactPayload::Declared(declared) if declared.fact.name == ITEM_PURCHASED => {
                let id = |field: &str| {
                    declared
                        .fields
                        .get(field)
                        .and_then(|value| u64::try_from(*value).ok())
                };
                if let (Some(item), Some(item_type), Some(character)) =
                    (id("item"), id("item_type"), id("character"))
                {
                    let item = ItemId(item);
                    self.instances.insert(
                        item,
                        PersonalItemInstance {
                            id: item,
                            item_type: ItemTypeId(item_type),
                            owner: EntityId(character),
                            location: ItemLocation::Carried(EntityId(character)),
                            quantity: 1,
                        },
                    );
                    self.purchases += 1;
                }
            }
            FactPayload::Declared(declared) if declared.fact.name == "quest.request.accepted" => {
                // The parcel of an accepted quest (`specs/noyau/quete-du-colis-personnel.md`,
                // QC-R10): owned by the requester, carried by the character.
                let id = |field: &str| {
                    declared
                        .fields
                        .get(field)
                        .and_then(|value| u64::try_from(*value).ok())
                };
                if let (Some(parcel), Some(parcel_type), Some(requester), Some(character)) = (
                    id("parcel"),
                    id("parcel_type"),
                    id("requester"),
                    id("character"),
                ) {
                    let item = ItemId(parcel);
                    self.instances.insert(
                        item,
                        PersonalItemInstance {
                            id: item,
                            item_type: ItemTypeId(parcel_type),
                            owner: EntityId(requester),
                            location: ItemLocation::Carried(EntityId(character)),
                            quantity: 1,
                        },
                    );
                }
            }
            FactPayload::Declared(declared)
                if ["quest.parcel.delivered", "quest.reply.entrusted"]
                    .contains(&declared.fact.name.as_str()) =>
            {
                // The delivery (QC-R12): the parcel, or the item asked for, goes to the
                // recipient; the reward to the character, unless it is a sum. A reply is
                // carried by the character for the recipient who sends it.
                let id = |field: &str| {
                    declared
                        .fields
                        .get(field)
                        .and_then(|value| u64::try_from(*value).ok())
                };
                let (Some(parcel), Some(recipient), Some(character)) =
                    (id("parcel"), id("recipient"), id("character"))
                else {
                    return;
                };
                if let Some(instance) = self.instances.get_mut(&ItemId(parcel)) {
                    instance.owner = EntityId(recipient);
                    instance.location = ItemLocation::Carried(EntityId(recipient));
                }
                let received = (id("reward").zip(id("reward_type")))
                    .map(|(item, kind)| (item, kind, character))
                    .or_else(|| {
                        (id("reply").zip(id("reply_type")))
                            .map(|(item, kind)| (item, kind, recipient))
                    });
                if let Some((item, kind, owner)) = received {
                    let item = ItemId(item);
                    self.instances.insert(
                        item,
                        PersonalItemInstance {
                            id: item,
                            item_type: ItemTypeId(kind),
                            owner: EntityId(owner),
                            location: ItemLocation::Carried(EntityId(character)),
                            quantity: 1,
                        },
                    );
                }
            }
            payload => {
                if let Some(instance) = from_zero_state_payload(payload) {
                    // The zero-state importer checked the complete batch first.
                    self.instances.insert(instance.id, instance);
                }
            }
        }
    }

    pub(crate) fn check_type_definition(
        &self,
        item_type: ItemTypeId,
    ) -> Result<(), PersonalItemError> {
        if item_type.0 == 0 {
            return Err(PersonalItemError::TypeIdInvalid);
        }
        if self.types.contains_key(&item_type) {
            return Err(PersonalItemError::TypeAlreadyDefined);
        }
        Ok(())
    }
}

impl PersonalItems {
    pub(crate) fn check_capability_definition(
        &self,
        item_type: ItemTypeId,
        capability: &ItemCapability,
    ) -> Result<(), PersonalItemError> {
        if !self.types.contains_key(&item_type) {
            return Err(PersonalItemError::UnknownType);
        }
        let empty = match capability {
            ItemCapability::Shoot { damage } => *damage == 0,
            ItemCapability::Open { services } => {
                services.is_empty() || services.iter().any(String::is_empty)
            }
            ItemCapability::Repair => false,
        };
        if empty {
            return Err(PersonalItemError::CapabilityEmpty);
        }
        Ok(())
    }
}

/// High-bit namespace for deterministic instance identities migrated from legacy corpse uniforms.
const LEGACY_UNIFORM_ITEM_NAMESPACE: u64 = 1 << 63;
const LEGACY_UNIFORM_TYPE_NAMESPACE: u64 = 1 << 63;

/// The identity of a character's initial uniform: virtual while the character wears or holds
/// it, an instance once taken from its corpse.
pub fn initial_uniform_item(character: EntityId) -> ItemId {
    ItemId(LEGACY_UNIFORM_ITEM_NAMESPACE | character.0)
}

/// The character whose initial uniform `item` is, if it is one.
pub fn initial_uniform_owner(item: ItemId) -> Option<EntityId> {
    (item.0 & LEGACY_UNIFORM_ITEM_NAMESPACE != 0)
        .then_some(EntityId(item.0 & !LEGACY_UNIFORM_ITEM_NAMESPACE))
}

pub(crate) fn from_zero_state_payload(payload: &FactPayload) -> Option<PersonalItemInstance> {
    match payload {
        FactPayload::PersonalItemInstanceDeclared {
            item,
            item_type,
            owner,
            location,
            quantity,
        } => Some(PersonalItemInstance {
            id: *item,
            item_type: *item_type,
            owner: *owner,
            location: location.clone(),
            quantity: *quantity,
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pi_t01_type_identity_is_separate_from_instance_identity() {
        let mut items = PersonalItems::default();
        let item_type = ItemTypeId(10);
        items.define_type(item_type).expect("type defined");
        let first = PersonalItemInstance {
            id: ItemId(101),
            item_type,
            owner: EntityId(1),
            location: ItemLocation::Carried(EntityId(1)),
            quantity: 1,
        };
        let second = PersonalItemInstance {
            id: ItemId(102),
            ..first.clone()
        };
        assert_eq!(first.item_type, second.item_type);
        assert_ne!(first.id, second.id);
        items.instances.insert(first.id, first);
        items.instances.insert(second.id, second);
        assert_eq!(items.instances().count(), 2);
    }

    #[test]
    fn pi_t02_owner_and_physical_holder_are_independent() {
        let mut items = PersonalItems::default();
        items.define_type(ItemTypeId(10)).expect("type defined");
        let instance = PersonalItemInstance {
            id: ItemId(101),
            item_type: ItemTypeId(10),
            owner: EntityId(1),
            location: ItemLocation::Locker(EntityId(2)),
            quantity: 1,
        };
        items.instances.insert(instance.id, instance);
        let stored = items.instance(ItemId(101)).expect("instance available");
        assert_eq!(stored.owner, EntityId(1));
        assert_eq!(stored.location, ItemLocation::Locker(EntityId(2)));
    }

    #[test]
    fn pi_t03_duplicate_instance_identity_is_rejected_atomically() {
        let mut items = PersonalItems::default();
        items.define_type(ItemTypeId(10)).expect("type defined");
        let instance = PersonalItemInstance {
            id: ItemId(101),
            item_type: ItemTypeId(10),
            owner: EntityId(1),
            location: ItemLocation::Carried(EntityId(1)),
            quantity: 1,
        };
        items.instances.insert(instance.id, instance.clone());
        assert_eq!(
            items.check_instance(&instance),
            Err(PersonalItemError::ItemAlreadyExists)
        );
        assert!(items.instance(ItemId(101)).is_some());
    }
}
