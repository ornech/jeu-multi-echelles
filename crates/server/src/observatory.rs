//! Loopback HTTP adapter for the privileged development observatory.
//!
//! Reads are projections from the world. Administrative time controls are
//! deliberately narrow and still pass through the Rust server.

use std::sync::Arc;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use crate::connection::Server;

pub async fn serve(listener: TcpListener, server: Arc<Server>) -> Result<(), String> {
    loop {
        let (stream, _) = listener.accept().await.map_err(|error| error.to_string())?;
        let server = Arc::clone(&server);
        tokio::spawn(async move {
            let _ = answer(stream, server).await;
        });
    }
}

async fn answer(mut stream: TcpStream, server: Arc<Server>) -> Result<(), String> {
    let mut request = [0u8; 4096];
    let size = stream
        .read(&mut request)
        .await
        .map_err(|error| error.to_string())?;
    let text = std::str::from_utf8(&request[..size]).map_err(|error| error.to_string())?;
    let request_line = text.lines().next().unwrap_or("");
    let method = request_line.split_whitespace().next().unwrap_or("GET");
    let path = request_line.split_whitespace().nth(1).unwrap_or("/");
    let body = text
        .split_once("\r\n\r\n")
        .map(|(_, body)| body)
        .unwrap_or("");
    let response = match (method, path) {
        ("GET", "/world") | ("GET", "/stations") | ("GET", "/economy") => server
            .observatory_snapshot()
            .map_or_else(unavailable, |snapshot| json_response(200, snapshot)),
        ("GET", "/contracts")
        | ("GET", "/fleets")
        | ("GET", "/organisations")
        | ("GET", "/diplomacy")
        | ("GET", "/factlog")
        | ("GET", "/character")
        | ("GET", "/intentions") => server
            .observatory_snapshot()
            .map(|snapshot| section(snapshot, path))
            .map_or_else(unavailable, |value| json_response(200, value)),
        ("GET", path) if path.starts_with("/stations/") => path
            .trim_start_matches("/stations/")
            .parse::<u64>()
            .ok()
            .and_then(|id| server.observatory_station(kernel::EntityId(id)))
            .map_or_else(
                || {
                    json_response(
                        404,
                        serde_json::json!({
                            "status": "unavailable",
                            "code": "observatory.station_not_found",
                        }),
                    )
                },
                |station| json_response(200, station),
            ),
        ("GET", "/control/time") => time_status(&server),
        ("POST", "/control/time") => control_time(&server, body),
        _ => json_response(
            404,
            serde_json::json!({
                "status": "unavailable",
                "code": "observatory.route_not_found",
            }),
        ),
    };
    stream
        .write_all(response.as_bytes())
        .await
        .map_err(|error| error.to_string())
}

fn section(snapshot: serde_json::Value, path: &str) -> serde_json::Value {
    let key = match path {
        "/contracts" => "contracts",
        "/factlog" => "events",
        _ => {
            return serde_json::json!({
                "status": "unavailable",
                "code": "observatory.section_unavailable",
                "section": path.trim_start_matches('/'),
                "tick": snapshot["tick"],
            });
        }
    };
    let value = if key == "contracts" {
        snapshot["projections"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|projection| {
                projection["delivery"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .cloned()
            })
            .collect()
    } else {
        snapshot[key].clone()
    };
    let mut result = serde_json::json!({
        "tick": snapshot["tick"],
        "time": snapshot["time"],
        "projection": key,
    });
    result[key] = value;
    if key == "contracts" {
        result["history"] = snapshot["history"]["contracts"].clone();
        result["contract_diagnostics"] = snapshot["history"]["contract_diagnostics"].clone();
        result["publication_refusals"] = snapshot["history"]["publication_refusals"].clone();
        result["events"] = serde_json::json!(
            snapshot["economic_events"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|event| event["type"].as_str().is_some_and(|kind| {
                    kind.starts_with("delivery.") || kind.starts_with("cargo.")
                }))
                .cloned()
                .collect::<Vec<_>>()
        );
    }
    result
}

fn control_time(server: &Server, body: &str) -> String {
    let payload: serde_json::Value = match serde_json::from_str(body) {
        Ok(value) => value,
        Err(_) => {
            return json_response(
                400,
                serde_json::json!({"status": "error", "code": "observatory.invalid_json"}),
            );
        }
    };
    let action = payload["action"].as_str().unwrap_or("");
    let result = match action {
        "pause" => {
            server.observatory_set_paused(true);
            Ok(server.current_tick())
        }
        "resume" => {
            server.observatory_set_paused(false);
            Ok(server.current_tick())
        }
        "advance" => {
            let result = if let Some(target) = payload["target_tick"].as_u64() {
                server.observatory_advance_to(target)
            } else {
                server.observatory_advance(payload["ticks"].as_u64().unwrap_or(0))
            };
            result.map(Some)
        }
        _ => Err("observatory.unknown_time_action".to_owned()),
    };
    match result {
        Ok(tick) => json_response(
            200,
            serde_json::json!({
                "status": "ok",
                "tick": tick,
                "paused": server.observatory_paused(),
                "time": server
                    .current_tick()
                    .and_then(|tick| server.world_time().map(|time| {
                        serde_json::json!({
                            "tick": tick,
                            "world_ms_per_tick": time.region_tick_ms,
                            "time_scale": time.k,
                        })
                    })),
            }),
        ),
        Err(code) => json_response(409, serde_json::json!({"status": "error", "code": code})),
    }
}

fn time_status(server: &Server) -> String {
    match (server.current_tick(), server.world_time()) {
        (Some(tick), Some(time)) => json_response(
            200,
            serde_json::json!({
                "status": "ok",
                "tick": tick,
                "paused": server.observatory_paused(),
                "world_ms_per_tick": time.region_tick_ms,
                "time_scale": time.k,
            }),
        ),
        _ => unavailable(),
    }
}

fn unavailable() -> String {
    json_response(
        503,
        serde_json::json!({
            "status": "unavailable",
            "code": "observatory.world_not_loaded",
        }),
    )
}

fn json_response(status: u16, body: serde_json::Value) -> String {
    let body = body.to_string();
    let phrase = match status {
        200 => "OK",
        404 => "Not Found",
        503 => "Service Unavailable",
        _ => "Error",
    };
    format!(
        "HTTP/1.1 {status} {phrase}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}
