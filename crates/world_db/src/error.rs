//! Errors of the database storage. No displayable text (A12) and never the password (WD-I5):
//! a code, and the identifiers that locate the problem.

use std::fmt;
use std::path::PathBuf;

#[derive(Debug)]
pub enum DbError {
    ConfigUnreadable {
        path: PathBuf,
    },
    ConfigInvalid {
        key: Option<String>,
    },
    RemoteHost {
        host: String,
    },
    Unreachable,
    WorldMissing,
    WorldIncomplete {
        table: String,
    },
    ValueOutOfRange {
        file: String,
        line: usize,
        column: String,
    },
    /// The server refused a statement; only its SQLSTATE is kept.
    QueryFailed {
        sqlstate: Option<String>,
    },
    /// A refusal of the loader, on the files or on the rows of the database.
    Load(world::LoadError),
}

impl DbError {
    pub fn code(&self) -> &'static str {
        match self {
            DbError::ConfigUnreadable { .. } => "pg_config_unreadable",
            DbError::ConfigInvalid { .. } => "pg_config_invalid",
            DbError::RemoteHost { .. } => "pg_remote_host",
            DbError::Unreachable => "pg_unreachable",
            DbError::WorldMissing => "pg_world_missing",
            DbError::WorldIncomplete { .. } => "pg_world_incomplete",
            DbError::ValueOutOfRange { .. } => "value_out_of_range",
            DbError::QueryFailed { .. } => "pg_query_failed",
            DbError::Load(error) => error.cause.id(),
        }
    }

    /// The identifiers that locate the problem, joined by `:`; empty when there is none.
    pub fn location(&self) -> String {
        match self {
            DbError::ConfigUnreadable { path } => path.display().to_string(),
            DbError::ConfigInvalid { key } => key.clone().unwrap_or_default(),
            DbError::RemoteHost { host } => host.clone(),
            DbError::WorldIncomplete { table } => table.clone(),
            DbError::ValueOutOfRange { file, line, column } => format!("{file}:{line}:{column}"),
            DbError::QueryFailed { sqlstate } => sqlstate.clone().unwrap_or_default(),
            DbError::Load(error) => error
                .location
                .as_ref()
                .map(|at| {
                    let mut text = at.file.clone();
                    for part in [at.line.map(|l| l.to_string()), at.column.clone()]
                        .into_iter()
                        .flatten()
                    {
                        text.push(':');
                        text.push_str(&part);
                    }
                    text
                })
                .unwrap_or_default(),
            DbError::Unreachable | DbError::WorldMissing => String::new(),
        }
    }
}

impl fmt::Display for DbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let location = self.location();
        if location.is_empty() {
            f.write_str(self.code())
        } else {
            write!(f, "{} {location}", self.code())
        }
    }
}

impl std::error::Error for DbError {}

impl From<world::LoadError> for DbError {
    fn from(error: world::LoadError) -> Self {
        DbError::Load(error)
    }
}

impl From<postgres::Error> for DbError {
    fn from(error: postgres::Error) -> Self {
        DbError::QueryFailed {
            sqlstate: error.code().map(|c| c.code().to_owned()),
        }
    }
}
