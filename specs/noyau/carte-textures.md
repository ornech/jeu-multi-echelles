# Composant : rotation et textures des astres sur la carte (outil de développement)

- Statut : validée par JF le 2026-11-30 ; le même jour, à sa demande, premier temps limité aux huit planètes pour les cartes réelles (§3.3)
- Date : 2026-11-30
- Porte visée : aucune (lot 1, travail anticipé)
- Complète `specs/noyau/carte-affichage.md` (§1, textures et rotation jusqu'ici hors périmètre ; §3.3, taille réelle) et `specs/noyau/import-astronomique.md` (§3.4 et §3.6, rotation)
- Origine : `docs/decisions/2026-11-30-bases-au-sol-3d-et-textures.md` (acceptée) ; réponses de JF du 2026-11-30

## 1. Objet

Un astre dessiné à sa taille réelle montre sa surface, orientée et tournant avec la date. Les planètes et les grosses lunes montrent une carte réelle quand un fichier est disponible ; les autres astres montrent une surface générique, annoncée comme inventée.

Exemple : au plus près de Mars, la carte montre sa surface ; avancer de six heures fait tourner la planète d'environ 88°.

Hors périmètre : noyau, serveur et client ; bases au sol ; relief et formes réelles ; anneaux ; nuages ; face nocturne de la Terre ; atmosphères ; textures des stations et des vaisseaux.

## 2. Exigences couvertes

| Exigence | Critères |
| --- | --- |
| orientation et rotation exportées | TX-T01, TX-T02 |
| orientation d'un astre à la date affichée | TX-T03, TX-T04 |
| choix de la surface de chaque astre | TX-T05, TX-T06 |
| surfaces génériques | TX-T07 |
| dessin d'un disque texturé | TX-T08, TX-T09 |
| éclairage | TX-T11 |
| fiche : origine, statut, crédit | TX-T10 |

## 3. Comportement

### 3.1 Export au format 4

Pour un corps dont `pck00011.tpc` donne le pôle et le méridien d'origine, le champ `rotation` ajoute trois listes de coefficients, reprises telles quelles (termes absents : zéro) :

| Champ | Variable du fichier | Unité de temps |
| --- | --- | --- |
| `pole_ra_deg` | `BODY<code>_POLE_RA` | siècle de 36 525 jours depuis J2000 |
| `pole_dec_deg` | `BODY<code>_POLE_DEC` | idem |
| `meridian_deg` | `BODY<code>_PM` | jour depuis J2000 |

Les trois champs sont présents ensemble ou absents ensemble. `period_hours` ne change pas. Les petits corps tirés de la base JPL ne reçoivent que leur période, comme aujourd'hui. `version_format` passe à 4 ; la carte refuse les autres.

Simplification `periodic_rotation_terms_ignored` : les termes périodiques (`NUT_PREC`) sont ignorés, ce qui écarte la Lune de plusieurs degrés ; remplacée par le modèle complet de l'IAU.

### 3.2 Orientation à la date affichée

Avec *d* en jours et *T* en siècles depuis le jour julien 2 451 545,0 (TDB), α et δ du pôle et l'angle W sont les polynômes de la section 3.1. La matrice du repère du corps vers le repère équatorial est Rz(α + 90°) · Rx(90° − δ) · Rz(W), puis la carte la tourne dans l'écliptique J2000 avec l'obliquité de l'export.

Coordonnées sur l'astre : latitude planétocentrique, longitude comptée **vers l'est** de 0 à 360° (DÉCISION DE CONCEPTION).

Un corps sans les trois champs a son axe vers le nord de l'écliptique et ne tourne pas : simplification `unknown_orientation`, remplacée par un pôle et un méridien publiés.

### 3.3 Choix de la surface

Un fichier `textures.json` du projet de la carte associe un identifiant de corps à une carte réelle : nom du fichier, empreinte SHA-256, longitude au centre de l'image, clé de `docs/sources.bib`, licence, crédit, statut et, le cas échéant, simplification.

| Cas, dans cet ordre | Surface |
| --- | --- |
| entrée dont le fichier est présent et d'empreinte juste | carte réelle |
| petit corps ou satellite, sans carte réelle utilisable | surface générique |
| étoile ou planète sans carte réelle utilisable | couleur unie du marqueur |

Un fichier absent ou d'empreinte fausse ne bloque rien : la fiche le dit.

Les images réelles sont placées dans `data/textures/`, hors du dépôt. Visées : le Soleil, les huit planètes, Pluton, la Lune et les lunes de rayon moyen d'au moins 200 km ; Phobos et Deimos s'il existe un fichier. Premier temps (demande de JF du 2026-11-30) : seules les huit planètes ont une entrée ; le Soleil reste en couleur unie. Second temps (demande de JF du 2026-12-23) : s'y ajoutent la Lune, Phobos, Cérès et Vesta. Deimos, Pallas et Hygie gardent une surface générique : la seule carte trouvée de Deimos est vide sur un tiers, et il n'en existe pas des deux autres. Un fichier n'entre que si sa licence autorise cet usage, vérifiée sur sa page et notée dans l'entrée, avec sa source ajoutée à la bibliographie au statut a-verifier. Les images en projection équirectangulaire (largeur double de la hauteur), longitude croissante vers la droite, de 4 096 pixels de large au plus (8 192 pour l'image fine ci-dessous), sont seules admises. Vénus montre son apparence visible (nuages).

Premier fournisseur, pour les planètes : [@solarsystemscopetextures], licence CC BY 4.0. La page annonce des zones non cartographiées complétées par invention et des cartes entièrement fictives pour des planètes naines : les secondes sont écartées. Elle ne dit pas quelles cartes ont des zones complétées : toutes les siennes portent la simplification `texture_gaps_completed`, remplacée par des mosaïques de mesure.

Second fournisseur, pour les petits corps : l'USGS Astrogeology Science Center, mosaïques des sondes Dawn et Mars Express [@usgsceresmosaic] [@usgsphobosmosaic] [@usgsvestamosaic]. Leur contraste est étiré et leurs zones sans lumière sont complétées par le grain des zones voisines : même simplification `texture_gaps_completed`.

**Image fine** (demande de JF du 2026-12-23) : une entrée peut nommer sous `hd` une seconde image du même corps, de même longitude au centre, et son empreinte. Seule la vue pilote l'utilise :

- elle est lue en arrière-plan quand le centre du corps est à moins de 12 rayons, et rendue au-delà de 18 (DÉCISION DE CONCEPTION, `hd_surface` de `client/data/pilote.json`) ;
- l'image ordinaire reste affichée jusqu'à ce que l'image fine soit prête, et revient quand elle est rendue ;
- une seule est en mémoire à la fois, celle du corps le plus proche en rayons ;
- si le fichier manque, l'image ordinaire reste.

**Nuages et lumières** (demande de JF du 2026-12-24) : une entrée peut nommer de même, sous `clouds` et `lights`, une carte des nuages et une carte des lumières nocturnes, de même longitude au centre. Seule la vue pilote les utilise ; un fichier absent ne montre rien. Celles de la Terre viennent du premier fournisseur, réduites de 8 192 à 4 096 pixels. Simplifications : nuages immobiles (`static_clouds`, remplacée par le temps qu'il fait) et villes d'aujourd'hui (`present_city_lights`, remplacée par les établissements du monde).

**Relief** (demande de JF du 2026-12-26 : « cela paraît très plat ») : une entrée peut nommer de même, sous `relief`, une carte des pentes du corps, et sous `relief.hd` la même en image fine, lue et rendue avec l'image fine du corps. Seule la vue pilote l'utilise ; un fichier absent ne montre rien. La Terre, la Lune, Mars, Mercure, Cérès et Vesta en ont une ; les autres corps gardent le seul grain des sols (3.4).

- `tools/build_relief.py` la calcule à partir des altitudes mesurées par les sondes, ramenées à la grille de l'image, une fois ôté l'aplatissement du corps, que la sphère dessinée n'a pas. Rouge : montée vers l'est ; vert : vers le nord. Altitudes de la Terre [@noaaetopo2022], de la Lune [@svscgimoonkit], de Mars [@pdsmolamegdr], de Mercure [@usgsmercurydem], de Cérès [@usgsceresdtm] et de Vesta [@usgsvestadtm].
- Elle change l'éclairage du sol, non sa forme : montagnes et cratères ont un versant clair et un versant sombre, surtout près de la limite du jour et de la nuit, mais l'horizon reste lisse et aucune montagne ne porte d'ombre.
- Les pentes sont montrées plus fortes qu'elles ne sont, d'un facteur `raised` par corps (DÉCISION DE CONCEPTION, `grounds` de `client/data/pilote.json`) : 1 pour Vesta, 2 pour la Lune, Mercure et Cérès, 4 pour Mars, 8 pour la Terre. À leur vraie valeur, elles ne se voient pas d'une orbite.
- Le sol est de niveau sous une base et autour d'elle.

### 3.4 Surfaces génériques

Un outil, `build_generic_textures.py` (Python, bibliothèque standard), à placer dans `tools/`, produit les images, conservées dans le dépôt avec le projet de la carte : cratères et variations de teinte, calculés sur la sphère (sans couture ni pincement aux pôles). Quatre familles, trois variantes chacune, 1 024 × 512 pixels.

| Famille | Corps |
| --- | --- |
| rocheuse | catégorie `rocky` ; sans catégorie : astéroïdes, géocroiseurs, satellites |
| métallique | catégorie `metallic` |
| glacée | catégorie `icy` ; sans catégorie : transneptuniens |
| sombre | sans catégorie : comètes, troyens de Jupiter |

La catégorie l'emporte sur le type. La variante et un décalage de longitude se déduisent de l'empreinte SHA-256 de l'identifiant : un corps garde la même surface d'un lancement à l'autre.

Statut CHOIX FICTIF ; simplification `generic_surface`, remplacée par la carte mesurée du corps. Familles, teintes et densité de cratères sont des réglages d'affichage.

**Grain des sols** (vue pilote seule, demande de JF du 2026-12-24) : de près, là où la carte devient floue, le sol montre un relief et des teintes calculés par `tools/build_ground_detail.py` : cratères sur les corps nus et sur Mars, sol érodé sur la Terre. Il s'efface avec la distance, et les planètes gazeuses n'en ont pas. Réglages : `grounds` de `client/data/pilote.json`. Statut CHOIX FICTIF, même simplification `generic_surface`.

### 3.5 Dessin

La surface n'apparaît que sur un corps dessiné à sa taille réelle (`carte-affichage.md`, §3.3) ; les marqueurs sont inchangés. Le disque montre l'hémisphère tourné vers la caméra, en perspective, sur une sphère de rayon moyen. Ordre de dessin, masquage et sélection ne changent pas.

Éclairage (choix de JF : jour et nuit adoucis) : un point montre la part 0,25 + 0,75 × max(0, cosinus de l'angle entre sa normale et la direction du Soleil) de sa couleur ; la face nocturne reste lisible. L'étoile n'a pas de face nocturne. La clarté de la nuit est un réglage d'affichage.

### 3.6 Fiche du corps

La fiche ajoute : surface (réelle, générique « surface inventée », unie, ou fichier absent ou refusé), statut, crédit et licence d'une carte réelle, orientation (publiée ou inconnue), simplifications.

## 4. Invariants

- **TX-I1** La surface et l'orientation ne changent aucune position, distance, sélection ni filtre.
- **TX-I2** Mêmes entrées, même surface et même orientation à chaque lancement.
- **TX-I3** Aucune surface inventée n'est présentée comme réelle.
- **TX-I4** Aucun code ne contient de valeur de rotation d'un corps.
- **TX-I5** La carte reste utilisable sans aucun fichier de `data/textures/`.

## 5. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| TX-T01 | 3.1 | L'export d'un noyau texte construit porte les trois listes exactes, et aucune si une variable manque. | propriété |
| TX-T02 | 3.1 | La carte accepte le format 4, refuse le 3 et une rotation incomplète. | négatif |
| TX-T03 | 3.2 | Sur des rotations construites, la direction du méridien d'origine et du pôle égale des valeurs calculées à la main, rotation rétrograde comprise. | propriété |
| TX-T04 | 3.2 | Avec l'export réel, le 2000-01-01 à 12:00, le point de la Terre sous le Soleil est à moins de 2° de la longitude 0 ; omis et signalé sans l'export. | exemple |
| TX-T05 | 3.3, TX-I5 | Chaque ligne du tableau des cas est obtenue ; fichier absent ou empreinte fausse n'arrêtent pas la carte. | négatif |
| TX-T06 | 3.4, TX-I2 | La famille suit le tableau et la variante est la même à chaque lecture. | propriété |
| TX-T07 | 3.4 | L'outil redonne les mêmes pixels, avec des bords gauche et droit raccordés, et la vérification échoue sur une image modifiée. | négatif |
| TX-T08 | 3.5 | Pour des pixels tirés au hasard d'un disque, la latitude et la longitude calculées redonnent le pixel par projection. | métamorphique |
| TX-T09 | TX-I1 | Les marqueurs, leur ordre et le résultat d'un clic sont les mêmes avec et sans textures. | métamorphique |
| TX-T10 | 3.6, TX-I3 | La fiche montre l'origine de la surface, et le crédit de toute carte réelle. | propriété |
| TX-T11 | 3.5 | La part de lumière égale des valeurs calculées à la main, et l'étoile n'a pas de nuit. | propriété |

## 6. Cas limites

| Cas | Traitement |
| --- | --- |
| corps sans taille | marqueur, sans surface |
| pôle vu de face | image sans trou ni couture visible |
| disque plus grand que la vue | seule la partie visible est calculée |
| date très éloignée de J2000 | orientation calculée par les mêmes polynômes, sans précision promise |

## 7. Questions ouvertes

Aucune.

## 8. Contrôle à l'œil par JF

Mars, la Terre et Jupiter reconnaissables de près ; rotation visible en lecture ; un astéroïde, une comète et une lune (surfaces génériques) crédibles ; crédits lisibles dans la fiche.

## 9. Choix techniques (tranchés par Claude, signalés)

- Dessin par un programme graphique (shader) sur chaque disque ; le même calcul, écrit sans nœud d'affichage, est testé (CAR-I4).
- Claude télécharge les cartes réelles dans `data/textures/` ; aucune donnée personnelle n'est transmise.
- Glossaire, avant le code : texture, surface générique, orientation d'un corps, méridien d'origine.

## 10. Sources

[@naifgenerickernels] (statut a-verifier) pour la rotation ; [@solarsystemscopetextures] (statut a-verifier) pour les premières cartes ; les altitudes du relief (3.3) sont toutes au statut a-verifier.
