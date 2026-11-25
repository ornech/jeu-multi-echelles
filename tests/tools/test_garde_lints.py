"""Test de tools/garde_lints.sh : un fichier en flottants, un bloc unsafe, puis un
`#![allow(unsafe_code)]` font échouer clippy sur le noyau (SD-T01, SD-T06)."""

import subprocess
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent.parent


class KernelLintsTests(unittest.TestCase):
    def test_faulty_files_are_refused_and_healthy_copy_passes(self):
        result = subprocess.run(
            ["bash", str(REPO / "tools" / "garde_lints.sh")], capture_output=True, text=True
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)


if __name__ == "__main__":
    unittest.main()
