//! The network loop: one task per connection over TLS and WebSocket, each driving a
//! `Connection` state machine. Shared by `server run` and the end-to-end tests.

use std::sync::Arc;

use futures_util::{SinkExt, StreamExt};
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;
use tokio_tungstenite::tungstenite::Message;

use crate::connection::Server;

/// Accepts connections forever; returns only on a listener error.
pub async fn serve(
    listener: TcpListener,
    acceptor: TlsAcceptor,
    server: Arc<Server>,
) -> Result<(), String> {
    loop {
        let (tcp, _) = listener.accept().await.map_err(|e| e.to_string())?;
        let (server, acceptor) = (Arc::clone(&server), acceptor.clone());
        // One task per connection; the `Arc<Server>` is the only thing they share.
        tokio::spawn(async move {
            let Ok(tls) = acceptor.accept(tcp).await else {
                return;
            };
            let Ok(mut ws) = tokio_tungstenite::accept_async(tls).await else {
                return;
            };
            let mut conn = server.connect();
            while let Some(Ok(message)) = ws.next().await {
                let Message::Text(text) = message else { break };
                let reply = conn.receive(text.as_str());
                if let Some(send) = reply.send {
                    let Ok(json) = serde_json::to_string(&send) else {
                        break;
                    };
                    if ws.send(Message::text(json)).await.is_err() {
                        break;
                    }
                }
                if reply.close {
                    break;
                }
            }
        });
    }
}
