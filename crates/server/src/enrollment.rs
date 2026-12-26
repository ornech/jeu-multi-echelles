//! The enrollment file: one JSON line `{"account", "public_key"}` per device, public data only.
//! Read at start-up; written only by `server enroll`.

use std::collections::HashMap;
use std::fmt;
use std::io::Write;
use std::path::Path;

use protocol::signing::{device_key, encode_device_key};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Line {
    account: String,
    public_key: String,
}

/// Why the file is refused. Local to the server, never sent to a client. It names a line number,
/// never a key or an account. No prose: identifiers only (A12).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnrollmentError {
    Malformed { line: usize },
    UnknownAccount { line: usize },
    DuplicateKey { line: usize },
    Io(std::io::ErrorKind),
}

impl fmt::Display for EnrollmentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EnrollmentError::Malformed { line } => write!(f, "enrolment.malformed line={line}"),
            EnrollmentError::UnknownAccount { line } => {
                write!(f, "auth.unknown_account line={line}")
            }
            EnrollmentError::DuplicateKey { line } => {
                write!(f, "enrolment.duplicate_key line={line}")
            }
            EnrollmentError::Io(kind) => write!(f, "enrolment.io kind={kind:?}"),
        }
    }
}

impl std::error::Error for EnrollmentError {}

/// The keys drawn from the invitations of the users, each with its account.
pub type InvitedKeys = HashMap<String, String>;

/// Device key (canonical base64url) to account.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Enrollments {
    by_key: HashMap<String, String>,
    /// The keys drawn from the invitations of the users.
    invited: InvitedKeys,
    local: Option<LocalDevice>,
}

/// The device of the local mode (`specs/noyau/connexion-locale.md`, section 3.3): its public key
/// file, read at each authentication of an unknown key, and the account it opens.
#[derive(Debug, Clone, PartialEq, Eq)]
struct LocalDevice {
    public_key: std::path::PathBuf,
    account: String,
}

impl Enrollments {
    pub fn empty() -> Self {
        Self::default()
    }

    /// Parses the whole file. `known` tells whether the world has an attribution fact for the
    /// account (the server passes it a lookup; S1 passes it a test double). Strict: a blank line,
    /// an unknown field, an empty account, a key that is not a key, are all `Malformed`.
    pub fn parse(text: &str, known: impl Fn(&str) -> bool) -> Result<Self, EnrollmentError> {
        let mut by_key = HashMap::new();
        for (index, raw) in text.lines().enumerate() {
            let line = index + 1;
            let entry: Line =
                serde_json::from_str(raw).map_err(|_| EnrollmentError::Malformed { line })?;
            if entry.account.is_empty() {
                return Err(EnrollmentError::Malformed { line });
            }
            let key =
                device_key(&entry.public_key).map_err(|_| EnrollmentError::Malformed { line })?;
            if !known(&entry.account) {
                return Err(EnrollmentError::UnknownAccount { line });
            }
            // The canonical re-encoding is the index: two spellings of one key collide.
            if by_key
                .insert(encode_device_key(&key), entry.account)
                .is_some()
            {
                return Err(EnrollmentError::DuplicateKey { line });
            }
        }
        Ok(Enrollments {
            by_key,
            ..Self::default()
        })
    }

    /// A missing file means no enrollment; any other read error is an error.
    pub fn load(path: &Path, known: impl Fn(&str) -> bool) -> Result<Self, EnrollmentError> {
        match std::fs::read_to_string(path) {
            Ok(text) => Self::parse(&text, known),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::empty()),
            Err(e) => Err(EnrollmentError::Io(e.kind())),
        }
    }

    /// Also recognizes the device whose public key `public_key` holds, for `account`.
    pub fn with_local_device(mut self, public_key: std::path::PathBuf, account: String) -> Self {
        self.local = Some(LocalDevice {
            public_key,
            account,
        });
        self
    }

    /// Replaces the keys of the invitations: a former one opens nothing any more.
    pub fn invite(&mut self, invited: InvitedKeys) {
        self.invited = invited;
    }

    pub fn account_of(&self, device: &str) -> Option<&str> {
        if let Some(account) = self.by_key.get(device).or_else(|| self.invited.get(device)) {
            return Some(account);
        }
        let local = self.local.as_ref()?;
        let text = std::fs::read_to_string(&local.public_key).ok()?;
        let key = device_key(text.trim()).ok()?;
        (encode_device_key(&key) == device).then_some(local.account.as_str())
    }
}

/// Free-function form of [`Enrollments::load`].
pub fn load(path: &Path, known: impl Fn(&str) -> bool) -> Result<Enrollments, EnrollmentError> {
    Enrollments::load(path, known)
}

/// The enrollment file at startup of `server run`: an account that controls no character of the
/// world is refused (S2: the world is loaded first, the file is checked against it).
pub fn load_for_world(
    path: &Path,
    world: &dyn crate::world_port::WorldPort,
) -> Result<Enrollments, EnrollmentError> {
    Enrollments::load(path, |account| {
        world.controlled_character(account).is_some()
    })
}

/// `server enroll`: appends one line to the file, and does nothing else (no world, no network).
/// A key that is not a valid public key is refused before anything is written.
pub fn append(path: &Path, account: &str, public_key: &str) -> Result<(), EnrollmentError> {
    if account.is_empty() || device_key(public_key).is_err() {
        return Err(EnrollmentError::Malformed { line: 0 });
    }
    let line = serde_json::to_string(&Line {
        account: account.to_owned(),
        public_key: public_key.to_owned(),
    })
    .expect("a line of two strings always serializes");
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| EnrollmentError::Io(e.kind()))?;
    writeln!(file, "{line}").map_err(|e| EnrollmentError::Io(e.kind()))
}
