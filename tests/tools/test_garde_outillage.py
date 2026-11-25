"""Tests de tools/garde_outillage.sh et de l'outillage Cargo (SD-T07 de
specs/noyau/outillage-du-depot.md)."""

import subprocess
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent.parent
GUARD = REPO / "tools" / "garde_outillage.sh"


TOOLCHAIN = '[toolchain]\nchannel = "1.100.0"\ntargets = ["thumbv7em-none-eabi"]\n'
ROOT = "[profile.dev]\noverflow-checks = true\n[profile.release]\noverflow-checks = true\n[profile.test]\noverflow-checks = true\n[profile.bench]\noverflow-checks = true\n"


def run_guard(toolchain, track_lock=True, crates=None, root_manifest=ROOT):
    """Lance le contrôle sur un dépôt fabriqué ; toolchain None = fichier absent."""
    with tempfile.TemporaryDirectory(prefix="garde-outillage-") as tmp:
        root = Path(tmp)
        subprocess.run(["git", "init", "-q"], cwd=root, check=True)
        if toolchain is not None:
            (root / "rust-toolchain.toml").write_text(toolchain, encoding="utf-8")
        (root / "Cargo.lock").write_text("# lock\n", encoding="utf-8")
        (root / "Cargo.toml").write_text(root_manifest, encoding="utf-8")
        for name, manifest in (crates or {}).items():
            (root / "crates" / name).mkdir(parents=True)
            (root / "crates" / name / "Cargo.toml").write_text(manifest, encoding="utf-8")
        if track_lock:
            subprocess.run(["git", "add", "Cargo.lock"], cwd=root, check=True)
        return subprocess.run(
            ["bash", str(GUARD), str(root)], capture_output=True, text=True
        )


class ToolchainGuardTests(unittest.TestCase):
    def test_exact_version_and_tracked_lock_pass(self):
        result = run_guard(TOOLCHAIN)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_missing_toolchain_file_fails(self):
        self.assertNotEqual(run_guard(None).returncode, 0)

    def test_floating_channel_fails(self):
        self.assertNotEqual(run_guard('[toolchain]\nchannel = "stable"\n').returncode, 0)

    def test_missing_embedded_target_fails(self):
        self.assertNotEqual(run_guard('[toolchain]\nchannel = "1.100.0"\n').returncode, 0)

    def test_untracked_lock_fails(self):
        result = run_guard(TOOLCHAIN, track_lock=False)
        self.assertNotEqual(result.returncode, 0)


INHERITING = "[package]\nname = \"a\"\n\n[lints]\nworkspace = true\n"
BENCH = "[package]\nname = \"g1_bench\"\n[lints.clippy]\nfloat_arithmetic = \"deny\"\n"


class LintInheritanceTests(unittest.TestCase):
    def test_inheriting_crates_and_documented_bench_exception_pass(self):
        result = run_guard(TOOLCHAIN, crates={"a": INHERITING, "g1_bench": BENCH})
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_crate_without_inheritance_fails(self):
        result = run_guard(TOOLCHAIN, crates={"a": "[package]\nname = \"a\"\n"})
        self.assertNotEqual(result.returncode, 0)

    def test_bench_that_allows_floats_fails(self):
        result = run_guard(TOOLCHAIN, crates={"g1_bench": "[package]\nname = \"g1_bench\"\n"})
        self.assertNotEqual(result.returncode, 0)


class OverflowProfilesTests(unittest.TestCase):
    def test_a_profile_without_overflow_checks_fails(self):
        for profile in ("dev", "release", "test", "bench"):
            manifest = ROOT.replace(
                f"[profile.{profile}]\noverflow-checks = true\n", f"[profile.{profile}]\n"
            )
            result = run_guard(TOOLCHAIN, root_manifest=manifest)
            self.assertNotEqual(result.returncode, 0, profile)


class LockedBuildTests(unittest.TestCase):
    def test_kernel_builds_without_std_on_32_bit_target(self):
        result = subprocess.run(
            ["cargo", "build", "-p", "kernel", "--locked", "--target", "thumbv7em-none-eabi"],
            capture_output=True, text=True, cwd=REPO,
        )
        self.assertEqual(result.returncode, 0, result.stderr[-2000:])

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
