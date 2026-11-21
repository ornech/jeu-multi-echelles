"""Tests of the post-commit hook (ET-R13; ET-T34 to ET-T37).

ET-T38 is manual (specs/outils/etat-du-projet.md, 5).
The hook is run as Git runs it: from the repository root, as a program.
The example repository is a temporary copy with its own tools/etat.py.
"""

import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent.parent
HOOK = REPO / ".githooks" / "post-commit"
NOMINAL = HERE / "exemples" / "nominal"
CALL = "python3 tools/etat.py"


def make_repo(tmp):
    """Temporary repository: nominal example plus a copy of the tool."""
    root = Path(tmp) / "repo"
    shutil.copytree(NOMINAL, root)
    (root / "tools").mkdir()
    shutil.copy(REPO / "tools" / "etat.py", root / "tools" / "etat.py")
    (root / "docs").mkdir(exist_ok=True)
    return root


def break_repo(root):
    path = root / "docs" / "decisions" / "README.md"
    text = path.read_text(encoding="utf-8")
    old = "| acceptée |\n| b.md"
    assert old in text
    path.write_text(text.replace(old, "| approuvée |\n| b.md", 1), encoding="utf-8")


def run_hook(root):
    return subprocess.run([str(HOOK)], cwd=root, capture_output=True, text=True)


class TestHook(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self._tmp.cleanup)
        self.root = make_repo(self._tmp.name)

    def test_ET_T34_failing_tool_does_not_block(self):
        break_repo(self.root)
        result = run_hook(self.root)
        self.assertEqual(result.returncode, 0)
        self.assertFalse((self.root / "docs" / "etat.html").exists())

    def test_ET_T35_error_on_stderr_nothing_on_stdout(self):
        break_repo(self.root)
        result = run_hook(self.root)
        self.assertEqual(result.stdout, "")
        self.assertIn("ERREUR", result.stderr)

    def test_ET_T36_valid_repository_regenerates_page(self):
        out = self.root / "docs" / "etat.html"
        out.write_text("stale", encoding="utf-8")
        result = run_hook(self.root)
        self.assertEqual(result.returncode, 0)
        self.assertTrue(out.read_text(encoding="utf-8").startswith("<!DOCTYPE html>"))

    def test_ET_T37_hook_is_only_the_call(self):
        lines = HOOK.read_text(encoding="utf-8").splitlines()
        self.assertTrue(lines[0].startswith("#!"))
        rest = [l.strip() for l in lines[1:]
                if l.strip() and not l.strip().startswith("#")]
        self.assertIn(rest, ([CALL], [CALL + " || true"]))
        self.assertTrue(os.access(HOOK, os.X_OK))


if __name__ == "__main__":
    unittest.main()
