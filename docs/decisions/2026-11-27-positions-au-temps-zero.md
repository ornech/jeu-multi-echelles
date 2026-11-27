# Décision : positions des corps au temps du monde 0

- **Date** : 2026-11-27
- **Statut** : acceptée
- **Origine** : choix de JF du 2026-11-27 (D1), puis deux questions fermées du même jour (D2, D3) ; détails rédigés par Claude (D4)
- **Précise** : `2026-11-26-donnees-astronomiques-de-reference.md` (§4, troisième point : projection à l'époque du jeu laissée ouverte) ; répond à `specs/cas-usage/C12-navigation-et-objets-mobiles.md`, Q2
- **Concerne** : temps du monde ; `2026-11-23-mecanisme-graines.md` (préhistoire)

## Décision

### D1. Positions de départ (choix de JF)

Les positions des corps au chargement sont leurs positions au temps du monde 0, début de la préhistoire, quelle que soit la date de calendrier choisie dans le jeu. Les éléments orbitaux ne sont pas projetés vers cette date.

### D2. Une date commune (choix de JF)

Tous les corps sont ramenés à une même date astronomique, qui correspond au temps du monde 0.

### D3. Date figée (choix de JF)

La date commune est une donnée du monde. Une nouvelle extraction ne la change pas : seul un changement volontaire, par décision, la déplace.

### D4. Valeur et statut (proposition de Claude, confirmée par JF à l'acceptation, 2026-11-27)

1. Date commune : **2026-11-26, 00:00 TDB**, date des éléments des planètes et des satellites dans l'export actuel. Statut : DÉCISION DE CONCEPTION.
2. Les astéroïdes, dont les éléments de l'export actuel sont au 2026-06-09, sont ramenés à cette date par l'orbite à deux corps.

| Simplification provisoire | Phénomène qui la remplacera |
| --- | --- |
| `two_body_propagation` (déjà acceptée pour la carte), étendue à la mise à la date commune | éphémérides précises |

## Avantages et coûts

| Avantage | Coût ou piège |
| --- | --- |
| aucune projection à construire ; le calendrier du jeu reste libre | le ciel du jeu ne prétend pas être celui de la date de calendrier choisie |
| mêmes données, mêmes positions de départ pour tous les mondes | mettre les positions à jour demande une décision |
| une seule configuration de départ cohérente | les astéroïdes sont avancés de 170 jours par une orbite simplifiée |

## Points ouverts

| Point | Bloque |
| --- | --- |
| Méthode de calcul déterministe des positions dans le noyau (C12, Q3) | tout calcul de position par le moteur |
| Format des orbites transmises au noyau par des faits de définition | idem |

## Conséquences

- Aucun code ni aucune donnée n'est ajouté par cette décision.
- La carte et l'import astronomique ne changent pas.
- La ligne Statut de `2026-11-26-donnees-astronomiques-de-reference.md` renvoie à ce fichier ; la question Q2 de C12 est marquée fermée.
