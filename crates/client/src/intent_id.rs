//! Intent identifier: 128 random bits drawn by the client for each intent.
//! `--id` stays an optional override, only to demonstrate idempotence.

use aws_lc_rs::rand;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;

/// A fresh identifier: 16 random bytes, base64url without padding (22 characters,
/// compatible with the grammar `^[A-Za-z0-9_-]{1,64}$`).
pub fn new_intent_id() -> String {
    let mut bytes = [0u8; 16];
    rand::fill(&mut bytes).expect("the system random source is available");
    URL_SAFE_NO_PAD.encode(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_intent_id_carries_128_bits_in_the_protocol_grammar() {
        let id = new_intent_id();
        assert_eq!(id.len(), 22);
        assert!(
            id.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        );
        assert_eq!(URL_SAFE_NO_PAD.decode(&id).unwrap().len(), 16);
    }

    #[test]
    fn two_draws_differ() {
        assert_ne!(new_intent_id(), new_intent_id());
    }
}
