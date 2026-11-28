"""World export of the system map (specs/noyau/carte-stations-et-vaisseaux.md)."""

import contextlib
import io
import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "tools"))

import build_map_world  # noqa: E402

PLACES = [
    {"id": 7, "nom": "Zz second", "se_rattacher": "zz_moon"},
    {"id": 3, "nom": "Zz first", "se_rattacher": "zz_rock"},
    {"id": 4, "se_rattacher": None},
    {"id": 5, "nom": "Zz unattached"},
]
VESSELS = [
    {"id": 9, "nom": "Zz boat", "identite_permanente": "ZZ-9", "amarrer": 7},
    {"id": 8, "nom": "Zz elsewhere", "identite_permanente": "ZZ-8", "amarrer": 5},
    {"id": 6, "nom": "Zz adrift", "identite_permanente": "ZZ-6"},
]


class BuildMapWorld(unittest.TestCase):
    def run_tool(self, places, vessels):
        with tempfile.TemporaryDirectory() as folder:
            data = Path(folder)
            (data / "lieu.json").write_text(json.dumps(places), encoding="utf-8")
            (data / "vaisseau.json").write_text(json.dumps(vessels), encoding="utf-8")
            out = data / "out" / "world.json"
            with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()) as errors:
                code = build_map_world.main(["--data", str(data), "--out", str(out)])
            written = json.loads(out.read_text(encoding="utf-8")) if out.exists() else None
            return code, written, errors.getvalue()

    # CSV-T01
    def test_exports_attached_stations_and_their_moored_vessels(self):
        code, written, _ = self.run_tool(PLACES, VESSELS)
        self.assertEqual(code, 0)
        self.assertEqual(written, {
            "version_format": 1,
            "stations": [
                {"id": 3, "nom": "Zz first", "corps": "zz_rock"},
                {"id": 7, "nom": "Zz second", "corps": "zz_moon"},
            ],
            "vaisseaux": [
                {"id": 9, "nom": "Zz boat", "immatriculation": "ZZ-9", "station": 7},
            ],
        })

    # CSV-T02
    def test_refuses_a_nameless_station_or_vessel_without_writing(self):
        nameless_place = [{"id": 3, "se_rattacher": "zz_rock"}]
        nameless_vessel = [{"id": 9, "nom": "", "identite_permanente": "ZZ-9", "amarrer": 7}]
        for places, vessels, culprit in [
            (nameless_place, [], "station 3"),
            (PLACES, nameless_vessel, "vaisseau 9"),
        ]:
            code, written, errors = self.run_tool(places, vessels)
            self.assertEqual(code, 1)
            self.assertIsNone(written)
            self.assertIn(culprit, errors)


if __name__ == "__main__":
    unittest.main()
