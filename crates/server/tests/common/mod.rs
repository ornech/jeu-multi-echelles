//! Test doubles and a scripted client: no network, no real clock, no random generator.

#![allow(dead_code)]

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use ed25519_dalek::SigningKey;
use protocol::message::{AuthBody, Frame, Hello, HelloMarker, ServerMessage, Signed};
use protocol::signing::{encode_device_key, sign};
use server::clock::Clock;
use server::connection::{Connection, Reply, Server};
use server::enrollment::Enrollments;
use server::entropy::Entropy;

/// A clock the test moves by hand: 30 seconds pass in one call, not in 30 seconds.
#[derive(Default)]
pub struct ManualClock(AtomicU64);

impl ManualClock {
    pub fn advance(&self, ms: u64) {
        self.0.fetch_add(ms, Ordering::SeqCst);
    }
}

impl Clock for ManualClock {
    fn now_ms(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

/// Entropy that counts: the n-th byte requested is n. Never two equal challenges in a row.
#[derive(Default)]
pub struct CountingEntropy(u8);

impl Entropy for CountingEntropy {
    fn fill(&mut self, buf: &mut [u8]) {
        for b in buf {
            self.0 = self.0.wrapping_add(1);
            *b = self.0;
        }
    }
}

pub const ACCOUNT: &str = "compte-test";

pub fn key(seed: u8) -> SigningKey {
    SigningKey::from_bytes(&[seed; 32])
}

pub fn public(seed: u8) -> String {
    encode_device_key(&key(seed).verifying_key())
}

/// One enrollment file line, for the account and the device of the given seed.
pub fn enrolments_of(accounts: &[(&str, u8)]) -> Enrollments {
    let text: String = accounts
        .iter()
        .map(|(a, s)| {
            format!(
                "{{\"account\":\"{a}\",\"public_key\":\"{}\"}}\n",
                public(*s)
            )
        })
        .collect();
    Enrollments::parse(&text, |_| true).expect("well-formed file")
}

pub struct Rig {
    pub server: Arc<Server>,
    pub clock: Arc<ManualClock>,
}

/// A server that knows device 1 as `compte-test`.
pub fn rig() -> Rig {
    let clock = Arc::new(ManualClock::default());
    let server = Server::new(
        enrolments_of(&[(ACCOUNT, 1)]),
        clock.clone(),
        Box::new(CountingEntropy::default()),
    );
    Rig { server, clock }
}

pub fn hello_json(versions: &[u32], formats: &[&str], device: &str) -> String {
    serde_json::to_string(&Hello {
        kind: HelloMarker::Hello,
        versions: versions.to_vec(),
        formats: formats.iter().map(|f| f.to_string()).collect(),
        device: device.to_string(),
    })
    .unwrap()
}

pub fn frame_json(session: &str, counter: u64, message: &Signed, proof: String) -> String {
    serde_json::to_string(&Frame::new(session, counter, message, proof)).unwrap()
}

pub fn reason_of(reply: &Reply) -> Option<&str> {
    match &reply.send {
        Some(ServerMessage::Refusal { reason, .. }) => Some(reason),
        _ => None,
    }
}

/// A scripted client of device `seed`, offering version 1 and format json.
pub struct Client {
    pub seed: u8,
    pub conn: Connection,
    pub session: String,
    pub challenge: String,
    pub version: u32,
    pub counter: u64,
}

impl Client {
    /// Sends the hello and keeps what the server answers; panics if it does not accept.
    pub fn hello(server: &Arc<Server>, seed: u8) -> Client {
        let mut conn = server.connect();
        let reply = conn.receive(&hello_json(&[1], &["json"], &public(seed)));
        let Some(ServerMessage::HelloAccepted {
            version,
            session,
            challenge,
            ..
        }) = reply.send
        else {
            panic!("hello not accepted");
        };
        Client {
            seed,
            conn,
            session,
            challenge,
            version,
            counter: 0,
        }
    }

    pub fn auth_body(&self) -> AuthBody {
        AuthBody {
            challenge: self.challenge.clone(),
            device: public(self.seed),
            versions: vec![1],
            formats: vec!["json".into()],
        }
    }

    pub fn auth_frame(&self, body: AuthBody) -> String {
        let message = Signed::AuthResponse(body);
        let proof = sign(&key(self.seed), self.version, &self.session, 0, &message);
        frame_json(&self.session, 0, &message, proof)
    }

    pub fn authenticate(&mut self) -> Reply {
        let frame = self.auth_frame(self.auth_body());
        self.conn.receive(&frame)
    }

    /// A signed frame with an explicit counter (for replay tests).
    pub fn signed_at(&self, counter: u64, message: &Signed) -> String {
        let proof = sign(
            &key(self.seed),
            self.version,
            &self.session,
            counter,
            message,
        );
        frame_json(&self.session, counter, message, proof)
    }

    /// A signed frame with the next counter.
    pub fn next(&mut self, message: &Signed) -> String {
        self.counter += 1;
        self.signed_at(self.counter, message)
    }
}

/// An authenticated client.
pub fn open(server: &Arc<Server>, seed: u8) -> Client {
    let mut c = Client::hello(server, seed);
    let reply = c.authenticate();
    assert_eq!(reply.send, Some(ServerMessage::AuthAccepted {}));
    c
}
