# Décision : faits de création complets, genre `world`, schémas corrigés en place

- **Date** : 2026-11-22
- **Statut** : proposée
- **Concerne** : `specs/noyau/entites.md` (Q6, points 2 et 3 : genre et émetteur des faits de création) ; `specs/noyau/mcd-tranche-verticale.md` ; `specs/noyau/mcd/` ; `2026-11-20-format-des-faits.md` ; `2026-11-20-faits-systeme-et-securite.md` ; `2026-11-22-rattachements-tranche-verticale.md` (tableau des faits proposés)
- **Origine** : décisions de JF du 2026-11-22 (retour sur le plan de branchement du code sur le MCD)
- **Portée** : aucune décision acceptée n'est modifiée. La présente décision précise, pour les faits de création, le tableau « Faits proposés » de `2026-11-22-rattachements-tranche-verticale.md`, qui reste provisoire.

## Décision

1. **Un fait de création porte tous les liens obligatoires de l'entité**, c'est-à-dire ceux de cardinalité (1,1) du MCD (`specs/noyau/mcd/`). Le monde ne viole jamais le MCD entre deux faits : une entité n'existe pas un instant sans l'un de ses liens obligatoires. Les liens de cardinalité (0,1) ou (0,N) sont posés par des faits de changement.
2. **Genre, émetteur, motif.** Les faits de création ont le genre `world`, sont émis par le moteur du monde et portent un motif nommé, identifiant d'un registre en données (par exemple « monde de référence »), jamais un texte (A12). Cela tranche `specs/noyau/entites.md`, Q6, points 2 et 3. Le point 4 (composants initiaux) reste ouvert.
3. **Schémas corrigés en place.** Aucun journal de faits n'étant encore conservé, un schéma de fait se corrige en place, sans nouvelle version. Le versionnement des schémas commencera avec la persistance.

## Conséquences

- Les faits `logbook.rights.transferred` (existant) et un futur fait de déplacement de l'original restent des faits de changement.
- Les faits `logbook.rights.granted` et `logbook.original.placed` du tableau de `2026-11-22-rattachements-tranche-verticale.md` ne sont plus des faits de création : leurs liens sont portés par le fait de création du journal. Ils ne seraient nécessaires que pour un changement, que rien ne prévoit.
- Les noms et charges utiles des trois faits de création de la tranche sont proposés dans le compte rendu de JF du 2026-11-22, puis figés au codage.
- Nouvelle exigence MCD-26 dans `specs/noyau/mcd-tranche-verticale.md` : tout fait de création porte ses liens (1,1) ; sans l'un d'eux, il est rejeté.
