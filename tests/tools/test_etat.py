"""Tests of tools/etat.py, step 1 (reading, classification, errors).

Run: python3 -m unittest discover -s tests/tools -v
Each test carries its ET-Txx identifier (specs/outils/etat-du-projet.md, 5).
Error cases are derived from the nominal example by a small edit applied to a
temporary copy; the nominal example itself lives in tests/tools/exemples/.
"""

import ast
import contextlib
import hashlib
import io
import os
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent.parent
sys.path.insert(0, str(REPO / "tools"))

import etat  # noqa: E402

NOMINAL = HERE / "exemples" / "nominal"


def edit(root, rel, old, new):
    path = Path(root) / rel
    text = path.read_text(encoding="utf-8")
    assert old in text, f"{old!r} not found in {rel}"
    path.write_text(text.replace(old, new, 1), encoding="utf-8")


def line_of(root, rel, needle):
    for i, line in enumerate((Path(root) / rel).read_text(encoding="utf-8").split("\n")):
        if needle in line:
            return i + 1
    raise AssertionError(f"{needle!r} not found in {rel}")


def run_main(root):
    err = io.StringIO()
    with contextlib.redirect_stderr(err):
        code = etat.main(["--root", str(root)])
    return code, err.getvalue()


def snapshot(root):
    """Content hash and mtime of every file under root."""
    result = {}
    for p in sorted(Path(root).rglob("*")):
        if p.is_file():
            result[p.relative_to(root).as_posix()] = (
                hashlib.sha256(p.read_bytes()).hexdigest(), p.stat().st_mtime_ns)
    return result


# --- error cases: (name, mutation(root), file, line_fn(root) or None, cause) --

def _unknown_decision(r):
    edit(r, "docs/decisions/README.md", "| acceptée |\n| b.md", "| approuvée |\n| b.md")


def _unknown_spec(r):
    edit(r, "specs/noyau/beta.md", "brouillon, à valider par JF", "validée sans JF")


def _unknown_source(r):
    edit(r, "docs/sources.bib", "status = {consultee}", "status = {verified}")


def _missing(rel):
    return lambda r: (Path(r) / rel).unlink()


def _no_status_column(r):
    edit(r, "docs/decisions/README.md", "| Fichier | Sujet | Statut |", "| Fichier | Sujet | Etat |")


def _no_current_section(r):
    path = Path(r) / "docs/feuille-de-route.md"
    text = path.read_text(encoding="utf-8")
    path.write_text(text[:text.index("## Étape en cours")] + "## Phases\n", encoding="utf-8")


def _phase_out_of_range(r):
    edit(r, "docs/feuille-de-route.md", "- Phase : 1", "- Phase : 7")


def _phase_differs(r):
    edit(r, "docs/feuille-de-route.md", "- Phase : 1", "- Phase : 2")


def _cited_file_missing(r):
    (Path(r) / "docs/decisions/a.md").unlink()


def _state_with_file(r):
    edit(r, "docs/feuille-de-route.md", "| docs/decisions/a.md |  |", "| docs/decisions/a.md | à faire |")


def _not_utf8(r):
    (Path(r) / "specs/noyau/beta.md").write_bytes(b"# beta\n\n- Statut : \xff\xfe\n")


def _indented_first_line(r):
    edit(r, "docs/feuille-de-route.md", "# Feuille de route", "    # Feuille de route")


def _bad_questions(r):
    edit(r, "specs/noyau/alpha.md", "- **Q1** (ouverte, réserve) Question ouverte. Bloque : rien.",
         "- Une ligne sans identifiant de question.")
    edit(r, "specs/noyau/alpha.md", "- **Q2** (fermée par décision de JF le 2026-11-21) Question fermée.",
         "- Une autre ligne sans identifiant.")


def _reserves_without_section(r):
    path = Path(r) / "specs/noyau/alpha.md"
    text = path.read_text(encoding="utf-8")
    path.write_text(text[:text.index("## 9.")], encoding="utf-8")


def _bad_modified_target(r):
    edit(r, "docs/decisions/README.md", "modifiée par a.md, d.md", "modifiée par a.md, absent.md")


T13_CASES = [
    ("decision_inconnue", _unknown_decision, "docs/decisions/README.md",
     lambda r: line_of(r, "docs/decisions/README.md", "approuvée"), "approuvée"),
]
T14_CASES = [
    ("specification_inconnue", _unknown_spec, "specs/noyau/beta.md", lambda r: 3, "validée sans JF"),
    ("source_inconnue", _unknown_source, "docs/sources.bib",
     lambda r: line_of(r, "docs/sources.bib", "verified"), "verified"),
]
T15_CASES = [
    ("bib_absent", _missing("docs/sources.bib"), "docs/sources.bib", None, "absent"),
    ("index_absent", _missing("docs/decisions/README.md"), "docs/decisions/README.md", None, "absent"),
    ("feuille_absente", _missing("docs/feuille-de-route.md"), "docs/feuille-de-route.md", None, "absent"),
]
T16_CASES = [
    ("sans_colonne_statut", _no_status_column, "docs/decisions/README.md",
     lambda r: line_of(r, "docs/decisions/README.md", "| Fichier |"), "Statut"),
    ("section_courante_absente", _no_current_section, "docs/feuille-de-route.md", None, "Étape en cours"),
    ("phase_hors_bornes", _phase_out_of_range, "docs/feuille-de-route.md",
     lambda r: line_of(r, "docs/feuille-de-route.md", "- Phase : 7"), "0 à 6"),
    ("phase_differente", _phase_differs, "docs/feuille-de-route.md",
     lambda r: line_of(r, "docs/feuille-de-route.md", "- Phase : 2"), "en-tête"),
    ("fichier_cite_inexistant", _cited_file_missing, "docs/feuille-de-route.md",
     lambda r: line_of(r, "docs/feuille-de-route.md", "docs/decisions/a.md"), "docs/decisions/a.md"),
    ("etat_avec_fichier", _state_with_file, "docs/feuille-de-route.md",
     lambda r: line_of(r, "docs/feuille-de-route.md", "docs/decisions/a.md"), "à faire"),
    ("non_utf8", _not_utf8, "specs/noyau/beta.md", lambda r: 3, "UTF-8"),
    ("premiere_ligne_indentee", _indented_first_line, "docs/feuille-de-route.md",
     lambda r: 1, "indent"),
    ("questions_sans_format", _bad_questions, "specs/noyau/alpha.md",
     lambda r: line_of(r, "specs/noyau/alpha.md", "Une ligne sans identifiant"), "Questions ouvertes"),
    ("reserves_sans_section", _reserves_without_section, "specs/noyau/alpha.md",
     lambda r: 3, "Réserves à la validation"),
    ("cible_modifiee_hors_index", _bad_modified_target, "docs/decisions/README.md",
     lambda r: line_of(r, "docs/decisions/README.md", "absent.md"), "absent.md"),
]
ALL_ERROR_CASES = T13_CASES + T14_CASES + T15_CASES + T16_CASES


class ErrorCaseMixin:
    def check_case(self, case):
        name, mutate, file, line_fn, cause = case
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "repo"
            shutil.copytree(NOMINAL, root)
            mutate(root)
            expected_line = line_fn(root) if line_fn else None
            code, err = run_main(root)
            self.assertNotEqual(code, 0, name)
            self.assertIn(file, err, name)
            self.assertIn(cause, err, name)
            if expected_line is not None:
                self.assertIn(f"{file}:{expected_line}:", err, name)


class TestErrors(ErrorCaseMixin, unittest.TestCase):
    def test_ET_T13_unknown_decision_status(self):
        for case in T13_CASES:
            with self.subTest(case[0]):
                self.check_case(case)

    def test_ET_T14_unknown_spec_and_source_status(self):
        for case in T14_CASES:
            with self.subTest(case[0]):
                self.check_case(case)

    def test_ET_T15_missing_files(self):
        for case in T15_CASES:
            with self.subTest(case[0]):
                self.check_case(case)

    def test_ET_T16_unreadable_formats(self):
        for case in T16_CASES:
            with self.subTest(case[0]):
                self.check_case(case)

    def test_ET_T17_page_untouched_on_error(self):
        for name, mutate, *_ in ALL_ERROR_CASES:
            with self.subTest(name):
                with tempfile.TemporaryDirectory() as tmp:
                    root = Path(tmp) / "repo"
                    shutil.copytree(NOMINAL, root)
                    mutate(root)
                    page = root / "docs" / "etat.html"
                    # absent: must not be created
                    self.assertNotEqual(run_main(root)[0], 0)
                    self.assertFalse(page.exists())
                    # present: bytes and modification date unchanged
                    page.write_bytes(b"<html>old page</html>")
                    os.utime(page, ns=(1_000_000_000_000_000_000, 1_000_000_000_000_000_000))
                    before = (page.read_bytes(), page.stat().st_mtime_ns)
                    self.assertNotEqual(run_main(root)[0], 0)
                    self.assertEqual(before, (page.read_bytes(), page.stat().st_mtime_ns))


class TestNominal(unittest.TestCase):
    def test_nominal_reads_without_error(self):
        code, err = run_main(NOMINAL)
        self.assertEqual((code, err), (0, ""))

    def test_ET_T19_tree_unchanged(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "repo"
            shutil.copytree(NOMINAL, root)
            before = snapshot(root)
            self.assertEqual(run_main(root)[0], 0)
            after = {k: v for k, v in snapshot(root).items() if k != "docs/etat.html"}
            self.assertEqual(before, after)

    def test_ET_T20_standard_library_only(self):
        tree = ast.parse((REPO / "tools" / "etat.py").read_text(encoding="utf-8"))
        modules = set()
        for node in ast.walk(tree):
            if isinstance(node, ast.Import):
                modules.update(a.name.split(".")[0] for a in node.names)
            elif isinstance(node, ast.ImportFrom):
                self.assertEqual(node.level, 0)
                modules.add(node.module.split(".")[0])
        self.assertTrue(modules)
        self.assertLessEqual(modules, set(sys.stdlib_module_names))

    def test_nominal_roadmap_states_in_order(self):
        _, _, _, roadmap = etat.load_all(NOMINAL)
        self.assertEqual([s.order for s in roadmap.steps], [1, 2, 3, 4, 5, 6])
        self.assertEqual(
            [s.state for s in roadmap.steps],
            ["acceptée", "validée avec réserves", "brouillon", "proposée", "à écrire", "à faire"])
        self.assertEqual((roadmap.updated, roadmap.phase), ("2026-11-21", 1))

    def test_nominal_counts_and_exclusions(self):
        decisions, specs, sources, _ = etat.load_all(NOMINAL)
        self.assertEqual(len(decisions), 7)
        self.assertEqual(
            sorted(s.path for s in specs),
            ["specs/cas-usage/C1-exemple.md", "specs/noyau/alpha.md",
             "specs/noyau/beta.md", "specs/outils/gamma.md"])
        self.assertEqual([s.family for s in sources], ["a-verifier", "consultee", "verifiee"])


class TestClassification(unittest.TestCase):
    def test_ET_T21_status_table(self):
        decisions = {
            "acceptée": "acceptée", "acceptée, provisoire": "acceptée, provisoire",
            "acceptée, modifiée par x.md": "acceptée, modifiée",
            "proposée": "proposée", "remplacée par x.md": "remplacée",
            "abandonnée": "abandonnée"}
        for raw, family in decisions.items():
            self.assertEqual(etat.classify_decision_status(raw)[0], family)
        for raw in ("Acceptée", "acceptee", "accepté", "acceptée, provisoire.", "approuvée",
                    "remplacée par", "acceptée, modifiée par ", "proposee"):
            with self.assertRaises(ValueError, msg=raw):
                etat.classify_decision_status(raw)
        specs = {
            "brouillon, à valider par JF": "brouillon",
            "validé par JF le 2026-11-21, avec réserves (voir la section)": "validée avec réserves",
            "validé par JF (logique ; sources non vérifiées)": "validée",
            "validé par JF": "validée"}
        for raw, family in specs.items():
            self.assertEqual(etat.classify_spec_status(raw), family)
        for raw in ("Brouillon, à valider par JF", "brouillon, a valider par JF",
                    "valide par JF", "validé par JFK", "proposée", "rejetée",
                    "retenu comme cas de conception", "validé par JF, avec réserves"):
            with self.assertRaises(ValueError, msg=raw):
                etat.classify_spec_status(raw)
        self.assertEqual(etat.classify_case_status("retenu comme cas de conception (à valider)"), "retenu")
        self.assertEqual(etat.classify_case_status("validé par JF"), "validée")
        for raw in ("Retenu comme cas de conception", "retenu comme cas", "retenue"):
            with self.assertRaises(ValueError, msg=raw):
                etat.classify_case_status(raw)
        for raw in ("a-verifier", "consultee", "verifiee"):
            self.assertEqual(etat.classify_source_status(raw), raw)
        for raw in ("verified", "Verifiee", "vérifiée", "a-vérifier", ""):
            with self.assertRaises(ValueError, msg=raw):
                etat.classify_source_status(raw)


class TestQuestions(unittest.TestCase):
    def closed(self, text):
        q = etat.classify_question(text)
        self.assertIsNotNone(q, text)
        return q.closed

    def test_ET_T26_open_with_reserve_marker(self):
        self.assertFalse(self.closed("- **Q6** (ouverte, réserve) Seuils de fréquence."))

    def test_ET_T27_closed_by_decision(self):
        self.assertTrue(self.closed("- **Q1** Texte : fermée par décision de JF le 2026-11-21."))
        self.assertTrue(self.closed("- **Q1** (fermée par décision de JF le 2026-11-21) Texte."))

    def test_ET_T28_validated_in_block(self):
        self.assertTrue(self.closed("- **Q1** (validée par JF le 2026-11-21, en bloc) Texte."))

    def test_ET_T29_no_marker_open_capital_closed(self):
        self.assertFalse(self.closed("- **Q9** Texte sans aucun marqueur."))
        self.assertTrue(self.closed("- **Q12** Fermée par D1 : texte."))

    def test_ET_T30_form_b(self):
        q = etat.classify_question("- **Q1 — Titre ouvert.** Texte.", 5, "12. Questions ouvertes")
        self.assertEqual((q.id, q.title, q.closed, q.line, q.section),
                         ("Q1", "Titre ouvert", False, 5, "12. Questions ouvertes"))
        q = etat.classify_question("- **Q2 — fermée par `fichier.md`.** Texte.")
        self.assertEqual((q.id, q.closed), ("Q2", True))
        # same rule through the file reader, whatever the section number
        specs = {s.path: s for s in etat.read_specs(NOMINAL)}
        cas = specs["specs/cas-usage/C1-exemple.md"].questions
        self.assertEqual([(q.id, q.title, q.closed, q.section) for q in cas],
                         [("Q1", "Titre ouvert", False, "12. Questions ouvertes"),
                          ("Q2", "fermée par `d.md`", True, "12. Questions ouvertes")])
        noyau = specs["specs/noyau/alpha.md"].questions
        self.assertEqual([(q.id, q.closed, q.section) for q in noyau],
                         [("Q1", False, "7. Questions ouvertes"), ("Q2", True, "7. Questions ouvertes")])

    def test_ET_T31_window_of_150_characters(self):
        prefix = "- **Q1** "

        def line_ending_at(end):
            pad = "x" * (end - len("fermée par") - len(prefix))
            return prefix + pad + "fermée par" + " suite du texte"

        self.assertTrue(self.closed(line_ending_at(149)))
        self.assertTrue(self.closed(line_ending_at(150)))
        self.assertFalse(self.closed(line_ending_at(151)))

    def test_ET_T32_same_result_in_forms_a_and_b(self):
        for marker in ("fermée par", "validée par JF"):
            a = etat.classify_question(f"- **Q1** ({marker} le 2026-11-21) Texte.")
            b = etat.classify_question(f"- **Q1 — {marker}.** Texte.")
            self.assertTrue(a.closed and b.closed, marker)
            a = etat.classify_question("- **Q1** Texte sans marqueur.")
            b = etat.classify_question("- **Q1 — Titre.** Texte sans marqueur.")
            self.assertFalse(a.closed or b.closed)

    def test_ET_T33_known_limits(self):
        # closed question that keeps an open remainder: classed closed
        self.assertTrue(self.closed(
            "- **Q3** fermée par décision de JF. Restent ouverts : les seuils de fréquence."))
        # open question announcing a future closing: classed closed (known limit)
        self.assertTrue(self.closed("- **Q4** Question ouverte, sera fermée par une décision."))

    def test_not_a_question(self):
        for text in ("- Une ligne de liste", "- **Question** texte", "  - **Q1** indentée",
                     "- **Q** sans numéro", "- **Q1x** collé"):
            self.assertIsNone(etat.classify_question(text), text)


if __name__ == "__main__":
    unittest.main()
