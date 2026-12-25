# Composant : orbites autour du Soleil et positions des établissements

- Statut : validée par Claude sur délégation de JF du 2026-11-24, sur les réponses de JF du 2026-12-04 (`docs/decisions/2026-12-04-navigation-vers-stations-et-astres.md`)
- Date : 2026-12-04
- Porte visée : travaux du client sous dérogation (`docs/decisions/2026-11-26-client-godot.md`, C3) ; chaîne de navigation avancée par JF le 2026-12-04
- Origine : demande de JF du 2026-12-04 (« la navigation va direct vers le centre de la planète » ; collisions avec les planètes ; vol interplanétaire ; « je souhaite que le vaisseau possède la position de toutes les stations »)
- Modifie : `specs/noyau/positions-orbitales.md`, 3.1 (« un seul niveau » : les corps forment une hiérarchie sous le Soleil) et 3.2 (nouvelles colonnes) ; `docs/decisions/2026-12-03-positions-de-la-genese.md` (établissements au centre de leur astre) ; `specs/noyau/vue-pilote.md`, 3.2 à 3.4 (le Soleil et les orbites des planètes dans `sky` ; le repère du pilote est le système)
- Suppose : `specs/noyau/positions-orbitales.md`, `specs/noyau/genese-du-monde-de-depart.md`, `specs/noyau/etats-marines-et-attitudes-de-depart.md` (positions nominales), `docs/decisions/2026-12-03-lieux-et-classes-du-depart.md` (§5)
- Source des règles : positions nominales, CHOIX FICTIFS validés par JF le 2026-12-02, le 2026-12-03 et le 2026-12-04 ; orbites, masses, rayons et rotations RÉELS, de l'export astronomique (`naifgenerickernels`, `jplsbdbqueryapi`)

## 1. Objet

Chaque établissement est placé à sa position validée : au sol à sa longitude, en orbite synchrone, ou à un point de Lagrange. Les planètes et les astéroïdes tournent autour du Soleil. Le vaisseau connaît ainsi la position de toutes les stations, et deux établissements de systèmes différents ont une distance.

Exemple : la Station capitale de Kourou est géostationnaire à 53° O, à 42 164 km du centre de la Terre, et tourne avec elle. La Station lunaire 1 est au point L1 Terre–Lune, à environ 58 000 km de la Lune, côté Terre. La Terre parcourt son orbite autour du Soleil en un an.

Hors périmètre (modules suivants de la décision) : trajectoires, évitement des astres, modes d'arrivée, vol entre deux systèmes, page PLAN.

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| positions nominales des capitales, stations, relais, colonies et habitats | `etats-marines-et-attitudes-de-depart.md` ; `2026-12-03-lieux-et-classes-du-depart.md`, §5 ; réponses de JF du 2026-12-04 |
| planètes et astéroïdes en cercles autour du Soleil, dans le plan commun | réponse de JF du 2026-12-04 |
| aucune donnée du monde dans le code ; chaque valeur porte son statut | `CLAUDE.md` |
| entiers seulement ; position calculée à la lecture, sans fait par tick | `positions-orbitales.md` |

## 3. Comportement

### 3.1 Hiérarchie des corps

Un corps tourne autour d'un autre corps, lui-même central ou en orbite : le Soleil est central ; la Terre, Mars, Cérès, Pallas, Vesta et Hygie tournent autour de lui ; la Lune, Phobos et Déimos autour de leur planète. La définition d'un corps exige que son corps central soit déjà défini ; la hiérarchie est donc sans cycle.

Le **système** d'un corps est le corps qui tourne autour du corps central racine (le Soleil), en remontant ses corps centraux : le système de la Lune est la Terre, celui de la Terre est la Terre. Un corps central sans orbite est son propre système. Dans un monde d'un seul niveau, où aucun corps ne tourne autour d'un satellite (monde de référence, mondes des tests), le système de chaque corps reste la racine, comme avant ce module : la racine y est une planète, non une étoile.

### 3.2 Données des corps

`data/catalogue/corps.json` reçoit :

- une ligne `sun`, corps central ;
- pour la Terre, Mars, Cérès, Pallas, Vesta et Hygie : `orbiter` = `sun`, avec rayon, mouvement moyen et phase initiale, calculés comme pour les lunes (`positions-orbitales.md`, 3.2) ; les éléments d'un corps publiés à une autre date sont ramenés à la date commune par leur mouvement moyen (anomalie moyenne avancée). Le plan commun autour du Soleil est l'écliptique J2000 ; les angles sont comptés depuis l'équinoxe, dans le sens du mouvement ;
- pour chaque corps, quand l'export le permet :

| Colonne | Contenu |
| --- | --- |
| `rotation_initiale` | angle du méridien d'origine dans le plan commun au temps du monde 0, en nanodegrés, de 0 inclus à 360 milliards exclu |
| `rotation_par_jour` | rotation propre en nanodegrés par jour du monde, positive dans le sens du mouvement orbital |
| `rayon_synchrone` | rayon de l'orbite dont la période égale la rotation propre, en mètres : (*GM* · *P*² / 4π²)^(1/3) |
| `distance_l1`, `distance_l2` | distance au corps des points de Lagrange L1 (vers son corps central) et L2 (à l'opposé), en mètres, racines de l'équation des points colinéaires du problème restreint, avec *μ* = *GM* du corps / (*GM* du corps + *GM* du corps central) et le rayon d'orbite |
| `parametre_gravitationnel` | *GM* du corps, en millionièmes de km³/s² (`mise-en-orbite.md`) |

Calcul de la rotation : à la date commune, angle *W* du méridien d'origine et vitesse de rotation de l'export ; dans le plan commun, angle du méridien = ascension droite du pôle + 90° + *W*. Sans méridien publié (astéroïdes), `rotation_initiale` vaut 0 et `rotation_par_jour` vient de la période de rotation.

Statut : RÉEL, sources de l'export, avec les marques provisoires de la section 4. L'outil `build_orbits.py` écrit ces colonnes et vérifie qu'elles concordent (`--plane sun` : un corps sans orbite désigne l'écliptique pour ses satellites) ; il n'est lancé ni par le noyau ni par le serveur.

Le rayon synchrone et les distances de Lagrange ne sont écrits que s'ils sont au-dessus de la surface du corps.

Le fait `space.body.defined` passe en v2 : il porte en plus `rotation_initial_ndeg` et `rotation_ndeg_per_day`, présents ensemble ; un fait sans eux reste en v1. La v3 porte en outre `gm_micro_km3_s2` (`mise-en-orbite.md`). Les deux distances de Lagrange et le rayon synchrone ne vont pas au noyau : le chargeur du monde de départ les convertit en positions d'établissements (3.3).

### 3.3 Positions des établissements

`data/monde-depart/lieux.toml` reçoit pour chaque établissement un champ `position`, l'une de trois formes :

| Forme | Champs | Établissements |
| --- | --- | --- |
| `sol` | `latitude`, `longitude` (degrés, est positif) | les capitales et colonies au sol |
| `synchrone` | `longitude` | stations géostationnaires et aréostationnaires ; habitats de la ceinture (longitude 0°) |
| `lagrange` | `point` : `L1` ou `L2` | stations lunaires (1, 3, 5 à L1 ; 2, 4 à L2) ; relais de Phobos et Déimos ; stations de la ceinture |

Les valeurs sont celles des tables validées : la position d'un établissement ne s'écrit qu'à un endroit, ce champ.

Le fait `place.body.declared` passe en v2, avec un **ancrage** :

| Champ | Contenu |
| --- | --- |
| `anchor` | `centre` (au centre du corps, comme la v1), `rotation` (tourne avec le corps) ou `alignment` (garde sa direction par rapport au corps central du corps) |
| `distance_m` | distance au centre du corps ; 0 pour `centre` |
| `angle_ndeg` | pour `rotation`, la longitude ; pour `alignment`, l'angle depuis la direction qui va du corps central au corps (0 pour L2, 180° pour L1) ; 0 pour `centre` |

Le chargeur du monde de départ traduit :

- `sol` : `rotation`, distance = rayon moyen du corps, angle = longitude ;
- `synchrone` : `rotation`, distance = `rayon_synchrone`, angle = longitude ;
- `lagrange` : `alignment`, distance = `distance_l1` ou `distance_l2`, angle = 180° ou 0°.

Dans les données du monde, l'ancrage occupe les colonnes `se_rattacher_ancrage`, `se_rattacher_distance` et `se_rattacher_angle` de la table `lieu`.

Refus du noyau (nouveaux codes) : `rotation` pour un corps sans rotation (`space_place_without_rotation`) ; `alignment` pour un corps central (`space_place_without_orbit`) ; distance négative, angle hors de [0 ; 360°[, `centre` avec une distance ou un angle non nuls, ou ancrage incomplet (`space_bad_anchor`). Une rotation propre nulle, négative ou incomplète est refusée comme une orbite mal formée (`space_bad_orbit`). Refus du chargeur : position illisible ou hors des bornes (`genesis.bad_position`), colonne absente pour la forme demandée (`genesis.position_unavailable`), corps absent de `corps.json` (`genesis.unknown_body`). Le monde de référence et les mondes des tests gardent la v1 : leurs lieux restent au centre de leur corps, et leurs scénarios sont inchangés.

### 3.4 Position et vitesse calculées

La position d'un corps dans le repère d'un de ses ancêtres est la somme des positions orbitales le long de la hiérarchie (`positions-orbitales.md`, 3.4, à chaque niveau). Celle d'un lieu ajoute, à la position de son corps, son décalage :

- `rotation` : à la distance, dans la direction d'angle `rotation_initiale` + `rotation_par_jour` × *t* / 86 400 000 + `angle_ndeg` ;
- `alignment` : à la distance, dans la direction d'angle phase du corps sur son orbite + `angle_ndeg`.

La vitesse suit les mêmes sommes : vitesse orbitale de chaque niveau, plus la vitesse du décalage qui tourne (vitesse angulaire × distance, perpendiculaire au décalage). Mêmes arrondis et mêmes fonctions trigonométriques entières que `positions-orbitales.md`.

Entre deux lieux, la distance est mesurée dans le repère de leur ancêtre commun le plus bas : de la Terre à la Lune, dans le repère de la Terre ; de la Terre à Mars, dans celui du Soleil. Le refus `travel_different_center` ne s'applique plus à la distance, sauf entre deux racines ; il reste, pour l'estimation et la trajectoire, entre deux lieux de **systèmes** différents, jusqu'au module suivant. Le refus `travel_same_body` ne vise plus que deux lieux du même corps au même ancrage : deux stations superposées au même point de Lagrange (simplification `lagrange_stacked`) ne se rejoignent pas.

### 3.5 Ce que voient le pilote et le client

- `sky` porte le Soleil et les orbites des planètes et des astéroïdes autour de lui, avec les autres corps.
- Le champ `frame` de l'image du pilote est le système du lieu ou du vol, jamais le Soleil : la Terre pour une station lunaire, comme aujourd'hui. `x_m`, `y_m` et la vitesse sont relatifs à ce corps.
- Le client place le corps du repère à l'origine, et autour de lui les corps dont il est l'ancêtre, chacun par la somme des niveaux. Il ne montre pas les autres systèmes.

## 4. Simplifications

| Simplification | Phénomène qui la remplacera |
| --- | --- |
| planètes et astéroïdes en cercles dans l'écliptique (`circular_orbit`, `common_orbital_plane`) | orbites képlériennes (module des objets enregistrés) |
| latitude ignorée : un établissement au sol est placé sur le cercle de son corps, à sa longitude (`latitude_in_plane`) ; le client incline le globe pour montrer la bonne latitude (`vue-pilote.md`, 3.5) | positions en 3D |
| équateur des corps dans le plan commun ; méridien projeté par l'ascension droite du pôle (`equator_in_plane`) | orientation réelle des corps en 3D |
| rotation des astéroïdes sans méridien publié, origine arbitraire (`unknown_orientation`) | méridien publié |
| points de Lagrange tenus exactement, sans maintien en position ni coût (`lagrange_held`) | maintien actif, calcul orbital |
| décalage de 100 km hors du plan des stations lunaires ignoré ; stations d'un même point superposées (`lagrange_stacked`) | positions en 3D et décalages propres |

Les marques sont déclarées dans les données (`provisoire`, `remplace_par`), sur les lignes de `corps.json` et dans `lieux.toml`.

## 5. Invariants

- **PE-I1.** Un lieu d'ancrage `centre` a la position de son corps, comme avant ce module : les scénarios validés des mondes de référence et de test ne changent pas.
- **PE-I2.** La position et la vitesse d'un lieu sont des fonctions déterministes du temps, sans fait ni état écrit par tick ; le rejeu les redonne à l'identique.
- **PE-I3.** Aucune valeur d'astre ni de position dans le code : tout vient de `corps.json` et de `lieux.toml`.

## 6. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| PE-T01 | 3.2 | `build_orbits.py --check` concorde avec `corps.json`, y compris le Soleil, les nouvelles orbites et les colonnes de rotation, de rayon synchrone et de Lagrange. | exemple |
| PE-T02 | 3.2 | Les valeurs calculées sont proches des valeurs connues : orbite géostationnaire à 42 164 km ± 1 km, aréostationnaire à 20 428 km ± 2 km, L1 Terre–Lune à 58 200 km ± 500 km de la Lune, L2 à 64 700 km ± 500 km. | exemple |
| PE-T03 | 3.1, 3.3 | Refus : corps central inconnu ; `rotation` sans rotation ; `alignment` sur un corps central ; ancrage mal formé. | négatif |
| PE-T04 | 3.4 | Un lieu `rotation` revient au même angle après une rotation propre ; sa vitesse est perpendiculaire à son décalage, de norme vitesse angulaire × distance. | propriété |
| PE-T05 | 3.4 | Un lieu `alignment` reste aligné avec son corps et le corps central à tout instant (L1 entre les deux, L2 au-delà). | propriété |
| PE-T06 | 3.4 | Distance entre une station terrestre et une station lunaire : mesurée dans le repère de la Terre ; entre la Terre et Mars : dans le repère du Soleil, égale à la différence des sommes. | exemple |
| PE-T07 | 3.3, PE-I1 | Le monde de référence et les tests existants donnent les mêmes faits et les mêmes positions qu'avant. | propriété |
| PE-T08 | 3.3 | Sur le monde de départ, chaque établissement a une position conforme à sa forme ; Kourou est à 42 164 km du centre de la Terre et à 53° O. | exemple |
| PE-T09 | 3.5 | `sky` contient le Soleil et l'orbite de la Terre ; `frame` vaut le système ; le client place le corps du repère à l'origine et la Lune à sa distance. | exemple |
| PE-T10 | PE-I2 | Rejeu du monde de départ : mêmes positions à un instant donné. | propriété |

## 7. Cas limites

- Rayon synchrone sous la surface (rotation très rapide d'un petit corps) : l'outil n'écrit pas la colonne ; le chargeur refuse alors une position `synchrone` (`genesis.position_unavailable`). Aucun cas parmi les établissements.
- Point de Lagrange sous la surface du corps (petite lune) : même traitement ; les relais de Phobos (L1 à 16,6 km du centre, rayon moyen 11 km) et de Déimos sont au-dessus.
- Un établissement `sol` d'un corps sans rotation : refusé par le chargeur (`genesis.position_unavailable`).

## 8. Choix techniques (tranchés par Claude, signalés)

- **Préfixe** PE (positions des établissements).
- **Les rayons et distances de Lagrange restent hors du noyau** : seul le chargeur les lit, pour ne transmettre au noyau qu'un ancrage, une distance et un angle.
- **Versions** : `space.body.defined` et `place.body.declared` passent en v2 ; la version d'un fait suit la présence des champs nouveaux, la v1 reste lue et écrite pour les faits sans eux.
- **Type** `PlaceAnchor` : `Anchor` désigne déjà l'ancrage d'une dissipation.
- **Système d'un monde d'un seul niveau** (3.1) : la racine, pour que le monde de référence et les mondes de test gardent leurs faits et leurs scénarios.
- **PO-T05** compte deux corps lus par lieu (le corps et son corps central) au lieu d'un ; la propriété vérifiée, l'indépendance du nombre de corps, est inchangée. **PO-T09** perd le cas « corps central lui-même en orbite », désormais accepté.
- **Degrés** du chargeur lus par leur écriture décimale, sans calcul flottant.
- **Client** : un système garde son orbite à part (`system_centre`) et reste l'origine de son repère.
- **Origine des angles autour du Soleil** : l'équinoxe J2000, pour que le plan commun du Soleil soit l'écliptique.

## 9. Questions ouvertes

Aucune.

## 10. Sources

Export astronomique : `naifgenerickernels` (orbites, rotations, rayons, *GM* des planètes et des lunes) et `jplsbdbqueryapi` (orbites, *GM* et périodes des astéroïdes), clés existantes de `docs/sources.bib`.
