//! S9: visible debts. Each test is ignored and says why; none passes by accident.

#[test]
#[ignore = "debt S9: WebAuthn (docs/sources.bib: webauthn2021) is not implemented; the device key is Ed25519 for now"]
fn webauthn_authenticates_the_device() {
    unimplemented!("WebAuthn, source webauthn2021 (a-verifier)");
}

#[test]
#[ignore = "debt S9: account recovery after losing the device is not specified yet"]
fn an_account_is_recovered_after_the_device_is_lost() {
    unimplemented!("account recovery");
}
