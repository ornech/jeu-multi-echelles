"""Tests de tools/garde_monde_jouet.sh : marque PROVISIONAL(toy-world) sur chaque fichier du monde jouet ;
aucune référence depuis les autres crates, sauf les bancs G1 (banc de durée g1_bench, banc de stockage g1_storage,
qui mesurent le monde jouet : specs/noyau/monde-jouet.md §8, specs/noyau/banc-g1-stockage.md, plan de code §6 étape 1)."""

import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent.parent
GUARD = REPO / "tools" / "garde_monde_jouet.sh"
MARK = "PROVISIONAL(toy-world)"


def write(root, name, text):
    path = root / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


class GuardTests(unittest.TestCase):
    def setUp(self):
        self.root = Path(tempfile.mkdtemp(prefix="garde-monde-jouet-"))
        self.addCleanup(shutil.rmtree, self.root, ignore_errors=True)
        for name in (
            "crates/toy-world/src/lib.rs",
            "schemas/toy/a.json",
            "tests/toy-world/small.json",
            "specs/noyau/monde-jouet.md",
        ):
            write(self.root, name, f"// {MARK}\n")
        write(self.root, "crates/kernel/src/lib.rs", "pub fn f() {}\n")
        (self.root / "tools").mkdir()
        shutil.copy(GUARD, self.root / "tools" / "garde_monde_jouet.sh")

    def run_guard(self):
        return subprocess.run(
            ["bash", "tools/garde_monde_jouet.sh"], cwd=self.root, capture_output=True, text=True
        )

    def test_a_clean_tree_passes(self):
        result = self.run_guard()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_the_bench_crates_may_reference_the_toy_world(self):
        for crate in ("g1_bench", "g1_storage"):
            with self.subTest(crate=crate):
                write(self.root, f"crates/{crate}/src/lib.rs", "use toy_world::run_all;\n")
                result = self.run_guard()
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_another_crate_may_not_reference_the_toy_world(self):
        write(self.root, "crates/kernel/src/lib.rs", "use toy_world::run_all;\n")
        result = self.run_guard()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("crates/kernel", result.stdout)

    def test_an_unmarked_toy_world_file_fails(self):
        write(self.root, "crates/toy-world/src/lib.rs", "no mark\n")
        result = self.run_guard()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("crates/toy-world/src/lib.rs", result.stdout)


if __name__ == "__main__":
    unittest.main()
