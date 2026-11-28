# Décision : orbites de Phobos et Deimos admises dans le dépôt privé

- **Date** : 2026-11-28
- **Statut** : proposée
- **Origine** : choix de JF du 2026-11-28 (question fermée) ; rédaction de Claude
- **Modifie** : `2026-11-26-donnees-astronomiques-de-reference.md` (§5, point « Licence »), à l'acceptation et pour les seules valeurs ci-dessous
- **Raison du changement** : le monde de référence et ses tests ont besoin de ces valeurs

## 1. Décision

1. Les valeurs d'orbite de Mars, Phobos et Deimos dérivées des fichiers du NAIF [@naifgenerickernels], et les valeurs de contrôle qui en sont calculées, peuvent figurer dans le dépôt tant qu'il est privé.
2. À revoir avant toute publication du dépôt ou arrivée d'un contributeur.
3. L'export complet et les fichiers téléchargés restent hors du dépôt. La question de la licence reste ouverte.

## 2. Avantages et coûts

| Avantage | Coût ou piège |
| --- | --- |
| monde de référence et tests complets sur tout clone | le droit de les redistribuer n'est pas établi |
| statut RÉEL conservé | l'historique git garde les valeurs, même retirées ensuite |

## 3. À faire à l'acceptation

La ligne Statut de la décision modifiée renvoie à ce fichier.
