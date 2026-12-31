//! Message types, independent of the wire format (specs/noyau/squelette-protocole.md, sections 2-4).
//!
//! No displayable text: identifiers and parameters only (A12).

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The version of the protocol a program speaks, drawn from this file as it was built: a game and a
/// server built from different messages share none, and `hello` is refused rather than half read.
pub const VERSION: u32 = fingerprint(include_bytes!("message.rs"));

/// FNV-1a of `bytes`; never 0.
const fn fingerprint(bytes: &[u8]) -> u32 {
    let mut found: u32 = 0x811c_9dc5;
    let mut at = 0;
    while at < bytes.len() {
        found = (found ^ bytes[at] as u32).wrapping_mul(0x0100_0193);
        at += 1;
    }
    if found == 0 { 1 } else { found }
}

/// Closed list of protocol and authentication refusal reasons.
pub mod reason {
    pub const UNSUPPORTED_VERSION: &str = "protocol.unsupported_version";
    pub const UNSUPPORTED_FORMAT: &str = "protocol.unsupported_format";
    pub const MALFORMED: &str = "protocol.malformed";
    pub const INTENT_ID_REUSED: &str = "protocol.intent_id_reused";
    pub const UNKNOWN_DEVICE: &str = "auth.unknown_device";
    pub const BAD_CHALLENGE: &str = "auth.bad_challenge";
    pub const BAD_PROOF: &str = "auth.bad_proof";
    pub const REPLAYED_COUNTER: &str = "auth.replayed_counter";
    pub const NO_CHARACTER: &str = "auth.no_character";
    pub const OFFER_MISMATCH: &str = "auth.offer_mismatch";
    pub const VESSEL_NOT_ABOARD: &str = "vessel.not_aboard";
    pub const VESSEL_INCOMPLETE: &str = "vessel.incomplete";
    pub const SYSTEM_NOT_ABOARD: &str = "system.not_aboard";
    pub const SYSTEM_UNKNOWN_TARGET: &str = "system.unknown_target";
    pub const SYSTEM_UNKNOWN_VALUE: &str = "system.unknown_value";
    pub const SYSTEM_MALFORMED: &str = "system.malformed";

    /// Every reason above, for the clients that must translate them all.
    pub const ALL: [&str; 16] = [
        UNSUPPORTED_VERSION,
        UNSUPPORTED_FORMAT,
        MALFORMED,
        INTENT_ID_REUSED,
        UNKNOWN_DEVICE,
        BAD_CHALLENGE,
        BAD_PROOF,
        REPLAYED_COUNTER,
        NO_CHARACTER,
        OFFER_MISMATCH,
        VESSEL_NOT_ABOARD,
        VESSEL_INCOMPLETE,
        SYSTEM_NOT_ABOARD,
        SYSTEM_UNKNOWN_TARGET,
        SYSTEM_UNKNOWN_VALUE,
        SYSTEM_MALFORMED,
    ];
}

/// Step 1, client to server. Always JSON (bootstrap format).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hello {
    /// Always `hello`; an explicit field because `deny_unknown_fields` and a struct-level `tag`
    /// do not combine in serde (the tag is then rejected as an unknown field).
    #[serde(rename = "type")]
    pub kind: HelloMarker,
    pub versions: Vec<u32>,
    pub formats: Vec<String>,
    /// Device public key, base64url.
    pub device: String,
}

/// The literal string `"hello"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HelloMarker {
    #[serde(rename = "hello")]
    Hello,
}

/// Body of `auth.response`: the challenge, the device, and the offer repeated from `hello`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuthBody {
    pub challenge: String,
    pub device: String,
    pub versions: Vec<u32>,
    pub formats: Vec<String>,
}

/// The intent as the client describes it: no character, no origin, no auth (the server fills them).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntentBody {
    #[serde(rename = "type")]
    pub kind: String,
    pub type_version: u32,
    pub payload: Value,
}

/// Body of `intent.submit`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SubmitBody {
    pub request: u64,
    pub intent_id: String,
    pub intent: IntentBody,
}

/// Body of `query`: an enumeration on `view`. Without `logbook`, the logbook of which the
/// character holds the rights; with it, the designated logbook (subject to the reading rule).
/// Each variant carries `request`; `deny_unknown_fields` rejects any other field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "view", rename_all = "lowercase", deny_unknown_fields)]
pub enum QueryBody {
    Position {
        request: u64,
    },
    Logbook {
        request: u64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        logbook: Option<u64>,
    },
    Vessel {
        request: u64,
    },
    #[serde(rename = "delivery_contracts")]
    DeliveryContracts {
        request: u64,
    },
    #[serde(rename = "market_prices")]
    MarketPrices {
        request: u64,
    },
    /// The own balance of the character (`specs/noyau/vue-du-solde.md`).
    #[serde(rename = "balance")]
    Balance {
        request: u64,
    },
    #[serde(rename = "personal_items")]
    PersonalItems {
        request: u64,
    },
}

/// Body of `signal`: what a player's client tells the other players at hand, relayed as is and
/// never recorded: the steps of a walk, words, the course of a fight. The world does not depend
/// on it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignalBody {
    pub kind: SignalKind,
    pub payload: Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SignalKind {
    /// Where the character stands and where it walks.
    Move,
    /// Words said aloud.
    Say,
    /// The fight the captain's client runs, or the aim of the member at the turret.
    Combat,
}

/// What a signed message can be, with its body. The type name is the wire `type`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Signed {
    AuthResponse(AuthBody),
    IntentSubmit(SubmitBody),
    Query(QueryBody),
    Signal(SignalBody),
}

impl Signed {
    pub fn type_name(&self) -> &'static str {
        match self {
            Signed::AuthResponse(_) => "auth.response",
            Signed::IntentSubmit(_) => "intent.submit",
            Signed::Query(_) => "query",
            Signed::Signal(_) => "signal",
        }
    }

    /// The body as a JSON value (the part of the signed object under `body`).
    pub fn body_value(&self) -> Value {
        // Serializing plain structs of integers, strings and nested values cannot fail.
        match self {
            Signed::AuthResponse(b) => serde_json::to_value(b),
            Signed::IntentSubmit(b) => serde_json::to_value(b),
            Signed::Query(b) => serde_json::to_value(b),
            Signed::Signal(b) => serde_json::to_value(b),
        }
        .expect("message bodies always serialize")
    }

    /// Rebuilds a typed message from the wire `type` and `body`; `None` if either is unknown or malformed.
    pub fn from_parts(kind: &str, body: Value) -> Option<Signed> {
        match kind {
            "auth.response" => serde_json::from_value(body).ok().map(Signed::AuthResponse),
            "intent.submit" => serde_json::from_value(body).ok().map(Signed::IntentSubmit),
            "query" => serde_json::from_value(body).ok().map(Signed::Query),
            "signal" => serde_json::from_value(body).ok().map(Signed::Signal),
            _ => None,
        }
    }
}

/// Transport envelope received from the client after the connection step. `proof` is outside
/// the signed object. `deny_unknown_fields`: an extra field is `protocol.malformed`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Frame {
    #[serde(rename = "type")]
    pub kind: String,
    pub session: String,
    pub counter: u64,
    pub body: Value,
    /// Ed25519 signature, base64url.
    pub proof: String,
}

impl Frame {
    pub fn message(&self) -> Option<Signed> {
        Signed::from_parts(&self.kind, self.body.clone())
    }

    pub fn new(session: &str, counter: u64, message: &Signed, proof: String) -> Frame {
        Frame {
            kind: message.type_name().to_owned(),
            session: session.to_owned(),
            counter,
            body: message.body_value(),
            proof,
        }
    }
}

/// Author of a logbook entry in a view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Author {
    Character(CharacterAuthor),
    Robot(RobotMarker),
}

/// `{ "character": <id>, "name": <proper noun> }`; any other field is refused, so reading is
/// never ambiguous. The name is world data, not translated (A12).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CharacterAuthor {
    pub character: u64,
    pub name: String,
}

/// The literal string `"robot"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RobotMarker {
    #[serde(rename = "robot")]
    Robot,
}

/// Content of a logbook entry in a view: a claim, or a message identifier with parameters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Content {
    Claim(ClaimContent),
    Message(MessageContent),
}

/// `{ "claim": ... }` and nothing else.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClaimContent {
    pub claim: Claim,
}

/// `{ "message_id": ..., "params": ... }` and nothing else. An object carrying `claim` AND
/// `message_id` matches neither structure and is refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MessageContent {
    pub message_id: String,
    pub params: Value,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Claim {
    #[serde(rename = "type")]
    pub kind: String,
    pub params: Value,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub index: u64,
    pub category: String,
    pub tick: u64,
    pub author: Author,
    pub content: Content,
}

/// A property of the vessel in a view: its identifier, its label key, its unit, the value its
/// class declares when it declares one, and the value of the vessel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VesselProperty {
    pub property: String,
    pub designation: String,
    pub unit: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class_value: Option<i64>,
    pub value: i64,
}

/// An onboard system aboard the vessel in a view, counted by model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VesselSystem {
    pub onboard_system: String,
    pub designation: String,
    pub count: u32,
}

/// The onboard systems of one category in a view, in the order of the categories of the class.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VesselCategory {
    pub category: String,
    pub systems: Vec<VesselSystem>,
}

/// A module aboard the vessel in a view, counted by model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VesselModule {
    pub module: String,
    pub designation: String,
    pub count: u32,
}

/// A screen the vessel gives access to, and where it is consulted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VesselScreen {
    pub screen: String,
    pub designation: String,
    /// `bridge`, or the identifier of the module whose place holds the screen.
    pub r#where: String,
}

/// A piece of the deck plan: a module bay carries the module filling it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VesselPiece {
    pub piece: String,
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub module: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
}

/// The pieces of the vessel's class that depend on the state of the world, module bays filled.
/// No geometry: the client owns the shape of the deck (`specs/noyau/graphe-de-pont.md`, PG-I1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VesselPlan {
    pub pieces: Vec<VesselPiece>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrewMember {
    pub id: u64,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
}

/// The views the client can receive (schemas/views/). No fact, no fact identifier, no account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "view", rename_all = "lowercase")]
pub enum ViewContent {
    Position {
        place: u64,
        /// Proper noun of the place (world data, not translated); every place has one.
        name: String,
    },
    Logbook {
        entries: Vec<Entry>,
    },
    Vessel {
        vessel: u64,
        /// Proper noun of the vessel (world data, not translated).
        name: String,
        vessel_class: String,
        class_designation: String,
        module_places: u32,
        properties: Vec<VesselProperty>,
        categories: Vec<VesselCategory>,
        modules: Vec<VesselModule>,
        screens: Vec<VesselScreen>,
        #[serde(default)]
        crew: Vec<CrewMember>,
        /// Boxed: the plan outweighs every other variant of `ViewContent`.
        plan: Box<VesselPlan>,
    },
    #[serde(rename = "delivery_contracts")]
    DeliveryContracts {
        station: u64,
        /// The counter of that station, the place the character enters to see the offers
        /// (R5): absent when the station has none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        counter: Option<u64>,
        /// Tick of the snapshot (R12): the kernel checks again when the basket is submitted.
        tick: u64,
        /// Display scale of the credit, in decimals, as the world's unit declares it: the
        /// client converts a payment at that scale (A12, no world data in the client).
        payment_decimals: i64,
        /// Percentage the seller facing the character keeps of a contract accepted now.
        #[serde(default)]
        commission_rate: i64,
        contracts: Vec<DeliveryContract>,
        /// When no offer waits here: the nearest stations where some do, the nearest first.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        elsewhere: Vec<OfferingStation>,
    },
    /// The prices the character read (R9 to R11): never a true market line of another station.
    #[serde(rename = "market_prices")]
    MarketPrices {
        /// The station the character is at: its lines are the current local prices.
        station: u64,
        tick: u64,
        payment_decimals: i64,
        prices: Vec<PriceReading>,
    },
    /// The own balance of the character and what it can spend, in thousandths of a credit
    /// (`specs/noyau/vue-du-solde.md`, R2).
    #[serde(rename = "balance")]
    Balance {
        tick: u64,
        /// Display scale of the credit, in decimals, as the world's unit declares it.
        payment_decimals: i64,
        balance: i64,
        /// The balance less the deposits blocked on accepted parts.
        available: i64,
        /// Unpaid fines, taken as soon as the character can pay them.
        #[serde(default)]
        fines: i64,
    },
    #[serde(rename = "personal_items")]
    PersonalItems {
        items: Vec<PersonalItemEntry>,
        equipped: Option<u64>,
        /// How many items the character carries and its locker holds; absent when the world
        /// sets no limit.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        carried_capacity: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        locker_capacity: Option<u32>,
    },
}

/// A personal item sold in the shops of one function of a port.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShopOffer {
    pub offer: u64,
    /// Function of the port module or kiosk that sells it.
    pub shop: String,
    /// Translation key of the item's name.
    pub designation: String,
    pub sprite: String,
    pub price_credits: u64,
}

/// A vessel sold at the counter of one function of a port.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VesselOffer {
    pub offer: u64,
    pub shop: String,
    /// Translation key of the vessel class.
    pub vessel_class: String,
    pub length_m: u64,
    pub price_credits: u64,
}

/// A part sold at the counter of one function of a port and fitted to the character's vessel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EquipmentOffer {
    pub offer: u64,
    pub shop: String,
    /// Translation key of the part's name.
    pub designation: String,
    /// Parts fitted, one for each slot of the vessel.
    pub parts: u64,
    /// For all the parts, the former ones deducted.
    pub price_credits: u64,
    /// World time the vessel stays at its berth.
    pub fitting_ms: u64,
    pub changes: Vec<PropertyChange>,
}

/// A property of the vessel that new parts change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PropertyChange {
    pub designation: String,
    pub unit: String,
    pub before: i64,
    pub after: i64,
}

/// A vessel the character owns, moored at this port.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnedVessel {
    /// Handle to give back when taking its command.
    pub vessel: u64,
    pub name: String,
    pub vessel_class: String,
    pub dock: u32,
    /// The character commands it now.
    pub commanded: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonalItemEntry {
    pub id: u64,
    pub item_type: u64,
    pub location: PersonalItemLocation,
    pub quantity: u64,
    pub equipable: bool,
    /// Translation key of the item's name, from the object catalogue.
    #[serde(default)]
    pub designation: String,
    /// Sprite of the item, empty when it has none.
    #[serde(default)]
    pub sprite: String,
    /// Functions of the item that the client carries out, by their catalogue name.
    #[serde(default)]
    pub functions: Vec<String>,
    /// Every function of the item in the catalogue, with its parameters, to describe it.
    #[serde(default)]
    pub uses: Vec<ItemUse>,
    /// Whether the character owns the item: a parcel is carried for its requester.
    #[serde(default)]
    pub owned: bool,
}

/// One catalogue function of an item, by its catalogue name, with its parameters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemUse {
    pub name: String,
    #[serde(default)]
    pub params: std::collections::BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "holder", rename_all = "snake_case")]
pub enum PersonalItemLocation {
    Carried(u64),
    Locker(u64),
}

/// The last price the character read for a station and a good, with its tick and the series of
/// their readings of that pair, oldest first (R9, R10).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceReading {
    pub station: u64,
    /// Proper noun of the station (world data, not translated).
    pub station_name: String,
    pub good: i64,
    /// Catalogue key of the good's designation, translated by the client (A12).
    pub good_designation: String,
    /// Catalogue key of the good's unit, translated by the client (A12).
    pub unit: String,
    pub price: i64,
    /// Tick of the reading: a remote price is never shown as current (R10).
    pub read_at: u64,
    pub series: Vec<PricePoint>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PricePoint {
    pub tick: u64,
    pub price: i64,
}

/// A station where offers wait for a carrier, without their terms.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfferingStation {
    pub station: u64,
    /// Proper noun of the station (world data, not translated).
    pub name: String,
    /// Distance in metres at the view's tick.
    pub distance: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliveryContract {
    pub contract: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issuer: Option<u64>,
    pub destination: u64,
    /// Proper noun of the destination station (world data, not translated).
    pub destination_name: String,
    pub good: i64,
    /// Catalogue key of the good's designation, translated by the client (A12).
    pub good_designation: String,
    /// Catalogue key of the good's unit, translated by the client (A12).
    pub unit: String,
    pub quantity: i64,
    pub payment: i64,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vessel: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub container: Option<u64>,
    /// Station where the offer was published.
    pub origin: u64,
    /// Proper noun of the origin station (world data, not translated).
    #[serde(default)]
    pub origin_name: String,
    /// Counter of the destination station, where the goods are handed over.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_counter: Option<u64>,
    /// Terms of an open offer accepted at the view's tick (R7).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terms: Option<OfferTerms>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acceptance_deadline: Option<u64>,
    /// Distance in metres from the origin to the destination at the view's tick.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distance: Option<i64>,
    /// The client keeps this open offer for people it trusts more than the reader.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reserved: bool,
    /// Quantity unloaded at the destination so far (absent when nothing was received).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub received: Option<i64>,
    /// Tick by which an accepted contract must be delivered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_at: Option<u64>,
}

/// What accepting an open offer at the view's tick would commit to (R7).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfferTerms {
    /// Quantity still open.
    pub remainder: i64,
    pub deposit: i64,
    /// Fuel and port of arrival, once per contract whatever its quantity.
    #[serde(default)]
    pub trip_expense: i64,
    /// Per mille of what remains after the commission and the trip.
    #[serde(default)]
    pub crew_share: i64,
    pub due_at: u64,
    /// Thousandths of the payment per started late period.
    pub penalty_rate: i64,
    pub late_period: u64,
    pub max_late_periods: u64,
}

/// Server to client messages. A refusal carries its reason only (A15).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type")]
/// The wire variants are kept directly accessible to callers and serializers.
#[allow(clippy::large_enum_variant)]
pub enum ServerMessage {
    #[serde(rename = "hello.accepted")]
    HelloAccepted {
        version: u32,
        format: String,
        session: String,
        challenge: String,
    },
    #[serde(rename = "auth.accepted")]
    AuthAccepted {},
    #[serde(rename = "intent.result")]
    IntentResult {
        request: u64,
        outcome: Outcome,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
    },
    /// The refusal of a basket: every line with its verdict, to confirm again
    /// (`specs/noyau/comptoir-et-terminal-commercial.md`, R14). Nothing was created.
    #[serde(rename = "basket.revised")]
    BasketRevised {
        request: u64,
        lines: Vec<BasketLineReview>,
    },
    #[serde(rename = "view")]
    View {
        request: u64,
        #[serde(flatten)]
        content: ViewContent,
    },
    #[serde(rename = "refusal")]
    Refusal {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        request: Option<u64>,
        reason: String,
    },
    /// The image of the onboard radar at a tick, sent without request
    /// (specs/noyau/radar-de-bord.md, section 3.3). No entity identifier.
    #[serde(rename = "radar")]
    Radar {
        tick: u64,
        state: RadarState,
        blips: Vec<RadarBlip>,
    },
    /// The fixed port of the berth, sent once when a connection first sees this dock.
    #[serde(rename = "port_layout")]
    PortLayout {
        tick: u64,
        dock: u32,
        layout: serde_json::Value,
        /// What the shops of the port sell.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        shops: Vec<ShopOffer>,
        /// What the shipyards of the port sell.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        vessel_offers: Vec<VesselOffer>,
        /// What the shipyards of the port can fit to the character's vessel.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        equipment_offers: Vec<EquipmentOffer>,
        /// The character's own vessels moored here.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        owned_vessels: Vec<OwnedVessel>,
    },
    /// What the character perceives of its vessel at a tick, sent without request
    /// (specs/noyau/bord-du-vaisseau.md, section 3.1). No entity identifier.
    #[serde(rename = "aboard")]
    Aboard {
        tick: u64,
        /// World time of the tick, in milliseconds since tick 0: what a watch reads.
        world_time_ms: u64,
        state: AboardState,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        access: Option<AboardAccess>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        vessel_class: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        plan: Option<Box<VesselPlan>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        me: Option<Whereabouts>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        crew: Vec<CrewWhereabouts>,
        /// Individual station staff visible in the unified docked scene.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        station_npcs: Vec<StationNpc>,
        /// Anonymous slots in the port hall. Their numbers have local meaning only.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        passers: Vec<StationPasser>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        port_shot: Option<StationShot>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        port_police: Option<StationPolice>,
        /// The world time, in milliseconds, until which the port is closed to the character.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        port_closed_until_ms: Option<u64>,
        /// The authorities that want the character.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        wanted: Vec<WantedNotice>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        trade_counters: Vec<StationTradeCounter>,
        /// Doors out of order in the place or the vessel the character is in.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        doors: Vec<DoorState>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        contacts: Vec<ContactStatus>,
        /// Other vessels occupying numbered docks of the current establishment.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        docked_vessels: Vec<DockedVessel>,
        /// The station counter's clerk, when the vessel is at a station with a counter.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        clerk: Option<CounterClerk>,
        /// Containers and market lines available at the vessel's berth.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        cargo: Vec<PilotContainer>,
        /// The character's containers on the drop zone of the berth station
        /// (specs/noyau/conteneurs.md, R17).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        drop_zone: Vec<PilotContainer>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        market: Vec<AboardMarketLine>,
        /// State of the cargo ramp (0 closed, 1 opening, 2 open, 3 closing).
        #[serde(default, skip_serializing_if = "ramp_closed")]
        ramp: i64,
        /// The handling tasks running on the vessel.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        handling: Vec<HandlingTask>,
        /// What is said in the character's room at this tick
        /// (specs/noyau/paroles-de-l-equipage.md, section 3.4).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        speech: Vec<Utterance>,
        /// The personal parcel requests the character perceives in the hall and the quests it
        /// accepted (specs/noyau/quete-du-colis-personnel.md, QC-R6, QC-R7, section 4).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        quests: Vec<AboardQuest>,
        /// The attack the vessel undergoes and its damage (specs/noyau/interception.md,
        /// section 4).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        interception: Option<Interception>,
        /// What the vessel fights with beyond its first cannon; absent when it has nothing more.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        armament: Option<Armament>,
        /// End of the work the shipyard does on the vessel, in world time.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fitting_until_ms: Option<u64>,
        /// The other players at hand; absent when the character shares nothing with any.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        players: Option<Players>,
    },
    /// What another player at hand told its client to pass on (`SignalBody`).
    #[serde(rename = "signal")]
    Signal {
        /// Name of the character it comes from (world data, not translated).
        from: String,
        kind: SignalKind,
        payload: Value,
        /// Name of the vessel it was sent from, when it came by radio.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        vessel: Option<String>,
    },
    /// The bodies of the world and the pace of its time, sent once after the authentication
    /// (specs/noyau/vue-pilote.md, section 3.2): what the client places the bodies with.
    #[serde(rename = "sky")]
    Sky {
        /// World milliseconds per real millisecond (k).
        time_rate: u64,
        bodies: Vec<SkyBody>,
        /// The stations with a dock, by name (specs/noyau/ordre-de-depart.md, section 3.3).
        docks: Vec<SkyDock>,
        /// The bodies without establishment a vessel can orbit (specs/noyau/mise-en-orbite.md).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        orbits: Vec<SkyOrbit>,
    },
    /// The pilot's image at a tick, sent without request (specs/noyau/vue-pilote.md, section
    /// 3.3). No entity identifier.
    #[serde(rename = "pilot")]
    Pilot {
        tick: u64,
        state: PilotState,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        time_ms: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        frame: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        x_m: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        y_m: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        velocity_mm_s: Option<[i64; 2]>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        flight: Option<Box<PilotFlight>>,
        /// What PROP and DATA show (specs/noyau/mfd-pilote.md, section 3.1).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        vessel: Option<PilotVessel>,
        /// When a vessel nobody steers is braked off the ground, once announced
        /// (specs/noyau/pilotage-auto-manuel.md, section 4.5).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ground_ms: Option<i64>,
        /// The establishment left and the one reached, as the windshield shows them.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        establishments: Vec<PilotEstablishment>,
    },
    /// The onboard systems projection at a tick. It is independent of the room in which the
    /// character stands; the pilot view remains restricted to its own access rule.
    #[serde(rename = "systems")]
    Systems {
        tick: u64,
        state: PilotState,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        time_ms: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        frame: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        x_m: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        y_m: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        velocity_mm_s: Option<[i64; 2]>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        flight: Option<Box<PilotFlight>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        vessel: Option<PilotVessel>,
        radar: RadarState,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        blips: Vec<RadarBlip>,
    },
}

/// What shows of an establishment from outside (specs/noyau/vue-pilote.md, section 3.5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PilotEstablishment {
    pub name: String,
    pub inhabitants: i64,
    pub docks: u32,
    pub stocks: Vec<PilotStock>,
}

/// A good in store: its label key and how much of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PilotStock {
    pub good: String,
    pub stock_kg: i64,
}

/// The vessel of the character: masses in kg, thrust in N, exhaust velocity in m/s.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PilotVessel {
    pub name: String,
    pub class: String,
    pub fuel_kg: i64,
    pub tank_capacity_kg: i64,
    /// Fuel burnt per second at the class ceiling, in g/s.
    pub fuel_flow_g_s: i64,
    pub containers: Vec<PilotContainer>,
    pub modules: Vec<PilotModule>,
    /// Station where the vessel is moored or holding (specs/noyau/ordre-de-depart.md, 3.3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub berth: Option<String>,
    /// Whether the vessel is holding near `berth` instead of being moored there.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub holding: bool,
    /// The highest acceleration a departure order may ask.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_acceleration_mm_s2: Option<i64>,
    /// Jump reserve and its capacity, in metres (specs/noyau/saut-et-emergence.md, rule 3).
    #[serde(default)]
    pub jump_reserve_m: i64,
    #[serde(default)]
    pub jump_reserve_capacity_m: i64,
    /// Why a jump to the destination would be refused (specs/noyau/saut-et-emergence.md,
    /// rule 1 bis).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jump_hold: Option<String>,
    /// Where the vessel under way is bound for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination: Option<PilotDestination>,
    /// The jump under way, played over the windshield (specs/noyau/saut-et-emergence.md).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jump: Option<PilotJump>,
    /// The circle the vessel travels around a body, even before it reaches it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orbit: Option<PilotOrbit>,
    /// The circle the vessel holds around another under thrust.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub circle: Option<PilotCircle>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub propulsion: Vec<PropulsionEngine>,
    /// The vessels of the other players the data link reaches, nearest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<VesselLink>,
    /// The fuel a tanker can bring, or brings (specs/noyau/service-de-depannage.md, 3.11).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refuel: Option<Refuel>,
}

/// In flight: what a request for fuel would give, then the tanker on its way or alongside.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Refuel {
    /// `offered`, `coming` or `filling`.
    pub status: String,
    /// The tanker; absent from an offer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// When it arrives, or when the tank is filled; absent until its route is known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ends_ms: Option<i64>,
    /// Of an offer: what it gives, its price and how many decimals the price displays.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fuel_kg: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_decimals: Option<i64>,
}

/// The vessel of another player, as the data link knows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VesselLink {
    pub registration: String,
    pub name: String,
    pub distance_m: i64,
    /// `in_port`, `adrift`, `underway`, `joining`, `circling` or `alongside`.
    pub status: String,
    pub fuel_kg: i64,
    /// What its tank can still take.
    pub room_kg: i64,
}

/// The circle of a vessel around a body (specs/noyau/mise-en-orbite.md, section 3.3): where it
/// is on it at `start_ms`, from the centre of the body, and its angular rate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PilotOrbit {
    /// Label key of the body.
    pub body: String,
    pub altitude_m: i64,
    pub start_ms: i64,
    pub x_m: i64,
    pub y_m: i64,
    /// Negative for a retrograde orbit.
    pub mean_motion_ndeg_per_day: i64,
}

/// The destination of a vessel under way (specs/noyau/saut-et-emergence.md, rule 1 bis).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PilotDestination {
    pub name: String,
    /// Length of the jump there, in metres.
    pub length_m: i64,
    /// What stands on the line there: label key of a body, or name of a station.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub obstacle: Option<String>,
}

/// The powered circle of a vessel around the one it joined (specs/noyau/rendez-vous.md, section
/// 3.4 ter): it starts from the centre at `start_ms`, along the x axis, and widens over the first
/// lap.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PilotCircle {
    pub registration: String,
    pub name: String,
    pub start_ms: i64,
    /// The centre at `start_ms`, and its constant velocity.
    pub centre_x_m: i64,
    pub centre_y_m: i64,
    pub centre_velocity_x_mm_s: i64,
    pub centre_velocity_y_mm_s: i64,
    pub radius_m: i64,
    /// Negative for a retrograde circle.
    pub mean_motion_ndeg_per_day: i64,
    pub lap_ms: i64,
    pub acceleration_mm_s2: i64,
    /// When the tank runs dry, and the vessel goes straight on.
    pub dry_ms: i64,
}

/// When a jump started and when the vessel emerges, in world milliseconds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PilotJump {
    pub started_ms: i64,
    pub emerges_ms: i64,
    /// Name of the destination (specs/noyau/mfd-nav.md, section 3.5).
    #[serde(default)]
    pub to: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PropulsionEngine {
    pub engine: String,
    pub designation: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub levels: Vec<PropulsionLevel>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PropulsionLevel {
    pub key: String,
    pub order: u32,
    pub setpoint: i64,
}
/// A station with a dock: its name and the label key of its body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkyDock {
    pub name: String,
    pub body: String,
    /// Where it stands off the centre of its body; absent when it is there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stand: Option<DockStand>,
    /// The latitude of a station on the ground, for the display.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latitude_ndeg: Option<i64>,
    /// Designation keys of the goods its State forbids to bring in from another State.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub prohibited: Vec<String>,
}

/// The place of a station around its body, in the common plane: its distance from the centre and
/// its angle, from the meridian of longitude 0, or, for a Lagrange point (`aligned`), from the
/// direction of the body seen from its central body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DockStand {
    pub aligned: bool,
    pub distance_m: i64,
    pub angle_ndeg: i64,
}

/// A body a vessel can orbit: its label key, the lowest and the highest altitude, and its
/// gravitational parameter, which gives the time of a lap.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkyOrbit {
    pub body: String,
    pub lowest_m: i64,
    pub highest_m: i64,
    pub gm_micro_km3_s2: i64,
}

/// A handling task running on the vessel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HandlingTask {
    pub task: i64,
    pub actor: u64,
    pub container: u64,
    /// 0: loading, 1: unloading.
    pub direction: i64,
    pub slot: i64,
}

/// A container of the hold, by ascending identifier.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PilotContainer {
    #[serde(default, skip_serializing_if = "is_zero")]
    pub id: u64,
    pub quantity_kg: i64,
    pub capacity_kg: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub good: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipient: Option<String>,
    /// The label of a container carried for an accepted contract (`specs/noyau/mfd-cargo.md`, R2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_tick: Option<u64>,
    /// Numbered floor slot of the container, 0 when it is on none.
    #[serde(default, skip_serializing_if = "is_zero_slot")]
    pub slot: i64,
    /// Whether the container is locked to its slot.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub locked: bool,
}

/// Persistent status of the clerk assigned to a station counter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CounterClerk {
    pub counter: u64,
    pub hp: u32,
    /// The corpse is still within its two minutes of world time.
    pub corpse_visible: bool,
}

/// One market line available to an onboard cargo interaction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AboardMarketLine {
    pub good: i64,
    pub stock_kg: i64,
    pub price: i64,
}

fn ramp_closed(value: &i64) -> bool {
    *value == 0
}

fn is_zero_slot(value: &i64) -> bool {
    *value == 0
}

fn is_zero(value: &u64) -> bool {
    *value == 0
}

/// A module model aboard: its label key and how many.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PilotModule {
    pub designation: String,
    pub count: u32,
}

/// A body of the sky: its label key, its mean radius and, for a satellite, its orbit as the
/// kernel keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkyBody {
    pub body: String,
    pub radius_m: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub centre: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orbit_radius_m: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mean_motion_ndeg_per_day: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub initial_phase_ndeg: Option<i64>,
    /// The turn of the body about its axis, as the kernel keeps it: the angle of its meridian
    /// of longitude 0 at time 0, and its rate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotation_initial_ndeg: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotation_ndeg_per_day: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PilotState {
    On,
    Unavailable,
}

/// A stretch of a flight under an even thrust, up to the start of the next one or the arrival.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PilotLeg {
    pub start_ms: i64,
    pub position_mm: [i64; 2],
    pub velocity_um_s: [i64; 2],
    pub thrust_nm_s2: [i64; 2],
}

/// The flight under way, by the names of its establishments.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PilotFlight {
    pub from: String,
    pub to: String,
    pub departure_ms: i64,
    pub switch_at_ms: i64,
    pub arrival_ms: i64,
    pub runs_dry: bool,
    pub arrival_x_m: i64,
    pub arrival_y_m: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_body: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_body: Option<String>,
    pub end_ms: i64,
    pub departure_x_m: i64,
    pub departure_y_m: i64,
    /// The whole way, one stretch after the other.
    pub legs: Vec<PilotLeg>,
    pub departure_fuel_kg: i64,
    /// Fuel left at `end_ms`.
    pub end_fuel_kg: i64,
    /// A clearance before a jump: `to` is the station of the jump, the arrival the drift point.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub clearance: bool,
    /// A clearance that brakes a vessel already launched: the jump starts at its arrival.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub braking: bool,
    /// The approach after a jump: the vessel has just emerged where the flight starts.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub emerged: bool,
    /// A tug keeps the vessel off the ground and brings it to `to`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub assisted: bool,
    /// The thrust the pilot commands; none while the engine flies the plan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manual: Option<PilotThrust>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ground_profile_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ground_clearance_percent: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub braking_distance_m: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub final_distance_m: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held_thrust_tenths: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ground_profile_snapshot: Option<GroundProfileSnapshot>,
    /// Local opt-in diagnostic, present only when the kernel reconstruction matches this flight.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route_decisions: Option<Vec<RouteDecision>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RouteDecision {
    pub source: String,
    pub branch: String,
    pub first_segment_index: usize,
    pub last_segment_index: usize,
    pub acceleration_mm_s2: i64,
    pub ground_clearance_percent: String,
    pub profile_id: String,
}

/// Optional local diagnostic snapshot; a current client can also read older flights without it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroundProfileSnapshot {
    pub id: String,
    /// Decimal strings preserve the kernel's i128 precision over JSON and in Godot.
    pub ground_clearance_percent: String,
    pub rise_duration_ms: i64,
    pub departure_climb_ratio: String,
    pub arrival_descent_ratio: String,
    pub held_thrust_tenths: String,
    pub fold_share: i64,
    pub longest_fold_ms: i64,
    pub braking_distance_nm: String,
    pub final_distance_nm: String,
    pub final_entry_speed_um_s: String,
    pub final_step_count: String,
}

/// A vessel flown by hand (specs/noyau/pilotage-auto-manuel.md): its flight has no arrival, and
/// `to` stays the destination of the plan left.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PilotThrust {
    /// Share of the highest acceleration, in ten-thousandths.
    pub setpoint: i64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub backward: bool,
    /// The last time at which the vessel can still brake, when there is one ahead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub braking_ms: Option<i64>,
    /// The alarm that precedes it was given.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub warned: bool,
    /// The vessel can no longer stop before its destination.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub missed: bool,
    /// Where the destination is at the time of the message, and how fast it goes.
    pub aim_x_m: i64,
    pub aim_y_m: i64,
    pub aim_velocity_mm_s: [i64; 2],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AboardState {
    Aboard,
    Ashore,
}

/// Access to the station-side part of the composite aboard view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AboardAccess {
    Docked,
    Holding,
    InFlight,
}

/// Where a person stands aboard: its room.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Whereabouts {
    #[serde(default, skip_serializing_if = "is_false")]
    pub cuffed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub room: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hp: Option<u32>,
    /// The character's own organization, visible to that character alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub affiliation: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub affiliation_type: Option<String>,
    /// Currently worn faction name; an empty string means civilian clothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outfit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outfit_type: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub uniforms: Vec<UniformOption>,
    /// Services whose reserved doors a carried item opens
    /// (`specs/noyau/capacites-des-objets.md`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub services: Vec<String>,
    /// Carried items that can be taken in hand, with the primitives each one allows:
    /// an action is offered only for the item in hand (`specs/noyau/capacites-des-objets.md`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<HandItem>,
    /// Client functions of the carried items, such as reading the time on a watch.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub functions: Vec<String>,
    /// Every item the character carries, with its catalogue entry.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub carried: Vec<ItemSeen>,
    /// The items lying on the floor the character stands on.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub floor: Vec<ItemSeen>,
    /// The port module whose floor `floor` lists; absent for a room aboard.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub floor_module: Option<u32>,
    /// How the character feels (`specs/noyau/survie-du-personnage.md`): what each need does to it.
    #[serde(default, skip_serializing_if = "Need::is_fine")]
    pub hunger: Need,
    #[serde(default, skip_serializing_if = "Need::is_fine")]
    pub tiredness: Need,
    #[serde(default, skip_serializing_if = "is_false")]
    pub asleep: bool,
    /// Nothing more to gain from this rest, neither vigour nor hit points: a sleeper wakes up.
    #[serde(default, skip_serializing_if = "is_false")]
    pub rested: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub wounded: bool,
    /// The character is down and may stand up again.
    #[serde(default, skip_serializing_if = "is_false")]
    pub can_recover: bool,
    /// Absent for a character without needs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gauges: Option<Gauges>,
}

/// What is left of each need, from 100 (nothing lacking) to 0 (at the critical threshold).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gauges {
    pub health: u32,
    pub satiety: u32,
    pub vigour: u32,
}

/// How much a need weighs on the character.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Need {
    #[default]
    Fine,
    Uneasy,
    Critical,
}

impl Need {
    fn is_fine(&self) -> bool {
        *self == Self::Fine
    }
}

/// An item the character sees, on itself or on the floor: its identifier and the designation
/// and image of its catalogue entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemSeen {
    pub item: u64,
    pub designation: String,
    pub sprite: String,
}

/// A carried item and the primitives it allows once in hand.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HandItem {
    pub item: u64,
    pub actions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UniformOption {
    pub handle: u64,
    pub name: String,
    pub kind: String,
}

/// A crew member perceived aboard (specs/noyau/marche-de-l-equipage.md, section 3.1): its crew
/// number, its name, the key of its activity, and the room of its task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrewWhereabouts {
    /// Crew number: rank from 1 in the crew by entity identifier, not an identifier.
    pub handle: u64,
    pub name: String,
    /// Hit points in the shared world. Absent for worlds without crew health.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hp: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub corpse_visible: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uniform_available: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub affiliation: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub affiliation_type: Option<String>,
    /// Key of the activity of its routine, or of its order; none for a character an account
    /// controls.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activity: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub room: Option<String>,
}

/// The other played characters the character deals with
/// (`docs/decisions/2026-12-24-equipage-de-joueurs.md`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Players {
    /// The character serves aboard the vessel of another player.
    pub guest: bool,
    /// The invitation it may accept where it stands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invitation: Option<CrewInvitation>,
    /// The players walking in the port with it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub port: Vec<PlayerInPort>,
    /// Crew numbers of the members of the crew who are players.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub crew: Vec<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrewInvitation {
    pub captain: String,
    pub vessel: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayerInPort {
    pub name: String,
    pub module: u32,
    pub x_mm: i64,
    pub y_mm: i64,
    pub armed: bool,
}

/// A request of an inhabitant, offered in the hall or accepted by the character: a parcel to
/// carry, with or without a reply to bring back, or an item to find.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AboardQuest {
    /// Rank in the list, beginning at one; never an entity identifier.
    pub handle: u64,
    /// `offered`, `accepted`, or `answered` once the recipient has entrusted its reply.
    pub stage: String,
    /// Text key of the stage, parameterized by the names, the station and the delay.
    pub text: String,
    pub requester: String,
    /// The requester itself when it asks for an item.
    pub recipient: String,
    pub recipient_station: String,
    /// The station to bring the item or the reply back to, where the requester stands.
    pub requester_station: String,
    /// Designation key of the item asked for; absent when there is a parcel to carry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item: Option<String>,
    /// Name of the band to drive away, for a hunting contract.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_band: Option<String>,
    /// Name of the place that band is reported near.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_place: Option<String>,
    /// Name of the State that asks for the hunt, at the police counters of its places.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asking_state: Option<String>,
    /// The goods to bring in secretly to `recipient_station`, whose State forbids them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub smuggled: Option<GoodsAmount>,
    /// Designation key of the item given in return.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reward: Option<String>,
    /// The sum given in return, in whole credits, when it is no item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reward_credits: Option<u64>,
    /// Whether the character carries what it has to hand over next.
    pub ready: bool,
    /// Delivery delay once accepted, in world milliseconds.
    pub delay_ms: u64,
    /// Delivery deadline of an accepted quest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due: Option<u64>,
    /// Whether the person to see next (the requester of an offer, of an item or of a reply, the
    /// recipient of a parcel) stands in the hall the character is in.
    pub here: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StationNpc {
    /// Rank in the station's character list, beginning at one; never an entity identifier.
    pub handle: u64,
    pub name: String,
    pub room: String,
    pub hp: u32,
    pub corpse_visible: bool,
    pub uniform_available: bool,
    pub affiliation: String,
    pub affiliation_type: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StationPasser {
    pub slot: u32,
    pub room: String,
    pub alive: bool,
    pub corpse_visible: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x_mm: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y_mm: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StationShot {
    pub tick: u64,
    pub room: String,
    pub x_mm: i64,
    pub y_mm: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StationPolice {
    pub room: String,
    /// The reinforcements called so far.
    #[serde(default)]
    pub wave: u32,
    /// The officers stop a wanted person.
    #[serde(default)]
    pub wanted: bool,
    pub warnings: u32,
    pub observed: Option<u32>,
    pub addressed_to_me: bool,
    pub fired: bool,
    pub closed: bool,
    #[serde(default)]
    pub alert_tick: u64,
    #[serde(default)]
    pub shots: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shot_tick: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub firing_officer: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_pose: Option<StationPoliceTarget>,
    #[serde(default)]
    pub cuffed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub escort_post: Option<String>,
    #[serde(default)]
    pub detained: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bail_amount: Option<i64>,
    #[serde(default)]
    pub bail_decimals: u32,
    /// Whether the officers come to handcuff the target, not only to talk to it.
    #[serde(default)]
    pub arrest: bool,
    /// The fine they gave, of which `owed` is still unpaid; zero for a reminder of the law.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fine: Option<i64>,
    #[serde(default)]
    pub owed: i64,
}

/// An authority wants the character until the bail is paid.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WantedNotice {
    pub authority: String,
    pub bail: i64,
    pub decimals: u32,
    /// The character is at a place of this authority, whose counters are closed to it.
    pub here: bool,
    /// The navy of this authority looks for the character around its places.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub navy: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StationPoliceTarget {
    pub room: String,
    pub x_mm: i64,
    pub y_mm: i64,
    pub armed: bool,
}

/// A door with a fault: the client derives `door` from the room names with the same hash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DoorState {
    pub station: bool,
    pub door: u64,
    /// Bit `n` is set when the control box of side `n` is destroyed.
    pub broken: u8,
    pub generation: u32,
    pub worker_hp: u32,
    pub worker_active: bool,
    pub repairing: bool,
    pub repair_by_me: bool,
    pub repair_worker: bool,
    pub repair_due: u64,
    pub resume_due: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContactStatus {
    pub kind: u8,
    /// The local handle for a non-player target; absent for the receiving player.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<u64>,
    pub target_is_me: bool,
    pub aux: u64,
    pub until: u64,
    pub hits: u32,
    #[serde(default)]
    pub broken: bool,
    pub attacker_is_me: bool,
    pub last_tick: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StationTradeCounter {
    pub issuer: u64,
    pub faction: String,
    pub kind: String,
    pub contracts: Vec<u64>,
    pub counter: u64,
    pub hp: u32,
    pub corpse_visible: bool,
}

/// An utterance heard aboard (specs/noyau/paroles-de-l-equipage.md, section 3.4): a speech key
/// and its variant, translated by the client; crew numbers, never entity identifiers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Utterance {
    pub from: u64,
    pub to: Listener,
    pub key: String,
    /// From 1.
    pub variant: u32,
    pub params: SpeechParams,
}

/// Whom an utterance is addressed to: a crew number, or the character of the session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Listener {
    Crew(u64),
    Me(Me),
}

/// The character of the session, written `"me"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Me {
    Me,
}

/// The parameters of an utterance: the listener's first name, a count of reported facts, the
/// key of an order kind and a room identifier, each when the key takes it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpeechParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub room: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RadarState {
    On,
    Off,
    Unavailable,
}

/// A vessel seen: its position from the vessel of the character, in metres, the label key of
/// its class and its registration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RadarBlip {
    pub dx_m: i64,
    pub dy_m: i64,
    pub vessel_class: String,
    pub registration: String,
    /// The band known to attack with it; empty when none is.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub band: String,
}

/// A visible vessel at one of the port's numbered docks. Its identifier stays server-side.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DockedVessel {
    pub dock: u32,
    pub name: String,
    #[serde(default)]
    pub registration: String,
    pub vessel_class: String,
    /// Hull length and width in metres.
    pub hull: [u64; 2],
}

/// One line of a revised basket: the line as presented and its verdict, a stable key
/// (`accepted`, `unavailable`, `wrong_container`, `reduced`, `capacity`, `deposit`), with the
/// quantity that can be proposed for `reduced` and `capacity`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BasketLineReview {
    pub contract: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub container: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    pub verdict: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub available: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Accepted,
    Rejected,
}

fn is_false(value: &bool) -> bool {
    !*value
}

#[cfg(test)]
mod reason_list_tests {
    use super::reason;

    /// `reason::ALL` lists every `pub const` of the module: a reason added without being listed
    /// would escape the client's translation check.
    #[test]
    fn all_lists_every_reason() {
        let source = include_str!("message.rs");
        let declared = source
            .lines()
            .filter(|l| l.starts_with("    pub const ") && l.contains(": &str = \""))
            .count();
        assert_eq!(reason::ALL.len(), declared);
        let mut sorted = reason::ALL.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), declared);
    }
}

/// What the people aboard know of the attack on their vessel. No entity identifier.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Interception {
    /// The transponder is off: the others only have an echo.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mute: bool,
    /// The radar only listens: its blips are the vessels whose transponder is on.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub passive: bool,
    /// What the vessel shows of itself to those who look for it, in percent.
    pub signature: u32,
    /// The order of a navy to switch the transponder on again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summons: Option<Summons>,
    /// What the commander owed for not obeying, and paid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fined: Option<SettledBounty>,
    /// The station refuses its docks to a mute vessel, or while its navy looks for it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub kept_out: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attack: Option<Attack>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub damage: Option<SystemDamage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aftermath: Option<Aftermath>,
    /// What the customs found aboard, told for a while.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inspection: Option<Inspection>,
}

/// The State whose customs came aboard, the containers they seized, and what the reader owed for
/// them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Inspection {
    pub ended_ms: u64,
    pub state: String,
    pub seized: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fine: Option<SettledBounty>,
    /// Until when the ports of that State are closed to the reader.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed_until_ms: Option<u64>,
}

/// The State that summons a mute vessel, and when it fines its commander.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Summons {
    pub state: String,
    pub until_ms: u64,
}

/// What the last attack left behind, told for as long as its repair lasts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Aftermath {
    pub ended_ms: u64,
    pub outcome: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bounty: Option<SettledBounty>,
    /// The State whose navy stopped the vessel; absent for pirates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub navy: Option<String>,
    /// That navy only wanted to look into the holds.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub customs: bool,
    /// What the reader owed that State, and paid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bail: Option<SettledBounty>,
    /// Names of the people hurt, the reader left out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wounded: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub self_wounded: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lost: Vec<GoodsAmount>,
}

/// A sum settled with a State. The bounty of the State that controls the place: `paid` falls short of `due` when its treasury does.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettledBounty {
    pub state: String,
    pub due: i64,
    pub paid: i64,
    pub decimals: i64,
}

/// A quantity of a good, under the catalogue keys the client translates (A12).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GoodsAmount {
    pub good_designation: String,
    pub unit: String,
    pub quantity: i64,
}

/// What the vessel of the reader fights with.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Armament {
    /// Percentage its cannon adds to the damage it deals.
    pub cannon_power: u32,
    /// Percentage its cannon adds to its rate of fire.
    pub cannon_rate: u32,
    /// Torpedoes left aboard.
    pub torpedoes: u32,
}

/// The attack under way, in world time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Attack {
    pub vessel_class: String,
    pub registration: String,
    pub since_ms: u64,
    /// The moment the attacker, seen from far away, comes in range.
    pub contact_ms: u64,
    /// The moment the vessel is out of reach.
    pub until_ms: u64,
    /// Percentage of the damage the vessel's armor takes away.
    #[serde(default)]
    pub armor: u32,
    /// The navy that stops the vessel; absent for pirates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub navy: Option<NavyHail>,
    /// When pirates the vessel came to open fire; absent for an attacker that came to it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fires_ms: Option<u64>,
}

/// A navy that wants someone aboard, or to look into the holds (`customs`): it hails first, and
/// opens fire at `fires_ms`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NavyHail {
    pub state: String,
    pub fires_ms: u64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub customs: bool,
}

/// The systems out of order until the crew has repaired them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SystemDamage {
    pub propulsion: bool,
    pub turret: bool,
    pub radar: bool,
    pub repaired_ms: u64,
}
