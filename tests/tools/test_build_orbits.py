"""PO-T12 and PO-T13 of specs/noyau/positions-orbitales.md; PE-T01 and PE-T02 of
specs/noyau/positions-des-etablissements.md.

Both read the astronomical export, which git does not track: without it they are skipped, and
the run says so. The other tests use a deliberately fictitious export.
"""

import contextlib
import io
import json
import math
import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(REPO / "tools"))

import build_orbits  # noqa: E402

PLANES = {"mars": "deimos", "earth": "moon", "sun": "sun",
          "jupiter": "sat-503", "saturn": "sat-606", "neptune": "sat-801"}
PLANE_ARGUMENTS = [argument for plane in PLANES.values() for argument in ("--plane", plane)]
NO_EXPORT = "astronomical export absent (data/astronomy/map_export.json): PO-T12/PO-T13 not run"


def run(*arguments):
    output = io.StringIO()
    with contextlib.redirect_stdout(output):
        code = build_orbits.main(list(arguments))
    return code, output.getvalue()


@unittest.skipUnless(build_orbits.EXPORT.exists(), NO_EXPORT)
class DeliveredOrbits(unittest.TestCase):
    def test_po_t12_the_delivered_file_agrees_with_the_export(self):
        code, output = run(*PLANE_ARGUMENTS, "--check")
        self.assertEqual(code, 0, output)

    def test_po_t12_a_changed_value_fails_the_check(self):
        for column in build_orbits.COLUMNS:
            rows = json.loads(build_orbits.BODIES.read_text(encoding="utf-8"))
            changed = next(row for row in rows if column in row)
            changed[column] += 1
            with tempfile.TemporaryDirectory() as directory:
                path = Path(directory) / "corps.json"
                path.write_text(json.dumps(rows), encoding="utf-8")
                code, output = run(*PLANE_ARGUMENTS, "--check", "--bodies", str(path))
            self.assertEqual(code, 1, output)
            self.assertIn(f"{changed['id']} : {column}", output)

    def test_po_t13_positions_at_time_zero_stay_close_to_the_elliptic_ones(self):
        export = json.loads(build_orbits.EXPORT.read_text(encoding="utf-8"))
        rows = json.loads(build_orbits.BODIES.read_text(encoding="utf-8"))
        orbiting = [row for row in rows if "orbiter" in row]
        self.assertTrue(orbiting)
        for row in orbiting:
            radius = row["rayon_d_orbite"]
            phase = math.radians(row["phase_initiale"] / 1e9)
            circle = (radius * math.cos(phase), radius * math.sin(phase))
            plane = PLANES[row["orbiter"]]
            axes = (build_orbits.ECLIPTIC_AXES if plane == row["orbiter"]
                    else build_orbits.plane_axes(build_orbits.orbit_of(export, plane)))
            orbit = build_orbits.orbit_of(export, row["id"], row["orbiter"])
            date = build_orbits.orbit_of(export, "moon")["epoch_jd_tdb"]
            ellipse = build_orbits.projected(build_orbits.at_date(orbit, date), axes)
            gap = math.dist(circle, [1000.0 * c for c in ellipse])
            # 2 %, or what the circle costs an orbit of this eccentricity (JF, 2026-12-03).
            self.assertLess(gap, max(0.02, 2 * orbit["e"]) * radius, row["id"])


@unittest.skipUnless(build_orbits.EXPORT.exists(), NO_EXPORT)
class KnownValues(unittest.TestCase):
    """PE-T02: the computed values stay close to the known ones."""

    def test_pe_t02_synchronous_orbits_and_lagrange_points(self):
        rows = {row["id"]: row for row in json.loads(build_orbits.BODIES.read_text(encoding="utf-8"))}
        satellites = [row for row in rows.values() if row.get("orbiter") in rows
                      and "orbiter" in rows[row["orbiter"]] and "distance_l1" in row]
        self.assertTrue(satellites)
        known = {"earth": ("rayon_synchrone", 42_164_000, 1_000), "mars": ("rayon_synchrone", 20_428_000, 2_000)}
        for body, (column, value, margin) in known.items():
            self.assertLess(abs(rows[body][column] - value), margin, body)
        moon = rows["moon"]
        self.assertLess(abs(moon["distance_l1"] - 58_200_000), 500_000)
        self.assertLess(abs(moon["distance_l2"] - 64_700_000), 500_000)
        for row in rows.values():
            for column in ("rayon_synchrone", "distance_l1", "distance_l2"):
                if column in row:
                    self.assertGreater(row[column], row["rayon_moyen"], (row["id"], column))


def fictitious_orbit(**changes):
    orbit = {"a_km": 100.0, "e": 0.0, "i_deg": 0.0, "node_deg": 0.0, "peri_arg_deg": 0.0,
             "mean_anomaly_deg": 30.0, "mean_motion_deg_per_day": 2.5, "epoch_jd_tdb": 1.0}
    return {**orbit, **changes}


class FictitiousOrbits(unittest.TestCase):
    """Orbits and mean radii of fictitious bodies (the radius: specs/noyau/vue-pilote.md, VP-T01)."""

    def setUp(self):
        self.export = {"corps": [
            {"id": "zed", "size": {"mean_radius_km": 50.0}},
            {"id": "zedplane", "centre": "zed", "orbit": fictitious_orbit()},
            {"id": "zedother", "centre": "zed", "orbit": fictitious_orbit(mean_anomaly_deg=-90.0),
             "size": {"radii_km": [4.0, 2.0, 1.0]}},
        ]}
        self.text = ('[\n  {"id": "zed", "rayon_moyen": 1},\n  {"id": "zedother", "orbiter": "zed", "rayon_moyen": 1,\n'
                     '   "rayon_d_orbite": 1, "mouvement_moyen": 1, "phase_initiale": 1}\n]\n')

    def test_the_values_are_whole_and_new_columns_come_before_the_status(self):
        text = json.dumps([{"id": "zed", "rayon_moyen": 1, "statut": "RÉEL"},
                           {"id": "zedother", "orbiter": "zed", "rayon_moyen": 1, "rayon_d_orbite": 1,
                            "mouvement_moyen": 1, "phase_initiale": 1, "statut": "RÉEL"}])
        rows = json.loads(build_orbits.rewritten(text, self.export, "zedplane"))
        self.assertEqual(rows[1], {"id": "zedother", "orbiter": "zed", "rayon_moyen": 2000,
                                   "rayon_d_orbite": 100000, "mouvement_moyen": 2500000000,
                                   "phase_initiale": 270000000000, "statut": "RÉEL"})
        self.assertEqual(rows[0]["rayon_moyen"], 50000)
        self.assertEqual(build_orbits.differences(rows, self.export, "zedplane"), [])

    def test_pe_t01_a_rotation_gives_its_columns_before_the_status(self):
        self.export["corps"][0].update(gm={"km3_s2": 1.0e6}, rotation={"period_hours": 24.0})
        self.export["corps"][2]["gm"] = {"km3_s2": 100.0}
        text = json.dumps([{"id": "zed", "rayon_moyen": 1, "statut": "RÉEL"},
                           {"id": "zedother", "orbiter": "zed", "rayon_moyen": 1, "rayon_d_orbite": 1,
                            "mouvement_moyen": 1, "phase_initiale": 1, "statut": "RÉEL"}])
        rows = json.loads(build_orbits.rewritten(text, self.export, "zedplane"))
        self.assertEqual(list(rows[0]), ["id", "rayon_moyen", "rotation_initiale", "rotation_par_jour",
                                         "rayon_synchrone", "statut"])
        self.assertEqual(rows[0]["rotation_par_jour"], 360_000_000_000)
        self.assertEqual(rows[0]["rotation_initiale"], 0)
        self.assertIn("distance_l1", rows[1])
        self.assertLess(rows[1]["distance_l1"], rows[1]["distance_l2"])

    def test_a_body_that_turns_backwards_has_a_negative_rotation_and_a_synchronous_orbit(self):
        self.export["corps"][0].update(gm={"km3_s2": 1.0e6}, rotation={"period_hours": -24.0})
        rows = [{"id": "zed"}, {"id": "zedother", "orbiter": "zed"}]
        values = build_orbits.computed(rows, self.export, "zedplane")["zed"]
        self.assertEqual(values["rotation_par_jour"], -360_000_000_000)
        self.assertGreater(values["rayon_synchrone"], 0)

    def test_only_a_body_in_orbit_carries_its_gravitational_parameter(self):
        self.export["corps"][0].update(gm={"km3_s2": 1.0e6})
        self.export["corps"][2]["gm"] = {"km3_s2": 100.25}
        rows = [{"id": "zed"}, {"id": "zedother", "orbiter": "zed"}]
        values = build_orbits.computed(rows, self.export, "zedplane")
        self.assertEqual(values["zedother"]["parametre_gravitationnel"], 100_250_000)
        self.assertNotIn("parametre_gravitationnel", values["zed"])

    def test_each_central_body_has_its_own_plane(self):
        self.export["corps"].append({"id": "yonplane", "centre": "yon", "orbit": fictitious_orbit(
            i_deg=40.0, node_deg=70.0, mean_anomaly_deg=10.0), "size": {"mean_radius_km": 1.0}})
        rows = [{"id": "zedother", "orbiter": "zed"}, {"id": "yonplane", "orbiter": "yon"}]
        both = build_orbits.computed(rows, self.export, ["zedplane", "yonplane"])
        self.assertEqual(both["zedother"], build_orbits.computed(rows[:1], self.export, "zedplane")["zedother"])
        self.assertEqual(both["yonplane"]["phase_initiale"], 10_000_000_000)
        with self.assertRaises(build_orbits.OrbitError):
            build_orbits.computed(rows, self.export, ["zedplane"])

    def test_a_body_without_size_is_refused(self):
        del self.export["corps"][0]["size"]
        with self.assertRaises(build_orbits.OrbitError):
            build_orbits.computed(json.loads(self.text), self.export, "zedplane")

    def test_another_center_is_refused_and_another_date_is_brought_to_the_common_one(self):
        rows = json.loads(self.text)
        self.export["corps"][1]["centre"] = "elsewhere"
        with self.assertRaises(build_orbits.OrbitError):
            build_orbits.computed(rows, self.export, "zedplane")
        # 2.5 degrees a day: a day later, the same orbit stands 2.5 degrees behind.
        self.export["corps"][1].update(centre="zed")
        self.export["corps"][2]["orbit"] = fictitious_orbit(mean_anomaly_deg=-92.5, epoch_jd_tdb=0.0)
        later = build_orbits.computed(rows, self.export, "zedplane")["zedother"]["phase_initiale"]
        self.assertEqual(later, 270_000_000_000)


if __name__ == "__main__":
    unittest.main()
