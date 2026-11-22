//! Command line of the skeleton client. Every text shown comes from the catalogue (A12).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use client::catalog::{Catalog, Rendered};
use client::render::render;
use client::session::{ClientError, Session};
use client::{key, params};
use protocol::message::ServerMessage;
use protocol::signing::encode_device_key;
use rustls::pki_types::CertificateDer;

#[derive(Parser)]
struct Cli {
    /// Device key file (created by `keygen`).
    #[arg(long)]
    key: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(clap::Args)]
struct Link {
    /// Server address, host:port.
    #[arg(long, default_value = "127.0.0.1:8443")]
    server: String,
    /// Server certificate (DER) to pin, as written by `server run --cert-out`.
    #[arg(long)]
    trust: PathBuf,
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

async fn open(catalog: &Catalog, key: &Path, link: &Link) -> Result<Session, ExitCode> {
    let signing = key::load(key).map_err(|e| fail(catalog, e.message_id(), &[]))?;
    let cert = std::fs::read(&link.trust).map_err(|_| {
        fail(
            catalog,
            "client.certificate_unreadable",
            &[("path", link.trust.display().to_string())],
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

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    let catalog = Catalog::french();
    match cli.command {
        Command::Keygen => match key::generate(&cli.key) {
            Ok(k) => {
                let public = encode_device_key(&k.verifying_key());
                show(catalog.render("client.key.public", &[("public", public)]));
                ExitCode::SUCCESS
            }
            Err(e) => fail(&catalog, e.message_id(), &[]),
        },
        Command::Where(link) => match open(&catalog, &cli.key, &link).await {
            Ok(mut s) => finish(&catalog, s.position().await),
            Err(code) => code,
        },
        Command::LogbookRead { link, logbook } => match open(&catalog, &cli.key, &link).await {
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
            match open(&catalog, &cli.key, &link).await {
                Ok(mut s) => finish(
                    &catalog,
                    s.add_claim(logbook, &category, &claim_type, parsed, id)
                        .await,
                ),
                Err(code) => code,
            }
        }
    }
}
