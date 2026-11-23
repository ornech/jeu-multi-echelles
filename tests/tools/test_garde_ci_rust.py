"""Tests de tools/garde_ci_rust.sh : le flux de travail Rust lance format, lints et tests en
debug et en release (GD-I4, GD-T08 de specs/noyau/garanties-de-duree-g1.md)."""

import subprocess
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent.parent
GUARD = REPO / "tools" / "garde_ci_rust.sh"

COMPLETE = """name: rust
on: [push, pull_request]
jobs:
  rust:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: cargo fmt --all -- --check
      - run: cargo clippy --workspace --all-targets -- -D warnings
      - run: cargo test --workspace
      - run: cargo test --workspace --release
"""


def run_guard(text):
    """Lance le contrôle sur un flux de travail fabriqué ; None = fichier absent."""
    with tempfile.TemporaryDirectory(prefix="garde-ci-") as tmp:
        path = Path(tmp) / "rust.yml"
        if text is not None:
            path.write_text(text, encoding="utf-8")
        return subprocess.run(
            ["bash", str(GUARD), str(path)], capture_output=True, text=True, cwd=REPO
        )


class GuardTests(unittest.TestCase):
    def test_complete_workflow_passes(self):
        result = run_guard(COMPLETE)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_missing_workflow_fails(self):
        self.assertNotEqual(run_guard(None).returncode, 0)

    def test_missing_format_check_fails(self):
        text = COMPLETE.replace("      - run: cargo fmt --all -- --check\n", "")
        self.assertNotEqual(run_guard(text).returncode, 0)

    def test_format_without_check_flag_fails(self):
        text = COMPLETE.replace("cargo fmt --all -- --check", "cargo fmt --all")
        self.assertNotEqual(run_guard(text).returncode, 0)

    def test_missing_lints_fails(self):
        text = COMPLETE.replace(
            "      - run: cargo clippy --workspace --all-targets -- -D warnings\n", ""
        )
        self.assertNotEqual(run_guard(text).returncode, 0)

    def test_lints_that_only_warn_fail(self):
        text = COMPLETE.replace(" -- -D warnings", "")
        self.assertNotEqual(run_guard(text).returncode, 0)

    def test_missing_release_tests_fail(self):
        text = COMPLETE.replace("      - run: cargo test --workspace --release\n", "")
        self.assertNotEqual(run_guard(text).returncode, 0)

    def test_missing_debug_tests_fail(self):
        text = COMPLETE.replace("      - run: cargo test --workspace\n", "")
        self.assertNotEqual(run_guard(text).returncode, 0)

    def test_commented_out_steps_do_not_count(self):
        text = COMPLETE.replace(
            "      - run: cargo test --workspace --release\n",
            "      # - run: cargo test --workspace --release\n",
        )
        self.assertNotEqual(run_guard(text).returncode, 0)

    def test_repository_workflow_passes(self):
        """Le flux de travail réellement présent dans le dépôt."""
        result = subprocess.run(
            ["bash", str(GUARD)], capture_output=True, text=True, cwd=REPO
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)


if __name__ == "__main__":
    unittest.main()
