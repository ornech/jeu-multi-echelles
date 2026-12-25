"""Calcule les orbites des corps du catalogue depuis l'export astronomique, ou vérifie qu'elles concordent.

Spécification : `specs/noyau/positions-orbitales.md`, section 3.2. Outil de développement : ni le noyau ni le serveur
ne le lancent. L'export (`data/astronomy/map_export.json`) n'est pas suivi par git.

    python3 tools/build_orbits.py --plane <corps> [--plane <corps>…] --check
    python3 tools/build_orbits.py --plane <corps> [--plane <corps>…]

`--plane` désigne le corps dont l'orbite donne le plan commun et l'origine des angles des corps qui tournent autour du
même corps central ; il se répète, un par corps central (Déimos pour Mars, la Lune pour la Terre). Un corps sans orbite
(le Soleil) y désigne l'écliptique J2000, origine à l'équinoxe, pour les corps qui tournent autour de lui
(`specs/noyau/positions-des-etablissements.md`, 3.2). Les éléments publiés à une autre date que celle des plans sont
ramenés à cette date par le mouvement moyen.

Sont aussi écrites ou comparées, quand l'export le permet : la rotation propre (`rotation_initiale`,
`rotation_par_jour`), le rayon de l'orbite synchrone (`rayon_synchrone`, s'il est au-dessus de la surface) et les
distances des points de Lagrange L1 et L2 (`distance_l1`, `distance_l2`, idem) ; pour un corps en orbite, son paramètre
gravitationnel (`parametre_gravitationnel`, en millionièmes de km³/s²). Une colonne absente est ajoutée avant
`statut` ; le fichier est réécrit avec une indentation de deux espaces. Les corps traités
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
J2000_JD = 2451545.0
DAYS_PER_CENTURY = 36525.0
ECLIPTIC_AXES = ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0))
COLUMNS = ("rayon_moyen", "rayon_d_orbite", "mouvement_moyen", "phase_initiale", "rotation_initiale",
           "rotation_par_jour", "rayon_synchrone", "distance_l1", "distance_l2", "parametre_gravitationnel")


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


def at_date(orbit, date):
    """L'orbite ramenée à la date `date` (jour julien) par son mouvement moyen."""
    if orbit["epoch_jd_tdb"] == date:
        return orbit
    advanced = orbit["mean_anomaly_deg"] + orbit["mean_motion_deg_per_day"] * (date - orbit["epoch_jd_tdb"])
    return {**orbit, "mean_anomaly_deg": advanced % 360.0, "epoch_jd_tdb": date}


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


def entry_of(export, body):
    for entry in export["corps"]:
        if entry["id"] == body:
            return entry
    raise OrbitError(f"{body} : absent de l'export")


def obliquity_rad(export):
    for constant in export.get("constantes", []):
        if constant["id"] == "obliquity_arcsec":
            return math.radians(float(constant["valeur"]) / 3600.0)
    raise OrbitError("obliquité absente de l'export")


def rotation(export, body, axes, date):
    """(angle du méridien d'origine dans le plan commun à `date`, en ndeg ; rotation en ndeg par jour, négative quand elle
    va contre le sens des angles du plan), ou None.

    Sans méridien publié, l'angle vaut 0 et la rotation vient de la période (simplification `unknown_orientation`)."""
    spin = entry_of(export, body).get("rotation")
    if spin is None:
        return None
    if "meridian_deg" in spin:
        days = date - J2000_JD
        centuries = days / DAYS_PER_CENTURY
        ra = math.radians(spin["pole_ra_deg"][0] + spin["pole_ra_deg"][1] * centuries)
        dec = math.radians(spin["pole_dec_deg"][0] + spin["pole_dec_deg"][1] * centuries)
        rate = spin["meridian_deg"][1]
        w = math.radians(spin["meridian_deg"][0] + rate * days)
        pole = (math.cos(dec) * math.cos(ra), math.cos(dec) * math.sin(ra), math.sin(dec))
        node = (-math.sin(ra), math.cos(ra), 0.0)
        third = (pole[1] * node[2] - pole[2] * node[1], pole[2] * node[0] - pole[0] * node[2],
                 pole[0] * node[1] - pole[1] * node[0])
        meridian = tuple(math.cos(w) * n + math.sin(w) * m for n, m in zip(node, third))
        eps = obliquity_rad(export)
        ecliptic = (meridian[0], math.cos(eps) * meridian[1] + math.sin(eps) * meridian[2],
                    -math.sin(eps) * meridian[1] + math.cos(eps) * meridian[2])
        x, y = (sum(p * a for p, a in zip(ecliptic, axis)) for axis in axes)
        along, across = axes
        normal = (along[1] * across[2] - along[2] * across[1], along[2] * across[0] - along[0] * across[2],
                  along[0] * across[1] - along[1] * across[0])
        north = (pole[0], math.cos(eps) * pole[1] + math.sin(eps) * pole[2],
                 -math.sin(eps) * pole[1] + math.cos(eps) * pole[2])
        # Seen from the side the angles of the plane are counted on.
        if sum(p * n for p, n in zip(north, normal)) < 0:
            rate = -rate
        initial = round(math.degrees(math.atan2(y, x)) * 1e9) % FULL_TURN_NDEG
    else:
        rate = 360.0 * 24.0 / spin["period_hours"]
        initial = 0
    if rate == 0:
        raise OrbitError(f"{body} : sans rotation propre")
    return initial, round(rate * 1e9)


def gm_km3_s2(export, body):
    """La constante de gravitation du corps, ou None s'il n'en a pas, ou s'il manque à l'export."""
    entry = next((entry for entry in export["corps"] if entry["id"] == body), {})
    gm = entry.get("gm")
    return None if gm is None else gm["km3_s2"]


def synchronous_radius_m(export, body, rate_ndeg_per_day):
    """Rayon de l'orbite dont la période égale la rotation propre : (GM · P² / 4π²)^(1/3), en mètres."""
    gm = gm_km3_s2(export, body)
    if gm is None:
        return None
    period_s = 86400.0 * FULL_TURN_NDEG / abs(rate_ndeg_per_day)
    return round((gm * period_s ** 2 / (4 * math.pi ** 2)) ** (1 / 3) * 1000)


def lagrange_m(mu, radius_m):
    """Distances au corps de L1 (vers le corps central) et L2 (à l'opposé), en mètres : racines de l'équation des
    points colinéaires du problème restreint, le corps central en -mu, le corps en 1 - mu (unité : le rayon d'orbite)."""
    def force(x):
        return x - (1 - mu) * (x + mu) / abs(x + mu) ** 3 - mu * (x - 1 + mu) / abs(x - 1 + mu) ** 3

    def root(low, high):
        for _ in range(200):
            middle = (low + high) / 2
            if force(low) * force(middle) <= 0:
                high = middle
            else:
                low = middle
        return (low + high) / 2

    body = 1 - mu
    l1 = root(-mu + 1e-12, body - 1e-15)
    l2 = root(body + 1e-15, 2.0)
    return round((body - l1) * radius_m), round((l2 - body) * radius_m)


def computed(rows, export, plane):
    """{corps: valeurs calculées} ; `plane` : un corps, ou un par corps central. Un corps sans orbite désigne l'écliptique
    pour ses propres satellites."""
    planes = [plane] if isinstance(plane, str) else list(plane)
    axes_by_centre = {}
    epochs = set()
    for p in planes:
        entry = entry_of(export, p)
        if "orbit" in entry:
            axes_by_centre[entry["centre"]] = plane_axes(entry["orbit"])
            epochs.add(entry["orbit"]["epoch_jd_tdb"])
        else:
            axes_by_centre[p] = ECLIPTIC_AXES
    if len(epochs) > 1:
        raise OrbitError(f"les orbites des plans ne sont pas à une date commune : {sorted(epochs)}")
    date = epochs.pop() if epochs else None
    result = {}
    for row in rows:
        if "orbiter" not in row:
            continue
        orbit = orbit_of(export, row["id"], row["orbiter"])
        if row["orbiter"] not in axes_by_centre:
            raise OrbitError(f"{row['id']} : aucun plan commun pour le corps central {row['orbiter']}")
        if date is None:
            date = orbit["epoch_jd_tdb"]
        result[row["id"]] = values(at_date(orbit, date), axes_by_centre[row["orbiter"]])
    for row in rows:
        values_of = result.setdefault(row["id"], {})
        radius = mean_radius_m(export, row["id"])
        values_of["rayon_moyen"] = radius
        axes = axes_by_centre.get(row["id"]) or axes_by_centre.get(row.get("orbiter"))
        spin = rotation(export, row["id"], axes, date) if axes is not None and date is not None else None
        if spin is not None:
            values_of["rotation_initiale"], values_of["rotation_par_jour"] = spin
            synchronous = synchronous_radius_m(export, row["id"], spin[1])
            if synchronous is not None and synchronous > radius:
                values_of["rayon_synchrone"] = synchronous
        if "orbiter" in row:
            gm, centre = gm_km3_s2(export, row["id"]), gm_km3_s2(export, row["orbiter"])
            if gm is not None and round(gm * 1e6) > 0:
                values_of["parametre_gravitationnel"] = round(gm * 1e6)
            if gm is not None and centre is not None:
                l1, l2 = lagrange_m(gm / (gm + centre), values_of["rayon_d_orbite"])
                if l1 > radius:
                    values_of["distance_l1"] = l1
                if l2 > radius:
                    values_of["distance_l2"] = l2
    return result


def differences(rows, export, plane):
    expected = computed(rows, export, plane)
    return [
        f"{row['id']} : {column} = {row.get(column)}, calculé {value}"
        for row in rows if row["id"] in expected
        for column, value in expected[row["id"]].items() if row.get(column) != value
    ]


def rewritten(text, export, plane):
    """Le fichier avec les valeurs calculées : colonnes existantes à leur place, nouvelles avant `statut`."""
    rows = json.loads(text)
    found = computed(rows, export, plane)
    out = []
    for row in rows:
        update = found.get(row["id"], {})
        fresh = [column for column in COLUMNS if column in update and column not in row]
        rebuilt = {}
        for key, value in row.items():
            if key == "statut":
                rebuilt.update((column, update[column]) for column in fresh)
                fresh = []
            rebuilt[key] = update.get(key, value)
        rebuilt.update((column, update[column]) for column in fresh)
        out.append(rebuilt)
    return json.dumps(out, ensure_ascii=False, indent=2) + "\n"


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
