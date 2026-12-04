"""PO-T12 and PO-T13 of specs/noyau/positions-orbitales.md.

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

PLANES = {"mars": "deimos", "earth": "moon"}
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
        for column in ("rayon_moyen", "rayon_d_orbite", "mouvement_moyen", "phase_initiale"):
            rows = json.loads(build_orbits.BODIES.read_text(encoding="utf-8"))
            changed = next(row for row in rows if "orbiter" in row)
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
            axes = build_orbits.plane_axes(build_orbits.orbit_of(export, PLANES[row["orbiter"]]))
            orbit = build_orbits.orbit_of(export, row["id"], row["orbiter"])
            ellipse = build_orbits.projected(orbit, axes)
            gap = math.dist(circle, [1000.0 * c for c in ellipse])
            # 2 %, or what the circle costs an orbit of this eccentricity (JF, 2026-12-03).
            self.assertLess(gap, max(0.02, 2 * orbit["e"]) * radius, row["id"])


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

    def test_the_values_are_whole_and_the_layout_is_kept(self):
        text = build_orbits.rewritten(self.text, self.export, "zedplane")
        self.assertEqual(
            text,
            self.text.replace('"orbiter": "zed", "rayon_moyen": 1', '"orbiter": "zed", "rayon_moyen": 2000')
            .replace('"zed", "rayon_moyen": 1', '"zed", "rayon_moyen": 50000')
            .replace('"rayon_d_orbite": 1', '"rayon_d_orbite": 100000')
            .replace('"mouvement_moyen": 1', '"mouvement_moyen": 2500000000')
            .replace('"phase_initiale": 1', '"phase_initiale": 270000000000'),
        )
        self.assertEqual(build_orbits.differences(json.loads(text), self.export, "zedplane"), [])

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

    def test_another_center_or_another_date_is_refused(self):
        rows = json.loads(self.text)
        self.export["corps"][1]["centre"] = "elsewhere"
        with self.assertRaises(build_orbits.OrbitError):
            build_orbits.computed(rows, self.export, "zedplane")
        self.export["corps"][1].update(centre="zed", orbit=fictitious_orbit(epoch_jd_tdb=2.0))
        with self.assertRaises(build_orbits.OrbitError):
            build_orbits.computed(rows, self.export, "zedplane")


if __name__ == "__main__":
    unittest.main()
