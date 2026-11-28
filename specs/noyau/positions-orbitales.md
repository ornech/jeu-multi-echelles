# Composant du noyau : positions orbitales et durée d'un trajet

- Statut : proposée, à valider par JF
- Date : 2026-11-28
- Porte visée : aucune en propre ; préalable au transport de marchandises
- Met en œuvre `docs/decisions/2026-11-28-cadrage-du-transport.md` (proposée) ; `docs/decisions/2026-11-27-positions-au-temps-zero.md` et `docs/decisions/2026-11-25-acceleration-des-vaisseaux.md` (acceptées)
- Répond en partie à `specs/cas-usage/C12-navigation-et-objets-mobiles.md` (Q1, Q3)

## 1. Objet

Dire, à tout instant du monde, où se trouve un lieu porté par une lune, et combien de temps dure un trajet à poussée continue vers un lieu qui se déplace pendant le trajet.

Premier usage : la station B1 sur Deimos et la future seconde station sur Phobos.

Hors périmètre : orbites elliptiques ; corps qui tournent autour d'autres corps centraux, et trajets entre deux corps centraux ; position d'un vaisseau en vol ; faits de départ et d'arrivée ; carburant ; transport ; ce qu'un personnage sait des positions ; envoi au client ; la carte.

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| noyau déterministe, sans flottant ni dépendance à `std` | `CLAUDE.md` ; `specs/noyau/outillage-du-depot.md`, SD-I3 ; `docs/decisions/2026-11-21-noyau-no-std.md` |
| aucune donnée du monde dans le code | `docs/decisions/2026-11-22-aucune-donnee-du-monde-dans-le-code.md` |
| positions au temps du monde 0 | `docs/decisions/2026-11-27-positions-au-temps-zero.md` |
| durée t = 2 √(d / a) | `docs/decisions/2026-11-25-acceleration-des-vaisseaux.md` |
| position à la demande, sans fait ni mise à jour par tick, évaluée à l'arrivée | C12-T01, T02, T04, T06 |
| statut de chaque valeur, simplifications marquées | `CLAUDE.md` |

## 3. Comportement

### 3.1 Données

Un **corps céleste** est soit un corps central, sans orbite, soit un corps en orbite autour d'un corps central. Un seul niveau : un corps central ne tourne autour de rien.

Fichier `data/catalogue/corps.json`, une ligne par corps :

| Champ | Contenu | Corps central |
| --- | --- | --- |
| `id` | identifiant, celui de l'export astronomique | oui |
| `designation` | clé de libellé (A12) | oui |
| `orbiter` | identifiant du corps central | absent |
| `rayon_d_orbite` | mètres | absent |
| `mouvement_moyen` | nanodegrés par jour du monde | absent |
| `phase_initiale` | nanodegrés au temps du monde 0, de 0 inclus à 360 milliards exclu | absent |
| `statut`, `source` | pour toutes les valeurs de la ligne | oui |
| `provisoire`, `remplace_par` | simplifications et phénomènes remplaçants (section 3.7) | absents |

Un jour du monde vaut 86 400 000 ms.

`data/monde-reference/lieu.json` reçoit la colonne facultative `se_rattacher` : le corps qui porte le lieu. La station B1 (lieu 1) est rattachée à `deimos`. Le lieu que constitue l'Aube n'est pas rattaché.

Le modèle de données reçoit une vue 11, `11-positions.mcd` : entité CORPS, association ORBITER (corps 0,1 ; corps central 0,N) et association SE_RATTACHER (lieu 0,1 ; corps 0,N). Les schémas de table, la définition SQL et les contrôles du chargeur en sont déduits comme pour les autres tables.

### 3.2 Valeurs de départ

Tirées de l'export astronomique, dont les éléments des deux lunes sont à la date commune du temps du monde 0.

| Corps | Orbite autour de | Rayon (m) | Mouvement moyen (ndeg/jour) | Phase initiale (ndeg) |
| --- | --- | --- | --- | --- |
| `mars` | corps central | — | — | — |
| `phobos` | `mars` | 9 378 562 | 1 127 970 594 380 | 42 245 105 582 |
| `deimos` | `mars` | 23 458 413 | 285 137 431 840 | 197 050 705 314 |

Calcul :

1. Rayon : demi-grand axe de l'export, arrondi au mètre.
2. Mouvement moyen : celui de l'export, arrondi au nanodegré par jour.
3. Phase initiale : position elliptique du corps à la date commune, projetée sur le plan de l'orbite de Deimos ; angle compté depuis le nœud ascendant de cette orbite sur l'écliptique J2000, dans le sens du mouvement.

Un outil de développement, `build_orbits.py`, calcule ces lignes depuis l'export et vérifie sur demande que le fichier concorde. Il n'est pas lancé par le noyau ni par le serveur.

Statut proposé : RÉEL, source `naifgenerickernels`, avec la marque provisoire. Points à confirmer : section 7.

Constats sur ces valeurs :

- au temps 0, l'écart angulaire des deux lunes est d'environ 155° : la ligne droite entre elles traverse Mars ;
- le mouvement moyen de Phobos dans l'export (élément instantané à la date commune) est d'environ 1 127,97° par jour ; sa période de rotation, dans le même export, correspond à 1 128,84° par jour. Pour Deimos, 285,14° contre 285,16°. L'écart au ciel réel grandit donc avec le temps, surtout pour Phobos.

### 3.3 Faits

| Type | Champs | Nature, émetteur |
| --- | --- | --- |
| `space.body.defined` | corps, désignation, motif de création ; pour un corps en orbite : corps central, rayon, mouvement moyen, phase initiale | définition, amorçage |
| `place.body.declared` | lieu, corps | `world`, moteur du monde (état initial, scénario) |

Version 1, avec leur schéma. Ordre d'amorçage : les corps avec les définitions du catalogue, corps centraux d'abord puis par identifiant ; les rattachements après la création des lieux, par identifiant de lieu.

Les corps et les rattachements font partie de l'état et de l'instantané. En production, seul l'amorçage les déclare. Un rattachement ne change pas.

### 3.4 Position

Au temps du monde *t* (en ms, positif ou nul), un corps en orbite a pour angle :

    angle = (phase initiale + mouvement moyen × t / 86 400 000) modulo 360 milliards

Le produit et le quotient sont entiers, sur 128 bits. La position est le point (x, y) = (R cos angle, R sin angle), en mètres, dans le plan commun, centré sur le corps central.

La position d'un lieu rattaché est celle de son corps.

La position est calculée à la lecture. Elle n'écrit aucun fait, ne modifie pas l'état et ne se calcule que pour le corps demandé.

### 3.5 Distance

La distance entre deux lieux de même corps central, à un instant, est la longueur du segment entre leurs positions, en mètres entiers.

La longueur d'un trajet est produite par une seule fonction : cette distance, entre le lieu de départ pris à l'heure du départ et le lieu d'arrivée pris à l'heure d'arrivée. Remplacer cette fonction (contournement d'un corps) ne change rien à la section 3.6.

### 3.6 Durée d'un trajet

Entrées : lieu de départ, lieu d'arrivée, heure de départ (ms), accélération (millimètres par seconde carrée, entier positif). L'accélération est donnée par l'appelant : ce composant n'en fixe aucune valeur.

Le lieu d'arrivée se déplace pendant le trajet. La durée se calcule par reprises successives :

1. Arrivée supposée *A₀* = heure de départ.
2. Longueur *dₖ* entre le départ (à l'heure de départ) et l'arrivée (à *Aₖ*).
3. Durée = √(4 × 10⁹ × *dₖ* / accélération), en ms, arrondie vers le haut.
4. *Aₖ₊₁* = heure de départ + durée.
5. Si *Aₖ₊₁* et *Aₖ* diffèrent d'au plus 10 ms, le résultat est cette durée, *Aₖ₊₁* et *dₖ*. Sinon, reprendre au point 2.

Au plus 64 reprises ; au-delà, refus. Le seuil de 10 ms absorbe les arrondis : à 1 ms, certains départs à 981 mm/s² oscillent sans fin. Avec les valeurs de départ et ce seuil, un calcul d'essai sur des départs tirés au hasard converge en 8 reprises au plus à 9 810 mm/s², 13 à 2 943 et moins de 30 à 981 ; à 98, certains départs ne convergent pas.

Le résultat est une **estimation** : la demander n'écrit aucun fait.

### 3.7 Simplifications provisoires

| Identifiant | Simplification | Phénomène qui la remplacera |
| --- | --- | --- |
| `circular_orbit` | cercle parcouru à vitesse constante | orbite à deux corps (ellipse), puis éphémérides |
| `common_orbital_plane` | toutes les orbites d'un corps central dans un même plan | orientation propre de chaque orbite |
| `place_at_body_centre` | un lieu rattaché est au centre de son corps | position au sol ou en orbite |
| `straight_path` | trajet en ligne droite, même à travers un corps | contournement |
| `endpoint_velocity_ignored` | vitesses des deux lieux ignorées au départ et à l'arrivée | accord des vitesses |
| `central_gravity_ignored` | gravité du corps central ignorée | trajectoire sous gravité |

Les deux premières figurent dans les données des corps. Les quatre autres tiennent au calcul : elles sont déclarées ici et par l'étiquette `@simplification` des scénarios.

### 3.8 Refus

| Code | Cas |
| --- | --- |
| `space_body_exists` | corps défini deux fois |
| `space_unknown_center` | corps central non défini, ou lui-même en orbite |
| `space_bad_orbit` | orbite incomplète, rayon ou mouvement moyen nul ou négatif, phase hors de ses bornes |
| `space_unknown_place` | rattachement d'un lieu non créé, ou calcul sur un lieu inconnu |
| `space_unknown_body` | rattachement à un corps non défini |
| `space_central_body` | rattachement à un corps central |
| `space_place_attached` | second rattachement d'un lieu |
| `travel_unattached_place` | calcul sur un lieu non rattaché |
| `travel_same_body` | départ et arrivée sur le même corps |
| `travel_different_center` | deux corps centraux différents |
| `travel_bad_time` | temps négatif |
| `travel_bad_acceleration` | accélération nulle ou négative |
| `travel_not_converged` | 64 reprises sans convergence |

Un résultat qui ne tient pas sur 64 bits est l'erreur `depassement`. Un refus laisse l'état inchangé ; à l'amorçage, il annule le lancement entier.

### 3.9 Précision

Les références sont le calcul du cercle à partir des valeurs entières stockées, sans arrondi intermédiaire et à convergence complète, fait hors du noyau et figé dans les tests.

| Grandeur | Écart maximal à la référence |
| --- | --- |
| chaque coordonnée d'une position | 10 m |
| distance | 20 m |
| durée, à 981 mm/s² ou plus | 20 ms |

Ces écarts valent pour des temps de 0 à 100 ans du monde. Au-delà, le calcul reste défini et déterministe, sans précision promise. La fidélité au ciel réel n'est pas une exigence.

La méthode de calcul du cosinus, du sinus et de la racine est libre, entière, sans bibliothèque nouvelle.

### 3.10 Valeurs de contrôle

Calculées le 2026-11-28 hors du noyau, à partir des valeurs de la section 3.2. Lune de B1 : `deimos` ; second lieu, créé par le scénario : `phobos`.

| Temps du monde (ms) | Distance (m) |
| --- | --- |
| 0 | 32 193 291 |
| 3 600 000 | 29 260 544 |
| 86 400 000 | 16 278 538 |
| 31 557 600 000 | 28 083 750 |

| Départ | Heure (ms) | Durée à 9 810 mm/s² (ms) |
| --- | --- | --- |
| Deimos vers Phobos | 0 | 3 388 389 |
| Deimos vers Phobos | 3 600 000 | 3 100 555 |
| Deimos vers Phobos | 86 400 000 | 2 396 139 |
| Phobos vers Deimos | 0 | 3 649 294 |

Sur dix heures et quart de départs, les durées vont de 39,9 à 61,0 minutes du monde.

### 3.11 Vocabulaire

À ajouter au glossaire avant le code.

| Français | Anglais |
| --- | --- |
| corps céleste (déjà au glossaire pour la carte, étendu au noyau) | `body` |
| corps central (sans orbite, centre des orbites de ses lunes) | `central body` |
| orbite circulaire (rayon, mouvement moyen, phase initiale) | `circular orbit` |
| rattachement d'un lieu à un corps | `place attachment` |
| point du plan commun (position d'un corps à un instant) | `orbital point` |
| estimation de trajet (durée, heure d'arrivée, longueur) | `travel estimate` |

`PositionView` (le lieu où se trouve un personnage) ne change pas et ne désigne pas une position orbitale.

## 4. Invariants

- **PO-I1** Une position ne dépend que de la définition du corps et du temps.
- **PO-I2** Lire une position, une distance ou une estimation ne change ni l'état ni le FactLog.
- **PO-I3** Les mêmes entrées donnent les mêmes entiers, quels que soient la machine, le profil de compilation et l'ordre des lectures.
- **PO-I4** Aucun calcul ne parcourt les corps non demandés.
- **PO-I5** Aucune valeur d'un corps, d'une orbite ou d'une accélération n'est écrite dans le code.
- **PO-I6** Un lieu a au plus un rattachement.
- **PO-I7** L'heure d'arrivée d'une estimation est cohérente : la longueur est prise à au plus 10 ms de cette heure.

## 5. Critères d'acceptation

| Identifiant | Invariant ou section | Critère | Genre |
| --- | --- | --- | --- |
| PO-T01 | 3.4, 3.9 | Aux temps de la section 3.10 et sur des temps tirés au hasard jusqu'à 100 ans, positions et distances s'écartent des références de moins que les bornes. | propriété |
| PO-T02 | 3.4 | Au bout d'un tour entier, à la milliseconde près, un corps revient à moins de 10 m de son point initial. | propriété |
| PO-T03 | PO-I3 | Les mêmes lectures dans des ordres différents, en debug et en release, donnent les mêmes entiers, comparés à des valeurs figées. | métamorphique |
| PO-T04 | PO-I2 | Après des milliers de lectures, les octets du FactLog et de l'instantané sont inchangés. | métamorphique |
| PO-T05 | PO-I4 | Avec mille corps définis, le résultat et le nombre de corps consultés pour une lecture sont ceux d'un monde à trois corps. | propriété |
| PO-T06 | 3.6, 3.10 | Les durées de contrôle sont retrouvées à 20 ms près. | exemple |
| PO-T07 | PO-I7 | Sur des départs tirés au hasard à 981, 2 943, 9 810 et 29 430 mm/s², chacun converge ; la formule appliquée à la longueur rendue redonne la durée, et la longueur est la distance à une heure distante d'au plus 10 ms de l'arrivée. | propriété |
| PO-T08 | 3.6 | Un départ qui ne converge pas est refusé après 64 reprises. | négatif |
| PO-T09 | 3.8 | Chaque code de refus est obtenu, l'état restant inchangé. | négatif |
| PO-T10 | 3.3 | Rejeu complet et rejeu depuis un instantané redonnent corps, rattachements et estimations. | métamorphique |
| PO-T11 | 3.1, 3.2 | Le monde de référence charge les trois corps et rattache B1 à Deimos ; une ligne sans statut est refusée. | exemple |
| PO-T12 | 3.2 | La vérification de `build_orbits.py` réussit sur le fichier livré et échoue si une valeur est modifiée. | négatif |
| PO-T13 | 3.2 | Les positions au temps 0 diffèrent des positions elliptiques projetées de l'export de moins de 2 % du rayon d'orbite. | propriété |

PO-T12 et PO-T13 lisent l'export, absent du dépôt : ils s'exécutent là où il est présent et signalent leur omission ailleurs (section 7, Q2).

### Scénarios visés

À écrire en Gherkin après validation, avec l'étiquette `@simplification`.

| Identifiant | Scénario |
| --- | --- |
| PO-S1 | La distance entre la station B1 et une station sur Phobos change d'une heure à l'autre. |
| PO-S2 | La durée d'un trajet tient compte de l'endroit où sera la destination à l'arrivée. |
| PO-S3 | Une accélération plus faible allonge le trajet. |
| PO-S4 | Un trajet reste possible quand la ligne droite traverse Mars. |
| PO-S5 | Un trajet vers un lieu non rattaché est refusé. |

## 6. Cas limites

| Cas | Comportement |
| --- | --- |
| deux lieux sur le même corps | distance nulle ; estimation refusée (`travel_same_body`) |
| temps très grand | angle calculé sans débordement ; précision non promise au-delà de 100 ans |
| accélération très grande | durée d'au moins 1 ms tant que la longueur n'est pas nulle |
| longueur nulle entre deux corps différents | durée nulle ; aucune collision n'est calculée |
| arrivée au-delà de 64 bits | `depassement` |
| monde sans aucun corps | rien ne change au lancement |

## 7. Questions ouvertes

| N° | Question | Proposition | Bloque |
| --- | --- | --- | --- |
| Q1 | La durée d'un trajet est-elle un calcul du noyau ou une règle de `regles/` (`docs/decisions/2026-11-22-constitution-et-frontiere-des-regles.md`, R3) ? | calcul du noyau : géométrie et mécanique du cadre ; la forme de calcul des règles n'a ni racine ni répétition | le code |
| Q2 | Les valeurs de la section 3.2 viennent de données dont la licence n'est pas établie, tenues hors du dépôt (`docs/decisions/2026-11-26-donnees-astronomiques-de-reference.md`, §5). Peut-on les ajouter au dépôt ? | à trancher par JF | les données et les tests |
| Q3 | Plan commun, phase initiale, mouvement moyen et statut de la section 3.2 | comme écrits | les données |
| Q4 | Fichier et vue du modèle de données de la section 3.1 | comme écrits, sur le modèle existant | les données |

Choix techniques tranchés par Claude, à signaler : bornes de précision, seuil de 10 ms, 64 reprises, arrondi de la durée vers le haut, codes de refus, noms des faits.

## 8. Sources

- Valeurs des orbites : [@naifgenerickernels] (statut a-verifier), par l'export de `specs/noyau/import-astronomique.md`.
- Calculs : composant technique ; la formule de durée vient de la décision d'accélération.
