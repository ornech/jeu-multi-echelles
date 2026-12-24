# Composant du noyau : trajectoire à bascule libre

- Statut : validée par JF le 2026-11-28, accord compris pour les scénarios de la section 7
- Code : fait le 2026-11-29 (BL-T01 à T07, scénarios de la section 7 réussis)
- Date : 2026-11-28
- Porte visée : aucune en propre ; préalable à la navigation avec rendez-vous
- Met en œuvre `docs/decisions/2026-11-28-trajectoire-a-bascule-libre.md` (acceptée) et `docs/decisions/2026-11-28-duree-de-trajet-dans-le-noyau.md` (acceptée)
- Remplace : `specs/noyau/positions-orbitales.md`, sections 3.5 (second alinéa), 3.6 et valeurs de durée de 3.10 ; `specs/noyau/vol-et-carburant.md`, sections 3.6 (vol) et 3.11
- Source des règles : `aucune` ; statut DÉCISION DE CONCEPTION

## 1. Objet

Un vaisseau part avec la vitesse du lieu qu'il quitte et arrive à la position et à la vitesse du lieu qu'il vise. Il pousse à l'accélération programmée pendant tout le trajet, dans une première direction puis, à partir de la **bascule**, dans une seconde.

Exemple, de Deimos vers Phobos au temps 0, à 9 810 mm/s² : le vaisseau part à 1,35 km/s avec Deimos, bascule après 28 min 55 s et rejoint Phobos, à 2,14 km/s, après 60 min 1 s.

Hors périmètre : rejoindre un vaisseau à la dérive et le secourir (navigation) ; attendre un créneau ; durée de l'inversion des réacteurs ; gravité ; contournement d'un astre ; approche et amarrage.

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| noyau déterministe, sans flottant | `CLAUDE.md` ; `specs/noyau/outillage-du-depot.md`, SD-I3 |
| aucune donnée du monde dans le code | `CLAUDE.md` |
| arrivée à la position et à la vitesse visées ; bascule calculée | décision, section 1 |

## 3. Comportement

### 3.1 Vitesse d'un lieu

La vitesse d'un lieu est celle de son corps. Un corps en orbite circulaire a la vitesse tangente à son cercle, de grandeur rayon × mouvement moyen, dans le sens du mouvement. Un corps central a une vitesse nulle.

### 3.2 Calcul d'un trajet

Entrées : celles de l'estimation actuelle (lieu de départ, lieu d'arrivée, heure de départ, accélération *a*).

Pour une durée *T*, on note *r₀*, *v₀* la position et la vitesse du départ à l'heure de départ, *r*, *v* celles de l'arrivée à l'heure de départ + *T*, et :

    p = (v − v₀) / (a T)
    q = (2 (r − r₀) − (v₀ + v) T) / (a T²)
    m = 1 − |p|²

La durée *T* est **réalisable** si *m* > 0 et 4 ((p·q)² + |q|² m) ≤ m².

La durée retenue est cherchée en millisecondes entières : 1 ms, doublée jusqu'à une durée réalisable (au plus 40 fois), puis dichotomie entre la dernière durée non réalisable et la première réalisable. Le résultat est réalisable et la durée plus courte d'une milliseconde ne l'est pas.

La bascule et les deux accélérations s'en déduisent directement :

    s  = 1/2 + (p·q) / m          bascule : τ = s T
    a₁ = a (p + q / s)            avant la bascule
    a₂ = a (p − q / (1 − s))      après la bascule

*a₁* et *a₂* sont des vecteurs de grandeur au plus *a*, égale à *a* à l'arrondi de la milliseconde près. Entre deux lieux à l'arrêt, on retrouve le calcul actuel : bascule à mi-durée et *T* = 2 √(d / a).

L'estimation rend la durée, l'heure d'arrivée, la bascule et la distance à vol d'oiseau entre le point de départ et le point d'arrivée. Elle n'écrit aucun fait.

### 3.3 Position et vitesse en vol

| Moment | Position | Vitesse |
| --- | --- | --- |
| *t* ≤ τ | r₀ + v₀ t + a₁ t² / 2 | v₀ + a₁ t |
| *t* > τ, avec *u* = *T* − *t* | r − v u + a₂ u² / 2 | v − a₂ u |

À la panne sèche, la position et la vitesse figées dans le fait sont celles de cette table à l'heure de la panne. La dérive est inchangée. Un vaisseau à quai ou en approche reste à la position de sa station.

### 3.3 bis Virage avant le trajet

Un départ depuis une dérive, trop rapide pour s'arrêter avant l'arrivée, commence par un virage à accélération constante (`docs/decisions/2026-12-24-virage-d-approche.md`). Le trajet du 3.2 se calcule alors depuis la position, la vitesse et l'heure de la fin du virage. Position et vitesse sont continues à la jonction. La consommation compte le virage. Si le réservoir ne suffit pas au trajet courbe, le trajet du 3.2 part directement de la dérive.

### 3.4 Ce qui ne change pas

Faits, états, programmation, départ, formule de consommation, bornes de l'accélération, plein, amarrage et refus restent ceux de `specs/noyau/vol-et-carburant.md`. La trajectoire se déduit de la programmation : aucun fait nouveau.

Le refus `travel_not_converged` désigne désormais l'absence de durée réalisable au bout des 40 doublements. Le seuil de 10 ms et la limite de 64 reprises disparaissent.

Le calcul est libre dans sa forme, entier ou en virgule fixe, sans bibliothèque nouvelle. Écarts maximaux aux références : durée et bascule 20 ms ; carburant 1 kg ; heure de la panne 20 ms ; position 500 m ; chaque composante de la vitesse 1 m/s.

### 3.5 Valeurs de contrôle

Calculées le 2026-11-28 hors du noyau.

| Trajet | Départ (ms) | *a* (mm/s²) | Durée (ms) | Bascule (ms) | Vol d'oiseau (km) |
| --- | --- | --- | --- | --- | --- |
| Deimos → Phobos | 0 | 9 810 | 3 600 665 | 1 734 824 | 27 798 |
| Deimos → Phobos | 3 600 000 | 9 810 | 3 355 277 | 1 601 742 | 23 042 |
| Deimos → Phobos | 28 800 000 | 9 810 | 3 646 030 | 1 821 577 | 32 797 |
| Deimos → Phobos | 86 400 000 | 9 810 | 2 450 015 | 1 213 400 | 14 080 |
| Deimos → Phobos | 0 | 2 943 | 6 515 990 | 3 015 420 | 22 043 |
| Deimos → Phobos | 0 | 981 | 10 578 739 | 4 816 494 | 14 724 |
| Phobos → Deimos | 0 | 9 810 | 3 614 637 | 1 801 471 | 32 658 |

L'Aube, de Deimos vers Phobos, départ au temps 0, à 9 810 mm/s² : arrivée au tick 61.

| Masse au départ (kg) | Carburant à bord (kg) | Résultat |
| --- | --- | --- |
| 84 000 | 24 000 | arrivée, 2 916 kg brûlés |
| 124 000 | 24 000 | arrivée, 4 304 kg brûlés |
| 62 158 | 2 158 | arrivée, réservoir à 0 |
| 62 130 | 2 130 | panne à 3 556 004 ms, après la bascule, à 1 783 m/s |
| 62 000 | 2 000 | panne à 3 342 490 ms, après la bascule, à 1 358 m/s |
| 61 000 | 1 000 | panne à 1 684 944 ms, avant la bascule, à 16 052 m/s |

Dernier cas : position à la panne (−11 085 316 ; −112 147) m, vitesse (13 066 564 ; 9 323 258) mm/s ; une heure plus tard, (35 954 316 ; 33 451 583) m.

## 4. Simplifications

| Identifiant | Changement |
| --- | --- |
| `endpoint_velocity_ignored` | supprimée |
| `straight_path` | remplacée par `bodies_not_avoided` : la trajectoire ignore les astres et peut les traverser ; remplacée à terme par le contournement |
| `constant_acceleration` | poussée réglée à tout instant ; inversion des réacteurs à la bascule sans durée (`2026-12-04-inversion-des-reacteurs.md`) ; remplacée par un profil de manœuvres |

Les autres restent, dont la gravité du corps central ignorée. Au sol de la colonie, rattachée au centre de Mars, la vitesse est nulle.

## 5. Invariants

- **BL-I1** La trajectoire commence à la position et à la vitesse du départ et finit à celles de l'arrivée ; elle est continue à la bascule.
- **BL-I2** La grandeur de chaque accélération ne dépasse pas *a*.
- **BL-I3** Entre deux lieux à l'arrêt, la durée est 2 √(d / a) et la bascule à mi-durée.
- **BL-I4** Mêmes entrées, même résultat, au rejeu comme depuis un instantané.

## 6. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| BL-T01 | 3.5 | Les estimations de contrôle sont retrouvées aux écarts de la section 3.4. | exemple |
| BL-T02 | BL-I1, BL-I2 | Sur des départs et des accélérations tirés au hasard, les bornes, la continuité et la grandeur des poussées sont vérifiées. | propriété |
| BL-T03 | 3.2 | Sur les mêmes tirages, la durée est réalisable et la milliseconde précédente ne l'est pas. | propriété |
| BL-T04 | BL-I3 | Le calcul seul, sur des couples de points à l'arrêt tirés au hasard, rend la formule d'arrêt. | propriété |
| BL-T05 | 3.5 | Les six cas de vol sont retrouvés, panne et dérive comprises. | exemple |
| BL-T06 | BL-I4 | Rejeu complet et rejeu depuis un instantané pris avant et après la bascule donnent les mêmes faits et positions. | métamorphique |
| BL-T07 | 3.4 | Aucune durée réalisable donne `travel_not_converged`, état et FactLog inchangés. | négatif |

Les critères existants des positions et du vol restent, avec les valeurs ci-dessus.

## 7. Scénarios validés modifiés (accord de JF du 2026-11-28)

Les règles énoncées ne changent pas ; seules ces valeurs et deux textes changent.

| Fichier, scénario | Avant | Après |
| --- | --- | --- |
| positions, PO-S2 | 3 388 389 ms ; 28 158 km ; commentaire sur la destination immobile | 3 600 665 ms ; 27 798 km ; commentaire supprimé |
| positions, PO-S3 | 3 388 389 / 5 686 718 / 8 531 641 ms | 3 600 665 / 6 515 990 / 10 578 739 ms |
| positions, PO-S4 | « la ligne droite traverse Mars » ; 700 km du centre ; 3 656 996 ms | « la trajectoire traverse Mars » ; 2 350 km du centre ; 3 646 030 ms |
| positions, PO-S5 | 3 388 389 ms | 3 600 665 ms |
| vol, FL-S1 et FL-S2 | ticks 56 et 57 ; réservoirs 21 253 et 19 945 kg | ticks 60 et 61 ; 21 084 et 19 696 kg |
| vol, FL-S3, position et vitesse à la panne | (−11 051 090 ; 1 152 813) m ; (13 503 376 ; 9 532 940) mm/s ; heure 1 684 945 | (−11 085 316 ; −112 147) m ; (13 066 564 ; 9 323 258) mm/s ; 1 684 944 |
| vol, FL-S3, une heure après | (37 561 064 ; 35 471 395) m | (35 954 316 ; 33 451 583) m |
| vol, FL-S3, au kilogramme près | 2 028 arrive, 2 000 dérive ; tick 57 | 2 158 arrive, 2 130 dérive ; tick 61 |
| vol, FL-S3, titre | « dérive en ligne droite » | inchangé : la dérive reste droite |
| vol, FL-S6 | tick 57 | tick 61 |
| ravitaillement, RS-S2 | tick 73 | tick 76 |
| ravitaillement, RS-S5 | ticks 100, 101, 116 | ticks 104, 105, 120 |
| positions, PO-S4, titre de la règle (choix de Claude du 2026-11-29, par délégation de JF) | « quand la ligne droite traverse la planète » | « quand la trajectoire traverse la planète » |

Les résultats des tests sur le monde de référence (prix, dix ans sans joueur) sont à constater avec le code ; un écart sur une valeur confirmée par JF lui sera soumis.

## 8. Termes à ajouter au glossaire avec le code

| Français | Anglais proposé |
| --- | --- |
| bascule | `switch instant` |
| vitesse d'un lieu | `place velocity` |

## 9. Sources

Aucune : DÉCISION DE CONCEPTION. Les formules sont de la cinématique élémentaire, établie pour ce composant et vérifiée numériquement hors dépôt (grandeurs des poussées et continuité sur 4 500 départs).
