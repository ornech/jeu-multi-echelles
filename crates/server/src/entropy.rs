//! Randomness for session identifiers and challenges, injected. Never used by the kernel.

/// A source of random bytes. `Send`: the server keeps one behind a lock shared between tasks.
pub trait Entropy: Send {
    fn fill(&mut self, buf: &mut [u8]);
}

/// Operating-system randomness (through the cryptographic provider already used by TLS).
pub struct SystemEntropy;

impl Entropy for SystemEntropy {
    fn fill(&mut self, buf: &mut [u8]) {
        // The provider fails only if the system has no entropy source: no safe way to continue.
        aws_lc_rs::rand::fill(buf).expect("system randomness available");
    }
}
