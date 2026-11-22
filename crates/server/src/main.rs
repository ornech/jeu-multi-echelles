//! The `server` command: `enroll` appends a device, `run` serves the reference world over TLS.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use clap::{Parser, Subcommand};
use futures_util::{SinkExt, StreamExt};
use server::clock::MonotonicClock;
use server::connection::Server;
use server::entropy::SystemEntropy;
use server::world_port::WorldTime;
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;
use tokio_tungstenite::tungstenite::Message;

#[derive(Parser)]
#[command(name = "server")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Appends one device to the enrollment file, and does nothing else.
    Enroll {
        #[arg(long)]
        account: String,
        #[arg(long)]
        public_key: String,
        #[arg(long)]
        enrolments: PathBuf,
    },
    /// Loads the reference world and serves it over TLS and WebSocket.
    Run {
        /// Repository root holding `data/`, `schemas/` and `regles/`.
        #[arg(long)]
        data: PathBuf,
        #[arg(long, default_value = "127.0.0.1:8443")]
        listen: String,
        #[arg(long)]
        enrolments: PathBuf,
        /// Where the self-signed certificate (DER) is written, for the client to trust.
        #[arg(long)]
        cert_out: PathBuf,
        /// Region ticks per global tick (decision `valeur-de-k`).
        #[arg(long, default_value_t = 24)]
        k: u64,
        /// Duration of a region tick, in milliseconds of server clock.
        #[arg(long, default_value_t = 60_000)]
        region_tick_ms: u64,
    },
}

fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Command::Enroll {
            account,
            public_key,
            enrolments,
        } => server::enrollment::append(&enrolments, &account, &public_key)
            .map_err(|e| e.to_string()),
        Command::Run {
            data,
            listen,
            enrolments,
            cert_out,
            k,
            region_tick_ms,
        } => run(
            data,
            listen,
            enrolments,
            cert_out,
            WorldTime { k, region_tick_ms },
        ),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn run(
    data: PathBuf,
    listen: String,
    enrolments: PathBuf,
    cert_out: PathBuf,
    time: WorldTime,
) -> Result<(), String> {
    let kernel = world::load("r1", &world::Layout::under(&data)).map_err(|e| format!("{e:?}"))?;
    // An enrolled account must control a character of the world: otherwise the start is refused.
    let enrolments =
        server::enrollment::load_for_world(&enrolments, &kernel).map_err(|e| e.to_string())?;
    let server = Server::with_world(
        enrolments,
        Arc::new(MonotonicClock::new()),
        Box::new(SystemEntropy),
        Box::new(kernel),
        time,
    );
    let cert =
        rcgen::generate_simple_self_signed(["localhost".to_owned()]).map_err(|e| e.to_string())?;
    std::fs::write(&cert_out, cert.cert.der()).map_err(|e| e.to_string())?;
    let config = protocol::server_config(
        vec![cert.cert.der().clone()],
        cert.signing_key
            .serialize_der()
            .try_into()
            .map_err(|_| "key".to_owned())?,
    )
    .map_err(|e| format!("{e:?}"))?;
    let acceptor = TlsAcceptor::from(config);
    let runtime = tokio::runtime::Runtime::new().map_err(|e| e.to_string())?;
    runtime.block_on(async move {
        let listener = TcpListener::bind(&listen)
            .await
            .map_err(|e| e.to_string())?;
        loop {
            let (tcp, _) = listener.accept().await.map_err(|e| e.to_string())?;
            let (server, acceptor) = (Arc::clone(&server), acceptor.clone());
            // One task per connection; the `Arc<Server>` is the only thing they share.
            tokio::spawn(async move {
                let Ok(tls) = acceptor.accept(tcp).await else {
                    return;
                };
                let Ok(mut ws) = tokio_tungstenite::accept_async(tls).await else {
                    return;
                };
                let mut conn = server.connect();
                while let Some(Ok(message)) = ws.next().await {
                    let Message::Text(text) = message else { break };
                    let reply = conn.receive(text.as_str());
                    if let Some(send) = reply.send {
                        let Ok(json) = serde_json::to_string(&send) else {
                            break;
                        };
                        if ws.send(Message::text(json)).await.is_err() {
                            break;
                        }
                    }
                    if reply.close {
                        break;
                    }
                }
            });
        }
    })
}
