"""Tests de tools/exigences_sans_test.py : liste des exigences qu'aucun test ne cite."""

import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(REPO / "tools"))

import exigences_sans_test as ex  # noqa: E402

SPEC = """| id | lien | texte |
| --- | --- | --- |
| XX-T01 | A | premier | propriété |
| XX-T02 | A | deuxième | négatif |
| XX-T03a | A | troisième | négatif |
Texte qui cite XX-T09 hors tableau.
"""


class ExigencesSansTest(unittest.TestCase):
    def test_only_table_rows_define_an_identifier(self):
        self.assertEqual(ex.defined_ids(SPEC), {"XX-T01", "XX-T02", "XX-T03a"})

    def test_an_identifier_cited_in_code_is_not_missing(self):
        lines, missing, total = ex.report({"s.md": SPEC}, ["// XX-T01\n#[test] fn f() {}"])
        self.assertEqual((missing, total), (2, 3))
        self.assertIn("XX-T02", lines[0])
        self.assertIn("XX-T03a", lines[0])
        self.assertNotIn("XX-T01 ", lines[0])

    def test_a_suffix_is_distinct_from_the_bare_identifier(self):
        _, missing, _ = ex.report({"s.md": SPEC}, ["// XX-T03"])
        self.assertEqual(missing, 3)

    def test_everything_cited_gives_no_missing_identifier(self):
        _, missing, total = ex.report({"s.md": SPEC}, ["XX-T01 XX-T02 XX-T03a"])
        self.assertEqual((missing, total), (0, 3))

    def test_a_spec_without_identifier_is_skipped(self):
        lines, missing, total = ex.report({"s.md": "pas de tableau"}, [])
        self.assertEqual((lines, missing, total), ([], 0, 0))

    def test_identifiers_are_sorted_numerically(self):
        self.assertLess(ex.sort_key("XX-T2"), ex.sort_key("XX-T10"))


if __name__ == "__main__":
    unittest.main()
