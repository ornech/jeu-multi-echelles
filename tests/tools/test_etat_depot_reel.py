"""ET-T22: the page builds on the real repository (build, not main: nothing is written)."""

import re
import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "tools"))

import etat  # noqa: E402


class TestRealRepository(unittest.TestCase):
    def test_ET_T22_build_on_real_repository(self):
        page = etat.build(REPO)   # raises EtatError on any unreadable source
        self.assertTrue(page.strip())
        self.assertTrue(page.startswith("<!DOCTYPE html>"))

    def test_overview_on_real_repository(self):
        page = etat.build(REPO)
        table = (REPO / "docs" / "feuille-de-route.md").read_text(encoding="utf-8")
        rows = re.findall(r"^\| \d+ \|", table, flags=re.M)
        segments = re.findall(r'<g data-segment="(\d+)"', page)
        self.assertEqual(len(segments), len(rows))
        banner = page.split('id="vue-phases"', 1)[1].split('id="vue-progression"', 1)[0]
        self.assertEqual(len(re.findall(r'<a class="phase-case', banner)), 7)
        ids = re.findall(r'\sid="([^"]+)"', page)
        self.assertEqual(len(ids), len(set(ids)))

    def test_ET_T45_graph_on_real_repository(self):
        *_, roadmap = etat.load_all(REPO)
        g = etat.compute_graph(roadmap.steps, etat.file_reader(REPO))
        orders = [s.order for s in roadmap.steps]
        self.assertEqual(sorted(n.order for n in g.nodes), sorted(orders))
        between = [e for e in g.edges
                   if e.kind == "solid" and {e.source, e.target} == {7, 8}]
        self.assertEqual([(e.source, e.target, e.reciprocal) for e in between],
                         [(7, 8, True)])
        self.assertFalse([e for e in g.edges if e.source == e.target])
        self.assertTrue(all(isinstance(n.layer, int) and n.layer >= 0 for n in g.nodes))
        self.assertEqual(len(g.nodes), len(orders))

    def test_ET_T47_dotted_chain_on_real_repository(self):
        *_, roadmap = etat.load_all(REPO)
        g = etat.compute_graph(roadmap.steps, etat.file_reader(REPO))
        self.assertEqual([(e.source, e.target) for e in g.edges if e.kind == "dotted"],
                         [(10, 11), (11, 12), (12, 13), (13, 14)])

    def test_ET_T45_T47_drawing_on_real_repository(self):
        page = etat.build(REPO)
        svg = page.split('id="svg-dependances"', 1)[1].split("</svg>", 1)[0]
        nodes = re.findall(r'<a href="#detail-etape-(\d+)"', svg)
        self.assertEqual(len(nodes), 14)
        arcs = re.findall(r'<g class="arc[^"]*" data-de="(\d+)" data-vers="(\d+)">(.*?)</g>',
                          svg, flags=re.S)
        self.assertNotIn("<line", svg)
        self.assertEqual(len(re.findall(r'<path d="M[^"]* C[^"]*"', svg)), 18)
        dotted = [a for a in arcs if "stroke-dasharray" in a[2]]
        self.assertEqual(len(arcs), 18)
        self.assertEqual(len(arcs) - len(dotted), 14)
        self.assertEqual(len(dotted), 4)
        self.assertEqual([a for a in arcs if {a[0], a[1]} == {"7", "8"}][0][:2], ("7", "8"))
        self.assertEqual(len([a for a in arcs if {a[0], a[1]} == {"7", "8"}]), 1)
        ids = re.findall(r'\sid="([^"]+)"', page)
        self.assertEqual(len(ids), len(set(ids)))
        for n in nodes:  # each node leads to an existing detail
            self.assertEqual(ids.count(f"detail-etape-{n}"), 1, n)

    def test_details_formulas_on_real_repository(self):
        page = etat.build(REPO)
        *_, roadmap = etat.load_all(REPO)
        for step in roadmap.steps:
            detail = re.search(rf'<section class="detail-etape" id="detail-etape-{step.order}">(.*?)</section>',
                               page, re.S).group(1)
            if step.file is None:
                self.assertIn("Aucun fichier pour l'instant.", detail, step.order)
            elif step.file.startswith("docs/decisions/"):
                self.assertIn("Sans objet : décision, pas de section de réserves", detail, step.order)
            self.assertNotIn("Q6 Q6", detail)
            self.assertNotIn("**", detail, step.order)
        self.assertNotIn("Q6 Q6", page)

    def test_right_margin_on_real_repository(self):
        page = etat.build(REPO)
        svg = page.split('id="svg-dependances"', 1)[1].split("</svg>", 1)[0]
        width = float(re.search(r'viewBox="0 0 ([\d.]+) ', page).group(1))
        right = max(float(x) + float(w) for x, w in
                    re.findall(r'<rect x="([\d.]+)" y="[\d.]+" width="(136)"', svg))
        self.assertGreaterEqual(width - right, 8)


if __name__ == "__main__":
    unittest.main()
