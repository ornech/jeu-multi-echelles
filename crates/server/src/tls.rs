//! Risk 8: tokio, tokio-tungstenite, rustls, tokio-rustls and aws-lc-rs compile and work together.
//! WebSocket over TLS 1.3 on 127.0.0.1, pinned self-signed certificate.

use std::sync::Arc;

use futures_util::{SinkExt, StreamExt};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName};
use tokio::net::{TcpListener, TcpStream};
use tokio_rustls::{TlsAcceptor, TlsConnector};
use tokio_tungstenite::tungstenite::Message;

struct Identity {
    cert: CertificateDer<'static>,
    key: PrivatePkcs8KeyDer<'static>,
}

fn self_signed() -> Identity {
    let ck = rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).unwrap();
    Identity {
        cert: ck.cert.der().clone(),
        key: PrivatePkcs8KeyDer::from(ck.signing_key.serialize_der()),
    }
}

/// Starts a server that echoes one WebSocket text message; returns its port.
async fn start_server(id: &Identity) -> u16 {
    let config = protocol::server_config(
        vec![id.cert.clone()],
        PrivateKeyDer::Pkcs8(id.key.clone_key()),
    )
    .unwrap();
    let acceptor = TlsAcceptor::from(config);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        loop {
            let (tcp, _) = listener.accept().await.unwrap();
            let acceptor = acceptor.clone();
            tokio::spawn(async move {
                let Ok(tls) = acceptor.accept(tcp).await else {
                    return; // handshake refused: nothing to serve
                };
                let Ok(mut ws) = tokio_tungstenite::accept_async(tls).await else {
                    return;
                };
                if let Some(Ok(Message::Text(t))) = ws.next().await {
                    let _ = ws.send(Message::Text(format!("echo:{t}").into())).await;
                }
            });
        }
    });
    port
}

async fn connect(
    port: u16,
    config: Arc<rustls::ClientConfig>,
) -> Result<tokio_tungstenite::WebSocketStream<tokio_rustls::client::TlsStream<TcpStream>>, String>
{
    let tcp = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let name = ServerName::try_from("localhost").unwrap();
    let tls = TlsConnector::from(config)
        .connect(name, tcp)
        .await
        .map_err(|e| format!("tls: {e}"))?;
    let (ws, _) = tokio_tungstenite::client_async("wss://localhost/", tls)
        .await
        .map_err(|e| format!("ws: {e}"))?;
    Ok(ws)
}

#[tokio::test]
async fn a_websocket_message_goes_through_tls_13_with_the_pinned_certificate() {
    let id = self_signed();
    let port = start_server(&id).await;
    let config = protocol::client_config(id.cert.clone()).unwrap();
    let mut ws = connect(port, config).await.unwrap();
    ws.send(Message::Text("hello".into())).await.unwrap();
    let reply = ws.next().await.unwrap().unwrap();
    assert_eq!(reply, Message::Text("echo:hello".into()));
}

#[tokio::test]
async fn a_tls_12_client_is_refused() {
    let id = self_signed();
    let port = start_server(&id).await;
    let mut roots = rustls::RootCertStore::empty();
    roots.add(id.cert.clone()).unwrap();
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let config = rustls::ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS12])
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
    let err = connect(port, Arc::new(config)).await.unwrap_err();
    eprintln!("tls 1.2 refusal: {err}");
    assert!(err.starts_with("tls:"), "{err}");
}

#[tokio::test]
async fn a_certificate_that_is_not_the_pinned_one_is_refused() {
    let id = self_signed();
    let port = start_server(&id).await;
    let other = self_signed(); // another certificate for the same name
    let config = protocol::client_config(other.cert.clone()).unwrap();
    let err = connect(port, config).await.unwrap_err();
    eprintln!("pinning refusal: {err}");
    assert!(err.starts_with("tls:"), "{err}");
}
