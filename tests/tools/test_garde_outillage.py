"""Tests de tools/garde_outillage.sh et de l'outillage Cargo (SD-T07 de
specs/noyau/outillage-du-depot.md)."""

import subprocess
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent.parent
GUARD = REPO / "tools" / "garde_outillage.sh"


def run_guard(toolchain, track_lock=True):
    """Lance le contrôle sur un dépôt fabriqué ; toolchain None = fichier absent."""
    with tempfile.TemporaryDirectory(prefix="garde-outillage-") as tmp:
        root = Path(tmp)
        subprocess.run(["git", "init", "-q"], cwd=root, check=True)
        if toolchain is not None:
            (root / "rust-toolchain.toml").write_text(toolchain, encoding="utf-8")
        (root / "Cargo.lock").write_text("# lock\n", encoding="utf-8")
        if track_lock:
            subprocess.run(["git", "add", "Cargo.lock"], cwd=root, check=True)
        return subprocess.run(
            ["bash", str(GUARD), str(root)], capture_output=True, text=True
        )


class ToolchainGuardTests(unittest.TestCase):
    def test_exact_version_and_tracked_lock_pass(self):
        result = run_guard('[toolchain]\nchannel = "1.100.0"\n')
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_missing_toolchain_file_fails(self):
        self.assertNotEqual(run_guard(None).returncode, 0)

    def test_floating_channel_fails(self):
        self.assertNotEqual(run_guard('[toolchain]\nchannel = "stable"\n').returncode, 0)

    def test_untracked_lock_fails(self):
        result = run_guard('[toolchain]\nchannel = "1.100.0"\n', track_lock=False)
        self.assertNotEqual(result.returncode, 0)


class LockedBuildTests(unittest.TestCase):
    def test_workspace_builds_with_locked(self):
        result = subprocess.run(
            ["cargo", "build", "--workspace", "--locked"],
            capture_output=True, text=True, cwd=REPO,
        )
        self.assertEqual(result.returncode, 0, result.stderr[-2000:])

    def test_build_fails_when_the_lock_is_not_up_to_date(self):
        with tempfile.TemporaryDirectory(prefix="verrou-") as tmp:
            root = Path(tmp)
            (root / "src").mkdir()
            (root / "src" / "lib.rs").write_text("", encoding="utf-8")
            (root / "Cargo.toml").write_text(
                '[package]\nname = "probe"\nversion = "0.1.0"\nedition = "2024"\n'
                '[dependencies]\nsha2 = { version = "=0.11.1", default-features = false }\n',
                encoding="utf-8",
            )
            # No lock file: --locked must refuse to build rather than resolve.
            result = subprocess.run(
                ["cargo", "build", "--locked", "--offline"],
                capture_output=True, text=True, cwd=root,
            )
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("lock", result.stderr)


if __name__ == "__main__":
    unittest.main()
