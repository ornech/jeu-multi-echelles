#!/usr/bin/env python3
"""Guard: no file of the index cites a file that exists but is not tracked.

A commit made while such a file stays untracked breaks a fresh clone (case of 2026-12-03: a fact
schema, a specification and a whole crate cited but never added). Plan of 2026-12-03,
docs/feuille-de-route.md, step 6.

Three kinds of citation are checked, from every text file of the index:
- a repository path written in the text (`specs/noyau/x.md`, `../../schemas/facts/y.json`);
- a Cargo path dependency (`path = "../crate"`): its `Cargo.toml` must be tracked;
- a Rust module declaration (`mod name;`): its file must be tracked.

Ignored files (.gitignore) are not untracked files here. Argument: repository root (default: this
repository). Exit code 1 when a citation is found, with one line per citation.
"""

import re
import subprocess
import sys
from pathlib import Path, PurePosixPath

TEXT_SUFFIXES = {
    ".md", ".rs", ".toml", ".feature", ".json", ".sh", ".py", ".gd", ".mcd", ".tsv", ".txt",
    ".yml", ".yaml", ".sql", ".cfg", ".tscn", ".godot",
}
PATH_TOKEN = re.compile(r"[A-Za-z0-9_.\-/]+")
CARGO_PATH = re.compile(r'path\s*=\s*"([^"]+)"')
RUST_MOD = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+([a-z_][a-z0-9_]*)\s*;", re.MULTILINE)


def git_lines(root, *args):
    out = subprocess.run(
        ["git", *args], cwd=root, capture_output=True, text=True, check=True
    ).stdout
    return [line for line in out.split("\n") if line]


def normalize(token, base):
    """Repository path of `token`, read from the directory `base`, or None if it leaves the root."""
    while token.startswith("./"):
        token = token[2:]
    if token.startswith("../"):
        parts = list(PurePosixPath(base).parts)
        for part in PurePosixPath(token).parts:
            if part == "..":
                if not parts:
                    return None
                parts.pop()
            else:
                parts.append(part)
        return "/".join(parts)
    return token.rstrip("/")


def bases(source):
    """The directory of `source` and each of its parents: a relative path may be read from the
    file (`include_str!`) or from its crate (`CARGO_MANIFEST_DIR`)."""
    parent = PurePosixPath(source).parent
    found = []
    while str(parent) != ".":
        found.append(str(parent))
        parent = parent.parent
    return found + [""]


def module_candidates(source, name):
    """Files a `mod name;` of `source` may designate, whether `source` is a crate root (lib.rs,
    main.rs, a file of tests/) or not."""
    path = PurePosixPath(source)
    found = []
    for directory in (path.parent, path.parent / path.stem):
        found += [str(directory / f"{name}.rs"), str(directory / name / "mod.rs")]
    return found


def citations(root):
    tracked = git_lines(root, "ls-files", "--cached")
    untracked = set(git_lines(root, "ls-files", "--others", "--exclude-standard"))
    if not untracked:
        return []
    untracked_dirs = set()
    for path in untracked:
        parent = PurePosixPath(path).parent
        while str(parent) != ".":
            untracked_dirs.add(str(parent))
            parent = parent.parent
    tracked_set = set(tracked)
    found = []
    for source in tracked:
        file = Path(root) / source
        if PurePosixPath(source).suffix not in TEXT_SUFFIXES or not file.is_file():
            continue
        try:
            text = file.read_text(encoding="utf-8")
        except UnicodeDecodeError:
            continue
        base = str(PurePosixPath(source).parent)
        cited = set()
        for token in PATH_TOKEN.findall(text):
            if "/" not in token:
                continue
            for candidate in {normalize(token, b) for b in bases(source)}:
                if candidate and candidate in untracked:
                    cited.add(candidate)
        if source.endswith("Cargo.toml"):
            for dependency in CARGO_PATH.findall(text):
                directory = normalize(dependency, base) or ""
                manifest = f"{directory}/Cargo.toml"
                if manifest not in tracked_set and (
                    manifest in untracked or directory in untracked_dirs
                ):
                    cited.add(manifest)
        if source.endswith(".rs"):
            for name in RUST_MOD.findall(text):
                for candidate in module_candidates(source, name):
                    if candidate in untracked:
                        cited.add(candidate)
        found.extend((source, target) for target in sorted(cited))
    return found


def main(argv):
    root = argv[1] if len(argv) > 1 else str(Path(__file__).resolve().parent.parent)
    found = citations(root)
    for source, target in found:
        print(f"ECHEC fichiers suivis : {source} cite {target}, qui n'est pas suivi par git")
    if found:
        return 1
    print("Garde fichiers suivis : aucun fichier de l'index ne cite un fichier non suivi OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
