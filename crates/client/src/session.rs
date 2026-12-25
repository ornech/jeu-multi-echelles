//! A session with the server: TLS 1.3 to the pinned certificate, WebSocket, `hello`, then
//! `auth.response` signing the offer. Every later message carries a strictly increasing counter
//! from 1. Signatures and TLS come from `protocol`: no cryptography here.

use std::fmt;

use ed25519_dalek::SigningKey;
use futures_util::{SinkExt, StreamExt};
use protocol::message::{
    AuthBody, Frame, Hello, HelloMarker, IntentBody, QueryBody, ServerMessage, SignalBody, Signed,
    SubmitBody,
};
use protocol::signing::{encode_device_key, sign};
use rustls::pki_types::{CertificateDer, ServerName};
use serde_json::{Value, json};
use tokio::net::TcpStream;
use tokio_rustls::{TlsConnector, client::TlsStream};
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::Message;

use crate::intent_id::new_intent_id;

/// Why a session could not be opened or used.
#[derive(Debug)]
pub enum ClientError {
    /// Network, TLS (including a certificate that is not the pinned one) or WebSocket failure.
    Connection(String),
    /// The server refused before the session was open, with this reason identifier.
    Refused(String),
    /// The server's answer was not the expected message.
    Unexpected,
}

impl fmt::Display for ClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ClientError::Connection(detail) => write!(f, "{detail}"),
            ClientError::Refused(reason) => write!(f, "{reason}"),
            ClientError::Unexpected => write!(f, "unexpected reply"),
        }
    }
}

type Socket = WebSocketStream<TlsStream<TcpStream>>;

pub struct Session {
    socket: Socket,
    key: SigningKey,
    version: u32,
    id: String,
    counter: u64,
    request: u64,
    /// The last radar image the server sent without request (specs/noyau/radar-de-bord.md).
    radar: Option<ServerMessage>,
    /// The fixed port plan last pushed by the server.
    port_layout: Option<ServerMessage>,
    /// The last `aboard` message the server sent without request
    /// (specs/noyau/bord-du-vaisseau.md, section 3.1).
    aboard: Option<ServerMessage>,
    /// The sky, sent once after the authentication (specs/noyau/vue-pilote.md, section 3.2).
    sky: Option<ServerMessage>,
    /// The last pilot's image (specs/noyau/vue-pilote.md, section 3.3).
    pilot: Option<ServerMessage>,
    /// The latest onboard systems projection.
    systems: Option<ServerMessage>,
}

fn connection<E: fmt::Display>(e: E) -> ClientError {
    ClientError::Connection(e.to_string())
}

impl Session {
    pub async fn connect(
        addr: &str,
        pinned: CertificateDer<'static>,
        key: SigningKey,
    ) -> Result<Session, ClientError> {
        let config = protocol::client_config(pinned).map_err(connection)?;
        let tcp = TcpStream::connect(addr).await.map_err(connection)?;
        let name = ServerName::try_from("localhost").map_err(connection)?;
        let tls = TlsConnector::from(config)
            .connect(name, tcp)
            .await
            .map_err(connection)?;
        let (socket, _) = tokio_tungstenite::client_async("wss://localhost/", tls)
            .await
            .map_err(connection)?;
        let device = encode_device_key(&key.verifying_key());
        let mut session = Session {
            socket,
            key,
            version: 0,
            id: String::new(),
            counter: 0,
            request: 0,
            radar: None,
            port_layout: None,
            aboard: None,
            sky: None,
            pilot: None,
            systems: None,
        };
        let versions = vec![1];
        let formats = vec!["json".to_owned()];
        let hello = Hello {
            kind: HelloMarker::Hello,
            versions: versions.clone(),
            formats: formats.clone(),
            device: device.clone(),
        };
        session
            .send_text(serde_json::to_string(&hello).map_err(connection)?)
            .await?;
        let ServerMessage::HelloAccepted {
            version,
            session: id,
            challenge,
            ..
        } = session.receive().await?
        else {
            return Err(ClientError::Unexpected);
        };
        session.version = version;
        session.id = id;
        // The offer is repeated in the signed body: a downgrade cannot go unnoticed.
        let auth = Signed::AuthResponse(AuthBody {
            challenge,
            device,
            versions,
            formats,
        });
        match session.exchange(&auth, 0).await? {
            ServerMessage::AuthAccepted {} => Ok(session),
            _ => Err(ClientError::Unexpected),
        }
    }

    async fn send_text(&mut self, text: String) -> Result<(), ClientError> {
        self.socket
            .send(Message::text(text))
            .await
            .map_err(connection)
    }

    async fn receive(&mut self) -> Result<ServerMessage, ClientError> {
        loop {
            match self.socket.next().await {
                Some(Ok(Message::Text(t))) => {
                    let message: ServerMessage =
                        serde_json::from_str(t.as_str()).map_err(|_| ClientError::Unexpected)?;
                    return match message {
                        // Sent at each tick, never an answer: kept aside.
                        ServerMessage::Radar { .. } => {
                            self.radar = Some(message);
                            continue;
                        }
                        ServerMessage::PortLayout { .. } => {
                            self.port_layout = Some(message);
                            continue;
                        }
                        ServerMessage::Aboard { .. } => {
                            self.aboard = Some(message);
                            continue;
                        }
                        ServerMessage::Sky { .. } => {
                            self.sky = Some(message);
                            continue;
                        }
                        ServerMessage::Pilot { .. } => {
                            self.pilot = Some(message);
                            continue;
                        }
                        ServerMessage::Systems { .. } => {
                            self.systems = Some(message);
                            continue;
                        }
                        // Told between two players: worth nothing once late.
                        ServerMessage::Signal { .. } => continue,
                        // Before the session is open, a refusal is the end of the attempt.
                        ServerMessage::Refusal {
                            request: None,
                            reason,
                        } => Err(ClientError::Refused(reason)),
                        other => Ok(other),
                    };
                }
                Some(Ok(Message::Ping(_) | Message::Pong(_))) => continue,
                Some(Ok(_)) | None => return Err(ClientError::Connection("closed".into())),
                Some(Err(e)) => return Err(connection(e)),
            }
        }
    }

    async fn exchange(
        &mut self,
        message: &Signed,
        counter: u64,
    ) -> Result<ServerMessage, ClientError> {
        let proof = sign(&self.key, self.version, &self.id, counter, message);
        let frame = Frame::new(&self.id, counter, message, proof);
        self.send_text(serde_json::to_string(&frame).map_err(connection)?)
            .await?;
        self.receive().await
    }

    /// Sends a signed message with the next counter and returns the server's answer.
    async fn call(&mut self, message: Signed) -> Result<ServerMessage, ClientError> {
        self.counter += 1;
        let counter = self.counter;
        self.exchange(&message, counter).await
    }

    /// The next radar image (`specs/noyau/radar-mfd.md`, section 3.1): one kept aside first, else
    /// the next one the server sends. `None` once the server has closed the session; any other
    /// message is unexpected, since no request is pending.
    pub async fn next_radar(&mut self) -> Result<Option<ServerMessage>, ClientError> {
        loop {
            match self.next_pushed().await? {
                Some(
                    ServerMessage::Aboard { .. }
                    | ServerMessage::PortLayout { .. }
                    | ServerMessage::Sky { .. }
                    | ServerMessage::Pilot { .. }
                    | ServerMessage::Systems { .. }
                    | ServerMessage::Signal { .. },
                ) => continue,
                other => return Ok(other),
            }
        }
    }

    /// The next message the server sends without request, `sky`, `radar`, `aboard` or `pilot`
    /// (specs/noyau/bord-du-vaisseau.md, section 3.3; specs/noyau/vue-pilote.md, section 3.3):
    /// those kept aside first, in that order.
    /// `None` once the server has closed the session; any other message is unexpected.
    pub async fn next_pushed(&mut self) -> Result<Option<ServerMessage>, ClientError> {
        for kept in [
            &mut self.sky,
            &mut self.radar,
            &mut self.port_layout,
            &mut self.aboard,
            &mut self.pilot,
            &mut self.systems,
        ] {
            if let Some(message) = kept.take() {
                return Ok(Some(message));
            }
        }
        loop {
            match self.socket.next().await {
                Some(Ok(Message::Text(t))) => {
                    let message: ServerMessage =
                        serde_json::from_str(t.as_str()).map_err(|_| ClientError::Unexpected)?;
                    return match message {
                        ServerMessage::Radar { .. }
                        | ServerMessage::PortLayout { .. }
                        | ServerMessage::Aboard { .. }
                        | ServerMessage::Sky { .. }
                        | ServerMessage::Pilot { .. }
                        | ServerMessage::Systems { .. }
                        | ServerMessage::Signal { .. } => Ok(Some(message)),
                        _ => Err(ClientError::Unexpected),
                    };
                }
                Some(Ok(Message::Ping(_) | Message::Pong(_))) => continue,
                Some(Ok(Message::Close(_))) | None => return Ok(None),
                Some(Ok(_)) => return Err(ClientError::Unexpected),
                Some(Err(e)) => return Err(connection(e)),
            }
        }
    }

    /// Tells the players at hand; the server never answers.
    pub async fn signal(&mut self, body: SignalBody) -> Result<(), ClientError> {
        self.counter += 1;
        let message = Signed::Signal(body);
        let proof = sign(&self.key, self.version, &self.id, self.counter, &message);
        let frame = Frame::new(&self.id, self.counter, &message, proof);
        self.send_text(serde_json::to_string(&frame).map_err(connection)?)
            .await
    }

    async fn submit_kind(
        &mut self,
        kind: &str,
        payload: serde_json::Value,
    ) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: kind.into(),
                type_version: 1,
                payload,
            },
        }))
        .await
    }

    /// Invites a player of the port, by name, in the crew of the vessel the character commands.
    pub async fn crew_invite(&mut self, name: &str) -> Result<ServerMessage, ClientError> {
        self.submit_kind("crew.invite", json!({"name": name})).await
    }

    pub async fn crew_answer(&mut self, accepted: bool) -> Result<ServerMessage, ClientError> {
        self.submit_kind("crew.invite.answer", json!({"accepted": accepted}))
            .await
    }

    pub async fn crew_leave(&mut self) -> Result<ServerMessage, ClientError> {
        self.submit_kind("crew.leave", json!({})).await
    }

    pub async fn crew_dismiss(&mut self, member: u64) -> Result<ServerMessage, ClientError> {
        self.submit_kind("crew.dismiss", json!({"member": member}))
            .await
    }

    /// Leaves to join the drifting vessel of another player.
    pub async fn vessel_join(
        &mut self,
        registration: &str,
        acceleration_mm_s2: i64,
    ) -> Result<ServerMessage, ClientError> {
        let payload =
            json!({"registration": registration, "acceleration_mm_s2": acceleration_mm_s2});
        self.submit_kind("vessel.join", payload).await
    }

    /// Goes around the vessel joined, under thrust.
    pub async fn vessel_circle(
        &mut self,
        radius_m: i64,
        lap_s: i64,
        retrograde: bool,
    ) -> Result<ServerMessage, ClientError> {
        let payload = json!({"radius_m": radius_m, "lap_s": lap_s, "retrograde": retrograde});
        self.submit_kind("vessel.circle", payload).await
    }

    /// Calls a tanker to the vessel in flight.
    pub async fn refuel_request(&mut self) -> Result<ServerMessage, ClientError> {
        self.submit_kind("vessel.refuel.request", json!({})).await
    }

    /// Gives fuel to the vessel of another player, alongside.
    pub async fn fuel_give(
        &mut self,
        registration: &str,
        quantity_kg: i64,
    ) -> Result<ServerMessage, ClientError> {
        let payload = json!({"registration": registration, "quantity_kg": quantity_kg});
        self.submit_kind("vessel.fuel.give", payload).await
    }

    /// The last radar image received, if any.
    pub fn last_radar(&self) -> Option<&ServerMessage> {
        self.radar.as_ref()
    }

    fn next_request(&mut self) -> u64 {
        self.request += 1;
        self.request
    }

    pub async fn position(&mut self) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::Query(QueryBody::Position { request }))
            .await
    }

    pub async fn read_logbook(
        &mut self,
        logbook: Option<u64>,
    ) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::Query(QueryBody::Logbook { request, logbook }))
            .await
    }

    /// The sheet of the vessel whose place is the character's place.
    pub async fn vessel(&mut self) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::Query(QueryBody::Vessel { request }))
            .await
    }

    /// Local delivery contracts at the character's current station.
    pub async fn delivery_contracts(&mut self) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::Query(QueryBody::DeliveryContracts { request }))
            .await
    }

    /// The prices the character read (terminal, R9 to R11).
    pub async fn market_prices(&mut self) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::Query(QueryBody::MarketPrices { request }))
            .await
    }

    /// The own balance of the character (`specs/noyau/vue-du-solde.md`).
    pub async fn balance(&mut self) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::Query(QueryBody::Balance { request }))
            .await
    }

    pub async fn personal_items(&mut self) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::Query(QueryBody::PersonalItems { request }))
            .await
    }

    /// Asks the character to walk to `room` of its vessel (`character.room.move` v1,
    /// specs/noyau/presence-a-bord.md).
    pub async fn move_to(&mut self, room: &str) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "character.room.move".into(),
                type_version: 1,
                payload: json!({"room": room}),
            },
        }))
        .await
    }

    /// Reports a hit on a crew member by its number in the aboard view.
    pub async fn projectile_hit(&mut self, member: u64) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "character.projectile.hit.report".into(),
                type_version: 1,
                payload: json!({"member": member}),
            },
        }))
        .await
    }

    /// The character finishes a meal, or a coffee, served aboard.
    pub async fn meal_eat(&mut self, coffee: bool) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "character.meal.eat".into(),
                type_version: 1,
                payload: json!({"coffee": coffee}),
            },
        }))
        .await
    }

    /// The character falls asleep or wakes up.
    pub async fn rest_change(&mut self, asleep: bool) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "character.rest.change".into(),
                type_version: 1,
                payload: json!({"asleep": asleep}),
            },
        }))
        .await
    }

    /// How the encounter of the character's vessel ended, and the systems it damaged.
    pub async fn interception_resolve(
        &mut self,
        outcome: &str,
        damaged: &[String],
    ) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "vessel.interception.resolve".into(),
                type_version: 1,
                payload: json!({"outcome": outcome, "damaged": damaged}),
            },
        }))
        .await
    }

    /// A torpedo of the character's vessel leaves for its attacker (`vessel.torpedo.launch` v1).
    pub async fn torpedo_launch(&mut self) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "vessel.torpedo.launch".into(),
                type_version: 1,
                payload: json!({}),
            },
        }))
        .await
    }

    /// The character, down for long enough, stands up again.
    pub async fn recover(&mut self) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "character.recover".into(),
                type_version: 1,
                payload: json!({}),
            },
        }))
        .await
    }

    pub async fn station_character_hit(
        &mut self,
        handle: u64,
    ) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "station.character.hit.report".into(),
                type_version: 1,
                payload: json!({"handle": handle}),
            },
        }))
        .await
    }
    pub async fn police_escort(
        &mut self,
        module: u32,
        x_mm: i64,
        y_mm: i64,
        arrived: bool,
    ) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "station.police.escort.report".into(),
                type_version: 1,
                payload: json!({"module": module, "x_mm": x_mm, "y_mm": y_mm, "arrived": arrived}),
            },
        }))
        .await
    }
    pub async fn canteen_meal(&mut self, module: u32) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "station.canteen.meal.order".into(),
                type_version: 1,
                payload: json!({"module": module}),
            },
        }))
        .await
    }

    pub async fn clinic_care(&mut self, module: u32) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "station.clinic.care.order".into(),
                type_version: 1,
                payload: json!({"module": module}),
            },
        }))
        .await
    }

    pub async fn shop_item(
        &mut self,
        module: u32,
        offer: u64,
    ) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "station.shop.item.order".into(),
                type_version: 1,
                payload: json!({"module": module, "offer": offer}),
            },
        }))
        .await
    }

    pub async fn shop_vessel(
        &mut self,
        module: u32,
        offer: u64,
        trade_in: bool,
    ) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "station.shop.vessel.order".into(),
                type_version: 1,
                payload: json!({"module": module, "offer": offer, "trade_in": trade_in}),
            },
        }))
        .await
    }

    pub async fn shop_equipment(
        &mut self,
        module: u32,
        offer: u64,
    ) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "station.shop.equipment.order".into(),
                type_version: 1,
                payload: json!({"module": module, "offer": offer}),
            },
        }))
        .await
    }

    pub async fn command_vessel(
        &mut self,
        module: u32,
        vessel: u64,
    ) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "station.shop.vessel.command".into(),
                type_version: 1,
                payload: json!({"module": module, "vessel": vessel}),
            },
        }))
        .await
    }

    pub async fn police_bail(&mut self) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "station.police.bail.pay".into(),
                type_version: 1,
                payload: json!({}),
            },
        }))
        .await
    }
    pub async fn police_contact(&mut self, handle: u64) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "station.police.contact.report".into(),
                type_version: 1,
                payload: json!({"handle": handle}),
            },
        }))
        .await
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn contact(
        &mut self,
        kind: u8,
        target: u64,
        aux: u64,
        station: bool,
        room: &str,
        shot: bool,
        counter: bool,
    ) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "contact.report".into(),
                type_version: 1,
                payload: json!({"kind": kind, "target": target, "aux": aux,
                    "station": station, "room": room, "shot": shot, "counter": counter}),
            },
        }))
        .await
    }

    pub async fn contact_repair(
        &mut self,
        target: u64,
        station: bool,
        room: &str,
    ) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "contact.repair".into(),
                type_version: 1,
                payload: json!({"target": target, "station": station, "room": room}),
            },
        }))
        .await
    }

    pub async fn door(
        &mut self,
        action: &str,
        door: DoorReport,
    ) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: format!("door.{action}"),
                type_version: 1,
                payload: json!({
                    "station": door.station,
                    "first": door.first,
                    "second": door.second,
                    "side": door.side,
                    "generation": door.generation,
                }),
            },
        }))
        .await
    }

    pub async fn station_shot(
        &mut self,
        module: u32,
        x_mm: i64,
        y_mm: i64,
    ) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "station.shot.fire".into(),
                type_version: 1,
                payload: json!({"module": module, "x_mm": x_mm, "y_mm": y_mm}),
            },
        }))
        .await
    }

    pub async fn station_presence(
        &mut self,
        module: u32,
        x_mm: i64,
        y_mm: i64,
        armed: bool,
        present: bool,
    ) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "station.presence.report".into(),
                type_version: 1,
                payload: json!({"module": module, "x_mm": x_mm, "y_mm": y_mm, "armed": armed, "present": present}),
            },
        })).await
    }

    pub async fn station_passer_hit(
        &mut self,
        slot: u32,
        x_mm: i64,
        y_mm: i64,
    ) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "station.passer.hit.report".into(),
                type_version: 1,
                payload: json!({"slot": slot, "x_mm": x_mm, "y_mm": y_mm}),
            },
        }))
        .await
    }

    pub async fn take_uniform(&mut self, member: u64) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "personal_item.transfer".into(),
                type_version: 1,
                payload: json!({"corpse": member, "target": "carried"}),
            },
        }))
        .await
    }

    pub async fn take_station_uniform(
        &mut self,
        handle: u64,
    ) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "personal_item.transfer".into(),
                type_version: 1,
                payload: json!({"station_corpse": handle, "target": "carried"}),
            },
        }))
        .await
    }

    pub async fn wear_outfit(&mut self, uniform: u64) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "personal_item.equip".into(),
                type_version: 1,
                payload: json!({"uniform": uniform}),
            },
        }))
        .await
    }

    pub async fn transfer_personal_item(
        &mut self,
        item: u64,
        target: &str,
        to: Option<u64>,
    ) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "personal_item.transfer".into(),
                type_version: 1,
                payload: match to {
                    Some(to) => json!({"item": item, "target": target, "to": to}),
                    None => json!({"item": item, "target": target}),
                },
            },
        }))
        .await
    }

    pub async fn equip_personal_item(
        &mut self,
        item: Option<u64>,
    ) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "personal_item.equip".into(),
                type_version: 1,
                payload: json!({"item": item}),
            },
        }))
        .await
    }

    /// Accepts or delivers a perceived parcel request by its handle.
    pub async fn quest(&mut self, kind: &str, quest: u64) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: kind.into(),
                type_version: 1,
                payload: json!({"quest": quest}),
            },
        }))
        .await
    }

    /// Reports a hit on the clerk assigned to a station counter.
    pub async fn clerk_hit(&mut self, counter: u64) -> Result<ServerMessage, ClientError> {
        self.clerk_hit_for(counter, None).await
    }

    pub async fn clerk_hit_for(
        &mut self,
        counter: u64,
        issuer: Option<u64>,
    ) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        let mut payload = json!({"counter": counter});
        if let Some(issuer) = issuer {
            payload["issuer"] = json!(issuer);
        }
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "commerce.clerk.hit.report".into(),
                type_version: 1,
                payload,
            },
        }))
        .await
    }

    /// Gives an order to the crew member numbered `member` (`crew.order.give` v1,
    /// specs/noyau/ordres-a-l-equipage.md, sections 3.2 and 3.10); `room` only for a work order,
    /// `intercom` for an order by the intercom, which reaches any room of the vessel.
    pub async fn order(
        &mut self,
        member: u64,
        kind: &str,
        room: Option<&str>,
        intercom: bool,
    ) -> Result<ServerMessage, ClientError> {
        let mut payload = json!({"member": member, "kind": kind});
        if let Some(room) = room {
            payload["room"] = json!(room);
        }
        if intercom {
            payload["intercom"] = json!(true);
        }
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "crew.order.give".into(),
                type_version: 1,
                payload,
            },
        }))
        .await
    }

    /// Orders the vessel of the character to leave for the station `to` at `acceleration`
    /// mm/s² (`vessel.departure.order` v1, specs/noyau/ordre-de-depart.md).
    pub async fn depart(
        &mut self,
        to: &str,
        acceleration: i64,
    ) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "vessel.departure.order".into(),
                type_version: 1,
                payload: json!({"destination": to, "acceleration_mm_s2": acceleration}),
            },
        }))
        .await
    }

    /// Switches the transponder of the vessel of the character (`vessel.transponder.set` v1).
    pub async fn transponder(&mut self, on: bool) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "vessel.transponder.set".into(),
                type_version: 1,
                payload: json!({"on": on}),
            },
        }))
        .await
    }

    /// Resets the nav computer of the vessel of the character: in flight, it cuts the thrust
    /// and drifts (`vessel.nav.reset` v1).
    pub async fn nav_reset(&mut self) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "vessel.nav.reset".into(),
                type_version: 1,
                payload: json!({}),
            },
        }))
        .await
    }

    /// Orders the vessel of the character to clear its station towards `to`, before a jump
    /// (`vessel.clearance.order` v1, specs/noyau/saut-et-emergence.md, rule 1 bis).
    pub async fn clearance(
        &mut self,
        to: &str,
        acceleration: i64,
        distance: i64,
    ) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "vessel.clearance.order".into(),
                type_version: 1,
                payload: json!({
                    "destination": to,
                    "acceleration_mm_s2": acceleration,
                    "distance_m": distance,
                }),
            },
        }))
        .await
    }

    /// Orders the vessel of the character to jump to the station `to`, out of its system
    /// (`vessel.jump.order` v1, specs/noyau/saut-et-emergence.md), or to the body `to` and an
    /// `orbit` around it: its altitude in metres, and whether it is retrograde.
    pub async fn jump(
        &mut self,
        to: &str,
        overdrive_pct: i64,
        orbit: Option<(i64, bool)>,
    ) -> Result<ServerMessage, ClientError> {
        let mut payload = json!({"destination": to, "overdrive_pct": overdrive_pct});
        if let Some((altitude_m, retrograde)) = orbit {
            payload["altitude_m"] = altitude_m.into();
            payload["retrograde"] = retrograde.into();
        }
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "vessel.jump.order".into(),
                type_version: 1,
                payload,
            },
        }))
        .await
    }

    /// Sets a declared control value on an onboard system.
    pub async fn system_set(
        &mut self,
        subject: &str,
        operation: &str,
        target: &str,
        value: &str,
    ) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "system.control.set".into(),
                type_version: 1,
                payload: json!({
                    "subject": subject,
                    "operation": operation,
                    "target": target,
                    "value": value
                }),
            },
        }))
        .await
    }

    /// Opens or closes the cargo ramp (`ramp.command` v1).
    pub async fn command_ramp(&mut self, open: bool) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "ramp.command".into(),
                type_version: 1,
                payload: json!({"open": open}),
            },
        }))
        .await
    }

    /// Loads a good into an empty container (`cargo.container.load` v1).
    pub async fn load_cargo(
        &mut self,
        container: u64,
        good: i64,
        quantity: i64,
        executor: Option<u64>,
    ) -> Result<ServerMessage, ClientError> {
        let mut payload = json!({
            "container": container,
            "good": good,
            "quantity": quantity
        });
        if let Some(executor) = executor {
            payload["executor"] = json!(executor);
        }
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "cargo.container.load".into(),
                type_version: 1,
                payload,
            },
        }))
        .await
    }

    /// Unloads part or all of a container (`cargo.container.unload` v1).
    pub async fn unload_cargo(
        &mut self,
        container: u64,
        quantity: i64,
        executor: Option<u64>,
    ) -> Result<ServerMessage, ClientError> {
        let mut payload = json!({
            "container": container,
            "quantity": quantity
        });
        if let Some(executor) = executor {
            payload["executor"] = json!(executor);
        }
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: "cargo.container.unload".into(),
                type_version: 1,
                payload,
            },
        }))
        .await
    }

    /// Starts the handling of a container (`handling.begin` v1): `direction` 0 loads it from
    /// the drop zone, 1 unloads it from its slot.
    pub async fn handling_begin(
        &mut self,
        container: u64,
        direction: i64,
        executor: Option<u64>,
    ) -> Result<ServerMessage, ClientError> {
        let mut payload = json!({"container": container, "direction": direction});
        if let Some(executor) = executor {
            payload["executor"] = json!(executor);
        }
        self.handling_intent("handling.begin", payload).await
    }

    /// Transfers a container by one gesture (`handling.transfer` v1): `direction` 0 loads it onto
    /// `slot`, 1 unloads it onto the drop zone.
    pub async fn handling_transfer(
        &mut self,
        container: u64,
        direction: i64,
        slot: i64,
    ) -> Result<ServerMessage, ClientError> {
        self.handling_intent(
            "handling.transfer",
            json!({"container": container, "direction": direction, "slot": slot}),
        )
        .await
    }

    /// Puts the carried container on a slot (`handling.place` v1).
    pub async fn handling_place(
        &mut self,
        task: i64,
        slot: i64,
    ) -> Result<ServerMessage, ClientError> {
        self.handling_intent("handling.place", json!({"task": task, "slot": slot}))
            .await
    }

    /// Reports the end of a handling task (`handling.complete` v1), or abandons it
    /// (`handling.cancel` v1).
    pub async fn handling_end(
        &mut self,
        task: i64,
        cancel: bool,
    ) -> Result<ServerMessage, ClientError> {
        let kind = if cancel {
            "handling.cancel"
        } else {
            "handling.complete"
        };
        self.handling_intent(kind, json!({"task": task})).await
    }

    async fn handling_intent(
        &mut self,
        kind: &str,
        payload: serde_json::Value,
    ) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: kind.into(),
                type_version: 1,
                payload,
            },
        }))
        .await
    }

    pub async fn delivery_accept(
        &mut self,
        contract: u64,
        vessel: u64,
        container: u64,
    ) -> Result<ServerMessage, ClientError> {
        self.delivery_intent(
            "delivery.contract.accept",
            json!({"contract": contract, "vessel": vessel, "container": container}),
        )
        .await
    }

    /// Enters the counter of the station the character is at (R1).
    pub async fn counter_enter(&mut self, counter: u64) -> Result<ServerMessage, ClientError> {
        self.counter_enter_faction(counter, None).await
    }

    pub async fn counter_enter_faction(
        &mut self,
        counter: u64,
        issuer: Option<u64>,
    ) -> Result<ServerMessage, ClientError> {
        self.delivery_intent(
            "commerce.counter.enter",
            json!({"counter": counter, "issuer": issuer}),
        )
        .await
    }

    pub async fn counter_leave(&mut self) -> Result<ServerMessage, ClientError> {
        self.delivery_intent("commerce.counter.leave", json!({}))
            .await
    }

    pub async fn terminal_open(&mut self) -> Result<ServerMessage, ClientError> {
        self.delivery_intent("commerce.terminal.open", json!({}))
            .await
    }

    /// Submits a basket of offers as one batch: `lines` are (contract, container, quantity).
    pub async fn basket_submit(
        &mut self,
        vessel: u64,
        lines: &[(u64, Option<u64>, Option<i64>)],
    ) -> Result<ServerMessage, ClientError> {
        let lines: Vec<_> = lines
            .iter()
            .map(|(contract, container, quantity)| {
                let mut line = json!({"contract": contract});
                if let Some(container) = container {
                    line["container"] = json!(container);
                }
                if let Some(quantity) = quantity {
                    line["quantity"] = json!(quantity);
                }
                line
            })
            .collect();
        self.delivery_intent(
            "delivery.basket.submit",
            json!({"vessel": vessel, "lines": lines}),
        )
        .await
    }

    pub async fn delivery_documents(
        &mut self,
        contract: u64,
        destination: u64,
        good: i64,
        quantity: i64,
        container: u64,
    ) -> Result<ServerMessage, ClientError> {
        self.delivery_intent(
            "delivery.documents.present",
            json!({
                "contract": contract,
                "destination": destination,
                "good": good,
                "quantity": quantity,
                "container": container
            }),
        )
        .await
    }

    pub async fn delivery_inspection(
        &mut self,
        contract: u64,
    ) -> Result<ServerMessage, ClientError> {
        self.delivery_intent("delivery.inspection.request", json!({"contract": contract}))
            .await
    }

    pub async fn delivery_seize(&mut self, contract: u64) -> Result<ServerMessage, ClientError> {
        self.delivery_intent("delivery.cargo.seize", json!({"contract": contract}))
            .await
    }

    pub async fn delivery_complete(&mut self, contract: u64) -> Result<ServerMessage, ClientError> {
        self.delivery_intent(
            "delivery.contract.close_partial",
            json!({"contract": contract}),
        )
        .await
    }

    async fn delivery_intent(
        &mut self,
        kind: &str,
        payload: serde_json::Value,
    ) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: new_intent_id(),
            intent: IntentBody {
                kind: kind.into(),
                type_version: 1,
                payload,
            },
        }))
        .await
    }

    /// Asks to add a claim (`logbook.entry.add` v1). Without `id`, a fresh random one.
    pub async fn add_claim(
        &mut self,
        logbook: Option<u64>,
        category: &str,
        claim_type: &str,
        params: Vec<(String, Value)>,
        id: Option<String>,
    ) -> Result<ServerMessage, ClientError> {
        let request = self.next_request();
        let params: serde_json::Map<String, Value> = params.into_iter().collect();
        let mut payload = json!({
            "category": category,
            "claim": {"type": claim_type, "params": params},
        });
        // Without `logbook`, the server uses the one the character holds.
        if let Some(logbook) = logbook {
            payload["logbook"] = json!(logbook);
        }
        self.call(Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: id.unwrap_or_else(new_intent_id),
            intent: IntentBody {
                kind: "logbook.entry.add".into(),
                type_version: 1,
                payload,
            },
        }))
        .await
    }
}

/// The door and control-box side an event refers to.
pub struct DoorReport {
    pub station: bool,
    pub first: String,
    pub second: String,
    pub side: u8,
    pub generation: u32,
}
