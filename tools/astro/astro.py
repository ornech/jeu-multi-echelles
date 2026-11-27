"""Builds the map export (JSON) from local astronomical files.

Specification: specs/noyau/import-astronomique.md. No network, no database.
"""

import argparse
import datetime
import hashlib
import json
import math
import os
import re
import sys
import tempfile
from pathlib import Path

import elements
import spk
import text_kernel
from astro_error import AstroError

HERE = Path(__file__).resolve().parent
DEFAULT_ENTRY = HERE / "entry.json"
BIBLIOGRAPHY = HERE.parent.parent / "docs" / "sources.bib"

DESIGN_DECISION = "DÉCISION DE CONCEPTION"
STATUSES = (
    "RÉEL",
    "PROJECTION",
    "FICTION DOCUMENTÉE PROVISOIRE",
    "SOURCE À VÉRIFIER",
    DESIGN_DECISION,
    "CHOIX FICTIF",
)
FRAME = "ecliptic_j2000"
ALL_ORBITS = "*"
SBDB_VERSION = "1.0"
# Export name of each orbital element, with the SBDB column that carries it.
ASTEROID_ELEMENTS = {
    "a_km": "a",
    "e": "e",
    "i_deg": "i",
    "node_deg": "om",
    "peri_arg_deg": "w",
    "mean_anomaly_deg": "ma",
    "mean_motion_deg_per_day": "n",
}


def require(mapping, key, owner):
    value = mapping.get(key)
    if value is None or (isinstance(value, str) and not value.strip()):
        raise AstroError(f"{owner}: missing field {key}")
    return value


def number(value, owner):
    """A finite number rounded to 12 significant digits."""
    try:
        result = float(value)
    except (TypeError, ValueError) as error:
        raise AstroError(f"{owner}: not a number: {value!r}") from error
    if not math.isfinite(result):
        raise AstroError(f"{owner}: not a finite number")
    return float(f"{result:.12g}") + 0.0


def bibliography_keys(path):
    return set(re.findall(r"^@\w+\{\s*([^,\s]+)\s*,", Path(path).read_text("utf-8"), re.M))


def check_provenance(item, owner, keys, key_required):
    status = require(item, "statut", owner)
    if status not in STATUSES:
        raise AstroError(f"{owner}: unknown status {status!r}")
    key = item.get("cle")
    if key is None:
        if key_required or status != DESIGN_DECISION:
            raise AstroError(f"{owner}: missing bibliography key")
    elif key not in keys:
        raise AstroError(f"{owner}: key {key} absent from the bibliography")


class Files:
    """The pinned files: each one is read once, checked, then parsed from those bytes."""

    def __init__(self, directory, declarations, keys):
        self.sources, self.contents, self.parsed = [], {}, {}
        for item in declarations:
            file_id = require(item, "id", "file")
            if file_id in self.contents:
                raise AstroError(f"file {file_id}: declared twice")
            check_provenance(item, f"file {file_id}", keys, key_required=True)
            name = require(item, "nom", file_id)
            try:
                data = (Path(directory) / name).read_bytes()
            except OSError as error:
                raise AstroError(f"{name}: cannot be read ({error.strerror})") from error
            fingerprint = hashlib.sha256(data).hexdigest()
            if fingerprint != require(item, "sha256", file_id):
                raise AstroError(f"{name}: fingerprint differs from the entry file")
            self.contents[file_id] = (name, data)
            self.sources.append({
                "id": file_id,
                "cle": item["cle"],
                "fichier": name,
                "sha256": fingerprint,
                "consultee_le": require(item, "consultee_le", file_id),
                "statut": item["statut"],
            })

    def content(self, file_id):
        if file_id not in self.contents:
            raise AstroError(f"unknown source {file_id}")
        return self.contents[file_id]

    def spk(self, file_id):
        if file_id not in self.parsed:
            name, data = self.content(file_id)
            self.parsed[file_id] = spk.SpkFile(data, name)
        return self.parsed[file_id]


def entry_body(item, files, physical, physical_id, obliquity, julian_date):
    body_id = require(item, "id", "body")
    body = {"id": body_id, "type": require(item, "type", body_id)}
    orbit = item.get("orbit")
    if orbit is not None:
        body["centre"] = require(item, "centre", body_id)
        file_id = require(orbit, "file", body_id)
        et = (julian_date - 2451545.0) * 86400.0
        try:
            position, velocity = files.spk(file_id).relative_state(
                require(orbit, "target", body_id), require(orbit, "center", body_id), et
            )
            gm = sum(files.spk(f).gm(key) for f, key in require(orbit, "gm", body_id))
            values = elements.from_state(
                elements.to_ecliptic(position, obliquity),
                elements.to_ecliptic(velocity, obliquity),
                gm,
            )
        except AstroError as error:
            raise AstroError(f"{body_id}: {error}") from error
        body["orbit"] = {
            "frame": FRAME,
            "epoch_jd_tdb": julian_date,
            **{key: number(value, body_id) for key, value in values.items()},
            "source": file_id,
        }
    code = item.get("physical_code")
    if code is not None:
        radii = text_kernel.numbers(physical, f"BODY{code}_RADII")
        if radii is not None:
            if len(radii) != 3 or min(radii) <= 0:
                raise AstroError(f"{body_id}: BODY{code}_RADII must hold three positive radii")
            body["size"] = {
                "radii_km": [number(r, body_id) for r in radii],
                "source": physical_id,
            }
        meridian = text_kernel.numbers(physical, f"BODY{code}_PM")
        if meridian is not None:
            if len(meridian) < 2 or meridian[1] == 0:
                raise AstroError(f"{body_id}: BODY{code}_PM holds no rotation rate")
            body["rotation"] = {
                "period_hours": number(360.0 / meridian[1] * 24.0, body_id),
                "source": physical_id,
            }
    return body


def asteroid_bodies(name, data, source, centre, au_km):
    try:
        document = json.loads(data)
        version = document["signature"]["version"]
        count, columns, rows = int(document["count"]), document["fields"], document["data"]
    except (ValueError, KeyError, TypeError) as error:
        raise AstroError(f"{name}: unreadable small-body answer ({error})") from error
    if version != SBDB_VERSION:
        raise AstroError(f"{name}: unexpected signature version {version}")
    if count != len(rows):
        raise AstroError(f"{name}: {count} rows announced, {len(rows)} found")
    bodies = []
    for index, row in enumerate(rows):
        if len(row) != len(columns):
            raise AstroError(f"{name}: row {index} does not match the columns")
        values = {
            k: v.strip() if isinstance(v, str) else v for k, v in zip(columns, row)
        }
        values = {k: v for k, v in values.items() if v is not None and v != ""}
        body_id = f"ast-{require(values, 'spkid', f'{name} row {index}')}"
        if require(values, "equinox", body_id) != "J2000":
            raise AstroError(f"{body_id}: frame other than J2000")
        orbit = {"frame": FRAME, "epoch_jd_tdb": number(require(values, "epoch", body_id), body_id)}
        for key, column in ASTEROID_ELEMENTS.items():
            value = number(require(values, column, body_id), body_id)
            orbit[key] = number(value * au_km, body_id) if key == "a_km" else value
        if orbit["a_km"] <= 0 or not 0 <= orbit["e"] < 1:
            raise AstroError(f"{body_id}: the orbit is not closed")
        orbit["source"] = source
        body = {"id": body_id, "type": "asteroid", "centre": centre}
        if "full_name" in values:
            body["name"] = values["full_name"]
        body["orbit"] = orbit
        if "diameter" in values:
            radius = number(values["diameter"], body_id) / 2.0
            body["size"] = {"mean_radius_km": number(radius, body_id), "source": source}
        composition = {}
        if "albedo" in values:
            composition["albedo"] = number(values["albedo"], body_id)
        for key, column in (("spectral_class_smass", "spec_B"), ("spectral_class_tholen", "spec_T")):
            if column in values:
                composition[key] = values[column]
        if composition:
            body["composition"] = {**composition, "source": source}
        if "rot_per" in values:
            body["rotation"] = {"period_hours": number(values["rot_per"], body_id), "source": source}
        bodies.append(body)
    return bodies


def build(files_directory, epoch, entry, keys):
    """The export as a dictionary, from the entry data and the pinned files."""
    files = Files(files_directory, require(entry, "fichiers", "entry"), keys)
    constants, published = {}, []
    for item in require(entry, "constantes", "entry"):
        constant_id = require(item, "id", "constant")
        check_provenance(item, constant_id, keys, key_required=False)
        constants[constant_id] = number(require(item, "valeur", constant_id), constant_id)
        published.append({k: item[k] for k in ("id", "valeur", "statut", "cle") if k in item})
    au_km = require(constants, "au_m", "constants") / 1000.0
    obliquity = require(constants, "obliquity_arcsec", "constants")

    physical_id = require(entry, "noyau_physique", "entry")
    physical = text_kernel.parse(files.content(physical_id)[1].decode("latin-1"))
    julian_date = epoch.toordinal() + 1721424.5
    bodies = [
        entry_body(item, files, physical, physical_id, obliquity, julian_date)
        for item in require(entry, "corps", "entry")
    ]
    asteroids = require(entry, "asteroides", "entry")
    source = require(asteroids, "source", "asteroids")
    bodies += asteroid_bodies(
        *files.content(source), source, require(asteroids, "centre", "asteroids"), au_km
    )

    ids = set()
    for body in bodies:
        if body["id"] in ids:
            raise AstroError(f"{body['id']}: identifier used twice")
        ids.add(body["id"])
    for body in bodies:
        if "centre" in body and body["centre"] not in ids:
            raise AstroError(f"{body['id']}: unknown central body {body['centre']}")

    simplifications = []
    for item in require(entry, "provisoire", "entry"):
        name = require(item, "id", "simplification")
        concerned = require(item, "concerne", name)
        if concerned == ALL_ORBITS:
            concerned = [b["id"] for b in bodies if "orbit" in b]
        unknown = sorted(set(concerned) - ids)
        if unknown:
            raise AstroError(f"{name}: unknown body {unknown[0]}")
        simplifications.append({
            "id": name,
            "remplace_par": require(item, "remplace_par", name),
            "concerne": sorted(concerned),
        })

    return {
        "version_format": 1,
        "sources": files.sources,
        "constantes": published,
        "provisoire": simplifications,
        "corps": sorted(bodies, key=lambda b: b["id"]),
    }


def write(export, path):
    """Replaces the export in one step."""
    text = json.dumps(export, ensure_ascii=False, indent=1, allow_nan=False) + "\n"
    path.parent.mkdir(parents=True, exist_ok=True)
    handle, temporary = tempfile.mkstemp(dir=path.parent, suffix=".tmp")
    try:
        with os.fdopen(handle, "w", encoding="utf-8", newline="\n") as stream:
            stream.write(text)
        os.chmod(temporary, 0o644)
        os.replace(temporary, path)
    finally:
        if os.path.exists(temporary):
            os.remove(temporary)


def main(argv=None, bibliography=BIBLIOGRAPHY):
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--files", required=True, type=Path)
    parser.add_argument("--epoch", required=True, type=datetime.date.fromisoformat)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--entry", type=Path, default=DEFAULT_ENTRY)
    options = parser.parse_args(argv)
    try:
        entry = json.loads(options.entry.read_text("utf-8"))
        export = build(
            options.files.expanduser(), options.epoch, entry, bibliography_keys(bibliography)
        )
        write(export, options.out)
    except (AstroError, OSError, ValueError) as error:
        print(f"refused: {error}", file=sys.stderr)
        return 1
    counts = {}
    for body in export["corps"]:
        counts[body["type"]] = counts.get(body["type"], 0) + 1
    summary = ", ".join(f"{kind}: {count}" for kind, count in sorted(counts.items()))
    print(f"{options.out}: {len(export['corps'])} bodies ({summary})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
