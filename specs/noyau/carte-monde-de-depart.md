# Composant : le monde de départ sur la carte (outil de développement)

- Statut : validée par Claude sur délégation de JF du 2026-11-24 (demande de JF du 2026-12-03 : « affiche le monde de départ sur la carte ») ; noms des astéroïdes et affichage par compteurs : choix de JF du 2026-12-03 (questions fermées)
- Date : 2026-12-03
- Porte visée : aucune (outil de développement)
- Complète `specs/noyau/carte-stations-et-vaisseaux.md` (§2.1, §2.2) et `specs/noyau/carte-tailles-reelles.md` (§3.2, export version 2) ; l'emporte sur eux et sur `specs/noyau/carte-vaisseaux-en-mouvement.md` (§3, vaisseau à quai) quant aux vaisseaux dessinés à côté d'un astre et aux lignes de la liste ; s'appuie sur `specs/noyau/genese-du-monde-de-depart.md` (lignes du monde de départ) et `specs/noyau/import-astronomique.md` (§3.2, noms des petits corps)

## 1. Objet

La carte ne montre que le monde de référence : 2 stations et 3 vaisseaux. Le monde de départ compte 59 établissements, rattachés à la Terre, à la Lune, à Mars, à Phobos, à Déimos, à Cérès, à Vesta, à Pallas et à Hygie, et 2 391 vaisseaux : 117 sont à quai, les autres attendent près d'un établissement (décision `2026-12-03-attente-et-docks.md`).

Ce composant permet de voir ce monde sur la carte, dans son état zéro, sans qu'une ligne par vaisseau ne rende la vue illisible. Exemple : vue du Soleil, « Terre · 6 établissements · 458 vaisseaux » ; Cérès sélectionnée, « Colonie de Cérès · 4 à quai · 44 en attente ».

Hors périmètre :

- le monde de départ qui tourne : son histoire n'existe pas encore ;
- les personnages, les organisations et les cargaisons ;
- la taille des établissements : aucun n'a d'archétype, ils gardent leur marqueur symbolique (`carte-tailles-reelles.md`, TR-T09).

## 2. Comportement

### 2.1 Lignes du monde de départ

L'exécutable `rows` du paquet `starting_world` développe les fichiers du monde de départ et écrit une table par fichier JSON, `<table>.json`, tableau de ses lignes, dans un dossier non suivi par git :

```bash
cargo run --release -p starting_world --bin rows -- data/monde-depart data/catalogue 42 data/astronomy/monde-depart
```

Ses arguments sont le dossier du monde de départ, celui du catalogue, la racine de hasard et le dossier de sortie. La racine 42 est celle des tests de la genèse (DÉCISION DE CONCEPTION, outil seulement). Un fichier illisible, une racine qui n'est pas un entier ou un monde refusé arrêtent l'exécutable avec le motif du refus, sans rien écrire.

### 2.2 Export du monde, version 3

`tools/build_map_world.py` lit en plus la colonne `attendre` des vaisseaux.

| Partie | Contenu |
| --- | --- |
| `version_format` | 3 |
| station | inchangée (`carte-tailles-reelles.md`, §3.2) |
| vaisseau à quai | inchangé : `station` est le lieu de `amarrer` |
| vaisseau en attente | les mêmes champs, `station` étant le lieu de `attendre`, et `attente` : `true` |

Comme pour un vaisseau à quai, un vaisseau en attente près d'un lieu qui n'est pas une station n'est pas exporté. L'outil refuse, sans écrire, un vaisseau qui a à la fois `amarrer` et `attendre`.

Le monde de référence s'exporte comme avant, en version 3 et sans vaisseau en attente.

### 2.3 Affichage

```bash
python3 tools/build_map_world.py --data data/astronomy/monde-depart --out data/astronomy/map_world_depart.json
godot --path tools/system_map -- --export "$PWD/data/astronomy/map_export.json" --world "$PWD/data/astronomy/map_world_depart.json" --history ""
```

`--history ""` écarte l'histoire du monde de référence, qui ne concerne pas ce monde-là.

Une ligne par vaisseau ne tient pas à côté d'un astre qui en compte des centaines : la carte compte au lieu d'énumérer.

| Élément | Affichage |
| --- | --- |
| astre non sélectionné | un seul marqueur carré : « {astre} · {n} établissements · {m} vaisseaux » |
| astre sélectionné (ou celui de la station ou du vaisseau sélectionné) | un marqueur par station : « {nom} · {a} à quai · {b} en attente » |
| vaisseau à quai ou en attente | compté, non dessiné ; dessiné sous sa station seulement s'il est sélectionné |
| vaisseau en vol | inchangé, sur sa trajectoire (`carte-vaisseaux-en-mouvement.md`) |
| libellés de groupe | le nom d'un groupe qui recouvre celui d'un groupe plus peuplé est masqué (boîte de `world_label_width_px` sur `world_row_px`) ; le marqueur reste et se clique |
| clic sur un groupe | sélectionne son astre |
| liste | les stations, chacune suivie de son nombre de vaisseaux ; les vaisseaux de la station ouverte (sélectionnée, ou portant le vaisseau sélectionné) ; avec une recherche, les stations et les vaisseaux dont le nom correspond |
| fiche d'une station | nombres de vaisseaux à quai et en attente |
| fiche d'un vaisseau en attente | type « vaisseau en attente » ; ligne « en attente près de » suivie du nom de la station, à la place de « à quai » |

Avec une histoire, les nombres sont ceux de la date affichée : un vaisseau amarré ou arrivé compte à quai de sa station ; un vaisseau que l'histoire ne connaît pas compte là où l'export le place.

Cérès, Pallas, Vesta et Hygie prennent leur nom français dans le fichier `.po` de la carte.

La carte refuse, avec le message déjà prévu, un fichier de monde dont la version n'est pas 3, ou dont le champ `attente` d'un vaisseau est présent sans être un booléen. Elle garde alors les astres.

## 3. Invariants

- `CMD-I1` La carte et l'outil d'export ne contiennent aucun nom ni identifiant du monde de départ : tout vient des lignes.
- `CMD-I2` Aucun fichier de `data/monde-depart/` ni du catalogue n'est modifié.

## 4. Critères d'acceptation

| Id | Test (une phrase) | Nature |
| --- | --- | --- |
| CMD-T01 | Les fichiers écrits par `write_rows` se relisent table par table, égaux aux lignes développées. | exemple |
| CMD-T02 | L'export d'un monde fictif contient un vaisseau en attente avec `attente` à vrai, un vaisseau à quai sans ce champ, et la version 3. | exemple |
| CMD-T03 | L'outil d'export refuse un vaisseau qui est à la fois à quai et en attente, sans écrire de fichier. | négatif |
| CMD-T04 | La carte refuse une version autre que 3 et un champ `attente` qui n'est pas un booléen, et garde les astres. | négatif |
| CMD-T05 | Un astre non sélectionné porte un seul marqueur qui compte ses stations et ses vaisseaux ; l'astre sélectionné porte ses stations avec leurs nombres à quai et en attente ; seul le vaisseau sélectionné est dessiné à côté d'un astre ; la liste et la fiche suivent la section 2.3. | propriété |
| CMD-T06 | Le nom d'un groupe qui recouvre celui d'un groupe plus peuplé est masqué, les autres restent. | exemple |

## 5. Contrôle à l'œil par JF

Vue du Soleil : quelques libellés de groupe, sans chevauchement. Terre sélectionnée : ses six stations et leurs nombres, la Lune en un seul libellé. Une station de Cérès sélectionnée : ses vaisseaux dans la liste.
