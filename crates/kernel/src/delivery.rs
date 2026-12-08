//! Delivery contracts, manifests and station fallback plans.
//! See `specs/noyau/contrats-de-livraison-et-stations-provisoires.md`.

use alloc::{collections::BTreeMap, vec::Vec};
use serde::{Serialize, Serializer, ser::SerializeStruct};

use crate::fact::{EntityId, FactPayload};
use crate::rule::TypeRef;

pub const PROVISIONAL_STATION_PLAN: &str = "provisional_station_base";
pub(crate) const CONTRACT_DECLARED: &str = "delivery.contract.declared";
pub(crate) const CONTRACT_ACCEPTED: &str = "delivery.contract.accepted";
pub(crate) const DOCUMENTS_PRESENTED: &str = "delivery.documents.presented";
pub(crate) const INSPECTION_REQUESTED: &str = "delivery.inspection.requested";
const INSPECTION_COMPLETED: &str = "delivery.inspection.completed";
pub(crate) const CARGO_SEIZED: &str = "delivery.cargo.seized";
pub(crate) const CONTRACT_COMPLETED: &str = "delivery.contract.completed";
const CONTRACT_FAILED: &str = "delivery.contract.failed";
const VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeliveryError {
    ContractExists,
    UnknownContract,
    ContractUnavailable,
    NotAtOfferStation,
    NotDocked,
    DocumentsIrregular,
    ManifestExists,
    ManifestMissing,
    InspectionNotRequested,
    InspectionAlreadyCompleted,
    WrongDestination,
    ContractNotAccepted,
    QuantityOutsideTolerance,
    InspectionRequired,
    AlreadyCompleted,
    AlreadyFailed,
    AccountMissing,
    Overflow,
}

impl DeliveryError {
    pub fn code(self) -> &'static str {
        match self {
            Self::ContractExists => "delivery_contract_exists",
            Self::UnknownContract => "delivery_unknown_contract",
            Self::ContractUnavailable => "delivery_contract_unavailable",
            Self::NotAtOfferStation => "delivery_not_at_offer_station",
            Self::NotDocked => "delivery_not_docked",
            Self::DocumentsIrregular => "delivery_documents_irregular",
            Self::ManifestExists => "delivery_manifest_exists",
            Self::ManifestMissing => "delivery_manifest_missing",
            Self::InspectionNotRequested => "delivery_inspection_not_requested",
            Self::InspectionAlreadyCompleted => "delivery_inspection_already_completed",
            Self::WrongDestination => "delivery_wrong_destination",
            Self::ContractNotAccepted => "delivery_contract_not_accepted",
            Self::QuantityOutsideTolerance => "delivery_quantity_outside_tolerance",
            Self::InspectionRequired => "delivery_inspection_required",
            Self::AlreadyCompleted => "delivery_already_completed",
            Self::AlreadyFailed => "delivery_already_failed",
            Self::AccountMissing => "delivery_account_missing",
            Self::Overflow => "depassement",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct GoodTolerance {
    pub good: i64,
    pub tolerance: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DeliveryContract {
    pub contract: EntityId,
    pub offer_station: EntityId,
    pub destination: EntityId,
    pub good: i64,
    pub quantity: i64,
    pub payment: i64,
    pub accepted_by: Option<EntityId>,
    pub vessel: Option<EntityId>,
    pub container: Option<EntityId>,
    pub status: ContractStatus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum ContractStatus {
    Available,
    Accepted,
    Completed,
    Failed,
    Seized,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Manifest {
    pub contract: EntityId,
    pub destination: EntityId,
    pub good: i64,
    pub quantity: i64,
    pub container: EntityId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum InspectionResult {
    Conforming,
    QuantityOutsideTolerance,
    GoodMismatch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum InspectionState {
    NotRequested,
    Requested,
    Completed(InspectionResult),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct StationPlan {
    pub plan: &'static str,
    pub police_control: bool,
    pub street: bool,
    pub delivery_shop: bool,
}

impl StationPlan {
    pub const fn provisional() -> Self {
        Self {
            plan: PROVISIONAL_STATION_PLAN,
            police_control: true,
            street: true,
            delivery_shop: true,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeliveryContracts {
    contracts: BTreeMap<EntityId, DeliveryContract>,
    manifests: BTreeMap<EntityId, Manifest>,
    tolerances: BTreeMap<i64, i64>,
    inspections: BTreeMap<EntityId, InspectionState>,
    personal_balances: BTreeMap<EntityId, i64>,
}

impl Serialize for DeliveryContracts {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_struct("DeliveryContracts", 5)?;
        state.serialize_field("contracts", &self.contracts.iter().collect::<Vec<_>>())?;
        state.serialize_field("manifests", &self.manifests.iter().collect::<Vec<_>>())?;
        state.serialize_field("tolerances", &self.tolerances.iter().collect::<Vec<_>>())?;
        state.serialize_field("inspections", &self.inspections.iter().collect::<Vec<_>>())?;
        state.serialize_field(
            "personal_balances",
            &self.personal_balances.iter().collect::<Vec<_>>(),
        )?;
        state.end()
    }
}

impl DeliveryContracts {
    pub(crate) fn is_declaration(fact: &crate::rule::TypeRef) -> bool {
        fact.name == CONTRACT_DECLARED && fact.version == 1
    }

    pub(crate) fn is_unused(&self) -> bool {
        self.contracts.is_empty()
            && self.manifests.is_empty()
            && self.tolerances.is_empty()
            && self.personal_balances.is_empty()
    }

    pub fn fact_types() -> [TypeRef; 8] {
        [
            CONTRACT_DECLARED,
            CONTRACT_ACCEPTED,
            DOCUMENTS_PRESENTED,
            INSPECTION_REQUESTED,
            INSPECTION_COMPLETED,
            CARGO_SEIZED,
            CONTRACT_COMPLETED,
            CONTRACT_FAILED,
        ]
        .map(|name| TypeRef {
            name: name.into(),
            version: VERSION,
        })
    }

    pub(crate) fn follow(&mut self, payload: &FactPayload) {
        let FactPayload::Declared(fact) = payload else {
            return;
        };
        let field = |name: &str| fact.fields.get(name).copied();
        match fact.fact.name.as_str() {
            CONTRACT_DECLARED => {
                if let (
                    Some(contract),
                    Some(offer_station),
                    Some(destination),
                    Some(good),
                    Some(quantity),
                    Some(payment),
                ) = (
                    field("contract"),
                    field("offer_station"),
                    field("destination"),
                    field("good"),
                    field("quantity"),
                    field("payment"),
                ) {
                    let _ = self.declare(DeliveryContract {
                        contract: EntityId(contract as u64),
                        offer_station: EntityId(offer_station as u64),
                        destination: EntityId(destination as u64),
                        good,
                        quantity,
                        payment,
                        accepted_by: None,
                        vessel: None,
                        container: None,
                        status: ContractStatus::Available,
                    });
                }
            }
            CONTRACT_ACCEPTED => {
                if let (Some(contract), Some(character), Some(vessel), Some(container)) = (
                    field("contract"),
                    field("character"),
                    field("ship"),
                    field("container"),
                ) && let Some(item) = self.contracts.get(&EntityId(contract as u64)).copied()
                {
                    let _ = self.accept(
                        EntityId(contract as u64),
                        EntityId(character as u64),
                        EntityId(vessel as u64),
                        EntityId(container as u64),
                        item.offer_station,
                        true,
                    );
                }
            }
            DOCUMENTS_PRESENTED => {
                if let (
                    Some(contract),
                    Some(destination),
                    Some(good),
                    Some(quantity),
                    Some(container),
                ) = (
                    field("contract"),
                    field("destination"),
                    field("good"),
                    field("quantity"),
                    field("container"),
                ) {
                    let _ = self.record_manifest(Manifest {
                        contract: EntityId(contract as u64),
                        destination: EntityId(destination as u64),
                        good,
                        quantity,
                        container: EntityId(container as u64),
                    });
                }
            }
            INSPECTION_REQUESTED => {
                if let Some(contract) = field("contract") {
                    let _ = self.request_inspection(EntityId(contract as u64));
                }
            }
            INSPECTION_COMPLETED => {
                if let (Some(contract), Some(good), Some(quantity)) =
                    (field("contract"), field("good"), field("quantity"))
                {
                    let _ = self.complete_inspection(EntityId(contract as u64), good, quantity);
                }
            }
            CARGO_SEIZED => {
                if let Some(contract) = field("contract") {
                    let _ = self.seize(EntityId(contract as u64));
                }
            }
            CONTRACT_COMPLETED => {
                if let (Some(contract), Some(destination)) =
                    (field("contract"), field("destination"))
                {
                    let _ = self.complete(EntityId(contract as u64), EntityId(destination as u64));
                }
            }
            CONTRACT_FAILED => {
                if let Some(contract) = field("contract") {
                    let _ = self.fail(EntityId(contract as u64));
                }
            }
            _ => {}
        }
    }

    pub fn declare_good(&mut self, good: i64, tolerance: i64) -> Result<(), DeliveryError> {
        if good < 0 || tolerance < 0 {
            return Err(DeliveryError::QuantityOutsideTolerance);
        }
        self.tolerances.insert(good, tolerance);
        Ok(())
    }

    pub fn open_personal_account(
        &mut self,
        character: EntityId,
        balance: i64,
    ) -> Result<(), DeliveryError> {
        if balance < 0 || self.personal_balances.insert(character, balance).is_some() {
            return Err(DeliveryError::AccountMissing);
        }
        Ok(())
    }

    pub fn declare(&mut self, contract: DeliveryContract) -> Result<(), DeliveryError> {
        if contract.quantity < 0 || contract.payment < 0 {
            return Err(DeliveryError::ContractUnavailable);
        }
        if self.contracts.insert(contract.contract, contract).is_some() {
            return Err(DeliveryError::ContractExists);
        }
        self.inspections
            .insert(contract.contract, InspectionState::NotRequested);
        Ok(())
    }

    pub fn local_contracts(&self, station: EntityId) -> impl Iterator<Item = &DeliveryContract> {
        self.contracts
            .values()
            .filter(move |contract| contract.offer_station == station)
    }

    pub fn visible_to(
        &self,
        character: EntityId,
        station: EntityId,
    ) -> impl Iterator<Item = &DeliveryContract> {
        self.contracts.values().filter(move |contract| {
            contract.offer_station == station || contract.accepted_by == Some(character)
        })
    }

    pub fn accept(
        &mut self,
        contract: EntityId,
        character: EntityId,
        vessel: EntityId,
        container: EntityId,
        at_station: EntityId,
        docked: bool,
    ) -> Result<(), DeliveryError> {
        if !docked {
            return Err(DeliveryError::NotDocked);
        }
        let item = self
            .contracts
            .get_mut(&contract)
            .ok_or(DeliveryError::UnknownContract)?;
        if item.offer_station != at_station {
            return Err(DeliveryError::NotAtOfferStation);
        }
        if item.status != ContractStatus::Available {
            return Err(DeliveryError::ContractUnavailable);
        }
        item.accepted_by = Some(character);
        item.vessel = Some(vessel);
        item.container = Some(container);
        item.status = ContractStatus::Accepted;
        self.personal_balances.entry(character).or_insert(0);
        Ok(())
    }

    fn document_matches(contract: &DeliveryContract, manifest: Manifest) -> bool {
        contract.destination == manifest.destination
            && contract.good == manifest.good
            && contract.quantity == manifest.quantity
            && contract.container == Some(manifest.container)
    }

    /// Records the presented papers. False means that the police must require a physical
    /// inspection; irregular papers remain recorded for that inspection.
    pub fn record_manifest(&mut self, manifest: Manifest) -> Result<bool, DeliveryError> {
        let contract = self
            .contracts
            .get(&manifest.contract)
            .ok_or(DeliveryError::UnknownContract)?;
        if contract.status != ContractStatus::Accepted {
            return Err(DeliveryError::ContractNotAccepted);
        }
        let regular = Self::document_matches(contract, manifest);
        if self.manifests.insert(manifest.contract, manifest).is_some() {
            return Err(DeliveryError::ManifestExists);
        }
        if !regular {
            self.inspections
                .insert(manifest.contract, InspectionState::Requested);
        }
        Ok(regular)
    }

    pub fn request_inspection(&mut self, contract: EntityId) -> Result<(), DeliveryError> {
        let state = self
            .inspections
            .get_mut(&contract)
            .ok_or(DeliveryError::UnknownContract)?;
        if matches!(state, InspectionState::Completed(_)) {
            return Err(DeliveryError::InspectionAlreadyCompleted);
        }
        *state = InspectionState::Requested;
        Ok(())
    }

    pub fn complete_inspection(
        &mut self,
        contract: EntityId,
        actual_good: i64,
        actual_quantity: i64,
    ) -> Result<InspectionResult, DeliveryError> {
        if self.inspections.get(&contract) != Some(&InspectionState::Requested) {
            return Err(DeliveryError::InspectionNotRequested);
        }
        let manifest = *self
            .manifests
            .get(&contract)
            .ok_or(DeliveryError::ManifestMissing)?;
        let tolerance = *self
            .tolerances
            .get(&manifest.good)
            .ok_or(DeliveryError::QuantityOutsideTolerance)?;
        let result = if actual_good != manifest.good {
            InspectionResult::GoodMismatch
        } else if (actual_quantity - manifest.quantity).abs() > tolerance {
            InspectionResult::QuantityOutsideTolerance
        } else {
            InspectionResult::Conforming
        };
        self.inspections
            .insert(contract, InspectionState::Completed(result));
        Ok(result)
    }

    pub fn seize(&mut self, contract: EntityId) -> Result<(), DeliveryError> {
        let result = self
            .inspections
            .get(&contract)
            .ok_or(DeliveryError::UnknownContract)?;
        if !matches!(
            result,
            InspectionState::Completed(
                InspectionResult::QuantityOutsideTolerance | InspectionResult::GoodMismatch
            )
        ) {
            return Err(DeliveryError::InspectionNotRequested);
        }
        self.contract_mut(contract)?.status = ContractStatus::Seized;
        Ok(())
    }

    pub fn complete(
        &mut self,
        contract: EntityId,
        destination: EntityId,
    ) -> Result<(EntityId, i64), DeliveryError> {
        let item = self
            .contracts
            .get(&contract)
            .ok_or(DeliveryError::UnknownContract)?;
        if item.destination != destination {
            return Err(DeliveryError::WrongDestination);
        }
        if item.status != ContractStatus::Accepted {
            return Err(DeliveryError::ContractNotAccepted);
        }
        if !matches!(
            self.inspections.get(&contract),
            Some(
                InspectionState::NotRequested
                    | InspectionState::Completed(InspectionResult::Conforming)
            )
        ) {
            return Err(DeliveryError::InspectionRequired);
        }
        let character = item.accepted_by.ok_or(DeliveryError::ContractNotAccepted)?;
        let payment = item.payment;
        let balance = self
            .personal_balances
            .get_mut(&character)
            .ok_or(DeliveryError::AccountMissing)?;
        *balance = balance
            .checked_add(payment)
            .ok_or(DeliveryError::Overflow)?;
        self.contract_mut(contract)?.status = ContractStatus::Completed;
        Ok((character, payment))
    }

    pub fn fail(&mut self, contract: EntityId) -> Result<(), DeliveryError> {
        let item = self.contract_mut(contract)?;
        if matches!(
            item.status,
            ContractStatus::Completed | ContractStatus::Failed | ContractStatus::Seized
        ) {
            return Err(DeliveryError::AlreadyFailed);
        }
        item.status = ContractStatus::Failed;
        Ok(())
    }

    pub fn contract(&self, contract: EntityId) -> Option<&DeliveryContract> {
        self.contracts.get(&contract)
    }
    pub fn manifest(&self, contract: EntityId) -> Option<&Manifest> {
        self.manifests.get(&contract)
    }
    pub fn personal_balance(&self, character: EntityId) -> Option<i64> {
        self.personal_balances.get(&character).copied()
    }
    pub fn inspection(&self, contract: EntityId) -> Option<InspectionState> {
        self.inspections.get(&contract).copied()
    }

    fn contract_mut(&mut self, contract: EntityId) -> Result<&mut DeliveryContract, DeliveryError> {
        self.contracts
            .get_mut(&contract)
            .ok_or(DeliveryError::UnknownContract)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::{DeclaredFact, TypeRef};
    use alloc::collections::BTreeMap;
    const CHARACTER: EntityId = EntityId(1);
    const VESSEL: EntityId = EntityId(2);
    const CONTAINER: EntityId = EntityId(3);
    const CONTRACT: EntityId = EntityId(4);
    const OFFER: EntityId = EntityId(5);
    const DESTINATION: EntityId = EntityId(6);

    fn world() -> DeliveryContracts {
        let mut world = DeliveryContracts::default();
        world.declare_good(10, 2).unwrap();
        world.open_personal_account(CHARACTER, 0).unwrap();
        world
            .declare(DeliveryContract {
                contract: CONTRACT,
                offer_station: OFFER,
                destination: DESTINATION,
                good: 10,
                quantity: 100,
                payment: 500,
                accepted_by: None,
                vessel: None,
                container: None,
                status: ContractStatus::Available,
            })
            .unwrap();
        world
            .accept(CONTRACT, CHARACTER, VESSEL, CONTAINER, OFFER, true)
            .unwrap();
        world
    }

    fn manifest(quantity: i64, good: i64) -> Manifest {
        Manifest {
            contract: CONTRACT,
            destination: DESTINATION,
            good,
            quantity,
            container: CONTAINER,
        }
    }

    #[test]
    fn provisional_plan_has_required_sections() {
        let plan = StationPlan::provisional();
        assert_eq!(plan.plan, PROVISIONAL_STATION_PLAN);
        assert!(plan.police_control && plan.street && plan.delivery_shop);
    }

    #[test]
    fn local_contracts_are_filtered_by_offer_station() {
        let world = world();
        assert_eq!(world.local_contracts(OFFER).count(), 1);
        assert_eq!(world.local_contracts(DESTINATION).count(), 0);
    }

    #[test]
    fn acceptance_associates_the_contract_with_one_character_vessel_and_container() {
        let world = world();
        let contract = world.contract(CONTRACT).unwrap();
        assert_eq!(contract.accepted_by, Some(CHARACTER));
        assert_eq!(contract.vessel, Some(VESSEL));
        assert_eq!(contract.container, Some(CONTAINER));
        assert_eq!(contract.status, ContractStatus::Accepted);
    }

    #[test]
    fn an_accepted_contract_cannot_be_accepted_again() {
        let mut world = world();
        assert_eq!(
            world.accept(CONTRACT, EntityId(7), EntityId(8), EntityId(9), OFFER, true),
            Err(DeliveryError::ContractUnavailable)
        );
    }

    #[test]
    fn regular_documents_pay_without_automatic_inspection() {
        let mut world = world();
        assert!(world.record_manifest(manifest(100, 10)).unwrap());
        assert_eq!(world.complete(CONTRACT, DESTINATION), Ok((CHARACTER, 500)));
        assert_eq!(world.personal_balance(CHARACTER), Some(500));
    }

    #[test]
    fn irregular_documents_are_recorded_and_require_inspection() {
        let mut world = world();
        assert!(!world.record_manifest(manifest(101, 10)).unwrap());
        assert_eq!(
            world.complete(CONTRACT, DESTINATION),
            Err(DeliveryError::InspectionRequired)
        );
        world.request_inspection(CONTRACT).unwrap();
        assert_eq!(
            world.complete_inspection(CONTRACT, 10, 101),
            Ok(InspectionResult::Conforming)
        );
    }

    #[test]
    fn inspection_accepts_quantity_inside_tolerance() {
        let mut world = world();
        assert!(world.record_manifest(manifest(100, 10)).unwrap());
        world.request_inspection(CONTRACT).unwrap();
        assert_eq!(
            world.complete_inspection(CONTRACT, 10, 102),
            Ok(InspectionResult::Conforming)
        );
        assert_eq!(
            world.seize(CONTRACT),
            Err(DeliveryError::InspectionNotRequested)
        );
    }

    #[test]
    fn quantity_outside_tolerance_is_not_conforming() {
        let mut world = world();
        world.record_manifest(manifest(100, 10)).unwrap();
        world.request_inspection(CONTRACT).unwrap();
        assert_eq!(
            world.complete_inspection(CONTRACT, 10, 103),
            Ok(InspectionResult::QuantityOutsideTolerance)
        );
        assert_eq!(world.seize(CONTRACT), Ok(()));
    }

    #[test]
    fn failed_contract_does_not_pay() {
        let mut world = world();
        world.fail(CONTRACT).unwrap();
        assert_eq!(
            world.contract(CONTRACT).map(|contract| contract.status),
            Some(ContractStatus::Failed)
        );
        assert_eq!(world.personal_balance(CHARACTER), Some(0));
    }

    fn declared(name: &str, fields: &[(&str, i64)]) -> FactPayload {
        FactPayload::Declared(DeclaredFact {
            fact: TypeRef {
                name: name.into(),
                version: 1,
            },
            fields: fields
                .iter()
                .map(|(name, value)| ((*name).into(), *value))
                .collect::<BTreeMap<_, _>>(),
        })
    }

    #[test]
    fn facts_rebuild_the_delivery_state_in_order() {
        let mut world = DeliveryContracts::default();
        world.declare_good(10, 2).unwrap();
        world.open_personal_account(CHARACTER, 0).unwrap();
        world.follow(&declared(
            CONTRACT_DECLARED,
            &[
                ("contract", 4),
                ("offer_station", 5),
                ("destination", 6),
                ("good", 10),
                ("quantity", 100),
                ("payment", 500),
            ],
        ));
        world.follow(&declared(
            CONTRACT_ACCEPTED,
            &[
                ("contract", 4),
                ("character", 1),
                ("ship", 2),
                ("container", 3),
            ],
        ));
        world.follow(&declared(
            DOCUMENTS_PRESENTED,
            &[
                ("contract", 4),
                ("destination", 6),
                ("good", 10),
                ("quantity", 101),
                ("container", 3),
            ],
        ));
        world.follow(&declared(
            INSPECTION_COMPLETED,
            &[("contract", 4), ("good", 10), ("quantity", 104)],
        ));
        world.follow(&declared(CARGO_SEIZED, &[("contract", 4)]));
        assert_eq!(
            world.contract(CONTRACT).map(|contract| contract.status),
            Some(ContractStatus::Seized)
        );
        assert_eq!(
            world.inspection(CONTRACT),
            Some(InspectionState::Completed(
                InspectionResult::QuantityOutsideTolerance
            ))
        );
    }

    #[test]
    fn replaying_a_completed_contract_rebuilds_its_fixed_payment() {
        let mut world = DeliveryContracts::default();
        world.declare_good(10, 2).unwrap();
        world.open_personal_account(CHARACTER, 0).unwrap();
        world.follow(&declared(
            CONTRACT_DECLARED,
            &[
                ("contract", 4),
                ("offer_station", 5),
                ("destination", 6),
                ("good", 10),
                ("quantity", 100),
                ("payment", 500),
            ],
        ));
        world.follow(&declared(
            CONTRACT_ACCEPTED,
            &[
                ("contract", 4),
                ("character", 1),
                ("ship", 2),
                ("container", 3),
            ],
        ));
        world.follow(&declared(
            CONTRACT_COMPLETED,
            &[("contract", 4), ("destination", 6)],
        ));
        assert_eq!(
            world.contract(CONTRACT).map(|contract| contract.status),
            Some(ContractStatus::Completed)
        );
        assert_eq!(world.personal_balance(CHARACTER), Some(500));
    }

    #[test]
    fn different_good_is_seizable() {
        let mut world = world();
        assert!(world.record_manifest(manifest(100, 10)).unwrap());
        world.request_inspection(CONTRACT).unwrap();
        assert_eq!(
            world.complete_inspection(CONTRACT, 11, 100),
            Ok(InspectionResult::GoodMismatch)
        );
        world.seize(CONTRACT).unwrap();
        assert_eq!(
            world.contract(CONTRACT).map(|contract| contract.status),
            Some(ContractStatus::Seized)
        );
        assert_eq!(world.personal_balance(CHARACTER), Some(0));
    }
}
