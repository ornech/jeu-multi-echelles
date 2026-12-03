"""Builds the map export (JSON) from local astronomical files.

Specification: specs/noyau/import-astronomique.md. No network, no database.
"""

import argparse
import datetime
import hashlib
import json
import math
import mmap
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
FORMAT_VERSION = 4
# Size of the parts in which an orbit file is hashed.
CHUNK = 1 << 20
CATEGORIES = ("rocky", "metallic", "icy", "gas_giant", "ice_giant")
# Provisional designation as the file tables write it: S, year, planet letter, number.
DESIGNATION = re.compile(r"S[/_]?(\d{4})[/_]?([A-Za-z])[/_]?(\d+)")
# Selections of bodies a simplification may ask for instead of listing them.
WITHOUT_MASS = "satellites_without_mass"
CATEGORISED = "categorised"
ESTIMATED = "estimated_sizes"
PERIODIC = "periodic_rotation"
# Export name of each orientation polynomial, with the text kernel variable that carries it.
ORIENTATION = {"pole_ra_deg": "POLE_RA", "pole_dec_deg": "POLE_DEC", "meridian_deg": "PM"}
# Periodic terms of the orientation, left out of the export.
PERIODIC_TERMS = ("NUT_PREC_RA", "NUT_PREC_DEC", "NUT_PREC_PM")
# Export name of each orbital element, with the SBDB column that carries it.
SMALL_BODY_ELEMENTS = {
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


def usual_name(raw):
    """A provisional designation in its usual form; any other name unchanged."""
    match = DESIGNATION.fullmatch(raw)
    if match is None:
        return raw
    year, letter, rank = match.groups()
    return f"S/{year} {letter.upper()} {int(rank)}"


def load(path):
    """Content and fingerprint of a file; an orbit file is mapped, never read in one block."""
    if path.suffix != ".bsp":
        data = path.read_bytes()
        return data, hashlib.sha256(data).hexdigest()
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        while part := stream.read(CHUNK):
            digest.update(part)
        empty = stream.tell() == 0
        data = b"" if empty else mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ)
    return data, digest.hexdigest()


class Files:
    """The pinned files: each one is checked, then parsed from the content that was opened."""

    def __init__(self, directory, declarations, keys):
        self.sources, self.contents, self.parsed = [], {}, {}
        for item in declarations:
            file_id = require(item, "id", "file")
            if file_id in self.contents:
                raise AstroError(f"file {file_id}: declared twice")
            check_provenance(item, f"file {file_id}", keys, key_required=True)
            name = require(item, "nom", file_id)
            try:
                data, fingerprint = load(Path(directory) / name)
            except OSError as error:
                raise AstroError(f"{name}: cannot be read ({error.strerror})") from error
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


def published_gm(files, body_id, declared):
    """The body's own parameter as the export field, or None when it is not published."""
    file_id, key = declared
    try:
        value = files.spk(file_id).gm(key)
    except AstroError as error:
        raise AstroError(f"{body_id}: {error}") from error
    return {"km3_s2": number(value, body_id), "source": file_id} if value > 0 else None


def orientation(physical, code, body_id):
    """Pole and prime meridian polynomials, three coefficients each, as published; empty
    unless the text kernel gives all three."""
    found = {}
    for field, suffix in ORIENTATION.items():
        name = f"BODY{code}_{suffix}"
        values = text_kernel.numbers(physical, name)
        if values is None:
            continue
        if not 1 <= len(values) <= 3 or not all(math.isfinite(v) for v in values):
            raise AstroError(f"{body_id}: {name} must hold one to three finite coefficients")
        found[field] = values + [0.0] * (3 - len(values))
    return found if len(found) == len(ORIENTATION) else {}


def with_periodic_terms(bodies, items, physical):
    """Ids of the oriented bodies whose periodic terms the export leaves out."""
    codes = {item["id"]: item.get("physical_code") for item in items}
    return [
        body["id"] for body in bodies
        if "meridian_deg" in body.get("rotation", {})
        and any(
            any(text_kernel.numbers(physical, f"BODY{codes[body['id']]}_{suffix}") or [])
            for suffix in PERIODIC_TERMS
        )
    ]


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
    declared = item.get("mass")
    if declared is not None:
        mass = published_gm(files, body_id, declared)
        if mass is not None:
            body["gm"] = mass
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
                **orientation(physical, code, body_id),
                "source": physical_id,
            }
    return body


def group_satellites(group, declared, files, context):
    """The moons of one file around one planet, and the ids computed without their mass."""
    file_id = require(group, "fichier", "satellite group")
    centre = require(group, "centre", file_id)
    if centre not in declared:
        raise AstroError(f"{file_id}: unknown central body {centre}")
    planet = declared[centre]
    planet_code = require(planet, "physical_code", centre)
    planet_mass = require(planet, "mass", centre)
    names = group.get("noms", {})
    bodies, without_mass = [], []
    for code in require(group, "codes", file_id):
        body_id = f"sat-{code}"
        row = files.spk(file_id).body_row(code)
        own = [file_id, str(code)] if row is not None and row[1] > 0 else None
        item = {
            "id": body_id, "type": "satellite", "centre": centre, "physical_code": code,
            "orbit": {"file": file_id, "target": code, "center": planet_code,
                      "gm": [planet_mass] + ([own] if own else [])},
        }
        if own:
            item["mass"] = own
        else:
            without_mass.append(body_id)
        body = entry_body(item, files, *context)
        if str(code) in names:
            body["name"] = names[str(code)]
        elif row is not None:
            body["name"] = usual_name(row[0])
        else:
            raise AstroError(f"{body_id}: missing name")
        bodies.append(body)
    return bodies, without_mass


def estimation_rule(item, keys):
    """The checked data of the size estimate (specification, 3.7)."""
    owner = "estimation"
    check_provenance(item, owner, keys, key_required=False)
    rule = {
        "constant_km": number(require(item, "constante_km", owner), owner),
        "threshold": number(require(item, "seuil_h", owner), owner),
        "key": require(item, "cle_de_tirage", owner),
        "status": item["statut"],
    }
    if rule["constant_km"] <= 0:
        raise AstroError(f"{owner}: constante_km must be positive")
    for name in ("albedo_brillant", "albedo_autre"):
        bounds = require(item, name, owner)
        if not isinstance(bounds, list) or len(bounds) != 2:
            raise AstroError(f"{owner}: {name} must hold a minimum and a maximum")
        low, high = (number(bound, owner) for bound in bounds)
        if not 0 < low <= high:
            raise AstroError(f"{owner}: {name} is not a range of positive albedos")
        rule[name] = (low, high)
    return rule


def estimated_size(body_id, magnitude, rule):
    """Size drawn from the brightness: the same body always gets the same albedo."""
    digest = hashlib.sha256(f"{rule['key']}:{body_id}".encode()).digest()
    draw = int.from_bytes(digest[:8], "big") / 2**64
    bright = magnitude < rule["threshold"]
    low, high = rule["albedo_brillant" if bright else "albedo_autre"]
    albedo = number(low + (high - low) * draw, body_id)
    diameter = rule["constant_km"] / math.sqrt(albedo) * 10.0 ** (-magnitude / 5.0)
    return {
        "mean_radius_km": number(diameter / 2.0, body_id),
        "statut": rule["status"],
        "estimated_from": {"h": magnitude, "albedo": albedo},
    }


def small_bodies(name, data, source, kind, rules, au_km, estimate=None):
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
        spkid = str(require(values, "spkid", f"{name} row {index}"))
        if spkid in rules["excluded"]:
            continue
        comet = values.get("class") in rules["comet_classes"]
        body_id = rules.get("named", {}).get(spkid) or f"{'com' if comet else 'ast'}-{spkid}"
        if require(values, "equinox", body_id) != "J2000":
            raise AstroError(f"{body_id}: frame other than J2000")
        orbit = {"frame": FRAME, "epoch_jd_tdb": number(require(values, "epoch", body_id), body_id)}
        for key, column in SMALL_BODY_ELEMENTS.items():
            value = number(require(values, column, body_id), body_id)
            orbit[key] = number(value * au_km, body_id) if key == "a_km" else value
        if orbit["a_km"] <= 0 or not 0 <= orbit["e"] < 1:
            raise AstroError(f"{body_id}: the orbit is not closed")
        orbit["source"] = source
        body = {"id": body_id, "type": "comet" if comet else kind, "centre": rules["centre"]}
        if "full_name" in values:
            body["name"] = values["full_name"]
        body["orbit"] = orbit
        if "GM" in values:
            body["gm"] = {"km3_s2": number(values["GM"], body_id), "source": source}
        if "diameter" in values:
            radius = number(values["diameter"], body_id) / 2.0
            body["size"] = {"mean_radius_km": number(radius, body_id), "source": source}
        elif estimate is not None and not comet and "H" in values:
            body["size"] = estimated_size(body_id, number(values["H"], body_id), estimate)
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


def categorise(bodies, items):
    """Gives their composition category to the exported bodies; returns their ids."""
    by_id, declared, found = {body["id"]: body for body in bodies}, set(), []
    for item in items:
        body_id = require(item, "id", "category")
        value = require(item, "categorie", body_id)
        status = require(item, "statut", body_id)
        if body_id in declared:
            raise AstroError(f"{body_id}: category declared twice")
        declared.add(body_id)
        if value not in CATEGORIES:
            raise AstroError(f"{body_id}: unknown category {value!r}")
        if status != DESIGN_DECISION:
            raise AstroError(f"{body_id}: status of a category must be {DESIGN_DECISION}")
        if body_id in by_id:
            by_id[body_id]["category"] = {"value": value, "statut": status}
            found.append(body_id)
    return found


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
    context = (physical, physical_id, obliquity, julian_date)
    items = require(entry, "corps", "entry")
    bodies = [entry_body(item, files, *context) for item in items]
    declared = {item["id"]: item for item in items}
    without_mass = []
    for group in entry.get("satellites", []):
        moons, lacking = group_satellites(group, declared, files, context)
        bodies += moons
        without_mass += lacking
    small = require(entry, "petits_corps", "entry")
    rules = {
        "centre": require(small, "centre", "small bodies"),
        "comet_classes": set(small.get("classes_de_comete", [])),
        "excluded": {str(spkid) for spkid in small.get("ecartes", [])},
        "named": {str(spkid): name for spkid, name in small.get("noms", {}).items()},
    }
    for item in require(small, "fichiers", "small bodies"):
        source = require(item, "source", "small bodies")
        kind = require(item, "type", source)
        estimate = None
        if item.get("taille_estimee"):
            estimate = estimation_rule(require(entry, "estimation", "entry"), keys)
        bodies += small_bodies(*files.content(source), source, kind, rules, au_km, estimate)

    ids = set()
    for body in bodies:
        if body["id"] in ids:
            raise AstroError(f"{body['id']}: identifier used twice")
        ids.add(body["id"])
    for body in bodies:
        if "centre" in body and body["centre"] not in ids:
            raise AstroError(f"{body['id']}: unknown central body {body['centre']}")

    # The items of the satellite groups carry their code in their identifier.
    coded = items + [
        {"id": f"sat-{code}", "physical_code": code}
        for group in entry.get("satellites", []) for code in group["codes"]
    ]
    selections = {
        PERIODIC: with_periodic_terms(bodies, coded, physical),
        ALL_ORBITS: [b["id"] for b in bodies if "orbit" in b],
        WITHOUT_MASS: without_mass,
        CATEGORISED: categorise(bodies, entry.get("compositions", [])),
        ESTIMATED: [b["id"] for b in bodies if "estimated_from" in b.get("size", {})],
    }
    simplifications = []
    for item in require(entry, "provisoire", "entry"):
        name = require(item, "id", "simplification")
        concerned = require(item, "concerne", name)
        if isinstance(concerned, str):
            if concerned not in selections:
                raise AstroError(f"{name}: unknown selection {concerned!r}")
            concerned = selections[concerned]
        unknown = sorted(set(concerned) - ids)
        if unknown:
            raise AstroError(f"{name}: unknown body {unknown[0]}")
        simplifications.append({
            "id": name,
            "remplace_par": require(item, "remplace_par", name),
            "concerne": sorted(concerned),
        })

    return {
        "version_format": FORMAT_VERSION,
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
