"""Tests de tools/build_mld.py : fusion des vues du MCD, génération et fraîcheur du MLD."""

import shutil
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

REPO = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(REPO / "tools"))

import build_mld  # noqa: E402

VIEW_A = """% vue A
PERSONNAGE: id personnage, statut
LIEU: id lieu
:
SE_TROUVER, 11 PERSONNAGE, 0N LIEU
"""
VIEW_B = """LIEU: id lieu, quartier
PIÈCE: id pièce, type, contenu
"""


class MergeTests(unittest.TestCase):
    def test_keeps_full_definition_whatever_the_view_order(self):
        for views in ({"a": VIEW_A, "b": VIEW_B}, {"b": VIEW_B, "a": VIEW_A}):
            merged = build_mld.merge_views(views)
            self.assertIn("LIEU: id lieu, quartier\n", merged)
            self.assertEqual(merged.count("LIEU:"), 1)

    def test_definitions_are_copied_without_transformation(self):
        merged = build_mld.merge_views({"a": VIEW_A, "b": VIEW_B})
        self.assertIn("PERSONNAGE: id personnage, statut\n", merged)
        self.assertIn("PIÈCE: id pièce, type, contenu\n", merged)

    def test_leading_underscore_on_identifier_is_refused(self):
        with self.assertRaisesRegex(build_mld.MergeError, "commençant par « _ »"):
            build_mld.merge_views({"a": "LIEU: _id lieu, x\n"})

    def test_parenthesis_in_attribute_is_refused(self):
        with self.assertRaisesRegex(build_mld.MergeError, "parenthèse dans un attribut"):
            build_mld.merge_views({"a": "PIÈCE: id pièce, type (a, b)\n"})

    def test_association_is_kept_verbatim(self):
        merged = build_mld.merge_views({"a": VIEW_A})
        self.assertIn("SE_TROUVER, 11 PERSONNAGE, 0N LIEU", merged)

    def test_output_is_deterministic(self):
        self.assertEqual(build_mld.merge_views({"a": VIEW_A, "b": VIEW_B}),
                         build_mld.merge_views({"b": VIEW_B, "a": VIEW_A}))

    def test_conflicting_full_definitions_are_refused(self):
        with self.assertRaisesRegex(build_mld.MergeError, "définitions complètes différentes"):
            build_mld.merge_views({"a": "LIEU: id lieu, x\n", "b": "LIEU: id lieu, y\n"})

    def test_different_identifiers_are_refused(self):
        with self.assertRaisesRegex(build_mld.MergeError, "identifiants différents"):
            build_mld.merge_views({"a": "LIEU: id lieu\n", "b": "LIEU: id endroit, y\n"})

    def test_association_in_two_views_is_refused(self):
        view = "A: id a\nB: id b\nLIE, 01 A, 0N B\n"
        with self.assertRaisesRegex(build_mld.MergeError, "dans deux vues"):
            build_mld.merge_views({"a": view, "b": view})

    def test_association_on_undefined_entity_is_refused(self):
        with self.assertRaisesRegex(build_mld.MergeError, "définie dans aucune vue"):
            build_mld.merge_views({"a": "A: id a\nLIE, 01 A, 0N FANTÔME\n"})

    def test_duplicate_entity_in_one_view_is_refused(self):
        with self.assertRaisesRegex(build_mld.MergeError, "deux fois dans la même vue"):
            build_mld.merge_views({"a": "A: id a\nA: id a, x\n"})


@unittest.skipUnless(shutil.which("mocodo"), "mocodo absent")
class GenerationTests(unittest.TestCase):
    def test_generated_mld_has_keys_and_foreign_keys(self):
        with tempfile.TemporaryDirectory() as tmp:
            views = Path(tmp)
            (views / "a.mcd").write_text(VIEW_A, encoding="utf-8")
            (views / "b.mcd").write_text(VIEW_B, encoding="utf-8")
            generated = build_mld.generate(views)
        mld = generated["mld.txt"]
        self.assertIn("PERSONNAGE (_id personnage_, statut, #id lieu!)", mld)
        self.assertIn("LIEU (_id lieu_, quartier)", mld)
        self.assertIn("foreign_key", generated["mld.tsv"])

    def test_generation_is_reproducible(self):
        self.assertEqual(build_mld.generate(), build_mld.generate())

    def test_versioned_mld_is_up_to_date(self):
        self.assertEqual(build_mld.stale_files(build_mld.generate()), [])


class FreshnessTests(unittest.TestCase):
    def test_missing_or_different_file_is_stale(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp)
            (out / "same.txt").write_text("x", encoding="utf-8")
            (out / "other.txt").write_text("old", encoding="utf-8")
            expected = {"same.txt": "x", "other.txt": "new", "absent.txt": "y"}
            self.assertEqual(sorted(build_mld.stale_files(expected, out)), ["absent.txt", "other.txt"])

    def test_check_fails_when_stale(self):
        with tempfile.TemporaryDirectory() as tmp:
            with mock.patch.object(build_mld, "OUT_DIR", Path(tmp)), \
                 mock.patch.object(build_mld, "ROOT", Path(tmp).parent), \
                 mock.patch.object(build_mld, "generate", return_value={"mld.txt": "x"}):
                self.assertEqual(build_mld.main(["--check"]), 1)
                self.assertEqual(build_mld.main([]), 0)
                self.assertEqual(build_mld.main(["--check"]), 0)


if __name__ == "__main__":
    unittest.main()
