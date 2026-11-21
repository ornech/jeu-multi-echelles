#!/usr/bin/env python3
"""Project status tool (specs/outils/etat-du-projet.md).

Step 1: reads the four sources, classifies statuses, applies the question rule
and reads the current section of the roadmap. It reports every format error on
standard error and writes nothing. Building the page is a later step.

Usage: python3 tools/etat.py [--root DIRECTORY]
Standard library only.
"""

import argparse
import re
import sys
from dataclasses import dataclass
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
    return Question(f"Q{m.group(1)}", title, closed, line, section)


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


def read_sources(root):
    lines = read_lines(root, BIB_REL)
    sources = []
    current = None  # (key, line_of_entry, status_raw, status_line)
    entry_re = re.compile(r"^@\w+\{([^,\s]+),")
    status_re = re.compile(r"^\s*status\s*=\s*\{([^}]*)\}")

    def close(entry):
        key, entry_line, raw, status_line = entry
        if raw is None:
            raise EtatError(BIB_REL, entry_line,
                            f"entrée « {key} » sans champ status")
        try:
            family = classify_source_status(raw)
        except ValueError as exc:
            raise EtatError(BIB_REL, status_line, str(exc)) from None
        sources.append(Source(key, raw, family, status_line))

    for i, line in enumerate(lines):
        m = entry_re.match(line)
        if m:
            if current:
                close(current)
            current = (m.group(1), i + 1, None, None)
            continue
        s = status_re.match(line)
        if s and current:
            current = (current[0], current[1], s.group(1).strip(), i + 1)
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
    for line_no, step in roadmap.steps:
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


def read_roadmap(root, decisions, specs):
    lines = read_lines(root, ROADMAP_REL)
    updated, phase = read_roadmap_header(lines)
    roadmap = read_current_section(lines, phase)
    roadmap.updated = updated
    roadmap.steps = resolve_steps(root, roadmap, decisions, specs)
    return roadmap


# ---------------------------------------------------------------------------
# Entry points
# ---------------------------------------------------------------------------

def load_all(root):
    decisions = read_decisions(root)
    specs = read_specs(root)
    sources = read_sources(root)
    roadmap = read_roadmap(root, decisions, specs)
    return decisions, specs, sources, roadmap


def build(root):
    """Step 1: read everything (raising EtatError); the page is not built yet."""
    load_all(root)
    return ""


def main(argv=None):
    parser = argparse.ArgumentParser(
        prog="etat.py", description="État du projet (lecture seule à l'étape 1).")
    parser.add_argument("--root", default=None,
                        help="racine du dépôt (défaut : parent de tools/)")
    args = parser.parse_args(argv)
    root = Path(args.root) if args.root else Path(__file__).resolve().parent.parent
    try:
        build(root)
    except EtatError as exc:
        print(f"ERREUR : {exc}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
