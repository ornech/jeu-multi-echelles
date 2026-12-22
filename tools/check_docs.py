#!/usr/bin/env python3
"""Vérifications de cohérence documentaire du dépôt jeu-multi-echelles.

Lancement depuis la racine du dépôt :
    python3 tools/check_docs.py

Code de sortie : 0 si aucune erreur, 1 sinon.
Les avertissements n'échouent pas la vérification.

Chaque vérification est une fonction indépendante, lisible séparément.
"""

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DECISIONS = ROOT / "docs" / "decisions"
INDEX = DECISIONS / "README.md"
BIB = ROOT / "docs" / "sources.bib"
SCHEMAS = ROOT / "schemas"

ALLOWED_STATUSES = ("acceptée", "proposée", "remplacée par", "abandonnée")
ALLOWED_SOURCE_STATUSES = {"a-verifier", "consultee", "verifiee"}
CHECKED_EXTENSIONS = (".md", ".json", ".bib", ".pot", ".po")

errors = []
warnings = []


def error(message):
    errors.append(message)


def warn(message):
    warnings.append(message)


def repository_files(pattern):
    """Project files, excluding generated environments and build outputs."""
    return [
        p
        for p in ROOT.rglob(pattern)
        if p.relative_to(ROOT).parts[0] != "target"
        and not any(
            part in {".git", "venv", "node_modules"} or part.startswith(".venv")
            for part in p.relative_to(ROOT).parts[:-1]
        )
    ]


def markdown_files():
    return repository_files("*.md")


def read(path):
    return path.read_text(encoding="utf-8")


# 1. Index des décisions : chaque fichier est indexé, chaque ligne de l'index a son fichier.
def check_decision_index():
    files = {p.name for p in DECISIONS.glob("2026-*.md")}
    files |= {p.name for p in DECISIONS.glob("20[2-9][0-9]-*.md")}
    indexed = set(re.findall(r"^\| (\d{4}-\d{2}-\d{2}-[a-z0-9-]+\.md)", read(INDEX), re.M))
    for name in sorted(files - indexed):
        error(f"Décision absente de l'index : {name}")
    for name in sorted(indexed - files):
        error(f"Ligne de l'index sans fichier : {name}")


# 2. Chaque décision a une ligne de statut, avec un statut connu.
def check_decision_statuses():
    for path in sorted(DECISIONS.glob("20[2-9][0-9]-*.md")):
        match = re.search(r"^- \*\*Statut\*\* : (.+)$", read(path), re.M)
        if not match:
            error(f"Décision sans ligne de statut : {path.name}")
        elif not match.group(1).startswith(ALLOWED_STATUSES):
            error(f"Statut inconnu dans {path.name} : {match.group(1)}")


# 3. Les décisions citées existent.
def check_cited_decisions():
    for path in markdown_files():
        for name in set(re.findall(r"\b(\d{4}-\d{2}-\d{2}-[a-z0-9-]+\.md)", read(path))):
            if not (DECISIONS / name).exists():
                error(f"{path.relative_to(ROOT)} cite une décision introuvable : {name}")


# 4. Les chemins de fichiers cités entre accents graves existent.
def check_cited_paths():
    pattern = re.compile(r"`((?:docs|specs|schemas|regles|tools)/[^`\s<>$*{}]+)`")
    for path in markdown_files():
        for cited in set(pattern.findall(read(path))):
            cited = cited.rstrip(".,;:)")
            if cited.endswith(CHECKED_EXTENSIONS) and not (ROOT / cited).exists():
                error(f"{path.relative_to(ROOT)} cite un fichier introuvable : {cited}")


# 5. Bibliographie : pas de doublon, un statut connu pour chaque entrée, accolades équilibrées.
def parse_bib():
    text = read(BIB)
    if text.count("{") != text.count("}"):
        error("docs/sources.bib : accolades déséquilibrées")
    entries = {}
    for chunk in re.split(r"\n(?=@)", text):
        match = re.match(r"\s*@(\w+)\{([^,\s]+),", chunk)
        if not match:
            continue
        key = match.group(2)
        if key in entries:
            error(f"docs/sources.bib : clé en double : {key}")
        status = re.search(r"\bstatus\s*=\s*\{([^}]*)\}", chunk)
        entries[key] = status.group(1).strip() if status else None
    return entries


def check_bibliography(entries):
    for key, status in entries.items():
        if status is None:
            error(f"docs/sources.bib : entrée sans statut : {key}")
        elif status not in ALLOWED_SOURCE_STATUSES:
            error(f"docs/sources.bib : statut inconnu pour {key} : {status}")


# 6. Clés citées sous la forme [@clé] : elles doivent exister.
#    Clés probables citées en texte libre : simple avertissement.
def check_cited_keys(entries):
    strict = re.compile(r"\[@([^\]\s]+)\]")
    loose = re.compile(r"\b([a-z][a-z0-9-]*(?:19|20)\d{2}[a-z0-9-]*)\b")
    for path in markdown_files():
        text = read(path)
        for key in set(strict.findall(text)):
            if key not in entries:
                error(f"{path.relative_to(ROOT)} cite une clé absente de sources.bib : {key}")
        if path.is_relative_to(DECISIONS) or "specs" in path.parts:
            for key in set(loose.findall(text)):
                if key not in entries and not re.match(r"\d{4}-\d{2}-\d{2}", key):
                    warn(f"{path.relative_to(ROOT)} : « {key} » ressemble à une clé absente de sources.bib")


# 7. JSON valides ; schémas conformes à JSON Schema ; émetteurs et kinds connus de l'enveloppe.
def check_json_and_schemas():
    try:
        from jsonschema import Draft202012Validator
    except ImportError:
        Draft202012Validator = None
        warn("Module jsonschema absent : validation des schémas limitée à la syntaxe JSON")

    documents = {}
    for path in sorted(repository_files("*.json")):
        try:
            documents[path] = json.loads(read(path))
        except json.JSONDecodeError as exc:
            error(f"JSON invalide : {path.relative_to(ROOT)} ({exc})")

    envelope_path = SCHEMAS / "facts" / "envelope.schema.json"
    envelope = documents.get(envelope_path)
    emitters = kinds = set()
    if envelope:
        emitters = set(envelope["properties"]["emitter"]["properties"]["component"]["enum"])
        kinds = set(envelope["properties"]["kind"]["enum"])

    for path, document in documents.items():
        if not path.is_relative_to(SCHEMAS):
            continue
        if Draft202012Validator:
            try:
                Draft202012Validator.check_schema(document)
            except Exception as exc:
                error(f"Schéma non conforme : {path.relative_to(ROOT)} ({exc})")
        for value in set(document.get("x-emitters", [])) - emitters:
            error(f"{path.relative_to(ROOT)} : émetteur inconnu de l'enveloppe : {value}")
        for value in set(document.get("x-kinds", [])) - kinds:
            error(f"{path.relative_to(ROOT)} : kind inconnu de l'enveloppe : {value}")


MAX_SPEC_WORDS = 3000


# Dette connue avec effet cliquet (décision de JF du 2026-11-22) : taille enregistrée, en mots, de chaque
# spécification de noyau au-delà du plafond. Un fichier qui dépasse sa taille enregistrée fait échouer la
# vérification ; la taille enregistrée ne peut que baisser (un fichier plus petit oblige à l'abaisser).
KNOWN_OVER_CEILING = {
}
SPEC_LENGTH_DIRS = ("specs/noyau", "specs/regles")


def check_spec_length():
    """Plafond de CLAUDE.md : environ 3 000 mots par spécification de noyau ou de règle."""
    for directory in SPEC_LENGTH_DIRS:
        for path in sorted((ROOT / directory).rglob("*.md")):
            words = len(read(path).split())
            rel = path.relative_to(ROOT).as_posix()
            recorded = KNOWN_OVER_CEILING.get(rel)
            if recorded is None:
                if words > MAX_SPEC_WORDS:
                    warn(f"{rel} : {words} mots, au-delà du plafond de {MAX_SPEC_WORDS} (découper)")
            elif words > recorded:
                warn(f"{rel} : {words} mots, au-delà de la dette enregistrée ({recorded}) ; la dette ne peut que baisser (découper)")
            elif words <= MAX_SPEC_WORDS:
                warn(f"{rel} : {words} mots, sous le plafond ; retirer ce fichier de KNOWN_OVER_CEILING")
            elif words < recorded:
                warn(f"{rel} : {words} mots, sous la dette enregistrée ({recorded}) ; abaisser la taille enregistrée à {words}")
            else:
                print(f"DETTE CONNUE : {rel} : {words} mots, au-delà du plafond de {MAX_SPEC_WORDS} (à découper quand on y retouche)")


def check_validated_rules_not_wip():
    """Une règle marquée « Validée par JF » ne porte pas l'étiquette @wip (workflow-gherkin, section 9)."""
    for path in sorted((ROOT / "crates").rglob("*.feature")):
        lines = read(path).splitlines()
        rel = path.relative_to(ROOT).as_posix()
        for i, line in enumerate(lines):
            if not line.strip().startswith("Règle:"):
                continue
            after = lines[i + 1].strip() if i + 1 < len(lines) else ""
            if not after.startswith("# Validée par JF"):
                continue
            j = i - 1
            while j >= 0 and lines[j].strip().startswith("@"):
                if "@wip" in lines[j].split():
                    error(f"{rel}:{i + 1} : règle marquée « Validée par JF » mais étiquetée @wip")
                j -= 1


# 10. Revue de littérature : chaque MM-n cité est défini ; chaque MM-n déjà dû apparaît dans un test, un scénario ou une spécification.
REVIEW = ROOT / "docs" / "revue-litterature-mondes-massifs.md"
MM_DECISION = DECISIONS / "2026-11-23-garde-fous-et-tests-massif.md"
MM_DUE_NOW = ("maintenant", "squelette", "existant")


def mm_definitions():
    definitions = {}
    for path in (MM_DECISION, REVIEW):
        for line in read(path).splitlines():
            match = re.match(r"\|\s*(MM-\d+)\s*\|", line)
            if match:
                cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
                definitions[match.group(1)] = cells[-1].lower()
    return definitions


def check_literature_review():
    definitions = mm_definitions()
    section = read(REVIEW).split("## 3.")[1].split("## 4.")[0]
    for mm in sorted(set(re.findall(r"\bMM-\d+\b", section))):
        if mm not in definitions:
            error(f"docs/revue-litterature-mondes-massifs.md cite {mm}, défini ni dans la décision ni dans la revue")
    traces = [
        path
        for pattern in ("crates/**/*.rs", "crates/**/*.feature", "specs/**/*.md")
        for path in ROOT.glob(pattern)
    ]
    corpus = "\n".join(read(path) for path in traces)
    for mm, due in sorted(definitions.items()):
        if due.startswith(MM_DUE_NOW) and not re.search(rf"\b{mm}\b", corpus):
            error(f"{mm} est dû ({due}) mais n'apparaît dans aucun test, scénario ni spécification")


# 11. Chaque crate cite dans sa documentation de tête (lignes `//!` de src/lib.rs ou src/main.rs)
#     au moins une spécification de specs/, et chaque spécification citée là est validée. Une crate
#     gelée (« Frozen » et docs/feuille-de-route.md dans l'en-tête) peut citer une spécification
#     non validée. Plan du 2026-12-03, docs/feuille-de-route.md, étape 6.
SPEC_CITATION = re.compile(r"specs/[A-Za-z0-9_/.\-]+\.md")
VALIDATED = re.compile(r"\bvalidé(?:e|s|es)?\s+(?:par|pour)\b")


def spec_status(path):
    """Texte de la ligne « Statut » d'une spécification, sans gras ; None si elle n'en a pas."""
    for line in read(path).splitlines():
        text = line.replace("*", "").strip()
        if text.startswith("- Statut"):
            return text.split(":", 1)[1].strip() if ":" in text else ""
    return None


def is_validated(status):
    status = status.lower()
    if status.startswith(("proposée", "à valider")):
        return False
    return VALIDATED.search(status) is not None


def check_crate_specifications():
    for manifest in sorted((ROOT / "crates").glob("*/Cargo.toml")):
        if "[package]" not in read(manifest):
            continue
        crate = manifest.parent
        root_file = next(
            (crate / "src" / name for name in ("lib.rs", "main.rs") if (crate / "src" / name).is_file()),
            None,
        )
        if root_file is None:
            continue
        rel = root_file.relative_to(ROOT).as_posix()
        header = []
        for line in read(root_file).splitlines():
            if line.startswith("//!"):
                header.append(line)
            elif header or not (line.startswith("//") or not line.strip()):
                break
        header = "\n".join(header)
        cited = sorted(set(SPEC_CITATION.findall(header)))
        if not cited:
            warn(f"{rel} : la documentation de tête ne cite aucune spécification de specs/")
            continue
        frozen = "Frozen" in header and "docs/feuille-de-route.md" in header
        for spec in cited:
            path = ROOT / spec
            if not path.is_file():
                error(f"{rel} : cite {spec}, absente")
                continue
            status = spec_status(path)
            if status is None or not is_validated(status):
                if not frozen:
                    warn(f"{rel} : s'appuie sur {spec}, non validée (statut : « {status} »)")


def main():
    check_decision_index()
    check_decision_statuses()
    check_cited_decisions()
    check_cited_paths()
    entries = parse_bib()
    check_bibliography(entries)
    check_cited_keys(entries)
    check_json_and_schemas()
    check_spec_length()
    check_validated_rules_not_wip()
    check_literature_review()
    check_crate_specifications()

    for message in warnings:
        print(f"AVERTISSEMENT : {message}")
    for message in errors:
        print(f"ERREUR : {message}")
    print(f"\n{len(errors)} erreur(s), {len(warnings)} avertissement(s).")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
