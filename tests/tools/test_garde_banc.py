"""Tests de tools/garde_banc.sh : aucun commit ne modifie à la fois le banc G1 et le noyau
ou le monde jouet (BG-I1, BG-T01a à BG-T01d de specs/noyau/banc-g1.md)."""

import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent.parent
GUARD = REPO / "tools" / "garde_banc.sh"

BENCH = "crates/g1_bench/src/lib.rs"
BENCH_DATA = "tests/g1-bench/p1-petit.json"
KERNEL = "crates/kernel/src/lib.rs"
TOY = "crates/toy-world/src/lib.rs"
OTHER = "docs/glossaire.md"


def git(root, *args):
    subprocess.run(
        ["git", "-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false", *args],
        cwd=root,
        check=True,
        capture_output=True,
    )


def write(root, name, text):
    path = root / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


class GuardTests(unittest.TestCase):
    def setUp(self):
        self.root = Path(tempfile.mkdtemp(prefix="garde-banc-"))
        self.addCleanup(shutil.rmtree, self.root, ignore_errors=True)
        git(self.root, "init", "-q")
        for name in (BENCH, BENCH_DATA, KERNEL, TOY, OTHER):
            write(self.root, name, "v0\n")
        (self.root / "tools").mkdir()
        shutil.copy(GUARD, self.root / "tools" / "garde_banc.sh")
        git(self.root, "add", "-A")
        git(self.root, "commit", "-q", "-m", "base")

    def run_guard(self):
        return subprocess.run(
            ["bash", "tools/garde_banc.sh"], cwd=self.root, capture_output=True, text=True
        )

    def touch(self, *names):
        for name in names:
            write(self.root, name, "v1\n")

    def test_bench_and_kernel_together_fail_and_name_both_files(self):  # BG-T01a
        for kernel_side in (KERNEL, TOY):
            for bench_side in (BENCH, BENCH_DATA):
                with self.subTest(bench=bench_side, other=kernel_side):
                    self.touch(bench_side, kernel_side)
                    result = self.run_guard()
                    self.assertNotEqual(result.returncode, 0)
                    self.assertIn("BG-T01", result.stdout)
                    self.assertIn(bench_side, result.stdout)
                    self.assertIn(kernel_side, result.stdout)
                    git(self.root, "checkout", "-q", "--", ".")

    def test_kernel_alone_or_toy_world_alone_is_accepted(self):  # BG-T01b
        for name in (KERNEL, TOY):
            with self.subTest(name=name):
                self.touch(name)
                self.assertEqual(self.run_guard().returncode, 0, self.run_guard().stdout)
                git(self.root, "checkout", "-q", "--", ".")

    def test_bench_alone_is_accepted(self):  # BG-T01c
        for name in (BENCH, BENCH_DATA):
            with self.subTest(name=name):
                self.touch(name)
                self.assertEqual(self.run_guard().returncode, 0, self.run_guard().stdout)
                git(self.root, "checkout", "-q", "--", ".")

    def test_bench_with_an_unrelated_file_is_accepted(self):  # BG-T01c
        self.touch(BENCH, OTHER)
        self.assertEqual(self.run_guard().returncode, 0, self.run_guard().stdout)

    def test_empty_change_set_is_accepted(self):  # BG-T01d
        self.assertEqual(self.run_guard().returncode, 0, self.run_guard().stdout)

    def test_staged_changes_count(self):  # BG-T01d
        self.touch(BENCH, KERNEL)
        git(self.root, "add", "-A")
        self.assertNotEqual(self.run_guard().returncode, 0)

    def test_one_side_staged_and_the_other_not_counts(self):  # BG-T01d
        self.touch(BENCH)
        git(self.root, "add", "-A")
        self.touch(KERNEL)
        self.assertNotEqual(self.run_guard().returncode, 0)

    def test_untracked_files_count(self):  # BG-T01d
        self.touch(BENCH)
        write(self.root, "crates/kernel/tests/nouveau.rs", "x\n")
        result = self.run_guard()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("crates/kernel/tests/nouveau.rs", result.stdout)

    def test_a_deleted_file_counts(self):  # BG-T01d
        self.touch(BENCH)
        (self.root / KERNEL).unlink()
        self.assertNotEqual(self.run_guard().returncode, 0)

    def test_a_directory_with_a_similar_name_is_not_the_bench(self):  # BG-T01c
        self.touch(KERNEL)
        write(self.root, "crates/g1_bench_notes/README.md", "x\n")
        self.assertEqual(self.run_guard().returncode, 0, self.run_guard().stdout)


if __name__ == "__main__":
    unittest.main()
