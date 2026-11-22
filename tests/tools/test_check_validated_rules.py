"""Tests du contrôle « règle validée par JF, donc pas @wip » de tools/check_docs.py."""

import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(REPO / "tools"))
import check_docs  # noqa: E402

FEATURE = """Fonctionnalité: F
{tag}  Règle: R
{mark}    Exemple: E
      Étant donné X
"""


class ValidatedRulesNotWip(unittest.TestCase):
    def run_check(self, tag, mark):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "crates").mkdir()
            (root / "crates" / "a.feature").write_text(
                FEATURE.format(tag=tag, mark=mark), encoding="utf-8"
            )
            old_root, old_errors = check_docs.ROOT, list(check_docs.errors)
            check_docs.ROOT = root
            check_docs.errors.clear()
            try:
                check_docs.check_validated_rules_not_wip()
                return list(check_docs.errors)
            finally:
                check_docs.ROOT = old_root
                check_docs.errors[:] = old_errors

    def test_validated_and_wip_is_an_error(self):
        self.assertEqual(len(self.run_check("  @wip\n", "    # Validée par JF le 2026-11-22\n")), 1)

    def test_validated_without_wip_is_accepted(self):
        self.assertEqual(self.run_check("", "    # Validée par JF le 2026-11-22\n"), [])

    def test_wip_without_mark_is_accepted(self):
        self.assertEqual(self.run_check("  @wip\n", ""), [])


if __name__ == "__main__":
    unittest.main()
