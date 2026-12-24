//! End to end in one process: the server on an ephemeral port with the reference world, and the
//! client of Alma (and of Gabriel on a second device) talking to it over TLS 1.3 and WebSocket.

#[path = "../../world/tests/common/crewed.rs"]
mod crewed;

use std::path::Path;
use std::sync::Arc;

use client::render::render;
use client::session::Session;
use ed25519_dalek::SigningKey;
use kernel::{
    EntityId, FactPayload, Intent, IntentRejection, Kernel, LogbookView, PilotView, PositionView,
    QueryRefusal, VesselView,
};
use po_catalog::Catalog;
use protocol::signing::encode_device_key;
use rustls::pki_types::CertificateDer;
use serde_json::json;
use server::clock::{Clock, MonotonicClock};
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
    fn advance_to(&mut self, tick: u64) -> Result<Vec<&'static str>, String> {
        WorldPort::advance_to(&mut self.0, tick)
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
    fn vessel_view(&self, character: EntityId) -> Result<VesselView, QueryRefusal> {
        WorldPort::vessel_view(&self.0, character)
    }
    fn macroscopic_projection(
        &self,
        character: EntityId,
    ) -> Result<kernel::MacroscopicProjection, QueryRefusal> {
        WorldPort::macroscopic_projection(&self.0, character)
    }
    fn delivery_contracts_for_character(
        &self,
        character: EntityId,
    ) -> Result<Vec<kernel::DeliveryContract>, QueryRefusal> {
        WorldPort::delivery_contracts_for_character(&self.0, character)
    }
    fn delivery_station_for_character(
        &self,
        character: EntityId,
    ) -> Result<EntityId, QueryRefusal> {
        WorldPort::delivery_station_for_character(&self.0, character)
    }
    fn logbook_held_by(&self, character: EntityId) -> Option<EntityId> {
        WorldPort::logbook_held_by(&self.0, character)
    }
    fn fact_log(&self) -> Option<&kernel::FactLog> {
        WorldPort::fact_log(&self.0)
    }
}

fn key(seed: u8) -> SigningKey {
    SigningKey::from_bytes(&[seed; 32])
}

struct Running {
    addr: String,
    cert: CertificateDer<'static>,
    server: Arc<Server>,
}

async fn start() -> Running {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let layout = world::Layout::under(&root);
    let time = WorldTime::from(world::read_time(&layout).unwrap());
    let kernel = world::load("r1", &layout).unwrap();
    start_with_world(Box::new(WithGabrielAccount(kernel)), time).await
}

async fn start_with_world(world: Box<dyn WorldPort>, time: WorldTime) -> Running {
    start_with_clock(world, time, Arc::new(MonotonicClock::new())).await
}

async fn start_with_clock(
    world: Box<dyn WorldPort>,
    time: WorldTime,
    clock: Arc<dyn Clock>,
) -> Running {
    start_with_local(world, time, clock, None).await
}

/// The test server; `local` is the public key file of a local device, for `compte-test`.
async fn start_with_local(
    world: Box<dyn WorldPort>,
    time: WorldTime,
    clock: Arc<dyn Clock>,
    local: Option<PathBuf>,
) -> Running {
    let lines: String = [("compte-test", 1u8), (GABRIEL_ACCOUNT, 2)]
        .iter()
        .map(|(a, s)| {
            format!(
                "{{\"account\":\"{a}\",\"public_key\":\"{}\"}}\n",
                encode_device_key(&key(*s).verifying_key())
            )
        })
        .collect();
    let mut enrolments = Enrollments::parse(&lines, |_| true).unwrap();
    if let Some(public_key) = local {
        enrolments = enrolments.with_local_device(public_key, "compte-test".to_owned());
    }
    start_enrolled(enrolments, world, time, clock).await
}

async fn start_enrolled(
    enrolments: Enrollments,
    world: Box<dyn WorldPort>,
    time: WorldTime,
    clock: Arc<dyn Clock>,
) -> Running {
    let server = Server::with_world(enrolments, clock, Box::new(SystemEntropy), world, time);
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
        Arc::clone(&server),
    ));
    Running {
        addr,
        cert: cert.cert.der().clone(),
        server,
    }
}

#[tokio::test]
async fn two_accounts_receive_only_their_own_vessels_present_crew() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let layout = world::Layout::under(&root);
    let time = WorldTime::from(world::read_time(&layout).unwrap());
    let sources = world::read_sources(&layout).unwrap();
    let mut facts = world::build_facts(&sources).unwrap();
    for fact in &mut facts {
        if let FactPayload::VesselClassDefined {
            vessel_class, plan, ..
        } = fact
            && vessel_class == "light_freighter"
        {
            plan.pieces.retain(|piece| piece.kind == "bridge");
            plan.doors.clear();
        }
    }
    let reason = facts
        .iter_mut()
        .find_map(|fact| match fact {
            FactPayload::CharacterCreationCompleted {
                character,
                place,
                reason,
                ..
            } if *character == EntityId(4) => {
                *place = EntityId(43);
                Some(reason.clone())
            }
            _ => None,
        })
        .unwrap();
    for (id, name, place) in [
        (1001, "Alice", 2),
        (1002, "Basile", 43),
        (1003, "Passenger", 2),
        (1004, "Ashore", 1),
    ] {
        facts.push(FactPayload::CharacterCreationCompleted {
            character: EntityId(id),
            name: name.into(),
            place: EntityId(place),
            reason: reason.clone(),
        });
    }
    facts.push(FactPayload::CharacterControlAssigned {
        character: EntityId(4),
        account: GABRIEL_ACCOUNT.into(),
        reason: reason.clone(),
    });
    for (vessel, character, role) in [
        (5, 3, Some("captain")),
        (5, 1001, None),
        (5, 1004, None),
        (44, 4, Some("captain")),
        (44, 1002, None),
    ] {
        facts.push(FactPayload::VesselCrewMemberAssigned {
            vessel: EntityId(vessel),
            character: EntityId(character),
            role: role.map(str::to_string),
            reason: reason.clone(),
        });
    }
    let kernel = Kernel::from_genesis("r1", facts).unwrap();
    let run = start_with_world(Box::new(kernel), time).await;
    for (device, vessel, crew) in [
        (
            1,
            5,
            json!([{"id": 3, "name": "Alma", "role": "captain"}, {"id": 1001, "name": "Alice"}]),
        ),
        (
            2,
            44,
            json!([{"id": 4, "name": "Gabriel", "role": "captain"}, {"id": 1002, "name": "Basile"}]),
        ),
    ] {
        let mut session = Session::connect(&run.addr, run.cert.clone(), key(device))
            .await
            .unwrap();
        let view = serde_json::to_value(session.vessel().await.unwrap()).unwrap();
        assert_eq!(view["vessel"], vessel, "{view}");
        assert_eq!(view["plan"]["pieces"].as_array().unwrap().len(), 1);
        assert_eq!(view["crew"], crew, "{view}");
    }
    if let Some(godot) = std::env::var_os("SILLAGE_TEST_GODOT") {
        let dir = agent_dir("godot-crew");
        let trust = write_cert(&dir, &run.cert);
        let device = |seed: u8| {
            let folder = dir.join(seed.to_string());
            std::fs::create_dir(&folder).unwrap();
            write_key(&folder, seed)
        };
        let (key_a, unknown) = (device(1), device(9));
        let status = tokio::task::spawn_blocking(move || {
            let mut command = Command::new(godot);
            command.arg("--path").arg(root.join("tools/deck-rework"));
            if std::env::var_os("SILLAGE_CREW_WINDOW").is_none() {
                command.arg("--headless").env("SILLAGE_CHECK_DECK", "1");
            } else {
                println!("Godot : connecte le joueur de test à son vaisseau. Ferme la fenêtre pour terminer.");
            }
            command.args(["res://crew_trial.tscn", "--"])
                .args(["--agent", env!("CARGO_BIN_EXE_client"), "--key"])
                .arg(key_a)
                .arg("--trust")
                .arg(trust)
                .arg("--server")
                .arg(run.addr)
                .env("SILLAGE_UNKNOWN_DEVICE", unknown)
                .status()
                .unwrap()
        })
        .await
        .unwrap();
        assert!(status.success(), "Godot exited with {status}");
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

// The view agent of the Godot client (specs/noyau/client-connexion.md, section 5).

use std::path::PathBuf;
use std::process::{Command, Output};

use base64::Engine;

fn agent_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("client-agent-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The device key file of `seed`, with mode 0600, as `keygen` writes it.
fn write_key(dir: &Path, seed: u8) -> PathBuf {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let path = dir.join("device.key");
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&path)
        .unwrap();
    file.write_all(
        base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode([seed; 32])
            .as_bytes(),
    )
    .unwrap();
    path
}

fn write_cert(dir: &Path, cert: &CertificateDer<'_>) -> PathBuf {
    let path = dir.join("cert.der");
    std::fs::write(&path, cert.as_ref()).unwrap();
    path
}

/// Runs the agent, whose standard output is its whole answer, on the command line the Godot
/// client builds.
fn run_agent(key: &Path, addr: &str, trust: &Path, view: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_client"))
        .arg("--key")
        .arg(key)
        .arg("view")
        .arg(view)
        .arg("--server")
        .arg(addr)
        .arg("--trust")
        .arg(trust)
        .output()
        .unwrap()
}

/// CX-T01: `view position` writes one JSON line, the server's view, and exits with 0.
#[tokio::test]
async fn cx_t01_the_agent_writes_the_position_view_as_one_line() {
    let run = start().await;
    let dir = agent_dir("position");
    let key = write_key(&dir, 1);
    let trust = write_cert(&dir, &run.cert);
    let addr = run.addr.clone();
    let output = tokio::task::spawn_blocking(move || run_agent(&key, &addr, &trust, "position"))
        .await
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
    let line: serde_json::Value = serde_json::from_str(text.trim()).unwrap();
    assert_eq!(line["type"], "view");
    assert_eq!(line["view"], "position");
    assert_eq!(line["place"], 2);
    assert_eq!(line["name"], "Aube");
}

/// VV-T07: `view vessel` writes the sheet of the vessel as one JSON line and exits with 0.
#[tokio::test]
async fn vv_t07_the_agent_writes_the_vessel_view_as_one_line() {
    let run = start().await;
    let dir = agent_dir("vessel");
    let key = write_key(&dir, 1);
    let trust = write_cert(&dir, &run.cert);
    let addr = run.addr.clone();
    let output = tokio::task::spawn_blocking(move || run_agent(&key, &addr, &trust, "vessel"))
        .await
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
    let line: serde_json::Value = serde_json::from_str(text.trim()).unwrap();
    assert_eq!(line["type"], "view");
    assert_eq!(line["view"], "vessel");
    assert_eq!(line["vessel"], 5);
    assert_eq!(line["name"], "Aube");
    assert_eq!(line["vessel_class"], "light_freighter");
    assert_eq!(line["class_designation"], "vessel_class.light_freighter");
    assert_eq!(line["module_places"], 4);
    assert_eq!(line["properties"].as_array().unwrap().len(), 4);
    assert_eq!(line["modules"][0]["designation"], "module.hold");
}

/// CX-T02: a device the server does not know gets its refusal, as the server's answer.
#[tokio::test]
async fn cx_t02_an_unknown_device_gets_the_refusal_of_the_server() {
    let run = start().await;
    let dir = agent_dir("unknown");
    let key = write_key(&dir, 9);
    let trust = write_cert(&dir, &run.cert);
    let addr = run.addr.clone();
    let output = tokio::task::spawn_blocking(move || run_agent(&key, &addr, &trust, "position"))
        .await
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
    let line: serde_json::Value = serde_json::from_str(text.trim()).unwrap();
    assert_eq!(line["type"], "refusal");
    assert_eq!(line["reason"], "auth.unknown_device");
}

/// CX-T03: a key file that cannot be read is a local failure: a refusal line, a non zero code.
#[tokio::test]
async fn cx_t03_an_unreadable_key_is_a_local_refusal() {
    let run = start().await;
    let dir = agent_dir("key");
    let key = dir.join("absent.key");
    let trust = write_cert(&dir, &run.cert);
    let addr = run.addr.clone();
    let output = tokio::task::spawn_blocking(move || run_agent(&key, &addr, &trust, "position"))
        .await
        .unwrap();
    assert_ne!(output.status.code(), Some(0), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
    let line: serde_json::Value = serde_json::from_str(text.trim()).unwrap();
    assert_eq!(line["type"], "refusal");
    assert_eq!(line["reason"], "client.key.io");
}

/// A clock the test sets: one region tick, then the server reaches it.
struct TickClock(std::sync::atomic::AtomicU64);

impl Clock for TickClock {
    fn now_ms(&self) -> u64 {
        self.0.load(std::sync::atomic::Ordering::SeqCst)
    }
}

/// RD-T06 over the network (`specs/noyau/radar-de-bord.md`, section 3.3): once the server reaches
/// a tick, the session receives a radar image without asking, and keeps it aside: the answers
/// to its requests stay in order.
#[tokio::test]
async fn rd_t06_a_radar_image_reaches_the_session_without_taking_an_answer() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let layout = world::Layout::under(&root);
    let time = WorldTime::from(world::read_time(&layout).unwrap());
    let kernel = world::load("r1", &layout).unwrap();
    let clock = Arc::new(TickClock(std::sync::atomic::AtomicU64::new(0)));
    let run = start_with_clock(Box::new(WithGabrielAccount(kernel)), time, clock.clone()).await;
    let catalog = Catalog::french();
    let mut alma = Session::connect(&run.addr, run.cert.clone(), key(1))
        .await
        .unwrap();
    assert!(alma.last_radar().is_none());
    clock.0.store(
        server::advance::period_ms(time),
        std::sync::atomic::Ordering::SeqCst,
    );
    assert!(run.server.advance_step().unwrap().caught_up);
    // The image and the answer travel on the same socket: ask until the image has come.
    for _ in 0..50 {
        let place = alma.position().await.unwrap();
        assert_eq!(text(&catalog, &place), "Vous êtes à Aube.");
        if alma.last_radar().is_some() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert!(matches!(
        alma.last_radar(),
        Some(protocol::message::ServerMessage::Radar { tick: 1, .. })
    ));
}

fn radar_command(key: &Path, addr: &str, trust: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_client"));
    command
        .arg("--key")
        .arg(key)
        .arg("follow")
        .arg("--server")
        .arg(addr)
        .arg("--trust")
        .arg(trust);
    command
}

/// RF-T01 (`specs/noyau/radar-mfd.md`, RF-I5): the following agent writes one `radar` line per tick
/// the server reaches, in order, and nothing else. The clock moves one tick at a time until two
/// lines have come: the first ticks may pass before the agent's session is open.
#[tokio::test]
async fn rf_t01_the_radar_agent_writes_one_line_per_image() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let layout = world::Layout::under(&root);
    let time = WorldTime::from(world::read_time(&layout).unwrap());
    let kernel = world::load("r1", &layout).unwrap();
    let clock = Arc::new(TickClock(std::sync::atomic::AtomicU64::new(0)));
    let run = start_with_clock(Box::new(WithGabrielAccount(kernel)), time, clock.clone()).await;
    let dir = agent_dir("radar");
    let key = write_key(&dir, 1);
    let trust = write_cert(&dir, &run.cert);
    let mut child = radar_command(&key, &run.addr, &trust)
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let (lines, received) = std::sync::mpsc::channel::<String>();
    std::thread::spawn(move || {
        for line in std::io::BufRead::lines(std::io::BufReader::new(stdout)) {
            let Ok(line) = line else { break };
            if lines.send(line).is_err() {
                break;
            }
        }
    });
    let mut read = Vec::new();
    for tick in 1..=200 {
        clock.0.store(
            tick * server::advance::period_ms(time),
            std::sync::atomic::Ordering::SeqCst,
        );
        assert!(run.server.advance_step().unwrap().caught_up);
        // The server runs on this runtime: wait without blocking it.
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        read.extend(received.try_iter());
        if read.len() >= 7 {
            break;
        }
    }
    child.kill().unwrap();
    child.wait().unwrap();
    // VP-T02 (specs/noyau/vue-pilote.md): the `sky` line first, once, with the bodies of the
    // world.
    assert_eq!(read.len(), 7, "{read:?}");
    let sky: serde_json::Value = serde_json::from_str(&read[0]).unwrap();
    assert_eq!(sky["type"], "sky", "{sky}");
    assert_eq!(sky["time_rate"].as_u64(), Some(time.k));
    assert!(!sky["bodies"].as_array().unwrap().is_empty(), "{sky}");
    // BV-T04: the legacy views remain available for this ashore session.
    let lines: Vec<(String, u64)> = read[1..]
        .iter()
        .map(|line| {
            let value: serde_json::Value = serde_json::from_str(line).unwrap();
            (
                value["type"].as_str().unwrap().to_owned(),
                value["tick"].as_u64().unwrap(),
            )
        })
        .collect();
    let kinds: Vec<&str> = lines.iter().map(|(kind, _)| kind.as_str()).collect();
    assert_eq!(
        kinds,
        ["radar", "aboard", "pilot", "radar", "aboard", "pilot"],
        "{read:?}"
    );
    assert_eq!((lines[1].1, lines[2].1), (lines[0].1, lines[0].1));
    assert_eq!(lines[3].1, lines[0].1 + 1, "{lines:?}");
    assert_eq!((lines[4].1, lines[5].1), (lines[3].1, lines[3].1));
}

/// RF-T02: with an unreadable key, the radar agent writes the local refusal and exits non zero.
#[tokio::test]
async fn rf_t02_an_unreadable_key_stops_the_radar_agent() {
    let run = start().await;
    let dir = agent_dir("radar-key");
    let key = dir.join("absent.key");
    let trust = write_cert(&dir, &run.cert);
    let addr = run.addr.clone();
    let output =
        tokio::task::spawn_blocking(move || radar_command(&key, &addr, &trust).output().unwrap())
            .await
            .unwrap();
    assert_ne!(output.status.code(), Some(0), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
    let line: serde_json::Value = serde_json::from_str(text.trim()).unwrap();
    assert_eq!(line["type"], "refusal");
    assert_eq!(line["reason"], "client.key.io");
}

/// The agent with `HOME` at `home` and no key nor certificate: the local ones.
fn run_local_agent(home: &Path, addr: &str, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_client"))
        .env("HOME", home)
        .args(extra)
        .args(["view", "position", "--server", addr])
        .output()
        .unwrap()
}

/// CL-T01 and CL-T02 (`specs/noyau/connexion-locale.md`): without a key, the agent creates the
/// local key and its public key, the local server recognizes it and the view comes; the next
/// launch keeps the key; a key the server does not know is refused.
#[tokio::test]
async fn cl_t01_t02_the_local_key_is_made_once_and_recognized() {
    use std::os::unix::fs::PermissionsExt;
    let home = agent_dir("local-home");
    let folder = home.join(".sillage");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let layout = world::Layout::under(&root);
    let time = WorldTime::from(world::read_time(&layout).unwrap());
    let kernel = world::load("r1", &layout).unwrap();
    let run = start_with_local(
        Box::new(WithGabrielAccount(kernel)),
        time,
        Arc::new(MonotonicClock::new()),
        Some(folder.join("device.pub")),
    )
    .await;
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("cert.der"), run.cert.as_ref()).unwrap();
    let (h, addr) = (home.clone(), run.addr.clone());
    let first = tokio::task::spawn_blocking(move || run_local_agent(&h, &addr, &[]))
        .await
        .unwrap();
    assert_eq!(first.status.code(), Some(0), "{first:?}");
    let line: serde_json::Value =
        serde_json::from_str(String::from_utf8(first.stdout).unwrap().trim()).unwrap();
    assert_eq!(line["view"], "position", "{line}");
    let made = std::fs::read(folder.join("device.key")).unwrap();
    let mode = std::fs::metadata(folder.join("device.key"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
    assert!(folder.join("device.pub").exists());
    let (h, addr) = (home.clone(), run.addr.clone());
    let again = tokio::task::spawn_blocking(move || run_local_agent(&h, &addr, &[]))
        .await
        .unwrap();
    assert_eq!(again.status.code(), Some(0), "{again:?}");
    assert_eq!(std::fs::read(folder.join("device.key")).unwrap(), made);
    let other = write_key(&home, 9);
    let (h, addr) = (home.clone(), run.addr.clone());
    let refused = tokio::task::spawn_blocking(move || {
        run_local_agent(&h, &addr, &["--key", other.to_str().unwrap()])
    })
    .await
    .unwrap();
    let line: serde_json::Value =
        serde_json::from_str(String::from_utf8(refused.stdout).unwrap().trim()).unwrap();
    assert_eq!(line["reason"], "auth.unknown_device", "{line}");
}

/// CL-T05: a key given and absent is refused, and nothing is created.
#[tokio::test]
async fn cl_t05_a_given_key_is_never_created() {
    let run = start().await;
    let home = agent_dir("given-key");
    let absent = home.join("absent.key");
    let (h, addr, a) = (home.clone(), run.addr.clone(), absent.clone());
    let output = tokio::task::spawn_blocking(move || {
        run_local_agent(&h, &addr, &["--key", a.to_str().unwrap()])
    })
    .await
    .unwrap();
    assert_ne!(output.status.code(), Some(0), "{output:?}");
    let line: serde_json::Value =
        serde_json::from_str(String::from_utf8(output.stdout).unwrap().trim()).unwrap();
    assert_eq!(line["reason"], "client.key.io");
    assert!(!absent.exists());
    assert!(!home.join(".sillage").exists());
}

/// The starting world, its first game account reached from the test device of `compte-test`.
struct StartingAccount {
    kernel: Kernel,
    account: String,
}

impl WorldPort for StartingAccount {
    fn controlled_character(&self, account: &str) -> Option<EntityId> {
        let account = if account == "compte-test" {
            self.account.as_str()
        } else {
            account
        };
        self.kernel.controlled_character(account)
    }
    fn intent_status(&self, intent: &Intent) -> PortStatus {
        WorldPort::intent_status(&self.kernel, intent)
    }
    fn submit_intent(&mut self, tick: u64, intent: &Intent) -> Result<(), IntentRejection> {
        WorldPort::submit_intent(&mut self.kernel, tick, intent)
    }
    fn advance_to(&mut self, tick: u64) -> Result<Vec<&'static str>, String> {
        WorldPort::advance_to(&mut self.kernel, tick)
    }
    fn read_logbook(
        &self,
        reader: EntityId,
        logbook: Option<EntityId>,
    ) -> Result<LogbookView, QueryRefusal> {
        WorldPort::read_logbook(&self.kernel, reader, logbook)
    }
    fn where_am_i(&self, character: EntityId) -> Result<PositionView, QueryRefusal> {
        WorldPort::where_am_i(&self.kernel, character)
    }
    fn vessel_view(&self, character: EntityId) -> Result<VesselView, QueryRefusal> {
        WorldPort::vessel_view(&self.kernel, character)
    }
    fn macroscopic_projection(
        &self,
        character: EntityId,
    ) -> Result<kernel::MacroscopicProjection, QueryRefusal> {
        WorldPort::macroscopic_projection(&self.kernel, character)
    }
    fn delivery_contracts_for_character(
        &self,
        character: EntityId,
    ) -> Result<Vec<kernel::DeliveryContract>, QueryRefusal> {
        WorldPort::delivery_contracts_for_character(&self.kernel, character)
    }
    fn delivery_station_for_character(
        &self,
        character: EntityId,
    ) -> Result<EntityId, QueryRefusal> {
        WorldPort::delivery_station_for_character(&self.kernel, character)
    }
    fn logbook_held_by(&self, character: EntityId) -> Option<EntityId> {
        WorldPort::logbook_held_by(&self.kernel, character)
    }
    fn room_of(&self, character: EntityId) -> kernel::RoomOf {
        self.kernel.room_of(character)
    }
    fn pilot_view(&self, character: EntityId, time_ms: i64) -> kernel::PilotView {
        WorldPort::pilot_view(&self.kernel, character, time_ms)
    }
    fn docks(&self) -> Vec<protocol::message::SkyDock> {
        WorldPort::docks(&self.kernel)
    }
    fn place_name(&self, place: EntityId) -> Option<String> {
        WorldPort::place_name(&self.kernel, place)
    }
    fn good_designation(&self, good: i64) -> Option<String> {
        WorldPort::good_designation(&self.kernel, good)
    }
    fn good_unit(&self, good: i64) -> Option<String> {
        WorldPort::good_unit(&self.kernel, good)
    }
    fn credit_unit(&self) -> Option<(String, i64)> {
        WorldPort::credit_unit(&self.kernel)
    }
    fn balance_view(&self, character: EntityId) -> Result<(i64, i64), kernel::QueryRefusal> {
        WorldPort::balance_view(&self.kernel, character)
    }
    fn counter_commission_rate(&self, character: EntityId, station: EntityId, tick: u64) -> i64 {
        WorldPort::counter_commission_rate(&self.kernel, character, station, tick)
    }
    fn offer_quote(
        &self,
        character: EntityId,
        offer: EntityId,
        tick: u64,
    ) -> Option<kernel::OfferQuote> {
        WorldPort::offer_quote(&self.kernel, character, offer, tick)
    }
    fn delivery_schedule(&self, contract: EntityId) -> Option<kernel::ContractSchedule> {
        WorldPort::delivery_schedule(&self.kernel, contract)
    }
    fn delivery_progress(&self, contract: EntityId) -> (i64, Option<u64>) {
        WorldPort::delivery_progress(&self.kernel, contract)
    }
    fn station_counter(&self, station: EntityId) -> Option<EntityId> {
        WorldPort::station_counter(&self.kernel, station)
    }
    fn distance_between(&self, from: EntityId, to: EntityId, time_ms: i64) -> Option<i64> {
        WorldPort::distance_between(&self.kernel, from, to, time_ms)
    }
    fn known_prices(&self, character: EntityId) -> Vec<(EntityId, i64, kernel::Reading)> {
        WorldPort::known_prices(&self.kernel, character)
    }
    fn price_readings(
        &self,
        character: EntityId,
        station: EntityId,
        good: i64,
    ) -> Vec<kernel::Reading> {
        WorldPort::price_readings(&self.kernel, character, station, good)
    }
}

/// The doors of a vessel class as its catalogue sheet gives them (the views carry no geometry).
fn class_doors(root: &Path, class: &str) -> Vec<kernel::DeckDoor> {
    let layout = world::Layout::under(root);
    let sources = world::read_sources(&layout).unwrap();
    world::build_facts(&sources)
        .unwrap()
        .into_iter()
        .find_map(|fact| match fact {
            FactPayload::VesselClassDefined {
                vessel_class, plan, ..
            } if vessel_class == class => Some(plan.doors),
            _ => None,
        })
        .expect("the class sheet")
}

/// Runs `client move --room <room>` against `run` and gives its single line.
async fn run_move(run: &Running, room: &str) -> serde_json::Value {
    let dir = agent_dir(&format!("move-{room}"));
    let key = write_key(&dir, 1);
    let trust = write_cert(&dir, &run.cert);
    let addr = run.addr.clone();
    let room = room.to_owned();
    let output = tokio::task::spawn_blocking(move || {
        Command::new(env!("CARGO_BIN_EXE_client"))
            .arg("--key")
            .arg(&key)
            .args(["move", "--room", &room, "--server", &addr, "--trust"])
            .arg(&trust)
            .output()
            .unwrap()
    })
    .await
    .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
    serde_json::from_str(text.trim()).unwrap()
}

/// BV-T03 (`specs/noyau/bord-du-vaisseau.md`, section 3.3): on the starting world, `client move`
/// to the room the character stands in writes the refusal `presence.same_room`; to a room next to
/// it, an accepted result. No room is named: both come from the loaded world.
#[tokio::test]
async fn bv_t03_the_move_agent_writes_the_result_of_the_intent() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let starting = server::starting::load(&root).unwrap();
    let account = starting.accounts[0].clone();
    let character = starting.kernel.controlled_character(&account).unwrap();
    let kernel::RoomOf::InRoom { room, .. } = starting.kernel.room_of(character) else {
        panic!("the character stands in a room");
    };
    let class = starting.kernel.vessel_view(character).unwrap().vessel_class;
    let doors = class_doors(&root, &class);
    let door = doors
        .iter()
        .find(|door| door.between.contains(&room))
        .expect("a door of the room");
    let next = if door.between[0] == room {
        door.between[1].clone()
    } else {
        door.between[0].clone()
    };
    let world = StartingAccount {
        kernel: starting.kernel,
        account,
    };
    // The player moves once the first tick is over, as on the real server: the tick of the
    // loading is closed.
    let mut now_ms = 1;
    while starting.time.tick_at(now_ms) == 0 {
        now_ms *= 2;
    }
    let clock = Arc::new(TickClock(std::sync::atomic::AtomicU64::new(now_ms)));
    let run = start_with_clock(Box::new(world), starting.time, clock).await;
    let same = run_move(&run, &room).await;
    assert_eq!(same["type"], "intent.result", "{same}");
    assert_eq!(same["outcome"], "rejected", "{same}");
    assert_eq!(same["reason"], "presence.same_room", "{same}");
    let moved = run_move(&run, &next).await;
    assert_eq!(moved["type"], "intent.result", "{moved}");
    assert_eq!(moved["outcome"], "accepted", "{moved}");
}

/// Runs `client counter-enter` against `run` and gives its single line.
async fn run_counter_enter(run: &Running, counter: u64) -> serde_json::Value {
    let dir = agent_dir("counter-enter");
    let key = write_key(&dir, 1);
    let trust = write_cert(&dir, &run.cert);
    let addr = run.addr.clone();
    let counter = counter.to_string();
    let output = tokio::task::spawn_blocking(move || {
        Command::new(env!("CARGO_BIN_EXE_client"))
            .arg("--key")
            .arg(&key)
            .args([
                "counter-enter",
                "--counter",
                &counter,
                "--server",
                &addr,
                "--trust",
            ])
            .arg(&trust)
            .output()
    })
    .await
    .unwrap()
    .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
    serde_json::from_str(text.trim()).expect("one JSON line")
}

/// Runs `client delivery-accept` against `run` and gives its single line.
async fn run_delivery_accept(
    run: &Running,
    contract: u64,
    vessel: u64,
    container: u64,
) -> serde_json::Value {
    let dir = agent_dir("delivery-accept");
    let key = write_key(&dir, 1);
    let trust = write_cert(&dir, &run.cert);
    let addr = run.addr.clone();
    let contract = contract.to_string();
    let vessel = vessel.to_string();
    let container = container.to_string();
    let output = tokio::task::spawn_blocking(move || {
        Command::new(env!("CARGO_BIN_EXE_client"))
            .arg("--key")
            .arg(&key)
            .args([
                "delivery-accept",
                "--contract",
                &contract,
                "--vessel",
                &vessel,
                "--container",
                &container,
                "--server",
                &addr,
                "--trust",
            ])
            .arg(&trust)
            .output()
            .unwrap()
    })
    .await
    .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
    serde_json::from_str(text.trim()).expect("one JSON line")
}

/// DL-T04 (`specs/noyau/contrats-de-livraison-et-stations-provisoires.md`, section 9): on the
/// starting world, `client delivery-accept` writes the result of the intent as one JSON line,
/// which is how the Godot client reads an action (`specs/noyau/client-connexion.md`, section 3.1).
/// Declares an empty container in the hold of the vessel `character` is aboard, and gives its
/// identifier: the player's vessel starts without any.
fn empty_container(kernel: &mut kernel::Kernel, character: EntityId) -> u64 {
    const CONTAINER: i64 = 9_000_000_000;
    let vessel = kernel.vessel_view(character).expect("vessel view").vessel;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let files = starting_world::Sources::read(
        &root.join("data/monde-depart"),
        &root.join("data/catalogue"),
    )
    .expect("starting-world sources");
    let rows = starting_world::load(&files, 42).expect("starting-world rows");
    // Only a hold accepts the declaration.
    let declared = rows["module_installe"].iter().any(|module| {
        if module["equiper_vaisseau"].as_u64() != Some(vessel.0) {
            return false;
        }
        let hold = module["id"].as_i64().expect("a module identifier");
        kernel
            .add_zero_object(kernel::Cargo::declaration(CONTAINER, hold))
            .is_ok()
    });
    assert!(declared, "a hold for the container");
    CONTAINER.unsigned_abs()
}

#[tokio::test]
async fn dl_t04_the_delivery_accept_agent_writes_the_result_of_the_intent() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut starting = server::starting::load(&root).unwrap();
    let account = starting.accounts[0].clone();
    let character = starting.kernel.controlled_character(&account).unwrap();
    let station = starting
        .kernel
        .delivery_station_for_character(character)
        .expect("delivery station");
    let counter = starting
        .kernel
        .station_counter(station)
        .expect("the counter of the station")
        .0;
    let contract = starting
        .kernel
        .local_delivery_contracts(station)
        .first()
        .expect("an offered contract")
        .contract
        .0;
    let view = starting.kernel.vessel_view(character).expect("vessel view");
    let vessel = view.vessel.0;
    let container = empty_container(&mut starting.kernel, character);
    let time = starting.time;
    let clock = Arc::new(TickClock(std::sync::atomic::AtomicU64::new(
        time.region_tick_ms,
    )));
    let run = start_with_clock(
        Box::new(StartingAccount {
            kernel: starting.kernel,
            account,
        }),
        time,
        clock,
    )
    .await;
    run.server.advance_step().expect("advance initial tick");
    // An offer is accepted at the counter only (comptoir-et-terminal-commercial.md, R5).
    let entered = run_counter_enter(&run, counter).await;
    assert_eq!(entered["outcome"], "accepted", "{entered}");
    let answer = run_delivery_accept(&run, contract, vessel, container).await;
    assert_eq!(answer["type"], "intent.result", "{answer}");
    assert_eq!(answer["outcome"], "accepted", "{answer}");
}

/// Runs `client cargo-load` against `run` and gives its single line.
async fn run_cargo_load(
    run: &Running,
    container: u64,
    good: i64,
    quantity: u64,
    executor: u64,
) -> serde_json::Value {
    let dir = agent_dir("cargo-load");
    let key = write_key(&dir, 1);
    let trust = write_cert(&dir, &run.cert);
    let addr = run.addr.clone();
    let output = tokio::task::spawn_blocking(move || {
        Command::new(env!("CARGO_BIN_EXE_client"))
            .arg("--key")
            .arg(&key)
            .args([
                "cargo-load",
                "--container",
                &container.to_string(),
                "--good",
                &good.to_string(),
                "--quantity",
                &quantity.to_string(),
                "--executor",
                &executor.to_string(),
                "--server",
                &addr,
                "--trust",
            ])
            .arg(&trust)
            .output()
            .unwrap()
    })
    .await
    .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
    serde_json::from_str(text.trim()).expect("one JSON line")
}

/// The executor of a cargo order is a crew number (`specs/noyau/interaction-cargo-a-bord.md`,
/// section 4.1): the client only holds the handles of the `aboard` message, never the entity
/// identifiers of the crew, so the server resolves the number it sends to the member it names.
#[tokio::test]
async fn a_delegated_cargo_load_names_a_crew_number() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut starting = server::starting::load_files(&root, &crewed::sources(&root)).unwrap();
    let account = starting.accounts[0].clone();
    let character = starting.kernel.controlled_character(&account).unwrap();
    let view = starting.kernel.vessel_view(character).expect("vessel view");
    let container = empty_container(&mut starting.kernel, character);
    let mut members: Vec<EntityId> = view.crew.iter().map(|member| member.id).collect();
    members.sort();
    let handle = members
        .iter()
        .position(|member| *member != character)
        .expect("another crew member") as u64
        + 1;
    let time = starting.time;
    let clock = Arc::new(TickClock(std::sync::atomic::AtomicU64::new(
        time.region_tick_ms,
    )));
    let run = start_with_clock(
        Box::new(StartingAccount {
            kernel: starting.kernel,
            account,
        }),
        time,
        clock,
    )
    .await;
    run.server.advance_step().expect("advance initial tick");
    let answer = run_cargo_load(&run, container, 2, 10, handle).await;
    assert_eq!(answer["type"], "intent.result", "{answer}");
    assert_eq!(answer["outcome"], "accepted", "{answer}");
    // A number that names no member of the vessel is not a crew number: the server refuses the
    // order as malformed rather than guessing an executor.
    let unknown = run_cargo_load(&run, container, 2, 10, 999).await;
    assert_eq!(unknown["type"], "refusal", "{unknown}");
    assert_eq!(unknown["reason"], "protocol.malformed", "{unknown}");
}

/// Runs `client handling-begin` against `run` and gives its single line.
async fn run_handling_begin(run: &Running, container: u64, direction: u8) -> serde_json::Value {
    let dir = agent_dir("handling-begin");
    let key = write_key(&dir, 1);
    let trust = write_cert(&dir, &run.cert);
    let addr = run.addr.clone();
    let output = tokio::task::spawn_blocking(move || {
        Command::new(env!("CARGO_BIN_EXE_client"))
            .arg("--key")
            .arg(&key)
            .args([
                "handling-begin",
                "--container",
                &container.to_string(),
                "--direction",
                &direction.to_string(),
                "--server",
                &addr,
                "--trust",
            ])
            .arg(&trust)
            .output()
            .unwrap()
    })
    .await
    .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
    serde_json::from_str(text.trim()).expect("one JSON line")
}

/// The handling commands of the line client reach the server as intents (R9, R16 of
/// `manutention-et-chargement.md`) and the vessel view carries the handling tasks.
#[tokio::test]
async fn a_handling_begin_is_submitted_through_the_line_client() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut starting = server::starting::load(&root).unwrap();
    let account = starting.accounts[0].clone();
    let character = starting.kernel.controlled_character(&account).unwrap();
    let view = starting.kernel.vessel_view(character).expect("vessel view");
    assert!(view.handling.is_empty(), "no task at the start");
    let container = empty_container(&mut starting.kernel, character);
    let time = starting.time;
    let clock = Arc::new(TickClock(std::sync::atomic::AtomicU64::new(
        time.region_tick_ms,
    )));
    let run = start_with_clock(
        Box::new(StartingAccount {
            kernel: starting.kernel,
            account,
        }),
        time,
        clock,
    )
    .await;
    run.server.advance_step().expect("advance initial tick");
    let answer = run_handling_begin(&run, container, 1).await;
    assert_eq!(answer["type"], "intent.result", "{answer}");
}

/// SI-T01, SI-T02, SI-T03: the economic situation crosses the real server
/// boundary as the existing delivery-contract view, and remains local to the
/// controlled character.
#[tokio::test]
async fn a_delivery_situation_is_perceived_through_the_server() {
    delivery_round_trip(false).await;
}

#[tokio::test]
async fn seller_commission_survives_switching_counter_through_the_server() {
    delivery_round_trip(true).await;
}

async fn delivery_round_trip(with_commission: bool) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let files = starting_world::Sources::read(
        &root.join("data/monde-depart"),
        &root.join("data/catalogue"),
    )
    .expect("starting-world sources");
    let rows = starting_world::load(&files, 42).expect("starting-world rows");
    let destination_name = rows["lieu"]
        .iter()
        .find(|row| row["id"].as_u64() == Some(2))
        .and_then(|row| row["nom"].as_str())
        .expect("contract destination name")
        .to_owned();
    let mut starting = server::starting::load(&root).expect("starting world");
    let account = starting.accounts[0].clone();
    let character = starting
        .kernel
        .controlled_character(&account)
        .expect("controlled character");
    let initial_character_balance = starting.kernel.credit_balance(character).unwrap_or(0);
    let sellers = starting.kernel.trade_factions_at(EntityId(1), 0);
    let commission_rate = 11 - sellers.len() as i64;
    assert!(
        starting.kernel.credit_balance(character).is_some(),
        "no account for {character:?}"
    );
    let station = starting
        .kernel
        .delivery_station_for_character(character)
        .expect("delivery station")
        .0;
    let vessel_view = starting.kernel.vessel_view(character).expect("vessel view");
    let vessel = vessel_view.vessel.0;
    let container = empty_container(&mut starting.kernel, character);
    let acceleration = match starting.kernel.pilot_view(character, 0) {
        PilotView::On(image) => image
            .vessel
            .and_then(|vessel| vessel.max_acceleration)
            .expect("maximum acceleration"),
        PilotView::Unavailable => panic!("pilot view"),
    };
    // The server's first tick is the one its clock reads when it starts; the probe repeats the
    // flight from that same tick so that the arrival tick it finds is the server's.
    let time = starting.time;
    let departure_tick = time.tick_at(time.region_tick_ms);
    let mut loaded_probe = starting.kernel.clone();
    loaded_probe
        .submit_intent(
            departure_tick,
            &Intent {
                intent_id: "delivery-test-load".into(),
                character: EntityId(character.0),
                session_character: EntityId(character.0),
                body: kernel::IntentBody::CargoLoad {
                    container: EntityId(container),
                    good: 2,
                    quantity: 10_000,
                    executor: None,
                },
            },
        )
        .expect("probe load");
    let loaded_acceleration = match loaded_probe.pilot_view(character, 0) {
        PilotView::On(image) => image
            .vessel
            .and_then(|vessel| vessel.max_acceleration)
            .expect("loaded maximum acceleration"),
        PilotView::Unavailable => panic!("loaded pilot view"),
    };
    let counter = starting
        .kernel
        .station_counter(EntityId(station))
        .expect("station counter");
    let mut scenario = starting.kernel.clone();
    scenario.advance_to(departure_tick).expect("probe advance");
    scenario
        .submit_intent(
            departure_tick,
            &Intent {
                intent_id: "delivery-test-counter".into(),
                character,
                session_character: character,
                body: kernel::IntentBody::CounterEnter {
                    counter,
                    issuer: None,
                },
            },
        )
        .expect("probe counter entry");
    scenario
        .submit_intent(
            departure_tick,
            &Intent {
                intent_id: "delivery-test-accept".into(),
                character,
                session_character: character,
                body: kernel::IntentBody::DeliveryContractAccept {
                    contract: EntityId(900000000000),
                    vessel: EntityId(vessel),
                    container: Some(EntityId(container)),
                    quantity: Some(10_000),
                },
            },
        )
        .expect("probe acceptance");
    scenario
        .submit_intent(
            departure_tick,
            &Intent {
                intent_id: "delivery-test-load-real".into(),
                character,
                session_character: character,
                body: kernel::IntentBody::CargoLoad {
                    container: EntityId(container),
                    good: 2,
                    quantity: 10_000,
                    executor: None,
                },
            },
        )
        .expect("probe cargo load");
    scenario
        .submit_intent(
            departure_tick,
            &Intent {
                intent_id: "delivery-test-depart".into(),
                character,
                session_character: character,
                body: kernel::IntentBody::DepartureOrder {
                    destination: destination_name.clone(),
                    acceleration_mm_s2: acceleration.min(loaded_acceleration),
                },
            },
        )
        .expect("probe departure");
    // The acceptance allots the offer and creates a child contract, which takes the next free id.
    let child = EntityId(900000000000 + 1);
    let mut arrival_tick: u64 = departure_tick;
    loop {
        arrival_tick = arrival_tick.saturating_mul(2);
        scenario.advance_to(arrival_tick).expect("probe advance");
        if matches!(
            scenario.vessel_state(EntityId(vessel)),
            Ok(kernel::VesselState::Moored {
                station: EntityId(2)
            })
        ) {
            break;
        }
        assert!(arrival_tick < 1_000_000_000, "probe flight did not arrive");
    }
    scenario
        .submit_intent(
            arrival_tick,
            &Intent {
                intent_id: "delivery-test-unload".into(),
                character,
                session_character: character,
                body: kernel::IntentBody::CargoUnload {
                    container: EntityId(container),
                    quantity: 10_000,
                    executor: None,
                },
            },
        )
        .expect("probe unload");
    scenario
        .advance_to(arrival_tick.saturating_add(1))
        .expect("probe completion effects");
    let destination = scenario
        .macroscopic_projection_at_place(EntityId(2))
        .expect("destination projection");
    let sugar = destination
        .market
        .iter()
        .find(|line| line.good == 2)
        .expect("destination sugar market");
    assert_eq!(sugar.stock, 10_000);
    assert_eq!(
        scenario
            .delivery_contract(child)
            .expect("delivery status")
            .status,
        kernel::ContractStatus::Completed
    );
    // The payment is a transfer: the station pays what its account holds, owes the rest, and
    // the character holds what was paid.
    let paid = scenario
        .credit_balance(character)
        .expect("character account");
    let owed: i64 = scenario
        .debts(EntityId(2))
        .iter()
        .filter(|debt| debt.creditor == character)
        .map(|debt| debt.amount)
        .sum();
    // The child pays its quantity at the tariff within the freight zone, less the trip expenses
    // and the share of the crew.
    let tariff = rows["tarif_de_zone"]
        .iter()
        .find(|row| row["premiere_zone"] == row["seconde_zone"])
        .expect("tariff within a freight zone");
    let figure = |name: &str| tariff[name].as_i64().expect("tariff figure");
    let trip = |quantity: i64| figure("frais_de_trajet") * quantity / figure("charge_complete");
    // The player is alone aboard: no crew takes a share.
    let net = 10_000 * figure("tarif") - trip(10_000);
    assert!(net > 0, "a delivery must bring a gain");
    assert_eq!(paid + owed, net + initial_character_balance);
    let clock = Arc::new(TickClock(std::sync::atomic::AtomicU64::new(
        time.region_tick_ms,
    )));
    let run = start_with_clock(
        Box::new(StartingAccount {
            kernel: starting.kernel,
            account,
        }),
        time,
        clock.clone(),
    )
    .await;
    run.server.advance_step().expect("advance initial tick");
    let mut session = Session::connect(&run.addr, run.cert.clone(), key(1))
        .await
        .expect("session");
    let entered = session
        .counter_enter_faction(counter.0, with_commission.then(|| sellers[0].issuer.0))
        .await
        .expect("enter counter");
    let entered = serde_json::to_value(entered).expect("counter protocol JSON");
    assert_eq!(entered["outcome"], "accepted", "{entered}");
    let answer = session
        .delivery_contracts()
        .await
        .expect("delivery contracts");
    let json = serde_json::to_value(answer).expect("protocol JSON");
    assert_eq!(json["type"], "view", "{json}");
    assert_eq!(json["view"], "delivery_contracts", "{json}");
    assert_eq!(json["station"], station, "{json}");
    assert_eq!(
        json["counter"], counter.0,
        "the view names the counter to enter: {json}"
    );
    assert_eq!(json["payment_decimals"], 3, "{json}");
    // The offer tells what the carrier will be paid and what will be kept of it.
    assert_eq!(
        json["commission_rate"],
        if with_commission { commission_rate } else { 0 },
        "{json}"
    );
    let offer = &json["contracts"][0];
    let remainder = offer["terms"]["remainder"].as_i64().expect("a remainder");
    assert_eq!(offer["payment"], remainder * figure("tarif"), "{json}");
    assert_eq!(offer["terms"]["trip_expense"], trip(remainder), "{json}");
    assert_eq!(offer["terms"]["crew_share"], 0, "alone aboard: {json}");
    assert_eq!(json["contracts"].as_array().unwrap().len(), 1, "{json}");
    assert_eq!(json["contracts"][0]["contract"], 900000000000u64, "{json}");
    assert_eq!(
        json["contracts"][0]["destination_name"],
        destination_name.as_str(),
        "{json}"
    );
    let origin_name = json["contracts"][0]["origin_name"].as_str().unwrap_or("");
    assert!(
        !origin_name.is_empty() && origin_name != destination_name,
        "the view names the origin station: {json}"
    );
    assert_eq!(
        json["contracts"][0]["good_designation"], "good.sugar",
        "{json}"
    );
    assert_eq!(json["contracts"][0]["unit"], "unit.kilogram", "{json}");
    assert_eq!(json["contracts"][0]["origin"], station, "{json}");
    assert!(json["contracts"][0]["terms"].is_object(), "{json}");
    assert!(
        json["contracts"][0]["acceptance_deadline"].is_u64(),
        "{json}"
    );
    let prices = session.market_prices().await.expect("market prices");
    let prices = serde_json::to_value(prices).expect("prices protocol JSON");
    assert_eq!(prices["view"], "market_prices", "{prices}");
    assert_eq!(prices["station"], station, "{prices}");
    // VS-T04 (specs/noyau/vue-du-solde.md, R1, R2): the own balance, at the world's scale.
    let balance = session.balance().await.expect("balance");
    let balance = serde_json::to_value(balance).expect("balance protocol JSON");
    assert_eq!(balance["type"], "view", "{balance}");
    assert_eq!(balance["view"], "balance", "{balance}");
    assert_eq!(balance["payment_decimals"], 3, "{balance}");
    assert!(balance["balance"].is_i64(), "{balance}");
    assert!(
        balance["available"].as_i64() <= balance["balance"].as_i64(),
        "{balance}"
    );
    let accepted = session
        .delivery_accept(900000000000, vessel, container)
        .await
        .expect("accept delivery");
    let accepted = serde_json::to_value(accepted).expect("accepted protocol JSON");
    assert_eq!(accepted["type"], "intent.result", "{accepted}");
    assert_eq!(accepted["outcome"], "accepted", "{accepted}");
    if with_commission {
        assert!(sellers.len() >= 2);
        let switched = session
            .counter_enter_faction(counter.0, Some(sellers[1].issuer.0))
            .await
            .unwrap();
        assert_eq!(
            serde_json::to_value(switched).unwrap()["outcome"],
            "accepted"
        );
    }
    let loaded = session
        .load_cargo(container, 2, 10_000, None)
        .await
        .expect("load cargo");
    let loaded = serde_json::to_value(loaded).expect("loaded protocol JSON");
    assert_eq!(loaded["outcome"], "accepted", "{loaded}");
    let departure = session
        .depart(&destination_name, acceleration.min(loaded_acceleration))
        .await
        .expect("depart");
    let departure = serde_json::to_value(departure).expect("departure protocol JSON");
    assert_eq!(departure["outcome"], "accepted", "{departure}");
    // A kernel tick lasts one region tick of world time; the clock runs `k` times faster than
    // the world, so the server clock reading for that tick is its duration divided by `k`.
    let arrival_ms = arrival_tick.saturating_mul(time.region_tick_ms) / time.k.max(1);
    clock
        .0
        .store(arrival_ms, std::sync::atomic::Ordering::SeqCst);
    while !run
        .server
        .advance_step()
        .expect("advance to destination")
        .caught_up
    {}
    let unloaded = session
        .unload_cargo(container, 10_000, None)
        .await
        .expect("unload cargo");
    let unloaded = serde_json::to_value(unloaded).expect("unloaded protocol JSON");
    assert_eq!(unloaded["outcome"], "accepted", "{unloaded}");
    let completed = session
        .delivery_complete(900000000001)
        .await
        .expect("complete delivery");
    let completed = serde_json::to_value(completed).expect("completed protocol JSON");
    assert_eq!(completed["outcome"], "accepted", "{completed}");
    let final_balance = serde_json::to_value(session.balance().await.unwrap()).unwrap();
    // The commission is taken first, on the gross payment; the expenses come out of what is left.
    let gross = 10_000 * figure("tarif");
    let fee = if with_commission {
        gross * commission_rate / 100
    } else {
        0
    };
    let expected = gross - fee - trip(10_000);
    assert_eq!(
        final_balance["balance"].as_i64(),
        Some(paid - net + expected)
    );
}

/// The game reads the answer to a setting as one JSON line: written in words, it was unreadable and
/// the player was never told of a refusal.
#[tokio::test]
async fn the_system_agent_writes_the_result_as_one_line() {
    let run = start().await;
    let dir = agent_dir("system");
    let key = write_key(&dir, 1);
    let trust = write_cert(&dir, &run.cert);
    let addr = run.addr.clone();
    let output = tokio::task::spawn_blocking(move || {
        Command::new(env!("CARGO_BIN_EXE_client"))
            .arg("--key")
            .arg(&key)
            .args(["system-set", "--subject", "s", "--operation", "o"])
            .args(["--target", "t", "--value", "v"])
            .args(["--server", &addr, "--trust"])
            .arg(&trust)
            .output()
            .unwrap()
    })
    .await
    .unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    let answer: serde_json::Value = serde_json::from_str(text.trim()).expect("one JSON line");
    assert_eq!(answer["type"], "intent.result", "{text}");
    assert_ne!(answer["outcome"], "accepted", "{text}");
}

/// Runs `client depart --to <to> --acceleration <acceleration>` against `run` and gives its line.
async fn run_depart(run: &Running, to: &str, acceleration: i64) -> serde_json::Value {
    let dir = agent_dir("depart");
    let key = write_key(&dir, 1);
    let trust = write_cert(&dir, &run.cert);
    let addr = run.addr.clone();
    let to = to.to_owned();
    let output = tokio::task::spawn_blocking(move || {
        Command::new(env!("CARGO_BIN_EXE_client"))
            .arg("--key")
            .arg(&key)
            .args(["depart", "--to", &to, "--acceleration"])
            .arg(acceleration.to_string())
            .args(["--server", &addr, "--trust"])
            .arg(&trust)
            .output()
            .unwrap()
    })
    .await
    .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
    serde_json::from_str(text.trim()).unwrap()
}

/// OD-T05 (`specs/noyau/ordre-de-depart.md`, section 3.5): on the starting world, `client depart`
/// to a station of `docks` other than the berth, around the same central body, is accepted, and the next `pilot` message carries
/// the flight. No station is named: both come from the loaded world.
#[tokio::test]
async fn od_t05_the_departure_agent_starts_the_flight() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let starting = server::starting::load(&root).unwrap();
    let account = starting.accounts[0].clone();
    let character = starting.kernel.controlled_character(&account).unwrap();
    let kernel::PilotView::On(image) = starting.kernel.pilot_view(character, 0) else {
        panic!("the character starts at the console");
    };
    let vessel = image.vessel.expect("a vessel");
    let sky = WorldPort::sky(&starting.kernel);
    let centre = |body: &str| {
        sky.iter()
            .find(|b| b.body == body)
            .and_then(|b| b.centre.clone())
            .unwrap_or_else(|| body.to_owned())
    };
    let to = starting
        .kernel
        .docks()
        .into_iter()
        .find(|(_, name, body)| {
            Some(name) != vessel.berth.as_ref() && Some(centre(body)) == image.frame
        })
        .map(|(_, name, _)| name)
        .expect("another station around the same central body");
    let acceleration = vessel.max_acceleration.expect("a maximum").min(1_000);
    let time = starting.time;
    let world = StartingAccount {
        kernel: starting.kernel,
        account,
    };
    let mut now_ms = 1;
    while time.tick_at(now_ms) == 0 {
        now_ms *= 2;
    }
    let clock = Arc::new(TickClock(std::sync::atomic::AtomicU64::new(now_ms)));
    let run = start_with_clock(Box::new(world), time, clock.clone()).await;
    let answer = run_depart(&run, &to, acceleration).await;
    assert_eq!(answer["type"], "intent.result", "{answer}");
    assert_eq!(answer["outcome"], "accepted", "{answer}");
    let mut session = Session::connect(&run.addr, run.cert.clone(), key(1))
        .await
        .unwrap();
    let mut later = now_ms;
    while time.tick_at(later) <= time.tick_at(now_ms) {
        later *= 2;
    }
    clock.0.store(later, std::sync::atomic::Ordering::SeqCst);
    run.server.advance_step().unwrap();
    loop {
        let message =
            tokio::time::timeout(std::time::Duration::from_secs(10), session.next_pushed())
                .await
                .expect("a pushed message")
                .unwrap()
                .expect("an open session");
        if let protocol::message::ServerMessage::Pilot {
            flight: Some(flight),
            ..
        } = message
        {
            assert_eq!(flight.to, to);
            break;
        }
    }
}

/// Runs `client order --member <member> --kind work --room <room>` against `run` and gives its line.
async fn run_order(run: &Running, member: u64, room: &str) -> serde_json::Value {
    let dir = agent_dir(&format!("order-{member}-{room}"));
    let key = write_key(&dir, 1);
    let trust = write_cert(&dir, &run.cert);
    let addr = run.addr.clone();
    let room = room.to_owned();
    let output = tokio::task::spawn_blocking(move || {
        Command::new(env!("CARGO_BIN_EXE_client"))
            .arg("--key")
            .arg(&key)
            .args(["order", "--member"])
            .arg(member.to_string())
            .args(["--kind", "work", "--room", &room])
            .args(["--server", &addr, "--trust"])
            .arg(&trust)
            .output()
            .unwrap()
    })
    .await
    .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
    serde_json::from_str(text.trim()).unwrap()
}

/// A moment of the starting world where the commander of its first account's vessel, controlled
/// by the test account, stands with a crew member: the world then, the commander, the tick of the
/// order, the member's crew number and the room next to theirs where it is sent to work.
struct OrderScene {
    kernel: Kernel,
    commander: EntityId,
    tick: u64,
    member: u64,
    room: String,
}

/// The identifiers of a catalogue table of the data.
fn ids(root: &Path, table: &str) -> Vec<String> {
    let path = root.join(format!("data/catalogue/{table}.json"));
    let rows: Vec<serde_json::Value> =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    rows.iter()
        .map(|row| row["id"].as_str().unwrap().to_owned())
        .collect()
}

fn order_intent(character: EntityId, id: String, body: kernel::IntentBody) -> Intent {
    Intent {
        intent_id: id,
        character,
        session_character: character,
        body,
    }
}

/// The world where the member of `members` the kernel lets order, its commander, is controlled
/// by an account of the test (a control fact, with the first creation reason of the data the kernel
/// admits), and that commander.
fn commanded(
    root: &Path,
    kernel: &Kernel,
    members: &[EntityId],
    player: EntityId,
) -> Option<(Kernel, EntityId)> {
    use kernel::{CrewCommand, CrewRefusal, IntentBody};
    let commander = *members.iter().find(|c| {
        let order = IntentBody::CrewOrder {
            member: 1,
            command: CrewCommand::Pause,
            by_intercom: false,
        };
        !matches!(
            kernel
                .clone()
                .submit_intent(1, &order_intent(**c, "c".into(), order)),
            Err(IntentRejection::Crew(CrewRefusal::NotInCommand))
        )
    })?;
    // The character of the starting world's account commands already: its orders are the test's.
    if commander == player {
        return Some((kernel.clone(), commander));
    }
    ids(root, "motif_de_creation")
        .into_iter()
        .find_map(|reason| {
            let mut world = kernel.clone();
            let control = FactPayload::CharacterControlAssigned {
                character: commander,
                account: "compte-mq-t07".into(),
                reason,
            };
            world.record_world_fact(1, control).ok()?;
            Some((world, commander))
        })
}

/// The first scene, searched over the first day of the starting world, whose work order the
/// kernel accepts (`asleep` false) or refuses as given to a sleeper (`asleep` true). The
/// commander walks to the member's room first when needed. Nothing is named: accounts, rooms,
/// professions and activities come from the loaded world and its data.
fn order_scene(
    root: &Path,
    starting: &server::starting::StartingWorld,
    asleep: bool,
) -> Option<OrderScene> {
    use kernel::{CrewCommand, CrewRefusal, IntentBody, RoomOf};
    let player = starting
        .kernel
        .controlled_character(&starting.accounts[0])?;
    let view = starting.kernel.vessel_view(player).ok()?;
    let doors = class_doors(root, &view.vessel_class);
    let mut members: Vec<EntityId> = view.crew.iter().map(|m| m.id).collect();
    members.sort();
    let (base, commander) = commanded(root, &starting.kernel, &members, player)?;
    for t in (60..1_440).step_by(120) {
        let mut world = base.clone();
        world.advance_to(t).unwrap();
        for (member, handle) in members.iter().zip(1..) {
            if *member == commander {
                continue;
            }
            let RoomOf::InRoom { room, .. } = world.room_of(*member) else {
                continue;
            };
            let mut there = world.clone();
            let mut at = t;
            if there.room_of(commander) != world.room_of(*member) {
                let walk = IntentBody::RoomMove { room: room.clone() };
                let id = format!("w-{t}-{handle}");
                if there
                    .submit_intent(t + 1, &order_intent(commander, id, walk))
                    .is_err()
                {
                    continue;
                }
                at = t + 1;
            }
            let Some(next) = doors.iter().find_map(|door| {
                let i = door.between.iter().position(|r| *r == room)?;
                Some(door.between[1 - i].clone())
            }) else {
                continue;
            };
            let order = IntentBody::CrewOrder {
                member: handle,
                command: CrewCommand::Work { room: next.clone() },
                by_intercom: false,
            };
            let id = format!("o-{t}-{handle}");
            let fits = match there
                .clone()
                .submit_intent(at + 1, &order_intent(commander, id, order))
            {
                Ok(_) => !asleep,
                Err(IntentRejection::Crew(CrewRefusal::Asleep)) => asleep,
                Err(_) => false,
            };
            if fits {
                return Some(OrderScene {
                    kernel: there,
                    commander,
                    tick: at + 1,
                    member: handle,
                    room: next,
                });
            }
        }
    }
    None
}

/// The world of an order scene, its commander reached from the test device of `compte-test`
/// (the starting world names its accounts otherwise).
struct Commanding {
    kernel: Kernel,
    commander: EntityId,
}

impl WorldPort for Commanding {
    fn controlled_character(&self, account: &str) -> Option<EntityId> {
        (account == "compte-test").then_some(self.commander)
    }
    fn intent_status(&self, intent: &Intent) -> PortStatus {
        WorldPort::intent_status(&self.kernel, intent)
    }
    fn submit_intent(&mut self, tick: u64, intent: &Intent) -> Result<(), IntentRejection> {
        WorldPort::submit_intent(&mut self.kernel, tick, intent)
    }
    fn advance_to(&mut self, tick: u64) -> Result<Vec<&'static str>, String> {
        WorldPort::advance_to(&mut self.kernel, tick)
    }
    fn read_logbook(
        &self,
        reader: EntityId,
        logbook: Option<EntityId>,
    ) -> Result<LogbookView, QueryRefusal> {
        WorldPort::read_logbook(&self.kernel, reader, logbook)
    }
    fn where_am_i(&self, character: EntityId) -> Result<PositionView, QueryRefusal> {
        WorldPort::where_am_i(&self.kernel, character)
    }
    fn vessel_view(&self, character: EntityId) -> Result<VesselView, QueryRefusal> {
        WorldPort::vessel_view(&self.kernel, character)
    }
    fn macroscopic_projection(
        &self,
        character: EntityId,
    ) -> Result<kernel::MacroscopicProjection, QueryRefusal> {
        WorldPort::macroscopic_projection(&self.kernel, character)
    }
    fn logbook_held_by(&self, character: EntityId) -> Option<EntityId> {
        WorldPort::logbook_held_by(&self.kernel, character)
    }
    fn room_of(&self, character: EntityId) -> kernel::RoomOf {
        self.kernel.room_of(character)
    }
}

/// A server on `scene`, its clock at the tick of the order.
async fn order_server(scene: OrderScene, time: WorldTime) -> Running {
    let (mut lo, mut hi) = (0u64, 1u64);
    while time.tick_at(hi) < scene.tick {
        hi *= 2;
    }
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if time.tick_at(mid) < scene.tick {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    let clock = Arc::new(TickClock(std::sync::atomic::AtomicU64::new(lo)));
    let world = Commanding {
        kernel: scene.kernel,
        commander: scene.commander,
    };
    start_with_clock(Box::new(world), time, clock).await
}

/// MQ-T07 (`specs/noyau/marche-de-l-equipage.md`, 3.7, 3.9): `client order` of a `work` to a
/// room next to the member's writes an accepted result; to a sleeping member, the refusal
/// `crew.asleep`.
#[tokio::test]
async fn mq_t07_the_order_agent_writes_the_result_of_the_order() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let starting = server::starting::load_files(&root, &crewed::sources(&root)).unwrap();
    let awake = order_scene(&root, &starting, false).expect("a member to order");
    let (member, room) = (awake.member, awake.room.clone());
    let run = order_server(awake, starting.time).await;
    let accepted = run_order(&run, member, &room).await;
    assert_eq!(accepted["type"], "intent.result", "{accepted}");
    assert_eq!(accepted["outcome"], "accepted", "{accepted}");
    let sleeping = order_scene(&root, &starting, true).expect("a sleeping member");
    let (member, room) = (sleeping.member, sleeping.room.clone());
    let run = order_server(sleeping, starting.time).await;
    let refused = run_order(&run, member, &room).await;
    assert_eq!(refused["outcome"], "rejected", "{refused}");
    assert_eq!(refused["reason"], "crew.asleep", "{refused}");
}

/// The invitation alone lets a player in, from any machine and as often as wanted.
#[tokio::test]
async fn an_invitation_lets_its_player_in_without_any_key_to_copy() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let layout = world::Layout::under(&root);
    let time = WorldTime::from(world::read_time(&layout).unwrap());
    let kernel = world::load("r1", &layout).unwrap();
    let key = encode_device_key(&protocol::signing::invitation_key("code").verifying_key());
    let line = json!({ "account": "compte-test", "public_key": key }).to_string();
    let run = start_enrolled(
        Enrollments::parse(&line, |_| true).unwrap(),
        Box::new(kernel),
        time,
        Arc::new(MonotonicClock::new()),
    )
    .await;
    let home = agent_dir("invited-home");
    let other = agent_dir("invited-other-home");
    for dir in [&home, &other] {
        std::fs::create_dir_all(dir.join(".sillage")).unwrap();
        std::fs::write(dir.join(".sillage/cert.der"), run.cert.as_ref()).unwrap();
    }
    for (home, code, allowed) in [
        (&home, "wrong", false),
        (&home, "code", true),
        (&home, "code", true),
        (&other, "code", true),
    ] {
        let (h, addr) = (home.clone(), run.addr.clone());
        let output = tokio::task::spawn_blocking(move || {
            run_local_agent(&h, &addr, &["--invitation", code])
        })
        .await
        .unwrap();
        let line: serde_json::Value =
            serde_json::from_str(String::from_utf8(output.stdout).unwrap().trim()).unwrap();
        if allowed {
            assert_eq!(line["view"], "position", "{line}");
        } else {
            assert_eq!(line["reason"], "auth.unknown_device", "{line}");
        }
    }
    assert!(!home.join(".sillage/device.key").exists());
}
