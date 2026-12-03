"""World export of the system map (specs/noyau/carte-tailles-reelles.md, section 3.2;
specs/noyau/carte-monde-de-depart.md, section 2.2)."""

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
    {"id": 7, "nom": "Zz second", "se_rattacher": "zz_moon", "archetype": "zz_relais"},
    {"id": 3, "nom": "Zz first", "se_rattacher": "zz_rock"},
    {"id": 4, "se_rattacher": None},
    {"id": 5, "nom": "Zz unattached"},
]
VESSELS = [
    {"id": 9, "nom": "Zz boat", "identite_permanente": "ZZ-9", "amarrer": 7,
     "etre_de_classe": "zz_boat"},
    {"id": 8, "nom": "Zz elsewhere", "identite_permanente": "ZZ-8", "amarrer": 5},
    {"id": 6, "nom": "Zz adrift", "identite_permanente": "ZZ-6"},
    {"id": 11, "nom": "Zz waiting", "identite_permanente": "ZZ-11", "attendre": 3,
     "etre_de_classe": "zz_boat"},
    {"id": 12, "nom": "Zz waiting elsewhere", "identite_permanente": "ZZ-12", "attendre": 5},
]
ARCHETYPES = {
    "zz_relais": {
        "id": "zz_relais", "diametre_m": 300, "statut": "CHOIX FICTIF", "source": "aucune",
        "provisoire": "one_size_per_archetype", "remplace_par": "la taille propre du lieu",
    },
}
CLASSES = {
    "zz_boat": {"id": "zz_boat",
                "dimensions_m": {"longueur": 60, "largeur": 18, "hauteur": 14}},
}


class BuildMapWorld(unittest.TestCase):
    def run_tool(self, places, vessels, archetypes=None, classes=None):
        with tempfile.TemporaryDirectory() as folder:
            data = Path(folder) / "world"
            data.mkdir()
            catalogue = Path(folder) / "catalogue"
            (data / "lieu.json").write_text(json.dumps(places), encoding="utf-8")
            (data / "vaisseau.json").write_text(json.dumps(vessels), encoding="utf-8")
            self.write_sheets(catalogue / "archetypes", ARCHETYPES if archetypes is None else archetypes)
            self.write_sheets(catalogue / "vaisseaux", CLASSES if classes is None else classes)
            out = Path(folder) / "out" / "world.json"
            with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()) as errors:
                code = build_map_world.main(
                    ["--data", str(data), "--catalogue", str(catalogue), "--out", str(out)])
            written = json.loads(out.read_text(encoding="utf-8")) if out.exists() else None
            return code, written, errors.getvalue()

    @staticmethod
    def write_sheets(directory, sheets):
        directory.mkdir(parents=True, exist_ok=True)
        for identifier, sheet in sheets.items():
            (directory / f"{identifier}.json").write_text(json.dumps(sheet), encoding="utf-8")

    # TR-T01, TR-T02, CMD-T02
    def test_exports_station_diameters_and_vessel_dimensions(self):
        code, written, _ = self.run_tool(PLACES, VESSELS)
        self.assertEqual(code, 0)
        self.assertEqual(written, {
            "version_format": 3,
            "stations": [
                {"id": 3, "nom": "Zz first", "corps": "zz_rock"},
                {"id": 7, "nom": "Zz second", "corps": "zz_moon", "diametre_m": 300},
            ],
            "vaisseaux": [
                {"id": 9, "nom": "Zz boat", "immatriculation": "ZZ-9", "station": 7,
                 "dimensions_m": {"longueur": 60, "largeur": 18, "hauteur": 14}},
                {"id": 11, "nom": "Zz waiting", "immatriculation": "ZZ-11", "station": 3,
                 "dimensions_m": {"longueur": 60, "largeur": 18, "hauteur": 14},
                 "attente": True},
            ],
        })

    # CMD-T03
    def test_refuses_a_vessel_both_moored_and_holding_without_writing(self):
        both = [dict(VESSELS[0], attendre=3)]
        code, written, errors = self.run_tool(PLACES, both)
        self.assertEqual(code, 1)
        self.assertIsNone(written)
        self.assertIn("vaisseau 9", errors)

    # CSV-T02
    def test_refuses_a_nameless_station_or_vessel_without_writing(self):
        nameless_place = [{"id": 3, "se_rattacher": "zz_rock"}]
        nameless_vessel = [{"id": 9, "nom": "", "identite_permanente": "ZZ-9", "amarrer": 7,
                            "etre_de_classe": "zz_boat"}]
        for places, vessels, culprit in [
            (nameless_place, [], "station 3"),
            (PLACES, nameless_vessel, "vaisseau 9"),
        ]:
            code, written, errors = self.run_tool(places, vessels)
            self.assertEqual(code, 1)
            self.assertIsNone(written)
            self.assertIn(culprit, errors)

    # TR-T03
    def test_refuses_a_size_it_cannot_read_without_writing(self):
        unknown_archetype = [dict(PLACES[0], archetype="zz_absent")]
        no_diameter = {"zz_relais": {"id": "zz_relais", "statut": "CHOIX FICTIF"}}
        no_class = [dict(VESSELS[0], etre_de_classe=None)]
        unknown_class = {}
        no_dimensions = {"zz_boat": {"id": "zz_boat"}}
        for places, vessels, archetypes, classes, culprit in [
            (unknown_archetype, VESSELS, None, None, "archétype zz_absent"),
            (PLACES, VESSELS, no_diameter, None, "archétype zz_relais"),
            (PLACES, no_class, None, None, "vaisseau 9"),
            (PLACES, VESSELS, None, unknown_class, "classe zz_boat"),
            (PLACES, VESSELS, None, no_dimensions, "classe zz_boat"),
        ]:
            code, written, errors = self.run_tool(places, vessels, archetypes, classes)
            self.assertEqual(code, 1)
            self.assertIsNone(written)
            self.assertIn(culprit, errors)


if __name__ == "__main__":
    unittest.main()
