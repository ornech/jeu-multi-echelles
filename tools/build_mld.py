"""Fusionne les six vues du MCD et génère le MLD (modèle logique de données) avec Mocodo.

Les vues (`specs/noyau/mcd/*.mcd`) ne portent la définition complète d'une entité que dans sa vue
d'origine ; ailleurs, l'entité n'y figure qu'avec son identifiant. Ce script :

1. lit les vues et fusionne les entités par nom, en gardant la définition complète ;
2. refuse les conflits (deux définitions complètes différentes, identifiants différents,
   association présente dans deux vues, entité citée par une association mais jamais définie) ;
3. écrit le MCD fusionné (`specs/noyau/mld/mcd-fusionne.mcd`) ;
4. appelle Mocodo pour produire le MLD lisible (`mld.txt`) et sa forme tabulaire (`mld.tsv`).

Les fichiers générés sont versionnés. `python3 tools/build_mld.py --check` échoue s'ils ne sont
pas à jour ; sans option, le script les réécrit. Deux adaptations, signalées dans la spécification
`specs/noyau/monde-de-reference.md`, sont faites sur le MCD fusionné et jamais sur les vues :
le « _ » de l'identifiant est retiré (Mocodo 4.3.3 prend le premier attribut pour l'identifiant et
lit « _ » comme son contraire), et les virgules à l'intérieur d'une parenthèse deviennent « ; ».
"""

import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
VIEWS_DIR = ROOT / "specs" / "noyau" / "mcd"
OUT_DIR = ROOT / "specs" / "noyau" / "mld"
MERGED_NAME = "mcd-fusionne.mcd"
GENERATED = {"mcd-fusionne.mcd": "mcd-fusionne.mcd", "mld.txt": "mcd-fusionne_mld.txt", "mld.tsv": "mcd-fusionne_debug.tsv"}


class MergeError(Exception):
    """Vues incohérentes : le MCD fusionné ne peut pas être construit."""


def split_attributes(text):
    """Découpe une liste d'attributs sur les virgules situées hors parenthèses."""
    parts, depth, current = [], 0, ""
    for char in text:
        if char == "(":
            depth += 1
        elif char == ")":
            depth -= 1
        if char == "," and depth == 0:
            parts.append(current.strip())
            current = ""
        else:
            current += char
    if current.strip():
        parts.append(current.strip())
    return parts


def protect_parenthesis_commas(attribute):
    """Mocodo coupe sur toutes les virgules : celles d'une parenthèse deviennent « ; »."""
    def replace(match):
        return match.group(0).replace(",", " ;").replace("  ", " ")
    return re.sub(r"\([^)]*\)", replace, attribute)


def parse_view(text, source):
    """Renvoie (entités, associations) d'une vue : {nom: [attributs]} et {nom: ligne brute}."""
    entities, associations = {}, {}
    for number, line in enumerate(text.splitlines(), 1):
        line = line.strip()
        if not line or line.startswith("%") or line.startswith(":"):
            continue
        head, _, tail = line.partition(":")
        if "," in head:
            name = head.split(",", 1)[0].strip()
            if name in associations:
                raise MergeError(f"{source}:{number} : association « {name} » deux fois dans la même vue")
            associations[name] = line
        else:
            name = head.strip()
            if name in entities:
                raise MergeError(f"{source}:{number} : entité « {name} » deux fois dans la même vue")
            entities[name] = [protect_parenthesis_commas(a) for a in split_attributes(tail)]
    return entities, associations


def identifier_of(attributes):
    """Premier attribut sans son « _ » (l'identifiant, dans les vues)."""
    return attributes[0].lstrip("_").strip() if attributes else ""


def merge_views(views):
    """views : {nom de vue: texte}. Renvoie le texte du MCD fusionné."""
    entities, homes, associations, association_view = {}, {}, {}, {}
    for source, text in views.items():
        view_entities, view_associations = parse_view(text, source)
        for name, attributes in view_entities.items():
            if not attributes:
                raise MergeError(f"{source} : entité « {name} » sans attribut")
            if name not in entities:
                entities[name], homes[name] = attributes, source
                continue
            known = entities[name]
            if identifier_of(known) != identifier_of(attributes):
                raise MergeError(f"entité « {name} » : identifiants différents ({homes[name]} et {source})")
            if len(attributes) == 1:
                continue
            if len(known) == 1:
                entities[name], homes[name] = attributes, source
            elif known != attributes:
                raise MergeError(f"entité « {name} » : deux définitions complètes différentes ({homes[name]} et {source})")
        for name, line in view_associations.items():
            if name in associations:
                raise MergeError(f"association « {name} » dans deux vues ({association_view[name]} et {source})")
            associations[name], association_view[name] = line, source
    for name, line in associations.items():
        legs = line.partition(":")[0].split(",")[1:]
        for leg in legs:
            referenced = re.sub(r"^\s*\S{2}[<>]?\s*(\[[^\]]*\]\s*)?", "", leg).strip()
            if referenced not in entities:
                raise MergeError(f"association « {name} » : entité « {referenced} » définie dans aucune vue")
    lines = ["% Généré par tools/build_mld.py à partir de specs/noyau/mcd/*.mcd. Ne pas modifier à la main.", ""]
    for name in sorted(entities):
        attributes = entities[name]
        first = identifier_of(attributes)
        lines.append(f"{name}: " + ", ".join([first] + attributes[1:]))
    lines.append("")
    lines.extend(associations[name] for name in sorted(associations))
    return "\n".join(lines) + "\n"


def run_mocodo(merged_text, workdir):
    """Écrit le MCD fusionné dans workdir et appelle Mocodo ; renvoie {nom de sortie: texte}."""
    (workdir / MERGED_NAME).write_text(merged_text, encoding="utf-8")
    command = ["mocodo", "--input", str(workdir / MERGED_NAME), "--output_dir", str(workdir), "-t", "text:c", "debug"]
    result = subprocess.run(command, capture_output=True, text=True, encoding="utf-8")
    output = result.stdout + result.stderr
    if result.returncode != 0 or re.search(r"error|erreur|Err\.", output, re.IGNORECASE):
        raise MergeError(f"Mocodo a échoué :\n{output}")
    return {out: (workdir / produced).read_text(encoding="utf-8") for out, produced in GENERATED.items()}


def generate(views_dir=VIEWS_DIR):
    """Renvoie {nom de fichier: contenu} des fichiers à versionner."""
    views = {p.name: p.read_text(encoding="utf-8") for p in sorted(views_dir.glob("*.mcd"))}
    if not views:
        raise MergeError(f"aucune vue dans {views_dir}")
    merged = merge_views(views)
    with tempfile.TemporaryDirectory() as tmp:
        return run_mocodo(merged, Path(tmp))


def stale_files(expected, out_dir=None):
    """Fichiers versionnés absents ou différents du contenu régénéré."""
    out_dir = out_dir or OUT_DIR
    return [name for name, text in expected.items()
            if not (out_dir / name).exists() or (out_dir / name).read_text(encoding="utf-8") != text]


def main(argv):
    if shutil.which("mocodo") is None:
        print("ECHEC : commande « mocodo » introuvable (pipx install mocodo)")
        return 1
    try:
        expected = generate()
    except MergeError as exc:
        print(f"ERREUR : {exc}")
        return 1
    if "--check" in argv:
        stale = stale_files(expected)
        for name in stale:
            print(f"ERREUR : {OUT_DIR.relative_to(ROOT)}/{name} n'est pas à jour (relancer python3 tools/build_mld.py)")
        if not stale:
            print(f"MLD à jour ({len(expected)} fichiers).")
        return 1 if stale else 0
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    for name, text in expected.items():
        (OUT_DIR / name).write_text(text, encoding="utf-8")
    print(f"{len(expected)} fichiers écrits dans {OUT_DIR.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
