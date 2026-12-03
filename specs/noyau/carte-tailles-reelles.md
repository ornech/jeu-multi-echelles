# Composant : tailles réelles des vaisseaux et des stations sur la carte (outil de développement)

- Statut : validée par Claude sur délégation de JF du 2026-11-30
- Date : 2026-11-30
- Porte visée : aucune (lot 2, travail anticipé)
- Complète `specs/noyau/carte-affichage.md` (tailles réelles des astres, §3.3 et CAR-T15), `specs/noyau/carte-stations-et-vaisseaux.md` (export du monde, §2.1, et affichage, §2.2) et `specs/noyau/carte-vaisseaux-en-mouvement.md` (vaisseaux en vol)
- Origine : demande de JF du 2026-11-28, reportée le même jour, reprise le 2026-11-30 ; réponses de JF du 2026-11-30 à deux questions fermées : diamètre de la station B1 de 300 m ; rangement du diamètre par archétype de lieu
- Remplacé en partie par : `specs/noyau/carte-monde-de-depart.md` (§2.3 : vaisseaux à quai comptés et non dessinés, sauf le vaisseau sélectionné ; liste repliée par station)

## 1. Objet

La carte dessine déjà les astres à leur taille réelle quand on s'en approche. Elle fait de même pour les stations et les vaisseaux : le marqueur garde sa taille symbolique tant que le diamètre apparent de l'objet ne le dépasse pas, puis prend ce diamètre.

Les dimensions des vaisseaux sont déjà des données : chaque fiche de classe déclare `longueur`, `largeur` et `hauteur` (`specs/noyau/classes-et-prereglages.md`) ; pour `light_freighter`, 60 m, 18 m et 14 m. Les stations n'en avaient aucune : le diamètre est désormais déclaré par archétype de lieu (`station-relais` : 300 m, choix de JF du 2026-11-30, statut CHOIX FICTIF).

Exemple : au plus près de Déimos, la caméra s'arrête à 2 rayons, soit 12 km du centre. Le carré d'une station y mesure environ 19 px au lieu de 11 : il grandit mais reste à côté du disque de la lune. Le triangle de l'Aube, long de 60 m, y mesure environ 4 px : il garde sa taille symbolique. Près d'un astéroïde de 1 km de diamètre, le même vaisseau dépasserait son triangle.

Hors périmètre : forme réelle et orientation des vaisseaux et des stations ; disposition intérieure ; taille des établissements au sol ; fiche d'établissement ; modification du modèle du monde (MCD, MLD, schémas) ; taille du Soleil ; dessin des modules d'une station.

## 2. Exigences couvertes

| Exigence | Critères |
| --- | --- |
| diamètre d'une station venu des données | TR-T01, TR-T03 |
| dimensions d'un vaisseau venues de sa classe | TR-T02, TR-T03 |
| export du monde version 2 | TR-T04 |
| marqueur à taille réelle au-delà de sa taille symbolique | TR-T05, TR-T08 |
| station hors du disque de son corps | TR-T06 |
| marqueurs rangés sans recouvrement | TR-T07 |
| station sans diamètre | TR-T09 |
| sélection et libellés sur la taille affichée | TR-T10 |
| aucune donnée du monde dans le code ; aucune chaîne affichable (A12) | TR-I1, TR-I2 |

## 3. Comportement

### 3.1 Diamètre d'un archétype de lieu

Un nouveau dossier de catalogue porte un fichier par archétype de lieu : `data/catalogue/archetypes/<identifiant>.json`.

| Champ | Contenu |
| --- | --- |
| `id` | l'identifiant de l'archétype, égal au nom du fichier |
| `diametre_m` | entier strictement positif : le diamètre nominal d'une station de cet archétype |
| `statut` | statut de la valeur, obligatoire (DÉCISION DE CONCEPTION ou CHOIX FICTIF) |
| `source` | `aucune` pour un choix fictif |
| `provisoire` | la simplification, quand le diamètre vaut pour tout l'archétype |
| `remplace_par` | le phénomène qui remplacera la simplification |

La fiche `station-relais` porte 300 m, CHOIX FICTIF, `source` = `aucune`, `provisoire` = `one_size_per_archetype`, `remplace_par` = « la taille propre de chaque établissement ».

Le noyau ne lit pas ce dossier : aucune règle n'utilise encore la taille d'une station. Seul l'outil d'export de la carte le lit. C'est une simplification provisoire, à reprendre quand les archétypes de lieux entreront dans le noyau.

### 3.2 Export du monde, version 2

`tools/build_map_world.py` lit en plus `data/catalogue/archetypes/` et `data/catalogue/vaisseaux/`, et reçoit l'option `--catalogue` (défaut : `data/catalogue`).

| Partie | Contenu |
| --- | --- |
| `version_format` | 2 |
| station | identifiant, nom, corps, et `diametre_m` quand son archétype nomme une fiche |
| vaisseau | identifiant, nom, immatriculation, station, et `dimensions_m` (longueur, largeur, hauteur) de sa classe |

L'outil refuse, sans écrire de fichier, avec un message nommant la cause : une station ou un vaisseau sans nom ; une station dont l'archétype ne nomme aucune fiche ; un `diametre_m` absent ou qui n'est pas un entier strictement positif ; un vaisseau sans classe, dont la classe n'a pas de fiche, ou dont les trois dimensions ne sont pas des entiers strictement positifs.

La carte refuse un fichier de monde dont la version n'est pas 2, et garde les astres : c'est le comportement déjà prévu pour un fichier inutilisable (`carte-stations-et-vaisseaux.md`, §2.2). Une station sans `diametre_m` est acceptée : elle garde son marqueur symbolique.

### 3.3 Diamètre apparent

Le diamètre apparent d'un objet est celui d'une sphère de son diamètre, à sa distance de la caméra, par la formule déjà employée pour les astres (`carte-affichage.md`, §3.3) :

- station : rayon = `diametre_m` / 2, converti en kilomètres ;
- vaisseau : rayon = la moitié de sa plus grande dimension, converti en kilomètres.

Simplification `bounding_sphere`, provisoire : la sphère de la plus grande dimension remplace la forme et l'orientation réelles, que la carte ne connaît pas. Elle sera remplacée par la forme et l'orientation du vaisseau, quand elles existeront.

Le diamètre affiché est le plus grand des deux : le diamètre symbolique du réglage d'affichage et le diamètre apparent. La forme et la couleur du marqueur ne changent pas : carré pour une station, triangle pour un vaisseau. Le libellé, le clic et le survol suivent le diamètre affiché.

### 3.4 Placement à côté d'un corps

Le décalage d'un marqueur rangé à côté d'un corps est un réglage d'affichage, pas une position ; la station reste au centre de son corps (simplification `place_at_body_centre`).

Le décalage grandit avec le disque du corps et avec le marqueur : de la moitié du dépassement du disque du corps sur son marqueur symbolique, et de la moitié du dépassement du marqueur sur son diamètre symbolique. Une station reste ainsi entièrement hors du disque de son corps, à toute distance.

Les marqueurs rangés sous un même corps ne se recouvrent pas : l'espacement d'une ligne à la suivante suit leurs diamètres affichés, avec un écart minimal réglé (`world_row_px`, puis un écart `world_gap_px`).

Un vaisseau en vol suit la même règle de diamètre, sans décalage : il est à sa position.

### 3.5 Mention permanente

La mention permanente à l'écran (`carte-affichage.md`, §3.2, point 5) est complétée : elle dit que, de près, un corps, une station et un vaisseau prennent leur taille réelle. Le texte est dans le fichier de traduction de la carte (A12) ; aucun texte n'entre dans le code.

## 4. Invariants

- `TR-I1` La carte ne lit que ses exports ; aucun nom ni identifiant du monde dans son code.
- `TR-I2` Aucun fichier du monde n'est modifié par la carte.
- `TR-I3` Le diamètre affiché d'un marqueur n'est jamais inférieur à son diamètre symbolique.
- `TR-I4` Le calcul d'un diamètre apparent ne dépend que de la distance et de la dimension déclarée ; il ne tire aucun hasard.

## 5. Critères d'acceptation

| Id | Test (une phrase) | Nature |
| --- | --- | --- |
| TR-T01 | L'export d'un monde fictif porte le `diametre_m` de chaque station dont l'archétype a une fiche, et rien pour les autres. | exemple |
| TR-T02 | L'export porte les trois dimensions de la classe de chaque vaisseau à quai. | exemple |
| TR-T03 | Chaque cause de refus du §3.2 donne son message et n'écrit aucun fichier. | négatif |
| TR-T04 | La carte refuse la version 1 et une dimension déclarée nulle ou négative, en gardant les astres. | négatif |
| TR-T05 | À toute distance, le marqueur d'une station ou d'un vaisseau vaut le plus grand de son diamètre symbolique et de son diamètre apparent. | propriété |
| TR-T06 | À toute distance, le marqueur d'une station reste entièrement hors du disque de son corps. | propriété |
| TR-T07 | Les marqueurs rangés à côté d'un même corps ne se recouvrent pas, même quand une station grandit. | propriété |
| TR-T08 | Le diamètre apparent d'un vaisseau suit sa plus grande dimension, pas la moyenne des trois. | propriété |
| TR-T09 | Une station sans `diametre_m` garde son marqueur symbolique. | propriété |
| TR-T10 | Le libellé et le clic suivent le diamètre affiché, non le symbolique. | propriété |

## 6. Contrôle à l'œil par JF

Sur Déimos, au plus près : le carré du Relais des Quais grandit jusqu'à environ 19 px et reste à côté de la lune ; le triangle de l'Aube garde sa taille. Sur Mars, rien ne change : la colonie des Serres d'Utopia n'a pas de diamètre.
