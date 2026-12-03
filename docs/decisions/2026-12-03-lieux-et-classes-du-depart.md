# Décision : lieux, équipages et classes du monde de départ

- **Date** : 2026-12-03
- **Statut** : acceptée (JF, 2026-12-03, réponses aux questions fermées Q1a à Q1e et Q2a à Q2c)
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

## 4. Reste à trancher

- L'État de rattachement des stations lunaires et martiennes (pour déduire leurs habitants de ceux d'un État).
- Les noms et positions des douze établissements secondaires et des quatre habitats (CHOIX FICTIFS que Claude proposera).
