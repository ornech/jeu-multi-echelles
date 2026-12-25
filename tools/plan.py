#!/usr/bin/env python3
"""Draw a deck plan in ASCII and see what the engine builds of it; draw every class in HTML.

Specification: specs/noyau/outil-plans.md. The tool never judges a plan: the loader of the
`world` crate does, through its `plans` executable (OP-I1).

    python3 tools/plan.py montrer <class>
    python3 tools/plan.py essayer <class> <file> [--ecrire]   (an ASCII grid, or a .json plan)
    python3 tools/plan.py html [<output>]
"""

from __future__ import annotations

import argparse
import html
import json
import shutil
import string
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EMPTY = ". "
LETTERS = string.ascii_uppercase
# The four neighbours of a cell, by the side they lie on.
NEIGHBOURS = {"up": (0, -1), "down": (0, 1), "left": (-1, 0), "right": (1, 0)}


class FormatError(Exception):
    """A grid or a legend that does not follow section 2: its line and column (1-based)."""

    def __init__(self, line: int, column: int, message: str):
        super().__init__(f"ligne {line}, colonne {column} : {message}")
        self.line = line
        self.column = column


class Refusal(Exception):
    """The loader refused the world, or the plan cannot be drawn."""


def sheet_path(root: Path, vessel_class: str) -> Path:
    return root / "data" / "catalogue" / "vaisseaux" / f"{vessel_class}.json"


# ---------------------------------------------------------------- ASCII to plan

EXIT = "*"


def parse(text: str) -> dict:
    """The plan of the class sheet (`pieces`, `portes`, `portes_exterieures`) a drawing gives."""
    grid: list[tuple[int, str]] = []
    legend: list[tuple[int, str]] = []
    for number, line in enumerate(text.splitlines(), start=1):
        if line.lstrip().startswith("#"):
            continue
        if not line.strip():
            if grid:
                legend.append((number, ""))
            continue
        (legend if legend else grid).append((number, line.rstrip()))
    if not grid:
        raise FormatError(1, 1, "aucune grille")
    rooms: dict[tuple[int, int], str] = {}
    marks: dict[tuple[int, int], str] = {}
    places: dict[tuple[int, int], tuple[int, int]] = {}
    for y, (number, line) in enumerate(grid):
        for x, char in enumerate(line):
            if char in EMPTY:
                continue
            places[(x, y)] = (number, x + 1)
            if char in LETTERS:
                rooms[(x, y)] = char
            elif char == EXIT or char.upper() in LETTERS:
                marks[(x, y)] = char
            else:
                raise FormatError(number, x + 1, f"signe inconnu « {char} »")
    names = _legend(legend)
    boxes: dict[str, list[int]] = {}
    for letter in sorted(set(rooms.values()) | {key for key, name in names.items() if name[3]}):
        mine = sorted((c for c, l in rooms.items() if l == letter), key=lambda c: (c[1], c[0]))
        if letter not in names:
            raise FormatError(*places[mine[0]], f"lettre « {letter} » absente de la légende")
        if names[letter][3]:
            boxes[letter] = names[letter][3]
        else:
            xs = [c[0] for c in mine]
            ys = [c[1] for c in mine]
            boxes[letter] = [min(xs), min(ys), max(xs) + 1, max(ys) + 1]
    owner: dict[tuple[int, int], str] = {}
    for letter, (x0, y0, x1, y1) in boxes.items():
        for y in range(y0, y1):
            for x in range(x0, x1):
                if rooms.get((x, y)) != letter and (x, y) not in marks or (x, y) in owner:
                    raise FormatError(grid[min(y, len(grid) - 1)][0], x + 1,
                                      f"la pièce « {letter} » n'est pas un rectangle")
                owner[(x, y)] = letter
    for cell in marks:
        if cell not in owner:
            raise FormatError(*places[cell], "porte hors de toute pièce")
    pieces = []
    for letter, (x0, y0, x1, y1) in boxes.items():
        ident, genre, category, rect, private = names[letter]
        piece = {"id": ident, "genre": genre, "rect": [x0, y0, x1 - x0, y1 - y0]}
        if category:
            piece["categorie"] = category
        if private:
            piece["private_to_captain"] = True
        pieces.append(piece)
    ident_of = {letter: names[letter][0] for letter in names}
    walls: dict[tuple, set[int]] = {}
    for cell, mark in sorted(marks.items(), key=lambda item: (item[0][1], item[0][0])):
        side = opening(cell, mark, owner) or (corner(cell, marks, owner) if mark == EXIT else None)
        if side is None:
            what = "l'extérieur" if mark == EXIT else f"la pièce « {mark.upper()} »"
            raise FormatError(*places[cell], f"porte : aucun côté unique vers {what}")
        axis, line, along = _wall(*cell, side)
        walls.setdefault((owner[cell], mark, axis, line), set()).add(along)
    doors = []
    exits = []
    for (letter, mark, axis, line), positions in walls.items():
        for start, length in _runs(positions):
            rect = _rect(axis, line, start, length)
            if mark == EXIT and names[letter][3] is not None and axis == "h" and line == boxes[letter][3]:
                rect[1] -= 1
            if mark == EXIT:
                exits.append({"piece": ident_of[letter], "rect": rect})
            else:
                doors.append({"entre": [ident_of[letter], ident_of[mark.upper()]], "rect": rect})
    plan = {"pieces": pieces, "portes": doors}
    if exits:
        plan["portes_exterieures"] = exits
    return plan


def opening(cell: tuple[int, int], mark: str, owner: dict) -> str | None:
    """The single side through which a door cell leads where its mark says: the piece of its
    letter, or, for `*`, out of any piece. None if no side or several do."""
    here = owner.get(cell)
    sides = []
    for side, (dx, dy) in NEIGHBOURS.items():
        near = owner.get((cell[0] + dx, cell[1] + dy))
        if (mark == EXIT and near is None) or (mark != EXIT and near == mark.upper() != here):
            sides.append(side)
    return sides[0] if len(sides) == 1 else None


def corner(cell: tuple[int, int], marks: dict, owner: dict) -> str | None:
    """The side of an outer door cell in a corner of its piece, open on two sides: that of the
    cells of the same door beside it. None if they do not tell it."""
    beside = set()
    for dx, dy in NEIGHBOURS.values():
        near = (cell[0] + dx, cell[1] + dy)
        if marks.get(near) == EXIT and owner.get(near) == owner[cell]:
            side = opening(near, EXIT, owner)
            if side:
                beside.add(side)
    return beside.pop() if len(beside) == 1 else None


def _legend(lines: list[tuple[int, str]]) -> dict[str, tuple]:
    names: dict[str, tuple] = {}
    for number, line in lines:
        if not line.strip():
            continue
        words = line.split()
        if len(words) < 3 or len(words[0]) != 1 or words[0] not in LETTERS:
            raise FormatError(number, 1, "légende attendue : lettre id genre [catégorie]")
        if words[0] in names:
            raise FormatError(number, 1, f"lettre « {words[0]} » déjà dans la légende")
        extras = words[3:]
        rect = next((part for part in extras if part.startswith("@")), None)
        private = "private" in extras
        category = next((part for part in extras if not part.startswith("@") and part != "private"), None)
        if len(extras) != int(rect is not None) + int(private) + int(category is not None):
            raise FormatError(number, 1, "légende invalide")
        bounds = None
        if rect:
            try:
                x, y, w, h = (int(value) for value in rect[1:].split(","))
                if min(x, y) < 0 or min(w, h) <= 0:
                    raise ValueError
                bounds = [x, y, x + w, y + h]
            except ValueError:
                raise FormatError(number, 1, "rectangle invalide") from None
        names[words[0]] = (words[1], words[2], category, bounds, private)
    return names


def _wall(x: int, y: int, side: str) -> tuple[str, int, int]:
    """The wall a door cell opens through: axis (h or v), line in metres, position along it."""
    if side == "up":
        return "h", y, x
    if side == "down":
        return "h", y + 1, x
    if side == "left":
        return "v", x, y
    return "v", x + 1, y


def _runs(positions: set[int]) -> list[tuple[int, int]]:
    runs: list[list[int]] = []
    for at in sorted(positions):
        if runs and at == runs[-1][0] + runs[-1][1]:
            runs[-1][1] += 1
        else:
            runs.append([at, 1])
    return [(start, length) for start, length in runs]


def _rect(axis: str, line: int, start: int, length: int) -> list[int]:
    return [start, line, length, 1] if axis == "h" else [line, start, 1, length]


# ---------------------------------------------------------------- plan to ASCII


def draw(plan: dict) -> str:
    """The drawing of a plan of the class sheet: grid, blank line, legend (section 2)."""
    pieces = plan["pieces"]
    if len(pieces) > len(LETTERS):
        raise Refusal(f"trop de pièces : {len(pieces)} pour {len(LETTERS)} lettres")
    letters: dict[str, str] = {}
    for piece in pieces:
        free = [c for c in piece["id"].upper() + LETTERS if c in LETTERS and c not in letters.values()]
        letters[piece["id"]] = free[0]
    rect_of = {piece["id"]: piece["rect"] for piece in pieces}
    ends = list(rect_of.values())
    width = max(r[0] + r[2] for r in ends)
    height = max(r[1] + r[3] for r in ends)
    grid = [["." for _ in range(width)] for _ in range(height)]
    for ident, (x, y, w, h) in rect_of.items():
        for yy in range(y, y + h):
            for xx in range(x, x + w):
                grid[yy][xx] = letters[ident]
    for door in plan.get("portes", []):
        a, b = door["entre"]
        vertical = _across(rect_of, door["entre"])
        for here, there in ((a, b), (b, a)):
            cells = _cells(rect_of[here], vertical, *door["rect"])
            if all(grid[y][x] == letters[here] for x, y in cells):
                for x, y in cells:
                    grid[y][x] = letters[there].lower()
                break
        else:
            raise Refusal(f"porte {a} / {b} {door['rect']} : cases déjà prises par d'autres portes")
    for door in plan.get("portes_exterieures", []):
        piece = door["piece"]
        x, y, w, h = door["rect"]
        r = rect_of[piece]
        vertical = _outward(r, door["rect"])
        cells = _cells(r, vertical, x, y, w, h)
        if not all(grid[cy][cx] == letters[piece] for cx, cy in cells):
            raise Refusal(f"porte extérieure {piece} {door['rect']} : cases déjà prises")
        for cx, cy in cells:
            grid[cy][cx] = EXIT
    lines = ["".join(row).rstrip(".") or "." for row in grid]
    lines.append("")
    for piece in pieces:
        words = [letters[piece["id"]], piece["id"], piece["genre"]]
        if piece.get("categorie"):
            words.append(piece["categorie"])
        if piece.get("private_to_captain"):
            words.append("private")
        words.append("@" + ",".join(map(str, piece["rect"])))
        lines.append(" ".join(words))
    text = "\n".join(lines) + "\n"
    if normalised(parse(text)) != normalised(plan):
        raise Refusal("le dessin relu ne redonne pas le plan")
    return text


def normalised(plan: dict) -> tuple:
    """A plan whatever the order of its pieces, of its doors and of the two ends of a door, and
    whatever the thickness of a door, which the drawing does not carry."""
    rect_of = {p["id"]: p["rect"] for p in plan["pieces"]}
    pieces = sorted((p["id"], p["genre"], tuple(p["rect"]), p.get("categorie"), p.get("private_to_captain", False)) for p in plan["pieces"])
    doors = sorted((tuple(sorted(d["entre"])), _thin(d["rect"], _across(rect_of, d["entre"])))
                   for d in plan.get("portes", []))
    exits = sorted((d["piece"], _thin(d["rect"], _outward(rect_of[d["piece"]], d["rect"])))
                   for d in plan.get("portes_exterieures", []))
    return (pieces, doors, exits)


def _unordered(plan: dict) -> tuple:
    """A plan whatever the order of its pieces, of its doors and of the two ends of a door."""
    pieces = sorted((p["id"], p["genre"], tuple(p["rect"]), p.get("categorie") or None, p.get("private_to_captain", False))
                    for p in plan.get("pieces", []))
    doors = sorted((tuple(sorted(d["entre"])), tuple(d["rect"])) for d in plan.get("portes", []))
    exits = sorted((d["piece"], tuple(d["rect"])) for d in plan.get("portes_exterieures", []))
    return (pieces, doors, exits)


def _across(rect_of: dict, between: list[str]) -> bool:
    """True if the two pieces of a door stand side by side along x: the wall is vertical."""
    a, b = rect_of[between[0]], rect_of[between[1]]
    return a[0] + a[2] == b[0] or b[0] + b[2] == a[0]


def _outward(room: list[int], rect: list[int]) -> bool:
    """True if an exterior door opens through a vertical wall of its piece."""
    x, y, w, h = rect
    if w > 1:
        return False
    if h > 1:
        return True
    return x in (room[0], room[0] + room[2] - 1)


def _thin(rect: list[int], vertical: bool) -> tuple:
    x, y, w, h = rect
    return (x, y, 1, h) if vertical else (x, y, w, 1)


def _cells(room: list[int], vertical: bool, x: int, y: int, w: int, h: int) -> list[tuple[int, int]]:
    """The cells of `room` along the wall of a door rectangle."""
    if vertical:
        column = x - 1 if room[0] + room[2] == x else x
        return [(column, yy) for yy in range(y, y + h)]
    row = y - 1 if room[1] + room[3] == y else y
    return [(xx, row) for xx in range(x, x + w)]


# ---------------------------------------------------------------- the engine


def from_fact(plan: dict) -> dict:
    """A plan of a class fact (`pieces`, `doors`, `exterior_doors`) in the form of the sheet."""
    pieces = []
    for piece in plan["pieces"]:
        entry = {"id": piece["piece"], "genre": piece["kind"], "rect": piece["rect"]}
        if piece.get("category"):
            entry["categorie"] = piece["category"]
        if piece.get("private_to_captain"):
            entry["private_to_captain"] = True
        pieces.append(entry)
    sheet = {"pieces": pieces, "portes": [{"entre": d["between"], "rect": d["rect"]} for d in plan["doors"]]}
    if plan.get("exterior_doors"):
        sheet["portes_exterieures"] = [{"piece": d["piece"], "rect": d["rect"]} for d in plan["exterior_doors"]]
    return sheet


def engine(root: Path, catalogue: Path | None = None) -> dict:
    """The plan of each class as the loader builds it, with the frame: `{class: (hull, plan)}`."""
    command = ["cargo", "run", "-q", "-p", "world", "--bin", "plans", "--", str(root)]
    if catalogue is not None:
        command += ["--catalogue", str(catalogue)]
    done = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, check=False)
    if done.returncode != 0:
        raise Refusal(done.stderr.strip() or "le moteur n'a rien rendu")
    return {name: (plan["hull"], from_fact(plan)) for name, plan in json.loads(done.stdout).items()}


def try_plan(root: Path, vessel_class: str, plan: dict) -> dict:
    """The plan the engine builds when `plan` replaces the plan of the class, in a copy."""
    if not sheet_path(root, vessel_class).is_file():
        raise Refusal(f"classe inconnue : {vessel_class}")
    with tempfile.TemporaryDirectory() as scratch:
        catalogue = Path(scratch) / "catalogue"
        shutil.copytree(root / "data" / "catalogue", catalogue)
        copy = catalogue / "vaisseaux" / f"{vessel_class}.json"
        copy.write_text(with_plan(copy.read_text(encoding="utf-8"), plan), encoding="utf-8")
        return engine(root, catalogue)[vessel_class][1]


def with_plan(text: str, plan: dict) -> str:
    """The sheet `text` with its `plan` field replaced, the rest of the file untouched; the text
    itself if `plan` is the plan of the sheet in another order (AC-I6)."""
    key = text.index('"plan"')
    start = text.index("{", key)
    current, end = json.JSONDecoder().raw_decode(text, start)
    if _unordered(current) == _unordered(plan):
        return text

    def rows(items: list) -> str:
        return ",\n".join(f"      {json.dumps(item, ensure_ascii=False, separators=(', ', ': '))}"
                          for item in items)

    parts = [f'    "pieces": [\n{rows(plan["pieces"])}\n    ]', f'    "portes": [\n{rows(plan["portes"])}\n    ]']
    if plan.get("portes_exterieures"):
        parts.append(f'    "portes_exterieures": [\n{rows(plan["portes_exterieures"])}\n    ]')
    return text[:start] + "{\n" + ",\n".join(parts) + "\n  }" + text[end:]


# ---------------------------------------------------------------- HTML

COLOURS = {
    "bridge": "#5b8fd9", "mess": "#e0a050", "quarters": "#c98a6b", "corridor": "#8f99a3",
    "system_room": "#6aa88a", "module_bay": "#a68fd0",
}


def page(plans: dict) -> str:
    """Render each class at scale and include its editable ASCII representation."""
    sections = []
    for name, (hull, plan) in sorted(plans.items()):
        scale = max(4, min(28, 1100 // max(hull[0], 1)))
        svg = [f'<svg viewBox="-1 -1 {hull[0] + 2} {hull[1] + 2}" width="{(hull[0] + 2) * scale}" '
               f'height="{(hull[1] + 2) * scale}" role="img" aria-label="{html.escape(name)}">',
               f'<rect class="frame" x="0" y="0" width="{hull[0]}" height="{hull[1]}"/>']
        for piece in plan["pieces"]:
            x, y, w, h = piece["rect"]
            label = piece["id"] + (f" ({piece['categorie']})" if piece.get("categorie") else "")
            colour = COLOURS.get(piece["genre"], "#999999")
            svg.append(f'<g><title>{html.escape(label)} — {html.escape(piece["genre"])}</title>'
                       f'<rect class="piece" x="{x}" y="{y}" width="{w}" height="{h}" fill="{colour}"/>')
            size = min(w / max(len(piece["id"]), 1) * 1.6, h * 0.45, 1.2)
            svg.append(f'<text x="{x + w / 2}" y="{y + h / 2}" font-size="{size:.2f}">'
                       f'{html.escape(piece["id"])}</text></g>')
        rect_of = {piece["id"]: piece["rect"] for piece in plan["pieces"]}
        for door in plan["portes"]:
            svg.append(_door_line(door["rect"], _across(rect_of, door["entre"]), "door"))
        for door in plan.get("portes_exterieures", []):
            svg.append(_door_line(door["rect"], _outward(rect_of[door["piece"]], door["rect"]), "exit"))
        svg.append("</svg>")
        genres = sorted({piece["genre"] for piece in plan["pieces"]})
        try:
            ascii_block = f'<pre><code>{html.escape(draw(plan))}</code></pre>'
        except Refusal as error:
            ascii_block = f'<p>Représentation ASCII indisponible. {html.escape(str(error))}</p>'
        sections.append(
            f'<section><h2>{html.escape(name)}</h2><p>{hull[0]} × {hull[1]} m · '
            f'{len(plan["pieces"])} pièces · {len(plan["portes"])} portes · '
            f'{len(plan.get("portes_exterieures", []))} porte(s) extérieure(s)</p>'
            + "".join(svg)
            + '<ul class="legend">' + "".join(
                f'<li><span style="background:{COLOURS.get(g, "#999999")}"></span>{html.escape(g)}</li>'
                for g in genres) + '</ul><details><summary>Code ASCII du plan</summary>'
            + ascii_block + '</details></section>')
    style = """
body{font:14px/1.4 system-ui,sans-serif;margin:24px;background:#f4f5f7;color:#1d2228}
@media (prefers-color-scheme:dark){body{background:#15181c;color:#e4e7ea}.frame{stroke:#55606b}}
h1{font-size:20px}h2{font-size:16px;margin:28px 0 4px}p{margin:0 0 8px;color:#6b7580}
svg{display:block;max-width:100%;height:auto}
.frame{fill:none;stroke:#9aa4ae;stroke-width:.08;stroke-dasharray:.4 .3}
.piece{stroke:#1d2228;stroke-width:.12}
text{fill:#10141a;text-anchor:middle;dominant-baseline:central;pointer-events:none}
.door{stroke:#f4f5f7;stroke-width:.35}.exit{stroke:#f0b429;stroke-width:.5}
.legend{list-style:none;padding:0;display:flex;gap:14px;flex-wrap:wrap}
.legend span{display:inline-block;width:12px;height:12px;margin-right:5px;vertical-align:-1px;border:1px solid #1d2228}
summary{cursor:pointer}
pre{overflow-x:auto;padding:12px;border:1px solid #9aa4ae}
"""
    return ("<!doctype html>\n<html lang=\"fr\"><head><meta charset=\"utf-8\">"
            "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">"
            f"<title>Plans des classes</title><style>{style}</style></head><body>"
            "<h1>Plans des classes, tels que le moteur les construit</h1>"
            "<p>Une case = 1 m. x vers l'arrière, y vers tribord. Portes en clair, "
            "portes extérieures en ambre ; le cadre pointillé est celui de la classe.</p>"
            + "".join(sections) + "</body></html>\n")


def _door_line(rect: list[int], vertical: bool, kind: str) -> str:
    x, y, w, h = rect
    if vertical:
        return f'<line class="{kind}" x1="{x}" y1="{y}" x2="{x}" y2="{y + h}"/>'
    return f'<line class="{kind}" x1="{x}" y1="{y}" x2="{x + w}" y2="{y}"/>'


# ---------------------------------------------------------------- commands


def main(argv: list[str] | None = None, root: Path = ROOT) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    show = commands.add_parser("montrer", help="le plan d'une classe, en ASCII")
    show.add_argument("classe")
    attempt = commands.add_parser("essayer", help="ce que le moteur construit d'un dessin ASCII ou d'un plan .json")
    attempt.add_argument("classe")
    attempt.add_argument("fichier", type=Path)
    attempt.add_argument("--ecrire", action="store_true", help="remplacer le plan de la fiche si accepté")
    out = commands.add_parser("html", help="la page HTML des plans de toutes les classes")
    out.add_argument("sortie", nargs="?", type=Path, help="destination (défaut : tools/plans/plans.html)")
    args = parser.parse_args(argv)
    try:
        if args.command == "montrer":
            plans = engine(root)
            if args.classe not in plans:
                raise Refusal(f"classe inconnue : {args.classe}")
            print(draw(plans[args.classe][1]), end="")
        elif args.command == "essayer":
            text = args.fichier.read_text(encoding="utf-8")
            plan = json.loads(text) if args.fichier.suffix == ".json" else parse(text)
            built = try_plan(root, args.classe, plan)
            print(draw(built), end="")
            exits = len(built.get("portes_exterieures", []))
            print(f"\naccepté par le moteur : {len(built['pieces'])} pièces, "
                  f"{len(built['portes'])} portes, {exits} porte(s) extérieure(s)")
            if args.ecrire:
                path = sheet_path(root, args.classe)
                path.write_text(with_plan(path.read_text(encoding="utf-8"), plan), encoding="utf-8")
                print(f"écrit : {path}")
        else:
            output = args.sortie
            if output is None:
                output = root / "tools" / "plans" / "plans.html"
                output.parent.mkdir(parents=True, exist_ok=True)
            output.write_text(page(engine(root)), encoding="utf-8")
            print(f"écrit : {output}")
    except (FormatError, Refusal) as error:
        print(f"refus : {error}" if isinstance(error, FormatError) else str(error), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
