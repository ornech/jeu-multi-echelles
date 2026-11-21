"""ET-T22: the page builds on the real repository (build, not main: nothing is written)."""

import re
import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "tools"))

import etat  # noqa: E402


class TestRealRepository(unittest.TestCase):
    def test_ET_T22_build_on_real_repository(self):
        page = etat.build(REPO)   # raises EtatError on any unreadable source
        self.assertTrue(page.strip())
        self.assertTrue(page.startswith("<!DOCTYPE html>"))

    def test_overview_on_real_repository(self):
        page = etat.build(REPO)
        table = (REPO / "docs" / "feuille-de-route.md").read_text(encoding="utf-8")
        rows = re.findall(r"^\| \d+ \|", table, flags=re.M)
        segments = re.findall(r'<g data-segment="(\d+)"', page)
        self.assertEqual(len(segments), len(rows))
        banner = page.split('id="vue-phases"', 1)[1].split('id="vue-progression"', 1)[0]
        self.assertEqual(len(re.findall(r'<a class="phase-case', banner)), 7)
        ids = re.findall(r'\sid="([^"]+)"', page)
        self.assertEqual(len(ids), len(set(ids)))


if __name__ == "__main__":
    unittest.main()
