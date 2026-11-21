"""Tests of the step graph calculations of tools/etat.py (ET-T43 to ET-T47).

Step 3a: data only, no HTML or SVG. Run: python3 -m unittest discover -s tests/tools -v
"""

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
ROADMAP = "docs/feuille-de-route.md"


def mk(n, with_file=True):
    return etat.Step(n, f"t{n}", f"docs/s{n}.md" if with_file else None,
                     "brouillon" if with_file else "à faire")


def graph(steps, texts):
    """Compute the graph over simulated files; return (graph, files read)."""
    reads = []

    def reader(path):
        reads.append(path)
        return texts.get(path, "")
    return etat.compute_graph(steps, reader), reads


def solid(g):
    return [(e.source, e.target) for e in g.edges if e.kind == "solid"]


def dotted(g):
    return [(e.source, e.target) for e in g.edges if e.kind == "dotted"]


class TestCitations(unittest.TestCase):
    def test_ET_T43_solid_arc_from_cited_to_citing(self):
        steps = [mk(1), mk(2), mk(3)]
        g, _ = graph(steps, {"docs/s3.md": "voir docs/s2.md pour le détail"})
        self.assertEqual(solid(g), [(2, 3)])
        self.assertEqual(dotted(g), [])

    def test_ET_T43_no_arc_without_citation(self):
        g, _ = graph([mk(1), mk(2), mk(3)], {})
        self.assertEqual(g.edges, [])

    def test_ET_T43_self_citation_and_outside_file_give_no_arc(self):
        steps = [mk(1), mk(2)]
        texts = {"docs/s2.md": "docs/s2.md et docs/hors-tableau.md"}
        g, _ = graph(steps, texts)
        self.assertEqual(g.edges, [])

    def test_ET_T43_find_citations_never_returns_a_self_citation(self):
        steps = [mk(1), mk(2)]
        found = etat.find_citations(steps, lambda p: "docs/s1.md docs/s2.md docs/hors.md")
        self.assertEqual(found, {(1, 2), (2, 1)})

    def test_ET_T43_citation_is_exact_and_case_sensitive(self):
        steps = [mk(1), mk(2)]
        g, _ = graph(steps, {"docs/s2.md": "DOCS/S1.MD, docs/s1.mdx"})
        self.assertEqual(solid(g), [(1, 2)])  # "docs/s1.mdx" contains "docs/s1.md"
        g, _ = graph(steps, {"docs/s2.md": "DOCS/S1.MD, Docs/s1.md"})
        self.assertEqual(solid(g), [])

    def test_ET_T43_each_file_is_read_once(self):
        steps = [mk(1), mk(2), mk(3), mk(4, False)]
        _, reads = graph(steps, {"docs/s3.md": "docs/s1.md docs/s2.md"})
        self.assertEqual(sorted(reads), ["docs/s1.md", "docs/s2.md", "docs/s3.md"])

    def test_ET_T43_step_without_file_has_no_solid_arc(self):
        steps = [mk(1), mk(2, False)]
        g, reads = graph(steps, {"docs/s1.md": "docs/s2.md"})
        self.assertEqual(solid(g), [])
        self.assertEqual(reads, ["docs/s1.md"])


class TestLayers(unittest.TestCase):
    STEPS = [mk(1), mk(2), mk(3), mk(4), mk(5, False), mk(6, False)]
    TEXTS = {"docs/s2.md": "docs/s1.md", "docs/s3.md": "docs/s2.md docs/s1.md",
             "docs/s4.md": "rien"}

    def layers(self, g):
        return {n.order: n.layer for n in g.nodes}

    def test_ET_T44_expected_layers_and_rows(self):
        g, _ = graph(self.STEPS, self.TEXTS)
        # 1 -> 2 -> 3 ; 1 -> 3 ; 4 alone ; 5 after 4 (dotted) ; 6 after 5 (dotted)
        self.assertEqual(self.layers(g), {1: 0, 2: 1, 3: 2, 4: 0, 5: 1, 6: 2})
        rows = {n.order: n.row for n in g.nodes}
        self.assertEqual(rows, {1: 0, 4: 1, 2: 0, 5: 1, 3: 0, 6: 1})

    def test_ET_T44_result_independent_of_read_order(self):
        g1, reads1 = graph(self.STEPS, self.TEXTS)
        g2, reads2 = graph(list(reversed(self.STEPS)), self.TEXTS)
        self.assertNotEqual(reads1, reads2)  # the simulated read order did change
        self.assertEqual(repr(g1).encode("utf-8"), repr(g2).encode("utf-8"))
        self.assertEqual(g1, g2)

    def test_ET_T44_nodes_ordered_by_layer_then_table_order(self):
        g, _ = graph(self.STEPS, self.TEXTS)
        keys = [(n.layer, n.row) for n in g.nodes]
        self.assertEqual(keys, sorted(keys))
        for layer in {n.layer for n in g.nodes}:
            orders = [n.order for n in g.nodes if n.layer == layer]
            self.assertEqual(orders, sorted(orders))

    def test_node_order_within_a_layer_follows_table_order(self):
        g, _ = graph([mk(1), mk(2), mk(3)], {})
        self.assertEqual([(n.order, n.layer, n.row) for n in g.nodes],
                         [(1, 0, 0), (2, 0, 1), (3, 0, 2)])

    def test_coordinates_are_integers_derived_from_layer_and_row(self):
        g, _ = graph(self.STEPS, self.TEXTS)
        for n in g.nodes:
            self.assertEqual(n.x, n.layer * etat.GRAPH_COL_W)
            self.assertEqual(n.y, n.row * etat.GRAPH_ROW_H)
            self.assertIsInstance(n.x, int)
            self.assertIsInstance(n.y, int)
        self.assertEqual(g.width, (max(n.layer for n in g.nodes) + 1) * etat.GRAPH_COL_W)
        self.assertEqual(g.height, (max(n.row for n in g.nodes) + 1) * etat.GRAPH_ROW_H)

    def test_layer_is_longest_path_not_shortest(self):
        # 3 cites 1 and 2 ; 2 cites 1 : paths 1->3 (1) and 1->2->3 (2): layer 2
        steps = [mk(1), mk(2), mk(3)]
        g, _ = graph(steps, {"docs/s2.md": "docs/s1.md",
                             "docs/s3.md": "docs/s1.md docs/s2.md"})
        self.assertEqual(self.layers(g)[3], 2)

    def test_single_step_one_layer_no_arc(self):
        g, _ = graph([mk(1)], {})
        self.assertEqual(g.edges, [])
        self.assertEqual([(n.order, n.layer, n.row) for n in g.nodes], [(1, 0, 0)])


class TestReciprocal(unittest.TestCase):
    def test_ET_T45_edges_in_explicit_order_not_set_order(self):
        # every step cites all the earlier ones: 36 non-reciprocal pairs
        steps = [mk(n) for n in range(1, 10)]
        texts = {f"docs/s{b}.md": " ".join(f"docs/s{a}.md" for a in range(1, b))
                 for b in range(2, 10)}
        found = etat.find_citations(steps, lambda p: texts.get(p, ""))
        self.assertEqual(len(found), 36)
        # precondition: the raw set order differs from the sorted order
        self.assertNotEqual(list(found), sorted(found))
        g, _ = graph(steps, texts)
        self.assertEqual(solid(g), sorted(solid(g)))
        self.assertEqual(len(solid(g)), 36)

    def test_ET_T45_one_arc_from_lowest_to_highest_order(self):
        steps = [mk(7), mk(8)]
        g, _ = graph(steps, {"docs/s7.md": "docs/s8.md", "docs/s8.md": "docs/s7.md"})
        self.assertEqual(solid(g), [(7, 8)])
        self.assertNotIn((8, 7), solid(g))
        edge = g.edges[0]
        self.assertTrue(edge.reciprocal)
        self.assertEqual(edge.label, "citation réciproque")
        self.assertTrue(edge.counts_for_layers)

    def test_ET_T45_reciprocal_is_independent_of_which_file_is_read_first(self):
        steps = [mk(7), mk(8)]
        texts = {"docs/s7.md": "docs/s8.md", "docs/s8.md": "docs/s7.md"}
        self.assertEqual(graph(steps, texts)[0], graph(steps[::-1], texts)[0])

    def test_ET_T45_plain_arc_is_not_marked_reciprocal(self):
        g, _ = graph([mk(1), mk(2)], {"docs/s2.md": "docs/s1.md"})
        self.assertFalse(g.edges[0].reciprocal)
        self.assertEqual(g.edges[0].label, "")

    def test_reciprocal_pair_gives_layers_low_before_high(self):
        g, _ = graph([mk(7), mk(8)], {"docs/s7.md": "docs/s8.md", "docs/s8.md": "docs/s7.md"})
        self.assertEqual([(n.order, n.layer) for n in g.nodes], [(7, 0), (8, 1)])


class TestBackwardAndCycles(unittest.TestCase):
    def test_ET_T46_backward_arc_is_kept_but_not_in_layers(self):
        # step 1 cites step 2 (non reciprocal): arc 2 -> 1, backward
        g, _ = graph([mk(1), mk(2)], {"docs/s1.md": "docs/s2.md"})
        self.assertEqual(solid(g), [(2, 1)])
        self.assertFalse(g.edges[0].counts_for_layers)
        self.assertFalse(g.edges[0].reciprocal)
        self.assertEqual({n.order: n.layer for n in g.nodes}, {1: 0, 2: 0})

    def test_ET_T46_three_step_cycle_terminates_with_defined_layers(self):
        # A=1 cites B=2, B cites C=3, C cites A
        steps = [mk(1), mk(2), mk(3)]
        texts = {"docs/s1.md": "docs/s2.md", "docs/s2.md": "docs/s3.md",
                 "docs/s3.md": "docs/s1.md"}
        g, _ = graph(steps, texts)
        self.assertEqual(sorted(solid(g)), [(1, 3), (2, 1), (3, 2)])
        retained = [(e.source, e.target) for e in g.edges if e.counts_for_layers]
        self.assertEqual(retained, [(1, 3)])
        self.assertEqual({n.order: n.layer for n in g.nodes}, {1: 0, 2: 0, 3: 1})

    def test_backward_arc_does_not_shift_a_layer(self):
        # 3 cites 4 (backward arc 4 -> 3): 3 stays in layer 0
        g, _ = graph([mk(1), mk(2), mk(3), mk(4)], {"docs/s3.md": "docs/s4.md"})
        self.assertEqual({n.order: n.layer for n in g.nodes}[3], 0)


class TestDotted(unittest.TestCase):
    def test_ET_T47_step_without_file_linked_to_previous_step(self):
        steps = [mk(1), mk(2, False)]
        g, _ = graph(steps, {})
        self.assertEqual(dotted(g), [(1, 2)])
        self.assertEqual(solid(g), [])
        self.assertFalse(g.edges[0].reciprocal)
        node = [n for n in g.nodes if n.order == 2][0]
        self.assertEqual(node.state, "à faire")
        self.assertIsNone(node.file)

    def test_ET_T47_consecutive_steps_without_file_form_a_chain(self):
        steps = [mk(1), mk(2, False), mk(3, False), mk(4, False)]
        g, _ = graph(steps, {})
        self.assertEqual(dotted(g), [(1, 2), (2, 3), (3, 4)])
        self.assertEqual({n.order: n.layer for n in g.nodes}, {1: 0, 2: 1, 3: 2, 4: 3})

    def test_ET_T47_no_solid_arc_touches_a_step_without_file(self):
        steps = [mk(1), mk(2, False), mk(3)]
        g, _ = graph(steps, {"docs/s1.md": "docs/s3.md docs/s2.md",
                             "docs/s3.md": "docs/s1.md"})
        for s, t in solid(g):
            self.assertNotIn(2, (s, t))

    def test_first_step_without_file_has_no_arc(self):
        g, _ = graph([mk(1, False), mk(2)], {})
        self.assertEqual(g.edges, [])

    def test_dotted_arc_follows_table_order_not_input_order(self):
        steps = [mk(3, False), mk(1), mk(2, False)]
        g, _ = graph(steps, {})
        self.assertEqual(dotted(g), [(1, 2), (2, 3)])


class TestFilesystemAndFormatError(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp, True)
        self.root = self.tmp / "depot"
        shutil.copytree(NOMINAL, self.root)

    def test_citation_read_from_real_files(self):
        beta = self.root / "specs/noyau/beta.md"
        beta.write_text(beta.read_text(encoding="utf-8")
                        + "\nVoir specs/noyau/alpha.md.\n", encoding="utf-8")
        *_, roadmap = etat.load_all(self.root)
        g = etat.compute_graph(roadmap.steps, etat.file_reader(self.root))
        self.assertEqual(solid(g), [(2, 3)])
        self.assertEqual(dotted(g), [(4, 5), (5, 6)])

    def test_two_steps_with_the_same_file_is_a_format_error(self):
        road = self.root / ROADMAP
        lines = road.read_text(encoding="utf-8").split("\n")
        idx = next(i for i, l in enumerate(lines) if l.startswith("| 4 |"))
        lines[idx] = "| 4 | Décision proposée | specs/noyau/alpha.md |  |"
        road.write_text("\n".join(lines), encoding="utf-8")
        with self.assertRaises(etat.EtatError) as ctx:
            etat.load_all(self.root)
        self.assertEqual(ctx.exception.file, ROADMAP)
        self.assertEqual(ctx.exception.line, idx + 1)
        self.assertIn("specs/noyau/alpha.md", ctx.exception.cause)
        self.assertIn("deux étapes", ctx.exception.cause)

    def test_same_file_error_gives_nonzero_exit_and_no_page(self):
        road = self.root / ROADMAP
        text = road.read_text(encoding="utf-8").replace(
            "| 4 | Décision proposée | docs/decisions/f.md |",
            "| 4 | Décision proposée | docs/decisions/a.md |")
        road.write_text(text, encoding="utf-8")
        out = self.root / "docs" / "etat.html"
        self.assertNotEqual(etat.main(["--root", str(self.root)]), 0)
        self.assertFalse(out.exists())


if __name__ == "__main__":
    unittest.main()
