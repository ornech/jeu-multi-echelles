"""Tests of the drawing of the step graph (ET-T48 to ET-T52, ET-T59) and of the
details list (step 3b). Run: python3 -m unittest discover -s tests/tools -v
"""

import colorsys
import re
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent.parent
sys.path.insert(0, str(REPO / "tools"))

import etat  # noqa: E402
from test_etat import copy_example, edit, find, parse  # noqa: E402
from test_vue_ensemble import NOMINAL, OverviewCase, page_body, visible_text  # noqa: E402

SENTENCE = "Les arcs sont des citations entre fichiers, pas des dépendances prouvées."
HOSTILE_PATH = "specs/noyau/x < & \" ' é.md"
ID_RE = re.compile(r"^[a-z0-9-]+$")
HEX_RE = re.compile(r"^#[0-9a-f]{6}$")


def luminance(color):
    rgb = [int(color[i:i + 2], 16) / 255 for i in (1, 3, 5)]
    lin = [c / 12.92 if c <= 0.03928 else ((c + 0.055) / 1.055) ** 2.4 for c in rgb]
    return 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2]


def contrast(a, b):
    hi, lo = sorted((luminance(a), luminance(b)), reverse=True)
    return (hi + 0.05) / (lo + 0.05)


def is_red(color):
    r, g, b = (int(color[i:i + 2], 16) / 255 for i in (1, 3, 5))
    h, s, v = colorsys.rgb_to_hsv(r, g, b)
    return (h <= 15 / 360 or h >= 345 / 360) and s >= 0.4 and v >= 0.35


def hostile_repo(tmp):
    """Nominal repository where beta.md gets a hostile path, cited by alpha.md."""
    def mutate(r):
        (r / "specs/noyau/beta.md").rename(r / HOSTILE_PATH)
        edit(r, "docs/feuille-de-route.md", "specs/noyau/beta.md", HOSTILE_PATH)
        alpha = r / "specs/noyau/alpha.md"
        alpha.write_text(alpha.read_text(encoding="utf-8")
                         + f"\nVoir {HOSTILE_PATH} pour la suite.\n", encoding="utf-8")
    return copy_example(tmp, mutate)


class GraphCase(OverviewCase):
    def block(self):
        return self.one("vue-dependances")

    def svg(self):
        found = find(self.block(), "svg")
        self.assertEqual(len(found), 1)
        return found[0]

    def nodes(self):
        return find(self.svg(), "a")

    def arcs(self):
        return find(self.svg(), None, data_de=True)


class TestStructure(GraphCase):
    def test_block_sits_between_progress_and_detail(self):
        page = self.page
        self.assertLess(page.index('id="vue-progression"'), page.index('id="vue-dependances"'))
        self.assertLess(page.index('id="vue-dependances"'), page.index('<h2 id="detail">'))
        self.assertEqual(len(find(self.dom, "svg", id="svg-dependances")), 1)

    def test_one_native_link_per_step_and_target_exists(self):
        nodes = self.nodes()
        self.assertEqual(sorted(n.attrs["data-noeud"] for n in nodes),
                         [str(i) for i in range(1, 7)])
        for n in nodes:
            self.assertEqual(n.attrs["href"], f"#detail-etape-{n.attrs['data-noeud']}")
            self.assertEqual(len(find(self.dom, None, id=f"detail-etape-{n.attrs['data-noeud']}")), 1)

    def test_imposed_sentence_after_graph_before_details(self):
        text = visible_text(self.block())
        self.assertIn(SENTENCE, text)
        self.assertLess(self.page.index("</svg>", self.page.index('id="svg-dependances"')),
                        self.page.index(SENTENCE))
        self.assertLess(self.page.index(SENTENCE), self.page.index('id="detail-etape-1"'))

    def test_ET_T59_menu_has_dependencies_link_in_order(self):
        menu = self.one("menu-ancres")
        hrefs = [a.attrs["href"] for a in find(menu, "a")]
        self.assertEqual(hrefs, ["#vue-ensemble", "#vue-phases", "#vue-progression",
                                 "#vue-dependances", "#detail"])
        self.assertIn("Dépendances", visible_text(menu))

    def test_arcs_follow_the_graph_edges_in_order(self):
        *_, roadmap = etat.load_all(NOMINAL)
        g = etat.compute_graph(roadmap.steps, etat.file_reader(NOMINAL))
        drawn = [(a.attrs["data-de"], a.attrs["data-vers"]) for a in self.arcs()]
        self.assertEqual(drawn, [(str(e.source), str(e.target)) for e in g.edges])
        # the nominal example has dotted arcs: 4 -> 5 -> 6
        self.assertEqual(drawn, [("4", "5"), ("5", "6")])


class TestDetails(GraphCase):
    def detail(self, n):
        return self.one(f"detail-etape-{n}")

    def test_every_step_has_state_and_file(self):
        states = {1: "acceptée", 2: "validée avec réserves", 3: "brouillon",
                  4: "proposée", 5: "à écrire", 6: "à faire"}
        files = {1: "docs/decisions/a.md", 2: "specs/noyau/alpha.md",
                 3: "specs/noyau/beta.md", 4: "docs/decisions/f.md"}
        for n, state in states.items():
            text = visible_text(self.detail(n))
            self.assertIn(state, text, n)
            self.assertIn(files.get(n, "aucun fichier"), text, n)

    def test_reserves_and_open_questions_listed_separately(self):
        d = self.detail(2)
        reserves = find(d, "li", data_reserve_etape=True)
        questions = find(d, "li", data_question_etape=True)
        self.assertEqual(len(reserves), 3)
        self.assertEqual([q.attrs["data-question-etape"] for q in questions], ["Q1"])
        self.assertNotIn("aucune réserve ouverte", visible_text(d))
        headings = [h.text().strip() for h in find(d, "h4")]
        self.assertEqual(headings, ["Réserves à la validation", "Questions ouvertes"])

    def test_no_open_reserve_only_for_a_spec_with_empty_lists(self):
        d = self.detail(3)                      # spec, brouillon, no reserve, no question
        self.assertIn("aucune réserve ouverte", visible_text(d))
        self.assertFalse(find(d, "li"))

    def test_decision_file_says_not_applicable(self):
        for n in (1, 4):                        # decision files
            d = self.detail(n)
            text = visible_text(d)
            self.assertIn("Sans objet : décision, pas de section de réserves", text, n)
            self.assertNotIn("aucune réserve ouverte", text, n)
            self.assertFalse(find(d, "li"), n)

    def test_step_without_file_says_no_file_yet(self):
        for n in (5, 6):
            text = visible_text(self.detail(n))
            self.assertIn("Aucun fichier pour l'instant.", text, n)
            self.assertNotIn("aucune réserve ouverte", text, n)
            self.assertNotIn("Sans objet", text, n)

    def test_question_label_is_not_repeated(self):
        q = find(self.detail(2), "li", data_question_etape=True)[0]
        text = visible_text(q)
        self.assertTrue(text.startswith("Q1 (ouverte"), text)
        self.assertNotIn("Q1 Q1", text)

    def test_closed_question_alone_is_not_listed(self):
        text = visible_text(self.detail(2))
        self.assertNotIn("Q2", text)


class TestEscapingET_T48(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.root = hostile_repo(cls.tmp.name)
        cls.page = etat.build(cls.root)
        cls.dom = parse(cls.page)

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def test_ET_T48_path_is_escaped_everywhere(self):
        self.assertNotIn(HOSTILE_PATH, self.page)
        self.assertIn(etat.esc(HOSTILE_PATH), self.page)
        d = find(self.dom, None, id="detail-etape-3")[0]
        self.assertIn(HOSTILE_PATH, visible_text(d))
        self.assertNotIn("<script>alert", self.page)

    def test_ET_T48_citation_arc_exists_for_the_hostile_path(self):
        svg = find(self.dom, "svg", id="svg-dependances")[0]
        arcs = [(a.attrs["data-de"], a.attrs["data-vers"]) for a in find(svg, None, data_de=True)]
        self.assertIn(("3", "2"), arcs)

    def test_ET_T48_ids_and_fragments_are_plain(self):
        ids = [n.attrs["id"] for n in self.dom.iter() if "id" in n.attrs]
        for i in ids:
            self.assertRegex(i, ID_RE)
        for n in find(find(self.dom, "svg", id="svg-dependances")[0], "a"):
            self.assertRegex(n.attrs["href"][1:], ID_RE)
        refs = [v for n in self.dom.iter() for k, v in n.attrs.items()
                if k in ("aria-labelledby", "marker-end")]
        for ref in refs:
            for token in re.findall(r"[^\s()#]+", ref.replace("url", "")):
                self.assertRegex(token, ID_RE)
        svg_text = self.page.split('id="svg-dependances"', 1)[1].split("</svg>", 1)[0]
        for attr in re.findall(r'(data-[a-z-]+)="([^"]*)"', svg_text):
            self.assertRegex(attr[1], r"^[0-9]+$", attr)


class TestPageWideET_T49(GraphCase):
    def test_ET_T49_unique_ids_over_the_whole_page(self):
        ids = [n.attrs["id"] for n in self.dom.iter() if "id" in n.attrs]
        self.assertEqual(len(ids), len(set(ids)))
        self.assertIn("svg-dependances", ids)

    def test_ET_T49_title_then_desc_non_empty_and_labelled(self):
        svg = self.svg()
        kids = [c for c in svg.children if not isinstance(c, str)]
        self.assertEqual([k.tag for k in kids[:2]], ["title", "desc"])
        self.assertTrue(kids[0].text().strip() and kids[1].text().strip())
        self.assertEqual(svg.attrs["aria-labelledby"].split(),
                         [kids[0].attrs["id"], kids[1].attrs["id"]])

    def test_ET_T49_marker_defined_once_and_used_by_every_arc(self):
        markers = find(self.svg(), "marker")
        self.assertEqual(len(markers), 1)
        mid = markers[0].attrs["id"]
        for arc in self.arcs():
            lines = find(arc, "path")
            self.assertEqual(len(lines), 1)
            self.assertEqual(lines[0].attrs["marker-end"], f"url(#{mid})")


class TestStatesET_T50(GraphCase):
    STATES = {"1": "acceptée", "2": "validée avec réserves", "3": "brouillon",
              "4": "proposée", "5": "à écrire", "6": "à faire"}
    DASHED = {"3", "4", "5"}

    def rect(self, node):
        found = find(node, "rect")
        self.assertEqual(len(found), 1)
        return found[0]

    def test_ET_T50_dashes_for_brouillon_and_a_ecrire_only(self):
        for node in self.nodes():
            n = node.attrs["data-noeud"]
            has = "stroke-dasharray" in self.rect(node).attrs
            self.assertEqual(has, n in self.DASHED, n)

    def test_ET_T50_dotted_arcs_are_dashed_and_solid_are_not(self):
        *_, roadmap = etat.load_all(NOMINAL)
        g = etat.compute_graph(roadmap.steps, etat.file_reader(NOMINAL))
        for arc, edge in zip(self.arcs(), g.edges):
            has = "stroke-dasharray" in find(arc, "path")[0].attrs
            self.assertEqual(has, edge.kind == "dotted")

    def test_ET_T50_state_in_words_in_title_and_visible(self):
        for node in self.nodes():
            n = node.attrs["data-noeud"]
            title = [c for c in node.children if not isinstance(c, str) and c.tag == "title"]
            self.assertEqual(len(title), 1)
            self.assertIn(self.STATES[n], title[0].text(), n)
            self.assertTrue(title[0].text().startswith(f"Étape {n} : "))
            shown = " ".join(t.text().strip() for t in find(node, "text"))
            self.assertIn(self.STATES[n], " ".join(shown.split()), n)

    def test_ET_T50_colours_are_in_the_closed_list_and_not_red(self):
        allowed = set(etat.PALETTE.values())
        for color in allowed:
            self.assertRegex(color, HEX_RE)
            self.assertFalse(is_red(color), color)
        used = set()
        for n in self.svg().iter():
            for attr in ("fill", "stroke"):
                v = n.attrs.get(attr)
                if v and v != "none":
                    used.add(v)
        self.assertTrue(used)
        self.assertLessEqual(used, allowed)

    def test_ET_T50_text_contrast_at_least_4_5_and_outlines_3(self):
        background = find(self.svg(), "rect")[0].attrs["fill"]  # page-sized rect first
        for node in self.nodes():
            fill = self.rect(node).attrs["fill"]
            for t in find(node, "text"):
                self.assertGreaterEqual(contrast(t.attrs["fill"], fill), 4.5, node.attrs["href"])
            self.assertGreaterEqual(contrast(self.rect(node).attrs["stroke"], background), 3.0)
        for arc in self.arcs():
            self.assertGreaterEqual(contrast(find(arc, "path")[0].attrs["stroke"], background), 3.0)
        marker = find(self.svg(), "marker")[0]
        for shape in marker.iter():
            if "fill" in shape.attrs:
                self.assertGreaterEqual(contrast(shape.attrs["fill"], background), 3.0)

    def test_ET_T50_reciprocal_arc_mention_in_title(self):
        # nominal example: no reciprocal arc, so none carries the mention
        for arc in self.arcs():
            self.assertNotIn("réciproque", " ".join(t.text() for t in find(arc, "title")))


class TestReciprocalArc(unittest.TestCase):
    def test_reciprocal_arc_title_carries_the_mention_once(self):
        with tempfile.TemporaryDirectory() as tmp:
            def mutate(r):
                for rel, other in (("specs/noyau/alpha.md", "specs/noyau/beta.md"),
                                   ("specs/noyau/beta.md", "specs/noyau/alpha.md")):
                    p = r / rel
                    p.write_text(p.read_text(encoding="utf-8") + f"\nVoir {other}.\n",
                                 encoding="utf-8")
            page = etat.build(copy_example(tmp, mutate))
        svg = find(parse(page), "svg", id="svg-dependances")[0]
        between = [a for a in find(svg, None, data_de=True)
                   if {a.attrs["data-de"], a.attrs["data-vers"]} == {"2", "3"}]
        self.assertEqual(len(between), 1)
        self.assertEqual((between[0].attrs["data-de"], between[0].attrs["data-vers"]), ("2", "3"))
        self.assertIn(etat.RECIPROCAL_LABEL, find(between[0], "title")[0].text())
        others = [a for a in find(svg, None, data_de=True) if a not in between]
        for a in others:
            self.assertNotIn(etat.RECIPROCAL_LABEL, find(a, "title")[0].text())


class TestWithoutScriptET_T51(GraphCase):
    def test_ET_T51_details_and_links_valid_without_the_script(self):
        page = re.sub(r"<script>.*?</script>", "", self.page, flags=re.S)
        self.assertNotIn("<script", page)
        dom = parse(page)
        ids = {n.attrs["id"] for n in dom.iter() if "id" in n.attrs}
        links = [n for n in find(dom, "svg", id="svg-dependances")[0].iter()
                 if n.tag == "a"]
        self.assertEqual(len(links), 6)
        for a in links:
            self.assertTrue(a.attrs["href"].startswith("#"))
            self.assertIn(a.attrs["href"][1:], ids)
        for n in range(1, 7):
            self.assertTrue(visible_text(find(dom, None, id=f"detail-etape-{n}")[0]))
        self.assertIn(SENTENCE, visible_text(find(dom, None, id="vue-dependances")[0]))


class TestScriptET_T52(GraphCase):
    def test_ET_T52_arcs_carry_numeric_attributes(self):
        for a in self.arcs():
            self.assertRegex(a.attrs["data-de"], r"^[0-9]+$")
            self.assertRegex(a.attrs["data-vers"], r"^[0-9]+$")

    def test_ET_T52_single_constant_script_without_data(self):
        scripts = find(self.dom, "script")
        self.assertEqual(len(scripts), 1)
        self.assertEqual(scripts[0].raw_text(), etat.SCRIPT)
        self.assertIn("data-de", etat.SCRIPT)
        self.assertIn("data-vers", etat.SCRIPT)
        self.assertIn("arc-actif", etat.SCRIPT)

    def test_ET_T52_script_is_identical_whatever_the_repository(self):
        with tempfile.TemporaryDirectory() as tmp:
            page = etat.build(hostile_repo(tmp))
        scripts = find(parse(page), "script")
        self.assertEqual(len(scripts), 1)
        self.assertEqual(scripts[0].raw_text(), etat.SCRIPT)

    def test_script_reads_attributes_only(self):
        # it must not write attributes nor build markup
        for forbidden in ("setAttribute", "innerHTML", "createElement", "insertAdjacent"):
            self.assertNotIn(forbidden, etat.SCRIPT)
        self.assertIn("classList", etat.SCRIPT)


class TestReadability(GraphCase):
    def test_font_size_at_least_12px_at_1000px_width(self):
        w = float(self.svg().attrs["viewbox"].split()[2])
        sizes = [float(t.attrs["font-size"]) for t in find(self.svg(), "text")]
        self.assertTrue(sizes)
        for size in sizes:
            self.assertGreaterEqual(size * 1000 / w, 12.0, size)

    def test_font_size_on_a_graph_with_many_layers(self):
        # the real repository has 7 layers: the widest case met so far
        page = etat.build(REPO)
        svg = find(parse(page), "svg", id="svg-dependances")[0]
        w = float(svg.attrs["viewbox"].split()[2])
        for t in find(svg, "text"):
            self.assertGreaterEqual(float(t.attrs["font-size"]) * 1000 / w, 12.0)

    def test_long_title_wraps_over_two_lines_and_full_title_is_in_title(self):
        lines = etat.wrap_label("1. " + "mot " * 40, etat.NODE_LINE_CHARS, 2)
        self.assertEqual(len(lines), 2)
        self.assertTrue(all(len(x) <= etat.NODE_LINE_CHARS for x in lines))
        self.assertTrue(lines[-1].endswith("…"))
        self.assertEqual(etat.wrap_label("court", etat.NODE_LINE_CHARS, 2), ["court"])

    def test_layout_constants_fit_the_nodes(self):
        self.assertGreaterEqual(etat.GRAPH_COL_W, etat.NODE_W + 16)
        self.assertGreaterEqual(etat.GRAPH_ROW_H, etat.NODE_H + 8)
        self.assertGreaterEqual(etat.NODE_H, 4 * etat.GRAPH_FONT + 8)


def path_points(d, steps=200):
    """Sample the cubic Bezier "M x y C x y x y x y" of an arc."""
    nums = [float(v) for v in re.findall(r"-?\d+(?:\.\d+)?", d)]
    assert re.match(r"^M[^C]*C", d) and len(nums) == 8, d
    (x0, y0, x1, y1, x2, y2, x3, y3) = nums
    pts = []
    for i in range(steps + 1):
        t = i / steps
        a, b, c, e = (1 - t) ** 3, 3 * t * (1 - t) ** 2, 3 * t * t * (1 - t), t ** 3
        pts.append((a * x0 + b * x1 + c * x2 + e * x3, a * y0 + b * y1 + c * y2 + e * y3))
    return nums, pts


def node_boxes(svg):
    boxes = {}
    for a in find(svg, "a"):
        r = find(a, "rect")[0]
        x, y = float(r.attrs["x"]), float(r.attrs["y"])
        boxes[int(a.attrs["data-noeud"])] = (x, y, x + float(r.attrs["width"]),
                                             y + float(r.attrs["height"]))
    return boxes


def graph_svg(page):
    return find(parse(page), "svg", id="svg-dependances")[0]


class TestRightEdgeNotCutET_T53(unittest.TestCase):
    """Node 14 was cut at 1,280 px: the SVG min-width exceeded its container."""

    CONTAINER = 62 * 16   # body max-width: 62rem

    def test_margin_right_of_the_last_node_at_least_8_units(self):
        for page in (etat.build(REPO), etat.build(NOMINAL)):
            svg = graph_svg(page)
            width = float(svg.attrs["viewbox"].split()[2])
            right = max(b[2] for b in node_boxes(svg).values())
            self.assertGreaterEqual(width - right, 8, (width, right))

    def style_rules(self):
        page = etat.build(NOMINAL)
        css = re.search(r"<style>(.*?)</style>", page, re.S).group(1)
        return [(sel.strip(), body) for sel, body in re.findall(r"([^{}]+)\{([^}]*)\}", css)
                if ".vue-graphe" in sel]

    def test_graph_block_css_does_not_hide_overflow(self):
        rules = self.style_rules()
        self.assertTrue(rules)
        for sel, body in rules:
            self.assertIsNone(re.search(r"overflow(-x|-y)?\s*:\s*(hidden|clip)", body), sel)

    def test_graph_svg_min_width_fits_the_container(self):
        found = False
        for sel, body in self.style_rules():
            for m in re.finditer(r"(?<![-\w])min-width\s*:\s*([\d.]+)(px|rem)", body):
                found = True
                v = float(m.group(1)) * (16 if m.group(2) == "rem" else 1)
                self.assertLessEqual(v, self.CONTAINER, (sel, body))
        self.assertTrue(found)   # a minimum width is kept: the text stays readable


class TestStrongConversion(unittest.TestCase):
    def convert(self, text):
        return etat.inline_strong(text)

    def test_pair_becomes_strong_after_escaping(self):
        self.assertEqual(self.convert("un **mot** ici"), "un <strong>mot</strong> ici")

    def test_escaping_comes_first(self):
        out = self.convert('**a** < & " <strong>x</strong>')
        self.assertEqual(out, '<strong>a</strong> &lt; &amp; &quot; '
                              '&lt;strong&gt;x&lt;/strong&gt;')

    def test_two_pairs_and_unclosed_marker(self):
        self.assertEqual(self.convert("**a**b**c**"), "<strong>a</strong>b<strong>c</strong>")
        self.assertEqual(self.convert("avant **ouvert"), "avant **ouvert")
        self.assertEqual(self.convert("**a** puis **b"), "<strong>a</strong> puis **b")

    def test_code_segments_are_left_alone(self):
        out = self.convert("`a**b` et **c**")
        self.assertEqual(out, "<code>a**b</code> et <strong>c</strong>")
        out = self.convert("`**` et ** seul")
        self.assertEqual(out, "<code>**</code> et ** seul")

    def test_page_with_markers_in_reserves(self):
        with tempfile.TemporaryDirectory() as tmp:
            def mutate(r):
                edit(r, "specs/noyau/alpha.md", "- **Une réserve** : texte.",
                     '- **Une réserve** : <b>x</b> & "q" **a**b**c** fin **ouvert. Bloque : T1.\n'
                     "- **Seconde** : texte.")
            page = etat.build(copy_example(tmp, mutate))
        d = find(parse(page), None, id="detail-etape-2")[0]
        items = find(d, "li", data_reserve_etape=True)
        first = items[0]
        shown = visible_text(first)
        self.assertEqual(shown.count("**"), 1)            # only the unclosed marker
        self.assertIn("<b>x</b> & \"q\"", shown)
        self.assertEqual([c.tag for c in first.children if not isinstance(c, str)],
                         ["strong", "strong"])
        self.assertNotIn("<b>", page.replace("<b>x</b>", ""))
        self.assertIn("&lt;b&gt;x&lt;/b&gt;", page)
        self.assertEqual(len(items), 4)                   # page intact


class TestBezierArcsET_T54(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.pages = {"nominal": etat.build(NOMINAL), "real": etat.build(REPO)}

    def arcs(self, svg):
        out = []
        for a in find(svg, None, data_de=True):
            paths = find(a, "path")
            self.assertEqual(len(paths), 1)
            self.assertEqual(find(a, "line"), [])
            out.append((int(a.attrs["data-de"]), int(a.attrs["data-vers"]), paths[0]))
        return out

    def test_curves_leave_and_arrive_horizontally_on_the_node_edges(self):
        for name, page in self.pages.items():
            svg = graph_svg(page)
            boxes = node_boxes(svg)
            for s, t, p in self.arcs(svg):
                nums, _ = path_points(p.attrs["d"])
                x0, y0, x1, y1, x2, y2, x3, y3 = nums
                self.assertAlmostEqual(x0, boxes[s][2], delta=0.11, msg=(name, s, t))
                self.assertGreaterEqual(y0, boxes[s][1])
                self.assertLessEqual(y0, boxes[s][3])
                self.assertAlmostEqual(y1, y0, delta=0.11)       # horizontal tangent out
                self.assertAlmostEqual(y2, y3, delta=0.11)       # horizontal tangent in
                self.assertAlmostEqual(x3, boxes[t][0], delta=0.11, msg=(name, s, t))
                self.assertGreaterEqual(y3, boxes[t][1])
                self.assertLessEqual(y3, boxes[t][3])
                self.assertGreater(x1, x0)
                self.assertLess(x2, x3)

    def test_arrival_points_are_distinct_even_and_ordered_by_source(self):
        for name, page in self.pages.items():
            svg = graph_svg(page)
            boxes = node_boxes(svg)
            incoming = {}
            for s, t, p in self.arcs(svg):
                incoming.setdefault(t, []).append((s, path_points(p.attrs["d"])[0][7]))
            self.assertTrue(any(len(v) > 1 for v in incoming.values()) or name == "nominal")
            for t, lst in incoming.items():
                lst.sort()
                ys = [y for _, y in lst]
                self.assertEqual(len(set(ys)), len(ys), (name, t))
                self.assertEqual(ys, sorted(ys), (name, t))
                top, bottom = boxes[t][1], boxes[t][3]
                k = len(ys)
                for i, y in enumerate(ys):
                    self.assertAlmostEqual(y, top + (bottom - top) * (i + 1) / (k + 1),
                                           delta=0.11, msg=(name, t, i))

    def test_no_arc_passes_behind_a_node_of_its_source_or_target_column(self):
        for name, page in self.pages.items():
            svg = graph_svg(page)
            boxes = node_boxes(svg)
            for s, t, p in self.arcs(svg):
                _, pts = path_points(p.attrs["d"])
                if boxes[s][2] > boxes[t][0]:
                    continue    # backward arc: not covered by the property
                cols = {boxes[s][0], boxes[t][0]}
                for other, (bx0, by0, bx1, by1) in boxes.items():
                    if bx0 not in cols:
                        continue
                    for x, y in pts:
                        inside = bx0 + 0.5 < x < bx1 - 0.5 and by0 + 0.5 < y < by1 - 0.5
                        self.assertFalse(inside, (name, s, t, other, x, y))

    def test_arcs_crossing_an_intermediate_column_are_listed(self):
        # allowed, but known: the report lists them (real repository)
        svg = graph_svg(self.pages["real"])
        boxes = node_boxes(svg)
        columns = sorted({b[0] for b in boxes.values()})
        crossing = [(s, t) for s, t, _ in self.arcs(svg)
                    if columns.index(boxes[t][0]) - columns.index(boxes[s][0]) > 1]
        self.assertTrue(crossing)


if __name__ == "__main__":
    unittest.main()

