//! Command line of the skeleton client. Every text shown comes from the catalogue (A12).

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use client::render::render;
use client::session::{ClientError, DoorReport, Session};
use client::{key, params};
use po_catalog::{Catalog, Rendered};
use protocol::message::{ServerMessage, SignalBody};
use protocol::signing::{encode_device_key, invitation_key};
use rustls::pki_types::CertificateDer;

#[derive(Parser)]
struct Cli {
    /// Device key file (created by `keygen`). By default the local key, ~/.sillage/device.key,
    /// created at first use.
    #[arg(long)]
    key: Option<PathBuf>,
    /// Code of the invitation to another player's server: it gives the key by itself, on any
    /// machine.
    #[arg(long, conflicts_with = "key")]
    invitation: Option<String>,
    #[command(subcommand)]
    command: Command,
}

#[derive(clap::Args)]
struct Link {
    /// Server address, host:port.
    #[arg(long, default_value = "127.0.0.1:8443")]
    server: String,
    /// Server certificate (DER) to pin, as written by `server run --cert-out`. By default the
    /// one the local server writes, ~/.sillage/cert.der.
    #[arg(long)]
    trust: Option<PathBuf>,
}

/// The device key: given, or the local one (`specs/noyau/connexion-locale.md`, section 3.2).
enum KeyChoice {
    Given(PathBuf),
    Local(PathBuf),
    Invited(String),
}

impl KeyChoice {
    fn of(given: Option<PathBuf>, invitation: Option<String>) -> Result<Self, key::KeyError> {
        Ok(match (given, invitation) {
            (Some(path), _) => KeyChoice::Given(path),
            (None, Some(code)) => KeyChoice::Invited(code),
            (None, None) => KeyChoice::Local(key::local_folder()?.join("device.key")),
        })
    }

    /// A given key is only loaded; the local one is created when absent.
    fn load(&self) -> Result<ed25519_dalek::SigningKey, key::KeyError> {
        match self {
            KeyChoice::Given(path) => key::load(path),
            KeyChoice::Local(path) => key::local(path),
            KeyChoice::Invited(code) => Ok(invitation_key(code)),
        }
    }

    /// Creates the key file of the device; an invitation needs none.
    fn generate(&self) -> Result<ed25519_dalek::SigningKey, key::KeyError> {
        match self {
            KeyChoice::Given(path) | KeyChoice::Local(path) => key::generate(path),
            KeyChoice::Invited(code) => Ok(invitation_key(code)),
        }
    }
}

impl Link {
    fn trust(&self) -> Result<PathBuf, key::KeyError> {
        match &self.trust {
            Some(path) => Ok(path.clone()),
            None => Ok(key::local_folder()?.join("cert.der")),
        }
    }
}

#[derive(Subcommand)]
enum Command {
    /// Creates the device key and prints the public key to enrol on the server.
    Keygen,
    /// Where am I.
    Where(#[command(flatten)] Link),
    /// Adds a claim to a logbook.
    LogbookAdd {
        #[command(flatten)]
        link: Link,
        /// Logbook number; by default the one held by the character.
        #[arg(long)]
        logbook: Option<u64>,
        #[arg(long)]
        category: String,
        /// Claimed fact type, e.g. vessel.departure.occurred.
        #[arg(long = "type")]
        claim_type: String,
        /// name=value; digits only = entity, otherwise text. Repeatable.
        #[arg(long = "param")]
        params: Vec<String>,
        /// Intent identifier (to show idempotence); random if absent.
        #[arg(long)]
        id: Option<String>,
    },
    /// Reads a logbook (the one held by the character if --logbook is absent).
    LogbookRead {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        logbook: Option<u64>,
    },
    /// Writes each message the server sends without request, `sky` once, then `radar`, `aboard`
    /// and `pilot` at each tick, as one JSON line, until the session ends (the Godot client's
    /// following agent).
    Follow(#[command(flatten)] Link),
    /// Invites a player of the port in the crew of the character's vessel.
    CrewInvite {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        name: String,
    },
    /// Answers the invitation the character holds.
    CrewAnswer {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        accepted: bool,
    },
    /// Leaves the crew of another player.
    CrewLeave {
        #[command(flatten)]
        link: Link,
    },
    /// Sends a player back from the crew.
    CrewDismiss {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        member: u64,
    },
    /// Asks the character to walk to a room of its vessel and writes the result as one JSON line.
    Move {
        #[command(flatten)]
        link: Link,
        /// The room to walk to, as the plan names it.
        #[arg(long)]
        room: String,
    },
    /// Reports a projectile hit on a crew member, a counter clerk or station staff.
    Hit {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        member: Option<u64>,
        #[arg(long)]
        counter: Option<u64>,
        #[arg(long)]
        station_member: Option<u64>,
        #[arg(long, requires = "counter")]
        issuer: Option<u64>,
    },
    /// Reports a shot in a module of the port, with local millimetre coordinates.
    StationShot {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        module: u32,
        #[arg(long)]
        x_mm: i64,
        #[arg(long)]
        y_mm: i64,
    },
    /// Reports a door event: hit, repair, cancel or one of the maintenance technician events.
    Door {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        action: String,
        #[arg(long)]
        station: bool,
        #[arg(long)]
        first: String,
        #[arg(long)]
        second: String,
        #[arg(long)]
        side: u8,
        #[arg(long)]
        generation: u32,
    },
    /// Reports the player's checked port room, local position and visible weapon state.
    PoliceEscort {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        module: u32,
        #[arg(long)]
        x_mm: i64,
        #[arg(long)]
        y_mm: i64,
        #[arg(long, default_value_t = false)]
        arrived: bool,
    },
    /// Finishes a meal, or a coffee, served aboard.
    MealEat {
        #[command(flatten)]
        link: Link,
        #[arg(long, default_value_t = false)]
        coffee: bool,
    },
    /// Falls asleep, or wakes up without `--asleep`.
    RestChange {
        #[command(flatten)]
        link: Link,
        #[arg(long, default_value_t = false)]
        asleep: bool,
    },
    /// Stands up again after having been down.
    Recover {
        #[command(flatten)]
        link: Link,
    },
    /// Tells how the encounter of the vessel with its attacker ended.
    InterceptionResolve {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        outcome: String,
        /// A damaged system; may be repeated.
        #[arg(long)]
        damaged: Vec<String>,
    },
    /// Launches a torpedo of the vessel at its attacker.
    TorpedoLaunch {
        #[command(flatten)]
        link: Link,
    },
    /// Orders a paid meal in the current canteen module.
    CanteenMeal {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        module: u32,
    },
    /// Receives paid care on a bed of the current clinic module.
    ClinicCare {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        module: u32,
    },
    /// Buys a personal item in the shop of the current port module.
    ShopItem {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        module: u32,
        #[arg(long)]
        offer: u64,
    },
    /// Buys a vessel at the shipyard counter of the current port module.
    ShopVessel {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        module: u32,
        #[arg(long)]
        offer: u64,
        /// Hands over the commanded vessel for half the price of the new one.
        #[arg(long)]
        trade_in: bool,
    },
    /// Has parts fitted to the commanded vessel at the shipyard counter.
    ShopEquipment {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        module: u32,
        #[arg(long)]
        offer: u64,
    },
    /// Takes the command of another vessel the character owns at this port.
    SwitchVessel {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        module: u32,
        #[arg(long)]
        vessel: u64,
    },
    PoliceBail {
        #[command(flatten)]
        link: Link,
    },
    PoliceContact {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        handle: u64,
    },
    Contact {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        kind: u8,
        #[arg(long)]
        target: u64,
        #[arg(long, default_value_t = 0)]
        aux: u64,
        #[arg(long)]
        room: String,
        #[arg(long, default_value_t = false)]
        station: bool,
        #[arg(long, default_value_t = false)]
        shot: bool,
        #[arg(long, default_value_t = false)]
        counter: bool,
    },
    ContactRepair {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        target: u64,
        #[arg(long)]
        room: String,
        #[arg(long, default_value_t = false)]
        station: bool,
    },
    StationPresence {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        module: u32,
        #[arg(long)]
        x_mm: i64,
        #[arg(long)]
        y_mm: i64,
        #[arg(long, action = clap::ArgAction::Set)]
        armed: bool,
        #[arg(long, action = clap::ArgAction::Set)]
        present: bool,
    },
    /// Reports a lethal hit on an anonymous passer slot in the port hall.
    StationPasserHit {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        slot: u32,
        #[arg(long)]
        x_mm: i64,
        #[arg(long)]
        y_mm: i64,
    },
    /// Takes the uniform of a dead numbered crew member.
    UniformTake {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        member: Option<u64>,
        #[arg(long)]
        station_member: Option<u64>,
    },
    /// Wears an owned uniform by its inventory number, or civil clothes (zero).
    OutfitWear {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        uniform: u64,
    },
    /// Takes, puts down, stows or gives a personal item.
    PersonalItemTransfer {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        item: u64,
        #[arg(long, value_parser = ["carried", "locker", "floor", "give"])]
        target: String,
        /// Crew number of the receiver, for `give`.
        #[arg(long)]
        to: Option<u64>,
    },
    /// Equips a carried personal item, or clears the current equipment when omitted.
    PersonalItemEquip {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        item: Option<u64>,
    },
    /// Accepts a perceived request of an inhabitant by its handle (specs/noyau/quete-du-colis-personnel.md).
    QuestAccept {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        quest: u64,
    },
    /// Hands over what an accepted request asks for (parcel, item or reply) by its handle.
    QuestDeliver {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        quest: u64,
    },
    /// Orders the vessel of the character to leave for a station with a dock, and writes the
    /// result as one JSON line (specs/noyau/ordre-de-depart.md, section 3.5).
    Depart {
        #[command(flatten)]
        link: Link,
        /// The station, as the docks of the sky name it.
        #[arg(long)]
        to: String,
        /// The acceleration of the flight, in mm/s².
        #[arg(long)]
        acceleration: i64,
    },
    /// Switches the transponder of the vessel of the character on, or off with `--off`. Writes
    /// the result as one JSON line.
    Transponder {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        off: bool,
    },
    /// Resets the nav computer of the vessel of the character: in flight it cuts the thrust and
    /// drifts, ready for a new departure order. Writes the result as one JSON line.
    NavReset {
        #[command(flatten)]
        link: Link,
    },
    /// Leaves to join the drifting vessel of another player, and writes the result as one JSON line.
    VesselJoin {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        registration: String,
        /// Acceleration, in mm/s².
        #[arg(long)]
        acceleration: i64,
    },
    /// Goes around the vessel joined, under thrust, and writes the result as one JSON line.
    VesselCircle {
        #[command(flatten)]
        link: Link,
        /// Radius of the circle, in metres.
        #[arg(long)]
        radius: i64,
        /// Time of a lap, in seconds.
        #[arg(long)]
        lap: i64,
        #[arg(long)]
        retrograde: bool,
    },
    /// Gives fuel to the vessel of another player alongside, and writes the result as one JSON line.
    FuelGive {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        registration: String,
        /// Quantity, in kg.
        #[arg(long)]
        quantity: i64,
    },
    /// Calls a tanker to the vessel in flight, and writes the result as one JSON line.
    RefuelRequest {
        #[command(flatten)]
        link: Link,
    },
    /// Orders the vessel of the character to clear its station towards the station of a later
    /// jump, and writes the result as one JSON line (specs/noyau/saut-et-emergence.md, rule 1 bis).
    Clearance {
        #[command(flatten)]
        link: Link,
        /// The station of the later jump, as the docks of the sky name it.
        #[arg(long)]
        to: String,
        /// The acceleration of the clearance, in mm/s².
        #[arg(long)]
        acceleration: i64,
        /// The distance from the station where the clearance stops, in metres.
        #[arg(long)]
        distance: i64,
    },
    /// Orders the vessel of the character to jump to a station out of its system, and writes
    /// the result as one JSON line (specs/noyau/saut-et-emergence.md).
    Jump {
        #[command(flatten)]
        link: Link,
        /// The station, as the docks of the sky name it.
        #[arg(long)]
        to: String,
        /// Overdrive of the jump, in percent (specs/noyau/saut-et-emergence.md, rule 4).
        #[arg(long, default_value_t = 100)]
        overdrive: i64,
        /// Altitude of the orbit around a body without station, in metres
        /// (specs/noyau/mise-en-orbite.md, section 3.2).
        #[arg(long)]
        altitude: Option<i64>,
        /// The orbit goes against the sense of the bodies.
        #[arg(long, requires = "altitude")]
        retrograde: bool,
    },
    /// Sets a declared onboard system control value, and writes the result as one JSON line.
    SystemSet {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        subject: String,
        #[arg(long)]
        operation: String,
        #[arg(long)]
        target: String,
        #[arg(long)]
        value: String,
    },
    /// Gives an order to a crew member, and writes the result as one JSON line
    /// (`crew.order.give` v1, specs/noyau/ordres-a-l-equipage.md, sections 3.2 and 3.10).
    Order {
        #[command(flatten)]
        link: Link,
        /// The crew number of the member, as the message `aboard` gives it.
        #[arg(long)]
        member: u64,
        /// The kind of order: work, watch, pause, follow or release.
        #[arg(long)]
        kind: String,
        /// The room of a work order, as the plan names it.
        #[arg(long)]
        room: Option<String>,
        /// The order comes by the intercom: the member may be in any room of the vessel.
        #[arg(long)]
        intercom: bool,
    },
    /// Opens or closes the cargo ramp of the vessel.
    Ramp {
        #[command(flatten)]
        link: Link,
        /// True to open the ramp, false to close it.
        #[arg(long, action = clap::ArgAction::Set)]
        open: bool,
    },
    /// Loads a good into a container, optionally delegating execution.
    CargoLoad {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        container: u64,
        #[arg(long)]
        good: i64,
        #[arg(long)]
        quantity: i64,
        /// The crew number of the member who executes, as the message `aboard` gives it.
        #[arg(long)]
        executor: Option<u64>,
    },
    /// Unloads part or all of a container, optionally delegating execution.
    CargoUnload {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        container: u64,
        #[arg(long)]
        quantity: i64,
        /// The crew number of the member who executes, as the message `aboard` gives it.
        #[arg(long)]
        executor: Option<u64>,
    },
    /// Starts the handling of a container: loading from the drop zone or unloading.
    HandlingBegin {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        container: u64,
        /// 0 to load the container from the drop zone, 1 to unload it from its slot.
        #[arg(long)]
        direction: i64,
        /// The crew number of the member who executes, as the message `aboard` gives it.
        #[arg(long)]
        executor: Option<u64>,
    },
    /// Transfers a container by one gesture: loads it onto a slot (direction 0) or unloads it
    /// onto the drop zone (direction 1). One fact, no task.
    HandlingTransfer {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        container: u64,
        /// 0 to load the container from the drop zone, 1 to unload it from its slot.
        #[arg(long)]
        direction: i64,
        /// The slot of a loading.
        #[arg(long, default_value_t = 0)]
        slot: i64,
    },
    /// Puts the container carried by a handling task on a slot.
    HandlingPlace {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        task: i64,
        #[arg(long)]
        slot: i64,
    },
    /// Reports the end of a handling task, or abandons it with `--cancel`.
    HandlingEnd {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        task: i64,
        #[arg(long)]
        cancel: bool,
    },
    /// Accepts a delivery contract and reserves a container.
    DeliveryAccept {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        contract: u64,
        #[arg(long)]
        vessel: u64,
        #[arg(long)]
        container: u64,
    },
    /// Presents the manifest of an accepted delivery at its destination.
    DeliveryDocuments {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        contract: u64,
        #[arg(long)]
        destination: u64,
        #[arg(long)]
        good: i64,
        #[arg(long)]
        quantity: i64,
        #[arg(long)]
        container: u64,
    },
    /// Requests the physical inspection decided by the police.
    DeliveryInspection {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        contract: u64,
    },
    /// Seizes non-conforming cargo after an inspection.
    DeliverySeize {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        contract: u64,
    },
    /// Completes a conforming delivery and triggers payment.
    DeliveryComplete {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        contract: u64,
    },
    /// Enters the counter of the station the character is at.
    CounterEnter {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        counter: u64,
        #[arg(long)]
        issuer: Option<u64>,
    },
    /// Leaves the counter.
    CounterLeave(#[command(flatten)] Link),
    /// Opens the commercial terminal of the counter (reads the local prices).
    TerminalOpen(#[command(flatten)] Link),
    /// Submits a basket of offers as one batch.
    BasketSubmit {
        #[command(flatten)]
        link: Link,
        #[arg(long)]
        vessel: u64,
        /// contract:container or contract:container:quantity; an empty container
        /// (contract::quantity) lets the station prepare containers (R15). Repeatable.
        #[arg(long = "line", value_parser = basket_line)]
        lines: Vec<(u64, Option<u64>, Option<i64>)>,
    },
    /// Writes the server's answer to a view as one JSON line (the Godot client's view agent).
    View {
        /// View name: position, logbook, vessel, delivery_contracts, market_prices, balance, personal_items.
        view: String,
        #[command(flatten)]
        link: Link,
        /// Logbook number for the logbook view; by default the one held by the character.
        #[arg(long)]
        logbook: Option<u64>,
    },
}

/// Prints a rendering; an identifier without translation is a warning on stderr.
fn show(r: Rendered) {
    for id in &r.missing {
        eprintln!("warning: no translation for {id}");
    }
    println!("{}", r.text);
}

fn fail(catalog: &Catalog, id: &str, params: &[(&str, String)]) -> ExitCode {
    let r = catalog.render(id, params);
    for m in &r.missing {
        eprintln!("warning: no translation for {m}");
    }
    eprintln!("{}", r.text);
    ExitCode::FAILURE
}

async fn open(catalog: &Catalog, key: &KeyChoice, link: &Link) -> Result<Session, ExitCode> {
    let signing = key.load().map_err(|e| fail(catalog, e.message_id(), &[]))?;
    let trust = link
        .trust()
        .map_err(|e| fail(catalog, e.message_id(), &[]))?;
    let cert = std::fs::read(&trust).map_err(|_| {
        fail(
            catalog,
            "client.certificate_unreadable",
            &[("path", trust.display().to_string())],
        )
    })?;
    Session::connect(&link.server, CertificateDer::from(cert), signing)
        .await
        .map_err(|e| match e {
            ClientError::Connection(detail) => {
                fail(catalog, "client.connection_failed", &[("detail", detail)])
            }
            ClientError::Refused(reason) => {
                show(render(
                    catalog,
                    &ServerMessage::Refusal {
                        request: None,
                        reason,
                    },
                ));
                ExitCode::FAILURE
            }
            ClientError::Unexpected => fail(catalog, "client.unexpected_reply", &[]),
        })
}

fn finish(catalog: &Catalog, answer: Result<ServerMessage, ClientError>) -> ExitCode {
    match answer {
        Ok(message) => {
            let ok = !matches!(
                message,
                ServerMessage::Refusal { .. }
                    | ServerMessage::IntentResult {
                        outcome: protocol::message::Outcome::Rejected,
                        ..
                    }
            );
            show(render(catalog, &message));
            if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(ClientError::Connection(detail)) => {
            fail(catalog, "client.connection_failed", &[("detail", detail)])
        }
        Err(_) => fail(catalog, "client.unexpected_reply", &[]),
    }
}

/// Prints the server's message as one line (the view agent's whole output).
fn line(message: &ServerMessage) -> ExitCode {
    match serde_json::to_string(message) {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(_) => refusal("client.unexpected_reply", &[]),
    }
}

/// The line of a refusal: an identifier and its parameters, for the Godot client to translate
/// (`specs/noyau/client-connexion.md`, section 3.1).
fn refusal_line(id: &str, params: &[(&str, String)]) -> String {
    let mut value = serde_json::json!({"type": "refusal", "reason": id});
    if !params.is_empty() {
        let map: serde_json::Map<String, serde_json::Value> = params
            .iter()
            .map(|(name, value)| (name.to_string(), serde_json::json!(value)))
            .collect();
        value["params"] = serde_json::Value::Object(map);
    }
    value.to_string()
}

/// Prints a refusal the agent itself raises: the launch failed, so the exit code is non zero.
fn refusal(id: &str, params: &[(&str, String)]) -> ExitCode {
    println!("{}", refusal_line(id, params));
    ExitCode::FAILURE
}

/// Prints a refusal the server sent before the session opened: the answer arrived, so the exit
/// code stays zero, as for any server answer.
fn server_refusal(id: &str) -> ExitCode {
    println!("{}", refusal_line(id, &[]));
    ExitCode::SUCCESS
}

/// The view agent of the Godot client: the same session as the other commands, then the answer
/// to one view as a single JSON line, or a refusal line.
async fn agent(key: &KeyChoice, link: &Link, view: &str, logbook: Option<u64>) -> ExitCode {
    if ![
        "position",
        "logbook",
        "vessel",
        "delivery_contracts",
        "market_prices",
        "balance",
        "personal_items",
    ]
    .contains(&view)
    {
        return refusal("client.feed_configure", &[]);
    }
    let mut session = match agent_session(key, link).await {
        Ok(session) => session,
        Err(code) => return code,
    };
    let answer = match view {
        "position" => session.position().await,
        "vessel" => session.vessel().await,
        "delivery_contracts" => session.delivery_contracts().await,
        "market_prices" => session.market_prices().await,
        "balance" => session.balance().await,
        "personal_items" => session.personal_items().await,
        _ => session.read_logbook(logbook).await,
    };
    match answer {
        Ok(message) => line(&message),
        Err(ClientError::Connection(detail)) => {
            refusal("client.connection_failed", &[("detail", detail)])
        }
        Err(ClientError::Refused(reason)) => server_refusal(&reason),
        Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
    }
}

/// The move agent (`specs/noyau/bord-du-vaisseau.md`, section 3.3): the result of the intent as
/// one line.
async fn move_agent(key: &KeyChoice, link: &Link, room: &str) -> ExitCode {
    let mut session = match agent_session(key, link).await {
        Ok(session) => session,
        Err(code) => return code,
    };
    match session.move_to(room).await {
        Ok(message) => line(&message),
        Err(ClientError::Connection(detail)) => {
            refusal("client.connection_failed", &[("detail", detail)])
        }
        Err(ClientError::Refused(reason)) => server_refusal(&reason),
        Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
    }
}

async fn hit_agent(
    key: &KeyChoice,
    link: &Link,
    member: Option<u64>,
    counter: Option<u64>,
    station_member: Option<u64>,
    issuer: Option<u64>,
) -> ExitCode {
    if [
        member.is_some(),
        counter.is_some(),
        station_member.is_some(),
    ]
    .into_iter()
    .filter(|given| *given)
    .count()
        != 1
    {
        return refusal("client.bad_arguments", &[]);
    }
    let mut session = match agent_session(key, link).await {
        Ok(session) => session,
        Err(code) => return code,
    };
    let result = if let Some(member) = member {
        session.projectile_hit(member).await
    } else if let Some(counter) = counter {
        session.clerk_hit_for(counter, issuer).await
    } else {
        session
            .station_character_hit(station_member.expect("checked station member"))
            .await
    };
    match result {
        Ok(message) => line(&message),
        Err(ClientError::Connection(detail)) => {
            refusal("client.connection_failed", &[("detail", detail)])
        }
        Err(ClientError::Refused(reason)) => server_refusal(&reason),
        Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
    }
}

async fn door_agent(key: &KeyChoice, link: &Link, action: &str, door: DoorReport) -> ExitCode {
    let mut session = match agent_session(key, link).await {
        Ok(session) => session,
        Err(code) => return code,
    };
    match session.door(action, door).await {
        Ok(message) => line(&message),
        Err(ClientError::Connection(detail)) => {
            refusal("client.connection_failed", &[("detail", detail)])
        }
        Err(ClientError::Refused(reason)) => server_refusal(&reason),
        Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
    }
}

async fn station_event_agent(
    key: &KeyChoice,
    link: &Link,
    passer: Option<u32>,
    module: u32,
    x_mm: i64,
    y_mm: i64,
) -> ExitCode {
    let mut session = match agent_session(key, link).await {
        Ok(session) => session,
        Err(code) => return code,
    };
    let result = if let Some(slot) = passer {
        session.station_passer_hit(slot, x_mm, y_mm).await
    } else {
        session.station_shot(module, x_mm, y_mm).await
    };
    match result {
        Ok(message) => line(&message),
        Err(ClientError::Connection(detail)) => {
            refusal("client.connection_failed", &[("detail", detail)])
        }
        Err(ClientError::Refused(reason)) => server_refusal(&reason),
        Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
    }
}

enum PlayerStep {
    Invite(String),
    Answer(bool),
    Leave,
    Dismiss(u64),
    Join(String, i64),
    Circle(i64, i64, bool),
    Give(String, i64),
    Refuel,
}

async fn player_agent(key: &KeyChoice, link: &Link, step: PlayerStep) -> ExitCode {
    let mut session = match agent_session(key, link).await {
        Ok(session) => session,
        Err(code) => return code,
    };
    let answer = match step {
        PlayerStep::Invite(name) => session.crew_invite(&name).await,
        PlayerStep::Answer(accepted) => session.crew_answer(accepted).await,
        PlayerStep::Leave => session.crew_leave().await,
        PlayerStep::Dismiss(member) => session.crew_dismiss(member).await,
        PlayerStep::Join(registration, acceleration) => {
            session.vessel_join(&registration, acceleration).await
        }
        PlayerStep::Circle(radius, lap, retrograde) => {
            session.vessel_circle(radius, lap, retrograde).await
        }
        PlayerStep::Give(registration, quantity) => {
            session.fuel_give(&registration, quantity).await
        }
        PlayerStep::Refuel => session.refuel_request().await,
    };
    match answer {
        Ok(message) => line(&message),
        Err(ClientError::Connection(detail)) => {
            refusal("client.connection_failed", &[("detail", detail)])
        }
        Err(ClientError::Refused(reason)) => server_refusal(&reason),
        Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
    }
}

async fn station_presence_agent(
    key: &KeyChoice,
    link: &Link,
    module: u32,
    x_mm: i64,
    y_mm: i64,
    armed: bool,
    present: bool,
) -> ExitCode {
    let mut session = match agent_session(key, link).await {
        Ok(session) => session,
        Err(code) => return code,
    };
    match session
        .station_presence(module, x_mm, y_mm, armed, present)
        .await
    {
        Ok(message) => line(&message),
        Err(ClientError::Connection(detail)) => {
            refusal("client.connection_failed", &[("detail", detail)])
        }
        Err(ClientError::Refused(reason)) => server_refusal(&reason),
        Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
    }
}
async fn police_custody_agent(
    key: &KeyChoice,
    link: &Link,
    progress: Option<(u32, i64, i64, bool)>,
) -> ExitCode {
    let mut session = match agent_session(key, link).await {
        Ok(session) => session,
        Err(code) => return code,
    };
    let response = match progress {
        Some((module, x, y, arrived)) => session.police_escort(module, x, y, arrived).await,
        None => session.police_bail().await,
    };
    match response {
        Ok(message) => line(&message),
        Err(ClientError::Connection(detail)) => {
            refusal("client.connection_failed", &[("detail", detail)])
        }
        Err(ClientError::Refused(reason)) => server_refusal(&reason),
        Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
    }
}
async fn police_contact_agent(key: &KeyChoice, link: &Link, handle: u64) -> ExitCode {
    let mut session = match agent_session(key, link).await {
        Ok(session) => session,
        Err(code) => return code,
    };
    match session.police_contact(handle).await {
        Ok(message) => line(&message),
        Err(ClientError::Connection(detail)) => {
            refusal("client.connection_failed", &[("detail", detail)])
        }
        Err(ClientError::Refused(reason)) => server_refusal(&reason),
        Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
    }
}

#[allow(clippy::too_many_arguments)]
async fn contact_agent(
    key: &KeyChoice,
    link: &Link,
    kind: u8,
    target: u64,
    aux: u64,
    room: &str,
    station: bool,
    shot: bool,
    counter: bool,
) -> ExitCode {
    let mut session = match agent_session(key, link).await {
        Ok(session) => session,
        Err(code) => return code,
    };
    match session
        .contact(kind, target, aux, station, room, shot, counter)
        .await
    {
        Ok(message) => line(&message),
        Err(ClientError::Connection(detail)) => {
            refusal("client.connection_failed", &[("detail", detail)])
        }
        Err(ClientError::Refused(reason)) => server_refusal(&reason),
        Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
    }
}

async fn uniform_agent(
    key: &KeyChoice,
    link: &Link,
    member: Option<u64>,
    uniform: Option<u64>,
    station_member: Option<u64>,
) -> ExitCode {
    if [
        member.is_some(),
        uniform.is_some(),
        station_member.is_some(),
    ]
    .into_iter()
    .filter(|given| *given)
    .count()
        != 1
    {
        return refusal("client.bad_arguments", &[]);
    }
    let mut session = match agent_session(key, link).await {
        Ok(session) => session,
        Err(code) => return code,
    };
    let result = if let Some(member) = member {
        session.take_uniform(member).await
    } else if let Some(station_member) = station_member {
        session.take_station_uniform(station_member).await
    } else {
        session.wear_outfit(uniform.expect("uniform number")).await
    };
    match result {
        Ok(message) => line(&message),
        Err(ClientError::Connection(detail)) => {
            refusal("client.connection_failed", &[("detail", detail)])
        }
        Err(ClientError::Refused(reason)) => server_refusal(&reason),
        Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
    }
}

async fn quest_agent(key: &KeyChoice, link: &Link, kind: &str, quest: u64) -> ExitCode {
    let mut session = match agent_session(key, link).await {
        Ok(session) => session,
        Err(code) => return code,
    };
    match session.quest(kind, quest).await {
        Ok(message) => line(&message),
        Err(ClientError::Connection(detail)) => {
            refusal("client.connection_failed", &[("detail", detail)])
        }
        Err(ClientError::Refused(reason)) => server_refusal(&reason),
        Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
    }
}

/// The departure agent (`specs/noyau/ordre-de-depart.md`, section 3.5): the result of the order
/// as one line.
async fn depart_agent(key: &KeyChoice, link: &Link, to: &str, acceleration: i64) -> ExitCode {
    let mut session = match agent_session(key, link).await {
        Ok(session) => session,
        Err(code) => return code,
    };
    match session.depart(to, acceleration).await {
        Ok(message) => line(&message),
        Err(ClientError::Connection(detail)) => {
            refusal("client.connection_failed", &[("detail", detail)])
        }
        Err(ClientError::Refused(reason)) => server_refusal(&reason),
        Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
    }
}

/// The clearance agent (`specs/noyau/saut-et-emergence.md`, rule 1 bis): the result of the
/// order as one line.
async fn clearance_agent(
    key: &KeyChoice,
    link: &Link,
    to: &str,
    acceleration: i64,
    distance: i64,
) -> ExitCode {
    let mut session = match agent_session(key, link).await {
        Ok(session) => session,
        Err(code) => return code,
    };
    match session.clearance(to, acceleration, distance).await {
        Ok(message) => line(&message),
        Err(ClientError::Connection(detail)) => {
            refusal("client.connection_failed", &[("detail", detail)])
        }
        Err(ClientError::Refused(reason)) => server_refusal(&reason),
        Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
    }
}

/// The transponder agent: the result of the switch as one line.
async fn transponder_agent(key: &KeyChoice, link: &Link, on: bool) -> ExitCode {
    let mut session = match agent_session(key, link).await {
        Ok(session) => session,
        Err(code) => return code,
    };
    match session.transponder(on).await {
        Ok(message) => line(&message),
        Err(ClientError::Connection(detail)) => {
            refusal("client.connection_failed", &[("detail", detail)])
        }
        Err(ClientError::Refused(reason)) => server_refusal(&reason),
        Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
    }
}

/// The nav reset agent: the result of the reset as one line.
async fn nav_reset_agent(key: &KeyChoice, link: &Link) -> ExitCode {
    let mut session = match agent_session(key, link).await {
        Ok(session) => session,
        Err(code) => return code,
    };
    match session.nav_reset().await {
        Ok(message) => line(&message),
        Err(ClientError::Connection(detail)) => {
            refusal("client.connection_failed", &[("detail", detail)])
        }
        Err(ClientError::Refused(reason)) => server_refusal(&reason),
        Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
    }
}

/// The jump agent (`specs/noyau/saut-et-emergence.md`): the result of the order as one line.
async fn jump_agent(
    key: &KeyChoice,
    link: &Link,
    to: &str,
    overdrive: i64,
    orbit: Option<(i64, bool)>,
) -> ExitCode {
    let mut session = match agent_session(key, link).await {
        Ok(session) => session,
        Err(code) => return code,
    };
    match session.jump(to, overdrive, orbit).await {
        Ok(message) => line(&message),
        Err(ClientError::Connection(detail)) => {
            refusal("client.connection_failed", &[("detail", detail)])
        }
        Err(ClientError::Refused(reason)) => server_refusal(&reason),
        Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
    }
}

/// The agent of the onboard controls: the result of the setting as one line.
async fn system_agent(key: &KeyChoice, link: &Link, setting: [&str; 4]) -> ExitCode {
    let mut session = match agent_session(key, link).await {
        Ok(session) => session,
        Err(code) => return code,
    };
    let [subject, operation, target, value] = setting;
    match session.system_set(subject, operation, target, value).await {
        Ok(message) => line(&message),
        Err(ClientError::Connection(detail)) => {
            refusal("client.connection_failed", &[("detail", detail)])
        }
        Err(ClientError::Refused(reason)) => server_refusal(&reason),
        Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
    }
}

/// The order agent (`specs/noyau/ordres-a-l-equipage.md`, sections 3.2 and 3.10): the result of
/// the order as one line.
async fn order_agent(
    key: &KeyChoice,
    link: &Link,
    member: u64,
    kind: &str,
    room: Option<&str>,
    intercom: bool,
) -> ExitCode {
    let mut session = match agent_session(key, link).await {
        Ok(session) => session,
        Err(code) => return code,
    };
    match session.order(member, kind, room, intercom).await {
        Ok(message) => line(&message),
        Err(ClientError::Connection(detail)) => {
            refusal("client.connection_failed", &[("detail", detail)])
        }
        Err(ClientError::Refused(reason)) => server_refusal(&reason),
        Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
    }
}

async fn ramp_agent(key: &KeyChoice, link: &Link, open: bool) -> ExitCode {
    let mut session = match agent_session(key, link).await {
        Ok(session) => session,
        Err(code) => return code,
    };
    match session.command_ramp(open).await {
        Ok(message) => line(&message),
        Err(ClientError::Connection(detail)) => {
            refusal("client.connection_failed", &[("detail", detail)])
        }
        Err(ClientError::Refused(reason)) => server_refusal(&reason),
        Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
    }
}

async fn cargo_load_agent(
    key: &KeyChoice,
    link: &Link,
    container: u64,
    good: i64,
    quantity: i64,
    executor: Option<u64>,
) -> ExitCode {
    let mut session = match agent_session(key, link).await {
        Ok(session) => session,
        Err(code) => return code,
    };
    match session
        .load_cargo(container, good, quantity, executor)
        .await
    {
        Ok(message) => line(&message),
        Err(ClientError::Connection(detail)) => {
            refusal("client.connection_failed", &[("detail", detail)])
        }
        Err(ClientError::Refused(reason)) => server_refusal(&reason),
        Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
    }
}

async fn cargo_unload_agent(
    key: &KeyChoice,
    link: &Link,
    container: u64,
    quantity: i64,
    executor: Option<u64>,
) -> ExitCode {
    let mut session = match agent_session(key, link).await {
        Ok(session) => session,
        Err(code) => return code,
    };
    match session.unload_cargo(container, quantity, executor).await {
        Ok(message) => line(&message),
        Err(ClientError::Connection(detail)) => {
            refusal("client.connection_failed", &[("detail", detail)])
        }
        Err(ClientError::Refused(reason)) => server_refusal(&reason),
        Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
    }
}

/// One handling intention, as the Godot client asks it.
enum HandlingIntent {
    Begin {
        container: u64,
        direction: i64,
        executor: Option<u64>,
    },
    Transfer {
        container: u64,
        direction: i64,
        slot: i64,
    },
    Place {
        task: i64,
        slot: i64,
    },
    End {
        task: i64,
        cancel: bool,
    },
}

async fn handling_agent(key: &KeyChoice, link: &Link, intent: HandlingIntent) -> ExitCode {
    let mut session = match agent_session(key, link).await {
        Ok(session) => session,
        Err(code) => return code,
    };
    let result = match intent {
        HandlingIntent::Begin {
            container,
            direction,
            executor,
        } => session.handling_begin(container, direction, executor).await,
        HandlingIntent::Transfer {
            container,
            direction,
            slot,
        } => session.handling_transfer(container, direction, slot).await,
        HandlingIntent::Place { task, slot } => session.handling_place(task, slot).await,
        HandlingIntent::End { task, cancel } => session.handling_end(task, cancel).await,
    };
    match result {
        Ok(message) => line(&message),
        Err(ClientError::Connection(detail)) => {
            refusal("client.connection_failed", &[("detail", detail)])
        }
        Err(ClientError::Refused(reason)) => server_refusal(&reason),
        Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
    }
}

/// One delivery intention, as the Godot client asks it.
enum DeliveryIntent {
    Accept {
        contract: u64,
        vessel: u64,
        container: u64,
    },
    Documents {
        contract: u64,
        destination: u64,
        good: i64,
        quantity: i64,
        container: u64,
    },
    Inspection {
        contract: u64,
    },
    Seize {
        contract: u64,
    },
    Complete {
        contract: u64,
    },
    CounterEnter {
        issuer: Option<u64>,
        counter: u64,
    },
    CounterLeave,
    TerminalOpen,
    Basket {
        vessel: u64,
        lines: Vec<(u64, Option<u64>, Option<i64>)>,
    },
}

/// Reads a basket line given as contract:container or contract:container:quantity; an empty
/// container field means none.
fn basket_line(text: &str) -> Result<(u64, Option<u64>, Option<i64>), String> {
    let parts: Vec<&str> = text.split(':').collect();
    let number = |part: &str| part.parse::<u64>().map_err(|e| e.to_string());
    let container = |part: &str| match part {
        "" => Ok(None),
        part => number(part).map(Some),
    };
    match parts.as_slice() {
        [contract, held] => Ok((number(contract)?, container(held)?, None)),
        [contract, held, quantity] => Ok((
            number(contract)?,
            container(held)?,
            Some(quantity.parse::<i64>().map_err(|e| e.to_string())?),
        )),
        _ => Err("contract:container[:quantity]".into()),
    }
}

/// The delivery agents (`specs/noyau/contrats-de-livraison-et-stations-provisoires.md`): the same
/// session as the other intent agents, then the answer as one JSON line, which is what the Godot
/// client reads (`specs/noyau/client-connexion.md`, section 3.1).
async fn delivery_agent(key: &KeyChoice, link: &Link, intent: DeliveryIntent) -> ExitCode {
    let mut session = match agent_session(key, link).await {
        Ok(session) => session,
        Err(code) => return code,
    };
    let answer = match intent {
        DeliveryIntent::Accept {
            contract,
            vessel,
            container,
        } => session.delivery_accept(contract, vessel, container).await,
        DeliveryIntent::Documents {
            contract,
            destination,
            good,
            quantity,
            container,
        } => {
            session
                .delivery_documents(contract, destination, good, quantity, container)
                .await
        }
        DeliveryIntent::Inspection { contract } => session.delivery_inspection(contract).await,
        DeliveryIntent::Seize { contract } => session.delivery_seize(contract).await,
        DeliveryIntent::Complete { contract } => session.delivery_complete(contract).await,
        DeliveryIntent::CounterEnter { counter, issuer } => {
            session.counter_enter_faction(counter, issuer).await
        }
        DeliveryIntent::CounterLeave => session.counter_leave().await,
        DeliveryIntent::TerminalOpen => session.terminal_open().await,
        DeliveryIntent::Basket { vessel, lines } => session.basket_submit(vessel, &lines).await,
    };
    match answer {
        Ok(message) => line(&message),
        Err(ClientError::Connection(detail)) => {
            refusal("client.connection_failed", &[("detail", detail)])
        }
        Err(ClientError::Refused(reason)) => server_refusal(&reason),
        Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
    }
}

/// What the game tells the players at hand, one JSON object a line of the standard input; an
/// unreadable line is skipped. A thread of its own: the agent ends without waiting for a line.
fn said_by_the_game() -> tokio::sync::mpsc::Receiver<SignalBody> {
    let (say, said) = tokio::sync::mpsc::channel(64);
    std::thread::spawn(move || {
        for line in std::io::stdin().lines().map_while(Result::ok) {
            if let Ok(body) = serde_json::from_str(&line)
                && say.blocking_send(body).is_err()
            {
                break;
            }
        }
    });
    said
}

/// The following agent (`specs/noyau/radar-mfd.md`, section 3.1, and
/// `specs/noyau/bord-du-vaisseau.md`, section 3.3): one line per message sent at each tick, each
/// flushed at once, until the server ends the session.
async fn follow_agent(key: &KeyChoice, link: &Link) -> ExitCode {
    let mut session = match agent_session(key, link).await {
        Ok(session) => session,
        Err(code) => return code,
    };
    let mut said = said_by_the_game();
    let mut listening = true;
    loop {
        let pushed = tokio::select! {
            pushed = session.next_pushed() => pushed,
            body = said.recv(), if listening => match body {
                Some(body) => match session.signal(body).await {
                    Ok(()) => continue,
                    Err(refused) => Err(refused),
                },
                // Nobody speaks to this agent (any more): it still follows.
                None => {
                    listening = false;
                    continue;
                }
            },
        };
        match pushed {
            Ok(Some(image)) => {
                if line(&image) != ExitCode::SUCCESS {
                    return ExitCode::FAILURE;
                }
                if std::io::Write::flush(&mut std::io::stdout()).is_err() {
                    return ExitCode::FAILURE;
                }
            }
            Ok(None) => return ExitCode::SUCCESS,
            Err(ClientError::Connection(detail)) => {
                return refusal("client.connection_failed", &[("detail", detail)]);
            }
            Err(ClientError::Refused(reason)) => return server_refusal(&reason),
            Err(ClientError::Unexpected) => return refusal("client.unexpected_reply", &[]),
        }
    }
}

/// The session of an agent, or the exit code of the refusal line it printed.
async fn agent_session(key: &KeyChoice, link: &Link) -> Result<Session, ExitCode> {
    let signing = match key.load() {
        Ok(signing) => signing,
        Err(e) => return Err(refusal(e.message_id(), &[])),
    };
    let trust = match link.trust() {
        Ok(trust) => trust,
        Err(e) => return Err(refusal(e.message_id(), &[])),
    };
    let cert = match std::fs::read(&trust) {
        Ok(cert) => cert,
        Err(_) => {
            return Err(refusal(
                "client.certificate_unreadable",
                &[("path", trust.display().to_string())],
            ));
        }
    };
    match Session::connect(&link.server, CertificateDer::from(cert), signing).await {
        Ok(session) => Ok(session),
        Err(ClientError::Connection(detail)) => {
            Err(refusal("client.connection_failed", &[("detail", detail)]))
        }
        Err(ClientError::Refused(reason)) => Err(server_refusal(&reason)),
        Err(ClientError::Unexpected) => Err(refusal("client.unexpected_reply", &[])),
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    let catalog = Catalog::french();
    let key = match KeyChoice::of(cli.key, cli.invitation) {
        Ok(key) => key,
        Err(e) => return refusal(e.message_id(), &[]),
    };
    match cli.command {
        Command::Keygen => match key.generate() {
            Ok(k) => {
                let public = encode_device_key(&k.verifying_key());
                show(catalog.render("client.key.public", &[("public", public)]));
                ExitCode::SUCCESS
            }
            Err(e) => fail(&catalog, e.message_id(), &[]),
        },
        Command::Where(link) => match open(&catalog, &key, &link).await {
            Ok(mut s) => finish(&catalog, s.position().await),
            Err(code) => code,
        },
        Command::LogbookRead { link, logbook } => match open(&catalog, &key, &link).await {
            Ok(mut s) => finish(&catalog, s.read_logbook(logbook).await),
            Err(code) => code,
        },
        Command::LogbookAdd {
            link,
            logbook,
            category,
            claim_type,
            params: raw,
            id,
        } => {
            let mut parsed = vec![];
            for p in &raw {
                match params::parse_param(p) {
                    Some(kv) => parsed.push(kv),
                    None => return fail(&catalog, "client.bad_param", &[("param", p.clone())]),
                }
            }
            match open(&catalog, &key, &link).await {
                Ok(mut s) => finish(
                    &catalog,
                    s.add_claim(logbook, &category, &claim_type, parsed, id)
                        .await,
                ),
                Err(code) => code,
            }
        }
        Command::View {
            view,
            link,
            logbook,
        } => agent(&key, &link, &view, logbook).await,
        Command::Follow(link) => follow_agent(&key, &link).await,
        Command::CrewInvite { link, name } => {
            player_agent(&key, &link, PlayerStep::Invite(name)).await
        }
        Command::CrewAnswer { link, accepted } => {
            player_agent(&key, &link, PlayerStep::Answer(accepted)).await
        }
        Command::CrewLeave { link } => player_agent(&key, &link, PlayerStep::Leave).await,
        Command::CrewDismiss { link, member } => {
            player_agent(&key, &link, PlayerStep::Dismiss(member)).await
        }
        Command::Move { link, room } => move_agent(&key, &link, &room).await,
        Command::Hit {
            link,
            member,
            counter,
            station_member,
            issuer,
        } => hit_agent(&key, &link, member, counter, station_member, issuer).await,
        Command::StationShot {
            link,
            module,
            x_mm,
            y_mm,
        } => station_event_agent(&key, &link, None, module, x_mm, y_mm).await,
        Command::Door {
            link,
            action,
            station,
            first,
            second,
            side,
            generation,
        } => {
            let door = DoorReport {
                station,
                first,
                second,
                side,
                generation,
            };
            door_agent(&key, &link, &action, door).await
        }
        Command::PoliceEscort {
            link,
            module,
            x_mm,
            y_mm,
            arrived,
        } => police_custody_agent(&key, &link, Some((module, x_mm, y_mm, arrived))).await,
        Command::MealEat { link, coffee } => {
            let mut session = match agent_session(&key, &link).await {
                Ok(session) => session,
                Err(code) => return code,
            };
            match session.meal_eat(coffee).await {
                Ok(message) => line(&message),
                Err(ClientError::Connection(detail)) => {
                    refusal("client.connection_failed", &[("detail", detail)])
                }
                Err(ClientError::Refused(reason)) => server_refusal(&reason),
                Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
            }
        }
        Command::RestChange { link, asleep } => {
            let mut session = match agent_session(&key, &link).await {
                Ok(session) => session,
                Err(code) => return code,
            };
            match session.rest_change(asleep).await {
                Ok(message) => line(&message),
                Err(ClientError::Connection(detail)) => {
                    refusal("client.connection_failed", &[("detail", detail)])
                }
                Err(ClientError::Refused(reason)) => server_refusal(&reason),
                Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
            }
        }
        Command::Recover { link } => {
            let mut session = match agent_session(&key, &link).await {
                Ok(session) => session,
                Err(code) => return code,
            };
            match session.recover().await {
                Ok(message) => line(&message),
                Err(ClientError::Connection(detail)) => {
                    refusal("client.connection_failed", &[("detail", detail)])
                }
                Err(ClientError::Refused(reason)) => server_refusal(&reason),
                Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
            }
        }
        Command::InterceptionResolve {
            link,
            outcome,
            damaged,
        } => {
            let mut session = match agent_session(&key, &link).await {
                Ok(session) => session,
                Err(code) => return code,
            };
            match session.interception_resolve(&outcome, &damaged).await {
                Ok(message) => line(&message),
                Err(ClientError::Connection(detail)) => {
                    refusal("client.connection_failed", &[("detail", detail)])
                }
                Err(ClientError::Refused(reason)) => server_refusal(&reason),
                Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
            }
        }
        Command::TorpedoLaunch { link } => {
            let mut session = match agent_session(&key, &link).await {
                Ok(session) => session,
                Err(code) => return code,
            };
            match session.torpedo_launch().await {
                Ok(message) => line(&message),
                Err(ClientError::Connection(detail)) => {
                    refusal("client.connection_failed", &[("detail", detail)])
                }
                Err(ClientError::Refused(reason)) => server_refusal(&reason),
                Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
            }
        }
        Command::CanteenMeal { link, module } => {
            let mut session = match agent_session(&key, &link).await {
                Ok(session) => session,
                Err(code) => return code,
            };
            match session.canteen_meal(module).await {
                Ok(message) => line(&message),
                Err(ClientError::Connection(detail)) => {
                    refusal("client.connection_failed", &[("detail", detail)])
                }
                Err(ClientError::Refused(reason)) => server_refusal(&reason),
                Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
            }
        }
        Command::ClinicCare { link, module } => {
            let mut session = match agent_session(&key, &link).await {
                Ok(session) => session,
                Err(code) => return code,
            };
            match session.clinic_care(module).await {
                Ok(message) => line(&message),
                Err(ClientError::Connection(detail)) => {
                    refusal("client.connection_failed", &[("detail", detail)])
                }
                Err(ClientError::Refused(reason)) => server_refusal(&reason),
                Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
            }
        }
        Command::ShopItem {
            link,
            module,
            offer,
        } => {
            let mut session = match agent_session(&key, &link).await {
                Ok(session) => session,
                Err(code) => return code,
            };
            match session.shop_item(module, offer).await {
                Ok(message) => line(&message),
                Err(ClientError::Connection(detail)) => {
                    refusal("client.connection_failed", &[("detail", detail)])
                }
                Err(ClientError::Refused(reason)) => server_refusal(&reason),
                Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
            }
        }
        Command::ShopVessel {
            link,
            module,
            offer,
            trade_in,
        } => {
            let mut session = match agent_session(&key, &link).await {
                Ok(session) => session,
                Err(code) => return code,
            };
            match session.shop_vessel(module, offer, trade_in).await {
                Ok(message) => line(&message),
                Err(ClientError::Connection(detail)) => {
                    refusal("client.connection_failed", &[("detail", detail)])
                }
                Err(ClientError::Refused(reason)) => server_refusal(&reason),
                Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
            }
        }
        Command::ShopEquipment {
            link,
            module,
            offer,
        } => {
            let mut session = match agent_session(&key, &link).await {
                Ok(session) => session,
                Err(code) => return code,
            };
            match session.shop_equipment(module, offer).await {
                Ok(message) => line(&message),
                Err(ClientError::Connection(detail)) => {
                    refusal("client.connection_failed", &[("detail", detail)])
                }
                Err(ClientError::Refused(reason)) => server_refusal(&reason),
                Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
            }
        }
        Command::SwitchVessel {
            link,
            module,
            vessel,
        } => {
            let mut session = match agent_session(&key, &link).await {
                Ok(session) => session,
                Err(code) => return code,
            };
            match session.command_vessel(module, vessel).await {
                Ok(message) => line(&message),
                Err(ClientError::Connection(detail)) => {
                    refusal("client.connection_failed", &[("detail", detail)])
                }
                Err(ClientError::Refused(reason)) => server_refusal(&reason),
                Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
            }
        }
        Command::PoliceBail { link } => police_custody_agent(&key, &link, None).await,
        Command::PoliceContact { link, handle } => police_contact_agent(&key, &link, handle).await,
        Command::Contact {
            link,
            kind,
            target,
            aux,
            room,
            station,
            shot,
            counter,
        } => {
            contact_agent(
                &key, &link, kind, target, aux, &room, station, shot, counter,
            )
            .await
        }
        Command::ContactRepair {
            link,
            target,
            room,
            station,
        } => {
            let mut session = match agent_session(&key, &link).await {
                Ok(session) => session,
                Err(code) => return code,
            };
            match session.contact_repair(target, station, &room).await {
                Ok(message) => line(&message),
                Err(ClientError::Connection(detail)) => {
                    refusal("client.connection_failed", &[("detail", detail)])
                }
                Err(ClientError::Refused(reason)) => server_refusal(&reason),
                Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
            }
        }
        Command::StationPresence {
            link,
            module,
            x_mm,
            y_mm,
            armed,
            present,
        } => station_presence_agent(&key, &link, module, x_mm, y_mm, armed, present).await,
        Command::StationPasserHit {
            link,
            slot,
            x_mm,
            y_mm,
        } => station_event_agent(&key, &link, Some(slot), 0, x_mm, y_mm).await,
        Command::UniformTake {
            link,
            member,
            station_member,
        } => uniform_agent(&key, &link, member, None, station_member).await,
        Command::OutfitWear { link, uniform } => {
            uniform_agent(&key, &link, None, Some(uniform), None).await
        }
        Command::PersonalItemTransfer {
            link,
            item,
            target,
            to,
        } => match agent_session(&key, &link).await {
            Ok(mut session) => match session.transfer_personal_item(item, &target, to).await {
                Ok(message) => line(&message),
                Err(ClientError::Connection(detail)) => {
                    refusal("client.connection_failed", &[("detail", detail)])
                }
                Err(ClientError::Refused(reason)) => server_refusal(&reason),
                Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
            },
            Err(code) => code,
        },
        Command::PersonalItemEquip { link, item } => match agent_session(&key, &link).await {
            Ok(mut session) => match session.equip_personal_item(item).await {
                Ok(message) => line(&message),
                Err(ClientError::Connection(detail)) => {
                    refusal("client.connection_failed", &[("detail", detail)])
                }
                Err(ClientError::Refused(reason)) => server_refusal(&reason),
                Err(ClientError::Unexpected) => refusal("client.unexpected_reply", &[]),
            },
            Err(code) => code,
        },
        Command::QuestAccept { link, quest } => {
            quest_agent(&key, &link, "quest.accept", quest).await
        }
        Command::QuestDeliver { link, quest } => {
            quest_agent(&key, &link, "quest.deliver", quest).await
        }
        Command::Depart {
            link,
            to,
            acceleration,
        } => depart_agent(&key, &link, &to, acceleration).await,
        Command::Transponder { link, off } => transponder_agent(&key, &link, !off).await,
        Command::NavReset { link } => nav_reset_agent(&key, &link).await,
        Command::VesselJoin {
            link,
            registration,
            acceleration,
        } => player_agent(&key, &link, PlayerStep::Join(registration, acceleration)).await,
        Command::VesselCircle {
            link,
            radius,
            lap,
            retrograde,
        } => player_agent(&key, &link, PlayerStep::Circle(radius, lap, retrograde)).await,
        Command::FuelGive {
            link,
            registration,
            quantity,
        } => player_agent(&key, &link, PlayerStep::Give(registration, quantity)).await,
        Command::RefuelRequest { link } => player_agent(&key, &link, PlayerStep::Refuel).await,
        Command::Clearance {
            link,
            to,
            acceleration,
            distance,
        } => clearance_agent(&key, &link, &to, acceleration, distance).await,
        Command::Jump {
            link,
            to,
            overdrive,
            altitude,
            retrograde,
        } => {
            let orbit = altitude.map(|altitude| (altitude, retrograde));
            jump_agent(&key, &link, &to, overdrive, orbit).await
        }
        Command::SystemSet {
            link,
            subject,
            operation,
            target,
            value,
        } => system_agent(&key, &link, [&subject, &operation, &target, &value]).await,
        Command::Order {
            link,
            member,
            kind,
            room,
            intercom,
        } => order_agent(&key, &link, member, &kind, room.as_deref(), intercom).await,
        Command::Ramp { link, open } => ramp_agent(&key, &link, open).await,
        Command::CargoLoad {
            link,
            container,
            good,
            quantity,
            executor,
        } => cargo_load_agent(&key, &link, container, good, quantity, executor).await,
        Command::CargoUnload {
            link,
            container,
            quantity,
            executor,
        } => cargo_unload_agent(&key, &link, container, quantity, executor).await,
        Command::HandlingBegin {
            link,
            container,
            direction,
            executor,
        } => {
            let intent = HandlingIntent::Begin {
                container,
                direction,
                executor,
            };
            handling_agent(&key, &link, intent).await
        }
        Command::HandlingTransfer {
            link,
            container,
            direction,
            slot,
        } => {
            let intent = HandlingIntent::Transfer {
                container,
                direction,
                slot,
            };
            handling_agent(&key, &link, intent).await
        }
        Command::HandlingPlace { link, task, slot } => {
            handling_agent(&key, &link, HandlingIntent::Place { task, slot }).await
        }
        Command::HandlingEnd { link, task, cancel } => {
            handling_agent(&key, &link, HandlingIntent::End { task, cancel }).await
        }
        Command::CounterEnter {
            link,
            counter,
            issuer,
        } => {
            delivery_agent(
                &key,
                &link,
                DeliveryIntent::CounterEnter { counter, issuer },
            )
            .await
        }
        Command::CounterLeave(link) => {
            delivery_agent(&key, &link, DeliveryIntent::CounterLeave).await
        }
        Command::TerminalOpen(link) => {
            delivery_agent(&key, &link, DeliveryIntent::TerminalOpen).await
        }
        Command::BasketSubmit {
            link,
            vessel,
            lines,
        } => delivery_agent(&key, &link, DeliveryIntent::Basket { vessel, lines }).await,
        Command::DeliveryAccept {
            link,
            contract,
            vessel,
            container,
        } => {
            delivery_agent(
                &key,
                &link,
                DeliveryIntent::Accept {
                    contract,
                    vessel,
                    container,
                },
            )
            .await
        }
        Command::DeliveryDocuments {
            link,
            contract,
            destination,
            good,
            quantity,
            container,
        } => {
            delivery_agent(
                &key,
                &link,
                DeliveryIntent::Documents {
                    contract,
                    destination,
                    good,
                    quantity,
                    container,
                },
            )
            .await
        }
        Command::DeliveryInspection { link, contract } => {
            delivery_agent(&key, &link, DeliveryIntent::Inspection { contract }).await
        }
        Command::DeliverySeize { link, contract } => {
            delivery_agent(&key, &link, DeliveryIntent::Seize { contract }).await
        }
        Command::DeliveryComplete { link, contract } => {
            delivery_agent(&key, &link, DeliveryIntent::Complete { contract }).await
        }
    }
}
