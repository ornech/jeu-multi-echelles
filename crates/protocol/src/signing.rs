//! Canonical form (JCS, RFC 8785) of the signed object, and Ed25519 signature over it with a
//! domain-separation prefix (specs/noyau/squelette-protocole.md, section 4).

use aws_lc_rs::digest;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use serde_json::json;

use crate::message::Signed;

/// Domain-separation prefix: a signature made for this protocol is valid for no other use of the key.
pub const DOMAIN_PREFIX: &[u8] = b"sillage/1/frame\n";

/// Separates the key an invitation gives from any other digest of its code.
const INVITATION_PREFIX: &[u8] = b"sillage/1/invitation\n";

/// Why a verification or a decoding failed. No text: the server maps these to reasons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    BadEncoding,
    BadKey,
    BadSignature,
}

/// The signed object `{v, session, counter, type, body}` in canonical bytes (JCS). It is a
/// function of the typed message, never of the received bytes. `proof` is not part of it.
pub fn canonical_bytes(v: u32, session: &str, counter: u64, message: &Signed) -> Vec<u8> {
    let object = json!({
        "v": v,
        "session": session,
        "counter": counter,
        "type": message.type_name(),
        "body": message.body_value(),
    });
    serde_json_canonicalizer::to_vec(&object).expect("a JSON value always canonicalizes")
}

/// Exactly the bytes that are signed: prefix, then canonical form.
pub fn signing_input(v: u32, session: &str, counter: u64, message: &Signed) -> Vec<u8> {
    let mut bytes = DOMAIN_PREFIX.to_vec();
    bytes.extend(canonical_bytes(v, session, counter, message));
    bytes
}

/// Signs a message; the result is the `proof`, base64url without padding.
pub fn sign(key: &SigningKey, v: u32, session: &str, counter: u64, message: &Signed) -> String {
    let signature = key.sign(&signing_input(v, session, counter, message));
    URL_SAFE_NO_PAD.encode(signature.to_bytes())
}

/// Verifies a proof against the device key. Strict verification (rejects malleable signatures).
pub fn verify(
    device: &VerifyingKey,
    v: u32,
    session: &str,
    counter: u64,
    message: &Signed,
    proof: &str,
) -> Result<(), Error> {
    let raw = URL_SAFE_NO_PAD
        .decode(proof)
        .map_err(|_| Error::BadEncoding)?;
    let signature = Signature::from_slice(&raw).map_err(|_| Error::BadEncoding)?;
    device
        .verify_strict(&signing_input(v, session, counter, message), &signature)
        .map_err(|_| Error::BadSignature)
}

/// Device public key from its base64url form (32 bytes).
pub fn device_key(encoded: &str) -> Result<VerifyingKey, Error> {
    let raw = URL_SAFE_NO_PAD
        .decode(encoded)
        .map_err(|_| Error::BadEncoding)?;
    let bytes: [u8; 32] = raw.try_into().map_err(|_| Error::BadEncoding)?;
    VerifyingKey::from_bytes(&bytes).map_err(|_| Error::BadKey)
}

/// The key an invitation code gives: the server and the player's machine each compute it, so the
/// invitation alone lets its player in, from any machine
/// (docs/decisions/2026-12-24-cle-tiree-de-l-invitation.md).
pub fn invitation_key(code: &str) -> SigningKey {
    let seed = digest::digest(
        &digest::SHA256,
        &[INVITATION_PREFIX, code.as_bytes()].concat(),
    );
    SigningKey::from_bytes(
        seed.as_ref()
            .try_into()
            .expect("a SHA-256 digest is 32 bytes"),
    )
}

/// Base64url form of a public key, as carried by `hello` and `auth.response`.
pub fn encode_device_key(key: &VerifyingKey) -> String {
    URL_SAFE_NO_PAD.encode(key.to_bytes())
}
