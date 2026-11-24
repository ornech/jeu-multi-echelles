"""Tests de tools/ligne_m12.sh : la ligne qui rend visible l'exclusion des scénarios M12 (réponse Q-P3 de JF du
2026-11-24 ; BS-T03 de specs/noyau/banc-g1-stockage.md) est affichée, et son absence fait échouer."""

import subprocess
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent.parent.parent / "tools" / "ligne_m12.sh"
LINE = "M12 non lancés : 6 scénario(s) (exige PostgreSQL ; fichier de configuration absent)"


def run(text):
    return subprocess.run(
        ["bash", str(SCRIPT)], input=text, capture_output=True, text=True
    )


class LigneM12Tests(unittest.TestCase):
    def test_the_line_is_printed_and_accepted(self):
        result = run(f"Feature: x\n{LINE}\n8 scenarios (2 passed, 6 skipped)\n")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual(result.stdout.strip(), LINE)

    def test_an_absent_line_fails_and_says_so(self):
        result = run("Feature: x\n8 scenarios (8 passed)\n")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("ECHEC", result.stdout)
        self.assertIn("M12", result.stdout)

    def test_empty_output_fails(self):
        self.assertNotEqual(run("").returncode, 0)

    def test_a_line_without_count_or_reason_fails(self):
        for text in (
            "M12 non lancés : scénario(s) (exige PostgreSQL ; fichier de configuration absent)\n",
            "M12 non lancés : 6 scénario(s)\n",
            "M12 non lancés : 6 scénario(s) (fichier de configuration absent)\n",
        ):
            with self.subTest(text=text):
                self.assertNotEqual(run(text).returncode, 0)

    def test_a_zero_count_fails_because_it_would_hide_the_exclusion(self):
        text = "M12 non lancés : 0 scénario(s) (exige PostgreSQL ; fichier de configuration absent)\n"
        self.assertNotEqual(run(text).returncode, 0)


if __name__ == "__main__":
    unittest.main()
