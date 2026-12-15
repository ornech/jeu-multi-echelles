# Composant : vaisseaux visibles aux quais

- Statut : validée par JF le 2026-12-14 (accord pour afficher les vaisseaux déjà présents aux autres quais, puis « il faut générer ces vaisseaux »)
- Date : 2026-12-14
- Porte visée : vue du bord et port unifié
- Suppose : `specs/noyau/attente-et-docks.md`, `specs/noyau/marquages-du-tarmac.md`

## 1. Objet

Les établissements ont déjà des vaisseaux amarrés dans le monde, mais le port unifié ne montre que le vaisseau du joueur. Le client doit montrer les autres vaisseaux aux postes qu'ils occupent réellement. Ce composant n'ajoute aucun vaisseau au monde.

## 2. Règles

1. Le serveur projette, pour le lieu où le vaisseau du joueur est amarré, les autres vaisseaux à quai : numéro du poste, nom, désignation de classe et dimensions de coque. Cette liste est recalculée depuis l'état du noyau ; le client ne décide jamais de l'occupation.
2. Le message du bord actualise cette liste à chaque tick. Un départ retire la silhouette et une arrivée l'ajoute sans recharger le plan fixe du port.
3. Le client place chaque silhouette dans l'emprise du numéro de quai envoyée par le plan du port. Sa longueur et sa largeur sont celles de la classe, et son nez suit l'orientation du poste. Elle tient entièrement dans l'emprise ou n'est pas dessinée si les données sont incohérentes.
4. Le vaisseau du joueur conserve sa scène détaillée : il n'est pas ajouté une deuxième fois comme silhouette. Les autres vaisseaux sont dessinés en vectoriel, sans portes, collision ni interaction dans ce premier incrément.
5. Hors amarrage ou sans plan de port correspondant, aucune silhouette d'un autre quai n'est affichée.

## 3. Garanties

| Repère | Garantie |
| --- | --- |
| VQ-T01 | À Kourou, la projection contient les vaisseaux réellement amarrés, sauf celui du joueur, avec des numéros distincts et les dimensions de leur classe. |
| VQ-T02 | Un vaisseau qui quitte un quai disparaît de la projection suivante ; un nouvel occupant y apparaît. |
| VQ-T03 | Le client associe chaque occupant à son numéro et place sa silhouette dans l'emprise, sans dupliquer le vaisseau du joueur. |
| VQ-T04 | La disparition d'un occupant retire la silhouette sans reconstruire le port. |

## 4. Contrôle visuel provisoire

Pour contrôler la disposition des vaisseaux et des quais, JF demande provisoirement le 2026-12-14 un dézoom du bord jusqu'à `0,1` (au lieu de `0,3`), accessible à la molette. Le zoom initial reste à `1`.
