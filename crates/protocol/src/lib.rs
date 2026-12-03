//! Wire-level building blocks shared by client and server (`specs/noyau/squelette-protocole.md`).
//!
//! TLS configuration (TLS 1.3 alone, `aws-lc-rs`), message types, canonical form and signatures.

pub mod message;
pub mod signing;

use std::sync::Arc;

use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use rustls::{ClientConfig, RootCertStore, ServerConfig};

/// Server side: one certificate chain, TLS 1.3 only.
pub fn server_config(
    chain: Vec<CertificateDer<'static>>,
    key: PrivateKeyDer<'static>,
) -> Result<Arc<ServerConfig>, rustls::Error> {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let config = ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .with_no_client_auth()
        .with_single_cert(chain, key)?;
    Ok(Arc::new(config))
}

/// Client side: the only trusted certificate is the pinned one, TLS 1.3 only.
pub fn client_config(pinned: CertificateDer<'static>) -> Result<Arc<ClientConfig>, rustls::Error> {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let mut roots = RootCertStore::empty();
    roots.add(pinned)?;
    let config = ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok(Arc::new(config))
}

#[cfg(test)]
mod tests {
    #[test]
    fn an_invalid_pinned_certificate_is_refused_at_construction() {
        // Real certificate material is exercised by the server tests (tests/tls.rs); here, a
        // pinned certificate that is not valid DER is refused when the root store is built.
        let bad = rustls::pki_types::CertificateDer::from(vec![0u8; 4]);
        assert!(super::client_config(bad).is_err());
    }
}
