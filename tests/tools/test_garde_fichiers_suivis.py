"""Tests de tools/garde_fichiers_suivis.py : aucun fichier de l'index ne cite un fichier non suivi
(plan du 2026-12-03, docs/feuille-de-route.md, étape 6)."""

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent.parent
GUARD = REPO / "tools" / "garde_fichiers_suivis.py"


def run_guard(tracked, untracked=None, ignored=None):
    """Fabrique un dépôt : `tracked` est indexé, `untracked` reste hors de l'index, `ignored` est
    écarté par .gitignore. Chaque argument associe un chemin à son contenu."""
    with tempfile.TemporaryDirectory(prefix="garde-suivis-") as tmp:
        root = Path(tmp)
        subprocess.run(["git", "init", "-q"], cwd=root, check=True)
        files = dict(tracked)
        if ignored:
            files[".gitignore"] = "\n".join(ignored) + "\n"
        for path, content in {**files, **(untracked or {}), **(ignored or {})}.items():
            (root / path).parent.mkdir(parents=True, exist_ok=True)
            (root / path).write_text(content, encoding="utf-8")
        subprocess.run(["git", "add", *files], cwd=root, check=True)
        return subprocess.run(
            [sys.executable, "-I", str(GUARD), str(root)], capture_output=True, text=True
        )


class UntrackedCitationTests(unittest.TestCase):
    def test_citations_of_tracked_files_pass(self):
        result = run_guard({"specs/a.md": "voir `specs/b.md`", "specs/b.md": "b"})
        self.assertEqual(result.returncode, 0, result.stdout)

    def test_a_cited_untracked_specification_fails(self):
        result = run_guard({"specs/a.md": "voir `specs/b.md`"}, untracked={"specs/b.md": "b"})
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("specs/a.md cite specs/b.md", result.stdout)

    def test_a_relative_path_is_resolved_from_the_citing_crate(self):
        result = run_guard(
            {"crates/k/tests/t.rs": 'let p = "../../schemas/facts/x.v2.schema.json";'},
            untracked={"schemas/facts/x.v2.schema.json": "{}"},
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("schemas/facts/x.v2.schema.json", result.stdout)

    def test_an_untracked_cargo_path_dependency_fails(self):
        result = run_guard(
            {"crates/k/Cargo.toml": '[dependencies]\nw = { path = "../w" }\n'},
            untracked={"crates/w/Cargo.toml": "[package]\n", "crates/w/src/lib.rs": ""},
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("crates/w/Cargo.toml", result.stdout)

    def test_an_untracked_rust_module_fails(self):
        result = run_guard(
            {"crates/k/tests/acceptance.rs": "mod steps;\n"},
            untracked={"crates/k/tests/steps/mod.rs": ""},
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("crates/k/tests/steps/mod.rs", result.stdout)

    def test_an_untracked_file_nobody_cites_passes(self):
        result = run_guard({"specs/a.md": "a"}, untracked={"tools/brouillon/x.py": ""})
        self.assertEqual(result.returncode, 0, result.stdout)

    def test_an_ignored_file_is_not_an_untracked_file(self):
        result = run_guard(
            {"specs/a.md": "voir `target/out.txt`"}, ignored={"target/out.txt": "x"}
        )
        self.assertEqual(result.returncode, 0, result.stdout)


if __name__ == "__main__":
    unittest.main()
