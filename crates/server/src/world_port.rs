//! The server's view of the world: a narrow port, implemented by the kernel.
//!
//! The port exists so that a test can put a spy or a double behind the server (S8, S11 f, S11 g)
//! without changing the server. `PortStatus` owns its data: unlike the kernel's `IntentStatus`,
//! it borrows nothing, so it can cross the trait object.

use std::collections::BTreeSet;

use kernel::{
    ArrivalError, EntityId, FactLogError, FactPayload, Intent, IntentRejection, IntentStatus,
    Kernel, LogbookView, PilotView, PositionView, QueryRefusal, RadarImage, RoomOf, VesselView,
};
use protocol::message::{DockStand, OfferingStation, SkyBody, SkyDock, SkyOrbit};

/// What the log says about an intent identifier (specs/noyau/intention-statut.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortStatus {
    Unknown,
    Same,
    Different,
}

/// What a request of an inhabitant asks for and gives, for one character.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QuestTerms {
    /// The item type asked for; none when there is a parcel to carry or a band to hunt.
    pub wanted: Option<kernel::ItemTypeId>,
    /// The names of the band to drive away, of its place and of the State asking for it.
    pub target: Option<[String; 3]>,
    pub reward: Option<kernel::QuestReward>,
    /// Whether the character carries what it has to hand over next.
    pub ready: bool,
}

/// The world the server talks to. `Send` because the server is shared between tasks.
pub trait WorldPort: Send {
    /// The tick of the last fact written.
    fn last_fact_tick(&self) -> u64 {
        0
    }
    fn fact_log(&self) -> Option<&kernel::FactLog> {
        None
    }
    fn controlled_character(&self, account: &str) -> Option<EntityId>;
    /// Gives the characters of `accounts`, and of them only, the name of their account.
    fn name_characters_after(&mut self, _accounts: BTreeSet<String>) {}
    /// Lets the player of `account` in with what `world`, a zero state with a seat for it, gives
    /// it there. `Ok(false)`: `tick` is closed, the next one will do.
    fn welcome(
        &mut self,
        _tick: u64,
        _account: &str,
        _world: &[FactPayload],
    ) -> Result<bool, String> {
        Err("world.arrivals_not_supported".to_owned())
    }
    fn initial_affiliation_display_of(&self, _character: EntityId) -> Option<(String, String)> {
        None
    }
    fn intent_status(&self, intent: &Intent) -> PortStatus;
    fn submit_intent(&mut self, tick: u64, intent: &Intent) -> Result<(), IntentRejection>;
    /// Advances the world to `tick` (`specs/noyau/avance-du-monde.md`): the stable codes of the
    /// failures reported on the deadlines, or the reason the world cannot advance.
    fn advance_to(&mut self, tick: u64) -> Result<Vec<&'static str>, String>;
    /// Exact physical deadline; independent of the region's economic tick.
    fn next_interactive_due_ms(&self) -> Option<i64> {
        None
    }
    fn advance_interactive_to(&mut self, _world_ms: i64) -> Result<bool, String> {
        Ok(false)
    }
    fn advance_port_police(&mut self, _tick: u64, _time: WorldTime) -> Result<(), String> {
        Ok(())
    }
    fn read_logbook(
        &self,
        reader: EntityId,
        logbook: Option<EntityId>,
    ) -> Result<LogbookView, QueryRefusal>;
    fn where_am_i(&self, character: EntityId) -> Result<PositionView, QueryRefusal>;
    /// Read-only macroscopic projection for the local privileged observatory.
    fn macroscopic_projection(
        &self,
        character: EntityId,
    ) -> Result<kernel::MacroscopicProjection, QueryRefusal> {
        let position = self.where_am_i(character)?;
        self.macroscopic_projection_at_place(position.place)
    }
    fn stations(&self) -> Vec<(EntityId, String)> {
        Vec::new()
    }
    fn macroscopic_projection_at_place(
        &self,
        _place: EntityId,
    ) -> Result<kernel::MacroscopicProjection, QueryRefusal> {
        Err(QueryRefusal::UnknownPlace)
    }
    /// The sheet of the vessel whose place is the character's place.
    fn vessel_view(&self, character: EntityId) -> Result<VesselView, QueryRefusal>;
    fn personal_storage_view(
        &self,
        _character: EntityId,
    ) -> Result<Vec<kernel::PersonalItemInstance>, QueryRefusal> {
        Err(QueryRefusal::PersonalStorageUnavailable)
    }
    fn personal_storage_equipped(
        &self,
        _character: EntityId,
    ) -> Result<Option<kernel::ItemId>, QueryRefusal> {
        Err(QueryRefusal::PersonalStorageUnavailable)
    }
    fn personal_item_equipable(&self, _item_type: kernel::ItemTypeId) -> bool {
        false
    }
    fn local_delivery_contracts(&self, station: EntityId) -> Vec<kernel::DeliveryContract> {
        let _ = station;
        Vec::new()
    }
    fn trade_factions_at(&self, _station: EntityId, _tick: u64) -> Vec<kernel::TradeFactionView> {
        Vec::new()
    }
    fn delivery_contracts_for_character(
        &self,
        character: EntityId,
    ) -> Result<Vec<kernel::DeliveryContract>, QueryRefusal> {
        let position = self.where_am_i(character)?;
        let _ = position;
        Ok(Vec::new())
    }
    fn delivery_station_for_character(
        &self,
        character: EntityId,
    ) -> Result<EntityId, QueryRefusal> {
        self.where_am_i(character).map(|position| position.place)
    }
    /// The stations where an offer still waits for a carrier.
    fn stations_with_offers(&self) -> BTreeSet<EntityId> {
        BTreeSet::new()
    }
    /// Percentage the seller facing a character keeps of a contract accepted at `tick`.
    fn counter_commission_rate(&self, _character: EntityId, _station: EntityId, _tick: u64) -> i64 {
        0
    }
    /// Terms of an offer if `character` accepts it at `tick`: remainder, deposit, deadline, penalty.
    fn offer_quote(
        &self,
        _character: EntityId,
        _offer: EntityId,
        _tick: u64,
    ) -> Option<kernel::OfferQuote> {
        None
    }
    /// Publication, acceptance deadline and expiry of a delivery contract.
    fn delivery_schedule(&self, _contract: EntityId) -> Option<kernel::ContractSchedule> {
        None
    }
    /// Quantity received at the destination for a contract, and the tick it is due.
    fn delivery_progress(&self, _contract: EntityId) -> (i64, Option<u64>) {
        (0, None)
    }
    fn delivery_issuer(&self, _contract: EntityId) -> Option<EntityId> {
        None
    }
    /// The last price the character read for each station and good (A15).
    fn known_prices(&self, _character: EntityId) -> Vec<(EntityId, i64, kernel::Reading)> {
        Vec::new()
    }
    /// The series of the character's readings for a station and a good, oldest first.
    fn price_readings(
        &self,
        _character: EntityId,
        _station: EntityId,
        _good: i64,
    ) -> Vec<kernel::Reading> {
        Vec::new()
    }
    /// The counter of a station.
    fn station_counter(&self, _station: EntityId) -> Option<EntityId> {
        None
    }
    fn clerk_hp(&self, _counter: EntityId) -> Option<u32> {
        None
    }
    fn clerk_dead_at(&self, _counter: EntityId) -> Option<u64> {
        None
    }
    fn faction_clerk(&self, _counter: EntityId, _issuer: EntityId) -> Option<(u32, Option<u64>)> {
        None
    }
    fn door_conditions(&self, _character: EntityId, _station: bool) -> Vec<kernel::DoorCondition> {
        Vec::new()
    }
    fn contact_states(&self, _character: EntityId, _tick: u64) -> Vec<kernel::ContactState> {
        Vec::new()
    }
    fn police_bail_amount(&self, _station: EntityId) -> Option<i64> {
        None
    }
    fn character_cuffed(&self, _character: EntityId) -> bool {
        false
    }
    fn crew_hp(&self, _character: EntityId) -> Option<u32> {
        None
    }
    fn crew_dead_at(&self, _character: EntityId) -> Option<u64> {
        None
    }
    fn needs_of(&self, _character: EntityId, _tick: u64) -> Option<kernel::NeedsView> {
        None
    }
    fn interception_of(
        &self,
        _character: EntityId,
        _tick: u64,
    ) -> Option<kernel::InterceptionView> {
        None
    }
    fn is_contract_reserved(&self, _character: EntityId, _contract: EntityId) -> bool {
        false
    }
    fn present_characters(&self) -> Vec<EntityId> {
        Vec::new()
    }
    fn recovers_at(&self, _character: EntityId) -> Option<u64> {
        None
    }
    fn characters_at(&self, _place: EntityId) -> Vec<(EntityId, String)> {
        Vec::new()
    }
    fn port_hall_passer_count(&self, _station: EntityId) -> u32 {
        0
    }
    fn port_public_hall(&self, _station: EntityId) -> u32 {
        0
    }
    fn port_passer_slots(&self, _station: EntityId) -> Vec<(u32, u32)> {
        Vec::new()
    }
    fn port_victims(&self, _station: EntityId) -> Vec<kernel::PortVictim> {
        Vec::new()
    }
    fn port_latest_shot(&self, _station: EntityId) -> Option<kernel::PortShot> {
        None
    }
    fn port_police(&self, _station: EntityId) -> Option<kernel::PortPolice> {
        None
    }
    fn police_gravity(&self, _station: EntityId) -> Option<kernel::Gravity> {
        None
    }
    fn port_closed_until(&self, _station: EntityId, _character: EntityId) -> Option<u64> {
        None
    }
    fn police_seen(&self, _station: EntityId) -> Vec<(u64, EntityId, String)> {
        Vec::new()
    }
    fn wanted_notices(&self, _character: EntityId) -> Vec<(EntityId, String, i64)> {
        Vec::new()
    }
    fn has_navy(&self, _state: EntityId) -> bool {
        false
    }
    fn police_authority(&self, station: EntityId) -> EntityId {
        station
    }
    fn fines_owed(&self, _character: EntityId) -> i64 {
        0
    }
    fn port_presence(&self, _character: EntityId) -> Option<kernel::PortPresence> {
        None
    }
    /// The other played characters walking in the port the character walks in.
    fn players_in_port(&self, _character: EntityId) -> Vec<kernel::PortPlayer> {
        Vec::new()
    }
    fn crew_invitation(&self, _character: EntityId) -> Option<kernel::InvitationView> {
        None
    }
    fn is_crew_guest(&self, _character: EntityId) -> bool {
        false
    }
    /// The name of `other`, when `vessel` hears it by radio.
    fn heard_by_radio(&self, _vessel: EntityId, _other: EntityId) -> Option<String> {
        None
    }
    /// Proper noun of a character (world data, not translated).
    fn character_name(&self, _character: EntityId) -> Option<String> {
        None
    }
    fn is_played(&self, _character: EntityId) -> bool {
        false
    }

    fn uniform_available(&self, _victim: EntityId) -> bool {
        false
    }
    fn uniform_inventory(&self, _character: EntityId) -> Vec<(u64, String, String)> {
        Vec::new()
    }
    /// Items carried by the character, as (item, item type).
    fn carried_items(&self, _character: EntityId) -> Vec<(u64, u64)> {
        Vec::new()
    }
    /// Items on the floor of the character's room, as (item, item type).
    fn floor_items(&self, _character: EntityId) -> Vec<(u64, u64)> {
        Vec::new()
    }
    /// The floor the character stands on: its room aboard or the port module it reported.
    fn floor_of(&self, _character: EntityId) -> Option<kernel::ItemLocation> {
        None
    }
    /// The initial uniform of a crew member of the character's vessel, by crew number.
    fn crew_uniform_item(&self, _character: EntityId, _member: u64) -> Option<kernel::ItemId> {
        None
    }
    /// The initial uniform of a station character, by station handle.
    fn station_uniform_item(&self, _character: EntityId, _handle: u64) -> Option<kernel::ItemId> {
        None
    }
    /// The uniform a handle of `uniform_inventory` names; `Some(None)` for civilian clothing.
    fn uniform_choice(&self, _character: EntityId, _handle: u64) -> Option<Option<kernel::ItemId>> {
        None
    }
    fn openable_services(&self, _character: EntityId) -> Vec<String> {
        Vec::new()
    }
    fn hand_items(&self, _character: EntityId) -> Vec<(u64, Vec<String>)> {
        Vec::new()
    }
    /// Catalogue type of every item `character` carries.
    fn carried_item_types(&self, _character: EntityId) -> Vec<u64> {
        Vec::new()
    }
    fn worn_uniform_display(&self, _character: EntityId) -> Option<(String, String)> {
        None
    }
    /// Distance in metres between two places at `time_ms`, when the world can tell it.
    fn distance_between(&self, _from: EntityId, _to: EntityId, _time_ms: i64) -> Option<i64> {
        None
    }
    /// Proper noun of a place, for the views that name a station (world data, not translated).
    fn place_name(&self, _place: EntityId) -> Option<String> {
        None
    }
    fn quests(&self) -> Option<kernel::Quests> {
        None
    }
    /// What a request asks for and gives, for the character.
    fn quest_terms(&self, _character: EntityId, _request: EntityId) -> QuestTerms {
        QuestTerms::default()
    }
    fn in_station_port(&self, _character: EntityId, _station: EntityId) -> bool {
        false
    }

    /// How many personal items a character carries and a locker holds, if the world says so.
    fn personal_item_limits(&self) -> Option<kernel::ItemLimits> {
        None
    }

    /// Everything the shops of the ports sell.
    fn personal_item_offers(&self) -> Vec<(u64, kernel::ItemOffer)> {
        Vec::new()
    }

    /// Everything the shipyards of the ports sell.
    fn vessel_offers(&self) -> Vec<kernel::VesselOfferView> {
        Vec::new()
    }

    /// What the shipyards of a station can fit to the vessel a character owns and commands there.
    fn equipment_offers_at(
        &self,
        _character: EntityId,
        _station: EntityId,
    ) -> Vec<kernel::EquipmentOfferView> {
        Vec::new()
    }

    /// What the parts of the character's vessel change to a fight, aboard it only.
    fn fittings_aboard(&self, _character: EntityId) -> Option<kernel::Fittings> {
        None
    }

    /// End of the shipyard's work on the character's vessel, while it lasts.
    fn fitting_until(&self, _character: EntityId, _tick: u64) -> Option<u64> {
        None
    }

    /// The vessels a character owns among those moored at a station.
    fn vessels_owned_at(
        &self,
        _character: EntityId,
        _station: EntityId,
    ) -> Vec<kernel::DockedVesselView> {
        Vec::new()
    }

    /// Effective geometry of a place after materialization, if it has one.
    fn place_layout(&self, _place: EntityId) -> Option<String> {
        None
    }

    /// The same geometry, already read: for the views sent at every tick.
    fn place_plan(&self, _place: EntityId) -> Option<&serde_json::Value> {
        None
    }

    /// Records a generated plan as a world fact, once for this place.
    fn materialize_place_layout(
        &mut self,
        _tick: u64,
        _place: EntityId,
        _generator_version: String,
        _layout_json: String,
    ) -> Result<(), String> {
        Err("places.materialization_unsupported".into())
    }
    /// Catalogue key of a good's designation, translated by the client (A12).
    fn good_designation(&self, _good: i64) -> Option<String> {
        None
    }
    /// Catalogue key of a good's unit, translated by the client (A12).
    fn good_unit(&self, _good: i64) -> Option<String> {
        None
    }
    /// The own balance and what can be spent, in thousandths of a credit; a world without
    /// credit has no account to read.
    fn balance_view(&self, _character: EntityId) -> Result<(i64, i64), QueryRefusal> {
        Err(QueryRefusal::NoAccount)
    }
    /// Designation key and display scale of the unit the accounts use (A12).
    fn credit_unit(&self) -> Option<(String, i64)> {
        None
    }
    /// The logbook the character holds the rights of: the default of an intent without logbook.
    fn logbook_held_by(&self, character: EntityId) -> Option<EntityId>;
    /// The image of the onboard radar of the character (`specs/noyau/radar-de-bord.md`). A world
    /// without radar shows none.
    fn radar(&self, _character: EntityId, _time_ms: i64) -> RadarImage {
        RadarImage::Unavailable
    }
    /// Where a character stands aboard (`specs/noyau/presence-a-bord.md`). A world without
    /// presence has nobody aboard.
    fn room_of(&self, _character: EntityId) -> RoomOf {
        RoomOf::NotAboard
    }
    /// The access regime of the vessel carrying `character`.
    fn vessel_state(&self, _character: EntityId) -> Option<kernel::VesselState> {
        None
    }
    fn dock_of(&self, _vessel: EntityId) -> Option<u32> {
        None
    }
    /// Vessels present at numbered docks of one place; no synthetic traffic.
    fn docked_vessels_at(&self, _station: EntityId) -> Vec<kernel::DockedVesselView> {
        Vec::new()
    }
    /// The key of what a crew member does at `tick`: the kind of its order, else the activity
    /// of its routine (specs/noyau/marche-de-l-equipage.md, section 3.1). A world without
    /// routine gives none.
    fn activity(&self, _character: EntityId, _tick: u64) -> Option<String> {
        None
    }
    /// What is said aboard `vessel` at `tick` (`specs/noyau/paroles-de-l-equipage.md`,
    /// section 3.4), deduced since `memory` last heard. A world without speech says nothing.
    fn speech(
        &self,
        _vessel: EntityId,
        _tick: u64,
        _memory: &mut kernel::SpeechMemory,
    ) -> Vec<kernel::Utterance> {
        Vec::new()
    }
    /// The pilot's image of the character (`specs/noyau/vue-pilote.md`, section 3.3). A world
    /// without radar convention shows none.
    fn pilot_view(&self, _character: EntityId, _time_ms: i64) -> PilotView {
        PilotView::Unavailable
    }
    fn pilot_route_decisions(
        &self,
        _character: EntityId,
        _time_ms: i64,
    ) -> Option<Vec<kernel::NavigationRouteDecision>> {
        None
    }
    /// The systems projection of the vessel carrying the character, independent of room.
    fn systems_view(&self, _character: EntityId, _time_ms: i64) -> PilotView {
        PilotView::Unavailable
    }
    /// The bodies of the sky (`specs/noyau/vue-pilote.md`, section 3.2), read once when the
    /// server starts: those its FactLog defines.
    fn sky(&self) -> Vec<SkyBody> {
        self.fact_log().map(sky_bodies).unwrap_or_default()
    }
    /// The stations with a dock (`specs/noyau/ordre-de-depart.md`, section 3.3), read once when
    /// the server starts. A world without docks lists none.
    fn docks(&self) -> Vec<SkyDock> {
        Vec::new()
    }
    /// The bodies without establishment a vessel can orbit (`specs/noyau/mise-en-orbite.md`,
    /// section 3.1), read once when the server starts.
    fn orbits(&self) -> Vec<SkyOrbit> {
        Vec::new()
    }
}

/// The bodies of the sky (`specs/noyau/vue-pilote.md`, section 3.2), read from their
/// definition facts, in the order of the FactLog: centres by their label key.
pub fn sky_bodies(log: &kernel::FactLog) -> Vec<SkyBody> {
    let defined: Vec<(&str, &str, &FactPayload)> = log
        .iter()
        .filter_map(|f| match f.payload() {
            p @ FactPayload::SpaceBodyDefined {
                body, designation, ..
            } => Some((body.as_str(), designation.as_str(), p)),
            _ => None,
        })
        .collect();
    let key = |id: &str| {
        defined
            .iter()
            .find(|(body, _, _)| *body == id)
            .map(|(_, designation, _)| (*designation).to_owned())
    };
    defined
        .iter()
        .filter_map(|(_, designation, payload)| match payload {
            FactPayload::SpaceBodyDefined {
                mean_radius_m,
                central_body,
                orbit_radius_m,
                mean_motion_ndeg_per_day,
                initial_phase_ndeg,
                rotation_initial_ndeg,
                rotation_ndeg_per_day,
                ..
            } => Some(SkyBody {
                body: (*designation).to_owned(),
                radius_m: *mean_radius_m,
                centre: central_body.as_deref().and_then(key),
                orbit_radius_m: *orbit_radius_m,
                mean_motion_ndeg_per_day: *mean_motion_ndeg_per_day,
                initial_phase_ndeg: *initial_phase_ndeg,
                rotation_initial_ndeg: *rotation_initial_ndeg,
                rotation_ndeg_per_day: *rotation_ndeg_per_day,
            }),
            _ => None,
        })
        .collect()
}

/// Server time to world time: one region tick lasts `region_tick_ms` of server clock, and world
/// time runs `k` times faster (decision `valeur-de-k`).
/// Both values come from the world data (`world::read_time`), never from the code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldTime {
    pub k: u64,
    pub region_tick_ms: u64,
}

impl From<world::TimeParameters> for WorldTime {
    fn from(p: world::TimeParameters) -> Self {
        WorldTime {
            k: p.k,
            region_tick_ms: p.region_tick_ms,
        }
    }
}

impl WorldTime {
    /// Simulated milliseconds at an arbitrary monotonic server-clock reading. Business ticks
    /// remain minute-sized; projections may use this finer clock without advancing the world.
    pub fn simulation_ms(&self, now_ms: u64) -> Option<u64> {
        kernel::real_to_world_ms(now_ms, self.k)
            .ok()
            .and_then(|time| u64::try_from(time).ok())
    }

    /// Local tick for a server clock reading. The clock is read here, at the server boundary,
    /// never in the kernel: the real duration is converted with `k` (`real_to_world_ms`), then the
    /// tick is the integer division by the tick duration (`region_tick`). A reading beyond the
    /// 64-bit world time saturates at `u64::MAX`.
    pub fn tick_at(&self, now_ms: u64) -> u64 {
        let Ok(duration) = kernel::TickDuration::new(self.region_tick_ms) else {
            return u64::MAX;
        };
        kernel::real_to_world_ms(now_ms, self.k)
            .and_then(|ms| kernel::region_tick(kernel::WorldTime(ms), duration))
            .unwrap_or(u64::MAX)
    }
}

impl WorldPort for Kernel {
    fn last_fact_tick(&self) -> u64 {
        Kernel::fact_log(self)
            .iter()
            .last()
            .map_or(0, kernel::Fact::tick)
    }

    fn fact_log(&self) -> Option<&kernel::FactLog> {
        Some(Kernel::fact_log(self))
    }

    fn controlled_character(&self, account: &str) -> Option<EntityId> {
        Kernel::controlled_character(self, account)
    }
    fn name_characters_after(&mut self, accounts: BTreeSet<String>) {
        Kernel::name_characters_after(self, accounts);
    }

    fn welcome(&mut self, tick: u64, account: &str, world: &[FactPayload]) -> Result<bool, String> {
        match Kernel::welcome(self, tick, account, world) {
            Ok(_) => Ok(true),
            Err(ArrivalError::Log(FactLogError::TickClosed)) => Ok(false),
            Err(e) => Err(format!("world.arrival_refused {e:?}")),
        }
    }

    fn initial_affiliation_display_of(&self, character: EntityId) -> Option<(String, String)> {
        Kernel::initial_affiliation_display_of(self, character)
    }

    fn intent_status(&self, intent: &Intent) -> PortStatus {
        match Kernel::intent_status(self, intent) {
            IntentStatus::Unknown => PortStatus::Unknown,
            IntentStatus::Same(_) => PortStatus::Same,
            IntentStatus::Different(_) => PortStatus::Different,
        }
    }

    fn submit_intent(&mut self, tick: u64, intent: &Intent) -> Result<(), IntentRejection> {
        Kernel::submit_intent(self, tick, intent).map(|_| ())
    }

    fn advance_to(&mut self, tick: u64) -> Result<Vec<&'static str>, String> {
        let reactions =
            Kernel::advance_to(self, tick).map_err(|e| format!("world.advance_failed {e:?}"))?;
        Ok(reactions
            .errors
            .iter()
            .map(|e| e.cause.code())
            .chain(reactions.refusals.iter().map(|r| r.code()))
            .collect())
    }

    fn next_interactive_due_ms(&self) -> Option<i64> {
        Kernel::next_interactive_due_ms(self)
    }

    fn advance_interactive_to(&mut self, world_ms: i64) -> Result<bool, String> {
        Kernel::advance_interactive_to(self, world_ms)
            .map_err(|e| format!("world.interactive_advance_failed {e:?}"))
    }

    fn advance_port_police(&mut self, tick: u64, time: WorldTime) -> Result<(), String> {
        Kernel::advance_port_police(self, tick, time.k, time.region_tick_ms)
            .map_err(|e| format!("world.port_police_failed {e:?}"))
    }

    fn read_logbook(
        &self,
        reader: EntityId,
        logbook: Option<EntityId>,
    ) -> Result<LogbookView, QueryRefusal> {
        Kernel::read_logbook(self, reader, logbook)
    }

    fn where_am_i(&self, character: EntityId) -> Result<PositionView, QueryRefusal> {
        Kernel::where_am_i(self, character)
    }

    fn macroscopic_projection(
        &self,
        character: EntityId,
    ) -> Result<kernel::MacroscopicProjection, QueryRefusal> {
        Kernel::macroscopic_projection(self, character)
    }

    fn stations(&self) -> Vec<(EntityId, String)> {
        Kernel::stations(self)
    }

    fn macroscopic_projection_at_place(
        &self,
        place: EntityId,
    ) -> Result<kernel::MacroscopicProjection, QueryRefusal> {
        Kernel::macroscopic_projection_at_place(self, place)
    }

    fn vessel_view(&self, character: EntityId) -> Result<VesselView, QueryRefusal> {
        Kernel::vessel_view(self, character)
    }

    fn personal_storage_view(
        &self,
        character: EntityId,
    ) -> Result<Vec<kernel::PersonalItemInstance>, QueryRefusal> {
        Kernel::personal_storage_view(self, character)
    }

    fn personal_storage_equipped(
        &self,
        character: EntityId,
    ) -> Result<Option<kernel::ItemId>, QueryRefusal> {
        Kernel::personal_storage_equipped(self, character)
    }

    fn personal_item_equipable(&self, item_type: kernel::ItemTypeId) -> bool {
        Kernel::personal_item_equipable(self, item_type)
    }

    fn local_delivery_contracts(&self, station: EntityId) -> Vec<kernel::DeliveryContract> {
        Kernel::local_delivery_contracts(self, station)
    }

    fn trade_factions_at(&self, station: EntityId, tick: u64) -> Vec<kernel::TradeFactionView> {
        Kernel::trade_factions_at(self, station, tick)
    }

    fn delivery_contracts_for_character(
        &self,
        character: EntityId,
    ) -> Result<Vec<kernel::DeliveryContract>, QueryRefusal> {
        Kernel::visible_delivery_contracts(self, character)
    }
    fn delivery_station_for_character(
        &self,
        character: EntityId,
    ) -> Result<EntityId, QueryRefusal> {
        Kernel::delivery_station_for_character(self, character)
    }

    fn stations_with_offers(&self) -> BTreeSet<EntityId> {
        Kernel::stations_with_offers(self)
    }

    fn counter_commission_rate(&self, character: EntityId, station: EntityId, tick: u64) -> i64 {
        Kernel::counter_commission_rate(self, character, station, tick)
    }

    fn offer_quote(
        &self,
        character: EntityId,
        offer: EntityId,
        tick: u64,
    ) -> Option<kernel::OfferQuote> {
        Kernel::offer_quote(self, character, offer, tick)
    }

    fn delivery_schedule(&self, contract: EntityId) -> Option<kernel::ContractSchedule> {
        Kernel::delivery_schedule(self, contract)
    }

    fn delivery_progress(&self, contract: EntityId) -> (i64, Option<u64>) {
        Kernel::delivery_progress(self, contract)
    }

    fn delivery_issuer(&self, contract: EntityId) -> Option<EntityId> {
        Kernel::delivery_issuer(self, contract)
    }

    fn station_counter(&self, station: EntityId) -> Option<EntityId> {
        Kernel::station_counter(self, station)
    }

    fn clerk_hp(&self, counter: EntityId) -> Option<u32> {
        Kernel::clerk_hp(self, counter)
    }

    fn clerk_dead_at(&self, counter: EntityId) -> Option<u64> {
        Kernel::clerk_dead_at(self, counter)
    }
    fn faction_clerk(&self, counter: EntityId, issuer: EntityId) -> Option<(u32, Option<u64>)> {
        Kernel::faction_clerk(self, counter, issuer)
    }
    fn door_conditions(&self, character: EntityId, station: bool) -> Vec<kernel::DoorCondition> {
        Kernel::door_conditions(self, character, station)
    }
    fn contact_states(&self, character: EntityId, tick: u64) -> Vec<kernel::ContactState> {
        Kernel::contact_states(self, character, tick)
    }

    fn police_bail_amount(&self, station: EntityId) -> Option<i64> {
        Kernel::police_bail_amount(self, station)
    }
    fn character_cuffed(&self, character: EntityId) -> bool {
        self.character_cuffed(character)
    }
    fn crew_hp(&self, character: EntityId) -> Option<u32> {
        Kernel::crew_hp(self, character)
    }

    fn crew_dead_at(&self, character: EntityId) -> Option<u64> {
        Kernel::crew_dead_at(self, character)
    }

    fn interception_of(&self, character: EntityId, tick: u64) -> Option<kernel::InterceptionView> {
        Kernel::interception_of(self, character, tick)
    }
    fn is_contract_reserved(&self, character: EntityId, contract: EntityId) -> bool {
        Kernel::is_contract_reserved(self, character, contract)
    }
    fn needs_of(&self, character: EntityId, tick: u64) -> Option<kernel::NeedsView> {
        Kernel::needs_of(self, character, tick)
    }

    fn present_characters(&self) -> Vec<EntityId> {
        Kernel::present_characters(self)
    }

    fn recovers_at(&self, character: EntityId) -> Option<u64> {
        Kernel::recovers_at(self, character)
    }

    fn characters_at(&self, place: EntityId) -> Vec<(EntityId, String)> {
        Kernel::characters_at(self, place)
    }

    fn port_hall_passer_count(&self, station: EntityId) -> u32 {
        Kernel::port_hall_passer_count(self, station)
    }
    fn port_public_hall(&self, station: EntityId) -> u32 {
        Kernel::port_public_hall(self, station)
    }
    fn port_passer_slots(&self, station: EntityId) -> Vec<(u32, u32)> {
        Kernel::port_passer_slots(self, station)
    }

    fn port_victims(&self, station: EntityId) -> Vec<kernel::PortVictim> {
        Kernel::port_victims(self, station)
    }

    fn port_latest_shot(&self, station: EntityId) -> Option<kernel::PortShot> {
        Kernel::port_latest_shot(self, station)
    }
    fn port_police(&self, station: EntityId) -> Option<kernel::PortPolice> {
        Kernel::port_police(self, station)
    }
    fn police_gravity(&self, station: EntityId) -> Option<kernel::Gravity> {
        Kernel::police_gravity(self, station)
    }
    fn port_closed_until(&self, station: EntityId, character: EntityId) -> Option<u64> {
        Kernel::port_closed_until(self, station, character)
    }
    fn police_seen(&self, station: EntityId) -> Vec<(u64, EntityId, String)> {
        Kernel::police_seen(self, station)
    }
    fn wanted_notices(&self, character: EntityId) -> Vec<(EntityId, String, i64)> {
        Kernel::wanted_notices(self, character)
    }
    fn has_navy(&self, state: EntityId) -> bool {
        Kernel::has_navy(self, state)
    }
    fn police_authority(&self, station: EntityId) -> EntityId {
        Kernel::police_authority(self, station)
    }
    fn fines_owed(&self, character: EntityId) -> i64 {
        Kernel::fines_owed(self, character)
    }
    fn port_presence(&self, character: EntityId) -> Option<kernel::PortPresence> {
        self.port_presence(character)
    }
    fn players_in_port(&self, character: EntityId) -> Vec<kernel::PortPlayer> {
        Kernel::players_in_port(self, character)
    }
    fn crew_invitation(&self, character: EntityId) -> Option<kernel::InvitationView> {
        Kernel::crew_invitation(self, character)
    }
    fn is_crew_guest(&self, character: EntityId) -> bool {
        Kernel::is_crew_guest(self, character)
    }
    fn heard_by_radio(&self, vessel: EntityId, other: EntityId) -> Option<String> {
        Kernel::heard_by_radio(self, vessel, other).map(Into::into)
    }
    fn character_name(&self, character: EntityId) -> Option<String> {
        Kernel::character_name(self, character).map(Into::into)
    }
    fn is_played(&self, character: EntityId) -> bool {
        Kernel::is_played(self, character)
    }

    fn uniform_available(&self, victim: EntityId) -> bool {
        Kernel::uniform_available(self, victim)
    }

    fn hand_items(&self, character: EntityId) -> Vec<(u64, Vec<String>)> {
        self.personal_items()
            .carried_actions(character)
            .into_iter()
            .map(|(item, actions)| (item.0, actions.into_iter().map(str::to_string).collect()))
            .collect()
    }

    fn openable_services(&self, character: EntityId) -> Vec<String> {
        self.personal_items()
            .openable_services(character)
            .into_iter()
            .collect()
    }

    fn carried_item_types(&self, character: EntityId) -> Vec<u64> {
        self.carried_items(character)
            .into_iter()
            .map(|(_, item_type)| item_type)
            .collect()
    }

    fn carried_items(&self, character: EntityId) -> Vec<(u64, u64)> {
        self.personal_items()
            .instances()
            .filter(|instance| instance.location == kernel::ItemLocation::Carried(character))
            .map(|instance| (instance.id.0, instance.item_type.0))
            .collect()
    }

    fn floor_of(&self, character: EntityId) -> Option<kernel::ItemLocation> {
        Kernel::floor_of(self, character)
    }

    fn floor_items(&self, character: EntityId) -> Vec<(u64, u64)> {
        Kernel::floor_items(self, character)
            .into_iter()
            .map(|instance| (instance.id.0, instance.item_type.0))
            .collect()
    }

    fn crew_uniform_item(&self, character: EntityId, member: u64) -> Option<kernel::ItemId> {
        Kernel::crew_uniform_item(self, character, member)
    }

    fn station_uniform_item(&self, character: EntityId, handle: u64) -> Option<kernel::ItemId> {
        Kernel::station_uniform_item(self, character, handle)
    }

    fn uniform_choice(&self, character: EntityId, handle: u64) -> Option<Option<kernel::ItemId>> {
        Kernel::uniform_choice(self, character, handle)
    }

    fn uniform_inventory(&self, character: EntityId) -> Vec<(u64, String, String)> {
        Kernel::uniform_inventory(self, character)
            .into_iter()
            .enumerate()
            .filter_map(|(index, id)| {
                Kernel::uniform_appearance(self, id)
                    .map(|(name, kind)| (index as u64 + 1, name, kind))
            })
            .collect()
    }

    fn worn_uniform_display(&self, character: EntityId) -> Option<(String, String)> {
        Some(
            Kernel::worn_uniform(self, character)
                .and_then(|id| Kernel::uniform_appearance(self, id))
                .unwrap_or_default(),
        )
    }

    fn known_prices(&self, character: EntityId) -> Vec<(EntityId, i64, kernel::Reading)> {
        Kernel::known_prices(self, character)
    }

    fn price_readings(
        &self,
        character: EntityId,
        station: EntityId,
        good: i64,
    ) -> Vec<kernel::Reading> {
        Kernel::price_readings(self, character, station, good)
    }

    fn distance_between(&self, from: EntityId, to: EntityId, time_ms: i64) -> Option<i64> {
        Kernel::distance_between(self, from, to, time_ms).ok()
    }

    fn place_name(&self, place: EntityId) -> Option<String> {
        Kernel::place_name(self, place).map(String::from)
    }
    fn quests(&self) -> Option<kernel::Quests> {
        let quests = Kernel::quests(self);
        quests.requests().next().map(|_| quests.clone())
    }
    fn quest_terms(&self, character: EntityId, request: EntityId) -> QuestTerms {
        QuestTerms {
            wanted: self.quest_wanted(request),
            target: self.quest_target(request),
            reward: self.quest_reward(request),
            ready: self.quest_item(character, request).is_some(),
        }
    }
    fn in_station_port(&self, character: EntityId, station: EntityId) -> bool {
        Kernel::in_station_port(self, character, station)
    }

    fn personal_item_limits(&self) -> Option<kernel::ItemLimits> {
        self.personal_items().limits()
    }

    fn personal_item_offers(&self) -> Vec<(u64, kernel::ItemOffer)> {
        self.personal_items()
            .offers()
            .map(|(id, offer)| (id, offer.clone()))
            .collect()
    }

    fn vessel_offers(&self) -> Vec<kernel::VesselOfferView> {
        self.vessel_offer_views()
    }

    fn equipment_offers_at(
        &self,
        character: EntityId,
        station: EntityId,
    ) -> Vec<kernel::EquipmentOfferView> {
        self.equipment_offer_views(character, station)
    }

    fn fittings_aboard(&self, character: EntityId) -> Option<kernel::Fittings> {
        Kernel::fittings_aboard(self, character)
    }

    fn fitting_until(&self, character: EntityId, tick: u64) -> Option<u64> {
        Kernel::fitting_until(self, character, tick)
    }

    fn vessels_owned_at(
        &self,
        character: EntityId,
        station: EntityId,
    ) -> Vec<kernel::DockedVesselView> {
        self.vessels_owned_at(character, station)
    }

    fn place_layout(&self, place: EntityId) -> Option<String> {
        Kernel::place_layout(self, place).map(|(_, json)| json.to_owned())
    }

    fn place_plan(&self, place: EntityId) -> Option<&serde_json::Value> {
        Kernel::place_plan(self, place)
    }

    fn materialize_place_layout(
        &mut self,
        tick: u64,
        place: EntityId,
        generator_version: String,
        layout_json: String,
    ) -> Result<(), String> {
        Kernel::materialize_place_layout(self, tick, place, generator_version, layout_json)
            .map(|_| ())
            .map_err(|error| format!("places.materialization_refused: {error:?}"))
    }

    fn good_designation(&self, good: i64) -> Option<String> {
        Kernel::good_designation(self, good).map(String::from)
    }

    fn good_unit(&self, good: i64) -> Option<String> {
        Kernel::good_unit(self, good).map(String::from)
    }

    fn balance_view(&self, character: EntityId) -> Result<(i64, i64), QueryRefusal> {
        Kernel::balance_view(self, character)
    }

    fn credit_unit(&self) -> Option<(String, i64)> {
        Kernel::credit_unit(self).map(|(designation, decimals)| (designation.to_owned(), decimals))
    }

    fn logbook_held_by(&self, character: EntityId) -> Option<EntityId> {
        Kernel::logbook_held_by(self, character)
    }

    fn radar(&self, character: EntityId, time_ms: i64) -> RadarImage {
        Kernel::radar(self, character, time_ms)
    }

    fn room_of(&self, character: EntityId) -> RoomOf {
        Kernel::room_of(self, character)
    }

    fn vessel_state(&self, character: EntityId) -> Option<kernel::VesselState> {
        let RoomOf::InRoom { vessel, .. } = Kernel::room_of(self, character) else {
            return None;
        };
        Kernel::vessel_state(self, vessel).ok()
    }

    fn dock_of(&self, vessel: EntityId) -> Option<u32> {
        Kernel::dock_of(self, vessel)
    }

    fn docked_vessels_at(&self, station: EntityId) -> Vec<kernel::DockedVesselView> {
        Kernel::docked_vessels_at(self, station)
    }

    fn activity(&self, character: EntityId, tick: u64) -> Option<String> {
        if self.crew_hp(character) == Some(0) {
            return None;
        }
        if let kernel::CrewState::Order { kind, .. } = Kernel::crew_state(self, character) {
            return serde_json::to_value(kind)
                .ok()
                .and_then(|key| key.as_str().map(str::to_owned));
        }
        Kernel::routine_of(self, character, tick).map(|at| at.activity)
    }

    fn speech(
        &self,
        vessel: EntityId,
        tick: u64,
        memory: &mut kernel::SpeechMemory,
    ) -> Vec<kernel::Utterance> {
        Kernel::speech(self, vessel, tick, Kernel::fact_log(self).facts(), memory)
    }

    fn pilot_view(&self, character: EntityId, time_ms: i64) -> PilotView {
        Kernel::pilot_view(self, character, time_ms)
    }

    fn pilot_route_decisions(
        &self,
        character: EntityId,
        time_ms: i64,
    ) -> Option<Vec<kernel::NavigationRouteDecision>> {
        Kernel::pilot_route_decisions(self, character, time_ms)
    }

    fn systems_view(&self, character: EntityId, time_ms: i64) -> PilotView {
        Kernel::systems_view(self, character, time_ms)
    }

    fn docks(&self) -> Vec<SkyDock> {
        Kernel::docks(self)
            .into_iter()
            .map(|(place, name, body)| SkyDock {
                name,
                body,
                stand: Kernel::stand(self, place).map(|(aligned, distance_m, angle_ndeg)| {
                    DockStand {
                        aligned,
                        distance_m,
                        angle_ndeg,
                    }
                }),
                latitude_ndeg: None,
                prohibited: Kernel::prohibited_goods(self, place)
                    .into_iter()
                    .filter_map(|good| WorldPort::good_designation(self, good))
                    .collect(),
            })
            .collect()
    }

    fn orbits(&self) -> Vec<SkyOrbit> {
        Kernel::orbits(self)
            .into_iter()
            .map(|(_, body, [lowest_m, highest_m, gm])| SkyOrbit {
                body,
                lowest_m,
                highest_m,
                gm_micro_km3_s2: gm,
            })
            .collect()
    }
}

/// How many stations a counter without offers names.
const NAMED_STATIONS: usize = 3;

/// The nearest stations where offers wait, when none waits at `station`.
pub fn nearest_offers(
    port: &dyn WorldPort,
    station: EntityId,
    time_ms: i64,
) -> Vec<OfferingStation> {
    let offering = port.stations_with_offers();
    if offering.contains(&station) {
        return Vec::new();
    }
    let mut nearest: Vec<OfferingStation> = offering
        .into_iter()
        .filter_map(|other| {
            Some(OfferingStation {
                station: other.0,
                name: port.place_name(other)?,
                distance: port.distance_between(station, other, time_ms)?,
            })
        })
        .collect();
    nearest.sort_by_key(|other| (other.distance, other.station));
    nearest.truncate(NAMED_STATIONS);
    nearest
}
