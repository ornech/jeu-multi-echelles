//! Durable starting-world FactLog and explicit reset to the same zero state.

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use kernel::{DeclaredFact, EntityId, FactLog, FactPayload, Kernel, KernelSnapshot, TypeRef};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SavedRun {
    version: u32,
    run: u64,
    zero_hash: String,
    head: String,
    facts: Vec<String>,
    clean_tick: Option<u64>,
}

pub struct Store {
    root: PathBuf,
    run: u64,
    zero_hash: String,
    _lock: File,
}

impl Store {
    /// Opens the current run, or creates one from the newly imported zero state.
    pub fn open(
        root: &Path,
        zero: Kernel,
        snapshot: &KernelSnapshot,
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
                zero_hash,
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
        let expected_head = log.head();
        let kernel = Kernel::restore(snapshot, log, expected_head)
            .map_err(|_| "world.persistence_replay".to_owned())?;
        Ok((
            Store {
                root: root.to_owned(),
                run: saved.run,
                zero_hash,
                _lock: lock,
            },
            kernel,
            resumed,
        ))
    }

    /// Atomically replaces the persisted FactLog. `clean_tick` is present only at clean stop.
    pub fn save(&self, log: &FactLog, clean_tick: Option<u64>) -> Result<(), String> {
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
        };
        atomic_write(
            &self.root.join("current.json"),
            &serde_json::to_vec(&saved).map_err(|_| "world.persistence_canonical")?,
        )
    }

    /// Archives the old run and opens a new one at T0. Only called by the offline command.
    pub fn reset(root: &Path, zero: Kernel, snapshot: &KernelSnapshot) -> Result<u64, String> {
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
        let next_run = old
            .run
            .checked_add(1)
            .ok_or("world.persistence_run_overflow")?;
        let zero_hash = snapshot.state_hash().to_hex();
        let next_path = root.join("reset-next.json");
        let facts = zero
            .fact_log()
            .iter()
            .map(|fact| {
                String::from_utf8(fact.canonical_bytes().expect("canonical zero state"))
                    .expect("UTF-8")
            })
            .collect();
        let saved = SavedRun {
            version: 1,
            run: next_run,
            zero_hash,
            head: zero.fact_log().head().to_hex(),
            facts,
            clean_tick: None,
        };
        atomic_write(
            &next_path,
            &serde_json::to_vec(&saved).map_err(|_| "world.persistence_canonical")?,
        )?;
        fs::create_dir_all(root.join("archives")).map_err(|_| "world.persistence_io".to_owned())?;
        let archive = root.join("archives").join(format!("run-{}.json", old.run));
        if archive.exists() {
            return Err("world.persistence_archive_exists".to_owned());
        }
        fs::rename(&current, archive).map_err(|_| "world.persistence_io".to_owned())?;
        sync_directory(root)?;
        sync_directory(&root.join("archives"))?;
        fs::rename(&next_path, &current).map_err(|_| "world.persistence_io".to_owned())?;
        sync_directory(root)?;
        Ok(next_run)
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

fn read_run(path: &Path) -> Result<SavedRun, String> {
    serde_json::from_slice(&fs::read(path).map_err(|_| "world.persistence_io")?)
        .map_err(|_| "world.persistence_format".to_owned())
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), String> {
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
    let payload = match FactPayload::deserialize_typed(
        fact_type,
        version,
        field("payload")?.clone(),
    ) {
        Ok(payload) => payload,
        Err(_) => {
            let declared = log.iter().any(|fact| matches!(fact.payload(), FactPayload::FactTypeDefined(def) if def.name == fact_type && def.version == version));
            let built_in_action = version == 1
                && matches!(
                    fact_type,
                    "character.projectile.hit"
                        | "commerce.clerk.hit"
                        | "character.uniform.taken"
                        | "character.outfit.changed"
                );
            if !declared && !built_in_action {
                return Err("world.persistence_payload".to_owned());
            }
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
