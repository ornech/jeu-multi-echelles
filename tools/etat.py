#!/usr/bin/env python3
"""Project status tool (specs/outils/etat-du-projet.md).

Reads the four sources, classifies statuses, applies the question rule, builds
the whole page in memory and only then writes docs/etat.html. The first source
error found stops the run: a single error is reported on standard error (file,
line when it exists, cause), the exit code is 1 and no page is written.

Usage: python3 tools/etat.py [--root DIRECTORY]
Standard library only.
"""

import argparse
import html
import re
import sys
from dataclasses import dataclass, field
from pathlib import Path


class EtatError(Exception):
    """A source error: file (relative to the root), line (or None), cause."""

    def __init__(self, file, line, cause):
        self.file = str(file)
        self.line = line
        self.cause = cause
        super().__init__(str(self))

    def __str__(self):
        where = self.file if self.line is None else f"{self.file}:{self.line}"
        return f"{where}: {self.cause}"


# ---------------------------------------------------------------------------
# Reading helpers
# ---------------------------------------------------------------------------

def read_lines(root, rel):
    """Return the lines of root/rel (UTF-8 strict), or raise EtatError."""
    path = Path(root) / rel
    if not path.is_file():
        raise EtatError(rel, None, "fichier absent")
    data = path.read_bytes()
    try:
        text = data.decode("utf-8")
    except UnicodeDecodeError as exc:
        line = data[: exc.start].count(b"\n") + 1
        raise EtatError(rel, line, "fichier non UTF-8") from exc
    return text.split("\n")


SEPARATOR_RE = re.compile(r"^\|[\s:|-]+\|$")


def split_row(line):
    return [cell.strip() for cell in line.strip().strip("|").split("|")]


def read_table(lines, start, rel):
    """Read the first table at or after index `start`.

    Returns (header, rows, header_line); rows are (line_number, cells).
    """
    i = start
    while i < len(lines) and not lines[i].startswith("|"):
        i += 1
    if i >= len(lines):
        raise EtatError(rel, None, "tableau introuvable")
    header = split_row(lines[i])
    header_line = i + 1
    rows = []
    i += 1
    while i < len(lines) and lines[i].startswith("|"):
        if not SEPARATOR_RE.match(lines[i].strip()):
            cells = split_row(lines[i])
            if len(cells) != len(header):
                raise EtatError(
                    rel, i + 1,
                    f"{len(cells)} colonne(s) au lieu de {len(header)}")
            rows.append((i + 1, cells))
        i += 1
    return header, rows, header_line


def find_section(lines, title):
    """Find a `##`-or-deeper heading whose text (without number) is `title`.

    Returns (heading_text, first_body_index, end_index) or None.
    """
    heading = re.compile(r"^(#{2,6})\s+(.*?)\s*$")
    for i, line in enumerate(lines):
        m = heading.match(line)
        if not m:
            continue
        text = m.group(2)
        if re.sub(r"^\d+\.\s+", "", text) != title:
            continue
        level = len(m.group(1))
        end = len(lines)
        for j in range(i + 1, len(lines)):
            n = heading.match(lines[j])
            if n and len(n.group(1)) <= level:
                end = j
                break
        return text, i + 1, end
    return None


# ---------------------------------------------------------------------------
# Status classification (3.2, closed table)
# ---------------------------------------------------------------------------

def classify_decision_status(raw):
    """Return (family, cited_files). Raise ValueError if outside the table."""
    if raw in ("acceptée", "acceptée, provisoire", "proposée", "abandonnée"):
        return raw, []
    for prefix, family in (("acceptée, modifiée par ", "acceptée, modifiée"),
                           ("remplacée par ", "remplacée")):
        if raw.startswith(prefix) and raw[len(prefix):].strip():
            targets = [t.strip() for t in raw[len(prefix):].split(",")]
            if all(targets):
                return family, targets
    raise ValueError(f"statut de décision inconnu : « {raw} »")


RESERVES_RE = re.compile(r"^validé par JF le \d{4}-\d{2}-\d{2}, avec réserves")
VALIDATED_RE = re.compile(r"^validé par JF(?!\w)")


def classify_spec_status(raw):
    """Return the family of a specification status, or raise ValueError."""
    if raw.startswith("brouillon, à valider par JF"):
        return "brouillon"
    if VALIDATED_RE.match(raw):
        if "avec réserves" in raw:
            if RESERVES_RE.match(raw):
                return "validée avec réserves"
            raise ValueError(
                f"statut de spécification mal formé : « {raw} » "
                "(attendu : « validé par JF le AAAA-MM-JJ, avec réserves … »)")
        return "validée"
    raise ValueError(f"statut de spécification inconnu : « {raw} »")


def classify_case_status(raw):
    """Use-case statuses: the specification ones plus « retenu »."""
    if raw.startswith("retenu comme cas de conception"):
        return "retenu"
    try:
        return classify_spec_status(raw)
    except ValueError:
        raise ValueError(f"statut de cas d'usage inconnu : « {raw} »") from None


def classify_source_status(raw):
    if raw in ("a-verifier", "consultee", "verifiee"):
        return raw
    raise ValueError(f"statut de source inconnu : « {raw} »")


# ---------------------------------------------------------------------------
# Source 1: decision index
# ---------------------------------------------------------------------------

DECISIONS_REL = "docs/decisions/README.md"


@dataclass
class Decision:
    file: str
    subject: str
    raw_status: str
    family: str
    line: int


def read_decisions(root):
    lines = read_lines(root, DECISIONS_REL)
    header, rows, header_line = read_table(lines, 0, DECISIONS_REL)
    for name in ("Fichier", "Sujet", "Statut"):
        if name not in header:
            raise EtatError(DECISIONS_REL, header_line,
                            f"colonne « {name} » absente du tableau des décisions")
    ci = {name: header.index(name) for name in ("Fichier", "Sujet", "Statut")}
    decisions = []
    cited = []
    for line_no, cells in rows:
        raw = cells[ci["Statut"]]
        try:
            family, targets = classify_decision_status(raw)
        except ValueError as exc:
            raise EtatError(DECISIONS_REL, line_no, str(exc)) from None
        decisions.append(Decision(cells[ci["Fichier"]], cells[ci["Sujet"]],
                                  raw, family, line_no))
        cited.append((line_no, targets))
    indexed = {d.file for d in decisions}
    for line_no, targets in cited:
        for target in targets:
            if target not in indexed:
                raise EtatError(DECISIONS_REL, line_no,
                                f"« {target} » n'est pas un fichier de l'index")
    return decisions


# ---------------------------------------------------------------------------
# Source 2: specifications and questions (3.4)
# ---------------------------------------------------------------------------

QUESTION_RE = re.compile(r"^- \*\*Q(\d+)(?:\*\*| )")
FORM_B_RE = re.compile(r"^- \*\*Q\d+ — (.+?)\.?\*\*")
FORM_A_RE = re.compile(r"^- \*\*Q\d+\*\*\s*(.*)$")
CLOSING_MARKERS = ("fermée par", "validée par jf")
CLOSING_WINDOW = 150


@dataclass
class Question:
    id: str
    title: str
    closed: bool
    line: int
    section: str
    text: str = ""


def classify_question(text, line=0, section=""):
    """Return a Question for a question line (3.4), or None if it is not one.

    A question is closed if its first 150 characters (the whole list line,
    prefix included) contain a closing marker, compared case-insensitively.
    """
    m = QUESTION_RE.match(text)
    if not m:
        return None
    window = text[:CLOSING_WINDOW].lower()
    closed = any(marker in window for marker in CLOSING_MARKERS)
    b = FORM_B_RE.match(text)
    if b:
        title = b.group(1)
    else:
        a = FORM_A_RE.match(text)
        title = a.group(1) if a else ""
    body = re.sub(r"\*\*", "", text[2:]).strip()
    return Question(f"Q{m.group(1)}", title, closed, line, section, body)


@dataclass
class Spec:
    path: str
    raw_status: str
    family: str
    questions: list
    reserves: list  # (line, text)


def read_questions(lines, rel):
    found = find_section(lines, "Questions ouvertes")
    if found is None:
        return []
    heading, start, end = found
    list_lines = [(i + 1, lines[i]) for i in range(start, end)
                  if lines[i].startswith("- ")]
    questions = []
    for line_no, text in list_lines:
        q = classify_question(text, line_no, heading)
        if q is not None:
            questions.append(q)
    if list_lines and not questions:
        raise EtatError(
            rel, list_lines[0][0],
            "la section « Questions ouvertes » contient des lignes de liste "
            "dont aucune n'est une question (format attendu : « - **Q<n>** … » "
            "ou « - **Q<n> — titre.** … »)")
    return questions


def read_reserves(lines):
    found = find_section(lines, "Réserves à la validation")
    if found is None:
        return None
    _, start, end = found
    return [(i + 1, lines[i][2:]) for i in range(start, end)
            if lines[i].startswith("- ")]


def spec_files(root):
    base = Path(root) / "specs"
    if not base.is_dir():
        return []
    return sorted(
        (p.relative_to(root).as_posix() for p in base.rglob("*.md")
         if not p.name.startswith("_gabarit-")))


def read_spec(root, rel):
    lines = read_lines(root, rel)
    raw_line = lines[2] if len(lines) > 2 else ""
    prefix = "- Statut : "
    if not raw_line.startswith(prefix):
        raise EtatError(rel, 3, "la 3e ligne doit commencer par « - Statut : »")
    raw = raw_line[len(prefix):].strip()
    classify = (classify_case_status if rel.startswith("specs/cas-usage/")
                else classify_spec_status)
    try:
        family = classify(raw)
    except ValueError as exc:
        raise EtatError(rel, 3, str(exc)) from None
    reserves = read_reserves(lines)
    if family == "validée avec réserves" and reserves is None:
        raise EtatError(rel, 3, "statut « avec réserves » mais aucune section "
                                "« Réserves à la validation »")
    return Spec(rel, raw, family, read_questions(lines, rel), reserves or [])


def read_specs(root):
    return [read_spec(root, rel) for rel in spec_files(root)]


# ---------------------------------------------------------------------------
# Source 3: bibliography
# ---------------------------------------------------------------------------

BIB_REL = "docs/sources.bib"


@dataclass
class Source:
    key: str
    raw_status: str
    family: str
    line: int
    title: str = ""


def read_sources(root):
    lines = read_lines(root, BIB_REL)
    sources = []
    current = None  # [key, line_of_entry, status_raw, status_line, title]
    title_re = re.compile(r"^\s*title\s*=\s*\{(.*)\}\s*,?\s*$")
    entry_re = re.compile(r"^@\w+\{([^,\s]+),")
    status_re = re.compile(r"^\s*status\s*=\s*\{([^}]*)\}")

    def close(entry):
        key, entry_line, raw, status_line, title = entry
        if raw is None:
            raise EtatError(BIB_REL, entry_line,
                            f"entrée « {key} » sans champ status")
        try:
            family = classify_source_status(raw)
        except ValueError as exc:
            raise EtatError(BIB_REL, status_line, str(exc)) from None
        sources.append(Source(key, raw, family, status_line, title))

    for i, line in enumerate(lines):
        m = entry_re.match(line)
        if m:
            if current:
                close(current)
            current = [m.group(1), i + 1, None, None, ""]
            continue
        s = status_re.match(line)
        if s and current:
            current[2], current[3] = s.group(1).strip(), i + 1
        tm = title_re.match(line)
        if tm and current:
            current[4] = tm.group(1).strip()
    if current:
        close(current)
    return sources


# ---------------------------------------------------------------------------
# Source 4: roadmap and its current section (3.3)
# ---------------------------------------------------------------------------

ROADMAP_REL = "docs/feuille-de-route.md"
HEADER_RE = re.compile(
    r"Mise à jour : (\d{4}-\d{2}-\d{2}) · Phase en cours : \*\*(\d+)\.")


@dataclass
class Step:
    order: int
    title: str
    file: str  # None when the file column is "-"
    state: str


@dataclass
class Roadmap:
    updated: str
    phase: int
    step_label: str
    steps: list
    phases: list = field(default_factory=list)


def read_roadmap_header(lines):
    if lines and lines[0][:1] in (" ", "\t"):
        raise EtatError(ROADMAP_REL, 1,
                        "la première ligne est indentée : elle serait lue "
                        "comme un bloc de code (supprimer l'indentation)")
    for line in lines:
        m = HEADER_RE.search(line)
        if m:
            return m.group(1), int(m.group(2))
    raise EtatError(ROADMAP_REL, None,
                    "en-tête « Mise à jour : … · Phase en cours : **N. …** » "
                    "introuvable")


def read_current_section(lines, header_phase):
    found = find_section(lines, "Étape en cours")
    if found is None:
        raise EtatError(ROADMAP_REL, None, "section « Étape en cours » absente")
    _, start, end = found
    body = lines[:end]
    phase_line = step_label = None
    for i in range(start, end):
        m = re.match(r"^- Phase : (.*)$", lines[i])
        if m:
            phase_line = (i + 1, m.group(1).strip())
        m = re.match(r"^- Étape : (.*)$", lines[i])
        if m:
            step_label = m.group(1).strip()
    if phase_line is None:
        raise EtatError(ROADMAP_REL, start, "ligne « - Phase : N » absente")
    line_no, value = phase_line
    if not re.fullmatch(r"[0-6]", value):
        raise EtatError(ROADMAP_REL, line_no,
                        f"« Phase » doit être un entier de 0 à 6 : « {value} »")
    if int(value) != header_phase:
        raise EtatError(ROADMAP_REL, line_no,
                        f"« Phase : {value} » diffère de la phase de l'en-tête "
                        f"({header_phase})")
    if step_label is None:
        raise EtatError(ROADMAP_REL, start, "ligne « - Étape : … » absente")
    sub = find_section(body, "De la décision au code")
    if sub is None:
        raise EtatError(ROADMAP_REL, None,
                        "sous-section « De la décision au code » absente")
    _, sub_start, _ = sub
    header, rows, header_line = read_table(body, sub_start, ROADMAP_REL)
    for name in ("Ordre", "Étape", "Fichier", "État"):
        if name not in header:
            raise EtatError(ROADMAP_REL, header_line,
                            f"colonne « {name} » absente du tableau des étapes")
    ci = {name: header.index(name) for name in ("Ordre", "Étape", "Fichier", "État")}
    steps = []
    for line_no, cells in rows:
        order_raw = cells[ci["Ordre"]]
        if not order_raw.isdigit():
            raise EtatError(ROADMAP_REL, line_no,
                            f"« Ordre » doit être un entier : « {order_raw} »")
        steps.append((line_no, Step(int(order_raw), cells[ci["Étape"]],
                                    cells[ci["Fichier"]], cells[ci["État"]])))
    return Roadmap("", header_phase, step_label, steps)


def resolve_steps(root, roadmap, decisions, specs):
    """Apply the reading rules of 3.3; set each step's state."""
    by_decision = {f"docs/decisions/{d.file}": d for d in decisions}
    by_spec = {s.path: s for s in specs}
    resolved = []
    first_line_of = {}
    for line_no, step in roadmap.steps:
        if step.file != "-":
            if step.file in first_line_of:
                raise EtatError(
                    ROADMAP_REL, line_no,
                    f"deux étapes citent le même fichier ({step.file}, déjà "
                    f"ligne {first_line_of[step.file]}) : les citations "
                    "deviendraient ambiguës")
            first_line_of[step.file] = line_no
        if step.file == "-":
            if step.state not in ("à écrire", "à faire"):
                raise EtatError(
                    ROADMAP_REL, line_no,
                    "sans fichier, « État » doit valoir « à écrire » ou "
                    f"« à faire » : « {step.state} »")
            resolved.append(Step(step.order, step.title, None, step.state))
            continue
        if step.state:
            raise EtatError(ROADMAP_REL, line_no,
                            f"« État » renseigné (« {step.state} ») alors que "
                            "« Fichier » est donné : état déduit du statut du fichier")
        if not (Path(root) / step.file).is_file():
            raise EtatError(ROADMAP_REL, line_no,
                            f"fichier cité inexistant : {step.file}")
        if step.file in by_decision:
            state = by_decision[step.file].family
        elif step.file in by_spec:
            state = by_spec[step.file].family
        else:
            raise EtatError(ROADMAP_REL, line_no,
                            f"statut non déductible pour {step.file} (ni "
                            "décision de l'index, ni spécification lue)")
        resolved.append(Step(step.order, step.title, step.file, state))
    resolved.sort(key=lambda s: s.order)
    return resolved


@dataclass
class Phase:
    number: int
    name: str
    objective: str
    deliverables: list
    gate_label: str  # "Porte G1", or "Porte"
    gate_state: str  # "franchie", "non franchie" or "à définir"
    gate_date: str  # date when franchie, else ""
    criteria: list
    line: int = 0


PHASE_HEADING_RE = re.compile(r"^### Phase (\d+) — (.+?)\s*$")
FIELD_RE = re.compile(r"^- \*\*([^*]+)\*\* : (.*)$")
GATE_RE = re.compile(r"^- \*\*(Porte(?: G\d+)?)([^*]*)\*\*(.*)$")
BLOQUE_RE = re.compile(r"Bloqu(?:e|ant) : (.+?)(?:\.(?:\s|$)|$)")


def bloque_of(text):
    """Sentence after « Bloque : » or « Bloquant : », else None."""
    m = BLOQUE_RE.search(text)
    return m.group(1).strip() if m else None


def split_items(text):
    items = [s.strip() for s in text.split(" ; ")]
    items = [s for s in items if s]
    if items:
        items[-1] = items[-1].rstrip(".").rstrip()
    return items


def read_phase(lines, first, end, number, name):
    """Read the body of one `### Phase N` section (lines[first:end])."""
    fields = {}
    gate = None
    criteria = []
    i = first
    while i < end:
        line = lines[i]
        g = GATE_RE.match(line)
        if g:
            gate = g
            i += 1
            while i < end and re.match(r"^\s+- ", lines[i]):
                criteria.append(re.sub(r"^\s+- ", "", lines[i]).replace("**", "").strip())
                i += 1
            continue
        f = FIELD_RE.match(line)
        if f:
            fields[f.group(1)] = f.group(2).strip()
        i += 1
    for needed in ("Objectif", "Livrables"):
        if needed not in fields:
            raise EtatError(ROADMAP_REL, first,
                            f"« {needed} » absent de la phase {number}")
    if gate is None:
        raise EtatError(ROADMAP_REL, first,
                        f"ligne « - **Porte …** » absente de la phase {number}")
    whole = gate.group(2) + " " + gate.group(3)
    inline = re.sub(r"^[\s:]+", "", gate.group(3)).replace("**", "").strip()
    dm = re.search(r"franchie le (\d{4}-\d{2}-\d{2})", whole)
    if dm:
        state, date = "franchie", dm.group(1)
    elif "à définir" in whole:
        state, date = "à définir", ""
    else:
        state, date = "non franchie", ""
    if inline:
        criteria.insert(0, inline)
    return Phase(number, name, fields["Objectif"].replace("**", ""),
                 split_items(fields["Livrables"].replace("**", "")),
                 gate.group(1), state, date, criteria, first)


def read_phases(lines):
    found = find_section(lines, "Phases")
    if found is None:
        raise EtatError(ROADMAP_REL, None, "section « Phases » absente")
    _, start, end = found
    heads = []
    for i in range(start, end):
        m = PHASE_HEADING_RE.match(lines[i])
        if m:
            heads.append((i, int(m.group(1)), m.group(2)))
    phases = {}
    for k, (i, number, name) in enumerate(heads):
        stop = heads[k + 1][0] if k + 1 < len(heads) else end
        if number in phases:
            raise EtatError(ROADMAP_REL, i + 1, f"section « Phase {number} » en double")
        phases[number] = read_phase(lines, i + 1, stop, number, name)
    for n in range(7):
        if n not in phases:
            raise EtatError(ROADMAP_REL, None, f"section « Phase {n} » absente")
    return [phases[n] for n in range(7)]


def read_roadmap(root, decisions, specs):
    lines = read_lines(root, ROADMAP_REL)
    updated, phase = read_roadmap_header(lines)
    roadmap = read_current_section(lines, phase)
    roadmap.updated = updated
    roadmap.phases = read_phases(lines)
    roadmap.steps = resolve_steps(root, roadmap, decisions, specs)
    return roadmap


# ---------------------------------------------------------------------------
# Step graph (ET-R17, 3.5): pure calculations, no HTML, no SVG
# ---------------------------------------------------------------------------

GRAPH_COL_W = 166   # drawing units (viewBox): horizontal pitch of a layer
GRAPH_ROW_H = 94    # vertical pitch of a row inside a layer
RECIPROCAL_LABEL = "citation réciproque"


@dataclass(frozen=True)
class Edge:
    source: int            # order of the cited step (solid) or previous step (dotted)
    target: int            # order of the citing step (solid) or following step
    kind: str              # "solid" (citation) or "dotted" (planned order)
    reciprocal: bool = False
    counts_for_layers: bool = True   # False for a non reciprocal backward arc
    label: str = ""


@dataclass(frozen=True)
class Node:
    order: int
    title: str
    file: str              # None without file
    state: str
    layer: int
    row: int
    x: int
    y: int


@dataclass(frozen=True)
class Graph:
    nodes: list            # by layer, then by table order
    edges: list            # solid arcs then dotted arcs, by (source, target)
    width: int
    height: int


def file_reader(root):
    """Return read_text(path) reading root/path (UTF-8, via read_lines)."""
    return lambda rel: "\n".join(read_lines(root, rel))


def find_citations(steps, read_text):
    """Return the set of (cited, citing) orders; each file is read once.

    A step cites another when the text of its file contains, as an exact
    case-sensitive substring, the path written in the other step's file
    column. A step never cites itself; steps without file are ignored.
    """
    with_file = [s for s in steps if s.file]
    texts = {s.order: read_text(s.file) for s in with_file}
    found = set()
    for citing in with_file:
        for cited in with_file:
            if cited.order != citing.order and cited.file in texts[citing.order]:
                found.add((cited.order, citing.order))
    return found


def compute_graph(steps, read_text):
    """Nodes, edges, layers and coordinates of the step graph (3.5).

    The result does not depend on the order of `steps` nor on the order in
    which files are read: everything is sorted by the "Ordre" column.
    """
    ordered = sorted(steps, key=lambda s: s.order)
    cites = find_citations(steps, read_text)  # reads in the order given
    edges = []
    for cited, citing in sorted(cites):
        if (citing, cited) in cites:           # reciprocal: one arc, low -> high
            if cited < citing:
                edges.append(Edge(cited, citing, "solid", True, True,
                                  RECIPROCAL_LABEL))
        else:
            edges.append(Edge(cited, citing, "solid", False, cited < citing))
    for previous, step in zip(ordered, ordered[1:]):
        if step.file is None:
            edges.append(Edge(previous.order, step.order, "dotted"))
    # Longest path over the retained arcs, which all go from a lower to a
    # higher order: processing by increasing order terminates, even on cycles.
    layer = {}
    for step in ordered:
        incoming = [layer[e.source] for e in edges
                    if e.target == step.order and e.counts_for_layers]
        layer[step.order] = 1 + max(incoming) if incoming else 0
    row = {}
    taken = {}
    for step in ordered:
        row[step.order] = taken.get(layer[step.order], 0)
        taken[layer[step.order]] = row[step.order] + 1
    nodes = sorted(
        (Node(s.order, s.title, s.file, s.state, layer[s.order], row[s.order],
              layer[s.order] * GRAPH_COL_W, row[s.order] * GRAPH_ROW_H)
         for s in ordered),
        key=lambda n: (n.layer, n.row))
    return Graph(nodes, edges,
                 (max(layer.values(), default=-1) + 1) * GRAPH_COL_W,
                 (max(taken.values(), default=0)) * GRAPH_ROW_H)


# ---------------------------------------------------------------------------
# Entry points
# ---------------------------------------------------------------------------

def load_all(root):
    decisions = read_decisions(root)
    specs = read_specs(root)
    sources = read_sources(root)
    roadmap = read_roadmap(root, decisions, specs)
    return decisions, specs, sources, roadmap


# ---------------------------------------------------------------------------
# Page rendering (ET-R1 to ET-R12): pure functions, no clock, no randomness
# ---------------------------------------------------------------------------

OUT_REL = "docs/etat.html"

DECISION_FAMILIES = ("acceptée", "acceptée, provisoire", "acceptée, modifiée",
                     "proposée", "remplacée", "abandonnée")
SPEC_FAMILIES = ("brouillon", "validée avec réserves", "validée")
CASE_FAMILIES = ("retenu", "brouillon", "validée avec réserves", "validée")
SOURCE_FAMILIES = ("a-verifier", "consultee", "verifiee")

# State word -> CSS class. Every state is also written in full words.
STATE_CLASS = {
    "acceptée": "etat-acceptee",
    "acceptée, provisoire": "etat-acceptee-provisoire",
    "acceptée, modifiée": "etat-acceptee-modifiee",
    "proposée": "etat-proposee",
    "remplacée": "etat-remplacee",
    "abandonnée": "etat-abandonnee",
    "brouillon": "etat-brouillon",
    "validée avec réserves": "etat-validee-reserves",
    "validée": "etat-validee",
    "retenu": "etat-retenu",
    "à écrire": "etat-a-ecrire",
    "à faire": "etat-a-faire",
    "a-verifier": "etat-a-verifier",
    "consultee": "etat-consultee",
    "verifiee": "etat-verifiee",
    "en cours": "etat-en-cours",
    "franchie": "etat-franchie",
    "à venir": "etat-a-venir",
    "non franchie": "etat-non-franchie",
    "à définir": "etat-a-definir",
}

# The only script: constant text, no data. Rows are filtered by comparing the
# select value with the data-statut attribute carried by the HTML.
SCRIPT = """(function () {
  function openTarget(id) {
    var el = id ? document.getElementById(id) : null;
    if (el && el.tagName === "DETAILS") { el.open = true; }
  }
  function openFromHash() { openTarget(window.location.hash.slice(1)); }
  window.addEventListener("hashchange", openFromHash);
  openFromHash();
  var pills = document.querySelectorAll("a[data-pastille]");
  for (var j = 0; j < pills.length; j++) {
    pills[j].addEventListener("click", function () {
      openTarget(this.getAttribute("href").slice(1));
    });
  }
  function highlight(step) {
    var arcs = document.querySelectorAll("[data-de]");
    for (var k = 0; k < arcs.length; k++) {
      if (arcs[k].getAttribute("data-de") === step || arcs[k].getAttribute("data-vers") === step) {
        arcs[k].classList.add("arc-actif");
      } else {
        arcs[k].classList.remove("arc-actif");
      }
    }
  }
  var nodes = document.querySelectorAll("a[data-noeud]");
  for (var m = 0; m < nodes.length; m++) {
    nodes[m].addEventListener("click", function () { highlight(this.getAttribute("data-noeud")); });
    nodes[m].addEventListener("focus", function () { highlight(this.getAttribute("data-noeud")); });
  }
  var select = document.getElementById("filtre-statut");
  if (!select) { return; }
  select.addEventListener("change", function () {
    var rows = document.querySelectorAll("tr[data-statut]");
    for (var i = 0; i < rows.length; i++) {
      rows[i].hidden = select.value !== "" && rows[i].getAttribute("data-statut") !== select.value;
    }
  });
})();"""

STYLE = """:root { color-scheme: light dark; --fond: #fbfbfa; --texte: #1d1d1b; --discret: #5c5c57;
  --bord: #cfcfc8; --carte: #ffffff; --ok: #1b6e3c; --attention: #8a5a00; --gris: #5c5c57; --neutre: #3b4a63; }
@media (prefers-color-scheme: dark) {
  :root { --fond: #17181a; --texte: #e8e8e4; --discret: #a2a29a; --bord: #3b3d40;
    --carte: #202225; --ok: #6cc28a; --attention: #e0b45c; --gris: #a2a29a; --neutre: #9db3d6; }
}
body { font: 16px/1.5 system-ui, sans-serif; background: var(--fond); color: var(--texte);
  max-width: 62rem; margin: 0 auto; padding: 1rem; }
h1 { font-size: 1.5rem; margin: 0 0 .25rem; } h2 { font-size: 1.2rem; margin: 2rem 0 .5rem; }
nav a { margin-right: 1rem; } a { color: var(--neutre); }
.discret { color: var(--discret); }
.bandeau { border: 1px solid var(--bord); background: var(--carte); padding: .75rem 1rem; border-radius: 4px; }
table { border-collapse: collapse; width: 100%; background: var(--carte); }
th, td { border: 1px solid var(--bord); padding: .3rem .5rem; text-align: left; vertical-align: top; }
.badge { display: inline-block; padding: 0 .4rem; border: 1px solid currentColor; border-radius: 3px; font-weight: 600; }
.etat-acceptee, .etat-acceptee-provisoire, .etat-acceptee-modifiee, .etat-validee, .etat-verifiee, .etat-franchie { color: var(--ok); }
.etat-validee-reserves, .etat-brouillon, .etat-proposee, .etat-a-verifier, .etat-en-cours, .etat-a-faire { color: var(--attention); }
.etat-remplacee, .etat-abandonnee, .etat-a-venir, .etat-non-franchie { color: var(--gris); }
.etat-retenu, .etat-consultee, .etat-a-ecrire, .etat-a-definir { color: var(--neutre); }
details { border: 1px solid var(--bord); background: var(--carte); border-radius: 4px; margin: .4rem 0; padding: .3rem .7rem; }
summary { cursor: pointer; } li { margin: .3rem 0; }
code { font: .9em ui-monospace, monospace; background: var(--fond); padding: 0 .2rem; border-radius: 3px; }
.pastilles { list-style: none; display: flex; flex-wrap: wrap; gap: .5rem; padding: 0; margin: 0; }
.pastilles li { margin: 0; }
.pastille { display: block; border: 1px solid var(--bord); background: var(--carte); border-radius: 4px;
  padding: .3rem .6rem; text-decoration: none; color: var(--texte); }
.bloque { color: var(--discret); font-style: italic; }
[hidden]{display:none}"""

COUNT_GROUPS = (
    ("decisions", "Décisions", DECISION_FAMILIES),
    ("specifications", "Spécifications", SPEC_FAMILIES),
    ("cas-usage", "Cas d'usage", CASE_FAMILIES),
    ("sources", "Sources", SOURCE_FAMILIES),
)


def esc(value):
    return html.escape(str(value), quote=True)


CODE_RE = re.compile(r"`([^`\n]+)`")


def inline(text):
    """Escape a text read from a file; `x` segments become <code>x</code>.

    This is the only Markdown rendering done: the rest is escaped as is.
    """
    out, pos = [], 0
    for m in CODE_RE.finditer(text):
        out.append(esc(text[pos:m.start()]))
        out.append(f"<code>{esc(m.group(1))}</code>")
        pos = m.end()
    out.append(esc(text[pos:]))
    return "".join(out)


def badge(label, state=None):
    """A state written in words, with a colour class (never colour alone)."""
    cls = STATE_CLASS[state if state is not None else label]
    return f'<span class="badge {cls}">{esc(label)}</span>'


def plural(n, word, plural_word=None):
    return f"{n} {word if n < 2 else (plural_word or word + 's')}"


def phase_state(phase, current):
    """Progress state of a phase, in words: en cours, franchie, à définir,
    non franchie (gate of a past phase not passed) or à venir."""
    if phase.number == current:
        return "en cours"
    if phase.gate_state == "franchie":
        return "franchie"
    if phase.gate_state == "à définir":
        return "à définir"
    return "non franchie" if phase.number < current else "à venir"


def render_pill(phase, current):
    state = phase_state(phase, current)
    return (f'<li><a class="pastille" href="#phase-{phase.number}" data-pastille="{phase.number}">'
            f"<strong>{phase.number}</strong> {esc(phase.name)}\n{badge(state)}</a></li>")


def render_phase(phase, current):
    state = phase_state(phase, current)
    gate = (badge(f"franchie le {phase.gate_date}", "franchie")
            if phase.gate_state == "franchie" else badge(phase.gate_state))
    is_open = " open" if phase.number == current else ""
    parts = [f'<details id="phase-{phase.number}" data-phase="{phase.number}"{is_open}>',
             f"<summary>Phase {phase.number} — {esc(phase.name)} {badge(state)}</summary>",
             f"<p>Objectif : {inline(phase.objective)}</p>",
             "<p>Livrables :</p>\n<ul>\n"
             + "\n".join(f"<li>{inline(d)}</li>" for d in phase.deliverables) + "\n</ul>",
             f"<p>{esc(phase.gate_label)} : {gate}</p>\n<ul>\n"
             + "\n".join(f"<li>{inline(c)}</li>" for c in phase.criteria)
             + ("" if phase.criteria else f"<li>{esc(phase.gate_state)}</li>")
             + "\n</ul>",
             "</details>"]
    return "\n".join(parts)


def render_step(step):
    attrs = f' data-etape="{step.order}"'
    if step.file:
        attrs += f' data-fichier="{esc(step.file)}"'
    where = esc(step.file) if step.file else "aucun fichier"
    return (f"<tr{attrs}>\n<td>{step.order}</td>\n<td>{inline(step.title)}</td>\n"
            f'<td class="discret">{where}</td>\n<td>{badge(step.state)}</td>\n</tr>')


def counter_rows(group, label, families, counts, total):
    rows = []
    for fam in families:
        rows.append(f'<tr><td>{label} : {badge(fam)}</td>\n'
                    f'<td data-compteur data-groupe="{group}" data-famille="{esc(fam)}">'
                    f'{counts.get(fam, 0)}</td></tr>')
    rows.append(f'<tr><th>{label} : total</th>\n'
                f'<th data-compteur data-groupe="{group}" data-famille="total">{total}</th></tr>')
    return "\n".join(rows)


def render_decision(d):
    return (f'<tr data-statut="{esc(d.family)}">\n<td>{esc(d.file)}</td>\n'
            f"<td>{inline(d.subject)}</td>\n"
            f"<td>{badge(d.raw_status, d.family)}</td>\n</tr>")


def without_bloque(text):
    return BLOQUE_RE.sub("", text, count=1).strip()


def bloque_label(text):
    b = bloque_of(text)
    return f"Bloque : {b}" if b else "blocage non précisé"


def render_spec_block(spec):
    open_q = [q for q in spec.questions if not q.closed]
    summary = (f"{esc(spec.path)} — {plural(len(open_q), 'question ouverte')}, "
               f"{plural(len(spec.reserves), 'réserve')}")
    parts = [f'<details data-spec="{esc(spec.path)}">\n<summary>{summary}</summary>']
    if open_q:
        parts.append("<h4>Questions ouvertes</h4>\n<ul>")
        for q in open_q:
            parts.append(f'<li data-question="{esc(q.id)}"><strong>{esc(q.id)}</strong> '
                         f"{inline(without_bloque(q.text))} "
                         f'<span class="bloque">{inline(bloque_label(q.text))}</span> '
                         f'<span class="discret">(ligne {q.line})</span></li>')
        parts.append("</ul>")
    if spec.reserves:
        parts.append("<h4>Réserves à la validation</h4>\n<ul>")
        for line, text in spec.reserves:
            parts.append(f"<li data-reserve>{inline(without_bloque(text))} "
                         f'<span class="bloque">{inline(bloque_label(text))}</span> '
                         f'<span class="discret">(ligne {line})</span></li>')
        parts.append("</ul>")
    parts.append("</details>")
    return "\n".join(parts)


# --- overview (3.5) ---------------------------------------------------------------

# Closed list of the colours used by the overview drawings (Q23): no red.
PALETTE = {
    "vert": "#1b6e3c", "orange-clair": "#fde8c8", "gris-clair": "#e4e4e0",
    "blanc": "#ffffff", "encre": "#1d1d1b", "trait": "#5c5c57",
}

# group -> (legend label, fill, text colour, stroke, dashed)
STEP_GROUPS = {
    "specifiee": ("spécifiée", "vert", "blanc", "vert", False),
    "reserves": ("validée avec réserves", "vert", "blanc", "vert", False),
    "brouillon": ("brouillon ou proposée", "orange-clair", "encre", "trait", True),
    "a-ecrire": ("à écrire", "gris-clair", "encre", "trait", True),
    "a-faire": ("à faire", "blanc", "encre", "trait", False),
    "ecartee": ("remplacée ou abandonnée", "gris-clair", "encre", "trait", False),
}
STATE_GROUP = {
    "acceptée": "specifiee", "acceptée, provisoire": "specifiee",
    "acceptée, modifiée": "specifiee", "validée": "specifiee", "retenu": "specifiee",
    "validée avec réserves": "reserves",
    "brouillon": "brouillon", "proposée": "brouillon",
    "à écrire": "a-ecrire", "à faire": "a-faire",
    "remplacée": "ecartee", "abandonnée": "ecartee",
}

SEG_W, SEG_H, SEG_GAP = 60, 52, 4
DASH = "5 3"

# Drawing of the step graph (3b). Presentation choices, validated by JF:
# the text is 14 units high in a viewBox that is 1,148 units wide for the real
# repository (7 layers), so it is 14 * 1000 / 1148 = 12.2 px at 1,000 px width.
GRAPH_FONT = 14
NODE_W, NODE_H = 136, 78
GRAPH_MARGIN = 8
NODE_LINE_CHARS = 17     # characters per line inside a node
NODE_LINE_H = 17


def wrap_label(text, width, max_lines):
    """Wrap `text` on at most `max_lines` lines of `width` characters; "…" if cut."""
    words = []
    for word in text.split():
        while len(word) > width:
            words.append(word[:width])
            word = word[width:]
        words.append(word)
    lines, current = [], ""
    for word in words:
        if current and len(current) + 1 + len(word) > width:
            lines.append(current)
            current = word
        else:
            current = f"{current} {word}" if current else word
    if current:
        lines.append(current)
    if len(lines) > max_lines:
        lines = lines[:max_lines]
        last = lines[-1]
        lines[-1] = (last[:width - 1] if len(last) >= width else last) + "…"
    return lines


def graph_view_box(graph):
    """(width, height) of the viewBox of the graph drawing."""
    layers = max((n.layer for n in graph.nodes), default=0)
    rows = max((n.row for n in graph.nodes), default=0)
    return (layers * GRAPH_COL_W + NODE_W + 2 * GRAPH_MARGIN,
            rows * GRAPH_ROW_H + NODE_H + 2 * GRAPH_MARGIN)


def overview_style():
    rules = [
        ".menu-ancres a { margin-right: 1rem; }",
        ".vue-bandeau { list-style: none; display: flex; flex-wrap: wrap; gap: .5rem; padding: 0; margin: 0; }",
        ".vue-bandeau li { margin: 0; }",
        ".phase-case { display: block; border: 1px solid var(--bord); background: var(--carte);"
        " border-radius: 4px; padding: .3rem .6rem; text-decoration: none; color: var(--texte); }",
        ".phase-courante { border: 4px solid var(--texte); padding: calc(.3rem - 3px) calc(.6rem - 3px); }",
        ".vue-barre svg { display: block; width: 100%; height: auto; max-height: 5rem; }",
        ".legende { list-style: none; display: flex; flex-wrap: wrap; gap: .3rem 1rem; padding: 0; margin: .4rem 0; }",
        ".legende li { margin: 0; }",
        ".echantillon { display: inline-block; min-width: 1.4rem; height: .9rem; vertical-align: middle;"
        " margin-right: .3rem; border: 2px solid; font-size: .7rem; line-height: .9rem; padding: 0 .25rem;"
        " color: " + PALETTE["blanc"] + "; }",
        ".vue-graphe { overflow-x: auto; }",
        ".vue-graphe svg { display: block; width: 100%; min-width: 1000px; height: auto; }",
        ".noeud { cursor: pointer; }",
        ".noeud:focus rect, .noeud:hover rect { stroke-width: 4; }",
        ".noeud:focus { outline: none; }",
        ".arc-actif line { stroke: " + PALETTE["encre"] + "; stroke-width: 3.5; }",
        ".detail-etape { border-top: 1px solid var(--bord); padding: .2rem 0; }",
        ".detail-etape p { margin: .25rem 0; }",
    ]
    for key, (_, fill, _, stroke, dashed) in STEP_GROUPS.items():
        rules.append(f".echantillon.g-{key} {{ background: {PALETTE[fill]}; border-color: {PALETTE[stroke]};"
                     f" border-style: {'dashed' if dashed else 'solid'}; }}")
    return "\n".join(rules)


def render_menu():
    return ('<p id="menu-ancres" class="menu-ancres">\n'
            '<a href="#vue-ensemble">Vue d\'ensemble</a>\n'
            '<a href="#vue-phases">Phases</a>\n'
            '<a href="#vue-progression">Progression</a>\n'
            '<a href="#vue-dependances">Dépendances</a>\n'
            '<a href="#detail">Détail</a>\n'
            '</p>')


def render_banner(roadmap):
    cases = []
    for ph in roadmap.phases:
        state = phase_state(ph, roadmap.phase)
        cls = "phase-case phase-courante" if ph.number == roadmap.phase else "phase-case"
        mark = "<br>phase en cours" if ph.number == roadmap.phase else ""
        cases.append(f'<li><a class="{cls}" href="#phase-{ph.number}" data-pastille="{ph.number}">'
                     f"<strong>{ph.number}</strong> {esc(ph.name)}{mark}\n{badge(state)}</a></li>")
    return ('<div id="vue-phases">\n<h3>Phases</h3>\n<ol class="vue-bandeau">\n'
            + "\n".join(cases) + "\n</ol>\n</div>")


def progress_sentence(steps):
    """Q24 summary sentence; every step falls in exactly one group."""
    n = {k: 0 for k in STEP_GROUPS}
    for st in steps:
        n[STATE_GROUP[st.state]] += 1
    specified = n["specifiee"] + n["reserves"]
    out = (f"{plural(specified, 'étape spécifiée', 'étapes spécifiées')} "
           f"(dont {n['reserves']} avec réserves), {n['brouillon']} en brouillon, "
           f"{n['a-ecrire'] + n['a-faire']} à venir")
    if n["ecartee"]:
        out += f", {n['ecartee']} remplacées ou abandonnées"
    return f"{out} sur {len(steps)}"


def gate_sentence(current):
    label = current.gate_label if current else "Porte"
    name = label[len("Porte"):].strip() if label.startswith("Porte") else label
    gate = f"La porte {esc(name)}" if name else "La porte"
    return (f"{gate} n'a pas de pourcentage : ses critères ne se vérifient "
            "qu'après l'écriture du code.")


def render_progress(roadmap, current):
    steps = roadmap.steps
    sentence = progress_sentence(steps)
    head = '<div id="vue-progression" class="vue-barre">\n<h3>Progression de la phase en cours</h3>'
    tail = f"<p>{sentence}</p>\n<p>{gate_sentence(current)}</p>\n</div>"
    if not steps:
        return f"{head}\n{tail}"
    segs, used = [], []
    for i, st in enumerate(steps):
        group = STATE_GROUP[st.state]
        if group not in used:
            used.append(group)
        _, fill, ink, stroke, dashed = STEP_GROUPS[group]
        x = i * (SEG_W + SEG_GAP) + 2
        dash = f' stroke-dasharray="{DASH}"' if dashed else ""
        extra = ""
        if group == "reserves":
            extra = (f'<text x="{x + SEG_W // 2}" y="{SEG_H - 8}" text-anchor="middle" font-size="10" '
                     f'fill="{PALETTE[ink]}">réserves</text>')
        segs.append(
            f'<g data-segment="{st.order}" class="g-{group}">'
            f"<title>Étape {st.order} : {inline(st.title)} — {esc(st.state)}</title>"
            f'<rect x="{x}" y="4" width="{SEG_W}" height="{SEG_H}" rx="4" fill="{PALETTE[fill]}" '
            f'stroke="{PALETTE[stroke]}" stroke-width="2"{dash}/>'
            f'<text x="{x + SEG_W // 2}" y="{SEG_H // 2 + 2}" text-anchor="middle" font-size="16" '
            f'font-weight="700" fill="{PALETTE[ink]}">{st.order}</text>{extra}</g>')
    width = len(steps) * (SEG_W + SEG_GAP) + 2
    height = SEG_H + 8
    svg = (f'<svg id="svg-progression" role="img" viewBox="0 0 {width} {height}" '
           'aria-labelledby="progression-titre progression-desc">\n'
           '<title id="progression-titre">Progression de la phase en cours</title>\n'
           f'<desc id="progression-desc">Barre de {len(steps)} segments, un par étape du tableau '
           "« De la décision au code », dans l'ordre. Le détail de chaque étape est dans son "
           "infobulle ; la légende donne les états.</desc>\n"
           f'<rect x="0" y="0" width="{width}" height="{height}" fill="{PALETTE["blanc"]}"/>\n'
           + "\n".join(segs) + "\n</svg>")
    legend = "\n".join(
        f'<li><span class="echantillon g-{g}">{"réserves" if g == "reserves" else ""}</span>'
        f"{esc(STEP_GROUPS[g][0])}</li>"
        for g in STEP_GROUPS if g in used)
    return f'{head}\n{svg}\n<ul class="legende">\n{legend}\n</ul>\n{tail}'


def node_center(node):
    return (node.x + GRAPH_MARGIN + NODE_W / 2, node.y + GRAPH_MARGIN + NODE_H / 2)


def arc_endpoints(source, target):
    """Segment between two node borders, along the line joining the centres."""
    (x1, y1), (x2, y2) = node_center(source), node_center(target)
    dx, dy = x2 - x1, y2 - y1
    hw, hh = NODE_W / 2, NODE_H / 2
    t = min(hw / abs(dx) if dx else float("inf"), hh / abs(dy) if dy else float("inf"))
    t = min(t, 0.45)
    return (x1 + dx * t, y1 + dy * t, x2 - dx * t, y2 - dy * t)


def plain_title(title):
    return esc(title.replace("`", ""))


def render_node(node):
    group = STATE_GROUP[node.state]
    _, fill, ink, stroke, dashed = STEP_GROUPS[group]
    dash = f' stroke-dasharray="{DASH}"' if dashed else ""
    x, y = node.x + GRAPH_MARGIN, node.y + GRAPH_MARGIN
    lines = (wrap_label(f"{node.order}. {node.title.replace(chr(96), '')}", NODE_LINE_CHARS, 2)
             + wrap_label(node.state, NODE_LINE_CHARS, 2))
    texts = "".join(
        f'<text x="{x + NODE_W // 2}" y="{y + 18 + i * NODE_LINE_H}" text-anchor="middle" '
        f'font-size="{GRAPH_FONT}" fill="{PALETTE[ink]}"'
        f'{"" if i < len(lines) - len(wrap_label(node.state, NODE_LINE_CHARS, 2)) else " font-style=" + chr(34) + "italic" + chr(34)}'
        f">{esc(line)}</text>"
        for i, line in enumerate(lines))
    return (f'<a href="#detail-etape-{node.order}" data-noeud="{node.order}" class="noeud g-{group}">'
            f"<title>Étape {node.order} : {plain_title(node.title)} — {esc(node.state)}</title>"
            f'<rect x="{x}" y="{y}" width="{NODE_W}" height="{NODE_H}" rx="6" '
            f'fill="{PALETTE[fill]}" stroke="{PALETTE[stroke]}" stroke-width="2"{dash}/>'
            f"{texts}</a>")


def render_arc(edge, by_order):
    x1, y1, x2, y2 = arc_endpoints(by_order[edge.source], by_order[edge.target])
    if edge.kind == "dotted":
        title = f"Ordre prévu : étape {edge.source}, puis étape {edge.target}"
    else:
        title = f"Étape {edge.target} cite le fichier de l'étape {edge.source}"
        if edge.reciprocal:
            title += f" — {RECIPROCAL_LABEL}"
    dash = f' stroke-dasharray="{DASH}"' if edge.kind == "dotted" else ""
    return (f'<g class="arc" data-de="{edge.source}" data-vers="{edge.target}">'
            f"<title>{esc(title)}</title>"
            f'<line x1="{x1:.1f}" y1="{y1:.1f}" x2="{x2:.1f}" y2="{y2:.1f}" '
            f'stroke="{PALETTE["trait"]}" stroke-width="2"{dash} marker-end="url(#fleche)"/></g>')


def render_step_detail(step, spec):
    """Detail of one step: state, file, open reserves and open questions."""
    where = f"<code>{esc(step.file)}</code>" if step.file else "aucun fichier"
    parts = [f'<section class="detail-etape" id="detail-etape-{step.order}">',
             f"<p><strong>Étape {step.order} : {inline(step.title)}</strong></p>",
             f"<p>État : {esc(step.state)}. Fichier : {where}.</p>"]
    open_q = [q for q in spec.questions if not q.closed] if spec else []
    reserves = spec.reserves if spec else []
    if reserves:
        parts.append("<h4>Réserves à la validation</h4>\n<ul>")
        parts += [f'<li data-reserve-etape="{step.order}">{inline(without_bloque(text))}</li>'
                  for _, text in reserves]
        parts.append("</ul>")
    if open_q:
        parts.append("<h4>Questions ouvertes</h4>\n<ul>")
        parts += [f'<li data-question-etape="{esc(q.id)}"><strong>{esc(q.id)}</strong> '
                  f"{inline(without_bloque(q.text))}</li>" for q in open_q]
        parts.append("</ul>")
    if not reserves and not open_q:
        parts.append("<p>aucune réserve ouverte</p>")
    parts.append("</section>")
    return "\n".join(parts)


def render_dependencies(graph, steps, specs):
    by_order = {n.order: n for n in graph.nodes}
    by_path = {s.path: s for s in specs}
    head = '<div id="vue-dependances" class="vue-graphe">\n<h3>Dépendances entre étapes</h3>'
    sentence = "<p>Les arcs sont des citations entre fichiers, pas des dépendances prouvées.</p>"
    details = "\n".join(render_step_detail(st, by_path.get(st.file))
                        for st in sorted(steps, key=lambda s: s.order))
    tail = f"{sentence}\n<h3>Détail des étapes</h3>\n{details}\n</div>"
    if not graph.nodes:
        return f"{head}\n{tail}"
    width, height = graph_view_box(graph)
    arcs = "\n".join(render_arc(e, by_order) for e in graph.edges)
    nodes = "\n".join(render_node(n) for n in graph.nodes)
    svg = (f'<svg id="svg-dependances" role="img" viewBox="0 0 {width} {height}" '
           'aria-labelledby="dependances-titre dependances-desc">\n'
           '<title id="dependances-titre">Dépendances entre étapes</title>\n'
           f'<desc id="dependances-desc">Graphe de {len(graph.nodes)} étapes rangées en colonnes. '
           "Un arc plein va du fichier cité vers le fichier qui le cite ; un arc en pointillés "
           "relie une étape à la suivante quand celle-ci n'a pas de fichier. Chaque étape mène "
           "à son détail, listé sous le graphe.</desc>\n"
           '<defs><marker id="fleche" viewBox="0 0 10 10" refX="10" refY="5" markerWidth="8" '
           'markerHeight="8" markerUnits="userSpaceOnUse" orient="auto">'
           f'<path d="M0,0 L10,5 L0,10 z" fill="{PALETTE["trait"]}"/></marker></defs>\n'
           f'<rect x="0" y="0" width="{width}" height="{height}" fill="{PALETTE["blanc"]}"/>\n'
           f"{arcs}\n{nodes}\n</svg>")
    return f"{head}\n{svg}\n{tail}"


def render_page(decisions, specs, sources, roadmap, graph=None):
    def tally(items, key):
        counts = {}
        for it in items:
            counts[key(it)] = counts.get(key(it), 0) + 1
        return counts

    plain = [s for s in specs if not s.path.startswith("specs/cas-usage/")]
    cases = [s for s in specs if s.path.startswith("specs/cas-usage/")]
    groups = {
        "decisions": decisions, "specifications": plain,
        "cas-usage": cases, "sources": sources,
    }
    count_rows = "\n".join(
        counter_rows(g, label, fams, tally(groups[g], lambda o: o.family), len(groups[g]))
        for g, label, fams in COUNT_GROUPS)
    families_present = [f for f in DECISION_FAMILIES if any(d.family == f for d in decisions)]
    options = '<option value="">Tous les statuts</option>\n' + "\n".join(
        f'<option value="{esc(f)}">{esc(f)}</option>' for f in families_present)
    listed = [s for s in specs if [q for q in s.questions if not q.closed] or s.reserves]
    n_open = sum(len([q for q in s.questions if not q.closed]) for s in specs)
    n_res = sum(len(s.reserves) for s in specs)
    current = next((ph for ph in roadmap.phases if ph.number == roadmap.phase), None)
    current_name = esc(current.name) if current else ""
    if graph is None:
        graph = compute_graph(roadmap.steps, lambda path: "")
    detail = f"""<nav>
<a href="#phases">Phases</a>
<a href="#etapes">De la décision au code</a>
<a href="#compteurs">Compteurs</a>
<a href="#detail-phases">Détail des phases</a>
<a href="#decisions">Décisions</a>
<a href="#questions">Questions et réserves</a>
<a href="#sources">Sources</a>
</nav>
<div class="bandeau">
<p>Phase en cours : <strong>{roadmap.phase}. {current_name}</strong></p>
<p>Étape en cours : {inline(roadmap.step_label)}</p>
</div>
<h2 id="phases">Phases</h2>
<ol class="pastilles">
{chr(10).join(render_pill(ph, roadmap.phase) for ph in roadmap.phases)}
</ol>
<h2 id="etapes">De la décision au code</h2>
<table>
<thead><tr><th>Ordre</th><th>Étape</th><th>Fichier</th><th>État</th></tr></thead>
<tbody>
{chr(10).join(render_step(s) for s in roadmap.steps)}
</tbody>
</table>
<h2 id="compteurs">Compteurs</h2>
<table>
<thead><tr><th>Famille</th><th>Nombre</th></tr></thead>
<tbody>
{count_rows}
</tbody>
</table>
<h2 id="detail-phases">Détail des phases</h2>
{chr(10).join(render_phase(ph, roadmap.phase) for ph in roadmap.phases)}
<h2 id="decisions">Décisions</h2>
<p><label for="filtre-statut">Filtrer par statut : </label>
<select id="filtre-statut">
{options}
</select></p>
<table>
<thead><tr><th>Fichier</th><th>Sujet</th><th>Statut</th></tr></thead>
<tbody>
{chr(10).join(render_decision(d) for d in decisions)}
</tbody>
</table>
<h2 id="questions">Questions ouvertes et réserves</h2>
<p>{plural(n_open, 'question ouverte')} et {plural(n_res, 'réserve')}, groupées par spécification.</p>
{chr(10).join(render_spec_block(s) for s in listed)}
<h2 id="sources">Sources</h2>
<table>
<thead><tr><th>Clé</th><th>Titre</th><th>Statut</th></tr></thead>
<tbody>
{chr(10).join(f'<tr><td>{esc(s.key)}</td>{chr(10)}<td>{inline(s.title)}</td>{chr(10)}<td>{badge(s.family)}</td></tr>' for s in sources)}
</tbody>
</table>
<script>{SCRIPT}</script>"""
    body = f"""<h1>État du projet</h1>
<p class="discret">Mise à jour de la feuille de route : {esc(roadmap.updated)}</p>
{render_menu()}
<h2 id="vue-ensemble">Vue d'ensemble</h2>
{render_banner(roadmap)}
{render_progress(roadmap, current)}
{render_dependencies(graph, roadmap.steps, specs)}
<h2 id="detail">Détail</h2>
{detail}"""
    return f"""<!DOCTYPE html>
<html lang="fr">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>État du projet</title>
<style>
{STYLE}
{overview_style()}
</style>
</head>
<body>
{body}
</body>
</html>
"""


def build(root):
    """Read every source (raising EtatError) and return the whole page."""
    decisions, specs, sources, roadmap = load_all(root)
    graph = compute_graph(roadmap.steps, file_reader(root))
    return render_page(decisions, specs, sources, roadmap, graph)


def main(argv=None):
    parser = argparse.ArgumentParser(
        prog="etat.py", description="État du projet : écrit docs/etat.html.")
    parser.add_argument("--root", default=None,
                        help="racine du dépôt (défaut : parent de tools/)")
    args = parser.parse_args(argv)
    root = Path(args.root) if args.root else Path(__file__).resolve().parent.parent
    try:
        page = build(root)  # the file is written only after the full build
    except EtatError as exc:
        print(f"ERREUR : {exc}", file=sys.stderr)
        return 1
    (root / OUT_REL).write_text(page, encoding="utf-8", newline="\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
