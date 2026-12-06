#!/usr/bin/env python3
"""Construire le plan de pont d'une classe à partir d'un catalogue de tuiles.

L'outil lit les dimensions, les catégories de systèmes et le nombre de places
de module d'une fiche de classe JSON. Il compose ensuite un plan déterministe
de la forme ``{"pieces": [...], "portes": [...]}``. Par défaut, ce plan est
écrit sur la sortie standard ; l'option ``--write`` remplace le champ ``plan``
de la fiche.

Une pièce et une porte sont décrites par un rectangle ``[x, y, largeur,
hauteur]`` exprimé en mètres entiers. L'origine se trouve au coin
avant-bâbord, ``x`` croît vers l'arrière et ``y`` vers tribord.

Cet assembleur et son catalogue restent hors du noyau : seul le plan produit
devient une donnée de la fiche de classe, conformément à la décision IJ4.
Voir ``specs/noyau/tuiles-du-pont.md`` pour les règles d'assemblage complètes.
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_TILES = ROOT / "tools" / "deck_tiles.json"

# Layout rules of the spec, not world values: the frame and the categories
# come from the class sheet, the tile sizes from the tile catalogue.
CORRIDOR_Y = 6
CORRIDOR_HEIGHT = 6
BRIDGE_X = 2
BAY_Y = 1
BAY_GAP = 1
GENRES = ("bridge", "quarters", "mess", "system_room", "module_bay")
ALLOWED_GENRES = {
    "bridge", "airlock", "corridor", "quarters", "mess", "module_bay", "system_room",
}


class Refusal(Exception):
    """Signaler qu'une entrée ne permet pas de produire un plan valide.

    ``main`` transforme cette exception en message sur la sortie d'erreur et
    en code de retour 1. Elle doit être levée avant toute écriture de la fiche.
    """


def _positive_int(value, what):
    """Valider et renvoyer un entier strictement positif.

    ``bool`` est explicitement refusé bien qu'il soit une sous-classe de
    ``int`` en Python. ``what`` nomme le champ dans un éventuel :class:`Refusal`.
    """
    if isinstance(value, bool) or not isinstance(value, int) or value <= 0:
        raise Refusal(f"{what} : entier strictement positif attendu, reçu {value!r}")
    return value


def load_tiles(path):
    """Lire et valider le catalogue de tuiles.

    Args:
        path: Chemin du catalogue JSON.

    Returns:
        Un dictionnaire indexé par genre. Chaque valeur contient ``largeur``,
        ``hauteur`` et ``porte`` ; cette dernière vaut ``None`` pour une place
        de module sans porte déclarée.

    Raises:
        Refusal: Si le fichier est illisible ou ne respecte pas la section 3.1
            de la spécification.
    """
    try:
        data = json.loads(Path(path).read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise Refusal(f"catalogue des tuiles illisible : {error}") from error
    if not isinstance(data, dict):
        raise Refusal("catalogue des tuiles : un objet JSON est attendu")
    statut = data.get("statut")
    if not isinstance(statut, str) or not statut.strip():
        raise Refusal("catalogue des tuiles : statut absent")
    tuiles = data.get("tuiles")
    if not isinstance(tuiles, dict):
        raise Refusal("catalogue des tuiles : « tuiles » absent")
    tiles = {}
    for genre in GENRES:
        tile = tuiles.get(genre)
        if not isinstance(tile, dict):
            raise Refusal(f"tuile absente : {genre}")
        largeur = _positive_int(tile.get("largeur"), f"tuile {genre} : largeur")
        hauteur = _positive_int(tile.get("hauteur"), f"tuile {genre} : hauteur")
        porte = None
        declared = tile.get("porte")
        if declared is not None:
            if not isinstance(declared, dict):
                raise Refusal(f"tuile {genre} : porte mal formée")
            decalage = _positive_int(declared.get("decalage"), f"tuile {genre} : décalage")
            span = _positive_int(declared.get("largeur"), f"tuile {genre} : largeur de porte")
            across = hauteur if genre == "bridge" else largeur
            if decalage + span > across:
                raise Refusal(f"tuile {genre} : porte hors de son bord")
            porte = {"decalage": decalage, "largeur": span}
        elif genre != "module_bay":
            raise Refusal(f"tuile {genre} : porte absente")
        tiles[genre] = {"largeur": largeur, "hauteur": hauteur, "porte": porte}
    if tiles["module_bay"]["hauteur"] < 2:
        raise Refusal("tuile module_bay : hauteur trop petite pour une porte")
    return tiles


def read_sheet(path):
    """Lire les champs d'une fiche de classe nécessaires à l'assemblage.

    Args:
        path: Chemin de la fiche JSON.

    Returns:
        Un quintuplet ``(fiche, longueur, largeur, catégories, places)``. Les
        catégories ne contiennent que les clés dont la valeur est vraie, dans
        leur ordre d'apparition dans le document JSON.

    Raises:
        Refusal: Si la fiche est illisible ou si un champ requis est absent ou
            mal formé (voir la section 3.2 de la spécification).
    """
    try:
        data = json.loads(Path(path).read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise Refusal(f"fiche de classe illisible : {error}") from error
    if not isinstance(data, dict):
        raise Refusal("fiche de classe : un objet JSON est attendu")
    dimensions = data.get("dimensions_m")
    if not isinstance(dimensions, dict):
        raise Refusal("fiche de classe : « dimensions_m » absent")
    longueur = _positive_int(dimensions.get("longueur"), "dimensions_m.longueur")
    largeur = _positive_int(dimensions.get("largeur"), "dimensions_m.largeur")
    categories = data.get("categories")
    if not isinstance(categories, dict):
        raise Refusal("fiche de classe : « categories » absent")
    present = []
    for name, value in categories.items():
        if not isinstance(value, bool):
            raise Refusal(f"catégorie {name} : booléen attendu, reçu {value!r}")
        if value:
            present.append(name)
    places = data.get("places_de_module")
    if isinstance(places, bool) or not isinstance(places, int) or places < 0:
        raise Refusal(f"places_de_module : entier positif ou nul attendu, reçu {places!r}")
    return data, longueur, largeur, present, places


def _half(count):
    """Renvoyer la moitié supérieure de ``count`` (``ceil(count / 2)``)."""
    return (count + 1) // 2


def compose(longueur, largeur, present, places, tiles):
    """Composer puis contrôler un plan de pont déterministe.

    Les catégories sont réparties, dans l'ordre de ``present``, entre les deux
    rangées de salles. Les places de module sont disposées deux par colonne à
    l'arrière. Les dimensions et portes propres aux genres viennent de
    ``tiles`` ; les constantes du module fixent uniquement l'agencement.

    Args:
        longueur: Longueur disponible dans le cadre, en mètres.
        largeur: Largeur disponible dans le cadre, en mètres.
        present: Catégories de systèmes à matérialiser, dans l'ordre voulu.
        places: Nombre de places de module à créer.
        tiles: Catalogue normalisé renvoyé par :func:`load_tiles`.

    Returns:
        Un dictionnaire comportant les listes ``pieces`` et ``portes``.

    Raises:
        Refusal: Si le cadre est trop petit ou si le plan composé échoue à son
            contrôle final.
    """
    bridge = tiles["bridge"]
    quarters = tiles["quarters"]
    mess = tiles["mess"]
    room = tiles["system_room"]
    bay = tiles["module_bay"]

    corridor_x = BRIDGE_X + bridge["largeur"]
    rooms_x = corridor_x + quarters["largeur"]
    top_y = CORRIDOR_Y + CORRIDOR_HEIGHT
    bottom_y = CORRIDOR_Y - mess["hauteur"]

    top = present[: _half(len(present))]
    bottom = present[len(top):]
    rooms_end = rooms_x + max(len(top), len(bottom)) * room["largeur"]

    bay_columns = _half(places)
    bay_rows = (BAY_Y, BAY_Y + bay["hauteur"] + BAY_GAP)
    corridor_end = longueur - bay_columns * bay["largeur"]
    required_length = rooms_end + bay_columns * bay["largeur"]
    required_width = max(
        top_y + quarters["hauteur"],
        bay_rows[1] + bay["hauteur"],
        CORRIDOR_Y + CORRIDOR_HEIGHT,
    )

    if largeur < required_width:
        raise Refusal(f"cadre trop étroit : {largeur} m, {required_width} m nécessaires")
    if longueur < required_length:
        raise Refusal(f"cadre trop court : {longueur} m, {required_length} m nécessaires")

    pieces = [
        {"id": "bridge", "genre": "bridge",
         "rect": [BRIDGE_X, CORRIDOR_Y, bridge["largeur"], bridge["hauteur"]]},
        {"id": "corridor", "genre": "corridor",
         "rect": [corridor_x, CORRIDOR_Y, corridor_end - corridor_x, CORRIDOR_HEIGHT]},
        {"id": "quarters", "genre": "quarters",
         "rect": [corridor_x, top_y, quarters["largeur"], quarters["hauteur"]]},
        {"id": "mess", "genre": "mess",
         "rect": [corridor_x, bottom_y, mess["largeur"], mess["hauteur"]]},
    ]
    for index, category in enumerate(top):
        x = rooms_x + index * room["largeur"]
        pieces.append({"id": category, "genre": "system_room", "categorie": category,
                       "rect": [x, top_y, room["largeur"], room["hauteur"]]})
    for index, category in enumerate(bottom):
        x = rooms_x + index * room["largeur"]
        pieces.append({"id": category, "genre": "system_room", "categorie": category,
                       "rect": [x, bottom_y, room["largeur"], room["hauteur"]]})

    bays = []
    for column in range(bay_columns):
        for row_index, y in enumerate(bay_rows):
            number = column * len(bay_rows) + row_index
            if number >= places:
                continue
            bays.append({
                "id": f"bay_{number + 1}", "genre": "module_bay",
                "rect": [corridor_end + column * bay["largeur"], y, bay["largeur"], bay["hauteur"]],
            })
    pieces.extend(bays)

    doors = [
        {"entre": ["bridge", "corridor"],
         "rect": [corridor_x, CORRIDOR_Y + bridge["porte"]["decalage"],
                  1, bridge["porte"]["largeur"]]},
    ]
    for genre, y, on_top in (("quarters", top_y, True), ("mess", bottom_y, False)):
        tile = tiles[genre]
        x = corridor_x + tile["porte"]["decalage"]
        if on_top:
            rect = [x, y, tile["porte"]["largeur"], 1]
        else:
            rect = [x, y + tile["hauteur"], tile["porte"]["largeur"], 1]
        doors.append({"entre": [genre, "corridor"], "rect": rect})
    for index, category in enumerate(top):
        x = rooms_x + index * room["largeur"]
        doors.append({"entre": [category, "corridor"],
                      "rect": [x + room["porte"]["decalage"], top_y, room["porte"]["largeur"], 1]})
    for index, category in enumerate(bottom):
        x = rooms_x + index * room["largeur"]
        doors.append({"entre": [category, "corridor"],
                      "rect": [x + room["porte"]["decalage"], bottom_y + room["hauteur"],
                               room["porte"]["largeur"], 1]})

    by_id = {piece["id"]: piece for piece in bays}
    for row_index in range(len(bay_rows)):
        piece = by_id.get(f"bay_{row_index + 1}")
        if piece is None:
            continue
        y, height = piece["rect"][1], piece["rect"][3]
        start = max(y, CORRIDOR_Y)
        end = min(y + height, CORRIDOR_Y + CORRIDOR_HEIGHT)
        if end <= start:
            continue
        middle = start + (end - start - 1) // 2
        doors.append({"entre": [piece["id"], "corridor"],
                      "rect": [corridor_end, middle, 1, 1]})
    half = (bay["hauteur"] - 2) // 2
    for column in range(bay_columns - 1):
        for row_index, y in enumerate(bay_rows):
            first = f"bay_{column * len(bay_rows) + row_index + 1}"
            second = f"bay_{(column + 1) * len(bay_rows) + row_index + 1}"
            if first not in by_id or second not in by_id:
                continue
            x = corridor_end + (column + 1) * bay["largeur"]
            doors.append({"entre": [first, second], "rect": [x, y + half, 1, 2]})

    plan = {"pieces": pieces, "portes": doors}
    errors = check_plan(plan, longueur, largeur, present, places)
    if errors:
        raise Refusal("plan invalide : " + " ; ".join(errors))
    return plan


def _overlap(first, second):
    """Indiquer si deux rectangles de surface strictement positive se croisent."""
    ax, ay, aw, ah = first
    bx, by, bw, bh = second
    return ax < bx + bw and bx < ax + aw and ay < by + bh and by < ay + ah


def _on_shared_wall(door, first, second):
    """Indiquer si ``door`` est entièrement sur le mur commun de deux pièces."""
    x, y, width, height = door

    def on_wall(rect):
        rx, ry, rw, rh = rect
        if width == 1:
            return (rx == x or rx + rw == x) and ry <= y and y + height <= ry + rh
        if height == 1:
            return (ry == y or ry + rh == y) and rx <= x and x + width <= rx + rw
        return False

    return on_wall(first) and on_wall(second)


def _rect_ok(rect, longueur, largeur):
    """Vérifier qu'un rectangle entier, positif, tient dans le cadre donné."""
    if not (isinstance(rect, list) and len(rect) == 4):
        return False
    if not all(isinstance(value, int) and not isinstance(value, bool) for value in rect):
        return False
    x, y, width, height = rect
    return width > 0 and height > 0 and x >= 0 and y >= 0 and x + width <= longueur and y + height <= largeur


def check_plan(plan, longueur, largeur, present, places):
    """Contrôler un plan selon la section 3.4 de la spécification.

    Le contrôle cumule autant d'anomalies que possible : forme des pièces,
    cadre, chevauchements, cardinalités, catégories, portes et desserte. Il ne
    modifie jamais ``plan``.

    Returns:
        La liste des erreurs en français, vide lorsque le plan est valide.
    """
    errors = []
    pieces = plan.get("pieces")
    doors = plan.get("portes")
    if not isinstance(pieces, list) or not isinstance(doors, list):
        return ["« pieces » et « portes » attendus"]

    by_id = {}
    for piece in pieces:
        if not isinstance(piece, dict):
            errors.append("pièce qui n'est pas un objet")
            continue
        name = piece.get("id")
        if not isinstance(name, str) or not name:
            errors.append("pièce sans identifiant")
            continue
        if name in by_id:
            errors.append(f"identifiant en double : {name}")
        if piece.get("genre") not in ALLOWED_GENRES:
            errors.append(f"pièce {name} : genre inconnu")
        if not _rect_ok(piece.get("rect"), longueur, largeur):
            errors.append(f"pièce {name} : rectangle hors du cadre")
        if piece.get("genre") == "system_room":
            if not isinstance(piece.get("categorie"), str):
                errors.append(f"pièce {name} : catégorie absente")
        elif "categorie" in piece:
            errors.append(f"pièce {name} : catégorie sur une pièce de système seulement")
        by_id[name] = piece

    checked = [piece for piece in pieces if isinstance(piece, dict) and _rect_ok(piece.get("rect"), longueur, largeur)]
    for index, first in enumerate(checked):
        for second in checked[index + 1:]:
            if _overlap(first["rect"], second["rect"]):
                errors.append(f"chevauchement : {first['id']} et {second['id']}")

    genres = [piece.get("genre") for piece in pieces]
    if genres.count("bridge") != 1:
        errors.append("une seule passerelle attendue")
    if "corridor" not in genres:
        errors.append("au moins un couloir attendu")
    if genres.count("module_bay") != places:
        errors.append(f"{places} place(s) de module attendue(s)")
    rooms = [piece for piece in pieces if piece.get("genre") == "system_room"]
    if sorted(piece.get("categorie") for piece in rooms) != sorted(present):
        errors.append("une salle de système par catégorie vraie attendue")

    served = set()
    for door in doors:
        if not isinstance(door, dict):
            errors.append("porte qui n'est pas un objet")
            continue
        entre = door.get("entre")
        if not (isinstance(entre, list) and len(entre) == 2 and all(isinstance(name, str) for name in entre)):
            errors.append("porte sans paire de pièces")
            continue
        first, second = entre
        if first == second or first not in by_id or second not in by_id:
            errors.append(f"porte entre pièces inconnues : {first}, {second}")
            continue
        rect = door.get("rect")
        if not _rect_ok(rect, longueur, largeur):
            errors.append(f"porte {first}-{second} : rectangle hors du cadre")
            continue
        first_rect = by_id[first].get("rect")
        second_rect = by_id[second].get("rect")
        if not _rect_ok(first_rect, longueur, largeur) or not _rect_ok(second_rect, longueur, largeur):
            errors.append(f"porte {first}-{second} : pièce au rectangle invalide")
            continue
        if not _on_shared_wall(rect, first_rect, second_rect):
            errors.append(f"porte {first}-{second} : pas sur une cloison commune")
        served.update(entre)

    unserved = sorted(set(by_id) - served)
    if unserved:
        errors.append("pièces sans porte : " + ", ".join(unserved))
    return errors


def render(plan):
    """Sérialiser un plan en JSON stable, avec une pièce ou porte par ligne.

    Cette présentation reste du JSON valide tout en rendant les relectures et
    les différences textuelles plus faciles que la représentation compacte.
    """
    lines = ['{"pieces": [']
    lines += [f"  {json.dumps(piece, ensure_ascii=False)}," for piece in plan["pieces"]]
    lines[-1] = lines[-1].rstrip(",")
    lines.append('], "portes": [')
    lines += [f"  {json.dumps(door, ensure_ascii=False)}," for door in plan["portes"]]
    lines[-1] = lines[-1].rstrip(",")
    lines.append("]}")
    return "\n".join(lines)


def main(argv=None):
    """Exécuter l'interface en ligne de commande.

    Args:
        argv: Arguments sans le nom du programme. Avec ``None``,
            :mod:`argparse` lit ``sys.argv``.

    Returns:
        ``0`` après production ou écriture du plan, ``1`` en cas de refus.
    """
    parser = argparse.ArgumentParser(
        description="Compose le plan de pont d'une classe de vaisseau à partir de tuiles.")
    parser.add_argument("--sheet", required=True, help="fiche de classe (JSON)")
    parser.add_argument("--tiles", default=str(DEFAULT_TILES), help="catalogue de tuiles (JSON)")
    parser.add_argument("--write", action="store_true", help="remplace le champ plan de la fiche")
    args = parser.parse_args(argv)
    try:
        tiles = load_tiles(args.tiles)
        sheet, longueur, largeur, present, places = read_sheet(args.sheet)
        plan = compose(longueur, largeur, present, places, tiles)
        if args.write:
            sheet["plan"] = plan
            Path(args.sheet).write_text(
                json.dumps(sheet, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        else:
            print(render(plan))
    except Refusal as refusal:
        print(f"refus : {refusal}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
