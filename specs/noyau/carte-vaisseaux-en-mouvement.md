# Composant : vaisseaux en mouvement et suivi sur la carte (outil de développement)

- Statut : validée par JF le 2026-11-28
- Code : fait le 2026-11-29 (VM-T01 à T11)
- Date : 2026-11-28
- Porte visée : aucune (travail anticipé, comme la carte)
- Décision servie : `docs/decisions/2026-11-28-prehistoire-sans-graines.md` (acceptée)
- Suppose `specs/noyau/trajectoire-a-bascule-libre.md`, codée avant elle
- Complétée par : `specs/noyau/carte-tailles-reelles.md` (taille réelle d'un vaisseau en vol)
- Complète `specs/noyau/carte-stations-et-vaisseaux.md`, `specs/noyau/carte-tableau-de-bord.md`, `specs/noyau/prehistoire-histoire-et-carte.md` et `specs/noyau/vol-et-carburant.md`
- Origine : demande de JF du 2026-11-28 (vaisseaux en mouvement et suivi des événements) ; réponses du même jour à des questions fermées
- Remplacé en partie par : `specs/noyau/carte-monde-de-depart.md` (§2.3 : vaisseaux à quai comptés et non dessinés, sauf le vaisseau sélectionné ; liste repliée par station)

## 1. Objet

La carte rejoue les vols de l'histoire : on voit chaque vaisseau avancer sur son trajet, on le suit, on retrouve ses faits et les étapes de ses escales. L'outil montre la vérité du monde ; il n'est jamais une surface de jeu.

| Choix de JF | Contenu |
| --- | --- |
| dessin d'un vol | marqueur et trajet ; la fiche donne destination, vitesse et heure d'arrivée |
| suivi | caméra qui suit ; faits de l'objet choisi ; départ précédent et suivant ; étapes réelles d'escale |
| approche | seules les étapes que le moteur simule ; la machine d'approche aura sa propre spécification |
| tailles réelles des vaisseaux et des stations | faites par `specs/noyau/carte-tailles-reelles.md` (2026-11-30) |
| trajectoire | les points donnés par le noyau, courbe comprise (menée avec la trajectoire à bascule libre) |

Hors périmètre : ralenti automatique ; machine d'approche et contrôle des stations ; dessin d'un vaisseau à la dérive ou parti de la dérive (sa fiche le dit) ; monde calculé pendant qu'on le regarde. Les tailles des vaisseaux et des stations sont traitées par `specs/noyau/carte-tailles-reelles.md`.

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| A7 (en partie : simulation sans interface) | `docs/architecture.md` §12 |
| A12 | `docs/decisions/2026-11-20-internationalisation.md` |
| la carte lit des fichiers, sans connexion | `docs/decisions/2026-11-26-carte-3d-et-priorites.md`, D1 |
| amarrage automatique et immédiat | `docs/decisions/2026-11-28-arrivee-et-amarrage.md` |

## 3. Comportement

### 3.1 Progression d'un vol (noyau)

Le noyau répond à une requête de plus, sans écrire de fait : la **progression** d'un vaisseau à une heure donnée.

| Résultat | Contenu |
| --- | --- |
| vaisseau en vol | station de départ (absente pour un départ depuis la dérive), destination, heure de départ, bascule, heure d'arrivée prévue, heure de fin (arrivée ou panne), panne prévue ou non, points de départ et d'arrivée prévue (m), position (m) et vitesse (mm/s) à l'heure demandée |
| autre état | rien |

Constat fait au code (précision de Claude du 2026-11-29, par délégation de JF) : le moteur n'ouvre aucun vol depuis la dérive. La station de départ est donc toujours présente ; les mentions « ou aucune » et « parti de la dérive » de cette spécification n'ont pas d'objet.

Position et vitesse sont celles de `specs/noyau/trajectoire-a-bascule-libre.md`, section 3.3, avec les mêmes règles d'heure et les mêmes refus que ses autres requêtes. La relecture d'un FactLog répond de même.

### 3.2 Fichier d'histoire, version 3

Le lanceur ajoute, tout déduit du FactLog et des réponses du noyau :

| Partie | Contenu |
| --- | --- |
| par vaisseau, `vols` | un vol par départ : heures de départ, de bascule, d'arrivée prévue et de fin, station de départ ou aucune, destination, panne ou non, points de départ et d'arrivée prévue ; des **points** |
| point d'un vol | heure, position, vitesse, tels que le noyau les donne |
| par fait, `vaisseau` | le vaisseau concerné, ou aucun |
| par fait, `etape` | absent, ou : genre, station, et selon le genre bien et quantité |

Les points d'un vol sont pris à intervalles égaux entre le départ et la fin : 16 intervalles (réglage de l'outil), bornes comprises, auxquels s'ajoute la bascule. Un vol qui dépasse la fin de l'histoire a un dernier point à cette fin et aucun au-delà.

Le **vaisseau concerné** par un fait est celui qu'il nomme, à défaut celui qui porte le caisson qu'il nomme, à défaut celui du fait qui l'a causé.

| Genre d'étape | Fait | Station |
| --- | --- | --- |
| départ | destination programmée suivie d'un vol | quittée, ou aucune |
| arrivée | arrivée | destination |
| amarrage | amarrage | de l'amarrage |
| déchargement | caisson déchargé (bien, quantité) | où il est déchargé |
| chargement | caisson acheté (bien, quantité) | vendeuse |
| plein | plein (quantité) | du plein |
| panne | panne sèche | aucune |

La carte refuse la version 2. Elle refuse aussi, en gardant le reste, un vol ou une étape qui cite une station ou un bien absents du fichier, des heures de vols ou de points hors ordre ou hors de l'histoire, et un vol dont les points de départ et d'arrivée se confondent.

### 3.3 Carte : vaisseaux à la date affichée

Avec une histoire chargée, les vaisseaux suivent la date affichée, au lieu de l'état initial.

| Situation à la date | Dessin |
| --- | --- |
| à quai | marqueur sous sa station, comme aujourd'hui |
| en vol | marqueur sur le trajet, sans décalage, jamais masqué par un astre ; trajet tracé, partie parcourue et partie restante de couleurs différentes |
| arrivé, pas encore amarré | à sa destination, comme à quai |
| à la dérive, ou parti de la dérive | aucun marqueur ; la fiche le dit |
| hors de l'histoire | aucun vaisseau ; les stations restent |

Le noyau place ses points dans son plan commun, que la carte ne dessine pas : ses lunes ont leurs propres plans et leurs ellipses. Chaque point est donc repéré par rapport à la **corde** du noyau, du point de départ *D* au point d'arrivée prévue *A* : *point = D + α (A − D) + β n × (A − D)*, *n* étant la normale du plan commun. La carte reporte *α* et *β* sur sa propre corde, entre le lieu de départ à l'heure du départ et le lieu d'arrivée à l'heure d'arrivée prévue, comptés depuis leur corps central commun, qu'elle replace à la date affichée ; sa normale est celle de l'orbite d'une des deux lunes du trajet, la destination s'il y en a deux, redressée perpendiculairement à la corde. Le départ et l'arrivée tombent ainsi exactement sur les marqueurs ; entre les deux, l'écart au noyau est celui des deux modèles d'orbite.

Le **trajet dessiné** est la ligne brisée qui joint les points ; entre deux points, position et vitesse sont interpolées en ligne droite. Un vol qui finit en panne s'arrête à son dernier point.

Un clic sur un marqueur en vol sélectionne le vaisseau. La case « stations et vaisseaux » masque aussi les trajets. La liste ne change pas.

### 3.4 Carte : suivi

| Élément | Comportement |
| --- | --- |
| caméra | un vaisseau sélectionné reste au centre, à quai comme en vol ; le zoom et la rotation restent libres ; sélectionner un autre objet met fin au suivi. À la sélection d'un vaisseau en vol, la distance est réglée pour montrer le trajet |
| faits de l'objet | case « objet choisi seulement » dans le fil : seuls restent les faits de la station ou du vaisseau sélectionné, en plus des autres filtres ; sans objet choisi, la case est inactive et sans effet. Case cochée, un clic sur un fait place la date sans changer la sélection |
| départ précédent, suivant | deux boutons de la fiche du vaisseau : mettent en pause et placent la date au départ le plus proche, strictement avant ou après ; inactifs sans un tel départ ; la sélection ne change pas |

### 3.5 Fiche du vaisseau

Ajouts au tableau de bord (`specs/noyau/carte-tableau-de-bord.md`, §3.4) :

| Tuile | Contenu |
| --- | --- |
| vol, seulement en vol | station de départ et heure ; destination (un clic la sélectionne) ; vitesse en km/s ; date et heure de bascule, puis d'arrivée ou de panne ; distance à vol d'oiseau jusqu'au point d'arrivée |
| étapes | les 12 dernières étapes (réglage) à la date affichée ou avant, la plus récente en haut : date, heure, genre, station, bien et quantité s'il y en a |

La tuile « étapes » porte la mention « amarrage immédiat, sans contrôle d'approche (provisoire) ».

### 3.6 Libellés et réglages

Les genres d'étape et les textes nouveaux sont dans le fichier `.po` de la carte. Couleurs et épaisseur du trajet, nombre d'étapes montrées : `display_settings.json`, DÉCISION DE CONCEPTION.

## 4. Simplifications

Aucune n'est ajoutée au monde. La fiche d'un vaisseau en vol montre celles qu'elle donne à voir : `bodies_not_avoided`, `central_gravity_ignored`, `constant_acceleration`, `instant_docking`, `place_at_body_centre`, `surface_landing_ignored`. Conséquence visible : un vol qui part de la colonie commence au centre de Mars et reste environ un quart d'heure à l'intérieur du globe.

## 5. Invariants

- **VM-I1** La carte ne calcule aucune conséquence : aux calculs de `carte-tableau-de-bord.md` (TB-I1) s'ajoutent seulement l'interpolation entre deux points d'un vol, le report sur sa corde et la distance à vol d'oiseau.
- **VM-I2** Chaque point d'un vol est la réponse du noyau à cette heure.
- **VM-I3** Aucun nom ni identifiant du monde dans le code du lanceur ni de la carte, hors les types de faits que le lanceur lit.

## 6. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| VM-T01 | 3.1 | À des heures tirées au hasard, la progression concorde avec la position que donne le noyau ; hors vol, elle est vide ; même racine, mêmes réponses. | propriété |
| VM-T02 | 3.2, VM-I2 | Sur le monde de référence, chaque départ donne un vol, et chaque point égale la réponse du noyau, fin de l'histoire comprise. | propriété |
| VM-T03 | 3.2 | Chaque fait a le vaisseau concerné attendu, et les étapes sont exactement celles de la table, panne comprise sur un monde fictif. | propriété |
| VM-T04 | 3.2 | La version 2 et chaque cause de refus donnent leur message et gardent le reste. | négatif |
| VM-T05 | 3.3 | À des dates tirées au hasard, chaque vaisseau est à sa station, à sa place sur le trajet ou absent, selon la table, le corps central étant en mouvement ; le trajet commence et finit sur les marqueurs des deux lieux. | propriété |
| VM-T06 | 3.3 | Chaque vaisseau en vol a son trajet, partagé à son marqueur ; le filtre le masque ; un clic sélectionne le vaisseau. | exemple |
| VM-T07 | 3.4 | La caméra reste sur le vaisseau suivi à quai et en vol, et le suivi cesse avec une autre sélection. | propriété |
| VM-T08 | 3.4 | Case cochée, le fil contient exactement les faits de l'objet choisi qui passent les autres filtres, et un clic garde la sélection. | propriété |
| VM-T09 | 3.4 | Les boutons placent la date au départ précédent ou suivant, et sont inactifs aux bouts. | propriété |
| VM-T10 | 3.5 | À des dates tirées au hasard, les tuiles « vol » et « étapes » montrent les valeurs attendues. | propriété |
| VM-T11 | 3.6 | Chaque genre d'étape a son libellé. | propriété |

## 7. Contrôle à l'œil par JF

```bash
cargo run --release -p observer --bin prehistory -- --data . --from-files
python3 tools/build_map_world.py
godot --path tools/system_map -- --export "$PWD/data/astronomy/map_export.json" --world "$PWD/data/astronomy/map_world.json"
```

Sélectionner la Navette, cliquer « départ suivant », lancer la lecture à 100 fois le temps réel : elle quitte Mars, rejoint le Relais des Quais sur Deimos en 31 secondes environ, s'amarre et décharge.

## 8. Termes à ajouter au glossaire avec le code

progression d'un vol (`flight progress`), trajet dessiné (`flight track`), étape d'escale (`call step`), suivi (`follow`).

## 9. Sources

Aucune : l'outil ne porte ni règle de jeu ni technique à justifier.
