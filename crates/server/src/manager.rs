//! The manager of the server (`server manage`): a page on this machine that starts and stops
//! `server run`, opens a new game, copies, restores or deletes a save, and keeps the list of the users
//! with their vessels. The texts of the page are in `tools/serveur/index.html`; what is answered
//! here is data and stable reasons.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use serde_json::{Value, json};

use crate::clock::{Clock, MonotonicClock};
use crate::identity::Identity;
use crate::persistence::{Save, Store};
use crate::starting;
use crate::users::{self, Seat};

/// The longest request read; the longest stop waited for.
const REQUEST_BYTES: usize = 65_536;
const STOP_WAIT: Duration = Duration::from_secs(60);
/// The line `server run` writes once it listens.
pub const LISTENING: &str = "server.listening";

/// Where the manager works.
pub struct Places {
    /// Repository root.
    pub data: PathBuf,
    /// The run folder.
    pub state: PathBuf,
    /// The folder of local play: device key, certificate, identity and log of the server.
    pub folder: PathBuf,
    /// The port of the game server.
    pub port: u16,
}

pub struct Manager {
    places: Places,
    /// The path of this program, read at the start: once rebuilt, the system no longer gives it.
    program: PathBuf,
    child: Option<Child>,
    /// Whether the server was started for the other machines too.
    network: bool,
    /// Whether that server has written that it listens.
    listening: bool,
    /// The saves already described: a save never changes.
    saves: BTreeMap<u64, Save>,
    /// The zero state the present data gives with the users of a run.
    zero_hashes: Vec<(Vec<Seat>, Option<String>)>,
}

impl Manager {
    pub fn new(places: Places) -> Self {
        Self {
            places,
            program: std::env::current_exe().unwrap_or_default(),
            child: None,
            network: false,
            listening: false,
            saves: BTreeMap::new(),
            zero_hashes: Vec::new(),
        }
    }

    /// Answers one request of the page.
    pub fn answer(&mut self, method: &str, path: &str, body: &Value) -> Result<Value, String> {
        let text = |key: &str| body[key].as_str().unwrap_or_default();
        match (method, path) {
            ("GET", "/state") => self.state(),
            ("GET", "/saves") => self.saves(),
            ("GET", "/vessels") => self.vessels(),
            ("POST", "/start") => self.start(body["network"] == true),
            ("POST", "/stop") => self.stop(),
            ("POST", "/reset") => self.reset(body["discard"] == true),
            ("POST", "/copy") => Store::copy(&self.places.state).map(|run| json!({ "run": run })),
            ("POST", "/restore") => {
                self.stopped()?;
                let run = body["run"].as_u64().ok_or("manager.request_malformed")?;
                let save = Store::save_of(&self.places.state, run)?;
                let world = starting::load_with(&self.places.data, &save.users)?;
                Store::restore(&self.places.state, run, &world.zero_snapshot)
                    .map(|run| json!({ "run": run }))
            }
            ("POST", "/save/remove") => {
                let runs: Option<Vec<u64>> = body["runs"]
                    .as_array()
                    .and_then(|runs| runs.iter().map(Value::as_u64).collect());
                for run in runs.ok_or("manager.request_malformed")? {
                    Store::remove(&self.places.state, run)?;
                    // Its number may serve again.
                    self.saves.remove(&run);
                }
                Ok(json!({}))
            }
            ("POST", "/user") => users::set(
                &self.places.state,
                &starting::sources(&self.places.data)?,
                text("account"),
                text("vessel"),
                body["alone"] == true,
            )
            .map(|()| json!({})),
            ("POST", "/user/invitation") => self.invitation(text("account")),
            ("POST", "/user/invite") => {
                users::invite_again(&self.places.state, text("account")).map(|()| json!({}))
            }
            ("POST", "/user/remove") => {
                users::remove(&self.places.state, text("account")).map(|()| json!({}))
            }
            _ => Err("manager.request_unknown".to_owned()),
        }
    }

    /// Opens a new game. The one it replaces joins the saves, unless the page discards it and
    /// the present data no longer lets it be resumed: it would only be a save nobody can restore.
    fn reset(&mut self, discard: bool) -> Result<Value, String> {
        self.stopped()?;
        let state = self.places.state.clone();
        let users = users::for_new_run(&state)?;
        let world = starting::load_with(&self.places.data, &users)?;
        let current = Store::current(&state);
        if current.as_ref().is_ok_and(Option::is_none) {
            // No game yet: the first start opens it with these users.
            return Ok(json!({ "run": 1 }));
        }
        let run = Store::reset_with(&state, world.kernel, &world.zero_snapshot, &users)?;
        if let Ok(Some(old)) = current
            && discard
            && !self.fits(&old)
        {
            Store::remove(&state, old.run)?;
        }
        Ok(json!({ "run": run }))
    }

    /// Whether the server this manager started still runs.
    fn running(&mut self) -> bool {
        self.child
            .as_mut()
            .is_some_and(|child| matches!(child.try_wait(), Ok(None)))
    }

    /// Refuses while a server holds the run.
    fn stopped(&mut self) -> Result<(), String> {
        if self.running() || Store::in_use(&self.places.state) {
            return Err("world.persistence_in_use".to_owned());
        }
        Ok(())
    }

    fn log(&self) -> String {
        std::fs::read(self.places.folder.join("server.log"))
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
            .unwrap_or_default()
    }

    fn state(&mut self) -> Result<Value, String> {
        let running = self.running();
        let status = if running {
            self.listening = self.listening || self.log().contains(LISTENING);
            if self.listening {
                "running"
            } else {
                "starting"
            }
        } else if Store::in_use(&self.places.state) {
            // Started from a terminal: it is not for the manager to stop it.
            "elsewhere"
        } else {
            "stopped"
        };
        // The reason of a refused start, the last line the server wrote.
        let failure = self
            .child
            .as_mut()
            .and_then(|child| child.try_wait().ok().flatten())
            .filter(|exit| !exit.success())
            .and_then(|_| self.log().lines().last().map(str::to_owned));
        let files = starting::sources(&self.places.data)?;
        let accounts = starting_world::game_accounts(&files).map_err(|e| e.reason.to_owned())?;
        Ok(json!({
            "status": status,
            "network": running && self.network,
            "failure": failure,
            "users": self.told_users()?,
            // The account of the game file is that of this machine.
            "local_account": accounts.first(),
            // The invitations name this machine by its network, or by itself when it is closed.
            "address": format!("{}:{}", local_address(), self.places.port),
            "own_address": format!("127.0.0.1:{}", self.places.port),
        }))
    }

    /// What the invitation of a user holds after the address: `certificate#code`. Refused as long
    /// as the current game has no seat for that user: the server would let nobody in with it.
    fn invitation(&self, account: &str) -> Result<Value, String> {
        let state = &self.places.state;
        let seat = users::invited(state)?
            .into_iter()
            .find(|seat| seat.account == account)
            .ok_or("users.unknown")?;
        if !users::of_current_run(state)?
            .iter()
            .any(|seated| seated.account == account)
        {
            return Err("users.not_in_game".to_owned());
        }
        let certificate = Identity::kept(&self.identity())?.certificate_text();
        let code = seat.invitation.unwrap_or_default();
        Ok(json!({ "invitation": format!("{certificate}#{code}") }))
    }

    fn told_users(&self) -> Result<Vec<Value>, String> {
        Ok(users::planned(&self.places.state)?
            .into_iter()
            .map(|seat| {
                json!({
                    "account": seat.account,
                    "vessel": seat.vessel,
                    "establishment": seat.establishment,
                    "moored": seat.moored,
                    "alone": seat.alone,
                })
            })
            .collect())
    }

    fn identity(&self) -> PathBuf {
        self.places.folder.join("server.identity")
    }

    fn vessels(&self) -> Result<Value, String> {
        let offered = starting_world::offered_vessels(&starting::sources(&self.places.data)?)
            .map_err(|e| e.reason.to_owned())?;
        Ok(offered
            .into_iter()
            .map(|v| {
                json!({
                    "vessel": v.vessel,
                    "class": v.class,
                    "place": v.establishment,
                    "moored": v.moored,
                    "crew": v.crew,
                    "places": v.places,
                })
            })
            .collect())
    }

    /// Whether the present data still gives the zero state of `save`.
    fn fits(&mut self, save: &Save) -> bool {
        if !self
            .zero_hashes
            .iter()
            .any(|(users, _)| *users == save.users)
        {
            let hash = starting::load_with(&self.places.data, &save.users)
                .ok()
                .map(|world| world.zero_snapshot.state_hash().to_hex());
            self.zero_hashes.push((save.users.clone(), hash));
        }
        self.zero_hashes
            .iter()
            .any(|(users, hash)| *users == save.users && hash.as_ref() == Some(&save.zero_hash))
    }

    fn saves(&mut self) -> Result<Value, String> {
        let current = Store::current(&self.places.state)?;
        let mut saves = Vec::new();
        for run in Store::saves(&self.places.state)? {
            if !self.saves.contains_key(&run) {
                // A file that cannot be read is no save.
                let Ok(save) = Store::save_of(&self.places.state, run) else {
                    continue;
                };
                self.saves.insert(run, save);
            }
            if let Some(save) = self.saves.get(&run).cloned() {
                saves.push(self.told(&save)?);
            }
        }
        let current = match current {
            Some(run) => self.told(&run)?,
            None => Value::Null,
        };
        Ok(json!({ "current": current, "saves": saves }))
    }

    fn told(&mut self, save: &Save) -> Result<Value, String> {
        let time = world::read_time(&world::Layout::under(&self.places.data))
            .map_err(|_| "world.time_unreadable".to_owned())?;
        Ok(json!({
            "run": save.run,
            "world_ms": save.tick.saturating_mul(time.region_tick_ms),
            "written": save.written_s,
            "bytes": save.bytes,
            "users": save.users,
            "fits": self.fits(save),
        }))
    }

    /// Starts `server run` on the run folder, for this machine alone or for the others too.
    fn start(&mut self, network: bool) -> Result<Value, String> {
        self.stopped()?;
        let state = &self.places.state;
        let folder = &self.places.folder;
        std::fs::create_dir_all(state).map_err(|_| "manager.io")?;
        let seats = users::of_current_run(state)?;
        let mut files = starting::sources(&self.places.data)?;
        files.game = starting_world::with_users(&files.game, &users::seated(&seats))
            .map_err(|e| e.reason.to_owned())?;
        let accounts = starting_world::game_accounts(&files).map_err(|e| e.reason.to_owned())?;
        let mut enrolled = users::enrolments(state, &accounts)?;
        if network {
            // The device of this machine, that local play recognizes by itself.
            let own = std::fs::read_to_string(folder.join("device.pub")).unwrap_or_default();
            if let (Some(account), false) = (accounts.first(), own.trim().is_empty())
                && !enrolled.contains(own.trim())
            {
                enrolled
                    .push_str(&json!({ "account": account, "public_key": own.trim() }).to_string());
                enrolled.push('\n');
            }
        }
        let enrolments = state.join("enrolments.jsonl");
        std::fs::write(&enrolments, enrolled).map_err(|_| "manager.io")?;
        let log = File::create(folder.join("server.log")).map_err(|_| "manager.io")?;
        let errors = log.try_clone().map_err(|_| "manager.io")?;
        let mut command = Command::new(&self.program);
        command
            .arg("run")
            .arg("--data")
            .arg(&self.places.data)
            .arg("--state")
            .arg(state)
            .arg("--enrolments")
            .arg(&enrolments)
            .arg("--cert-out")
            .arg(folder.join("cert.der"))
            .arg("--identity")
            .arg(self.identity())
            .arg("--listen")
            .arg(format!(
                "{}:{}",
                if network { "0.0.0.0" } else { "127.0.0.1" },
                self.places.port
            ));
        if !network {
            command.arg("--local");
        }
        let child = command
            .stdin(Stdio::null())
            .stdout(log)
            .stderr(errors)
            .spawn()
            .map_err(|_| "manager.io")?;
        self.child = Some(child);
        self.network = network;
        self.listening = false;
        Ok(json!({}))
    }

    /// Stops the server this manager started, as Ctrl+C does: the world is saved first.
    fn stop(&mut self) -> Result<Value, String> {
        if !self.running() {
            return Err("manager.not_running".to_owned());
        }
        let Some(child) = self.child.as_mut() else {
            return Err("manager.not_running".to_owned());
        };
        Command::new("kill")
            .args(["-INT", &child.id().to_string()])
            .status()
            .map_err(|_| "manager.io")?;
        let clock = MonotonicClock::new();
        while Duration::from_millis(clock.now_ms()) < STOP_WAIT {
            if !matches!(child.try_wait(), Ok(None)) {
                return Ok(json!({}));
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        Err("manager.stop_pending".to_owned())
    }
}

/// The address of this machine on its network: that of the way out, on which nothing is sent
/// (192.0.2.1 is an address of documentation).
fn local_address() -> String {
    UdpSocket::bind("0.0.0.0:0")
        .and_then(|socket| {
            socket.connect("192.0.2.1:9")?;
            socket.local_addr()
        })
        .map_or_else(|_| "127.0.0.1".to_owned(), |at| at.ip().to_string())
}

/// Serves the page on `listener`, a loopback address.
pub fn serve(listener: &TcpListener, manager: Manager) -> Result<(), String> {
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let page = manager.places.data.join("tools/serveur/index.html");
    let manager = Arc::new(Mutex::new(manager));
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let manager = Arc::clone(&manager);
        let page = page.clone();
        std::thread::spawn(move || {
            // A page that goes away before its answer is not an error.
            let _ = exchange(stream, port, &page, &manager);
        });
    }
    Ok(())
}

fn exchange(
    mut stream: TcpStream,
    port: u16,
    page: &std::path::Path,
    manager: &Mutex<Manager>,
) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    let Some(request) = read_request(&mut stream)? else {
        return respond(&mut stream, 400, "text/plain", b"");
    };
    // Another site open in the same browser neither reads nor orders anything: the name it
    // reaches this address by, and the header it may not add, tell it from the page.
    let own_host = [format!("127.0.0.1:{port}"), format!("localhost:{port}")]
        .iter()
        .any(|host| request.header("host") == Some(host));
    let ordered = request.method != "POST" || request.header("x-sillage").is_some();
    if !own_host || !ordered {
        return respond(&mut stream, 403, "text/plain", b"");
    }
    if request.method == "GET" && request.path == "/" {
        return match std::fs::read(page) {
            Ok(text) => respond(&mut stream, 200, "text/html; charset=utf-8", &text),
            Err(_) => respond(&mut stream, 404, "text/plain", b"manager.page_missing"),
        };
    }
    let body = serde_json::from_str(&request.body).unwrap_or(Value::Null);
    let answer = manager
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .answer(&request.method, &request.path, &body)
        .unwrap_or_else(|refusal| json!({ "refusal": refusal }));
    respond(
        &mut stream,
        200,
        "application/json",
        answer.to_string().as_bytes(),
    )
}

struct Request {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: String,
}

impl Request {
    fn header(&self, name: &str) -> Option<&String> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value)
    }
}

fn read_request(stream: &mut TcpStream) -> std::io::Result<Option<Request>> {
    let mut bytes = Vec::new();
    let mut part = [0_u8; 4096];
    loop {
        if let Some(end) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&bytes[..end]).into_owned();
            let mut lines = head.lines();
            let mut first = lines.next().unwrap_or_default().split_whitespace();
            let mut request = Request {
                method: first.next().unwrap_or_default().to_owned(),
                path: first.next().unwrap_or_default().to_owned(),
                headers: lines
                    .filter_map(|line| line.split_once(':'))
                    .map(|(key, value)| (key.trim().to_owned(), value.trim().to_owned()))
                    .collect(),
                body: String::new(),
            };
            let length: usize = request
                .header("content-length")
                .and_then(|n| n.parse().ok())
                .unwrap_or(0);
            if length > REQUEST_BYTES {
                return Ok(None);
            }
            if bytes.len() >= end + 4 + length {
                request.body =
                    String::from_utf8_lossy(&bytes[end + 4..end + 4 + length]).into_owned();
                return Ok(Some(request));
            }
        }
        if bytes.len() > 2 * REQUEST_BYTES {
            return Ok(None);
        }
        let count = stream.read(&mut part)?;
        if count == 0 {
            return Ok(None);
        }
        bytes.extend_from_slice(&part[..count]);
    }
}

fn respond(stream: &mut TcpStream, code: u16, kind: &str, body: &[u8]) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {code} \r\nContent-Type: {kind}\r\nContent-Length: {}\r\n\
         Cache-Control: no-store\r\nX-Frame-Options: DENY\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(body)
}
