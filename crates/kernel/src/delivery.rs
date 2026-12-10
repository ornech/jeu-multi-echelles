//! Delivery contracts, manifests and station fallback plans.
//! See `specs/noyau/contrats-de-livraison-et-stations-provisoires.md`.

use alloc::{
    collections::{BTreeMap, BTreeSet},
    format,
    vec::Vec,
};
use serde::{Serialize, Serializer, ser::SerializeStruct};

use crate::fact::{EntityId, FactPayload};
use crate::market::{ComponentFact, MarketLine};
use crate::rule::{DeclaredFact, TypeRef};

pub const PROVISIONAL_STATION_PLAN: &str = "provisional_station_base";
pub(crate) const CONTRACT_DECLARED: &str = "delivery.contract.declared";
pub(crate) const CONTRACT_SCHEDULED: &str = "delivery.contract.scheduled";
pub(crate) const CONTRACT_ACCEPTANCE_DUE: &str = "delivery.contract.acceptance.due";
pub(crate) const CONTRACT_NEED_ANTICIPATED: &str = "delivery.contract.need.anticipated";
pub(crate) const CONTRACT_DECIDED: &str = "delivery.contract.decided";
pub(crate) const CONTRACT_PUBLISHED: &str = "delivery.contract.published";
pub(crate) const CONTRACT_CANDIDATE_AVAILABLE: &str = "delivery.contract.candidate.available";
pub(crate) const CONTRACT_PUBLICATION_DEFERRED: &str = "delivery.contract.publication.deferred";
pub(crate) const CONTRACT_ATTRIBUTION_DEFERRED: &str = "delivery.contract.attribution.deferred";
pub(crate) const CONTRACT_ACCEPTED: &str = "delivery.contract.accepted";
pub(crate) const DOCUMENTS_PRESENTED: &str = "delivery.documents.presented";
pub(crate) const INSPECTION_REQUESTED: &str = "delivery.inspection.requested";
const INSPECTION_COMPLETED: &str = "delivery.inspection.completed";
pub(crate) const CARGO_SEIZED: &str = "delivery.cargo.seized";
pub(crate) const CONTRACT_COMPLETED: &str = "delivery.contract.completed";
const CONTRACT_FAILED: &str = "delivery.contract.failed";
pub(crate) const CONTRACT_EXPIRED: &str = "delivery.contract.expired";
const VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeliveryError {
    ContractExists,
    UnknownContract,
    ContractUnavailable,
    InvalidContractQuantity,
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
    /// Every code below, for the clients that must translate them all (A12).
    pub const ALL: [DeliveryError; 19] = [
        Self::ContractExists,
        Self::UnknownContract,
        Self::ContractUnavailable,
        Self::InvalidContractQuantity,
        Self::NotAtOfferStation,
        Self::NotDocked,
        Self::DocumentsIrregular,
        Self::ManifestExists,
        Self::ManifestMissing,
        Self::InspectionNotRequested,
        Self::InspectionAlreadyCompleted,
        Self::WrongDestination,
        Self::ContractNotAccepted,
        Self::QuantityOutsideTolerance,
        Self::InspectionRequired,
        Self::AlreadyCompleted,
        Self::AlreadyFailed,
        Self::AccountMissing,
        Self::Overflow,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::ContractExists => "delivery_contract_exists",
            Self::UnknownContract => "delivery_unknown_contract",
            Self::ContractUnavailable => "delivery_contract_unavailable",
            Self::InvalidContractQuantity => "delivery_invalid_contract_quantity",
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
    Expired,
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
    schedules: BTreeMap<EntityId, ContractSchedule>,
    manifests: BTreeMap<EntityId, Manifest>,
    tolerances: BTreeMap<i64, i64>,
    inspections: BTreeMap<EntityId, InspectionState>,
    next_attempt_at: BTreeMap<EntityId, u64>,
    autonomous_candidates: BTreeMap<EntityId, Vec<AutonomousCandidate>>,
    /// Contracts the autonomous cycle accepted without an intention: they deliver on arrival,
    /// while a contract accepted by an intention waits for its manifest (`specs/noyau/
    /// contrats-de-livraison-et-stations-provisoires.md`, 4.3).
    autonomous: BTreeSet<EntityId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ContractSchedule {
    pub published_at: u64,
    pub acceptance_deadline: u64,
    pub expires_at: u64,
}

/// Existing world entities that may be selected for an autonomous delivery.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Ord, PartialOrd, Serialize)]
pub struct AutonomousCandidate {
    pub character: EntityId,
    pub vessel: EntityId,
    pub container: EntityId,
}

/// Fact-ready result of anticipating a shortage on one market line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct AutonomousContractDraft {
    pub contract: EntityId,
    pub offer_station: EntityId,
    pub destination: EntityId,
    pub good: i64,
    pub quantity: i64,
    pub payment: i64,
    pub schedule: ContractSchedule,
}

#[derive(Clone, Copy, Debug)]
pub struct AutonomousDraftInput<'a> {
    pub contract: EntityId,
    pub offer_station: EntityId,
    pub destination: EntityId,
    pub good: i64,
    pub line: &'a MarketLine,
    /// Freight per kilogram, in thousandths of a credit.
    pub freight_tariff: i64,
    /// The most one carrier can take from what the offer station can spare.
    pub ceiling: i64,
    pub schedule: ContractSchedule,
}

impl Serialize for DeliveryContracts {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_struct("DeliveryContracts", 9)?;
        state.serialize_field("contracts", &self.contracts.iter().collect::<Vec<_>>())?;
        state.serialize_field("schedules", &self.schedules.iter().collect::<Vec<_>>())?;
        state.serialize_field("manifests", &self.manifests.iter().collect::<Vec<_>>())?;
        state.serialize_field("tolerances", &self.tolerances.iter().collect::<Vec<_>>())?;
        state.serialize_field("inspections", &self.inspections.iter().collect::<Vec<_>>())?;
        state.serialize_field(
            "next_attempt_at",
            &self.next_attempt_at.iter().collect::<Vec<_>>(),
        )?;
        state.serialize_field(
            "autonomous_candidates",
            &self.autonomous_candidates.iter().collect::<Vec<_>>(),
        )?;
        state.serialize_field("autonomous", &self.autonomous.iter().collect::<Vec<_>>())?;
        state.end()
    }
}

impl DeliveryContracts {
    /// Whether the autonomous cycle accepted `contract` without an intention: such a contract
    /// delivers on arrival (section 4.3).
    pub(crate) fn is_autonomous(&self, contract: EntityId) -> bool {
        self.autonomous.contains(&contract)
    }

    pub(crate) fn is_declaration(fact: &crate::rule::TypeRef) -> bool {
        (fact.name == CONTRACT_DECLARED || fact.name == CONTRACT_SCHEDULED) && fact.version == 1
    }

    pub(crate) fn is_unused(&self) -> bool {
        self.contracts.is_empty()
            && self.manifests.is_empty()
            && self.tolerances.is_empty()
            && self.schedules.is_empty()
            && self.next_attempt_at.is_empty()
            && self.autonomous_candidates.is_empty()
            && self.autonomous.is_empty()
    }

    pub fn fact_types() -> [TypeRef; 17] {
        [
            CONTRACT_DECLARED,
            CONTRACT_SCHEDULED,
            CONTRACT_ACCEPTANCE_DUE,
            CONTRACT_NEED_ANTICIPATED,
            CONTRACT_DECIDED,
            CONTRACT_PUBLISHED,
            CONTRACT_CANDIDATE_AVAILABLE,
            CONTRACT_PUBLICATION_DEFERRED,
            CONTRACT_ATTRIBUTION_DEFERRED,
            CONTRACT_ACCEPTED,
            DOCUMENTS_PRESENTED,
            INSPECTION_REQUESTED,
            INSPECTION_COMPLETED,
            CARGO_SEIZED,
            CONTRACT_COMPLETED,
            CONTRACT_FAILED,
            CONTRACT_EXPIRED,
        ]
        .map(|name| TypeRef {
            name: name.into(),
            version: VERSION,
        })
    }

    /// Builds one offer from an existing market line, without creating any
    /// entity or mutating the contract state. A caller publishes the returned
    /// declaration and schedule as facts.
    pub fn draft_from_market_line(
        &self,
        input: AutonomousDraftInput<'_>,
    ) -> Result<Option<AutonomousContractDraft>, DeliveryError> {
        let quantity = needed_quantity(input.line).min(input.ceiling);
        if quantity <= 0 {
            return Ok(None);
        }
        if self.contracts.values().any(|item| {
            item.offer_station == input.offer_station
                && item.destination == input.destination
                && item.good == input.good
                && matches!(
                    item.status,
                    ContractStatus::Available | ContractStatus::Accepted
                )
        }) {
            return Err(DeliveryError::ContractUnavailable);
        }
        let payment = input
            .freight_tariff
            .checked_mul(quantity)
            .ok_or(DeliveryError::Overflow)?;
        if input.schedule.acceptance_deadline < input.schedule.published_at
            || input.schedule.expires_at < input.schedule.acceptance_deadline
        {
            return Err(DeliveryError::ContractUnavailable);
        }
        Ok(Some(AutonomousContractDraft {
            contract: input.contract,
            offer_station: input.offer_station,
            destination: input.destination,
            good: input.good,
            quantity,
            payment,
            schedule: input.schedule,
        }))
    }

    /// Deterministic identifier for the next generated offer.
    pub(crate) fn next_generated_id(&self) -> Option<EntityId> {
        self.contracts
            .keys()
            .next_back()
            .and_then(|id| id.0.checked_add(1))
            .map(EntityId)
            .or(Some(EntityId(1)))
    }

    /// The next retry is earlier when more suitable carrier resources exist.
    /// This is deterministic and depends only on the contract window and the
    /// carrier pool already discovered for this contract.
    pub(crate) fn next_attribution_attempt(&self, contract: EntityId, at: u64) -> u64 {
        let Some(item) = self.contracts.get(&contract) else {
            return at;
        };
        let Some(schedule) = self.schedules.get(&contract) else {
            return at;
        };
        let candidates = self
            .autonomous_candidates
            .get(&contract)
            .map_or(1, |items| items.len().max(1)) as u64;
        let window = schedule.expires_at.saturating_sub(schedule.published_at);
        let quantity_factor = item.quantity.saturating_div(10_000).max(1) as u64;
        let delay = window
            .checked_div(candidates.saturating_add(quantity_factor))
            .unwrap_or(1)
            .max(1);
        at.checked_add(delay)
            .filter(|next| *next < schedule.expires_at)
            .unwrap_or(schedule.expires_at)
    }

    /// Takes into account a recorded fact. `deliberate` says whether an intention produced it:
    /// a contract accepted without one comes from the autonomous cycle, and delivers on
    /// arrival, while an intention's contract waits for its manifest (section 4.3).
    pub(crate) fn follow(&mut self, payload: &FactPayload, deliberate: bool) {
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
            CONTRACT_SCHEDULED => {
                if let (
                    Some(contract),
                    Some(published_at),
                    Some(acceptance_deadline),
                    Some(expires_at),
                ) = (
                    field("contract"),
                    field("published_at"),
                    field("acceptance_deadline"),
                    field("expires_at"),
                ) {
                    let _ = self.schedule(
                        EntityId(contract as u64),
                        ContractSchedule {
                            published_at: published_at as u64,
                            acceptance_deadline: acceptance_deadline as u64,
                            expires_at: expires_at as u64,
                        },
                    );
                }
            }
            CONTRACT_CANDIDATE_AVAILABLE => {
                if let (Some(contract), Some(character), Some(ship), Some(container)) = (
                    field("contract"),
                    field("character"),
                    field("ship"),
                    field("container"),
                ) {
                    self.autonomous_candidates
                        .entry(EntityId(contract as u64))
                        .or_default()
                        .push(AutonomousCandidate {
                            character: EntityId(character as u64),
                            vessel: EntityId(ship as u64),
                            container: EntityId(container as u64),
                        });
                    if let Some(candidates) = self
                        .autonomous_candidates
                        .get_mut(&EntityId(contract as u64))
                    {
                        candidates.sort_unstable();
                        candidates.dedup();
                    }
                }
            }
            CONTRACT_ACCEPTANCE_DUE => {
                // The due fact records an attempt. A failed attempt is
                // rescheduled by CONTRACT_ATTRIBUTION_DEFERRED.
            }
            CONTRACT_ATTRIBUTION_DEFERRED => {
                if let (Some(contract), Some(next)) = (field("contract"), field("next_attempt_at"))
                {
                    self.next_attempt_at
                        .insert(EntityId(contract as u64), next as u64);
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
                    self.next_attempt_at.remove(&EntityId(contract as u64));
                    let accepted = self
                        .accept(
                            EntityId(contract as u64),
                            EntityId(character as u64),
                            EntityId(vessel as u64),
                            EntityId(container as u64),
                            item.offer_station,
                            true,
                        )
                        .is_ok();
                    if accepted && !deliberate {
                        self.autonomous.insert(EntityId(contract as u64));
                    }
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
            CONTRACT_EXPIRED => {
                if let Some(contract) = field("contract") {
                    self.next_attempt_at.remove(&EntityId(contract as u64));
                    let _ = self.expire(EntityId(contract as u64));
                }
            }
            _ => {}
        }
    }

    pub(crate) fn is_component_type(fact: &crate::rule::TypeRef) -> bool {
        (fact.name == CONTRACT_ACCEPTANCE_DUE || fact.name == CONTRACT_EXPIRED)
            && fact.version == VERSION
    }

    /// Registers existing transport references for a scheduled contract.
    ///
    /// The references are supplied by the world loader from the existing
    /// Cargo/Flight/Supply state; this method creates no world object.
    pub fn set_autonomous_candidates(
        &mut self,
        contract: EntityId,
        mut candidates: Vec<AutonomousCandidate>,
    ) -> Result<(), DeliveryError> {
        if !self.contracts.contains_key(&contract) {
            return Err(DeliveryError::UnknownContract);
        }
        candidates.sort_unstable();
        candidates.dedup();
        self.autonomous_candidates.insert(contract, candidates);
        Ok(())
    }

    /// Builds the deterministic acceptance fact for a due contract.
    pub(crate) fn autonomous_acceptance(&self, contract: EntityId) -> Option<DeclaredFact> {
        let item = self.contracts.get(&contract)?;
        if item.status != ContractStatus::Available {
            return None;
        }
        let candidate = self
            .autonomous_candidates
            .get(&contract)?
            .iter()
            .copied()
            .find(|candidate| {
                !self.contracts.values().any(|other| {
                    other.status == ContractStatus::Accepted
                        && (other.vessel == Some(candidate.vessel)
                            || other.container == Some(candidate.container))
                })
            })?;
        Some(DeclaredFact {
            fact: TypeRef {
                name: CONTRACT_ACCEPTED.into(),
                version: VERSION,
            },
            fields: [
                ("contract".into(), contract.0 as i64),
                ("character".into(), candidate.character.0 as i64),
                ("ship".into(), candidate.vessel.0 as i64),
                ("container".into(), candidate.container.0 as i64),
            ]
            .into_iter()
            .collect(),
        })
    }

    /// Associates an autonomous publication schedule with an existing contract.
    pub fn schedule(
        &mut self,
        contract: EntityId,
        schedule: ContractSchedule,
    ) -> Result<(), DeliveryError> {
        if schedule.acceptance_deadline < schedule.published_at
            || schedule.expires_at < schedule.acceptance_deadline
            || !self.contracts.contains_key(&contract)
        {
            return Err(DeliveryError::ContractUnavailable);
        }
        self.schedules.insert(contract, schedule);
        Ok(())
    }

    /// The next expiration fact due at or before `tick`.
    pub(crate) fn next_due(&self, tick: u64) -> Option<ComponentFact> {
        let acceptance = self
            .schedules
            .iter()
            .filter(|(contract, schedule)| {
                self.next_attempt_at
                    .get(contract)
                    .copied()
                    .unwrap_or(schedule.acceptance_deadline)
                    < schedule.expires_at
                    && self
                        .next_attempt_at
                        .get(contract)
                        .copied()
                        .unwrap_or(schedule.acceptance_deadline)
                        <= tick
                    && self
                        .contracts
                        .get(contract)
                        .is_some_and(|item| item.status == ContractStatus::Available)
            })
            .map(|(contract, schedule)| {
                (
                    self.next_attempt_at
                        .get(contract)
                        .copied()
                        .unwrap_or(schedule.acceptance_deadline),
                    *contract,
                    true,
                )
            });
        let expiration = self
            .schedules
            .iter()
            .filter(|(contract, schedule)| {
                schedule.expires_at <= tick
                    && self
                        .contracts
                        .get(contract)
                        .is_some_and(|item| item.status == ContractStatus::Available)
            })
            .map(|(contract, schedule)| (schedule.expires_at, *contract, false));
        acceptance
            .chain(expiration)
            .min_by_key(|(at, contract, acceptance)| (*at, !*acceptance, *contract))
            .map(|(at, contract, acceptance)| ComponentFact {
                tick: at,
                cause: format!("contract:{}", contract.0),
                fact: DeclaredFact {
                    fact: TypeRef {
                        name: if acceptance {
                            CONTRACT_ACCEPTANCE_DUE
                        } else {
                            CONTRACT_EXPIRED
                        }
                        .into(),
                        version: VERSION,
                    },
                    fields: [("contract".into(), contract.0 as i64), ("reason".into(), 1)]
                        .into_iter()
                        .collect(),
                },
            })
    }

    pub fn declare_good(&mut self, good: i64, tolerance: i64) -> Result<(), DeliveryError> {
        if good < 0 || tolerance < 0 {
            return Err(DeliveryError::QuantityOutsideTolerance);
        }
        self.tolerances.insert(good, tolerance);
        Ok(())
    }

    pub fn declare(&mut self, contract: DeliveryContract) -> Result<(), DeliveryError> {
        if contract.quantity <= 0 {
            return Err(DeliveryError::InvalidContractQuantity);
        }
        if contract.payment < 0 {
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

    pub(crate) fn accepted_for_vessel(
        &self,
        vessel: EntityId,
    ) -> impl Iterator<Item = &DeliveryContract> {
        self.contracts.values().filter(move |contract| {
            contract.status == ContractStatus::Accepted && contract.vessel == Some(vessel)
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
            .get(&contract)
            .ok_or(DeliveryError::UnknownContract)?;
        if item.offer_station != at_station {
            return Err(DeliveryError::NotAtOfferStation);
        }
        if item.status != ContractStatus::Available {
            return Err(DeliveryError::ContractUnavailable);
        }
        if self.contracts.values().any(|other| {
            other.contract != contract
                && other.status == ContractStatus::Accepted
                && (other.vessel == Some(vessel) || other.container == Some(container))
        }) {
            return Err(DeliveryError::ContractUnavailable);
        }
        let item = self
            .contracts
            .get_mut(&contract)
            .ok_or(DeliveryError::UnknownContract)?;
        item.accepted_by = Some(character);
        item.vessel = Some(vessel);
        item.container = Some(container);
        item.status = ContractStatus::Accepted;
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
        self.contract_mut(contract)?.status = ContractStatus::Completed;
        Ok((character, payment))
    }

    pub fn fail(&mut self, contract: EntityId) -> Result<(), DeliveryError> {
        let item = self.contract_mut(contract)?;
        if matches!(
            item.status,
            ContractStatus::Completed
                | ContractStatus::Failed
                | ContractStatus::Seized
                | ContractStatus::Expired
        ) {
            return Err(DeliveryError::AlreadyFailed);
        }
        item.status = ContractStatus::Failed;
        Ok(())
    }

    pub fn expire(&mut self, contract: EntityId) -> Result<(), DeliveryError> {
        let item = self.contract_mut(contract)?;
        if item.status != ContractStatus::Available {
            return Err(DeliveryError::ContractUnavailable);
        }
        item.status = ContractStatus::Expired;
        Ok(())
    }

    pub fn contract(&self, contract: EntityId) -> Option<&DeliveryContract> {
        self.contracts.get(&contract)
    }
    pub fn schedule_of(&self, contract: EntityId) -> Option<ContractSchedule> {
        self.schedules.get(&contract).copied()
    }
    pub fn manifest(&self, contract: EntityId) -> Option<&Manifest> {
        self.manifests.get(&contract)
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

/// What a destination line lacks to cover its reference demand over its coverage, once its
/// stock and production are counted: zero when nothing is lacking.
pub(crate) fn needed_quantity(line: &MarketLine) -> i64 {
    let projected_stock = line.stock.saturating_add(line.production);
    let target_stock = line.reference_demand.saturating_mul(line.coverage.max(1));
    target_stock.saturating_sub(projected_stock).max(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Market;
    use crate::rule::{DeclaredFact, TypeRef};
    use alloc::collections::BTreeMap;
    use alloc::vec;
    const CHARACTER: EntityId = EntityId(1);
    const VESSEL: EntityId = EntityId(2);
    const CONTAINER: EntityId = EntityId(3);
    const CONTRACT: EntityId = EntityId(4);
    const OFFER: EntityId = EntityId(5);
    const DESTINATION: EntityId = EntityId(6);

    fn world() -> DeliveryContracts {
        let mut world = DeliveryContracts::default();
        world.declare_good(10, 2).unwrap();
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
    fn a_contract_quantity_must_be_strictly_positive() {
        let mut world = DeliveryContracts::default();
        let result = world.declare(DeliveryContract {
            contract: CONTRACT,
            offer_station: OFFER,
            destination: DESTINATION,
            good: 10,
            quantity: 0,
            payment: 500,
            accepted_by: None,
            vessel: None,
            container: None,
            status: ContractStatus::Available,
        });
        assert_eq!(result, Err(DeliveryError::InvalidContractQuantity));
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
    fn an_accepted_vessel_or_container_cannot_be_reserved_again() {
        let mut world = world();
        let second = EntityId(10);
        world
            .declare(DeliveryContract {
                contract: second,
                offer_station: OFFER,
                destination: DESTINATION,
                good: 10,
                quantity: 50,
                payment: 200,
                accepted_by: None,
                vessel: None,
                container: None,
                status: ContractStatus::Available,
            })
            .unwrap();
        assert_eq!(
            world.accept(second, EntityId(7), VESSEL, EntityId(11), OFFER, true),
            Err(DeliveryError::ContractUnavailable)
        );
        assert_eq!(
            world.accept(second, EntityId(7), EntityId(12), CONTAINER, OFFER, true),
            Err(DeliveryError::ContractUnavailable)
        );
    }

    #[test]
    fn regular_documents_pay_without_automatic_inspection() {
        let mut world = world();
        assert!(world.record_manifest(manifest(100, 10)).unwrap());
        assert_eq!(world.complete(CONTRACT, DESTINATION), Ok((CHARACTER, 500)));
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
    }

    #[test]
    fn an_unattributed_scheduled_contract_expires_once() {
        let mut world = DeliveryContracts::default();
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
            .schedule(
                CONTRACT,
                ContractSchedule {
                    published_at: 4,
                    acceptance_deadline: 8,
                    expires_at: 12,
                },
            )
            .unwrap();
        let due = world.next_due(12).unwrap();
        assert_eq!(due.tick, 8);
        assert_eq!(due.fact.fact.name, CONTRACT_ACCEPTANCE_DUE);
        world.next_attempt_at.insert(CONTRACT, 100);
        let due = world.next_due(12).unwrap();
        assert_eq!(due.tick, 12);
        assert_eq!(due.fact.fact.name, CONTRACT_EXPIRED);
        world.expire(CONTRACT).unwrap();
        assert!(world.next_due(12).is_none());
        assert_eq!(
            world.contract(CONTRACT).map(|contract| contract.status),
            Some(ContractStatus::Expired)
        );
    }

    #[test]
    fn autonomous_attribution_is_sorted_and_skips_active_resources() {
        let mut world = world();
        let second = EntityId(10);
        world
            .declare(DeliveryContract {
                contract: second,
                offer_station: OFFER,
                destination: DESTINATION,
                good: 10,
                quantity: 50,
                payment: 200,
                accepted_by: None,
                vessel: None,
                container: None,
                status: ContractStatus::Available,
            })
            .unwrap();
        world
            .set_autonomous_candidates(
                second,
                vec![
                    AutonomousCandidate {
                        character: EntityId(9),
                        vessel: EntityId(12),
                        container: EntityId(13),
                    },
                    AutonomousCandidate {
                        character: EntityId(8),
                        vessel: VESSEL,
                        container: EntityId(14),
                    },
                    AutonomousCandidate {
                        character: EntityId(7),
                        vessel: EntityId(11),
                        container: EntityId(15),
                    },
                ],
            )
            .unwrap();
        let fact = world.autonomous_acceptance(second).unwrap();
        assert_eq!(fact.fields.get("character"), Some(&7));
        assert_eq!(fact.fields.get("ship"), Some(&11));
        assert_eq!(fact.fields.get("container"), Some(&15));
    }

    #[test]
    fn autonomous_draft_pays_quantity_times_freight_tariff() {
        let world = DeliveryContracts::default();
        let line = Market::test_line(20, 7, 50);
        let draft = world
            .draft_from_market_line(AutonomousDraftInput {
                contract: EntityId(20),
                offer_station: OFFER,
                destination: DESTINATION,
                good: 10,
                line: &line,
                freight_tariff: 9,
                ceiling: 100,
                schedule: ContractSchedule {
                    published_at: 1,
                    acceptance_deadline: 2,
                    expires_at: 3,
                },
            })
            .unwrap()
            .unwrap();
        assert_eq!(draft.quantity, 30);
        assert_eq!(draft.payment, 270);
        assert!(world.contract(EntityId(20)).is_none());
    }

    #[test]
    fn autonomous_draft_takes_no_more_than_one_carrier_can_take() {
        let world = DeliveryContracts::default();
        let line = Market::test_line(20, 7, 50);
        let draft = world
            .draft_from_market_line(AutonomousDraftInput {
                contract: EntityId(20),
                offer_station: OFFER,
                destination: DESTINATION,
                good: 10,
                line: &line,
                freight_tariff: 9,
                ceiling: 12,
                schedule: ContractSchedule {
                    published_at: 1,
                    acceptance_deadline: 2,
                    expires_at: 3,
                },
            })
            .unwrap()
            .unwrap();
        assert_eq!(draft.quantity, 12);
        assert_eq!(draft.payment, 108);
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

    fn follow(world: &mut DeliveryContracts, payload: &FactPayload) {
        world.follow(payload, true);
    }

    #[test]
    fn facts_rebuild_the_delivery_state_in_order() {
        let mut world = DeliveryContracts::default();
        world.declare_good(10, 2).unwrap();
        follow(
            &mut world,
            &declared(
                CONTRACT_DECLARED,
                &[
                    ("contract", 4),
                    ("offer_station", 5),
                    ("destination", 6),
                    ("good", 10),
                    ("quantity", 100),
                    ("payment", 500),
                ],
            ),
        );
        follow(
            &mut world,
            &declared(
                CONTRACT_ACCEPTED,
                &[
                    ("contract", 4),
                    ("character", 1),
                    ("ship", 2),
                    ("container", 3),
                ],
            ),
        );
        follow(
            &mut world,
            &declared(
                DOCUMENTS_PRESENTED,
                &[
                    ("contract", 4),
                    ("destination", 6),
                    ("good", 10),
                    ("quantity", 101),
                    ("container", 3),
                ],
            ),
        );
        follow(
            &mut world,
            &declared(
                INSPECTION_COMPLETED,
                &[("contract", 4), ("good", 10), ("quantity", 104)],
            ),
        );
        follow(&mut world, &declared(CARGO_SEIZED, &[("contract", 4)]));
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
        follow(
            &mut world,
            &declared(
                CONTRACT_DECLARED,
                &[
                    ("contract", 4),
                    ("offer_station", 5),
                    ("destination", 6),
                    ("good", 10),
                    ("quantity", 100),
                    ("payment", 500),
                ],
            ),
        );
        follow(
            &mut world,
            &declared(
                CONTRACT_ACCEPTED,
                &[
                    ("contract", 4),
                    ("character", 1),
                    ("ship", 2),
                    ("container", 3),
                ],
            ),
        );
        follow(
            &mut world,
            &declared(CONTRACT_COMPLETED, &[("contract", 4), ("destination", 6)]),
        );
        assert_eq!(
            world.contract(CONTRACT).map(|contract| contract.status),
            Some(ContractStatus::Completed)
        );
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
    }
}
