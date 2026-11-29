"""Les sorties de construction (target/) ne sont pas des fichiers du dépôt pour tools/check_docs.py."""

import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(REPO / "tools"))
import check_docs  # noqa: E402


class BuildOutputsAreIgnored(unittest.TestCase):
    def found(self, pattern, paths):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for path in paths:
                (root / path).parent.mkdir(parents=True, exist_ok=True)
                (root / path).write_text("{ not json", encoding="utf-8")
            old_root = check_docs.ROOT
            check_docs.ROOT = root
            try:
                return sorted(
                    p.relative_to(root).as_posix() for p in check_docs.repository_files(pattern)
                )
            finally:
                check_docs.ROOT = old_root

    def test_target_is_skipped(self):
        paths = ["data/a.json", "target/tmp/sheets/hold.json", "target/b.json"]
        self.assertEqual(self.found("*.json", paths), ["data/a.json"])

    def test_a_deeper_folder_named_target_is_kept(self):
        paths = ["docs/target/a.md"]
        self.assertEqual(self.found("*.md", paths), ["docs/target/a.md"])


if __name__ == "__main__":
    unittest.main()
