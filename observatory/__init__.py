"""Flask web observatory for Sillage.

The application is deliberately a read/forward adapter. It owns no world
state and performs no simulation; the Rust server remains authoritative.
"""

from __future__ import annotations

import json
import os
from dataclasses import dataclass
from urllib.error import HTTPError, URLError
from urllib.request import Request, urlopen

from flask import Flask, jsonify, render_template, request


@dataclass(frozen=True)
class GatewayResponse:
    status: int
    body: dict


class RustGateway:
    """Small JSON gateway to the read-only Rust observatory interface."""

    def __init__(self, base_url: str | None = None) -> None:
        self.base_url = (
            base_url
            or os.environ.get("SILLAGE_OBSERVATORY_API", "http://127.0.0.1:8787")
        ).rstrip("/")

    def get(self, path: str) -> GatewayResponse:
        if not self.base_url:
            return GatewayResponse(503, unavailable("observatory.api_not_configured"))
        return self._request("GET", path)

    def post(self, path: str, payload: dict) -> GatewayResponse:
        if not self.base_url:
            return GatewayResponse(503, unavailable("observatory.api_not_configured"))
        return self._request("POST", path, payload)

    def _request(self, method: str, path: str, payload: dict | None = None) -> GatewayResponse:
        body = None if payload is None else json.dumps(payload).encode("utf-8")
        request = Request(
            f"{self.base_url}/{path.lstrip('/')}",
            data=body,
            method=method,
            headers={"Accept": "application/json", "Content-Type": "application/json"},
        )
        try:
            with urlopen(request, timeout=5) as response:
                return GatewayResponse(response.status, json.loads(response.read()))
        except (HTTPError, URLError, TimeoutError, json.JSONDecodeError) as error:
            return GatewayResponse(503, unavailable("observatory.api_unavailable", str(error)))


def unavailable(code: str, detail: str | None = None) -> dict:
    value = {"status": "unavailable", "code": code}
    if detail:
        value["detail"] = detail
    return value


def create_app(gateway: RustGateway | None = None) -> Flask:
    app = Flask(__name__)
    app.config["GATEWAY"] = gateway or RustGateway()

    @app.get("/")
    def index():
        return render_template("index.html")

    @app.get("/stations")
    def stations_page():
        return render_template("index.html")

    @app.get("/stations/<station_id>")
    def station(station_id: str):
        return render_template("station.html", station_id=station_id)

    @app.get("/api/world")
    def world():
        return forward("world")

    @app.get("/api/stations")
    def stations():
        return forward("stations")

    @app.get("/api/stations/<station_id>")
    def station_api(station_id: str):
        return forward(f"stations/{station_id}")

    @app.get("/api/sections/<section>")
    def section(section: str):
        allowed = {
            "economy",
            "contracts",
            "fleets",
            "organisations",
            "diplomacy",
            "factlog",
            "character",
            "intentions",
        }
        if section not in allowed:
            return jsonify(unavailable("observatory.section_unknown")), 404
        return forward(section)

    @app.post("/api/intentions")
    def intentions():
        # The privileged loopback endpoint is read-only. Player intentions use
        # the authenticated Rust WebSocket protocol and are not proxied here.
        return jsonify(unavailable("observatory.player_transport_required")), 501

    @app.post("/api/control/time")
    def control_time():
        response = app.config["GATEWAY"].post("control/time", request.get_json(silent=True) or {})
        return jsonify(response.body), response.status

    def forward(path: str):
        response = app.config["GATEWAY"].get(path)
        return jsonify(response.body), response.status

    return app


app = create_app()
