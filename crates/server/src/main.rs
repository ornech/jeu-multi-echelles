//! The `server` command: `enroll` appends a device, `run` serves the reference world over TLS.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use clap::{Parser, Subcommand};
use server::clock::MonotonicClock;
use server::connection::Server;
use server::entropy::SystemEntropy;
use server::world_port::WorldTime;
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;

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
        #[command(flatten)]
        origin: world_db::OriginArgs,
        #[arg(long, default_value = "127.0.0.1:8443")]
        listen: String,
        #[arg(long)]
        enrolments: PathBuf,
        /// Where the self-signed certificate (DER) is written, for the client to trust.
        #[arg(long)]
        cert_out: PathBuf,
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
            origin,
            listen,
            enrolments,
            cert_out,
        } => run(data, origin.origin(), listen, enrolments, cert_out),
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
    origin: world_db::Origin,
    listen: String,
    enrolments: PathBuf,
    cert_out: PathBuf,
) -> Result<(), String> {
    let world_data = world_db::read_world(&data, &origin).map_err(|e| e.to_string())?;
    // k and the region tick duration are world data, not options.
    let time = WorldTime::from(world_data.time);
    let kernel = world::load_sources("r1", &world_data.sources).map_err(|e| format!("{e:?}"))?;
    for notice in world::notices(&world_data.sources) {
        eprintln!("{notice}");
    }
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
        server::net::serve(listener, acceptor, server).await
    })
}
