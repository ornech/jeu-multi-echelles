"""Plans of class interiors written from Godot (specs/noyau/amenagement-des-classes.md, section 5)."""

import contextlib
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "tools"))

import plan  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
SHEETS = sorted((ROOT / "data" / "catalogue" / "vaisseaux").glob("*.json"))


def quietly(argv, root=ROOT):
    out, err = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        code = plan.main(argv, root)
    return code, out.getvalue(), err.getvalue()


def scratch_root(scratch: str) -> Path:
    """A repository root whose catalogue is a copy, the rest linked to the real one."""
    root = Path(scratch)
    for kept in ("schemas", "regles"):
        os.symlink(ROOT / kept, root / kept)
    (root / "data").mkdir()
    os.symlink(ROOT / "data" / "monde-reference", root / "data" / "monde-reference")
    shutil.copytree(ROOT / "data" / "catalogue", root / "data" / "catalogue")
    return root


class WithTheEngine(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.plans = plan.engine(ROOT)

    def test_ac_t15_a_json_plan_is_judged_like_its_grid(self):
        drawing = re.sub(r"R(\*+)", r"\1R", plan.draw(self.plans["polo"][1]), count=1)
        with tempfile.TemporaryDirectory() as scratch:
            root = scratch_root(scratch)
            grid, as_json = root / "polo.txt", root / "polo.json"
            grid.write_text(drawing, encoding="utf-8")
            as_json.write_text(json.dumps(plan.parse(drawing)), encoding="utf-8")
            code_grid, out_grid, _ = quietly(["essayer", "polo", str(grid)], root)
            code_json, out_json, _ = quietly(["essayer", "polo", str(as_json)], root)
            self.assertEqual((code_grid, code_json), (0, 0), out_json)
            self.assertEqual(out_json, out_grid)

            sheet = plan.sheet_path(root, "polo")
            before = sheet.read_text(encoding="utf-8")
            refused = plan.parse(drawing)
            for piece in refused["pieces"]:
                if piece["genre"] == "bridge":
                    piece["genre"] = "corridor"
            as_json.write_text(json.dumps(refused), encoding="utf-8")
            code, _, err = quietly(["essayer", "polo", str(as_json), "--ecrire"], root)
            self.assertNotEqual(code, 0)
            self.assertIn("world.vessel_class_plan_invalid", err)
            self.assertEqual(sheet.read_text(encoding="utf-8"), before)

    def test_ac_t16_a_reloaded_scene_writes_back_each_sheet(self):
        done = subprocess.run(
            ["godot", "--headless", "--path", str(ROOT / "client"), "--script", "res://tests/interior_roundtrip.gd",
             "--", str(ROOT)], capture_output=True, text=True, timeout=120, check=False)
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        lines = [line for line in done.stdout.splitlines() if line.startswith("{")]
        written = json.loads(lines[-1])
        self.assertEqual(sorted(written), sorted(s.stem for s in SHEETS))
        for sheet in SHEETS:
            with self.subTest(sheet.stem):
                text = sheet.read_text(encoding="utf-8")
                self.assertEqual(plan.with_plan(text, written[sheet.stem]), text)


if __name__ == "__main__":
    unittest.main()
