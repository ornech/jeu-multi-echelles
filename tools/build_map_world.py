#!/usr/bin/env python3
"""Write the world export read by the system map (specs/noyau/carte-monde-de-depart.md, section 2.2)."""

import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_DATA = ROOT / "data" / "monde-reference"
DEFAULT_CATALOGUE = ROOT / "data" / "catalogue"
DEFAULT_OUT = ROOT / "data" / "astronomy" / "map_world.json"

DIMENSIONS = ("longueur", "largeur", "hauteur")


class Refusal(Exception):
    pass


def _name(row, kind):
    name = row.get("nom")
    if not isinstance(name, str) or not name:
        raise Refusal(f"{kind} {row.get('id')} : nom absent")
    return name


def _rows(directory, file_name):
    return json.loads((directory / file_name).read_text(encoding="utf-8"))


def _positive_int(value):
    return isinstance(value, int) and not isinstance(value, bool) and value > 0


def _sheet(directory, kind, identifier):
    path = directory / f"{identifier}.json"
    if not path.is_file():
        raise Refusal(f"{kind} {identifier} : fiche absente")
    return json.loads(path.read_text(encoding="utf-8"))


def _diameter(place, catalogue):
    """A place without an archetype says nothing about its size."""
    archetype = place.get("archetype")
    if archetype is None:
        return None
    sheet = _sheet(catalogue / "archetypes", "archétype", archetype)
    if not isinstance(sheet.get("statut"), str) or not sheet["statut"]:
        raise Refusal(f"archétype {archetype} : statut absent")
    diameter = sheet.get("diametre_m")
    if not _positive_int(diameter):
        raise Refusal(f"archétype {archetype} : diametre_m invalide")
    return diameter


def _dimensions(vessel, catalogue):
    class_id = vessel.get("etre_de_classe")
    if not isinstance(class_id, str) or not class_id:
        raise Refusal(f"vaisseau {vessel.get('id')} : classe absente")
    sheet = _sheet(catalogue / "vaisseaux", "classe", class_id)
    dimensions = sheet.get("dimensions_m")
    if not isinstance(dimensions, dict) or not all(
        _positive_int(dimensions.get(name)) for name in DIMENSIONS
    ):
        raise Refusal(f"classe {class_id} : dimensions_m invalides")
    return {name: dimensions[name] for name in DIMENSIONS}


def build(data_dir, catalogue_dir):
    """Stations are places attached to a body; vessels are those moored at or holding near one."""
    stations = []
    for place in _rows(data_dir, "lieu.json"):
        if place.get("se_rattacher") is None:
            continue
        station = {"id": place["id"], "nom": _name(place, "station"),
                   "corps": place["se_rattacher"]}
        diameter = _diameter(place, catalogue_dir)
        if diameter is not None:
            station["diametre_m"] = diameter
        stations.append(station)
    moorings = {station["id"] for station in stations}
    vessels = []
    for vessel in _rows(data_dir, "vaisseau.json"):
        moored, holding = vessel.get("amarrer"), vessel.get("attendre")
        if moored is not None and holding is not None:
            raise Refusal(f"vaisseau {vessel.get('id')} : à quai et en attente")
        station = holding if moored is None else moored
        if station not in moorings:
            continue
        row = {
            "id": vessel["id"],
            "nom": _name(vessel, "vaisseau"),
            "immatriculation": vessel["identite_permanente"],
            "station": station,
            "dimensions_m": _dimensions(vessel, catalogue_dir),
        }
        if moored is None:
            row["attente"] = True
        vessels.append(row)
    return {
        "version_format": 3,
        "stations": sorted(stations, key=lambda row: row["id"]),
        "vaisseaux": sorted(vessels, key=lambda row: row["id"]),
    }


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--data", type=Path, default=DEFAULT_DATA)
    parser.add_argument("--catalogue", type=Path, default=DEFAULT_CATALOGUE)
    parser.add_argument("--out", type=Path, default=DEFAULT_OUT)
    args = parser.parse_args(argv)
    try:
        export = build(args.data, args.catalogue)
    except Refusal as refusal:
        print(f"Refus : {refusal}", file=sys.stderr)
        return 1
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(export, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"{args.out} : {len(export['stations'])} station(s), {len(export['vaisseaux'])} vaisseau(x)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
