//! PROVISIONAL(g1-storage): connection settings of the bench, read from a private JSON file outside the
//! repository (plan section 2) ; exit: accepted decision on the durable FactLog schema.
//! The file is refused when others can read or modify it (0600 required), when it is absent or malformed,
//! when the host is not the loopback or when the database is not `g1_bench`: every refusal comes before
//! any connection. The password is never printed, neither by `Display` nor by `Debug`.
use serde_json::Value;
use std::fmt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// The only database the bench writes to.
pub const DATABASE: &str = "g1_bench";

const KEYS: [&str; 5] = ["host", "port", "dbname", "user", "password"];

#[derive(Debug)]
pub enum PgConfigError {
    Missing { path: PathBuf },
    Permissions { path: PathBuf },
    Malformed(String),
    NotLoopback { host: String },
    WrongDatabase { name: String },
}

impl fmt::Display for PgConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PgConfigError::Missing { path } => write!(
                f,
                "configuration file not found: {} (create it, or give --pg-config <file>)",
                path.display()
            ),
            PgConfigError::Permissions { path } => write!(
                f,
                "configuration file {} is accessible by others than its owner; run: chmod 600 {}",
                path.display(),
                path.display()
            ),
            PgConfigError::Malformed(reason) => write!(f, "malformed configuration file: {reason}"),
            PgConfigError::NotLoopback { host } => write!(
                f,
                "refused: host {host:?} is not on the loopback (localhost, 127.0.0.1, ::1 or a Unix socket directory)"
            ),
            PgConfigError::WrongDatabase { name } => write!(
                f,
                "refused: database {name:?}; the bench only uses {DATABASE:?}"
            ),
        }
    }
}

impl std::error::Error for PgConfigError {}

#[derive(Clone)]
pub struct PgConfig {
    host: String,
    port: u16,
    dbname: String,
    user: String,
    password: String,
    schema: String,
}

impl fmt::Debug for PgConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PgConfig")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("dbname", &self.dbname)
            .field("user", &self.user)
            .field("password", &"<hidden>")
            .finish()
    }
}

fn is_loopback(host: &str) -> bool {
    host == "localhost"
        || host
            .parse::<std::net::IpAddr>()
            .is_ok_and(|address| address.is_loopback())
        || host.starts_with('/')
}

fn text(object: &serde_json::Map<String, Value>, key: &str) -> Result<String, PgConfigError> {
    match object.get(key) {
        Some(Value::String(value)) => Ok(value.clone()),
        _ => Err(PgConfigError::Malformed(format!(
            "\"{key}\" must be a text"
        ))),
    }
}

impl PgConfig {
    /// Checks in this order: existence, permissions, format, host, database.
    pub fn load(path: &Path) -> Result<PgConfig, PgConfigError> {
        let metadata = std::fs::metadata(path).map_err(|_| PgConfigError::Missing {
            path: path.to_path_buf(),
        })?;
        if metadata.permissions().mode() & 0o177 != 0 {
            return Err(PgConfigError::Permissions {
                path: path.to_path_buf(),
            });
        }
        let source = std::fs::read_to_string(path)
            .map_err(|_| PgConfigError::Malformed("the file cannot be read".into()))?;
        let value: Value = serde_json::from_str(&source)
            .map_err(|_| PgConfigError::Malformed("not a JSON document".into()))?;
        let object = value
            .as_object()
            .ok_or_else(|| PgConfigError::Malformed("not a JSON object".into()))?;
        if let Some(extra) = object.keys().find(|k| !KEYS.contains(&k.as_str())) {
            return Err(PgConfigError::Malformed(format!("unknown key {extra:?}")));
        }
        let port = object
            .get("port")
            .and_then(Value::as_u64)
            .and_then(|p| u16::try_from(p).ok())
            .filter(|p| *p > 0)
            .ok_or_else(|| {
                PgConfigError::Malformed("\"port\" must be a number from 1 to 65535".into())
            })?;
        let config = PgConfig {
            host: text(object, "host")?,
            port,
            dbname: text(object, "dbname")?,
            user: text(object, "user")?,
            password: text(object, "password")?,
            schema: crate::sql::DEFAULT_SCHEMA.to_string(),
        };
        if !is_loopback(&config.host) {
            return Err(PgConfigError::NotLoopback { host: config.host });
        }
        if config.dbname != DATABASE {
            return Err(PgConfigError::WrongDatabase {
                name: config.dbname,
            });
        }
        Ok(config)
    }

    pub fn host(&self) -> &str {
        &self.host
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn dbname(&self) -> &str {
        &self.dbname
    }

    pub fn user(&self) -> &str {
        &self.user
    }

    /// Schema holding the measure tables: `g1_storage` unless a test asked for a schema of its own.
    pub fn schema(&self) -> &str {
        &self.schema
    }

    /// The same configuration working in another schema (tests that share the database).
    pub fn with_schema(mut self, schema: &str) -> Result<PgConfig, PgConfigError> {
        if !crate::sql::is_schema_name(schema) {
            return Err(PgConfigError::Malformed(format!(
                "{schema:?} is not a usable schema name"
            )));
        }
        self.schema = schema.to_string();
        Ok(self)
    }

    /// The client configuration; the only place where the password leaves this module.
    pub fn client_config(&self) -> postgres::Config {
        let mut config = postgres::Config::new();
        config
            .host(&self.host)
            .port(self.port)
            .dbname(&self.dbname)
            .user(&self.user)
            .password(&self.password);
        config
    }
}

/// `$XDG_CONFIG_HOME/sillage/g1-storage.json`, else `~/.config/sillage/g1-storage.json`; an empty variable is
/// ignored.
pub fn default_path(xdg: Option<&str>, home: Option<&str>) -> Option<PathBuf> {
    let base = match (
        xdg.filter(|v| !v.is_empty()),
        home.filter(|v| !v.is_empty()),
    ) {
        (Some(xdg), _) => PathBuf::from(xdg),
        (None, Some(home)) => PathBuf::from(home).join(".config"),
        (None, None) => return None,
    };
    Some(base.join("sillage").join("g1-storage.json"))
}
