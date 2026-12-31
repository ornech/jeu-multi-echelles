//! The `server` command: `enroll` appends a device, `run` serves the starting world over TLS.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use clap::{Parser, Subcommand};
use server::clock::ResumedClock;
use server::connection::Server;
use server::entropy::SystemEntropy;
use server::identity::Identity;
use server::logging::{Category, Level, LogSetting, Logs};
use server::manager::{LISTENING, Manager, Places};
use server::persistence::Store;
use server::starting::StartingWorld;
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;

/// The game server of Sillage: serves the starting world to enrolled devices over TLS and
/// WebSocket.
#[derive(Parser)]
#[command(
    name = "server",
    about = "Game server: serves the starting world to enrolled devices over TLS and WebSocket.",
    long_about = "Game server: serves the starting world to enrolled devices over TLS and WebSocket.

`server enroll` records the public key of a device for an account, then
`server run` loads or resumes the world and serves it. `server reset` archives the current run
and starts a new one at T0 while the server is stopped. Every refusal is written on the error output as a
stable reason, and the command exits with status 1.

Local play on this machine, nothing to set up (the client makes its key in ~/.sillage/):
  server run --local

Typical session for other devices (the key comes from `client keygen`):
  server enroll --enrolments enrol.jsonl --account compte-test --public-key <KEY>
  server run --data . --enrolments enrol.jsonl --cert-out cert.der",
    after_help = "Run `server help <COMMAND>` or `server <COMMAND> --help` for the options of a command."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Records one device of an account in the enrollment file, and does nothing else.
    #[command(
        long_about = "Records one device of an account in the enrollment file, and does \
nothing else: no world is loaded, nothing is opened on the network.

The file holds one JSON line {\"account\", \"public_key\"} per device, public data only; it is
created if absent. A key that is not a valid public key is refused before anything is written.
The account must control a character of the world when `server run` starts, otherwise the start
is refused (auth.unknown_account): the accounts of the starting world are those of
data/monde-depart/partie.toml."
    )]
    Enroll {
        /// Account the device belongs to: an opaque identifier, never sent to a client
        /// (for instance `compte-test`, the account of data/monde-depart/partie.toml).
        #[arg(long, value_name = "ACCOUNT")]
        account: String,
        /// Public key of the device, as `client keygen` prints it (Ed25519, base64url).
        #[arg(long, value_name = "KEY")]
        public_key: String,
        /// Enrollment file to append to (one JSON line per device), created if absent.
        #[arg(long, value_name = "FILE")]
        enrolments: PathBuf,
    },
    /// Loads the starting world and serves it over TLS and WebSocket.
    #[command(
        long_about = "Loads the starting world and serves it over TLS and WebSocket.

Start-up, in order; any refusal stops the command before it listens:
  1. reads data/monde-depart/ and data/catalogue/ under --data, develops the starting world
     with the root of data/monde-depart/partie.toml, gives each account of that file a crew
     member of a vessel moored at its establishment or holding near it (key situation),
     and imports the zero state;
  2. writes on the error output, as [world] lines, the data that was not loaded;
  3. reads --enrolments: every enrolled account must control a character;
  4. writes the self-signed certificate to --cert-out, then listens on --listen.

The time of the world (k and the duration of a region tick) is read from
data/monde-reference/parametres/temps.json (provisional). A first run starts at tick 0;
later starts resume the saved run. The world clock stops with the server. The FactLog is saved
under ~/.sillage/world for --local, otherwise DATA/.sillage-world, or under --state when given.
While the server runs, the world advances by
itself at each region tick, without any intent; an error of that advance stops the server.

Exit status: 0 when the server stops normally, 1 on a refusal (reason on the error output).",
        after_help = "Example:
  server run --data . --enrolments enrol.jsonl --cert-out cert.der --log type=world,auth"
    )]
    Run {
        /// Repository root holding data/catalogue/, data/monde-depart/, schemas/ and regles/.
        #[arg(long, value_name = "DIR", default_value = ".")]
        data: PathBuf,
        /// Durable run folder (defaults to ~/.sillage/world for --local, otherwise DATA/.sillage-world).
        #[arg(long, value_name = "DIR")]
        state: Option<PathBuf>,
        /// Local play on this machine: recognizes the device key the client keeps in
        /// ~/.sillage/, for the first account of the game file, and writes the certificate there.
        /// Listens on a loopback address only.
        #[arg(long)]
        local: bool,
        /// Not supported: the starting world is read from the files only. Given, the start is
        /// refused with world.database_not_supported.
        #[arg(long, value_name = "FILE")]
        pg_config: Option<PathBuf>,
        /// Address and port to listen on (TLS, then WebSocket).
        #[arg(long, value_name = "ADDRESS:PORT", default_value = "127.0.0.1:8443")]
        listen: String,
        /// Enrollment file written by `server enroll`. Read once at start-up; an absent file
        /// means no device is enrolled. Required without --local.
        #[arg(long, value_name = "FILE", required_unless_present = "local")]
        enrolments: Option<PathBuf>,
        /// Where the self-signed certificate (DER) is written at each start, for the client to
        /// trust (`client --trust`). A new certificate is made at each start. Required without
        /// --local, which writes it to ~/.sillage/cert.der.
        #[arg(long, value_name = "FILE", required_unless_present = "local")]
        cert_out: Option<PathBuf>,
        /// Private file that keeps the certificate and its key from one start to the next, made
        /// at first use. Without it, a new certificate is made at each start.
        #[arg(long, value_name = "FILE")]
        identity: Option<PathBuf>,
        /// Local-only declarative navigation profile file.
        #[arg(long, value_name = "FILE", requires = "nav_profile")]
        navigation_profiles: Option<PathBuf>,
        /// Local-only navigation profile identifier.
        #[arg(long, value_name = "ID", requires = "navigation_profiles")]
        nav_profile: Option<String>,
        /// Terminal logs on the error output, one [type] line per event. Repeatable; later
        /// settings override earlier ones.
        ///
        /// Types: network, auth, query, intent-received, fact-emitted, world; `all` for every
        /// type; `error` raises every type to at least the error level.
        /// Levels: off, error, info, debug (default when level= is omitted).
        /// Without --log: network, auth, query and world at info; intent-received and
        /// fact-emitted off. A bare --log enables every type at debug.
        ///
        /// Examples: --log type=world  --log type=auth,query,level=info  --log type=all,level=off
        #[arg(long, num_args = 0..=1, default_missing_value = "type=debug",
              value_name = "type=NAME[,NAME...][,level=LEVEL]", verbatim_doc_comment)]
        log: Vec<LogSetting>,
    },
    /// Archives the current run and starts a fresh one at T0. The server must be stopped.
    Reset {
        #[arg(long, value_name = "DIR", default_value = ".")]
        data: PathBuf,
        #[arg(long)]
        local: bool,
        #[arg(long, value_name = "DIR")]
        state: Option<PathBuf>,
    },
    /// Opens the management page of the server of this machine.
    #[command(
        long_about = "Opens the management page of the server of this machine, on a loopback address: start
and stop, new game, copy and restoration of a save, users with their vessels and devices.

The server it starts stops with it. Everything is kept in ~/.sillage/."
    )]
    Manage {
        #[arg(long, value_name = "DIR", default_value = ".")]
        data: PathBuf,
        /// Durable run folder (defaults to ~/.sillage/world).
        #[arg(long, value_name = "DIR")]
        state: Option<PathBuf>,
        /// Address and port of the page, loopback only.
        #[arg(long, value_name = "ADDRESS:PORT", default_value = "127.0.0.1:8788")]
        page: String,
        /// Port of the game server.
        #[arg(long, value_name = "PORT", default_value_t = 8443)]
        port: u16,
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
            state,
            local,
            pg_config,
            listen,
            enrolments,
            cert_out,
            identity,
            navigation_profiles,
            nav_profile,
            log,
        } => run(
            data,
            state,
            pg_config,
            listen,
            Access {
                local,
                enrolments,
                cert_out,
                identity,
            },
            navigation_profiles,
            nav_profile,
            Logs::from_settings(log),
        ),
        Command::Reset { data, local, state } => reset(data, local, state),
        Command::Manage {
            data,
            state,
            page,
            port,
        } => manage(data, state, &page, port),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

/// Who may connect, and where the certificate goes.
struct Access {
    local: bool,
    enrolments: Option<PathBuf>,
    cert_out: Option<PathBuf>,
    identity: Option<PathBuf>,
}

/// The folder of local play (`specs/noyau/connexion-locale.md`, section 3.1).
fn local_folder() -> Result<PathBuf, String> {
    let home = std::env::var_os("HOME").ok_or_else(|| "server.home_missing".to_owned())?;
    let folder = PathBuf::from(home).join(".sillage");
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    Ok(folder)
}

fn is_loopback(listen: &str) -> bool {
    listen
        .parse::<std::net::SocketAddr>()
        .is_ok_and(|a| a.ip().is_loopback())
        || listen.starts_with("localhost:")
}

fn state_folder(
    data: &std::path::Path,
    state: Option<PathBuf>,
    local: bool,
    folder: Option<&PathBuf>,
) -> PathBuf {
    state.unwrap_or_else(|| {
        if local {
            folder.expect("local folder").join("world")
        } else {
            data.join(".sillage-world")
        }
    })
}

fn reset(data: PathBuf, local: bool, state: Option<PathBuf>) -> Result<(), String> {
    let folder = if local { Some(local_folder()?) } else { None };
    let state = state_folder(&data, state, local, folder.as_ref());
    let users = server::users::for_new_run(&state)?;
    let starting = server::starting::load_with(&data, &users)?;
    let run = Store::reset_with(&state, starting.kernel, &starting.zero_snapshot, &users)?;
    eprintln!("world.reset_complete run={run} tick=0");
    Ok(())
}

fn manage(data: PathBuf, state: Option<PathBuf>, page: &str, port: u16) -> Result<(), String> {
    if !is_loopback(page) {
        return Err("server.local_not_loopback".to_owned());
    }
    let folder = local_folder()?;
    let state = state_folder(&data, state, true, Some(&folder));
    let listener = std::net::TcpListener::bind(page).map_err(|e| e.to_string())?;
    eprintln!("manager.listening http://{page}/");
    server::manager::serve(
        &listener,
        Manager::new(Places {
            data,
            state,
            folder,
            port,
        }),
    )
}

fn run(
    data: PathBuf,
    state: Option<PathBuf>,
    pg_config: Option<PathBuf>,
    listen: String,
    access: Access,
    navigation_profiles: Option<PathBuf>,
    nav_profile: Option<String>,
    logs: Logs,
) -> Result<(), String> {
    if access.local && !is_loopback(&listen) {
        return Err("server.local_not_loopback".to_owned());
    }
    let folder = if access.local {
        Some(local_folder()?)
    } else {
        None
    };
    let cert_out = match (&access.cert_out, &folder) {
        (Some(path), _) => path.clone(),
        (None, Some(folder)) => folder.join("cert.der"),
        (None, None) => return Err("server.cert_out_missing".to_owned()),
    };
    logs.write(
        Category::World,
        Level::Debug,
        format_args!("Chargement du monde"),
    );
    if pg_config.is_some() {
        return Err("world.database_not_supported".to_owned());
    }
    if (navigation_profiles.is_some() || nav_profile.is_some()) && !access.local {
        return Err("navigation_profiles.local_only".to_owned());
    }
    let route_diagnostics = std::env::var("SILLAGE_NAV_ROUTE_DECISIONS").as_deref() == Ok("1");
    if route_diagnostics && !access.local {
        return Err("navigation.route_decisions.local_only".to_owned());
    }
    let state = state_folder(&data, state, access.local, folder.as_ref());
    let users = server::users::of_current_run(&state)?;
    // k and the region tick duration are world data, not options.
    let StartingWorld {
        kernel,
        zero_snapshot,
        time,
        notices,
        accounts,
        layouts,
        items,
    } = server::starting::load_with(&data, &users)?;
    let (store, mut kernel, reached) = Store::open_with(&state, kernel, &zero_snapshot, &users)?;
    if access.local && std::env::var_os("SILLAGE_REPAIR_OVERDUE_FLIGHTS").is_some() {
        let repaired = kernel.reschedule_overdue_flights(reached);
        let mut report = String::from("vessel_id,old_due_tick,new_due_tick,destination_id\n");
        for (vessel, old, new, destination) in &repaired {
            report.push_str(&format!("{vessel},{old},{new},{destination}\n"));
            logs.write(Category::World, Level::Info, format_args!(
                "navigation.overdue_flight vessel={vessel} old={old} new={new} destination={destination}"
            ));
        }
        std::fs::write(state.join("overdue-flights-recovery.csv"), report)
            .map_err(|error| error.to_string())?;
    }
    if let (Some(path), Some(id)) = (navigation_profiles.as_deref(), nav_profile.as_deref()) {
        let active = server::navigation::load(path, id)?;
        kernel.set_ground_profile(
            active.id.clone(),
            active.clearance_percent,
            active.kinematics,
        );
        logs.write(
            Category::World,
            Level::Info,
            format_args!(
                "navigation.profile id={} clearance={} braking_m={} final_m={} entry_speed_um_s={} held_thrust_tenths={}",
                active.id,
                active.clearance_percent,
                active.kinematics.braking_distance_nm / 1_000_000_000,
                active.kinematics.final_distance_nm / 1_000_000_000,
                active.kinematics.final_entry_speed_um_s,
                active.kinematics.held_thrust_tenths
            ),
        );
        let journal = state.join("navigation-profile.csv");
        let row = format!(
            "{},{},{},{},{:.6},{}\n",
            active.id,
            active.clearance_percent,
            active.kinematics.braking_distance_nm / 1_000_000_000,
            active.kinematics.final_distance_nm / 1_000_000_000,
            active.kinematics.final_entry_speed_um_s as f64 / 1_000_000.0,
            active.kinematics.held_thrust_tenths
        );
        if !journal.exists() {
            std::fs::write(
                &journal,
                format!("profile_id,clearance_percent,braking_distance_m,final_distance_m,final_entry_speed_m_s,held_thrust_tenths\n{row}"),
            )
            .map_err(|e| e.to_string())?;
        } else {
            use std::io::Write;
            let mut file = std::fs::OpenOptions::new()
                .append(true)
                .open(&journal)
                .map_err(|e| e.to_string())?;
            file.write_all(row.as_bytes()).map_err(|e| e.to_string())?;
        }
    }
    for notice in notices {
        logs.write(Category::World, Level::Info, format_args!("{notice}"));
    }
    // An enrolled account must control a character of the world: otherwise the start is refused.
    let mut enrolments = match &access.enrolments {
        Some(path) => {
            server::enrollment::load_for_world(path, &kernel).map_err(|e| e.to_string())?
        }
        None => server::enrollment::Enrollments::empty(),
    };
    if let Some(folder) = &folder {
        let account = accounts
            .first()
            .cloned()
            .ok_or_else(|| "server.local_no_account".to_owned())?;
        enrolments = enrolments.with_local_device(folder.join("device.pub"), account);
    }
    let clock = if let Some(world_ms) = store.resume_world_ms() {
        if world_ms / time.region_tick_ms != reached {
            return Err("world.persistence_time".to_owned());
        }
        ResumedClock::from_world_ms(world_ms, time.k)?
    } else {
        ResumedClock::new(reached, time.k, time.region_tick_ms)?
    };
    let server = Server::with_restored_world_and_layouts(
        enrolments,
        Arc::new(clock),
        Box::new(SystemEntropy),
        Box::new(kernel),
        time,
        Some(store),
        reached,
        Some(layouts),
        items,
    );
    if route_diagnostics {
        server.enable_local_route_diagnostics();
        logs.write(
            Category::World,
            Level::Info,
            format_args!("navigation.route_decisions enabled (local, ephemeral)"),
        );
    }
    let identity = match &access.identity {
        Some(path) => Identity::kept(path)?,
        None => Identity::generate()?,
    };
    let config = protocol::server_config(
        vec![identity.certificate.clone().into()],
        identity.key.try_into().map_err(|_| "key".to_owned())?,
    )
    .map_err(|e| format!("{e:?}"))?;
    let acceptor = TlsAcceptor::from(config);
    let runtime = tokio::runtime::Runtime::new().map_err(|e| e.to_string())?;
    runtime.block_on(async move {
        let listener = TcpListener::bind(&listen)
            .await
            .map_err(|e| e.to_string())?;
        // Written once the address is ours: a server that cannot listen leaves the certificate
        // of the one already running in place.
        std::fs::write(&cert_out, &identity.certificate).map_err(|e| e.to_string())?;
        logs.write(
            Category::World,
            Level::Info,
            format_args!("{LISTENING} {listen}"),
        );
        // The world advances by itself; an error of the advance stops the server
        // (specs/noyau/avance-du-monde.md, section 3.4).
        let advance = server::advance::run(Arc::clone(&server), logs);
        let arrivals = server::arrivals::run(Arc::clone(&server), data, state, logs);
        let observatory = if access.local {
            Some(
                TcpListener::bind(
                    std::env::var("SILLAGE_OBSERVATORY_LISTEN")
                        .unwrap_or_else(|_| "127.0.0.1:8787".to_owned()),
                )
                .await
                .map_err(|e| e.to_string())?,
            )
        } else {
            None
        };
        let result = tokio::select! {
            served = server::net::serve_with_logs(listener, acceptor, Arc::clone(&server), logs) => served,
            advanced = advance => advanced,
            arrived = arrivals => arrived,
            observed = async {
                match observatory {
                    Some(listener) => server::observatory::serve(listener, Arc::clone(&server)).await,
                    None => std::future::pending::<Result<(), String>>().await,
                }
            } => observed,
            stopped = tokio::signal::ctrl_c() => {
                stopped.map_err(|e| e.to_string())?;
                Ok(())
            },
        };
        if result.is_ok() {
            server.save_clean_tick()?;
        }
        result
    })
}
