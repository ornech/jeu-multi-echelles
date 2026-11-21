"""ET-T22: the page builds on the real repository (build, not main: nothing is written)."""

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


if __name__ == "__main__":
    unittest.main()
