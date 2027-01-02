//! Intent validator: the only path by which an actor acts. An intention is
//! not a fact; its result is a fact (accepted) or a rejection with a reason
//! (`docs/decisions/2026-11-20-format-des-faits.md`). First path:
//! `logbook.entry.add` v1 (`specs/noyau/intention-ajout-entree.md`).

use alloc::string::String;

use crate::cargo::CargoError;
use crate::catalog::Catalog;
use crate::creation::Entities;
use crate::delivery::DeliveryError;
use crate::fact::{Claim, ClaimValue, EntityId};
use crate::fact_log::FactLogError;
use crate::flight::OrbitOrder;
use crate::presence::MoveRefusal;
use crate::registry::ParamKind;

/// An authenticated intention. Authentication (session and proof) is done by
/// the server, outside the kernel: the kernel receives the character bound
/// to the session and checks only that it matches `character`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Intent {
    /// Unique identifier of the intention (`intent_id` of the envelope).
    pub intent_id: String,
    /// Character on whose behalf the intention is made.
    pub character: EntityId,
    /// Character bound to the authenticated session, given by the server.
    pub session_character: EntityId,
    pub body: IntentBody,
}

/// What the intention asks, by type (`type` and `payload` of the envelope).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IntentBody {
    /// `logbook.entry.add` v1.
    LogbookEntryAdd {
        logbook: EntityId,
        category: String,
        claim: Claim,
    },
    /// `character.room.move` v1 (`specs/noyau/presence-a-bord.md`, section 3.3).
    RoomMove {
        room: String,
    },
    /// A reported hit on the numbered member of the character's crew.
    ProjectileHit {
        member: u64,
    },
    /// A reported hit on an individual at the shooter's docked station.
    StationCharacterHit {
        handle: u64,
    },
    /// Validated local fist contact, NPC counter or decor strike.
    Contact {
        kind: u8,
        target: u64,
        aux: u64,
        station: bool,
        room: String,
        shot: bool,
        counter: bool,
    },
    /// Maintenance service restores a broken world object after reaching it.
    ContactRepair {
        target: u64,
        station: bool,
        room: String,
    },
    /// A gunshot in a room of the docked port, with coordinates relative to its module.
    /// Provisional contact observation: the specified local officer reaches the unarmed shooter.
    StationPoliceContact {
        officer: u64,
    },
    StationPoliceEscort {
        module: u32,
        x_mm: i64,
        y_mm: i64,
        arrived: bool,
    },
    StationPoliceBail,
    /// Purchase a locally served meal; no individual food stock is consumed.
    CanteenMealOrder {
        module: u32,
    },
    /// Care received on a bed of the clinic: it gives every health point back.
    ClinicCareOrder {
        module: u32,
    },
    /// A meal or a coffee taken aboard (`specs/noyau/survie-du-personnage.md`).
    MealEaten {
        coffee: bool,
    },
    /// The character falls asleep or wakes up; `Away` comes from the server alone, when the
    /// player leaves.
    Rest {
        rest: crate::needs::Rest,
    },
    /// An incapacitated played character stands again.
    Recover,
    /// Buys one personal item offered by the shop the character stands in.
    ShopItemOrder {
        module: u32,
        offer: u64,
    },
    /// Buys a vessel at the shipyard the character stands in and takes its command, leaving
    /// the former vessel in part payment or not.
    VesselOrder {
        module: u32,
        offer: u64,
        trade_in: bool,
    },
    /// Has a shipyard fit an onboard system in every slot of its sort aboard the character's own
    /// vessel, the former parts taken in part payment.
    EquipmentOrder {
        module: u32,
        offer: u64,
    },
    /// Takes, at a shipyard, the command of another vessel the character owns there.
    VesselCommand {
        module: u32,
        vessel: EntityId,
    },
    Door {
        station: bool,
        first: String,
        second: String,
        side: u8,
        generation: u32,
        action: crate::door_maintenance::DoorAction,
    },
    StationShotFired {
        module: u32,
        x_mm: i64,
        y_mm: i64,
    },
    /// Provisional, plan-checked local position and visible weapon state in a docked port.
    StationPresence {
        module: u32,
        x_mm: i64,
        y_mm: i64,
        armed: bool,
        present: bool,
    },
    /// A reported lethal hit on an anonymous passer slot in the docked port's hall.
    StationPasserHit {
        slot: u32,
        x_mm: i64,
        y_mm: i64,
    },
    /// Accepts an open quest request (`specs/noyau/quete-du-colis-personnel.md`, QC-R9).
    QuestAccept {
        request: u64,
    },
    /// How the encounter of the character's vessel with pirates ended
    /// (`specs/noyau/interception.md`).
    InterceptionResolve {
        outcome: crate::interception::Outcome,
        damage: crate::interception::Damage,
    },
    /// Launches a torpedo of the character's vessel at the attacker
    /// (`specs/noyau/interception.md`).
    TorpedoLaunch,
    /// Hands over the parcel of an accepted quest (QC-R11).
    QuestDeliver {
        request: u64,
    },
    /// Moves a personal item: take, put down, give, loot a corpse or use the commander's
    /// locker. A character's initial uniform is the item `initial_uniform_item(character)`.
    PersonalItemTransfer {
        item: crate::personal_items::ItemId,
        destination: crate::personal_items::ItemLocation,
    },
    /// Equips a carried item or one's own initial uniform, or wears civilian clothing (`None`).
    PersonalItemEquip {
        item: Option<crate::personal_items::ItemId>,
    },
    /// A reported hit on the clerk assigned to a station counter.
    ClerkHit {
        counter: EntityId,
    },
    FactionClerkHit {
        counter: EntityId,
        issuer: EntityId,
    },
    /// `crew.order.give` v1 (`specs/noyau/ordres-a-l-equipage.md`, section 3.2): `member` is
    /// the crew number, rank from 1 in the crew by entity identifier; `by_intercom` lifts the
    /// condition of the same room (section 3.10).
    CrewOrder {
        member: u64,
        command: CrewCommand,
        by_intercom: bool,
    },
    /// `vessel.departure.order` v1 (`specs/noyau/ordre-de-depart.md`, section 3.1).
    DepartureOrder {
        /// Name of a station with a dock.
        destination: String,
        acceleration_mm_s2: i64,
    },
    /// `vessel.jump.order` v1 (`specs/noyau/saut-et-emergence.md`).
    JumpOrder {
        /// Name of a station with a dock, or label key of a body to orbit.
        destination: String,
        /// Overdrive of the jump, in percent (rule 4): 100 when the order names none.
        overdrive_pct: i64,
        /// The orbit around that body (specs/noyau/mise-en-orbite.md, section 3.2).
        orbit: Option<OrbitOrder>,
    },
    /// `vessel.clearance.order` v1 (`specs/noyau/saut-et-emergence.md`, rule 1 bis).
    ClearanceOrder {
        /// Name of a station with a dock: the jump destination.
        destination: String,
        acceleration_mm_s2: i64,
        /// Distance from the station where the clearance stops, in metres.
        distance_m: i64,
    },
    /// `vessel.nav.reset` v1: the pilot resets the nav computer; a vessel in flight cuts its
    /// thrust and drifts, ready for a new departure order.
    NavReset,
    /// Lets the radar of the vessel of the character send, or only listen
    /// (specs/noyau/interception.md, section 3 ter).
    RadarSet {
        on: bool,
    },
    /// Switches the transponder of the vessel of the character (specs/noyau/interception.md).
    TransponderSet {
        on: bool,
    },
    /// `vessel.join` v1: the pilot leaves to join the drifting vessel of another player.
    VesselJoin {
        registration: String,
        acceleration_mm_s2: i64,
    },
    /// `vessel.thrust` v1: the pilot commands the thrust, or gives the flight back to the engine
    /// (specs/noyau/pilotage-auto-manuel.md).
    ThrustCommand {
        manual: Option<ManualCommand>,
    },
    /// `vessel.circle` v1: the pilot goes around the vessel joined, under thrust.
    VesselCircle {
        radius_m: i64,
        lap_s: i64,
        retrograde: bool,
    },
    /// `vessel.refuel.request` v1: the captain asks for a tanker to come and fill the tank.
    RefuelRequest,
    /// `vessel.fuel.give` v1: the pilot gives fuel to the vessel alongside.
    FuelGive {
        registration: String,
        quantity: i64,
    },
    /// `cargo.container.load` v1.
    CargoLoad {
        container: EntityId,
        good: i64,
        quantity: i64,
        executor: Option<EntityId>,
    },
    /// `cargo.container.unload` v1.
    CargoUnload {
        container: EntityId,
        quantity: i64,
        executor: Option<EntityId>,
    },
    /// `delivery.contract.accept` v1.
    DeliveryContractAccept {
        contract: EntityId,
        vessel: EntityId,
        /// The container that carries the part; `None` lets the engine pack it into the
        /// containers of the station (containers spec).
        container: Option<EntityId>,
        /// The quantity taken of a split offer; `None` takes the whole remainder.
        quantity: Option<i64>,
    },
    /// `commerce.counter.entered` v1.
    CounterEnter {
        issuer: Option<EntityId>,
        counter: EntityId,
    },
    /// `commerce.counter.left` v1.
    CounterLeave,
    /// Opens the commercial terminal: one `market.price.observed` v1 per good of the station.
    TerminalOpen,
    /// `cargo.container.preparation.started` v1 for each container of the character in storage.
    ContainersRestage,
    /// `handling.task.started` v1: the start of a loading (`direction` 0) or an unloading (1).
    HandlingBegin {
        container: EntityId,
        direction: i64,
        executor: Option<EntityId>,
    },
    /// `cargo.container.placed` v1 (loading, `direction` 0) or `cargo.container.removed` v1
    /// (unloading, 1): one transfer of the gesture of the player.
    HandlingTransfer {
        container: EntityId,
        direction: i64,
        slot: i64,
    },
    /// `cargo.container.placed` v1.
    HandlingPlace {
        task: i64,
        slot: i64,
    },
    /// `handling.task.completed` v1.
    HandlingComplete {
        task: i64,
    },
    /// `handling.task.cancelled` v1.
    HandlingCancel {
        task: i64,
    },
    /// `vessel.ramp.moved` v1: the ramp of the vessel of the character opens or closes.
    RampCommand {
        open: bool,
    },
    /// `cargo.container.unlocked` v1.
    ContainerUnlock {
        container: EntityId,
    },
    /// A basket of offers validated as one batch, all or nothing.
    BasketSubmit {
        vessel: EntityId,
        lines: alloc::vec::Vec<crate::commerce::BasketLine>,
    },
    /// `delivery.documents.presented` v1.
    DeliveryDocumentsPresent {
        contract: EntityId,
        destination: EntityId,
        good: i64,
        quantity: i64,
        container: EntityId,
    },
    /// `delivery.inspection.requested` v1.
    DeliveryInspectionRequest {
        contract: EntityId,
    },
    /// `delivery.cargo.seized` v1.
    DeliveryCargoSeize {
        contract: EntityId,
    },
    /// `delivery.contract.completed` v1, the quantity received being paid in proportion.
    DeliveryContractClosePartial {
        contract: EntityId,
    },
    /// `system.control.activate` v1.
    SystemControlActivate {
        subject: String,
        operation: String,
    },
    /// Another player walking in the port, invited in the crew
    /// (`docs/decisions/2026-12-24-equipage-de-joueurs.md`).
    CrewInvite {
        character: EntityId,
    },
    /// The answer to the last invitation received.
    CrewInviteAnswer {
        accepted: bool,
    },
    /// The player leaves the crew it had joined.
    CrewLeave,
    /// The captain sends back the crew member of this number, a player.
    CrewDismiss {
        member: u64,
    },
}

impl IntentBody {
    /// Whether the intent asks a counter or a service of the port, all closed to a person
    /// wanted there. Fuel stays: a vessel can always leave.
    pub(crate) fn is_port_service(&self) -> bool {
        matches!(
            self,
            IntentBody::CanteenMealOrder { .. }
                | IntentBody::ClinicCareOrder { .. }
                | IntentBody::ShopItemOrder { .. }
                | IntentBody::VesselOrder { .. }
                | IntentBody::EquipmentOrder { .. }
                | IntentBody::QuestAccept { .. }
                | IntentBody::CounterEnter { .. }
                | IntentBody::TerminalOpen
                | IntentBody::DeliveryContractAccept { .. }
        )
    }

    /// Whether only the one who commands the vessel decides this: its flight, its money, its
    /// contracts and its systems.
    pub(crate) fn is_for_the_captain(&self) -> bool {
        matches!(
            self,
            IntentBody::DepartureOrder { .. }
                | IntentBody::JumpOrder { .. }
                | IntentBody::ClearanceOrder { .. }
                | IntentBody::NavReset
                | IntentBody::TransponderSet { .. }
                | IntentBody::RadarSet { .. }
                | IntentBody::VesselJoin { .. }
                | IntentBody::VesselCircle { .. }
                | IntentBody::FuelGive { .. }
                | IntentBody::RefuelRequest
                | IntentBody::DeliveryContractAccept { .. }
                | IntentBody::BasketSubmit { .. }
                | IntentBody::DeliveryDocumentsPresent { .. }
                | IntentBody::DeliveryInspectionRequest { .. }
                | IntentBody::DeliveryCargoSeize { .. }
                | IntentBody::DeliveryContractClosePartial { .. }
                | IntentBody::VesselOrder { .. }
                | IntentBody::EquipmentOrder { .. }
                | IntentBody::VesselCommand { .. }
                | IntentBody::ThrustCommand { .. }
                | IntentBody::SystemControlActivate { .. }
        )
    }
}

/// The thrust a pilot asks: a share of the highest acceleration, in ten-thousandths, towards the
/// destination or away from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ManualCommand {
    pub setpoint: i64,
    pub backward: bool,
}

/// What the commander orders a crew member (`specs/noyau/ordres-a-l-equipage.md`, 3.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CrewCommand {
    Work {
        room: String,
    },
    Watch,
    Pause,
    Follow,
    Release,
    /// Load or unload containers; `container` is none for all of them.
    Handle {
        direction: crate::fact::HandleDirection,
        container: Option<EntityId>,
    },
}

/// Why an order to a crew member was refused (`specs/noyau/ordres-a-l-equipage.md`, 3.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrewRefusal {
    NotInCommand,
    UnknownMember,
    OutOfEarshot,
    Asleep,
    NoWatch,
    AlreadyOnWatch,
    NotFollowing,
    /// The vessel of the crew stands at no dock.
    NotMoored,
    /// The captain or the player invited does not walk in the port of the vessel.
    NotInPort,
    /// The player invited commands no vessel it may leave.
    NotFree,
    NoPlace,
    NotInvited,
    /// What only the captain decides, asked by a guest.
    CaptainOnly,
}

impl CrewRefusal {
    pub fn reason(self) -> &'static str {
        match self {
            CrewRefusal::NotInCommand => "crew.not_in_command",
            CrewRefusal::UnknownMember => "crew.unknown_member",
            CrewRefusal::OutOfEarshot => "crew.out_of_earshot",
            CrewRefusal::Asleep => "crew.asleep",
            CrewRefusal::NoWatch => "crew.no_watch",
            CrewRefusal::AlreadyOnWatch => "crew.already_on_watch",
            CrewRefusal::NotFollowing => "crew.not_following",
            CrewRefusal::NotMoored => "crew.not_moored",
            CrewRefusal::NotInPort => "crew.not_in_port",
            CrewRefusal::NotFree => "crew.not_free",
            CrewRefusal::NoPlace => "crew.no_place",
            CrewRefusal::NotInvited => "crew.not_invited",
            CrewRefusal::CaptainOnly => "crew.captain_only",
        }
    }
}

/// Why a departure order was refused (`specs/noyau/ordre-de-depart.md`, section 3.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DepartureRefusal {
    NotAtConsole,
    UnknownDestination,
    SamePlace,
    InFlight,
    /// A nav reset with no flight to stop.
    NotInFlight,
    /// The vessel to join is under thrust or at a berth.
    TargetNotAdrift,
    /// The vessel to join is not on the radar.
    NotDetected,
    /// The vessel to refuel is not alongside.
    NotAlongside,
    /// Another vessel is on its way to this one: it waits for it.
    Awaited,
    /// More fuel than the giver holds or than the receiver can take.
    BadQuantity,
    EmptyTank,
    /// Fuel asked for a tank that is full.
    FullTank,
    /// No free tanker can come and go home from there.
    NoTanker,
    /// A tanker is on its way or alongside: the vessel waits for it.
    Refuelling,
    /// The cargo ramp is not closed.
    RampOpen,
    /// Another player of this vessel still walks in the station.
    PlayerAshore,
    BadAcceleration,
    /// The destination stands around another central body: the flight cannot be computed.
    OutOfReach,
    /// A jump from too near the place left (specs/noyau/saut-et-emergence.md, rule 1).
    TooClose,
    /// The calculated jump emergence lies below the destination body's surface.
    UnsafeEmergence,
    /// A body or a station stands between the vessel and its destination (rule 1).
    Obstructed,
    /// A jump faster than the entry speed allows.
    TooFast,
    /// A jump longer than the jump reserve holds.
    ReserveTooLow,
    /// A jump whose braking needs more fuel than the tank holds.
    FuelTooLow,
    /// An orbit the destination has not.
    BadOrbit,
    /// The crew has not repaired the propulsion yet.
    PropulsionDamaged,
    /// The shipyard still works on the vessel.
    AtShipyard,
    Refused,
}

impl DepartureRefusal {
    pub fn reason(self) -> &'static str {
        match self {
            DepartureRefusal::NotAtConsole => "departure.not_at_console",
            DepartureRefusal::UnknownDestination => "departure.unknown_destination",
            DepartureRefusal::SamePlace => "departure.same_place",
            DepartureRefusal::InFlight => "departure.in_flight",
            DepartureRefusal::NotInFlight => "departure.not_in_flight",
            DepartureRefusal::TargetNotAdrift => "departure.target_not_adrift",
            DepartureRefusal::NotDetected => "departure.not_detected",
            DepartureRefusal::NotAlongside => "departure.not_alongside",
            DepartureRefusal::Awaited => "departure.awaited",
            DepartureRefusal::BadQuantity => "departure.bad_quantity",
            DepartureRefusal::EmptyTank => "departure.empty_tank",
            DepartureRefusal::FullTank => "departure.full_tank",
            DepartureRefusal::NoTanker => "departure.no_tanker",
            DepartureRefusal::Refuelling => "departure.refuelling",
            DepartureRefusal::RampOpen => "departure.ramp_open",
            DepartureRefusal::PlayerAshore => "departure.player_ashore",
            DepartureRefusal::BadAcceleration => "departure.bad_acceleration",
            DepartureRefusal::OutOfReach => "departure.out_of_reach",
            DepartureRefusal::TooClose => "departure.too_close",
            DepartureRefusal::UnsafeEmergence => "departure.unsafe_emergence",
            DepartureRefusal::Obstructed => "departure.obstructed",
            DepartureRefusal::TooFast => "departure.too_fast",
            DepartureRefusal::BadOrbit => "departure.bad_orbit",
            DepartureRefusal::ReserveTooLow => "departure.reserve_too_low",
            DepartureRefusal::FuelTooLow => "departure.fuel_too_low",
            DepartureRefusal::PropulsionDamaged => "departure.propulsion_damaged",
            DepartureRefusal::AtShipyard => "departure.at_shipyard",
            DepartureRefusal::Refused => "departure.refused",
        }
    }
}

/// Why an intention produced no fact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IntentRejection {
    CharacterSessionMismatch,
    AuthorNotRightsHolder,
    OriginalUnreachable,
    UnknownCategory,
    ClaimNotClaimable,
    ClaimMalformed,
    /// A move aboard was refused (`specs/noyau/presence-a-bord.md`, section 3.3).
    Move(MoveRefusal),
    /// A reported hit failed the coarse server checks.
    Projectile(&'static str),
    /// A rest, a meal or a recovery was refused (`specs/noyau/survie-du-personnage.md`).
    Needs(&'static str),
    /// A departure order was refused (`specs/noyau/ordre-de-depart.md`, section 3.2).
    Departure(DepartureRefusal),
    /// An order to a crew member was refused (`specs/noyau/ordres-a-l-equipage.md`, 3.3).
    Crew(CrewRefusal),
    /// A cargo movement was refused (`specs/noyau/interaction-cargo-a-bord.md`).
    Cargo(CargoError),
    Delivery(DeliveryError),
    /// A basket was refused as a whole; the lines carry the revised basket.
    Basket(alloc::vec::Vec<crate::commerce::LineReview>),
    SystemControl(&'static str),
    PersonalItem(&'static str),
    /// The shipyard does not sell, take back or hand over the vessel.
    Shipyard(&'static str),
    /// A quest step was refused (`specs/noyau/quete-du-colis-personnel.md`, QC-R8).
    Quest(&'static str),
    /// No encounter to resolve (`specs/noyau/interception.md`).
    Interception(&'static str),
    /// The fact log refused the write (for example a tick going backwards).
    Log(FactLogError),
}

impl IntentRejection {
    /// Reason identifier (`domain.cause`), never a text (A12).
    pub fn reason(&self) -> &'static str {
        match self {
            IntentRejection::CharacterSessionMismatch => "intent.character_session_mismatch",
            IntentRejection::AuthorNotRightsHolder => "logbook.author_not_rights_holder",
            IntentRejection::OriginalUnreachable => "logbook.original_unreachable",
            IntentRejection::UnknownCategory => "logbook.unknown_category",
            IntentRejection::ClaimNotClaimable => "logbook.claim_not_claimable",
            IntentRejection::ClaimMalformed => "logbook.claim_malformed",
            IntentRejection::Move(refusal) => refusal.reason(),
            IntentRejection::Projectile(reason) | IntentRejection::Needs(reason) => reason,
            IntentRejection::Departure(refusal) => refusal.reason(),
            IntentRejection::Crew(refusal) => refusal.reason(),
            IntentRejection::Cargo(error) => error.code(),
            IntentRejection::Delivery(error) => error.code(),
            IntentRejection::Basket(_) => "delivery_basket_revised",
            IntentRejection::SystemControl(reason) => reason,
            IntentRejection::PersonalItem(reason) | IntentRejection::Shipyard(reason) => reason,
            IntentRejection::Quest(reason) | IntentRejection::Interception(reason) => reason,
            IntentRejection::Log(_) => "log.write_refused",
        }
    }
}

/// Validates `logbook.entry.add`, in the decided order. The truth of the
/// claim is never checked (last step of the order).
pub(crate) fn validate(
    entities: &Entities,
    catalog: &Catalog,
    intent: &Intent,
    logbook: EntityId,
    category: &str,
    claim: &Claim,
) -> Result<(), IntentRejection> {
    // 1. The character is the one bound to the session.
    if intent.character != intent.session_character {
        return Err(IntentRejection::CharacterSessionMismatch);
    }
    // 2. Rights before place: the refusal reveals nothing of the location, and a nonexistent
    // logbook has no rights holder, so it gets the very same refusal (no existence oracle).
    if entities.rights_holder_of(logbook) != Some(intent.character) {
        return Err(IntentRejection::AuthorNotRightsHolder);
    }
    // 3. The author is where the original is (interface of its vessel).
    let here = entities.location_of(intent.character);
    if here.is_none() || here != entities.original_place(logbook) {
        return Err(IntentRejection::OriginalUnreachable);
    }
    // 4. Known category, claimable type.
    if !catalog.has_category(category) {
        return Err(IntentRejection::UnknownCategory);
    }
    let claimable = catalog
        .claimable(category, &claim.claim_type)
        .ok_or(IntentRejection::ClaimNotClaimable)?;
    // 5. Parameters conform to the type claimed: exactly the names listed,
    // each value of the nature the catalogue states.
    let expected = &claimable.params;
    if claim.params.len() != expected.len() {
        return Err(IntentRejection::ClaimMalformed);
    }
    let known = entities.known();
    for param in expected {
        let well_typed = match (claim.params.get(param.name.as_str()), &param.kind) {
            (Some(ClaimValue::Entity(id)), ParamKind::Entity(entity_kind)) => {
                known.get(id) == Some(entity_kind)
            }
            (Some(ClaimValue::Text(text)), ParamKind::Text) => !text.is_empty(),
            _ => false,
        };
        if !well_typed {
            return Err(IntentRejection::ClaimMalformed);
        }
    }
    // 6. Nothing else: the claim may be false.
    Ok(())
}
