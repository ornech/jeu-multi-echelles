"""Flask web observatory for Sillage.

The application is deliberately a read/forward adapter. It owns no world
state and performs no simulation; the Rust server remains authoritative.
"""

from __future__ import annotations

import json
import os
from dataclasses import dataclass
from pathlib import Path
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

    @app.get("/contracts")
    def contracts_page():
        return render_template("contracts.html")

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

    @app.get("/api/catalogue/goods")
    def catalogue_goods():
        path = Path(__file__).resolve().parents[1] / "data" / "catalogue" / "bien.json"
        try:
            goods = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            return jsonify(unavailable("observatory.catalogue_unavailable")), 503
        return jsonify({"goods": [
            {"code": good["code"], "id": good["id"], "designation": good["designation"]}
            for good in goods
            if isinstance(good, dict) and "code" in good and "id" in good
        ]})

    @app.post("/api/control/time")
    def control_time():
        payload = request.get_json(silent=True) or {}
        ticks = payload.get("ticks")
        target_tick = payload.get("target_tick")
        action = payload.get("action")
        valid_ticks = (
            isinstance(ticks, int) and not isinstance(ticks, bool) and 1 <= ticks <= 10_000_000
        )
        valid_target = (
            isinstance(target_tick, int)
            and not isinstance(target_tick, bool)
            and 0 <= target_tick <= 10_000_000_000
        )
        valid_advance = action == "advance" and (
            valid_target and ticks is None or valid_ticks and target_tick is None
        )
        if action in {"pause", "resume"}:
            return forward_post("control/time", {"action": action})
        if not valid_advance:
            return jsonify(unavailable("observatory.invalid_time_advance")), 400
        forwarded = {"action": "advance"}
        if target_tick is not None:
            forwarded["target_tick"] = target_tick
        else:
            forwarded["ticks"] = ticks
        return forward_post("control/time", forwarded)

    @app.get("/api/control/time")
    def time_status():
        return forward("control/time")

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

    def forward(path: str):
        response = app.config["GATEWAY"].get(path)
        return jsonify(response.body), response.status

    def forward_post(path: str, payload: dict):
        response = app.config["GATEWAY"].post(path, payload)
        return jsonify(response.body), response.status

    return app


app = create_app()
