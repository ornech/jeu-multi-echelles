//! Connection settings, read from a private JSON file outside the repository
//! (`specs/noyau/stockage-du-monde-postgresql.md`, sections 3 and 3.5).

use std::fmt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use postgres::{Client, NoTls};
use serde_json::{Map, Value};

use crate::error::DbError;

const KEYS: [&str; 5] = ["host", "port", "dbname", "user", "password"];
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Clone)]
pub struct PgConfig {
    host: String,
    port: u16,
    dbname: String,
    user: String,
    password: String,
}

impl fmt::Debug for PgConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PgConfig")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("dbname", &self.dbname)
            .field("user", &self.user)
            .finish_non_exhaustive()
    }
}

/// `$XDG_CONFIG_HOME/sillage/<name>`, or `$HOME/.config/sillage/<name>` when the variable is unset.
pub fn default_path(name: &str) -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config")
        });
    base.join("sillage").join(name)
}

fn is_loopback(host: &str) -> bool {
    host == "localhost"
        || host
            .parse::<std::net::IpAddr>()
            .is_ok_and(|address| address.is_loopback())
        || host.starts_with('/')
}

fn invalid(key: &str) -> DbError {
    DbError::ConfigInvalid {
        key: Some(key.to_owned()),
    }
}

fn text(object: &Map<String, Value>, key: &str) -> Result<String, DbError> {
    match object.get(key) {
        Some(Value::String(value)) => Ok(value.clone()),
        _ => Err(invalid(key)),
    }
}

impl PgConfig {
    /// Checks in this order: readable and private, format, host. Nothing connects here.
    pub fn load(path: &Path) -> Result<PgConfig, DbError> {
        let unreadable = || DbError::ConfigUnreadable {
            path: path.to_owned(),
        };
        let metadata = std::fs::metadata(path).map_err(|_| unreadable())?;
        if metadata.permissions().mode() & 0o077 != 0 {
            return Err(unreadable());
        }
        let source = std::fs::read_to_string(path).map_err(|_| unreadable())?;
        let Ok(Value::Object(object)) = serde_json::from_str(&source) else {
            return Err(DbError::ConfigInvalid { key: None });
        };
        if let Some(extra) = object.keys().find(|k| !KEYS.contains(&k.as_str())) {
            return Err(invalid(extra));
        }
        let port = object
            .get("port")
            .and_then(Value::as_u64)
            .and_then(|p| u16::try_from(p).ok())
            .filter(|p| *p > 0)
            .ok_or_else(|| invalid("port"))?;
        let config = PgConfig {
            host: text(&object, "host")?,
            port,
            dbname: text(&object, "dbname")?,
            user: text(&object, "user")?,
            password: text(&object, "password")?,
        };
        if !is_loopback(&config.host) {
            return Err(DbError::RemoteHost { host: config.host });
        }
        Ok(config)
    }

    pub fn dbname(&self) -> &str {
        &self.dbname
    }

    pub fn connect(&self) -> Result<Client, DbError> {
        postgres::Config::new()
            .host(&self.host)
            .port(self.port)
            .dbname(&self.dbname)
            .user(&self.user)
            .password(&self.password)
            .connect_timeout(CONNECT_TIMEOUT)
            .connect(NoTls)
            .map_err(|_| DbError::Unreachable)
    }
}
