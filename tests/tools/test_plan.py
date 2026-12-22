"""Deck plan drawing tool (specs/noyau/outil-plans.md, section 5)."""

import contextlib
import io
import json
import os
import re
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "tools"))

import plan  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
SHEETS = sorted((ROOT / "data" / "catalogue" / "vaisseaux").glob("*.json"))

DRAWING = """# a corridor, two rooms, a bay with a cargo door
SSNNCCCC
SSNNCoCC
sOOnOOOO
OOObOOOO
..BBBB..
..B**B..

S sensors_comms system_room sensors_comms
N navigation system_room navigation
C cabin_1 quarters
O corridor corridor
B bay_1 module_bay
"""


def quietly(argv, root=ROOT):
    out, err = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        code = plan.main(argv, root)
    return code, out.getvalue(), err.getvalue()


def class_of(name):
    return json.loads((ROOT / "data" / "catalogue" / "vaisseaux" / f"{name}.json").read_text(encoding="utf-8"))


class Drawing(unittest.TestCase):
    def test_op_t01_a_grid_gives_its_pieces_and_doors(self):
        read = plan.parse(DRAWING)
        rects = {p["id"]: p["rect"] for p in read["pieces"]}
        self.assertEqual(rects, {
            "sensors_comms": [0, 0, 2, 2], "navigation": [2, 0, 2, 2], "cabin_1": [4, 0, 4, 2],
            "corridor": [0, 2, 8, 2], "bay_1": [2, 4, 4, 2],
        })
        self.assertEqual(next(p for p in read["pieces"] if p["id"] == "navigation").get("categorie"),
                         "navigation")
        doors = sorted((tuple(sorted(d["entre"])), tuple(d["rect"])) for d in read["portes"])
        self.assertEqual(doors, [
            (("bay_1", "corridor"), (3, 4, 1, 1)),
            (("cabin_1", "corridor"), (5, 2, 1, 1)),
            (("corridor", "navigation"), (3, 2, 1, 1)),
            (("corridor", "sensors_comms"), (0, 2, 1, 1)),
        ])
        self.assertEqual(read["portes_exterieures"], [{"piece": "bay_1", "rect": [3, 6, 2, 1]}])

    def test_op_t02_a_wrong_drawing_is_refused_with_its_place(self):
        cases = {
            "not a rectangle": (DRAWING.replace("..BBBB..\n..B**B..", "..BBBB..\n..B**...", 1), 7),
            "no legend": (DRAWING.replace("B bay_1 module_bay\n", ""), 6),
            "no side": (DRAWING.replace("SSNNCCCC", "SSNNCCoC", 1), 2),
        }
        for name, (text, line) in cases.items():
            with self.subTest(name):
                with self.assertRaises(plan.FormatError) as refused:
                    plan.parse(text)
                self.assertEqual(refused.exception.line, line)

    def test_op_t03_each_class_drawing_reads_back_its_plan(self):
        self.assertTrue(SHEETS)
        for sheet in SHEETS:
            sheet_plan = json.loads(sheet.read_text(encoding="utf-8"))["plan"]
            if len(sheet_plan["pieces"]) > len(plan.LETTERS):
                continue
            with self.subTest(sheet.stem):
                self.assertEqual(plan.normalised(plan.parse(plan.draw(sheet_plan))),
                                 plan.normalised(sheet_plan))


class WithTheEngine(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.plans = plan.engine(ROOT)

    def test_op_t07_the_executable_gives_each_class_plan(self):
        self.assertEqual(sorted(self.plans), sorted(s.stem for s in SHEETS))
        for sheet in SHEETS:
            with self.subTest(sheet.stem):
                built = self.plans[sheet.stem][1]
                sheet_plan = json.loads(sheet.read_text(encoding="utf-8"))["plan"]
                self.assertEqual(plan.normalised(built), plan.normalised(sheet_plan))

    def test_op_t04_a_plan_without_bridge_gets_the_loader_refusal(self):
        drawing = plan.draw(self.plans["polo"][1]).replace(" bridge bridge @", " bridge corridor @")
        with tempfile.TemporaryDirectory() as scratch:
            path = Path(scratch) / "polo.txt"
            path.write_text(drawing, encoding="utf-8")
            code, _, err = quietly(["essayer", "polo", str(path)])
        self.assertNotEqual(code, 0)
        self.assertIn("world.vessel_class_plan_invalid", err)

    def test_op_t05_only_ecrire_changes_the_sheet(self):
        with tempfile.TemporaryDirectory() as scratch:
            root = Path(scratch)
            for kept in ("schemas", "regles"):
                os.symlink(ROOT / kept, root / kept)
            (root / "data").mkdir()
            os.symlink(ROOT / "data" / "monde-reference", root / "data" / "monde-reference")
            shutil.copytree(ROOT / "data" / "catalogue", root / "data" / "catalogue")
            sheet = plan.sheet_path(root, "polo")
            before = sheet.read_text(encoding="utf-8")
            drawing = plan.draw(self.plans["polo"][1])
            moved = re.sub(r"R(\*+)", r"\1R", drawing, count=1)
            self.assertNotEqual(moved, drawing)
            path = root / "polo.txt"
            path.write_text(moved, encoding="utf-8")
            code, out, _ = quietly(["essayer", "polo", str(path)], root)
            self.assertEqual(code, 0, out)
            self.assertEqual(sheet.read_text(encoding="utf-8"), before)
            code, _, _ = quietly(["essayer", "polo", str(path), "--ecrire"], root)
            self.assertEqual(code, 0)
            written = json.loads(sheet.read_text(encoding="utf-8"))
            door = json.loads(before)["plan"]["portes_exterieures"][1]
            x, y, w, h = door["rect"]
            self.assertEqual(written["plan"]["portes_exterieures"], [
                json.loads(before)["plan"]["portes_exterieures"][0],
                {"piece": door["piece"], "rect": [x - 1, y, w, h]},
            ])
            self.assertEqual({k: v for k, v in written.items() if k != "plan"},
                             {k: v for k, v in json.loads(before).items() if k != "plan"})

    def test_op_t06_the_page_names_each_class_and_piece(self):
        page = plan.page(self.plans)
        for name, (_, built) in self.plans.items():
            with self.subTest(name):
                self.assertIn(f"<h2>{name}</h2>", page)
                for piece in built["pieces"]:
                    self.assertIn(f">{piece['id']}<", page)


if __name__ == "__main__":
    unittest.main()
