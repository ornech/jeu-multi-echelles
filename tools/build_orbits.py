"""Calcule les orbites des corps du catalogue depuis l'export astronomique, ou vérifie qu'elles concordent.

Spécification : `specs/noyau/positions-orbitales.md`, section 3.2. Outil de développement : ni le noyau ni le serveur
ne le lancent. L'export (`data/astronomy/map_export.json`) n'est pas suivi par git.

    python3 tools/build_orbits.py --plane <corps> [--plane <corps>…] --check
    python3 tools/build_orbits.py --plane <corps> [--plane <corps>…]

`--plane` désigne le corps dont l'orbite donne le plan commun et l'origine des angles des corps qui tournent autour du
même corps central ; il se répète, un par corps central (Déimos pour Mars, la Lune pour la Terre). Les corps traités
sont ceux de `data/catalogue/corps.json` qui sont en orbite ; seules les trois valeurs de leur orbite sont écrites ou
comparées. Le rayon moyen de chaque corps (`rayon_moyen`, en mètres, `specs/noyau/vue-pilote.md`, section 3.1) est aussi
écrit ou comparé : le rayon moyen de l'export, ou à défaut le rayon du volume des trois demi-axes.
"""

import argparse
import json
import math
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BODIES = ROOT / "data" / "catalogue" / "corps.json"
EXPORT = ROOT / "data" / "astronomy" / "map_export.json"
FULL_TURN_NDEG = 360_000_000_000


class OrbitError(Exception):
    """L'export ne permet pas de calculer une orbite."""


def _rotate(x, y, orbit):
    """Du plan d'une orbite (x vers le périastre) au repère écliptique J2000."""
    node, inclination, periapsis = (math.radians(orbit[k]) for k in ("node_deg", "i_deg", "peri_arg_deg"))
    u = (math.cos(periapsis) * x - math.sin(periapsis) * y, math.sin(periapsis) * x + math.cos(periapsis) * y)
    v = (u[0], math.cos(inclination) * u[1], math.sin(inclination) * u[1])
    return (math.cos(node) * v[0] - math.sin(node) * v[1], math.sin(node) * v[0] + math.cos(node) * v[1], v[2])


def elliptic_position(orbit):
    """Position elliptique à la date de l'orbite, en km, dans le repère écliptique J2000."""
    e = orbit["e"]
    if not 0 <= e < 0.5:
        raise OrbitError(f"excentricité {e} hors de ce que traite cet outil")
    mean = math.radians(orbit["mean_anomaly_deg"])
    eccentric = mean
    for _ in range(50):
        eccentric -= (eccentric - e * math.sin(eccentric) - mean) / (1.0 - e * math.cos(eccentric))
    a = orbit["a_km"]
    return _rotate(a * (math.cos(eccentric) - e), a * math.sqrt(1.0 - e * e) * math.sin(eccentric), orbit)


def plane_axes(orbit):
    """Axes du plan commun : vers le nœud ascendant, puis un quart de tour dans le sens du mouvement."""
    node, inclination = math.radians(orbit["node_deg"]), math.radians(orbit["i_deg"])
    along = (math.cos(node), math.sin(node), 0.0)
    across = (-math.cos(inclination) * math.sin(node), math.cos(inclination) * math.cos(node), math.sin(inclination))
    return along, across


def projected(orbit, axes):
    """Coordonnées, dans le plan commun, de la position elliptique d'un corps."""
    position = elliptic_position(orbit)
    return tuple(sum(p * a for p, a in zip(position, axis)) for axis in axes)


def values(orbit, axes):
    """Les trois valeurs d'une ligne : rayon (m), mouvement moyen (ndeg/jour), phase initiale (ndeg)."""
    x, y = projected(orbit, axes)
    return {
        "rayon_d_orbite": round(orbit["a_km"] * 1000),
        "mouvement_moyen": round(orbit["mean_motion_deg_per_day"] * 1e9),
        "phase_initiale": round(math.degrees(math.atan2(y, x)) * 1e9) % FULL_TURN_NDEG,
    }


def orbit_of(export, body, center=None):
    for entry in export["corps"]:
        if entry["id"] == body:
            if "orbit" not in entry:
                raise OrbitError(f"{body} : sans orbite dans l'export")
            if center is not None and entry["centre"] != center:
                raise OrbitError(f"{body} : tourne autour de {entry['centre']} dans l'export, pas de {center}")
            return entry["orbit"]
    raise OrbitError(f"{body} : absent de l'export")


def mean_radius_m(export, body):
    """Le rayon moyen d'un corps de l'export, en mètres entiers."""
    for entry in export["corps"]:
        if entry["id"] == body:
            size = entry.get("size", {})
            if "mean_radius_km" in size:
                return round(size["mean_radius_km"] * 1000)
            if len(size.get("radii_km", [])) == 3:
                a, b, c = size["radii_km"]
                return round((a * b * c) ** (1 / 3) * 1000)
            raise OrbitError(f"{body} : sans rayon dans l'export")
    raise OrbitError(f"{body} : absent de l'export")


def centre_of(export, body):
    for entry in export["corps"]:
        if entry["id"] == body:
            return entry.get("centre")
    raise OrbitError(f"{body} : absent de l'export")


def computed(rows, export, plane):
    """{corps: valeurs calculées} pour les lignes en orbite ; `plane` : un corps, ou un par corps central."""
    planes = [plane] if isinstance(plane, str) else list(plane)
    axes_by_centre = {centre_of(export, p): plane_axes(orbit_of(export, p)) for p in planes}
    epochs = {orbit_of(export, p)["epoch_jd_tdb"] for p in planes}
    result = {}
    for row in rows:
        if "orbiter" not in row:
            continue
        orbit = orbit_of(export, row["id"], row["orbiter"])
        if row["orbiter"] not in axes_by_centre:
            raise OrbitError(f"{row['id']} : aucun plan commun pour le corps central {row['orbiter']}")
        epochs.add(orbit["epoch_jd_tdb"])
        result[row["id"]] = values(orbit, axes_by_centre[row["orbiter"]])
    if len(epochs) > 1:
        raise OrbitError(f"les orbites ne sont pas à une date commune : {sorted(epochs)}")
    for row in rows:
        result.setdefault(row["id"], {})["rayon_moyen"] = mean_radius_m(export, row["id"])
    return result


def differences(rows, export, plane):
    expected = computed(rows, export, plane)
    return [
        f"{row['id']} : {column} = {row.get(column)}, calculé {value}"
        for row in rows if row["id"] in expected
        for column, value in expected[row["id"]].items() if row.get(column) != value
    ]


def rewritten(text, export, plane):
    """Le fichier avec les valeurs calculées, sa mise en forme conservée."""
    for body, row in computed(json.loads(text), export, plane).items():
        start = text.index(f'"id": "{body}"')
        end = text.index("}", start)
        block = text[start:end]
        for column, value in row.items():
            block, found = re.subn(rf'("{column}": )\d+', rf"\g<1>{value}", block)
            if found == 0 and column == "rayon_moyen":
                block, found = re.subn(r'("designation": "[^"]*",)', rf'\g<1>\n    "{column}": {value},', block)
            if found != 1:
                raise OrbitError(f"{body} : colonne {column} introuvable")
        text = text[:start] + block + text[end:]
    return text


def main(argv):
    parser = argparse.ArgumentParser(description="Orbites des corps du catalogue, depuis l'export astronomique.")
    parser.add_argument("--plane", required=True, action="append",
                        help="corps dont l'orbite donne le plan commun de son corps central ; un par corps central")
    parser.add_argument("--check", action="store_true", help="comparer sans écrire")
    parser.add_argument("--export", type=Path, default=EXPORT)
    parser.add_argument("--bodies", type=Path, default=BODIES)
    options = parser.parse_args(argv)
    try:
        export = json.loads(options.export.read_text(encoding="utf-8"))
        text = options.bodies.read_text(encoding="utf-8")
        if options.check:
            found = differences(json.loads(text), export, options.plane)
            for line in found:
                print(f"ÉCART : {line}")
            if found:
                return 1
            print("Orbites : conformes à l'export")
            return 0
        options.bodies.write_text(rewritten(text, export, options.plane), encoding="utf-8")
        print(f"Orbites écrites dans {options.bodies}")
        return 0
    except (OSError, ValueError, KeyError, OrbitError) as error:
        print(f"ERREUR : {error}")
        return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
