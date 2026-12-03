# Composant : le monde de départ sur la carte (outil de développement)

- Statut : validée par Claude sur délégation de JF du 2026-11-24 (demande de JF du 2026-12-03 : « affiche le monde de départ sur la carte ») ; noms des astéroïdes : choix de JF du 2026-12-03 (question fermée)
- Date : 2026-12-03
- Porte visée : aucune (outil de développement)
- Complète `specs/noyau/carte-stations-et-vaisseaux.md` (§2.1, §2.2) et `specs/noyau/carte-tailles-reelles.md` (§3.2, export version 2) ; s'appuie sur `specs/noyau/genese-du-monde-de-depart.md` (lignes du monde de départ) et `specs/noyau/import-astronomique.md` (§3.2, noms des petits corps)

## 1. Objet

La carte ne montre que le monde de référence : 2 stations et 3 vaisseaux. Le monde de départ compte 50 établissements, rattachés à la Terre, à la Lune, à Mars, à Phobos, à Déimos, à Cérès, à Vesta, à Pallas et à Hygie, et 2 391 vaisseaux : 117 sont à quai, les autres attendent près d'un établissement (décision `2026-12-03-attente-et-docks.md`).

Ce composant permet de voir ce monde sur la carte, dans son état zéro. Exemple : sur Cérès, les établissements de la ceinture et, filtre coché, les vaisseaux qui attendent près de chacun.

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

| Élément | Affichage |
| --- | --- |
| vaisseau en attente | même triangle, rangé sous sa station après les vaisseaux à quai |
| filtre | « vaisseaux en attente », décoché à l'ouverture ; décoché, il retire de la liste et de la vue les vaisseaux en attente, et rien d'autre |
| fiche | type « vaisseau en attente » ; ligne « en attente près de » suivie du nom de la station, à la place de « à quai » |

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
| CMD-T05 | Filtre décoché, aucun vaisseau en attente n'est listé ni dessiné ; coché, chacun suit les vaisseaux à quai de sa station, et sa fiche dit « en attente près de ». | propriété |

## 5. Contrôle à l'œil par JF

Sur Cérès : les établissements de la ceinture. Filtre coché, les vaisseaux qui attendent près de chacun.
