"""Deck tile assembly (specs/noyau/tuiles-du-pont.md, section 5)."""

import contextlib
import io
import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "tools"))

import build_deck_plan  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
TILES = ROOT / "tools" / "deck_tiles.json"

CATEGORIES = [
    "propulsion", "power", "heat_rejection", "life_support", "structure_armor",
    "sensors_comms", "navigation", "cargo", "medical", "security",
]

REFERENCE_PIECES = [
    {"id": "bridge", "genre": "bridge", "rect": [2, 6, 6, 6]},
    {"id": "corridor", "genre": "corridor", "rect": [8, 6, 38, 6]},
    {"id": "quarters", "genre": "quarters", "rect": [8, 12, 8, 4]},
    {"id": "mess", "genre": "mess", "rect": [8, 2, 8, 4]},
    {"id": "propulsion", "genre": "system_room", "categorie": "propulsion", "rect": [16, 12, 6, 4]},
    {"id": "power", "genre": "system_room", "categorie": "power", "rect": [22, 12, 6, 4]},
    {"id": "heat_rejection", "genre": "system_room", "categorie": "heat_rejection", "rect": [28, 12, 6, 4]},
    {"id": "life_support", "genre": "system_room", "categorie": "life_support", "rect": [34, 12, 6, 4]},
    {"id": "structure_armor", "genre": "system_room", "categorie": "structure_armor", "rect": [40, 12, 6, 4]},
    {"id": "sensors_comms", "genre": "system_room", "categorie": "sensors_comms", "rect": [16, 2, 6, 4]},
    {"id": "navigation", "genre": "system_room", "categorie": "navigation", "rect": [22, 2, 6, 4]},
    {"id": "cargo", "genre": "system_room", "categorie": "cargo", "rect": [28, 2, 6, 4]},
    {"id": "medical", "genre": "system_room", "categorie": "medical", "rect": [34, 2, 6, 4]},
    {"id": "security", "genre": "system_room", "categorie": "security", "rect": [40, 2, 6, 4]},
    {"id": "bay_1", "genre": "module_bay", "rect": [46, 1, 7, 8]},
    {"id": "bay_2", "genre": "module_bay", "rect": [46, 10, 7, 8]},
    {"id": "bay_3", "genre": "module_bay", "rect": [53, 1, 7, 8]},
    {"id": "bay_4", "genre": "module_bay", "rect": [53, 10, 7, 8]},
]

REFERENCE_DOORS = [
    {"entre": ["bridge", "corridor"], "rect": [8, 8, 1, 2]},
    {"entre": ["quarters", "corridor"], "rect": [10, 12, 2, 1]},
    {"entre": ["mess", "corridor"], "rect": [10, 6, 2, 1]},
    {"entre": ["propulsion", "corridor"], "rect": [18, 12, 2, 1]},
    {"entre": ["power", "corridor"], "rect": [24, 12, 2, 1]},
    {"entre": ["heat_rejection", "corridor"], "rect": [30, 12, 2, 1]},
    {"entre": ["life_support", "corridor"], "rect": [36, 12, 2, 1]},
    {"entre": ["structure_armor", "corridor"], "rect": [42, 12, 2, 1]},
    {"entre": ["sensors_comms", "corridor"], "rect": [18, 6, 2, 1]},
    {"entre": ["navigation", "corridor"], "rect": [24, 6, 2, 1]},
    {"entre": ["cargo", "corridor"], "rect": [30, 6, 2, 1]},
    {"entre": ["medical", "corridor"], "rect": [36, 6, 2, 1]},
    {"entre": ["security", "corridor"], "rect": [42, 6, 2, 1]},
    {"entre": ["bay_1", "corridor"], "rect": [46, 7, 1, 1]},
    {"entre": ["bay_2", "corridor"], "rect": [46, 10, 1, 1]},
    {"entre": ["bay_1", "bay_3"], "rect": [53, 4, 1, 2]},
    {"entre": ["bay_2", "bay_4"], "rect": [53, 13, 1, 2]},
]

GENRES = {"bridge", "airlock", "corridor", "quarters", "mess", "module_bay", "system_room"}


def _on_shared_wall(door, first, second):
    x, y, width, height = door

    def on_wall(rect):
        rx, ry, rw, rh = rect
        if width == 1:
            return (rx == x or rx + rw == x) and ry <= y and y + height <= ry + rh
        if height == 1:
            return (ry == y or ry + rh == y) and rx <= x and x + width <= rx + rw
        return False

    return on_wall(first) and on_wall(second)


def check(test, plan, longueur, largeur, present, places):
    """Independent check of section 3.4, so the tool is not its own witness."""
    pieces = plan["pieces"]
    doors = plan["portes"]
    rects = {}
    for piece in pieces:
        test.assertNotIn(piece["id"], rects, "identifiant en double")
        test.assertIn(piece["genre"], GENRES)
        x, y, width, height = piece["rect"]
        test.assertTrue(0 <= x and 0 <= y and width > 0 and height > 0
                        and x + width <= longueur and y + height <= largeur, piece)
        rects[piece["id"]] = (x, y, width, height)
        if piece["genre"] == "system_room":
            test.assertIsInstance(piece.get("categorie"), str, piece)
        else:
            test.assertNotIn("categorie", piece)

    names = list(rects)
    for index, first in enumerate(names):
        for second in names[index + 1:]:
            ax, ay, aw, ah = rects[first]
            bx, by, bw, bh = rects[second]
            test.assertFalse(ax < bx + bw and bx < ax + aw and ay < by + bh and by < ay + ah,
                             f"chevauchement : {first} et {second}")

    test.assertEqual(sum(1 for piece in pieces if piece["genre"] == "bridge"), 1)
    test.assertTrue(any(piece["genre"] == "corridor" for piece in pieces))
    test.assertEqual(sum(1 for piece in pieces if piece["genre"] == "module_bay"), places)
    rooms = [piece for piece in pieces if piece["genre"] == "system_room"]
    test.assertEqual(sorted(piece["categorie"] for piece in rooms), sorted(present))

    served = set()
    for door in doors:
        first, second = door["entre"]
        test.assertNotEqual(first, second)
        test.assertIn(first, rects)
        test.assertIn(second, rects)
        test.assertTrue(_on_shared_wall(door["rect"], rects[first], rects[second]), door)
        served.update((first, second))
    test.assertEqual(served, set(rects), "chaque pièce est desservie")


class DeckPlan(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.dir = Path(temporary.name)
        self.count = 0

    def sheet(self, longueur=60, largeur=18, categories=None, places=4):
        categories = CATEGORIES if categories is None else categories
        return {
            "id": "zz_class",
            "dimensions_m": {"longueur": longueur, "largeur": largeur, "hauteur": 14},
            "categories": {name: True for name in categories},
            "places_de_module": places,
        }

    def write_sheet(self, sheet):
        self.count += 1
        path = self.dir / f"sheet_{self.count}.json"
        path.write_text(json.dumps(sheet, ensure_ascii=False, indent=2), encoding="utf-8")
        return path

    def run_tool(self, *args):
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = build_deck_plan.main([str(arg) for arg in args])
        return code, out.getvalue(), err.getvalue()

    def plan_of(self, sheet, tiles=TILES):
        path = self.write_sheet(sheet)
        code, out, err = self.run_tool("--sheet", path, "--tiles", tiles)
        self.assertEqual(code, 0, err)
        self.assertEqual(path.read_text(encoding="utf-8"),
                         json.dumps(sheet, ensure_ascii=False, indent=2), "rien n'est écrit sans --write")
        return json.loads(out)

    def test_reference_cargo(self):
        # TD-T01 : contraintes du cargo léger.
        plan = self.plan_of(self.sheet())
        self.assertEqual(plan["pieces"], REFERENCE_PIECES)
        self.assertEqual(plan["portes"], REFERENCE_DOORS)

    def test_plans_pass_the_section_checks(self):
        # TD-T02 : contrôles du §3.4 sur plusieurs cadres.
        cases = [
            (self.sheet(), CATEGORIES, 4),
            (self.sheet(30, 18, ["cargo"], 1), ["cargo"], 1),
            (self.sheet(40, 18, ["cargo", "medical"], 3), ["cargo", "medical"], 3),
            (self.sheet(30, 18, [], 4), [], 4),
            (self.sheet(20, 18, [], 0), [], 0),
            (self.sheet(90, 26), CATEGORIES, 4),
        ]
        for sheet, present, places in cases:
            with self.subTest(rect=sheet["dimensions_m"], places=places):
                check(self, self.plan_of(sheet),
                      sheet["dimensions_m"]["longueur"],
                      sheet["dimensions_m"]["largeur"], present, places)

    def test_same_inputs_same_plan(self):
        # TD-T03 : déterminisme.
        sheet = self.sheet()
        self.assertEqual(self.plan_of(sheet), self.plan_of(sheet))

    def test_unusable_sheet_is_refused_without_writing(self):
        # TD-T04 : fiche refusée, rien d'écrit.
        cases = [
            (self.sheet(largeur=17), "trop étroit"),
            (self.sheet(longueur=59), "trop court"),
            (self.sheet(longueur=0), "longueur"),
            ({**self.sheet(), "categories": {"cargo": "oui"}}, "booléen"),
            ({**self.sheet(), "places_de_module": -1}, "places_de_module"),
            ({**self.sheet(), "places_de_module": 2.5}, "places_de_module"),
            ({**self.sheet(), "dimensions_m": {"longueur": 60}}, "largeur"),
        ]
        for index, (sheet, expected) in enumerate(cases):
            with self.subTest(expected=expected):
                path = self.write_sheet(sheet)
                before = path.read_text(encoding="utf-8")
                code, _, err = self.run_tool("--sheet", path, "--write")
                self.assertEqual(code, 1)
                self.assertIn("refus", err)
                self.assertIn(expected, err)
                self.assertEqual(path.read_text(encoding="utf-8"), before)

    def test_unusable_tiles_are_refused(self):
        # TD-T05 : catalogue refusé.
        good = json.loads(TILES.read_text(encoding="utf-8"))
        variants = []

        without_status = json.loads(json.dumps(good))
        without_status.pop("statut")
        variants.append((without_status, "statut absent"))

        missing = json.loads(json.dumps(good))
        missing["tuiles"].pop("module_bay")
        variants.append((missing, "module_bay"))

        off_edge = json.loads(json.dumps(good))
        off_edge["tuiles"]["quarters"]["porte"] = {"decalage": 7, "largeur": 2}
        variants.append((off_edge, "porte hors de son bord"))

        for index, (tiles, expected) in enumerate(variants):
            with self.subTest(expected=expected):
                catalogue = self.dir / f"tiles_{index}.json"
                catalogue.write_text(json.dumps(tiles, ensure_ascii=False), encoding="utf-8")
                code, _, err = self.run_tool("--sheet", self.write_sheet(self.sheet()),
                                             "--tiles", catalogue)
                self.assertEqual(code, 1)
                self.assertIn(expected, err)

    def test_write_replaces_only_the_plan(self):
        # TD-T06 : --write ne touche qu'au plan.
        sheet = self.sheet()
        sheet["description"] = "zz_class.description"
        sheet["plan"] = {"pieces": [], "portes": []}
        path = self.write_sheet(sheet)
        expected = self.plan_of(sheet)
        code, out, err = self.run_tool("--sheet", path, "--write")
        self.assertEqual(code, 0, err)
        self.assertEqual(out, "")
        written = json.loads(path.read_text(encoding="utf-8"))
        self.assertEqual(written["plan"], expected)
        self.assertEqual({key: value for key, value in written.items() if key != "plan"},
                         {key: value for key, value in sheet.items() if key != "plan"})

    def test_small_class(self):
        # TD-T07 : petite classe.
        plan = self.plan_of(self.sheet(30, 18, ["cargo"], 1))
        self.assertEqual(len(plan["pieces"]), 6)
        self.assertEqual(len(plan["portes"]), 5)
        check(self, plan, 30, 18, ["cargo"], 1)

    def test_corridor_stays_one_piece(self):
        # TD-T08 : un seul couloir, même allongé.
        plan = self.plan_of(self.sheet(80, 18))
        corridors = [piece for piece in plan["pieces"] if piece["genre"] == "corridor"]
        self.assertEqual(len(corridors), 1)
        self.assertEqual(corridors[0]["rect"], [8, 6, 58, 6])


if __name__ == "__main__":
    unittest.main()
