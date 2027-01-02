//! The network loop: one task per connection over TLS and WebSocket, each driving a
//! `Connection` state machine. Shared by `server run` and the end-to-end tests.

use std::sync::Arc;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use protocol::message::{Outcome, ServerMessage, ViewContent};
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;
use tokio_tungstenite::tungstenite::Message;

use crate::connection::Server;
use crate::logging::{Category, Level, Logs};

/// Projection cadence in real time. It is independent of the 60-second business tick and of
/// the simulation-time factor. Commands are handled immediately by the WebSocket branch.
pub const PROJECTION_PERIOD_MS: u64 = 2_500;

/// Accepts connections forever; returns only on a listener error.
pub async fn serve(
    listener: TcpListener,
    acceptor: TlsAcceptor,
    server: Arc<Server>,
) -> Result<(), String> {
    serve_with_logs(listener, acceptor, server, Logs::default()).await
}

pub async fn serve_with_logs(
    listener: TcpListener,
    acceptor: TlsAcceptor,
    server: Arc<Server>,
    logs: Logs,
) -> Result<(), String> {
    let address = listener.local_addr().map_err(|e| e.to_string())?;
    logs.write(
        Category::Network,
        Level::Info,
        format_args!("À l’écoute sur {address}"),
    );
    loop {
        let (tcp, peer) = listener.accept().await.map_err(|e| e.to_string())?;
        let (server, acceptor) = (Arc::clone(&server), acceptor.clone());
        // One task per connection; the `Arc<Server>` is the only thing they share.
        tokio::spawn(async move {
            logs.write(
                Category::Network,
                Level::Info,
                format_args!("{peer} Connexion entrante"),
            );
            let Ok(tls) = acceptor.accept(tcp).await else {
                logs.write(
                    Category::Network,
                    Level::Error,
                    format_args!("{peer} Négociation TLS échouée"),
                );
                return;
            };
            logs.write(
                Category::Network,
                Level::Debug,
                format_args!("{peer} TLS établi"),
            );
            let Ok(mut ws) = tokio_tungstenite::accept_async(tls).await else {
                logs.write(
                    Category::Network,
                    Level::Error,
                    format_args!("{peer} Ouverture WebSocket échouée"),
                );
                return;
            };
            logs.write(
                Category::Network,
                Level::Debug,
                format_args!("{peer} WebSocket ouvert"),
            );
            let mut conn = server.connect();
            // The ticks reached once caught up: the radar image of the session at each one
            // (specs/noyau/radar-de-bord.md, section 3.3); only the last one is read.
            let mut ticks = server.subscribe_ticks();
            ticks.mark_unchanged();
            let mut publication =
                tokio::time::interval(Duration::from_millis(PROJECTION_PERIOD_MS));
            publication.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            let mut signals = server.subscribe_signals();
            let mut last_port = None;
            loop {
                let text = tokio::select! {
                    message = ws.next() => {
                        let Some(Ok(Message::Text(text))) = message else { break };
                        text
                    }
                    signal = signals.recv() => {
                        // A connection that is late has missed steps of a walk: the next ones
                        // make up for them.
                        let Some(heard) = signal.ok().and_then(|signal| conn.hears(&signal))
                        else {
                            continue;
                        };
                        let Ok(json) = serde_json::to_string(&heard) else {
                            break;
                        };
                        if ws.send(Message::text(json)).await.is_err() {
                            break;
                        }
                        continue;
                    }
                    available = async {
                        tokio::select! {
                            _ = publication.tick() => true,
                            changed = ticks.changed() => changed.is_ok(),
                        }
                    } => {
                        if !available {
                            break;
                        }
                        let _ = *ticks.borrow_and_update();
                        let Some((tick, world_ms)) = server.projection_time() else {
                            continue;
                        };
                        // Then what the character perceives aboard
                        // (specs/noyau/bord-du-vaisseau.md, section 3.1).
                        let port_key = conn.port_key();
                        if port_key.is_none() {
                            last_port = None;
                        }
                        let port_layout = if port_key.is_some() && port_key != last_port {
                            match conn.port_layout(tick) {
                                Ok(Some(layout)) => {
                                    last_port = port_key;
                                    Some(layout)
                                }
                                Ok(None) => None,
                                Err(reason) => {
                                    logs.write(Category::World, Level::Error,
                                        format_args!("{peer} Port indisponible : {reason}"));
                                    None
                                }
                            }
                        } else {
                            None
                        };
                        let mut sent = true;
                        for image in [
                            conn.radar_at(tick, world_ms),
                            port_layout,
                            conn.aboard_at(tick, world_ms),
                            conn.pilot_at(tick, world_ms),
                            conn.systems_at(tick, world_ms),
                        ]
                            .into_iter()
                            .flatten()
                        {
                            let Ok(json) = serde_json::to_string(&image) else {
                                sent = false;
                                break;
                            };
                            if ws.send(Message::text(json)).await.is_err() {
                                sent = false;
                                break;
                            }
                        }
                        if !sent {
                            break;
                        }
                        logs.write(
                            Category::Query,
                            Level::Debug,
                            format_args!("{peer} Images du tick {tick} envoyées"),
                        );
                        continue;
                    }
                };
                logs.write(
                    Category::Network,
                    Level::Debug,
                    format_args!("{peer} Trame reçue ({} octets)", text.len()),
                );
                let reply = conn.receive_with_logs(text.as_str(), logs);
                if let Some(send) = reply.send {
                    let Ok(json) = serde_json::to_string(&send) else {
                        break;
                    };
                    let json_len = json.len();
                    if ws.send(Message::text(json)).await.is_err() {
                        break;
                    }
                    match &send {
                        ServerMessage::AuthAccepted {} => {
                            logs.write(
                                Category::Auth,
                                Level::Info,
                                format_args!("{peer} Authentification réussie"),
                            );
                            // The sky, once (specs/noyau/vue-pilote.md, section 3.2).
                            if let Some(sky) = conn.sky() {
                                let Ok(json) = serde_json::to_string(&sky) else {
                                    break;
                                };
                                if ws.send(Message::text(json)).await.is_err() {
                                    break;
                                }
                            }
                        }
                        ServerMessage::HelloAccepted { version, .. } => {
                            logs.write(
                                Category::Auth,
                                Level::Debug,
                                format_args!("{peer} Protocole {version}, défi envoyé"),
                            );
                        }
                        ServerMessage::View { content, request } => {
                            let view = match content {
                                ViewContent::Position { place, .. } => {
                                    format!("position, lieu={place}")
                                }
                                ViewContent::Logbook { entries } => {
                                    format!("logbook, entrées={}", entries.len())
                                }
                                ViewContent::Vessel {
                                    vessel, plan, crew, ..
                                } => format!(
                                    "vessel, vaisseau={vessel}, pièces={}, équipiers={}",
                                    plan.pieces.len(),
                                    crew.len(),
                                ),
                                ViewContent::MarketPrices {
                                    station, prices, ..
                                } => format!(
                                    "market_prices, station={station}, relevés={}",
                                    prices.len()
                                ),
                                ViewContent::Balance { .. } => "balance".to_string(),
                                ViewContent::PersonalItems { .. } => "personal_items".to_string(),
                                ViewContent::DeliveryContracts {
                                    station, contracts, ..
                                } => {
                                    format!(
                                        "delivery_contracts, station={station}, contrats={}",
                                        contracts.len()
                                    )
                                }
                            };
                            logs.write(
                                Category::Query,
                                Level::Info,
                                format_args!("{peer} Vue envoyée ({view})"),
                            );
                            logs.write(
                                Category::Query,
                                Level::Debug,
                                format_args!(
                                    "{peer} Requête {request}, réponse de {} octets",
                                    json_len
                                ),
                            );
                        }
                        ServerMessage::IntentResult {
                            request,
                            outcome,
                            reason,
                        } => {
                            let (level, label) = match outcome {
                                Outcome::Accepted => (Level::Info, "acceptée"),
                                Outcome::Rejected => (Level::Error, "refusée"),
                            };
                            let reason = reason
                                .as_deref()
                                .map_or_else(String::new, |code| format!(" ({code})"));
                            logs.write(Category::IntentReceived, level, format_args!(
                                "{peer} Résultat envoyé, requête {request} : intention {label}{reason}",
                            ));
                        }
                        ServerMessage::BasketRevised { request, lines } => {
                            logs.write(
                                Category::IntentReceived,
                                Level::Error,
                                format_args!(
                                    "{peer} Panier révisé, requête {request} : {} lignes",
                                    lines.len(),
                                ),
                            );
                        }
                        // Never a reply: sent at the ticks above.
                        ServerMessage::Radar { .. }
                        | ServerMessage::PortLayout { .. }
                        | ServerMessage::Aboard { .. }
                        | ServerMessage::Sky { .. }
                        | ServerMessage::Pilot { .. }
                        | ServerMessage::Systems { .. }
                        | ServerMessage::Signal { .. } => {}
                        ServerMessage::Refusal { request, reason } => {
                            let category = if reason.starts_with("auth.") {
                                Category::Auth
                            } else if request.is_none() {
                                Category::Network
                            } else {
                                Category::Query
                            };
                            if let Some(request) = request {
                                logs.write(
                                    category,
                                    Level::Error,
                                    format_args!("{peer} Requête {request} refusée ({reason})"),
                                );
                            } else {
                                logs.write(
                                    category,
                                    Level::Error,
                                    format_args!("{peer} Échange refusé ({reason})"),
                                );
                            }
                        }
                    }
                }
                if reply.close {
                    break;
                }
            }
            logs.write(
                Category::Network,
                Level::Info,
                format_args!("{peer} Connexion fermée"),
            );
        });
    }
}
