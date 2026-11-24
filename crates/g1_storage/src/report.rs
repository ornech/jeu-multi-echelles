//! PROVISIONAL(g1-storage): the report of a complete run (plan section 7, BS-I2, BS-T12): it
//! describes the machine, the server settings and the commit, then gives the measures
//! of each combination; it holds no verdict, no conclusion, no recommendation ; exit: accepted
//! decision on the durable FactLog schema. The machine and commit readings are copied from `g1_bench`
//! (plan P2), which this crate must not modify.
use crate::grid::{Combination, Summary};
use crate::storage::{Field, StorageInfo};
use crate::verify::{FactKey, Reason, Verdict};
use serde_json::{Map, Value, json};
use std::fmt;

/// A report that cannot be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportError(pub String);

impl fmt::Display for ReportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The six server settings the report names (BS-I2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub shared_buffers: String,
    pub wal_level: String,
    pub fsync: String,
    pub synchronous_commit: String,
    pub full_page_writes: String,
    pub wal_compression: String,
    pub checkpoint_timeout: String,
    pub max_wal_size: String,
    pub wal_buffers: String,
    pub commit_delay: String,
    pub wal_sync_method: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Database {
    /// Read from the server by `SHOW server_version`, never assumed.
    pub server_version: String,
    pub settings: Settings,
}

/// Measures of a combination whose round trip passed (durations in ns, sizes in bytes).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Measures {
    /// M12a, facts per second.
    pub throughput: Summary,
    /// M12b, median of the ticks of an execution.
    pub tick_median_ns: Summary,
    /// M12b, maximum of the ticks of an execution.
    pub tick_max_ns: Summary,
    pub table_bytes_per_million: u64,
    pub index_bytes_per_million: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Retained(Measures),
    Failed { first: FactKey, reason: Reason },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CombinationResult {
    pub combination: Combination,
    pub repetitions: u64,
    pub state: State,
}

#[derive(Clone, Debug)]
pub struct Report {
    pub profile: Value,
    pub machine: Value,
    pub version: Value,
    pub database: Database,
    pub storage: StorageInfo,
    pub copy_format: String,
    pub facts_written: u64,
    pub combinations: Vec<CombinationResult>,
    /// The `jsonb` witness: only `ExpectedGap` or `ExpectedGapAbsent` are accepted.
    pub witness: Verdict,
    /// Outside the grid: bytea, single table, COPY per tick, synchronous commit on, 16 threads,
    /// with the autovacuum left on, to know the gap with the measured grid.
    pub autovacuum_witness: CombinationResult,
}

/// Said in every report: the grid is measured with the autovacuum off.
pub const AUTOVACUUM_NOTE: &str =
    "coût réel sous-estimé : l'autovacuum est désactivé pendant la mesure";

fn proc_field(path: &str, key: &str) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    text.lines()
        .find(|l| l.starts_with(key))
        .and_then(|l| l.split_once(':'))
        .map(|(_, v)| v.trim().to_string())
}

fn command(program: &str, args: &[&str]) -> Option<String> {
    let out = std::process::Command::new(program)
        .args(args)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// The machine, with the same fields as the report of `g1_bench`.
pub fn machine() -> Value {
    let logical = std::fs::read_to_string("/proc/cpuinfo")
        .map(|t| t.lines().filter(|l| l.starts_with("processor")).count())
        .unwrap_or(0);
    json!({
        "processor": proc_field("/proc/cpuinfo", "model name"),
        "physical_cores_per_socket": proc_field("/proc/cpuinfo", "cpu cores"),
        "logical_threads": logical,
        "memory": proc_field("/proc/meminfo", "MemTotal"),
        "system": command("uname", &["-sr"]),
    })
}

/// The repository state; `reproducible` holds only if the commit is known and the tree is clean.
pub fn version() -> Value {
    let commit = command("git", &["rev-parse", "HEAD"]);
    let modified = command("git", &["status", "--porcelain"]).map(|s| !s.is_empty());
    json!({
        "reproducible": commit.is_some() && modified == Some(false),
        "commit": commit,
        "modified": modified,
    })
}

fn reason_name(reason: Reason) -> &'static str {
    match reason {
        Reason::Missing => "missing",
        Reason::Unexpected => "unexpected",
        Reason::KeyDiffers => "key_differs",
        Reason::BytesDiffer => "bytes_differ",
        Reason::HashDiffers => "hash_differs",
    }
}

fn fact_json(key: FactKey) -> Value {
    json!({"region": key.region, "tick": key.tick, "sequence": key.sequence})
}

fn summary_json(s: Summary) -> Value {
    json!({"median": s.median, "min": s.min, "max": s.max})
}

fn field_json(f: &Field) -> Value {
    json!({"value": f.value, "origin": f.origin.label()})
}

fn combination_json(c: &Combination) -> Map<String, Value> {
    let mut entry = Map::new();
    entry.insert("form".into(), c.form.name().into());
    entry.insert("organisation".into(), c.organisation.name().into());
    entry.insert("writing".into(), c.writing.name().into());
    entry.insert(
        "synchronous_commit".into(),
        c.synchronous_commit.name().into(),
    );
    entry.insert("parallel_regions".into(), c.parallel_regions.into());
    entry
}

fn result_json(result: &CombinationResult) -> Value {
    let mut entry = combination_json(&result.combination);
    entry.insert("repetitions".into(), result.repetitions.into());
    match &result.state {
        State::Retained(m) => {
            entry.insert("state".into(), "retenue".into());
            entry.insert("m12a_facts_per_second".into(), summary_json(m.throughput));
            entry.insert("m12b_tick_median_ns".into(), summary_json(m.tick_median_ns));
            entry.insert("m12b_tick_max_ns".into(), summary_json(m.tick_max_ns));
            entry.insert(
                "m12c_table_bytes_per_million".into(),
                m.table_bytes_per_million.into(),
            );
            entry.insert(
                "m12c_index_bytes_per_million".into(),
                m.index_bytes_per_million.into(),
            );
            entry.insert("m12d_round_trip".into(), "réussite".into());
        }
        State::Failed { first, reason } => {
            entry.insert("state".into(), "échouée".into());
            entry.insert("m12d_round_trip".into(), "échec".into());
            let mut fact = fact_json(*first);
            fact["reason"] = reason_name(*reason).into();
            entry.insert("first_differing_fact".into(), fact);
        }
    }
    Value::Object(entry)
}

/// Combinations whose maximum throughput is more than 20 % above the minimum, as in `g1_bench`.
fn dispersion(results: &[CombinationResult]) -> Vec<Value> {
    results
        .iter()
        .filter_map(|r| match &r.state {
            State::Retained(m)
                if (m.throughput.max - m.throughput.min) * 100 > 20 * m.throughput.min =>
            {
                Some(Value::Object(combination_json(&r.combination)))
            }
            _ => None,
        })
        .collect()
}

fn autovacuum_witness_json(result: &CombinationResult) -> Value {
    let mut entry = match result_json(result) {
        Value::Object(map) => map,
        _ => Map::new(),
    };
    entry.insert("autovacuum".into(), "actif".into());
    Value::Object(entry)
}

fn witness_json(witness: &Verdict) -> Result<Value, ReportError> {
    match witness {
        Verdict::ExpectedGap { first } => Ok(json!({
            "classement": "écart attendu",
            "first_differing_fact": fact_json(*first),
        })),
        Verdict::ExpectedGapAbsent => Ok(json!({"classement": "écart attendu absent"})),
        other => Err(ReportError(format!(
            "the jsonb witness is classed as an expected gap or its absence, not {other:?}"
        ))),
    }
}

pub fn to_json(report: &Report) -> Result<Value, ReportError> {
    let db = &report.database;
    let s = &db.settings;
    Ok(json!({
        "profile": report.profile,
        "machine": report.machine,
        "version": report.version,
        "database": {
            "server_version": db.server_version,
            "settings": {
                "shared_buffers": s.shared_buffers,
                "wal_level": s.wal_level,
                "fsync": s.fsync,
                "synchronous_commit": s.synchronous_commit,
                "full_page_writes": s.full_page_writes,
                "wal_compression": s.wal_compression,
                "checkpoint_timeout": s.checkpoint_timeout,
                "max_wal_size": s.max_wal_size,
                "wal_buffers": s.wal_buffers,
                "commit_delay": s.commit_delay,
                "wal_sync_method": s.wal_sync_method,
            },
        },
        "storage": {
            "disk_type": field_json(&report.storage.disk_type),
            "filesystem": field_json(&report.storage.filesystem),
        },
        "copy_format": report.copy_format,
        "facts_written": report.facts_written,
        "combinations": report.combinations.iter().map(result_json).collect::<Vec<_>>(),
        "dispersion": dispersion(&report.combinations),
        "witness_jsonb": witness_json(&report.witness)?,
        "autovacuum_during_measure": "désactivé",
        "autovacuum_note": AUTOVACUUM_NOTE,
        "witness_autovacuum": autovacuum_witness_json(&report.autovacuum_witness),
    }))
}

/// Canonical text: sorted keys (the map is ordered), indented, one trailing newline.
pub fn to_text(value: &Value) -> String {
    let mut text = serde_json::to_string_pretty(value).expect("a JSON value serializes");
    text.push('\n');
    text
}

fn cell(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => "n/a".into(),
        other => other.to_string(),
    }
}

/// Markdown summary: a description of the run and one row per combination, nothing else.
pub fn to_markdown(report: &Report) -> Result<String, ReportError> {
    let v = to_json(report)?;
    let mut out = String::from("# Banc de stockage G1 (M12) : rapport de mesure\n\n");
    out.push_str("## Machine et version\n\n");
    for key in ["processor", "logical_threads", "memory", "system"] {
        out.push_str(&format!("- {key} : {}\n", cell(&v["machine"][key])));
    }
    out.push_str(&format!("- commit : {}\n", cell(&v["version"]["commit"])));
    out.push_str(&format!(
        "- arbre modifié : {}\n\n",
        cell(&v["version"]["modified"])
    ));
    out.push_str("## Base de données\n\n");
    out.push_str(&format!(
        "- server_version : {}\n",
        cell(&v["database"]["server_version"])
    ));
    for (key, value) in v["database"]["settings"].as_object().into_iter().flatten() {
        out.push_str(&format!("- {key} : {}\n", cell(value)));
    }
    out.push_str("\n## Stockage du répertoire de données\n\n");
    for key in ["disk_type", "filesystem"] {
        let f = &v["storage"][key];
        out.push_str(&format!(
            "- {key} : {} ({})\n",
            cell(&f["value"]),
            cell(&f["origin"])
        ));
    }
    out.push_str(&format!(
        "\n- copy_format : {}\n- facts_written : {}\n\n",
        report.copy_format, report.facts_written
    ));
    out.push_str("## Combinaisons\n\n");
    out.push_str("| forme | organisation | écriture | synchronous_commit | régions | état | M12a médiane (faits/s) | M12b médiane (ns) | M12c table (o/million) | M12c index (o/million) |\n");
    out.push_str("|---|---|---|---|---|---|---|---|---|---|\n");
    for c in v["combinations"].as_array().into_iter().flatten() {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            cell(&c["form"]),
            cell(&c["organisation"]),
            cell(&c["writing"]),
            cell(&c["synchronous_commit"]),
            cell(&c["parallel_regions"]),
            cell(&c["state"]),
            cell(&c["m12a_facts_per_second"]["median"]),
            cell(&c["m12b_tick_median_ns"]["median"]),
            cell(&c["m12c_table_bytes_per_million"]),
            cell(&c["m12c_index_bytes_per_million"]),
        ));
    }
    out.push_str(&format!(
        "\n## Témoin jsonb\n\n- classement : {}\n",
        cell(&v["witness_jsonb"]["classement"])
    ));
    out.push_str(&format!(
        "\n## Témoin autovacuum actif\n\n- {AUTOVACUUM_NOTE}\n- état : {}\n- M12a médiane (faits/s) : {}\n- M12b médiane (ns) : {}\n- M12c table (o/million) : {}\n- M12c index (o/million) : {}\n",
        cell(&v["witness_autovacuum"]["state"]),
        cell(&v["witness_autovacuum"]["m12a_facts_per_second"]["median"]),
        cell(&v["witness_autovacuum"]["m12b_tick_median_ns"]["median"]),
        cell(&v["witness_autovacuum"]["m12c_table_bytes_per_million"]),
        cell(&v["witness_autovacuum"]["m12c_index_bytes_per_million"]),
    ));
    Ok(out)
}
