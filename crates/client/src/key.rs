//! Device key file: created with mode 0600; refused at load if anyone but the owner can
//! read or write it. Passphrase encryption is a known debt (ignored test below), mandatory
//! before the game is opened to other players.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use aws_lc_rs::rand;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ed25519_dalek::SigningKey;

/// Why a key could not be created or loaded. `message_id` is translated by the client `.po`.
#[derive(Debug)]
pub enum KeyError {
    /// Readable or writable by someone other than the owner (`mode` is the permission bits).
    PermissionsTooOpen {
        mode: u32,
    },
    Malformed,
    Io(std::io::Error),
    /// No home folder to hold the local key (`specs/noyau/connexion-locale.md`, section 6).
    HomeMissing,
}

impl KeyError {
    /// Message identifier (A12); the chmod command lives in the translation, not here.
    pub fn message_id(&self) -> &'static str {
        match self {
            KeyError::PermissionsTooOpen { .. } => "client.key.permissions_too_open",
            KeyError::Malformed => "client.key.malformed",
            KeyError::Io(_) => "client.key.io",
            KeyError::HomeMissing => "client.home_missing",
        }
    }
}

/// Creates the key file with mode 0600 (never wider, even for an instant) and refuses to
/// overwrite an existing file.
pub fn generate(path: &Path) -> Result<SigningKey, KeyError> {
    let mut seed = [0u8; 32];
    rand::fill(&mut seed).map_err(|_| KeyError::Malformed)?;
    let key = SigningKey::from_bytes(&seed);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .map_err(KeyError::Io)?;
    file.write_all(URL_SAFE_NO_PAD.encode(seed).as_bytes())
        .map_err(KeyError::Io)?;
    Ok(key)
}

/// The folder of local play, `~/.sillage/` (`specs/noyau/connexion-locale.md`, section 3.1).
pub fn local_folder() -> Result<PathBuf, KeyError> {
    let home = std::env::var_os("HOME").ok_or(KeyError::HomeMissing)?;
    Ok(PathBuf::from(home).join(".sillage"))
}

/// The local key at `path`: loaded, or created with its public key beside it (`device.pub`) when
/// absent, its folder made private first (section 3.2).
pub fn local(path: &Path) -> Result<SigningKey, KeyError> {
    if path.exists() {
        return load(path);
    }
    if let Some(folder) = path.parent() {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(folder)
            .map_err(KeyError::Io)?;
    }
    let key = generate(path)?;
    fs::write(
        path.with_file_name("device.pub"),
        protocol::signing::encode_device_key(&key.verifying_key()),
    )
    .map_err(KeyError::Io)?;
    Ok(key)
}

/// Loads the key, after checking that only the owner can read or write the file.
pub fn load(path: &Path) -> Result<SigningKey, KeyError> {
    let mode = fs::metadata(path).map_err(KeyError::Io)?.mode() & 0o777;
    if mode & 0o077 != 0 {
        return Err(KeyError::PermissionsTooOpen { mode });
    }
    let text = fs::read_to_string(path).map_err(KeyError::Io)?;
    let raw = URL_SAFE_NO_PAD
        .decode(text.trim())
        .map_err(|_| KeyError::Malformed)?;
    let seed: [u8; 32] = raw.try_into().map_err(|_| KeyError::Malformed)?;
    Ok(SigningKey::from_bytes(&seed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("client-key-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn keygen_creates_the_file_with_mode_0600_and_it_loads_back() {
        let path = dir("gen").join("device.key");
        let key = generate(&path).unwrap();
        assert_eq!(fs::metadata(&path).unwrap().mode() & 0o777, 0o600);
        assert_eq!(load(&path).unwrap().to_bytes(), key.to_bytes());
    }

    #[test]
    fn keygen_never_overwrites_an_existing_key() {
        let path = dir("over").join("device.key");
        generate(&path).unwrap();
        assert!(matches!(generate(&path), Err(KeyError::Io(_))));
    }

    #[test]
    fn a_key_readable_by_the_group_or_others_is_refused() {
        for mode in [0o640, 0o604, 0o660, 0o602, 0o644] {
            let path = dir("open").join("device.key");
            generate(&path).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
            let err = load(&path).unwrap_err();
            assert!(
                matches!(err, KeyError::PermissionsTooOpen { .. }),
                "mode {mode:o}"
            );
            assert_eq!(err.message_id(), "client.key.permissions_too_open");
        }
    }

    #[test]
    #[ignore = "debt: passphrase encryption of the device key, mandatory before opening the game to other players"]
    fn the_key_file_is_encrypted_with_a_passphrase() {
        let path = dir("pass").join("device.key");
        generate(&path).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert!(URL_SAFE_NO_PAD.decode(text.trim()).map(|b| b.len()) != Ok(32));
    }
}
