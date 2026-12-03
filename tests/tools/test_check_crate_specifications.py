"""Tests du contrôle « chaque crate s'appuie sur une spécification validée » de tools/check_docs.py
(plan du 2026-12-03, docs/feuille-de-route.md, étape 6)."""

import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(REPO / "tools"))
import check_docs  # noqa: E402


def run_check(header, status):
    """Une crate dont src/lib.rs commence par `header`, et specs/noyau/s.md au statut `status`."""
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "crates" / "c" / "src").mkdir(parents=True)
        (root / "crates" / "c" / "Cargo.toml").write_text('[package]\nname = "c"\n', encoding="utf-8")
        (root / "crates" / "c" / "src" / "lib.rs").write_text(header + "\nmod a;\n", encoding="utf-8")
        (root / "specs" / "noyau").mkdir(parents=True)
        (root / "specs" / "noyau" / "s.md").write_text(
            f"# S\n\n- Statut : {status}\n", encoding="utf-8"
        )
        saved = check_docs.ROOT, list(check_docs.errors), list(check_docs.warnings)
        check_docs.ROOT = root
        check_docs.errors.clear()
        check_docs.warnings.clear()
        try:
            check_docs.check_crate_specifications()
            return list(check_docs.errors) + list(check_docs.warnings)
        finally:
            check_docs.ROOT = saved[0]
            check_docs.errors[:] = saved[1]
            check_docs.warnings[:] = saved[2]


CITING = "//! The crate (`specs/noyau/s.md`)."


class CrateSpecifications(unittest.TestCase):
    def test_a_validated_specification_passes(self):
        self.assertEqual(run_check(CITING, "validée par JF le 2026-12-03"), [])

    def test_bold_and_plural_validations_pass(self):
        self.assertEqual(run_check(CITING, "**validés par JF le 2026-12-02** ; reste à faire"), [])

    def test_a_proposed_specification_is_signalled(self):
        self.assertEqual(len(run_check(CITING, "proposée, à valider par JF")), 1)

    def test_a_specification_to_validate_is_signalled(self):
        self.assertEqual(len(run_check(CITING, "corrigée le 2026-11-22, à valider par JF")), 1)

    def test_a_crate_citing_no_specification_is_signalled(self):
        self.assertEqual(len(run_check("//! The crate.", "validée par JF")), 1)

    def test_a_citation_after_plain_comments_is_read(self):
        header = "// PROVISIONAL(x): fixture\n" + CITING
        self.assertEqual(run_check(header, "validée par JF"), [])

    def test_a_frozen_crate_may_cite_a_proposed_specification(self):
        header = CITING + "\n//! Frozen until its specification is validated (docs/feuille-de-route.md)."
        self.assertEqual(run_check(header, "proposée, à valider par JF"), [])

    def test_a_cited_specification_that_does_not_exist_is_an_error(self):
        self.assertEqual(len(run_check("//! See `specs/noyau/absente.md`.", "validée par JF")), 1)


if __name__ == "__main__":
    unittest.main()
