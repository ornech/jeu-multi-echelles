"""Tests of the overview section of tools/etat.py (ET-T39 and following).

Run: python3 -m unittest discover -s tests/tools -v
Each test carries its ET-Txx identifier (specs/outils/etat-du-projet.md, 5).
"""

import re
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent.parent
sys.path.insert(0, str(REPO / "tools"))

import etat  # noqa: E402
from test_etat import find, parse  # noqa: E402

NOMINAL = HERE / "exemples" / "nominal"
# Page body as built by the tool before the overview existed, without the
# header (title and date line); generated before any change to tools/etat.py.
BODY_BEFORE = HERE / "exemples" / "corps-avant-vue-ensemble.html"

GATE_SENTENCE = ("La porte G1 n'a pas de pourcentage : ses critères ne se "
                 "vérifient qu'après l'écriture du code.")


def page_body(page):
    return page.split("<body>\n", 1)[1].rsplit("\n</body>", 1)[0]


def visible_text(node):
    """Text of a DOM node without <title>, <desc>, <script> and <style> content."""
    out = []
    for c in node.children:
        if isinstance(c, str):
            out.append(c)
        elif c.tag not in ("script", "style", "title", "desc"):
            out.append(visible_text(c))
    return " ".join("".join(out).split())


class TestStructure(unittest.TestCase):
    def test_ET_T39_overview_then_detail_unchanged(self):
        body = page_body(etat.build(NOMINAL))
        h2 = re.findall(r'<h2 id="(vue-ensemble|detail)">([^<]*)</h2>', body)
        self.assertEqual(
            h2, [("vue-ensemble", "Vue d'ensemble"), ("detail", "Détail")])
        self.assertTrue(body.startswith("<h1>"))  # header stays on top
        marker = '<h2 id="detail">Détail</h2>\n'
        fragment = body.split(marker, 1)[1]
        reference = BODY_BEFORE.read_text(encoding="utf-8")
        # the script grew in step 3b (highlight); it is verified by ET-T24 and
        # ET-T25, so it is stripped from both sides of the comparison
        strip = re.compile(r"<script>.*?</script>", re.S)
        fragment = strip.sub("<script></script>", fragment)
        reference = strip.sub("<script></script>", reference)
        self.assertEqual(fragment.encode("utf-8"), reference.encode("utf-8"))


class OverviewCase(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.page = etat.build(NOMINAL)
        cls.dom = parse(cls.page)

    def one(self, ident):
        found = find(self.dom, id=ident)
        self.assertEqual(len(found), 1, ident)
        return found[0]

    def overview_text(self):
        """Visible text between the two level-2 headings (excluded)."""
        siblings = self.one("vue-ensemble").parent.children
        start = siblings.index(self.one("vue-ensemble"))
        stop = siblings.index(self.one("detail"))
        parts = [c if isinstance(c, str) else visible_text(c)
                 for c in siblings[start + 1:stop]]
        return " ".join(" ".join(parts).split())


class TestBanner(OverviewCase):
    STATES = ["franchie", "en cours", "à venir", "à venir", "à venir", "à venir",
              "à définir"]

    def test_ET_T40_seven_cases_with_state_in_words(self):
        cases = find(self.one("vue-phases"), "a")
        self.assertEqual(len(cases), 7)
        for n, (case, state) in enumerate(zip(cases, self.STATES)):
            self.assertEqual(case.attrs.get("href"), f"#phase-{n}")
            self.assertIn(state, visible_text(case), n)
            self.assertEqual("phase-courante" in case.classes(), n == 1, n)
        self.assertIn("phase en cours", visible_text(cases[1]))
        for n in range(7):  # every target exists in the Detail
            self.assertEqual(len(find(self.dom, "details", id=f"phase-{n}")), 1, n)


class TestProgress(OverviewCase):
    SENTENCE = ("2 étapes spécifiées (dont 1 avec réserves), 2 en brouillon, "
                "2 à venir sur 6")
    STEP_STATES = ["acceptée", "validée", "brouillon", "proposée", "à écrire", "à faire"]

    def test_ET_T41_one_segment_per_row_in_order(self):
        bar = self.one("vue-progression")
        segments = find(bar, None, data_segment=True)
        self.assertEqual([s.attrs["data-segment"] for s in segments],
                         ["1", "2", "3", "4", "5", "6"])
        for seg, state in zip(segments, self.STEP_STATES):
            titles = [n for n in seg.iter() if n.tag == "title"]
            self.assertEqual(len(titles), 1)
            label = titles[0].text()
            self.assertIn(seg.attrs["data-segment"], label)
            self.assertIn(state, label)
        text = visible_text(bar)
        self.assertIn(self.SENTENCE, text)
        counts = [int(x) for x in re.findall(r"(\d+) étapes spécifiées", text)
                  + re.findall(r"(\d+) en brouillon", text)
                  + re.findall(r"(\d+) à venir sur", text)]
        self.assertEqual(len(counts), 3)
        self.assertEqual(sum(counts), len(segments))

    ROWS = [(1, "Décision acceptée", "acceptée"),
            (2, "Spécification validée", "validée avec réserves"),
            (3, "Spécification brouillon", "brouillon"),
            (4, "Décision proposée", "proposée"),
            (5, "Spécification à écrire", "à écrire"),
            (6, "Travail à faire", "à faire")]

    def test_ET_T41_title_is_exact_and_number_matches_order(self):
        segments = find(self.one("vue-progression"), None, data_segment=True)
        self.assertEqual(len(segments), len(self.ROWS))
        for seg, (order, title, state) in zip(segments, self.ROWS):
            label = [n for n in seg.iter() if n.tag == "title"][0].text()
            self.assertEqual(label, f"Étape {order} : {title} — {state}")
            texts = [n.text().strip() for n in seg.iter()
                     if n.tag == "text" and n.text().strip().isdigit()]
            self.assertEqual(texts, [str(order)])

    def test_ET_T41_summary_sentence_with_replaced_and_abandoned(self):
        def mk(*states):
            return [etat.Step(i + 1, f"t{i}", None, st) for i, st in enumerate(states)]
        steps = mk("acceptée", "validée avec réserves", "brouillon", "proposée",
                   "à écrire", "à faire", "remplacée", "abandonnée", "abandonnée")
        text = etat.progress_sentence(steps)
        self.assertEqual(
            text, "2 étapes spécifiées (dont 1 avec réserves), 2 en brouillon, "
                  "2 à venir, 3 remplacées ou abandonnées sur 9")
        counts = [int(x) for x in re.findall(r"(\d+) (?:étapes? spécifiées?|en brouillon|à venir|remplacées)", text)]
        self.assertEqual(sum(counts), len(steps))
        self.assertNotIn("remplacées", etat.progress_sentence(mk("acceptée", "à faire")))

    def test_legend_reserves_swatch_carries_the_word(self):
        items = find(self.one("vue-progression"), "li")
        reserves = [li for li in items if "validée avec réserves" in visible_text(li)]
        self.assertEqual(len(reserves), 1)
        swatch = find(reserves[0], "span")[0]
        self.assertIn("echantillon", swatch.classes())
        self.assertIn("réserves", swatch.text())
        plain = [li for li in items if visible_text(li).endswith("spécifiée")]
        self.assertEqual(len(plain), 1)
        self.assertNotIn("réserves", visible_text(plain[0]))

    def test_legend_swatch_css_does_not_fix_a_width(self):
        style = re.search(r"<style>(.*?)</style>", self.page, re.S).group(1)
        rules = re.findall(r"(\.echantillon[^{]*)\{([^}]*)\}", style)
        self.assertTrue(rules)
        for selector, body in rules:
            # a fixed width cuts the word "réserves"; min-width lets the box grow
            self.assertIsNone(re.search(r"(?<![-\w])width\s*:", body), selector)
            self.assertIsNone(re.search(r"(?<![\w])max-width\s*:", body), selector)
            self.assertIsNone(re.search(r"overflow\s*:\s*hidden", body), selector)

    def test_ET_T42_no_percentage_and_gate_sentence(self):
        text = self.overview_text()
        self.assertTrue(text)
        self.assertIsNone(re.search(r"\d\s*%", text))
        self.assertIn(GATE_SENTENCE, text)


class TestPageWide(OverviewCase):
    def test_ET_T49_unique_ids_and_svg_titles(self):
        ids = [n.attrs["id"] for n in self.dom.iter() if "id" in n.attrs]
        self.assertEqual(len(ids), len(set(ids)),
                         sorted(i for i in set(ids) if ids.count(i) > 1))
        svgs = find(self.dom, "svg")
        self.assertTrue(svgs)
        for svg in svgs:
            kids = [c for c in svg.children if not isinstance(c, str)]
            self.assertEqual([k.tag for k in kids[:2]], ["title", "desc"])
            self.assertTrue(kids[0].text() and kids[1].text())
            self.assertEqual(svg.attrs.get("aria-labelledby", "").split(),
                             [kids[0].attrs.get("id"), kids[1].attrs.get("id")])

    def test_ET_T59_blocks_have_id_and_menu_link(self):
        menu = find(self.dom, None, id="menu-ancres")
        self.assertEqual(len(menu), 1)
        links = {a.attrs["href"] for a in find(menu[0], "a")}
        for ident in ("vue-ensemble", "vue-phases", "vue-progression",
                      "vue-dependances", "detail"):
            self.one(ident)
            self.assertIn(f"#{ident}", links, ident)
        ids = {n.attrs["id"] for n in self.dom.iter() if "id" in n.attrs}
        for a in find(self.dom, "a", href=True):
            href = a.attrs["href"]
            if href.startswith("#"):
                self.assertIn(href[1:], ids, href)

    def test_ET_T09_T18_T24_T25_on_new_page(self):
        scripts = find(self.dom, "script")
        self.assertEqual(len(scripts), 1)
        self.assertNotIn("src", scripts[0].attrs)
        self.assertEqual(scripts[0].raw_text(), etat.SCRIPT)
        for n in self.dom.iter():
            for attr in n.attrs:
                self.assertFalse(attr.startswith("on"), (n.tag, attr))
            if n.tag == "a":
                self.assertIn("href", n.attrs)
            if "tabindex" in n.attrs:
                self.assertLessEqual(int(n.attrs["tabindex"]), 0)
        self.assertNotIn("http://", self.page)
        self.assertNotIn("https://", self.page)


if __name__ == "__main__":
    unittest.main()
