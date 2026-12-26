//! Delivery contracts, manifests and station fallback plans.
//! See `specs/noyau/contrats-de-livraison-et-stations-provisoires.md`.

use alloc::vec;
use alloc::{
    collections::{BTreeMap, BTreeSet},
    format,
    vec::Vec,
};
use serde::{Serialize, Serializer, ser::SerializeStruct};

use crate::commerce::Commerce;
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
pub(crate) const CONTRACT_FAILED: &str = "delivery.contract.failed";
pub(crate) const CONTRACT_EXPIRED: &str = "delivery.contract.expired";
pub(crate) const TERMS_DEFINED: &str = "delivery.terms.defined";
pub(crate) const DEPOSIT_RATE_DEFINED: &str = "organization.deposit_rate.defined";
pub(crate) const FREIGHT_ZONE_ASSIGNED: &str = "delivery.freight_zone.assigned";
pub(crate) const ZONE_TARIFF_DECLARED: &str = "delivery.zone_tariff.declared";

/// Freight between two zones and what a delivery costs its carrier, in thousandths of a credit:
/// `trip_expense` for a vessel carrying `full_load`, then `crew_share` per mille of the rest when
/// someone serves aboard beside the carrier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub(crate) struct ZoneTariff {
    pub(crate) per_kilogram: i64,
    trip_expense: i64,
    full_load: i64,
    crew_share: i64,
}

impl ZoneTariff {
    /// The part of the trip expense that `quantity` bears, and the crew share, per mille of the
    /// rest: a small lot shares the trip with the others of the hold.
    pub(crate) fn expense_terms(&self, quantity: i64) -> (i64, i64) {
        let trip = i128::from(self.trip_expense) * i128::from(quantity.max(0))
            / i128::from(self.full_load.max(1));
        (i64::try_from(trip).unwrap_or(i64::MAX), self.crew_share)
    }

    /// Trip expense and crew share taken from the payment of `quantity`; the trip never costs
    /// more than it.
    pub(crate) fn expenses(&self, payment: i64, quantity: i64) -> (i64, i64) {
        let trip = self.expense_terms(quantity).0.min(payment).max(0);
        let crew = i128::from(payment - trip) * i128::from(self.crew_share) / 1000;
        (trip, i64::try_from(crew).unwrap_or(0))
    }
}
pub(crate) const PART_ACCEPTED: &str = "delivery.contract.part.accepted";
pub(crate) const PART_LATE: &str = "delivery.contract.part.late";
pub(crate) const PART_DEFAULTED: &str = "delivery.contract.part.defaulted";
pub(crate) const PART_SETTLED: &str = "delivery.contract.part.settled";
const VERSION: u32 = 1;
pub(crate) const PART_ACCEPTED_V2: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeliveryError {
    ContractExists,
    UnknownContract,
    ContractUnavailable,
    InvalidContractQuantity,
    NotAtOfferStation,
    NotDocked,
    NotAtCounter,
    /// The station holds no market: its terminal has no price to read.
    NoMarket,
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
    InsufficientQuantity,
    InsufficientDeposit,
    /// The client keeps the contract for carriers it trusts more.
    ReputationInsufficient,
    Overflow,
}

impl DeliveryError {
    /// Every code below, for the clients that must translate them all (A12).
    pub const ALL: [DeliveryError; 24] = [
        Self::ContractExists,
        Self::UnknownContract,
        Self::ContractUnavailable,
        Self::InvalidContractQuantity,
        Self::NotAtOfferStation,
        Self::NotDocked,
        Self::NotAtCounter,
        Self::NoMarket,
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
        Self::InsufficientQuantity,
        Self::InsufficientDeposit,
        Self::ReputationInsufficient,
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
            Self::NotAtCounter => "delivery_not_at_counter",
            Self::NoMarket => "market_none_here",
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
            Self::InsufficientQuantity => "delivery_insufficient_quantity",
            Self::InsufficientDeposit => "delivery_insufficient_deposit",
            Self::ReputationInsufficient => "delivery_reputation_insufficient",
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
    /// A divisible offer whose whole quantity is taken by accepted parts.
    Allotted,
    /// A part not delivered within the maximum late delay.
    Defaulted,
}

/// The figures of an open offer taken whole: what the terminal shows next to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct OfferQuote {
    pub remainder: i64,
    pub payment: i64,
    pub deposit: i64,
    /// Fuel and port of arrival, once per contract whatever its quantity.
    pub trip_expense: i64,
    /// Per mille of what remains after the commission and the trip; none for a carrier alone.
    pub crew_share: i64,
    /// The tick by which a contract accepted now must be delivered.
    pub due_at: u64,
    /// Thousandths of the payment per started late period.
    pub penalty_rate: i64,
    pub late_period: u64,
    pub max_late_periods: u64,
}

/// Catalogue values governing divisible offers, deposits and lateness
/// (`specs/noyau/contractualisation.md`, section 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Terms {
    pub min_quantity: i64,
    pub delivery_delay: u64,
    /// Thousandths of the payment per started late period.
    pub penalty_rate: i64,
    pub late_period: u64,
    pub max_late_periods: u64,
}

/// A contract carved out of a divisible offer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Part {
    pub offer: EntityId,
    pub deposit: i64,
    pub beneficiary: EntityId,
    pub due_at: u64,
    pub late: bool,
}

/// What the label of a container says (`DeliveryContracts::label_of`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ContainerLabel {
    pub contract: EntityId,
    pub sender: EntityId,
    pub destination: EntityId,
    pub due_at: Option<u64>,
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
    issuers: BTreeMap<EntityId, EntityId>,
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
    terms: Option<Terms>,
    /// Deposit rate in thousandths of the payment, by organization.
    deposit_rates: BTreeMap<EntityId, i64>,
    /// Freight zone of a station (`specs/noyau/contractualisation.md`, section 3.1).
    freight_zones: BTreeMap<EntityId, i64>,
    /// Freight between two zones; the lower zone first.
    zone_tariffs: BTreeMap<(i64, i64), ZoneTariff>,
    parts: BTreeMap<EntityId, Part>,
    /// Contract part carried by each container packed for an acceptance without a pre-existing
    /// container (v2). One part may span several containers.
    packed_for: BTreeMap<EntityId, EntityId>,
    commerce: Commerce,
    /// Goods unloaded at the destination from the container of an accepted contract, by
    /// contract (specs/noyau/reception-et-paiement.md, R4).
    received: BTreeMap<EntityId, i64>,
    index: Index,
}

/// What `DeliveryContracts` can find without reading every contract the world ever had. It
/// follows from the other fields, and `reindex` keeps it in step with them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Index {
    /// Available and accepted contracts.
    open: BTreeSet<EntityId>,
    /// The earliest deadline of each contract that has one: tick, rank among the due facts of
    /// that tick, contract.
    deadlines: BTreeSet<(u64, u8, EntityId)>,
    deadline_of: BTreeMap<EntityId, (u64, u8)>,
    /// The parts of each offer.
    parts: BTreeMap<EntityId, BTreeSet<EntityId>>,
}

/// Ranks of the due facts of one tick.
const ACCEPTANCE_RANK: u8 = 0;
const EXPIRY_RANK: u8 = 1;
const LATE_RANK: u8 = 2;
const DEFAULT_RANK: u8 = 3;

/// The most attribution attempts an offer makes over its window.
const ATTEMPTS_PER_WINDOW: u64 = 24;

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
pub struct AutonomousDraftInput {
    pub contract: EntityId,
    pub offer_station: EntityId,
    pub destination: EntityId,
    pub good: i64,
    /// What the destination still lacks once the open contracts are counted.
    pub need: i64,
    /// Freight per kilogram, in thousandths of a credit.
    pub freight_tariff: i64,
    /// The most one carrier can take from what the offer station can spare.
    pub ceiling: i64,
    pub schedule: ContractSchedule,
}

impl Serialize for DeliveryContracts {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_struct("DeliveryContracts", 17)?;
        state.serialize_field("contracts", &self.contracts.iter().collect::<Vec<_>>())?;
        state.serialize_field("issuers", &self.issuers.iter().collect::<Vec<_>>())?;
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
        if let Some(terms) = &self.terms {
            state.serialize_field("terms", terms)?;
        }
        if !self.deposit_rates.is_empty() {
            state.serialize_field(
                "deposit_rates",
                &self.deposit_rates.iter().collect::<Vec<_>>(),
            )?;
        }
        if !self.freight_zones.is_empty() {
            state.serialize_field(
                "freight_zones",
                &self.freight_zones.iter().collect::<Vec<_>>(),
            )?;
        }
        if !self.zone_tariffs.is_empty() {
            state.serialize_field(
                "zone_tariffs",
                &self.zone_tariffs.iter().collect::<Vec<_>>(),
            )?;
        }
        if !self.parts.is_empty() {
            state.serialize_field("parts", &self.parts.iter().collect::<Vec<_>>())?;
        }
        if !self.packed_for.is_empty() {
            state.serialize_field("packed_for", &self.packed_for.iter().collect::<Vec<_>>())?;
        }
        if !self.received.is_empty() {
            state.serialize_field("received", &self.received.iter().collect::<Vec<_>>())?;
        }
        if !self.commerce.is_unused() {
            state.serialize_field("commerce", &self.commerce)?;
        }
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
        Commerce::is_declaration(fact)
            || [
                CONTRACT_DECLARED,
                CONTRACT_SCHEDULED,
                TERMS_DEFINED,
                DEPOSIT_RATE_DEFINED,
                FREIGHT_ZONE_ASSIGNED,
                ZONE_TARIFF_DECLARED,
            ]
            .contains(&fact.name.as_str())
                && fact.version == 1
    }

    pub(crate) fn is_unused(&self) -> bool {
        self.contracts.is_empty()
            && self.manifests.is_empty()
            && self.tolerances.is_empty()
            && self.schedules.is_empty()
            && self.next_attempt_at.is_empty()
            && self.autonomous_candidates.is_empty()
            && self.autonomous.is_empty()
            && self.terms.is_none()
            && self.deposit_rates.is_empty()
            && self.freight_zones.is_empty()
            && self.zone_tariffs.is_empty()
            && self.parts.is_empty()
            && self.packed_for.is_empty()
            && self.received.is_empty()
            && self.commerce.is_unused()
    }

    pub fn fact_types() -> [TypeRef; 32] {
        let mut types = [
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
            TERMS_DEFINED,
            DEPOSIT_RATE_DEFINED,
            FREIGHT_ZONE_ASSIGNED,
            ZONE_TARIFF_DECLARED,
            PART_ACCEPTED,
            PART_LATE,
            PART_DEFAULTED,
            PART_SETTLED,
            crate::commerce::COUNTER_DECLARED,
            crate::commerce::COUNTER_ENTERED,
            crate::commerce::COUNTER_LEFT,
            crate::commerce::PRICE_OBSERVED,
            crate::commerce::COMMISSION_ASSIGNED,
            crate::commerce::CLERK_HIT,
            PART_ACCEPTED,
        ]
        .map(|name| TypeRef {
            name: name.into(),
            version: VERSION,
        });
        // The last entry is the second version of the part acceptance, without container.
        types[31].version = PART_ACCEPTED_V2;
        types
    }

    pub(crate) fn clerk_hp(&self, counter: EntityId) -> Option<u32> {
        self.commerce.clerk_hp(counter)
    }

    pub(crate) fn clerk_dead_at(&self, counter: EntityId) -> Option<u64> {
        self.commerce.clerk_dead_at(counter)
    }

    /// Builds one offer from the need of a market line, without creating any
    /// entity or mutating the contract state. A caller publishes the returned
    /// declaration and schedule as facts.
    pub fn draft_from_market_line(
        &self,
        input: AutonomousDraftInput,
    ) -> Result<Option<AutonomousContractDraft>, DeliveryError> {
        let quantity = input.need.min(input.ceiling);
        if quantity <= 0 {
            return Ok(None);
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

    /// Freight per kilogram between two stations, when the zones of both and their tariff are
    /// declared; otherwise the tariff of the good applies.
    pub(crate) fn zone_tariff(&self, from: EntityId, to: EntityId) -> Option<ZoneTariff> {
        let (first, second) = (
            *self.freight_zones.get(&from)?,
            *self.freight_zones.get(&to)?,
        );
        self.zone_tariffs
            .get(&(first.min(second), first.max(second)))
            .copied()
    }

    /// What the open contracts already bring of a good to a station.
    pub(crate) fn ordered(&self, destination: EntityId, good: i64) -> i64 {
        self.open_contracts()
            .filter(|item| item.destination == destination && item.good == good)
            .fold(0, |sum, item| sum.saturating_add(item.quantity))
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

    /// The offers of `station` the world may attribute at `tick` and whose goods still wait for
    /// a carrier, the oldest first.
    pub(crate) fn waiting_offers(&self, station: EntityId, tick: u64) -> Vec<EntityId> {
        self.index
            .open
            .iter()
            .copied()
            .filter(|offer| {
                self.contracts
                    .get(offer)
                    .is_some_and(|item| item.offer_station == station)
                    && self
                        .schedules
                        .get(offer)
                        .is_some_and(|schedule| schedule.acceptance_deadline <= tick)
                    && self.remainder(*offer) > 0
            })
            .collect()
    }

    /// The next retry is earlier when more suitable carrier resources exist.
    /// This is deterministic and depends only on the contract window and the
    /// free carriers already discovered for this contract.
    pub(crate) fn next_attribution_attempt(&self, contract: EntityId, at: u64) -> u64 {
        let Some(item) = self.contracts.get(&contract) else {
            return at;
        };
        let Some(schedule) = self.schedules.get(&contract) else {
            return at;
        };
        let candidates = self.free_candidates(contract).len().max(1) as u64;
        let window = schedule.expires_at.saturating_sub(schedule.published_at);
        let quantity_factor = item.quantity.saturating_div(10_000).max(1) as u64;
        let delay = window
            .checked_div(candidates.saturating_add(quantity_factor))
            .unwrap_or(1)
            .max(window / ATTEMPTS_PER_WINDOW)
            .max(1);
        at.checked_add(delay)
            .filter(|next| *next < schedule.expires_at)
            .unwrap_or(schedule.expires_at)
    }

    /// Takes into account a recorded fact. `deliberate` says whether an intention produced it:
    /// a contract accepted without one comes from the autonomous cycle, and delivers on
    /// arrival, while an intention's contract waits for its manifest (section 4.3).
    pub(crate) fn follow(&mut self, payload: &FactPayload, deliberate: bool) {
        self.commerce.follow(payload);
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
                    if let Some(issuer) = field("issuer").and_then(|id| u64::try_from(id).ok()) {
                        self.issuers
                            .insert(EntityId(contract as u64), EntityId(issuer));
                    }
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
                    self.reindex(EntityId(contract as u64));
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
                    self.reindex(EntityId(contract as u64));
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
            crate::cargo::CONTAINER_UNLOADED => {
                if let (Some(container), Some(station), Some(quantity)) =
                    (field("container"), field("station"), field("quantity"))
                {
                    let found = self
                        .accepted_for_container(EntityId(container as u64))
                        .filter(|item| item.destination == EntityId(station as u64))
                        .map(|item| item.contract);
                    if let Some(contract) = found {
                        *self.received.entry(contract).or_insert(0) += quantity;
                    }
                }
            }
            CARGO_SEIZED => {
                if let Some(contract) = field("contract") {
                    let _ = self.seize(EntityId(contract as u64));
                }
            }
            // The customs take goods without papers, whose container no inspection has judged.
            crate::customs::SEIZED => {
                if let Some(contract) = field("contract") {
                    let contract = EntityId(contract as u64);
                    if let Ok(item) = self.contract_mut(contract) {
                        item.status = ContractStatus::Seized;
                    }
                    self.reindex(contract);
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
            TERMS_DEFINED => {
                if let (
                    Some(min_quantity),
                    Some(delivery_delay),
                    Some(penalty_rate),
                    Some(late_period),
                    Some(max_late_periods),
                ) = (
                    field("min_quantity"),
                    field("delivery_delay"),
                    field("penalty_rate"),
                    field("late_period"),
                    field("max_late_periods"),
                ) {
                    self.terms = Some(Terms {
                        min_quantity,
                        delivery_delay: delivery_delay as u64,
                        penalty_rate,
                        late_period: late_period as u64,
                        max_late_periods: max_late_periods as u64,
                    });
                    self.reindex_all();
                }
            }
            FREIGHT_ZONE_ASSIGNED => {
                if let (Some(station), Some(zone)) = (field("station"), field("zone")) {
                    self.freight_zones.insert(EntityId(station as u64), zone);
                }
            }
            ZONE_TARIFF_DECLARED => {
                if let (Some(first), Some(second), Some(tariff)) =
                    (field("first_zone"), field("second_zone"), field("tariff"))
                {
                    self.zone_tariffs.insert(
                        (first.min(second), first.max(second)),
                        ZoneTariff {
                            per_kilogram: tariff,
                            trip_expense: field("trip_expense").unwrap_or(0),
                            full_load: field("full_load").unwrap_or(1),
                            crew_share: field("crew_share").unwrap_or(0),
                        },
                    );
                }
            }
            DEPOSIT_RATE_DEFINED => {
                if let (Some(organization), Some(rate)) = (field("organization"), field("rate")) {
                    self.deposit_rates
                        .insert(EntityId(organization as u64), rate);
                }
            }
            PART_ACCEPTED => {
                if let (
                    Some(offer),
                    Some(part),
                    Some(character),
                    Some(ship),
                    Some(quantity),
                    Some(payment),
                    Some(deposit),
                    Some(beneficiary),
                    Some(due_at),
                ) = (
                    field("offer"),
                    field("part"),
                    field("character"),
                    field("ship"),
                    field("quantity"),
                    field("payment"),
                    field("deposit"),
                    field("beneficiary"),
                    field("due_at"),
                ) {
                    let offer = EntityId(offer as u64);
                    let part = EntityId(part as u64);
                    let Some(item) = self.contracts.get(&offer).copied() else {
                        return;
                    };
                    let declared = self.declare(DeliveryContract {
                        contract: part,
                        offer_station: item.offer_station,
                        destination: item.destination,
                        good: item.good,
                        quantity,
                        payment,
                        accepted_by: Some(EntityId(character as u64)),
                        vessel: Some(EntityId(ship as u64)),
                        container: field("container").map(|container| EntityId(container as u64)),
                        status: ContractStatus::Accepted,
                    });
                    if declared.is_err() {
                        return;
                    }
                    if let Some(issuer) = self.issuer_of(offer) {
                        self.issuers.insert(part, issuer);
                    }
                    self.parts.insert(
                        part,
                        Part {
                            offer,
                            deposit,
                            beneficiary: EntityId(beneficiary as u64),
                            due_at: due_at as u64,
                            late: false,
                        },
                    );
                    self.index.parts.entry(offer).or_default().insert(part);
                    self.reindex(part);
                    if !deliberate {
                        self.autonomous.insert(part);
                    }
                    if item.status == ContractStatus::Available && self.remainder(offer) == 0 {
                        self.next_attempt_at.remove(&offer);
                        if let Some(item) = self.contracts.get_mut(&offer) {
                            item.status = ContractStatus::Allotted;
                        }
                        self.reindex(offer);
                    }
                }
            }
            crate::cargo::CONTAINER_PACKED => {
                if let (Some(container), Some(part)) = (field("container"), field("part")) {
                    self.packed_for
                        .insert(EntityId(container as u64), EntityId(part as u64));
                }
            }
            PART_LATE => {
                if let Some(part) = field("part")
                    && let Some(item) = self.parts.get_mut(&EntityId(part as u64))
                {
                    item.late = true;
                    self.reindex(EntityId(part as u64));
                }
            }
            PART_DEFAULTED => {
                if let Some(part) = field("part")
                    && let Some(item) = self.contracts.get_mut(&EntityId(part as u64))
                    && item.status == ContractStatus::Accepted
                {
                    item.status = ContractStatus::Defaulted;
                    self.reindex(EntityId(part as u64));
                }
            }
            _ => {}
        }
    }

    pub(crate) fn is_component_type(fact: &crate::rule::TypeRef) -> bool {
        [
            CONTRACT_ACCEPTANCE_DUE,
            CONTRACT_EXPIRED,
            PART_LATE,
            PART_DEFAULTED,
        ]
        .contains(&fact.name.as_str())
            && fact.version == VERSION
    }

    /// The catalogue terms of divisible offers, once defined.
    pub fn terms(&self) -> Option<Terms> {
        self.terms
    }

    /// Deposit rate of `organization`, in thousandths of the payment; 0 when undefined.
    pub fn deposit_rate(&self, organization: EntityId) -> i64 {
        self.deposit_rates.get(&organization).copied().unwrap_or(0)
    }

    pub fn commerce(&self) -> &Commerce {
        &self.commerce
    }

    pub fn part(&self, part: EntityId) -> Option<Part> {
        self.parts.get(&part).copied()
    }

    /// What is still open in `offer`: its quantity minus its parts, and nothing once it has
    /// expired or been allotted.
    pub fn remainder(&self, offer: EntityId) -> i64 {
        let Some(item) = self.contracts.get(&offer) else {
            return 0;
        };
        if item.status != ContractStatus::Available {
            return 0;
        }
        let taken = self
            .index
            .parts
            .get(&offer)
            .into_iter()
            .flatten()
            .filter_map(|id| self.contracts.get(id))
            .fold(0_i64, |sum, child| sum.saturating_add(child.quantity));
        item.quantity.saturating_sub(taken).max(0)
    }

    /// Penalty owed for delivering `part` at `tick`: the rate times the started late periods
    /// times the payment, capped by the deposit (section 3.4).
    pub fn penalty(&self, part: EntityId, tick: u64) -> i64 {
        let (Some(item), Some(child), Some(terms)) =
            (self.parts.get(&part), self.contracts.get(&part), self.terms)
        else {
            return 0;
        };
        let late = tick.saturating_sub(item.due_at);
        if late == 0 || terms.late_period == 0 {
            return 0;
        }
        let periods = late.div_ceil(terms.late_period) as i128;
        let owed = periods * terms.penalty_rate as i128 * child.payment as i128 / 1000;
        owed.min(item.deposit as i128).max(0) as i64
    }

    fn default_at(&self, part: &Part) -> Option<u64> {
        let terms = self.terms?;
        terms
            .late_period
            .checked_mul(terms.max_late_periods)
            .and_then(|delay| part.due_at.checked_add(delay))
            .and_then(|at| at.checked_add(1))
    }

    /// The earliest deadline of `contract` with its rank: the next attribution attempt or the
    /// expiry of an available offer, the lateness then the default of an accepted part.
    fn deadline(&self, contract: EntityId) -> Option<(u64, u8)> {
        match self.contracts.get(&contract)?.status {
            ContractStatus::Available => {
                let schedule = self.schedules.get(&contract)?;
                let attempt = self
                    .next_attempt_at
                    .get(&contract)
                    .copied()
                    .unwrap_or(schedule.acceptance_deadline);
                Some(if attempt < schedule.expires_at {
                    (attempt, ACCEPTANCE_RANK)
                } else {
                    (schedule.expires_at, EXPIRY_RANK)
                })
            }
            ContractStatus::Accepted => {
                let part = self.parts.get(&contract)?;
                if part.late {
                    Some((self.default_at(part)?, DEFAULT_RANK))
                } else {
                    Some((part.due_at.checked_add(1)?, LATE_RANK))
                }
            }
            _ => None,
        }
    }

    /// Brings the index in step with what `contract` has become.
    fn reindex(&mut self, contract: EntityId) {
        if self.contracts.get(&contract).is_some_and(|item| {
            matches!(
                item.status,
                ContractStatus::Available | ContractStatus::Accepted
            )
        }) {
            self.index.open.insert(contract);
        } else {
            self.index.open.remove(&contract);
        }
        if let Some((at, rank)) = self.index.deadline_of.remove(&contract) {
            self.index.deadlines.remove(&(at, rank, contract));
        }
        if let Some((at, rank)) = self.deadline(contract) {
            self.index.deadline_of.insert(contract, (at, rank));
            self.index.deadlines.insert((at, rank, contract));
        }
    }

    fn reindex_all(&mut self) {
        let contracts: Vec<_> = self.contracts.keys().copied().collect();
        for contract in contracts {
            self.reindex(contract);
        }
    }

    fn open_contracts(&self) -> impl Iterator<Item = &DeliveryContract> {
        self.index
            .open
            .iter()
            .filter_map(|id| self.contracts.get(id))
    }

    /// What the open offers of `station` still offer of `good`.
    pub(crate) fn offered(&self, station: EntityId, good: i64) -> i64 {
        self.open_contracts()
            .filter(|item| item.offer_station == station && item.good == good)
            .fold(0, |sum, item| {
                sum.saturating_add(self.remainder(item.contract))
            })
    }

    pub(crate) fn accepted_contracts(&self) -> impl Iterator<Item = &DeliveryContract> {
        self.open_contracts()
            .filter(|item| item.status == ContractStatus::Accepted)
    }

    /// Whether an accepted contract already takes this vessel or this container.
    pub(crate) fn engaged(&self, vessel: EntityId, container: EntityId) -> bool {
        self.accepted_contracts()
            .any(|item| item.vessel == Some(vessel) || item.container == Some(container))
    }

    pub(crate) fn knows_candidate(
        &self,
        contract: EntityId,
        candidate: &AutonomousCandidate,
    ) -> bool {
        self.autonomous_candidates
            .get(&contract)
            .is_some_and(|known| known.contains(candidate))
    }

    /// The settlement fact of `part` delivered at `tick`, or `None` for a contract that is
    /// not a part.
    pub(crate) fn settlement(&self, part: EntityId, tick: u64) -> Option<DeclaredFact> {
        let item = self.parts.get(&part)?;
        let child = self.contracts.get(&part)?;
        Some(DeclaredFact {
            fact: TypeRef {
                name: PART_SETTLED.into(),
                version: VERSION,
            },
            fields: [
                ("part".into(), part.0 as i64),
                ("beneficiary".into(), item.beneficiary.0 as i64),
                ("destination".into(), child.destination.0 as i64),
                ("deposit".into(), item.deposit),
                ("penalty".into(), self.penalty(part, tick)),
            ]
            .into_iter()
            .collect(),
        })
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
            .find(|candidate| !self.engaged(candidate.vessel, candidate.container))?;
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

    /// The candidates of an offer whose vessel and container carry no accepted contract, one
    /// per vessel, in candidate order.
    pub(crate) fn free_candidates(&self, contract: EntityId) -> Vec<AutonomousCandidate> {
        let mut vessels = BTreeSet::new();
        let engaged: Vec<_> = self
            .accepted_contracts()
            .map(|item| (item.vessel, item.container))
            .collect();
        self.autonomous_candidates
            .get(&contract)
            .into_iter()
            .flatten()
            .copied()
            .filter(|candidate| {
                !engaged.iter().any(|(vessel, container)| {
                    *vessel == Some(candidate.vessel) || *container == Some(candidate.container)
                })
            })
            .filter(|candidate| vessels.insert(candidate.vessel))
            .collect()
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
        self.reindex(contract);
        Ok(())
    }

    /// The next fact due at or before `tick`.
    pub(crate) fn next_due(&self, tick: u64) -> Option<ComponentFact> {
        let (at, rank, contract) = self.index.deadlines.first().copied()?;
        if at > tick {
            return None;
        }
        let id = contract.0 as i64;
        let (name, fields) = match rank {
            ACCEPTANCE_RANK => (
                CONTRACT_ACCEPTANCE_DUE,
                vec![("contract".into(), id), ("reason".into(), 1)],
            ),
            EXPIRY_RANK => (
                CONTRACT_EXPIRED,
                vec![("contract".into(), id), ("reason".into(), 1)],
            ),
            LATE_RANK => (PART_LATE, vec![("part".into(), id)]),
            _ => {
                let part = self.parts.get(&contract)?;
                let destination = self.contracts.get(&contract)?.destination;
                (
                    PART_DEFAULTED,
                    vec![
                        ("part".into(), id),
                        ("beneficiary".into(), part.beneficiary.0 as i64),
                        ("destination".into(), destination.0 as i64),
                        ("deposit".into(), part.deposit),
                    ],
                )
            }
        };
        Some(ComponentFact {
            tick: at,
            cause: format!("contract:{}", contract.0),
            fact: DeclaredFact {
                fact: TypeRef {
                    name: name.into(),
                    version: VERSION,
                },
                fields: fields.into_iter().collect(),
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
        let replaced = self.contracts.insert(contract.contract, contract).is_some();
        self.reindex(contract.contract);
        if replaced {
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

    pub fn contracts(&self) -> impl Iterator<Item = &DeliveryContract> {
        self.contracts.values()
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

    /// The label of a container carried for an accepted contract: the contract, the station
    /// that offered it, its destination and the tick it is due (`specs/noyau/mfd-cargo.md`, R2).
    pub(crate) fn label_of(&self, container: EntityId) -> Option<ContainerLabel> {
        let contract = self.accepted_for_container(container)?;
        Some(ContainerLabel {
            contract: contract.contract,
            sender: contract.offer_station,
            destination: contract.destination,
            due_at: self.due_of(contract.contract),
        })
    }

    pub(crate) fn accepted_for_vessel(
        &self,
        vessel: EntityId,
    ) -> impl Iterator<Item = &DeliveryContract> {
        self.accepted_contracts()
            .filter(move |contract| contract.vessel == Some(vessel))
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
        if self.engaged(vessel, container) {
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
        self.reindex(contract);
        Ok(())
    }

    fn document_matches(&self, contract: &DeliveryContract, manifest: Manifest) -> bool {
        contract.destination == manifest.destination
            && contract.good == manifest.good
            && contract.quantity == manifest.quantity
            && (contract.container == Some(manifest.container)
                || self.packed_for.get(&manifest.container) == Some(&contract.contract))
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
        let regular = self.document_matches(contract, manifest);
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
        self.reindex(contract);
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
        self.reindex(contract);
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
        self.reindex(contract);
        Ok(())
    }

    pub fn expire(&mut self, contract: EntityId) -> Result<(), DeliveryError> {
        let item = self.contract_mut(contract)?;
        if item.status != ContractStatus::Available {
            return Err(DeliveryError::ContractUnavailable);
        }
        item.status = ContractStatus::Expired;
        self.reindex(contract);
        Ok(())
    }

    pub fn contract(&self, contract: EntityId) -> Option<&DeliveryContract> {
        self.contracts.get(&contract)
    }
    pub fn issuer_of(&self, contract: EntityId) -> Option<EntityId> {
        self.issuers.get(&contract).copied()
    }
    pub fn schedule_of(&self, contract: EntityId) -> Option<ContractSchedule> {
        self.schedules.get(&contract).copied()
    }
    /// The accepted contract whose container is `container`.
    pub(crate) fn accepted_for_container(&self, container: EntityId) -> Option<&DeliveryContract> {
        self.accepted_contracts().find(|item| {
            item.container == Some(container)
                || self.packed_for.get(&container) == Some(&item.contract)
        })
    }

    /// The tick by which the part accepted for `contract` is due.
    pub fn due_of(&self, contract: EntityId) -> Option<u64> {
        let part = self.index.parts.get(&contract)?.first()?;
        self.parts.get(part).map(|part| part.due_at)
    }

    /// What was unloaded at the destination from the container of `contract`.
    pub fn received(&self, contract: EntityId) -> i64 {
        self.received.get(&contract).copied().unwrap_or(0)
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
/// stock and production are counted: zero when nothing is lacking. `input_need` is what the
/// industry of the station takes of the good each period, on top of the reference demand.
pub(crate) fn needed_quantity(line: &MarketLine, input_need: i64) -> i64 {
    let projected_stock = line.stock.saturating_add(line.production);
    let target_stock = line
        .reference_demand
        .saturating_add(input_need)
        .saturating_mul(line.coverage.max(1));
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
    fn the_label_of_an_accepted_container_names_contract_sender_and_destination() {
        let world = world();
        let label = world.label_of(CONTAINER).expect("a label");
        assert_eq!(label.contract, CONTRACT);
        assert_eq!(label.sender, OFFER);
        assert_eq!(label.destination, DESTINATION);
        assert_eq!(label.due_at, None);
        assert!(world.label_of(EntityId(99)).is_none());
    }

    #[test]
    fn containers_packed_for_a_v2_part_are_recognized_and_received_together() {
        let mut world = world();
        world.contracts.get_mut(&CONTRACT).unwrap().container = None;
        let packed = [EntityId(7), EntityId(8)];
        for container in packed {
            world.follow(
                &FactPayload::Declared(DeclaredFact {
                    fact: TypeRef {
                        name: crate::cargo::CONTAINER_PACKED.into(),
                        version: 1,
                    },
                    fields: [
                        ("container".into(), container.0 as i64),
                        ("part".into(), CONTRACT.0 as i64),
                    ]
                    .into_iter()
                    .collect(),
                }),
                true,
            );
            assert_eq!(
                world
                    .accepted_for_container(container)
                    .map(|item| item.contract),
                Some(CONTRACT)
            );
            assert_eq!(
                world.label_of(container).map(|label| label.contract),
                Some(CONTRACT)
            );
        }
        for (container, quantity) in [(packed[0], 40), (packed[1], 60)] {
            world.follow(
                &FactPayload::Declared(DeclaredFact {
                    fact: TypeRef {
                        name: crate::cargo::CONTAINER_UNLOADED.into(),
                        version: 1,
                    },
                    fields: [
                        ("container".into(), container.0 as i64),
                        ("station".into(), DESTINATION.0 as i64),
                        ("quantity".into(), quantity),
                    ]
                    .into_iter()
                    .collect(),
                }),
                true,
            );
        }
        assert_eq!(world.received(CONTRACT), 100);
        assert_eq!(
            world.record_manifest(Manifest {
                contract: CONTRACT,
                destination: DESTINATION,
                good: 10,
                quantity: 100,
                container: packed[1],
            }),
            Ok(true)
        );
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
        world.reindex(CONTRACT);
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
                need: needed_quantity(&line, 0),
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
                need: needed_quantity(&line, 0),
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

    #[test]
    fn industrial_need_adds_to_the_need_of_the_line() {
        // Reference demand of 20 kg a period, 50 kg covered by the stock and the production.
        let line = Market::test_line(20, 7, 50);
        assert_eq!(needed_quantity(&line, 0), 30);
        assert_eq!(needed_quantity(&line, 5), 30 + 5 * line.coverage.max(1));
    }

    #[test]
    fn the_tariff_of_two_zones_holds_in_both_directions() {
        let mut world = DeliveryContracts::default();
        for (station, zone) in [(5, 2), (6, 1)] {
            let fields = [("station", station), ("zone", zone)];
            world.follow(&declared(FREIGHT_ZONE_ASSIGNED, &fields), false);
        }
        let tariff = |from, to| world.zone_tariff(from, to).map(|zone| zone.per_kilogram);
        assert_eq!(tariff(OFFER, DESTINATION), None);
        let fields = [("first_zone", 2), ("second_zone", 1), ("tariff", 500)];
        world.follow(&declared(ZONE_TARIFF_DECLARED, &fields), false);
        let tariff = |from, to| world.zone_tariff(from, to).map(|zone| zone.per_kilogram);
        assert_eq!(tariff(OFFER, DESTINATION), Some(500));
        assert_eq!(tariff(DESTINATION, OFFER), Some(500));
        assert_eq!(tariff(OFFER, OFFER), None);
    }

    #[test]
    fn a_trip_costs_fuel_and_port_then_half_of_the_rest_never_more_than_the_payment() {
        let zone = ZoneTariff {
            per_kilogram: 100,
            trip_expense: 700_000,
            full_load: 30_000,
            crew_share: 500,
        };
        assert_eq!(zone.expenses(1_000_000, 30_000), (700_000, 150_000));
        assert_eq!(zone.expenses(3_000_000, 30_000), (700_000, 1_150_000));
        assert_eq!(zone.expenses(400_000, 30_000), (400_000, 0));
        // A small lot bears its part of the trip only, rounded down.
        assert_eq!(zone.expenses(50_000, 500), (11_666, 19_167));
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
