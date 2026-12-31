//! Durable starting-world FactLog and explicit reset to the same zero state.

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use kernel::{DeclaredFact, EntityId, FactLog, FactPayload, Kernel, KernelSnapshot, TypeRef};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::users::Seat;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SavedRun {
    version: u32,
    run: u64,
    zero_hash: String,
    head: String,
    facts: Vec<String>,
    clean_tick: Option<u64>,
    /// Optional sub-tick clock anchor for a clean shutdown. Older saves omit it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    clean_world_ms: Option<u64>,
    /// The users the run was opened with: the zero state depends on them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    users: Vec<Seat>,
}

impl SavedRun {
    /// The accounts given a character by a fact: the zero state holds none for those of the
    /// start.
    fn arrivals(&self) -> Vec<String> {
        self.facts
            .iter()
            .filter(|fact| fact.contains("\"account\":"))
            .filter_map(|fact| serde_json::from_str::<Value>(fact).ok())
            .filter_map(|fact| fact["payload"]["account"].as_str().map(str::to_owned))
            .collect()
    }

    /// The tick the run resumes at.
    fn tick(&self) -> u64 {
        self.clean_tick.unwrap_or_else(|| {
            self.facts
                .last()
                .and_then(|fact| serde_json::from_str::<Value>(fact).ok())
                .and_then(|fact| fact["tick"].as_u64())
                .unwrap_or(0)
        })
    }
}

/// What the manager of the server is told of a save.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Save {
    pub run: u64,
    pub zero_hash: String,
    pub tick: u64,
    pub users: Vec<Seat>,
    /// The accounts that joined it since, in their order.
    pub arrivals: Vec<String>,
    /// The date of its file, in seconds of the Unix time.
    pub written_s: u64,
    /// The size of its file.
    pub bytes: u64,
}

pub struct Store {
    root: PathBuf,
    run: u64,
    users: Vec<Seat>,
    zero_hash: String,
    resume_world_ms: Option<u64>,
    _lock: File,
}

impl Store {
    /// Opens the current run, or creates one from the newly imported zero state.
    pub fn open(
        root: &Path,
        zero: Kernel,
        snapshot: &KernelSnapshot,
    ) -> Result<(Self, Kernel, u64), String> {
        Self::open_with(root, zero, snapshot, &[])
    }

    /// As [`Store::open`], for a zero state imported with the seats of `users`.
    pub fn open_with(
        root: &Path,
        zero: Kernel,
        snapshot: &KernelSnapshot,
        users: &[Seat],
    ) -> Result<(Self, Kernel, u64), String> {
        fs::create_dir_all(root).map_err(|_| "world.persistence_io".to_owned())?;
        let lock = lock_run(root)?;
        recover_reset(root)?;
        let current = root.join("current.json");
        let zero_hash = snapshot.state_hash().to_hex();
        if !current.exists() {
            let has_archive = root.join("archives").exists()
                && fs::read_dir(root.join("archives"))
                    .map_err(|_| "world.persistence_io")?
                    .next()
                    .is_some();
            if has_archive || root.join("current.tmp").exists() {
                return Err("world.persistence_missing".to_owned());
            }
            let store = Store {
                root: root.to_owned(),
                run: 1,
                users: users.to_vec(),
                zero_hash,
                resume_world_ms: None,
                _lock: lock,
            };
            store.save(zero.fact_log(), None)?;
            return Ok((store, zero, 0));
        }
        let saved = read_run(&current)?;
        if saved.version != 1 || saved.run == 0 {
            return Err("world.persistence_version".to_owned());
        }
        if saved.zero_hash != zero_hash {
            return Err("world.zero_state_mismatch".to_owned());
        }
        let base = zero.fact_log();
        if saved.facts.len() < base.len() {
            return Err("world.persistence_prefix".to_owned());
        }
        for (recorded, fact) in saved.facts.iter().zip(base.iter()) {
            if recorded.as_bytes()
                != fact
                    .canonical_bytes()
                    .map_err(|_| "world.persistence_canonical")?
            {
                return Err("world.persistence_prefix".to_owned());
            }
        }
        let mut log = base.clone();
        for recorded in saved.facts.iter().skip(base.len()) {
            import_fact(&mut log, recorded)?;
        }
        if log.head().to_hex() != saved.head {
            return Err("world.persistence_head".to_owned());
        }
        log.verify()
            .map_err(|_| "world.persistence_chain".to_owned())?;
        let last = log.facts().last().map_or(0, |fact| fact.tick());
        if saved.clean_tick.is_some_and(|tick| tick < last) {
            return Err("world.persistence_tick".to_owned());
        }
        let resumed = saved.clean_tick.unwrap_or(last);
        let resume_world_ms = saved.clean_world_ms;
        let expected_head = log.head();
        let kernel = Kernel::restore(snapshot, log, expected_head)
            .map_err(|_| "world.persistence_replay".to_owned())?;
        Ok((
            Store {
                root: root.to_owned(),
                run: saved.run,
                users: saved.users,
                zero_hash,
                resume_world_ms,
                _lock: lock,
            },
            kernel,
            resumed,
        ))
    }

    /// Atomically replaces the persisted FactLog. `clean_tick` is present only at clean stop.
    pub fn save(&self, log: &FactLog, clean_tick: Option<u64>) -> Result<(), String> {
        self.save_at(log, clean_tick, None)
    }

    pub fn resume_world_ms(&self) -> Option<u64> {
        self.resume_world_ms
    }

    pub fn save_at(
        &self,
        log: &FactLog,
        clean_tick: Option<u64>,
        clean_world_ms: Option<u64>,
    ) -> Result<(), String> {
        let facts = log
            .iter()
            .map(|fact| {
                fact.canonical_bytes()
                    .map_err(|_| "world.persistence_canonical".to_owned())
                    .and_then(|bytes| {
                        String::from_utf8(bytes)
                            .map_err(|_| "world.persistence_canonical".to_owned())
                    })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let saved = SavedRun {
            version: 1,
            run: self.run,
            zero_hash: self.zero_hash.clone(),
            head: log.head().to_hex(),
            facts,
            clean_tick,
            clean_world_ms,
            users: self.users.clone(),
        };
        atomic_write(
            &self.root.join("current.json"),
            &serde_json::to_vec(&saved).map_err(|_| "world.persistence_canonical")?,
        )
    }

    /// Archives the old run and opens a new one at T0. Only called by the offline command.
    pub fn reset(root: &Path, zero: Kernel, snapshot: &KernelSnapshot) -> Result<u64, String> {
        Self::reset_with(root, zero, snapshot, &[])
    }

    /// As [`Store::reset`], for a zero state imported with the seats of `users`.
    pub fn reset_with(
        root: &Path,
        zero: Kernel,
        snapshot: &KernelSnapshot,
        users: &[Seat],
    ) -> Result<u64, String> {
        fs::create_dir_all(root).map_err(|_| "world.persistence_io".to_owned())?;
        let _lock = lock_run(root)?;
        recover_reset(root)?;
        let current = root.join("current.json");
        if !current.exists() {
            return Err("world.persistence_missing".to_owned());
        }
        // An explicit reset archives the previous run even if its zero state differs from the
        // current data. Ordinary resume still refuses such a mismatch.
        let old = read_run(&current)?;
        if old.version != 1 || old.run == 0 {
            return Err("world.persistence_version".to_owned());
        }
        let facts = zero
            .fact_log()
            .iter()
            .map(|fact| {
                String::from_utf8(fact.canonical_bytes().expect("canonical zero state"))
                    .expect("UTF-8")
            })
            .collect();
        let next = SavedRun {
            version: 1,
            run: next_run(root, &old)?,
            zero_hash: snapshot.state_hash().to_hex(),
            head: zero.fact_log().head().to_hex(),
            facts,
            clean_tick: None,
            clean_world_ms: None,
            users: users.to_vec(),
        };
        replace_run(root, &old, &next)?;
        Ok(next.run)
    }

    /// Copies the current run among the saves, under a number of its own. The server may be
    /// running: it replaces the file of its run as a whole.
    pub fn copy(root: &Path) -> Result<u64, String> {
        let current = root.join("current.json");
        if !current.exists() {
            return Err("world.persistence_missing".to_owned());
        }
        let mut copy = read_run(&current)?;
        copy.run = next_run(root, &copy)?;
        fs::create_dir_all(root.join("archives")).map_err(|_| "world.persistence_io".to_owned())?;
        atomic_write(
            &archive_of(root, copy.run),
            &serde_json::to_vec(&copy).map_err(|_| "world.persistence_canonical")?,
        )?;
        Ok(copy.run)
    }

    /// Archives the current run and resumes the save `run`, which stays among the saves. The
    /// zero state is the one the present data gives with the users of the save. Only called by
    /// the offline command.
    pub fn restore(root: &Path, run: u64, snapshot: &KernelSnapshot) -> Result<u64, String> {
        let _lock = lock_run(root)?;
        recover_reset(root)?;
        let old = read_run(&root.join("current.json"))?;
        let mut next = read_run(&archive_of(root, run))?;
        if next.version != 1 || old.version != 1 {
            return Err("world.persistence_version".to_owned());
        }
        if next.zero_hash != snapshot.state_hash().to_hex() {
            return Err("world.zero_state_mismatch".to_owned());
        }
        next.run = next_run(root, &old)?;
        replace_run(root, &old, &next)?;
        Ok(next.run)
    }

    /// The current run, or none before the first start.
    pub fn current(root: &Path) -> Result<Option<Save>, String> {
        let path = root.join("current.json");
        if path.exists() {
            describe(&path).map(Some)
        } else {
            Ok(None)
        }
    }

    /// The save of the number `run`.
    pub fn save_of(root: &Path, run: u64) -> Result<Save, String> {
        describe(&archive_of(root, run))
    }

    /// The numbers of the saves, the latest first.
    pub fn saves(root: &Path) -> Result<Vec<u64>, String> {
        let folder = root.join("archives");
        if !folder.exists() {
            return Ok(Vec::new());
        }
        let mut runs: Vec<u64> = fs::read_dir(folder)
            .map_err(|_| "world.persistence_io")?
            .filter_map(|entry| {
                let name = entry.ok()?.file_name().into_string().ok()?;
                name.strip_prefix("run-")?
                    .strip_suffix(".json")?
                    .parse()
                    .ok()
            })
            .collect();
        runs.sort_unstable_by(|a, b| b.cmp(a));
        Ok(runs)
    }

    /// Deletes the save `run`; the current run is no save. The server may be running: it reads
    /// no save.
    pub fn remove(root: &Path, run: u64) -> Result<(), String> {
        fs::remove_file(archive_of(root, run)).map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => "world.persistence_save_unknown".to_owned(),
            _ => "world.persistence_io".to_owned(),
        })
    }

    /// Whether a server holds the run folder.
    pub fn in_use(root: &Path) -> bool {
        root.exists() && lock_run(root).is_err_and(|e| e == "world.persistence_in_use")
    }

    pub fn run_id(&self) -> u64 {
        self.run
    }
}

fn lock_run(root: &Path) -> Result<File, String> {
    let lock = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(root.join(".lock"))
        .map_err(|_| "world.persistence_io".to_owned())?;
    lock.try_lock()
        .map_err(|_| "world.persistence_in_use".to_owned())?;
    Ok(lock)
}

fn archive_of(root: &Path, run: u64) -> PathBuf {
    root.join("archives").join(format!("run-{run}.json"))
}

/// A number no run of the folder has had, `current` and the saves included.
fn next_run(root: &Path, current: &SavedRun) -> Result<u64, String> {
    Store::saves(root)?
        .first()
        .copied()
        .unwrap_or(0)
        .max(current.run)
        .checked_add(1)
        .ok_or_else(|| "world.persistence_run_overflow".to_owned())
}

/// Archives the current run `old`, then puts `next` in its place, in steps a stop between two
/// of them does not lose ([`recover_reset`]).
fn replace_run(root: &Path, old: &SavedRun, next: &SavedRun) -> Result<(), String> {
    let current = root.join("current.json");
    let next_path = root.join("reset-next.json");
    atomic_write(
        &next_path,
        &serde_json::to_vec(next).map_err(|_| "world.persistence_canonical")?,
    )?;
    fs::create_dir_all(root.join("archives")).map_err(|_| "world.persistence_io".to_owned())?;
    let archive = archive_of(root, old.run);
    if archive.exists() {
        return Err("world.persistence_archive_exists".to_owned());
    }
    fs::rename(&current, archive).map_err(|_| "world.persistence_io".to_owned())?;
    sync_directory(root)?;
    sync_directory(&root.join("archives"))?;
    fs::rename(&next_path, &current).map_err(|_| "world.persistence_io".to_owned())?;
    sync_directory(root)
}

fn describe(path: &Path) -> Result<Save, String> {
    let file = fs::metadata(path).map_err(|_| "world.persistence_io")?;
    let written_s = file
        .modified()
        .map_err(|_| "world.persistence_io")?
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let saved = read_run(path)?;
    Ok(Save {
        run: saved.run,
        tick: saved.tick(),
        arrivals: saved.arrivals(),
        zero_hash: saved.zero_hash,
        users: saved.users,
        written_s,
        bytes: file.len(),
    })
}

fn read_run(path: &Path) -> Result<SavedRun, String> {
    serde_json::from_slice(&fs::read(path).map_err(|_| "world.persistence_io")?)
        .map_err(|_| "world.persistence_format".to_owned())
}

pub(crate) fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let temp = path.with_extension("tmp");
    let mut file = File::create(&temp).map_err(|_| "world.persistence_io")?;
    file.write_all(bytes).map_err(|_| "world.persistence_io")?;
    file.sync_all().map_err(|_| "world.persistence_io")?;
    fs::rename(&temp, path).map_err(|_| "world.persistence_io")?;
    sync_directory(path.parent().ok_or("world.persistence_io")?)
}

fn sync_directory(path: &Path) -> Result<(), String> {
    File::open(path)
        .and_then(|file| file.sync_all())
        .map_err(|_| "world.persistence_io".to_owned())
}

fn recover_reset(root: &Path) -> Result<(), String> {
    let next = root.join("reset-next.json");
    if !next.exists() {
        return Ok(());
    }
    if root.join("current.json").exists() {
        fs::remove_file(next).map_err(|_| "world.persistence_io".to_owned())?;
    } else {
        fs::rename(next, root.join("current.json"))
            .map_err(|_| "world.persistence_io".to_owned())?;
        sync_directory(root)?;
    }
    Ok(())
}

fn import_fact(log: &mut FactLog, recorded: &str) -> Result<(), String> {
    let value: Value = serde_json::from_str(recorded).map_err(|_| "world.persistence_format")?;
    let field = |key| value.get(key).ok_or("world.persistence_format".to_owned());
    let fact_type = field("type")?.as_str().ok_or("world.persistence_format")?;
    let version = u32::try_from(
        field("type_version")?
            .as_u64()
            .ok_or("world.persistence_format")?,
    )
    .map_err(|_| "world.persistence_format")?;
    let tick = field("tick")?.as_u64().ok_or("world.persistence_format")?;
    let executor = match field("executor")? {
        Value::Null => None,
        v => Some(EntityId(v.as_u64().ok_or("world.persistence_format")?)),
    };
    let causation = field("causation_id")?.as_str().map(str::to_owned);
    let produced = field("produced_by")?;
    let (intent_id, rule) = match produced {
        Value::Null => (None, None),
        Value::String(id) => (Some(id.clone()), None),
        Value::Object(object) => {
            if object.get("kind").and_then(Value::as_str) != Some("rule") {
                return Err("world.persistence_format".to_owned());
            }
            (
                None,
                Some((
                    object
                        .get("key")
                        .and_then(Value::as_str)
                        .ok_or("world.persistence_format")?
                        .to_owned(),
                    object
                        .get("version")
                        .and_then(Value::as_u64)
                        .ok_or("world.persistence_format")?,
                )),
            )
        }
        _ => return Err("world.persistence_format".to_owned()),
    };
    let payload =
        match FactPayload::deserialize_typed(fact_type, version, field("payload")?.clone()) {
            Ok(payload) => payload,
            Err(_) => {
                // The chained hashes and the replay prove that the kernel wrote this fact: no list
                // of the types it declares itself is kept here, it would go stale.
                let fields = serde_json::from_value(field("payload")?.clone())
                    .map_err(|_| "world.persistence_payload")?;
                FactPayload::Declared(DeclaredFact {
                    fact: TypeRef {
                        name: fact_type.to_owned(),
                        version,
                    },
                    fields,
                })
            }
        };
    let fact = log
        .append_recorded(tick, executor, causation, intent_id, rule, payload)
        .map_err(|_| "world.persistence_chain".to_owned())?;
    if fact
        .canonical_bytes()
        .map_err(|_| "world.persistence_canonical")?
        != recorded.as_bytes()
    {
        return Err("world.persistence_envelope".to_owned());
    }
    Ok(())
}
