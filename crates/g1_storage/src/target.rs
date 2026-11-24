//! PROVISIONAL(g1-storage): the only database the bench may meet: loopback, `g1_bench`
//! (BS-T05, BS-T06, BS-I5, BS-I6, plan P10) ; exit: accepted decision on the durable FactLog schema.
//!
//! A `Target` keeps no URL and no password: errors name host, port and database only.
use std::fmt;
use std::net::IpAddr;

/// The only database name the bench accepts.
pub const DATABASE: &str = "g1_bench";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub host: String,
    pub port: u16,
    pub database: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TargetError {
    Malformed(&'static str),
    QueryNotAccepted,
    NotLoopback {
        host: String,
        port: u16,
        database: String,
    },
    WrongDatabase {
        host: String,
        port: u16,
        database: String,
    },
}

impl fmt::Display for TargetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Malformed(reason) => write!(f, "malformed database URL: {reason}"),
            Self::QueryNotAccepted => {
                f.write_str("database URL refused: no query string is accepted")
            }
            Self::NotLoopback {
                host,
                port,
                database,
            } => write!(
                f,
                "address {host}:{port} (database {database}) refused: only the loopback (127.0.0.0/8, ::1, localhost) is accepted"
            ),
            Self::WrongDatabase {
                host,
                port,
                database,
            } => write!(
                f,
                "database {database} on {host}:{port} refused: only {DATABASE} is accepted"
            ),
        }
    }
}

fn is_loopback(host: &str) -> bool {
    host == "localhost" || host.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
}

/// Splits `host[:port]`, the host being possibly an IPv6 literal between brackets.
fn host_and_port(hostport: &str) -> Result<(&str, u16), TargetError> {
    let (host, port) = if let Some(inner) = hostport.strip_prefix('[') {
        let (host, after) = inner
            .split_once(']')
            .ok_or(TargetError::Malformed("unclosed bracket"))?;
        let port = match after {
            "" => None,
            _ => Some(
                after
                    .strip_prefix(':')
                    .ok_or(TargetError::Malformed("text after the bracketed host"))?,
            ),
        };
        (host, port)
    } else {
        match hostport.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (hostport, None),
        }
    };
    let port = match port {
        None => 5432,
        Some(port) => port
            .parse::<u16>()
            .map_err(|_| TargetError::Malformed("invalid port"))?,
    };
    Ok((host, port))
}

pub fn validate(url: &str) -> Result<Target, TargetError> {
    let rest = url
        .strip_prefix("postgres://")
        .or_else(|| url.strip_prefix("postgresql://"))
        .ok_or(TargetError::Malformed(
            "scheme must be postgres or postgresql",
        ))?;
    if rest.contains('?') {
        return Err(TargetError::QueryNotAccepted);
    }
    if rest.contains('#') {
        return Err(TargetError::Malformed("fragment"));
    }
    let (authority, database) = rest.split_once('/').unwrap_or((rest, ""));
    // The host follows the last '@': whatever precedes is the user part.
    let hostport = authority.rsplit('@').next().unwrap_or("");
    if hostport.is_empty() {
        return Err(TargetError::Malformed("no host"));
    }
    let (host, port) = host_and_port(hostport)?;
    let target = Target {
        host: host.to_owned(),
        port,
        database: database.to_owned(),
    };
    if !is_loopback(host) {
        return Err(TargetError::NotLoopback {
            host: target.host,
            port,
            database: target.database,
        });
    }
    if database != DATABASE {
        return Err(TargetError::WrongDatabase {
            host: target.host,
            port,
            database: target.database,
        });
    }
    Ok(target)
}
