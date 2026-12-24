//! The certificate a server keeps from one start to the next, so that the devices that trust it
//! need it only once. One private file holds the certificate and its key.

use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Kept {
    certificate: String,
    key: String,
}

/// The certificate and its private key, in DER.
pub struct Identity {
    pub certificate: Vec<u8>,
    pub key: Vec<u8>,
}

impl Identity {
    /// A new self-signed certificate.
    pub fn generate() -> Result<Self, String> {
        let made = rcgen::generate_simple_self_signed(["localhost".to_owned()])
            .map_err(|e| e.to_string())?;
        Ok(Self {
            certificate: made.cert.der().to_vec(),
            key: made.signing_key.serialize_der(),
        })
    }

    /// The identity kept in `path`, made and written there at first use.
    pub fn kept(path: &Path) -> Result<Self, String> {
        match std::fs::read(path) {
            Ok(bytes) => {
                let kept: Kept =
                    serde_json::from_slice(&bytes).map_err(|_| "server.identity_malformed")?;
                let read = |text: &str| {
                    URL_SAFE_NO_PAD
                        .decode(text)
                        .map_err(|_| "server.identity_malformed".to_owned())
                };
                Ok(Self {
                    certificate: read(&kept.certificate)?,
                    key: read(&kept.key)?,
                })
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let made = Self::generate()?;
                let kept = Kept {
                    certificate: made.certificate_text(),
                    key: URL_SAFE_NO_PAD.encode(&made.key),
                };
                let mut file = std::fs::OpenOptions::new()
                    .create_new(true)
                    .write(true)
                    .mode(0o600)
                    .open(path)
                    .map_err(|_| "server.identity_io")?;
                file.write_all(&serde_json::to_vec(&kept).map_err(|_| "server.identity_io")?)
                    .map_err(|_| "server.identity_io")?;
                Ok(made)
            }
            Err(_) => Err("server.identity_io".to_owned()),
        }
    }

    /// The certificate as an invitation carries it.
    pub fn certificate_text(&self) -> String {
        URL_SAFE_NO_PAD.encode(&self.certificate)
    }
}
