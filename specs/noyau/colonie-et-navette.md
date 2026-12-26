# Monde de référence : la colonie agricole, les métaux et la Navette

- Statut : validée par JF le 2026-11-28
- Code : fait le 2026-11-28 (lots 1 à 3 de la section 8, CN-T01 à T06)
- Date : 2026-11-28
- Porte visée : aucune en propre ; préalable au service de ravitaillement
- Met en œuvre `docs/decisions/2026-11-28-colonie-agricole-et-metaux.md` (acceptée) : valeurs et leurs raisons, non répétées ici
- Modifie : `specs/noyau/positions-orbitales.md`, `specs/noyau/marche-au-lancement.md`, `specs/noyau/credits-et-achats.md`, `specs/noyau/vol-et-carburant.md`

## 1. Objet

Faire entrer au lancement un second lieu à la surface de Mars, un troisième bien et un cargo qui appartient à la régie, pour que le service de ravitaillement ait un monde où agir.

Hors périmètre : le service lui-même ; Comptoir de Stickney ; atterrissage ; production selon les prix ; mine ; vaisseaux en mouvement sur la carte (spécification suivante).

## 2. Un lieu à la surface d'un corps central

Aujourd'hui, rattacher un lieu à un corps central est refusé (`space_central_body`). Ce refus est supprimé.

| Point | Comportement |
| --- | --- |
| position | celle du corps central : l'origine du plan, à tout instant |
| corps central du lieu | le corps lui-même |
| distance et durée vers une lune de ce corps | calculées comme les autres |
| deux lieux sur le même corps central | estimation refusée (`travel_same_body`) |
| arrivée | amarrage automatique, comme à une station ; il tient lieu d'atterrissage |

Nouvelle simplification provisoire, `surface_landing_ignored` : atterrissage, décollage, atmosphère et pesanteur de Mars ignorés ; remplacée par les phases de descente et de montée. `place_at_body_centre` couvre déjà la position.

Valeur de contrôle : entre la colonie et B1, la distance vaut 23 458 413 m à tout instant ; à 9 810 mm/s², la durée est de 3 952 506 ms à l'aller et de 3 952 765 ms au retour (environ 66 minutes, plus quand la lune intérieure est à contourner ; trajectoire à bascule libre, `specs/noyau/trajectoire-a-bascule-libre.md`). En charge pleine, le vol brûle environ 3,7 t des 24 t du réservoir.

Aucun scénario validé n'attend le refus supprimé. Le test technique PO-T09 perd ce cas.

## 3. Un vaisseau qui appartient à une organisation

L'immatriculation d'un vaisseau dont le propriétaire est une organisation est aujourd'hui refusée. Elle devient admise quand l'organisation est déclarée (`organization.declared`). Une organisation inconnue reste refusée.

À l'amorçage, les organisations entrent avant les vaisseaux. La règle « exactement un propriétaire » ne change pas.

## 4. Données ajoutées

Statut : CHOIX FICTIF, source `aucune`, sauf mention. Les identifiants d'entités prennent la suite des existants.

| Fichier | Ajout |
| --- | --- |
| `data/catalogue/bien.json` | `metal`, code 3, désignation `good.metal`, unité kilogramme |
| catalogues de traduction existants | libellé de `good.metal` |
| `data/monde-reference/lieu.json` | « Les Serres d'Utopia » : rattaché à `mars`, organisation au pouvoir `regie_test_b1` ; sans autre champ descriptif |
| `data/monde-reference/cohorte.json` | deux cohortes à la colonie |
| `data/monde-reference/ligne_de_marche.json` | trois lignes à la colonie ; à B1, une ligne de métaux et la production de textile et de sucre portée à 0 |
| `data/monde-reference/caisse.json` | caisse de la colonie |
| `data/monde-reference/vaisseau.json` | la Navette, à quai à la colonie |
| `data/monde-reference/lieu.json`, `systeme.json`, `composant.json`, `caisson.json` | le lieu que constitue la Navette ; les mêmes systèmes, composants et caissons que ceux de l'Aube |
| `data/monde-reference/plein_initial.json` | 24 000 kg pour la Navette |
| `data/monde-reference/service_de_ravitaillement.json` | un service : la Navette, la colonie et B1, 9 810 mm/s² (DÉCISION DE CONCEPTION), 900 000 ms par caisson (DÉCISION DE CONCEPTION) |

Les valeurs des cohortes, des caisses, des lignes de marché et de la Navette sont dans la décision, section 3. Chaque ligne de marché a une période de 604 800 000 ms et une première échéance au même instant que celles de B1.

Aucune consommation par habitant n'est déclarée pour les métaux : la valeur de la ligne s'applique (`specs/noyau/cohortes.md`, section 3.2).

Simplifications provisoires de ces données : productions constantes (remplacées par une règle de production) ; demande de métaux fixe (remplacée par la consommation de l'industrie et du bâtiment).

## 5. Spécifications modifiées

| Spécification | Modification |
| --- | --- |
| `positions-orbitales.md` | sections 3.1, 3.5, 3.7 et 3.8 : section 2 ci-dessus |
| `marche-au-lancement.md` | valeurs de départ de B1 et prix attendus de ML-T02, recalculés avec le code puis confirmés par JF |
| `credits-et-achats.md` | la caisse annoncée pour le Comptoir de Stickney est celle de la colonie |
| `vol-et-carburant.md` | plein initial de la Navette |

## 6. Invariants

- **CN-I1** Un lieu rattaché à un corps central est à l'origine du plan, à tout instant.
- **CN-I2** Un vaisseau a exactement un propriétaire, personnage ou organisation, déclaré avant lui.
- **CN-I3** Chaque valeur ajoutée déclare son statut.
- **CN-I4** Le monde de référence se charge entier ou pas du tout.

## 7. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| CN-T01 | section 2, CN-I1 | Un lieu rattaché à un corps central est à l'origine à des temps tirés au hasard, et les valeurs de contrôle vers une lune sont retrouvées. | propriété |
| CN-T02 | section 2 | Un vol part de la surface, arrive sur la lune, s'amarre, et revient. | acceptation |
| CN-T03 | section 3, CN-I2 | Un vaisseau d'une organisation déclarée est immatriculé ; d'une organisation inconnue, il est refusé. | négatif |
| CN-T04 | section 4, CN-I3, I4 | Le monde de référence charge les deux lieux, les trois biens, la Navette et son service ; une ligne sans statut est refusée. | exemple |
| CN-T05 | CN-I4 | Même racine de hasard et mêmes données donnent le même FactLog. | métamorphique |
| CN-T06 | décision, section 5 | Sur 10 ans du monde sans joueur, la Navette vole dans les deux sens, aucun habitant ne part pour privation, et aucune caisse ne finit à zéro. | acceptation |

CN-T06 compare le moteur à la simulation de conception. S'il échoue, l'écart est présenté à JF : ni les valeurs ni les règles ne sont ajustées sans son accord.

## 8. Ordre des travaux

1. Lieu à la surface et vaisseau d'organisation.
2. Service de ravitaillement et ses deux règles.
3. Données du monde de référence.

## 9. Sources

Aucune : valeurs fictives et composant technique.
