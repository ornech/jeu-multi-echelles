"""Tests of tools/etat.py (steps 1 and 2: reading, classification, errors, page).

Run: python3 -m unittest discover -s tests/tools -v
Each test carries its ET-Txx identifier (specs/outils/etat-du-projet.md, 5).
Error cases are derived from the nominal example by a small edit applied to a
temporary copy; the nominal example itself lives in tests/tools/exemples/.
"""

import ast
import contextlib
import hashlib
import html
import io
import os
import re
import shutil
import sys
import tempfile
import time
import unittest
from html.parser import HTMLParser
from pathlib import Path
from unittest import mock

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
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "repo"
            shutil.copytree(NOMINAL, root)
            code, err = run_main(root)
            self.assertEqual((code, err), (0, ""))
            written = (root / "docs" / "etat.html").read_text(encoding="utf-8")
            self.assertEqual(written, etat.build(root))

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


# --- page tests (step 2) ------------------------------------------------------

class Node:
    def __init__(self, tag, attrs, parent):
        self.tag, self.attrs, self.parent = tag, dict(attrs), parent
        self.children = []   # Node or str

    def iter(self):
        yield self
        for c in self.children:
            if isinstance(c, Node):
                yield from c.iter()

    def raw_text(self):
        return "".join(c if isinstance(c, str) else c.raw_text() for c in self.children)

    def text(self):
        return " ".join(self.raw_text().split())

    def classes(self):
        return self.attrs.get("class", "").split()


class DomParser(HTMLParser):
    VOID = {"meta", "br", "hr", "img", "link", "input", "col"}

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.root = Node("#root", {}, None)
        self.cur = self.root

    def handle_starttag(self, tag, attrs):
        node = Node(tag, [(k, v if v is not None else "") for k, v in attrs], self.cur)
        self.cur.children.append(node)
        if tag not in self.VOID:
            self.cur = node

    def handle_endtag(self, tag):
        n = self.cur
        while n is not None and n.tag != tag:
            n = n.parent
        if n is not None and n.parent is not None:
            self.cur = n.parent

    def handle_data(self, data):
        self.cur.children.append(data)


def parse(page):
    p = DomParser()
    p.feed(page)
    p.close()
    return p.root


def find(root, tag=None, **attrs):
    out = []
    for n in root.iter():
        if tag and n.tag != tag:
            continue
        if all(k.replace("_", "-") in n.attrs and (v is True or n.attrs[k.replace("_", "-")] == v)
               for k, v in attrs.items()):
            out.append(n)
    return out


def copy_example(tmp, mutate=None):
    root = Path(tmp) / "repo"
    shutil.copytree(NOMINAL, root)
    if mutate:
        mutate(root)
    return root


HOSTILE = "<script>alert(1)</script> \"&'"


def _hostile(r):
    edit(r, "docs/decisions/README.md", "| e.md | Décision remplacée |",
         f"| <script>alert(1)</script>\"&'.md | {HOSTILE} |")
    edit(r, "specs/noyau/alpha.md", "Question ouverte. Bloque : rien.", f"{HOSTILE} Bloque : rien.")
    edit(r, "docs/sources.bib", "{Un livre}", "{" + HOSTILE + "}")


def _second_example(r):
    edit(r, "docs/decisions/README.md", "| g.md | Décision abandonnée | abandonnée |",
         "| g.md | Décision abandonnée | abandonnée |\n| h.md | Autre décision | proposée |")
    edit(r, "docs/sources.bib", "{Un article}", "{Un autre article}")
    edit(r, "docs/feuille-de-route.md", "objectif deux", "objectif deux modifié")


class PageTestCase(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.page = etat.build(NOMINAL)
        cls.dom = parse(cls.page)

    def badge(self, node):
        for n in node.iter():
            if any(c.startswith("etat-") for c in n.classes()):
                return n
        return None


class TestPhases(PageTestCase):
    def phases(self):
        return {int(n.attrs["data-phase"]): n for n in find(self.dom, data_phase=True)}

    def pills(self):
        return {int(n.attrs["data-pastille"]): n for n in find(self.dom, "a", data_pastille=True)}

    def test_ET_T01_seven_phase_elements(self):
        phases = self.phases()
        self.assertEqual(sorted(phases), [0, 1, 2, 3, 4, 5, 6])
        self.assertEqual(len(find(self.dom, data_phase=True)), 7)
        # banner: seven pills, each a link to its detail, state in words
        pills = self.pills()
        self.assertEqual(sorted(pills), [0, 1, 2, 3, 4, 5, 6])
        expected = {0: "franchie", 1: "en cours", 2: "à venir", 3: "à venir",
                    4: "à venir", 5: "à venir", 6: "à définir"}
        for n, pill in pills.items():
            self.assertEqual(pill.attrs["href"], f"#phase-{n}")
            self.assertEqual(phases[n].attrs["id"], f"phase-{n}")
            self.assertIn(expected[n], pill.text(), n)
        # current phase announced in words, gate of G0 dated in its detail
        self.assertIn("Phase en cours", self.page)
        self.assertIn("franchie le 2026-11-21", phases[0].text())
        for n in range(1, 6):
            self.assertNotIn("franchie le", phases[n].text().replace("non franchie", ""), n)

    def test_only_current_phase_detail_is_open(self):
        opened = [n for n, node in self.phases().items() if "open" in node.attrs]
        self.assertEqual(opened, [1])
        for node in self.phases().values():
            self.assertEqual(node.tag, "details")

    def test_page_order(self):
        ids = ["phases", "etapes", "compteurs", "detail-phases", "decisions", "questions", "sources"]
        positions = [self.page.index(f'id="{i}"') for i in ids]
        self.assertEqual(positions, sorted(positions))
        self.assertLess(self.page.index("Phase en cours :"), positions[0])
        anchors = [n.attrs["href"] for n in find(self.dom, "nav")[0].iter() if n.tag == "a"]
        self.assertEqual(anchors, [f"#{i}" for i in ids])

    def test_no_red_for_phase_states(self):
        css = self.page[self.page.index("<style>"):self.page.index("</style>")]
        self.assertNotIn("--non", css)
        self.assertNotRegex(css.lower(), r"\bred\b|#(?:9b2c2c|e68a8a)")
        for n in self.dom.iter():
            for c in n.classes():
                self.assertNotIn("rouge", c)
                self.assertNotIn("red", c)
        for state in ("franchie", "en cours", "à venir", "non franchie", "à définir"):
            self.assertIn(etat.STATE_CLASS[state], css)
        grey = {c for c in css.split("\n") if "etat-a-venir" in c}
        self.assertTrue(all("var(--gris)" in c for c in grey))

    def test_code_rendering(self):
        self.assertEqual(etat.inline("a `<b>` & c"), "a <code>&lt;b&gt;</code> &amp; c")
        self.assertEqual(etat.inline("<b>x</b> `y`"), "&lt;b&gt;x&lt;/b&gt; <code>y</code>")
        self.assertEqual(etat.inline("pas de `fermeture"), "pas de `fermeture")
        self.assertEqual(etat.inline("**gras** _it_"), "**gras** _it_")   # no other Markdown
        with tempfile.TemporaryDirectory() as tmp:
            root = copy_example(tmp, None)
            edit(root, "docs/feuille-de-route.md", "livrable deux", "livrable `<b>deux</b>`")
            page = etat.build(root)
        self.assertIn("<code>&lt;b&gt;deux&lt;/b&gt;</code>", page)
        self.assertNotIn("<b>deux", page)
        self.assertNotIn("`", page.replace(etat.STYLE, ""))

    def test_ET_T02_deliverables_and_gate_criteria(self):
        phases = self.phases()
        expected = {
            0: (["livrable zéro", "livrable zéro bis"], ["critère G0-a", "preuve-zéro", "critère G0-b"]),
            1: (["livrable un", "livrable un bis"], ["critère G1-a", "critère G1-b"]),
            2: (["livrable deux"], ["critère G2-a"]),
            3: (["livrable trois"], ["critère G3 donné sur la ligne de la porte"]),
            4: (["livrable quatre"], ["critère G4-a"]),
            5: (["livrable cinq"], ["critère G5-a"]),
            6: (["livrable six"], ["à définir après G5"]),
        }
        for n, (deliverables, criteria) in expected.items():
            text = phases[n].text()
            for s in deliverables + criteria:
                self.assertIn(s, text, f"phase {n}: {s}")
        self.assertIn("à définir", phases[6].text())
        # the separate "Phase 0 — tâches en cours" section is not a phase
        self.assertNotIn("tâches en cours", self.page)
        self.assertNotIn("Section distincte", self.page)


class TestSteps(PageTestCase):
    def steps(self):
        return find(self.dom, data_etape=True)

    def test_ET_T03_six_states_in_order(self):
        steps = self.steps()
        self.assertEqual([s.attrs["data-etape"] for s in steps], ["1", "2", "3", "4", "5", "6"])
        labels = [self.badge(s).text() for s in steps]
        self.assertEqual(labels, ["acceptée", "validée avec réserves", "brouillon",
                                  "proposée", "à écrire", "à faire"])

    def test_ET_T04_state_deduced_from_cited_file(self):
        by_file = {s.attrs.get("data-fichier"): self.badge(s).text() for s in self.steps()}
        self.assertEqual(by_file["specs/noyau/alpha.md"], "validée avec réserves")
        self.assertEqual(by_file["docs/decisions/a.md"], "acceptée")
        self.assertEqual(by_file["specs/noyau/beta.md"], "brouillon")
        self.assertEqual(by_file["docs/decisions/f.md"], "proposée")


class TestCounters(PageTestCase):
    def test_ET_T05_counters_and_sum(self):
        cells = {(n.attrs["data-groupe"], n.attrs["data-famille"]): int(n.text())
                 for n in find(self.dom, data_compteur=True)}
        expected = {
            "decisions": {"acceptée": 2, "acceptée, provisoire": 1, "acceptée, modifiée": 1,
                          "proposée": 1, "remplacée": 1, "abandonnée": 1},
            "specifications": {"brouillon": 1, "validée avec réserves": 1, "validée": 1},
            "cas-usage": {"retenu": 1},
            "sources": {"a-verifier": 1, "consultee": 1, "verifiee": 1},
        }
        objects = {"decisions": 7, "specifications": 3, "cas-usage": 1, "sources": 3}
        for group, counts in expected.items():
            for family, n in counts.items():
                self.assertEqual(cells[(group, family)], n, (group, family))
            parts = [v for (g, f), v in cells.items() if g == group and f != "total"]
            self.assertEqual(sum(parts), objects[group], group)
            self.assertEqual(cells[(group, "total")], objects[group], group)


class TestDecisionsTable(PageTestCase):
    def test_ET_T06_table_and_filter(self):
        rows = find(self.dom, "tr", data_statut=True)
        self.assertEqual(len(rows), 7)
        families = {"a.md": "acceptée", "b.md": "acceptée, provisoire", "c.md": "acceptée, modifiée",
                    "d.md": "acceptée", "e.md": "remplacée", "f.md": "proposée", "g.md": "abandonnée"}
        for row in rows:
            fname = next(f for f in families if row.text().startswith(f + " "))
            self.assertEqual(row.attrs["data-statut"], families[fname])
            self.assertIn(families[fname], row.text())
        self.assertIn("modifiée par a.md, d.md", rows[2].text())
        selects = find(self.dom, "select")
        self.assertEqual(len(selects), 1)
        values = [o.attrs.get("value") for o in find(selects[0], "option")]
        self.assertEqual(values[0], "")
        self.assertEqual(sorted(values[1:]), sorted(set(families.values())))
        self.assertEqual(len(values), len(set(values)))
        # without JavaScript every row is visible
        for row in rows:
            self.assertNotIn("hidden", row.attrs)
            self.assertNotIn("display", row.attrs.get("style", ""))
        self.assertNotIn("display:none", self.page.replace(" ", "").replace(
            "[hidden]{display:none", ""))

    def test_filter_values_follow_families_present(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = copy_example(tmp, lambda r: edit(
                r, "docs/decisions/README.md", "| g.md | Décision abandonnée | abandonnée |", ""))
            dom = parse(etat.build(root))
            values = [o.attrs["value"] for o in find(find(dom, "select")[0], "option")]
            self.assertNotIn("abandonnée", values)
            self.assertEqual(len(find(dom, "tr", data_statut=True)), 6)


class TestQuestionsAndReserves(PageTestCase):
    def spec_block(self, path):
        blocks = [n for n in find(self.dom, "details", data_spec=True) if n.attrs["data-spec"] == path]
        self.assertEqual(len(blocks), 1, path)
        return blocks[0]

    def test_ET_T07_questions_and_reserves_per_spec(self):
        alpha = self.spec_block("specs/noyau/alpha.md")
        self.assertIn("1 question ouverte", alpha.find_summary_text() if hasattr(alpha, "find_summary_text")
                      else find(alpha, "summary")[0].text())
        self.assertIn("3 réserves", find(alpha, "summary")[0].text())
        questions = find(alpha, "li", data_question=True)
        self.assertEqual([q.attrs["data-question"] for q in questions], ["Q1"])
        self.assertIn("Bloque : rien", questions[0].text())
        reserves = find(alpha, "li", data_reserve=True)
        self.assertEqual(len(reserves), 3)
        self.assertIn("Bloque : T1", reserves[0].text())
        self.assertIn("Bloque : T2, T3", reserves[1].text())
        self.assertNotIn("Suite de la réserve", [n for n in reserves[1].iter() if n.tag == "span" and "bloque" in n.classes()][0].text())
        self.assertIn("blocage non précisé", reserves[2].text())
        # a question without "Bloque :" says so
        cas = self.spec_block("specs/cas-usage/C1-exemple.md")
        qs = find(cas, "li", data_question=True)
        self.assertEqual([q.attrs["data-question"] for q in qs], ["Q1"])
        self.assertIn("blocage non précisé", qs[0].text())
        self.assertIn("1 question ouverte", find(cas, "summary")[0].text())
        self.assertIn("0 réserve", find(cas, "summary")[0].text())

    def test_closed_question_not_listed_as_open(self):
        self.assertNotIn("Question fermée", self.page)
        self.assertNotIn("fermée par `d.md`", self.page)
        self.assertNotIn('data-question="Q2"', self.page)

    def test_spec_without_questions_or_reserves_not_listed(self):
        paths = [n.attrs["data-spec"] for n in find(self.dom, "details", data_spec=True)]
        self.assertEqual(paths, ["specs/cas-usage/C1-exemple.md", "specs/noyau/alpha.md"])


class TestAccessibility(PageTestCase):
    LABELS = {
        "etat-acceptee": "acceptée", "etat-acceptee-provisoire": "acceptée, provisoire",
        "etat-acceptee-modifiee": "acceptée, modifiée", "etat-proposee": "proposée",
        "etat-remplacee": "remplacée", "etat-abandonnee": "abandonnée",
        "etat-brouillon": "brouillon", "etat-validee-reserves": "validée avec réserves",
        "etat-validee": "validée", "etat-retenu": "retenu", "etat-a-ecrire": "à écrire",
        "etat-a-faire": "à faire", "etat-a-verifier": "a-verifier", "etat-consultee": "consultee",
        "etat-verifiee": "verifiee", "etat-en-cours": "en cours",
        "etat-franchie": "franchie", "etat-a-venir": "à venir", "etat-non-franchie": "non franchie",
        "etat-a-definir": "à définir",
    }

    def test_ET_T08_colour_classes_carry_their_label(self):
        seen = set()
        for n in self.dom.iter():
            for c in n.classes():
                if c.startswith("etat-"):
                    self.assertIn(c, self.LABELS, c)
                    self.assertIn(self.LABELS[c], n.text(), c)
                    seen.add(c)
        self.assertGreaterEqual(len(seen), 15)

    def test_ET_T09_native_interactive_elements(self):
        for n in self.dom.iter():
            for attr in n.attrs:
                self.assertFalse(attr.startswith("on"), (n.tag, attr))
            if "tabindex" in n.attrs:
                self.assertLessEqual(int(n.attrs["tabindex"]), 0)
            if n.attrs.get("role") == "button":
                self.assertEqual(n.tag, "button")
            if n.tag == "a":
                self.assertIn("href", n.attrs)
            self.assertNotIn(n.tag, ("input", "textarea"))
            if n.tag in ("div", "span"):
                self.assertNotIn("role", n.attrs)
                self.assertNotIn("tabindex", n.attrs)
        self.assertTrue(find(self.dom, "summary"))
        self.assertTrue(find(self.dom, "select"))
        self.assertTrue(find(self.dom, "a", href=True))


class TestDeterminism(PageTestCase):
    def test_ET_T10_identical_builds(self):
        self.assertEqual(etat.build(NOMINAL), self.page)
        self.assertEqual(etat.build(NOMINAL).encode("utf-8"), self.page.encode("utf-8"))

    def test_ET_T10_reversed_file_system_order(self):
        # Two specs carry open questions, so the order of the spec blocks in
        # the page depends on the reading order unless spec_files sorts.
        real = Path.rglob

        def forward(path, pattern):
            return iter(sorted(real(path, pattern)))

        def backward(path, pattern):
            return iter(sorted(real(path, pattern))[::-1])

        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "repo"
            shutil.copytree(NOMINAL, root)
            alpha = root / "specs/noyau/alpha.md"
            (root / "specs/noyau/aaa.md").write_text(
                alpha.read_text(encoding="utf-8").replace("alpha", "aaa"),
                encoding="utf-8")
            listing = [p.name for p in backward(root / "specs", "*.md")]
            self.assertNotEqual(listing, [p.name for p in forward(root / "specs", "*.md")])
            with mock.patch.object(Path, "rglob", forward):
                page_forward = etat.build(root)
            with mock.patch.object(Path, "rglob", backward):
                page_backward = etat.build(root)
        self.assertIn('data-spec="specs/noyau/aaa.md"', page_forward)
        self.assertEqual(page_backward, page_forward)

    def test_ET_T11_no_date_other_than_those_read(self):
        def redate(r):
            for p in Path(r).rglob("*"):
                if p.is_file():
                    p.write_text(re.sub(r"\d{4}-\d{2}-\d{2}", "2020-01-02",
                                        p.read_text(encoding="utf-8")), encoding="utf-8")
        with tempfile.TemporaryDirectory() as tmp:
            root = copy_example(tmp, redate)
            with mock.patch.object(time, "time", return_value=1_000_000_000.0):
                first = etat.build(root)
            with mock.patch.object(time, "time", return_value=4_000_000_000.0):
                second = etat.build(root)
        self.assertEqual(first, second)
        dates = set(re.findall(r"\d{4}-\d{2}-\d{2}", first))
        self.assertEqual(dates, {"2020-01-02"})
        self.assertNotIn("2026", first)


class TestSecurity(unittest.TestCase):
    def test_ET_T12_hostile_text_is_escaped(self):
        with tempfile.TemporaryDirectory() as tmp:
            page = etat.build(copy_example(tmp, _hostile))
        escaped = html.escape(HOSTILE, quote=True)
        self.assertIn("&lt;script&gt;alert(1)&lt;/script&gt;", page)
        self.assertIn("&quot;&amp;&#x27;", page)
        self.assertNotIn("alert(1)</script>", page)
        self.assertEqual(page.count("<script"), 1)
        self.assertEqual(len(find(parse(page), "script")), 1)
        dom = parse(page)
        # decision subject, decision file, question, source title: each shown escaped
        row = [r for r in find(dom, "tr", data_statut=True) if "remplacée" in r.attrs["data-statut"]][0]
        self.assertIn(HOSTILE, row.text())                     # text node = original characters
        self.assertGreaterEqual(page.count(escaped), 3)        # subject, question, source title
        self.assertIn(html.escape("<script>alert(1)</script>\"&'.md", quote=True), page)
        self.assertEqual(page.count(escaped), len(re.findall(re.escape(escaped), page)))

    def test_ET_T18_self_contained_page(self):
        page = etat.build(NOMINAL)
        dom = parse(page)
        scripts = find(dom, "script")
        self.assertEqual(len(scripts), 1)
        self.assertNotIn("src", scripts[0].attrs)
        self.assertIsNone(re.search(r"\son[a-z]+\s*=", page))
        for needle in ("http://", "https://", "@import"):
            self.assertNotIn(needle, page)
        # url() only as a fragment reference inside the page (SVG marker)
        self.assertIsNone(re.search(r"url\((?!#)", page))
        for n in dom.iter():
            self.assertNotIn(n.tag, ("link", "img", "iframe", "object", "embed", "video", "audio"))
            self.assertFalse(any(k.startswith("on") for k in n.attrs))
            for attr in ("src", "href", "action", "srcset", "poster"):
                if attr in n.attrs:
                    self.assertTrue(n.attrs[attr].startswith("#"), (n.tag, attr, n.attrs[attr]))
        self.assertIsNone(re.search(r"""["'(]\s*//""", page))
        self.assertTrue(page.startswith("<!DOCTYPE html>"))
        self.assertIn('<meta charset="utf-8">', page)
        self.assertIn("prefers-color-scheme: dark", page)

    def test_ET_T24_script_text_is_constant(self):
        texts = []
        for mutate in (None, _hostile, _second_example):
            with tempfile.TemporaryDirectory() as tmp:
                dom = parse(etat.build(copy_example(tmp, mutate)))
            texts.append(find(dom, "script")[0].raw_text())
        self.assertEqual(texts[0], texts[1])
        self.assertEqual(texts[0], texts[2])
        self.assertEqual(texts[0], etat.SCRIPT)
        self.assertTrue(etat.SCRIPT.strip())
        with tempfile.TemporaryDirectory() as tmp:
            other = etat.build(copy_example(tmp, _second_example))
        self.assertNotEqual(other, etat.build(NOMINAL))

    def test_ET_T25_no_file_text_in_script(self):
        decisions, specs, sources, roadmap = etat.load_all(NOMINAL)
        words = ["Décision acceptée", "Décision proposée", "alpha2000", "Un livre", "Un article",
                 "Question ouverte", "Une réserve", "a.md", "alpha.md", "objectif un", "livrable un",
                 "noyau", "Noyau minimal"]
        words += [d.file for d in decisions] + [d.subject for d in decisions]
        words += [s.key for s in sources] + [s.path for s in specs]
        words += [s.title for s in roadmap.steps if s.title]
        for w in words:
            self.assertNotIn(w, etat.SCRIPT, w)
        # data are carried by attributes of the HTML, not by the script
        page = etat.build(NOMINAL)
        self.assertIn('data-statut="acceptée, provisoire"', page)
        self.assertIn('data-phase="1"', page)


class TestPhaseErrors(ErrorCaseMixin, unittest.TestCase):
    def test_phase_section_missing(self):
        def drop_phase_3(r):
            path = Path(r) / "docs/feuille-de-route.md"
            text = path.read_text(encoding="utf-8")
            a, b = text.index("### Phase 3"), text.index("### Phase 4")
            path.write_text(text[:a] + text[b:], encoding="utf-8")
        self.check_case(("phase_3_absente", drop_phase_3, "docs/feuille-de-route.md", None, "Phase 3"))

    def test_phase_without_objective(self):
        self.check_case((
            "sans_objectif", lambda r: edit(r, "docs/feuille-de-route.md", "- **Objectif** : objectif deux.\n", ""),
            "docs/feuille-de-route.md",
            lambda r: line_of(r, "docs/feuille-de-route.md", "### Phase 2"), "Objectif"))


if __name__ == "__main__":
    unittest.main()
