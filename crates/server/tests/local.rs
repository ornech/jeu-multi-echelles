//! Local play (`specs/noyau/connexion-locale.md`): CL-T03 and CL-T06 on the server command, and the local
//! device recognized by the enrollment.

use protocol::signing::encode_device_key;
use server::enrollment::Enrollments;

/// CL-T03 (CL-I2): the local mode refuses to listen beyond the loopback, before loading anything.
#[test]
fn cl_t03_the_local_mode_listens_on_the_loopback_only() {
    let home = std::env::temp_dir().join(format!("server-local-{}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_server"))
        .env("HOME", &home)
        .args(["run", "--local", "--listen", "0.0.0.0:8443"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let text = String::from_utf8(output.stderr).unwrap();
    assert!(text.contains("server.local_not_loopback"), "{text}");
}

/// CL-T06 (CL-I4): a local server that cannot listen, its address taken by one already running,
/// leaves the certificate of the running one in place.
#[test]
fn cl_t06_a_server_that_cannot_listen_keeps_the_running_certificate() {
    let home = std::env::temp_dir().join(format!("server-local-busy-{}", std::process::id()));
    let folder = home.join(".sillage");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("cert.der"), b"running").unwrap();
    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = taken.local_addr().unwrap().to_string();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_server"))
        .env("HOME", &home)
        .args(["run", "--local", "--listen", &address, "--data"])
        .arg(&root)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(std::fs::read(folder.join("cert.der")).unwrap(), b"running");
}

/// CL-T02, at the enrollment: the key of the public key file opens the account; another key, or
/// a missing file, does not.
#[test]
fn cl_t02_the_local_device_opens_its_account() {
    let folder = std::env::temp_dir().join(format!("server-local-pub-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join("device.pub");
    let _ = std::fs::remove_file(&file);
    let key = |seed: u8| {
        encode_device_key(&ed25519_dalek::SigningKey::from_bytes(&[seed; 32]).verifying_key())
    };
    let enrolments = Enrollments::empty().with_local_device(file.clone(), "account".to_owned());
    assert_eq!(enrolments.account_of(&key(1)), None, "no file yet");
    std::fs::write(&file, format!("{}\n", key(1))).unwrap();
    assert_eq!(enrolments.account_of(&key(1)), Some("account"));
    assert_eq!(enrolments.account_of(&key(2)), None);
}
