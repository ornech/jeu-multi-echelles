# Dette technique — vérification générale préexistante

- **Statut** : constatée
- **Date du constat** : 2026-12-08
- **Périmètre** : vérification générale du dépôt
- **Action** : aucune correction dans le cadre de l'intégration macroscopique

## Comparaison

Le parent `4d62fa5` a été exécuté dans un arbre de travail séparé avec
`cargo test -p world --test acceptance --no-fail-fast`.

Les deux échecs suivants étaient déjà présents avant l'intégration de la
projection :

- attribution du compte `compte-test` à un membre d'équipage en attente ;
- attente de 117 vaisseaux à quai, alors que le calcul produit 118.

Ils ne sont pas modifiés ici.

La vérification postérieure à l'intégration signale en outre des anomalies
portant sur des travaux distincts : livraison, propulsion, schémas MLD/SQL,
exemples de panneaux, scènes Godot et outils de plans. Ces fichiers ne sont
pas corrigés par cette dette et ne constituent pas une régression attribuée à
la projection macroscopique.

## Décision de périmètre

La projection est vérifiée par ses tests ciblés et par les garde-fous qui la
concernent. La remise en conformité générale du dépôt est reportée dans une
dette séparée et ne doit pas être engagée comme conséquence de l'incrément 1.
