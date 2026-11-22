//! End to end in one process: the server on an ephemeral port with the reference world, and the
//! client of Alma (and of Gabriel on a second device) talking to it over TLS 1.3 and WebSocket.

use std::path::Path;
use std::sync::Arc;

use client::catalog::Catalog;
use client::render::render;
use client::session::Session;
use ed25519_dalek::SigningKey;
use kernel::{EntityId, Intent, IntentRejection, Kernel, LogbookView, PositionView, QueryRefusal};
use protocol::signing::encode_device_key;
use rustls::pki_types::CertificateDer;
use serde_json::json;
use server::clock::MonotonicClock;
use server::connection::Server;
use server::enrollment::Enrollments;
use server::entropy::SystemEntropy;
use server::world_port::{PortStatus, WorldPort, WorldTime};
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;

const GABRIEL_ACCOUNT: &str = "compte-b";
const LOGBOOK_OF_ALMA: u64 = 6;

/// The reference world, plus a second account controlling Gabriel (entity 4): the data gives
/// Gabriel no account, and the test does not touch the data.
struct WithGabrielAccount(Kernel);

impl WorldPort for WithGabrielAccount {
    fn controlled_character(&self, account: &str) -> Option<EntityId> {
        if account == GABRIEL_ACCOUNT {
            return Some(EntityId(4));
        }
        self.0.controlled_character(account)
    }
    fn intent_status(&self, intent: &Intent) -> PortStatus {
        WorldPort::intent_status(&self.0, intent)
    }
    fn submit_intent(&mut self, tick: u64, intent: &Intent) -> Result<(), IntentRejection> {
        WorldPort::submit_intent(&mut self.0, tick, intent)
    }
    fn read_logbook(
        &self,
        reader: EntityId,
        logbook: Option<EntityId>,
    ) -> Result<LogbookView, QueryRefusal> {
        WorldPort::read_logbook(&self.0, reader, logbook)
    }
    fn where_am_i(&self, character: EntityId) -> Result<PositionView, QueryRefusal> {
        WorldPort::where_am_i(&self.0, character)
    }
    fn logbook_held_by(&self, character: EntityId) -> Option<EntityId> {
        WorldPort::logbook_held_by(&self.0, character)
    }
}

fn key(seed: u8) -> SigningKey {
    SigningKey::from_bytes(&[seed; 32])
}

struct Running {
    addr: String,
    cert: CertificateDer<'static>,
}

async fn start() -> Running {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let layout = world::Layout::under(&root);
    let time = WorldTime::from(world::read_time(&layout).unwrap());
    let kernel = world::load("r1", &layout).unwrap();
    let lines: String = [("compte-test", 1u8), (GABRIEL_ACCOUNT, 2)]
        .iter()
        .map(|(a, s)| {
            format!(
                "{{\"account\":\"{a}\",\"public_key\":\"{}\"}}\n",
                encode_device_key(&key(*s).verifying_key())
            )
        })
        .collect();
    let server = Server::with_world(
        Enrollments::parse(&lines, |_| true).unwrap(),
        Arc::new(MonotonicClock::new()),
        Box::new(SystemEntropy),
        Box::new(WithGabrielAccount(kernel)),
        time,
    );
    let cert = rcgen::generate_simple_self_signed(["localhost".to_owned()]).unwrap();
    let config = protocol::server_config(
        vec![cert.cert.der().clone()],
        cert.signing_key.serialize_der().try_into().unwrap(),
    )
    .unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    tokio::spawn(server::net::serve(
        listener,
        TlsAcceptor::from(config),
        server,
    ));
    Running {
        addr,
        cert: cert.cert.der().clone(),
    }
}

fn text(catalog: &Catalog, message: &protocol::message::ServerMessage) -> String {
    let rendered = render(catalog, message);
    assert!(
        rendered.missing.is_empty(),
        "untranslated: {:?}",
        rendered.missing
    );
    rendered.text
}

fn departure() -> Vec<(String, serde_json::Value)> {
    vec![("vessel".into(), json!(5)), ("base".into(), json!("B1"))]
}

#[tokio::test]
async fn alma_and_gabriel_over_the_network() {
    let run = start().await;
    let catalog = Catalog::french();
    let mut alma = Session::connect(&run.addr, run.cert.clone(), key(1))
        .await
        .unwrap();

    let place = alma.position().await.unwrap();
    assert_eq!(text(&catalog, &place), "Vous êtes à Aube.");

    let a = alma
        .add_claim(
            None,
            "navigation",
            "vessel.departure.occurred",
            departure(),
            None,
        )
        .await
        .unwrap();
    assert_eq!(text(&catalog, &a), "Intention acceptée.");
    let b = alma
        .add_claim(
            None,
            "navigation",
            "vessel.arrival.occurred",
            departure(),
            None,
        )
        .await
        .unwrap();
    assert_eq!(text(&catalog, &b), "Intention acceptée.");

    let read = text(&catalog, &alma.read_logbook(None).await.unwrap());
    assert!(
        read.contains("Alma : Le vaisseau Aube a quitté la base B1."),
        "{read}"
    );
    assert!(
        read.contains("Alma : Le vaisseau Aube est arrivé à la base B1."),
        "{read}"
    );
    assert_eq!(read.lines().count(), 2, "{read}");

    // The same chosen identifier, twice: one entry.
    for _ in 0..2 {
        let r = alma
            .add_claim(
                None,
                "navigation",
                "vessel.departure.occurred",
                departure(),
                Some("mon-id".into()),
            )
            .await
            .unwrap();
        assert_eq!(text(&catalog, &r), "Intention acceptée.");
    }
    let read = text(
        &catalog,
        &alma.read_logbook(Some(LOGBOOK_OF_ALMA)).await.unwrap(),
    );
    assert_eq!(read.lines().count(), 3, "{read}");

    // Gabriel, on his own device, cannot read Alma's logbook: translated reason.
    let mut gabriel = Session::connect(&run.addr, run.cert.clone(), key(2))
        .await
        .unwrap();
    let refused = gabriel.read_logbook(Some(LOGBOOK_OF_ALMA)).await.unwrap();
    assert_eq!(
        text(&catalog, &refused),
        "Refusé : Vous n'avez pas le droit de lire ce journal."
    );
}

#[tokio::test]
async fn a_certificate_that_is_not_the_pinned_one_is_refused() {
    let run = start().await;
    let other = rcgen::generate_simple_self_signed(["localhost".to_owned()]).unwrap();
    let result = Session::connect(&run.addr, other.cert.der().clone(), key(1)).await;
    assert!(result.is_err());
}
