# Décision : lieux, équipages et classes du monde de départ

- **Date** : 2026-12-03
- **Statut** : acceptée (JF, 2026-12-03, réponses aux questions fermées Q1a à Q1e, Q2a à Q2c, Q6, Q7, répartition des habitats et carburant)
- **Modifie** : `2026-12-03-etat-zero-du-monde.md` (point 5 : l'effectif initial n'est plus le minimum de la classe) ; `specs/noyau/etats-marines-et-attitudes-de-depart.md` (validée : douze établissements secondaires et 72 docks s'ajoutent aux 268) ; `specs/noyau/classes-du-monde-de-depart.md` (masse de Copernic, paramètres du tirage, classes du plafond)
- **Concerne** : `specs/noyau/genese-du-monde-de-depart.md` ; `2026-12-03-attente-et-docks.md` ; `data/monde-depart/lieux.toml`, jugé obsolète par JF

## 1. Lieux

1. `lieux.toml` est remplacé par la liste des établissements : capitales, stations et relais validés le 2026-12-02, établissements secondaires et habitats de la ceinture ci-dessous. Le pseudo-lieu « En vaisseau » disparaît.
2. **Établissements secondaires.** Chacun des six États au sol (Tycho, Serenitatis, Shackleton, Tharsis, Hellas, Cérès) a deux établissements secondaires de 6 docks chacun : 12 établissements, 72 docks ; le total passe de 268 à 340 docks, les 117 docks occupés au départ sont inchangés.
3. **Répartition.** 40 % des habitants d'un État au sol hors stations vivent dans ses établissements secondaires, à parts égales ; 60 % dans sa capitale.
4. **Ceinture.** Les 25 000 habitants sans État hors stations commerciales vivent dans quatre habitats, un près de chacun de Cérès, Vesta, Pallas et Hygie, sans dock pour l'instant ; leurs vaisseaux attendent près de la station voisine.

Statut : **CHOIX FICTIFS** ; la répartition de 40 % et l'absence de docks des habitats sont **provisoires** (`provisoire` et `remplace_par` dans les données).

## 2. Équipages

5. Les 25 000 personnes à bord sont toutes des membres d'équipage individualisés : chaque vaisseau reçoit un effectif entre le minimum et le maximum de sa classe, tiré au hasard à compteur, la somme valant 25 000. Les équipages indépendants gardent six membres. **DÉCISION DE CONCEPTION.**

## 3. Classes

6. **Tirage sur le rang.** Les classes compatibles avec la mission et l'équipage disponible sont classées par masse de coque ; le centre de la courbe de Gauss est un rang proportionnel au logarithme de l'effectif de l'organisation (6 membres : la plus légère ; 1 500 : la plus lourde) ; la largeur est d'un rang. **DÉCISION DE CONCEPTION provisoire**, à ajuster au vu du résultat.
7. **Copernic** : masse à vide 2 400 t (**CHOIX FICTIF provisoire** ; bilans de propulsion à revérifier).
8. **Plafond** : six vaisseaux des classes Copernic et Terechkova au plus par État, marine comprise.

## 3 bis. Carburant

12. Chaque vaisseau de l'état zéro a son réservoir plein, selon sa classe. **DÉCISION DE CONCEPTION provisoire.**

## 4. Rattachement des stations (Q6)

9. **Lune, par taille d'État** : Tycho, deux stations de 500 ; Serenitatis, une de 500 et celle de 250 ; Shackleton, une de 500.
10. **Mars, par géographie** : stations à 120° O et 110° O (500 chacune) et à 100° O (250) → Tharsis ; à 60° E et 70° E (500 chacune) → Hellas ; relais de Phobos → Tharsis, de Déimos → Hellas.
11. Les stations de la ceinture (3 000 habitants) n'ont pas d'État ; celles de l'orbite terrestre suivent leur capitale (spécification des États).

## 5. Établissements secondaires et habitats (Q7)

**CHOIX FICTIFS** ; coordonnées de reliefs réels données de mémoire : **SOURCE À VÉRIFIER**.

| État | Établissement | Position |
| --- | --- | --- |
| Tycho | Colonie de Clavius | ≈ 58,4° S, 14,4° O |
| Tycho | Colonie de Pitatus | ≈ 29,9° S, 13,5° O |
| Serenitatis | Colonie de Posidonius | ≈ 31,8° N, 29,9° E |
| Serenitatis | Colonie de Plinius | ≈ 15,4° N, 23,7° E |
| Shackleton | Colonie de Shoemaker | ≈ 88,1° S, 44,9° E |
| Shackleton | Colonie de Malapert | ≈ 86° S, 0° |
| Tharsis | Colonie d'Arsia | ≈ 8,3° S, 120,1° O |
| Tharsis | Colonie de Noctis | ≈ 7° S, 102° O |
| Hellas | Colonie d'Hadriacus | ≈ 32° S, 91,8° E |
| Hellas | Colonie de Peneus | ≈ 58° S, 52,5° E |
| Cérès | Colonie d'Occator | ≈ 19,8° N, 120,7° O |
| Cérès | Colonie d'Ahuna | ≈ 10,5° S, 44° O |

Habitats de la ceinture, en orbite de Cérès (distinct de la colonie du Protectorat), Vesta, Pallas et Hygie : 6 250 habitants chacun, parts égales (**CHOIX FICTIF provisoire**).

## 6. Populations qui en découlent

| État | Stations et relais | Capitale (60 %) | Chaque établissement secondaire (20 %) |
| --- | ---: | ---: | ---: |
| Tycho (50 000) | 1 000 | 29 400 | 9 800 |
| Serenitatis (35 000) | 750 | 20 550 | 6 850 |
| Shackleton (20 000) | 500 | 11 700 | 3 900 |
| Tharsis (55 000) | 1 750 | 31 950 | 10 650 |
| Hellas (35 000) | 1 500 | 20 100 | 6 700 |
| Cérès (12 000) | 0 | 7 200 | 2 400 |

Contrôles : Lune 105 000, Mars 90 000, ceinture 12 000 + 3 000 + 25 000 = 40 000, orbite terrestre 40 000 (inchangée), à bord 25 000 ; total 300 000.
