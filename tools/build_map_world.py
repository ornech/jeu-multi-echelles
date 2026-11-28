#!/usr/bin/env python3
"""Write the world export read by the system map (specs/noyau/carte-stations-et-vaisseaux.md)."""

import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_DATA = ROOT / "data" / "monde-reference"
DEFAULT_OUT = ROOT / "data" / "astronomy" / "map_world.json"


class Refusal(Exception):
    pass


def _name(row, kind):
    name = row.get("nom")
    if not isinstance(name, str) or not name:
        raise Refusal(f"{kind} {row.get('id')} : nom absent")
    return name


def _rows(data_dir, file_name):
    return json.loads((data_dir / file_name).read_text(encoding="utf-8"))


def build(data_dir):
    """Stations are places attached to a body; vessels are those moored at one of them."""
    stations = [
        {"id": place["id"], "nom": _name(place, "station"), "corps": place["se_rattacher"]}
        for place in _rows(data_dir, "lieu.json")
        if place.get("se_rattacher") is not None
    ]
    moorings = {station["id"] for station in stations}
    vessels = [
        {
            "id": vessel["id"],
            "nom": _name(vessel, "vaisseau"),
            "immatriculation": vessel["identite_permanente"],
            "station": vessel["amarrer"],
        }
        for vessel in _rows(data_dir, "vaisseau.json")
        if vessel.get("amarrer") in moorings
    ]
    return {
        "version_format": 1,
        "stations": sorted(stations, key=lambda row: row["id"]),
        "vaisseaux": sorted(vessels, key=lambda row: row["id"]),
    }


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--data", type=Path, default=DEFAULT_DATA)
    parser.add_argument("--out", type=Path, default=DEFAULT_OUT)
    args = parser.parse_args(argv)
    try:
        export = build(args.data)
    except Refusal as refusal:
        print(f"Refus : {refusal}", file=sys.stderr)
        return 1
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(export, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"{args.out} : {len(export['stations'])} station(s), {len(export['vaisseaux'])} vaisseau(x)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
