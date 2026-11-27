#!/usr/bin/env python3
"""List the test identifiers (XX-Tnn) of specs/noyau/*.md that no test or scenario cites.

Informational: always exits 0. An identifier counts as cited when it appears in a
`.rs` or `.feature` file under crates/, in a Python test under tests/tools/, or in a
GDScript file under tools/system_map/. A citation does not prove that the test is
as strong as the requirement: it only proves that someone linked the two.
"""

import re
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
ROW = re.compile(r"^\|\s*([A-Z]{2,3}-T\d+[a-z]?)\s*\|")
CITATION = re.compile(r"\b[A-Z]{2,3}-T\d+[a-z]?\b")


def defined_ids(spec_text):
    """Identifiers defined as the first cell of a table row."""
    return {m.group(1) for line in spec_text.splitlines() if (m := ROW.match(line))}


def cited_ids(code_texts):
    """Identifiers cited in the given source texts."""
    found = set()
    for text in code_texts:
        found.update(CITATION.findall(text))
    return found


def sort_key(identifier):
    prefix, rest = identifier.split("-T")
    number = int(re.match(r"\d+", rest).group())
    return (prefix, number, rest)


def report(specs, code_texts):
    """Return (lines, missing_total, defined_total); specs maps a file name to its text."""
    cited = cited_ids(code_texts)
    lines, missing_total, defined_total = [], 0, 0
    for name in sorted(specs):
        defined = defined_ids(specs[name])
        if not defined:
            continue
        missing = sorted(defined - cited, key=sort_key)
        defined_total += len(defined)
        missing_total += len(missing)
        lines.append(f"  {name:36s} {len(defined) - len(missing):3d}/{len(defined):3d}" + (f"  sans test : {' '.join(missing)}" if missing else ""))
    return lines, missing_total, defined_total


def main():
    specs = {p.name: p.read_text(encoding="utf-8") for p in sorted((REPO / "specs/noyau").glob("*.md"))}
    sources = [p for pattern in ("*.rs", "*.feature") for p in (REPO / "crates").rglob(pattern)]
    sources += (REPO / "tests/tools").glob("test_*.py")
    sources += (REPO / "tools/system_map").rglob("*.gd")
    code = [p.read_text(encoding="utf-8", errors="ignore") for p in sources]
    lines, missing, total = report(specs, code)
    print(f"Exigences sans test (information, ne bloque pas) : {missing} sur {total}")
    print("\n".join(lines))
    return 0


if __name__ == "__main__":
    sys.exit(main())
