# Règle : prix d'un bien dans une station selon le stock

- Statut : validée par JF le 2026-11-27
- Date : 2026-11-27
- Porte visée : phase 2 (livrable « marché d'une station »). La porte G2 est portée par les règles de douane et de licence (réponse de JF du 2026-11-27)
- Type : dynamique
- Clé de la règle : `station_price` ; version 1
- Source : `aucune` ; statut DÉCISION DE CONCEPTION ; sourçage écarté par JF le 2026-11-27
- Règle sœur : `specs/regles/consommation-selon-le-prix.md`. Composant : `specs/noyau/marche-de-station.md`

## Vue d'ensemble

- Objet : après les flux d'une échéance, le prix affiché d'un bien monte quand le stock est sous la réserve voulue et baisse quand il la dépasse, plus ou moins vite selon le bien.
- Entités et variables d'état : stock, consommation demandée, prix affiché, réserve voulue (calculée), sensibilité du prix (donnée de la ligne de marché).
- Échelles touchées : station.
- Régime temporel : accumulation ; le prix ne change que par le fait `market.price.assessed`.
- Déclenchement : fait `market.flows.applied`, un par échéance et par ligne de marché.

## Concepts

- Ce qui émerge : la hausse pendant une coupure, le dépassement puis le repli, le retour au prix de référence quand l'approvisionnement revient, des écarts entre biens.
- Ce que les acteurs perçoivent : le prix affiché. Le stock et la réserve voulue sont des vérités du moteur.
- Part d'aléa : aucune. La différence entre biens vient de leur sensibilité, fixe (réponse de JF du 2026-11-27).

## Détails

### Propriétés

Lues : `flows_opening_stock`, `flows_demand`, `flows_price`, `flows_coverage`, `flows_price_sensitivity`, `flows_reference_price`, `flows_industrial_need`. Écrite : `new_price`.

### Forme de calcul

1. `desired_stock` = `(flows_demand + flows_industrial_need) * flows_coverage` : tant de périodes de ce que la station prend, consommation demandée et intrants de son industrie.
2. `stock_gap` = `max(zero - per_mille, floor_div((desired_stock - flows_opening_stock) * per_mille, max(one, desired_stock)))` : l'écart à la réserve voulue, en pour mille, jamais sous −1 000.
3. `change` = `floor_div(floor_div(flows_price * stock_gap, per_mille) * flows_price_sensitivity, per_mille)`.
4. `price_floor` = `max(one, floor_div(flows_reference_price * floor_share, per_mille))` : le prix minimal du bien.
5. `new_price` = `max(price_floor, flows_price + change)`.

Le stock et le prix sont ceux du début de la période. Les quotients sont arrondis vers le bas.

La réserve voulue suit la consommation demandée : quand le prix fait reculer la consommation, la réserve voulue recule aussi (réponse de JF du 2026-11-27). C'est ce qui amortit la boucle. Avec une réserve fixe, la simulation montre des oscillations qui ne s'arrêtent pas.

### Exemple

Prix 15 000 (15 crédits), consommation demandée 57 000, couverture 4 périodes : réserve voulue 228 000. Stock 182 400, soit 20 % sous la réserve : écart 200. Sensibilité 100 : le prix monte de 2 %, à 15 300. Avec une sensibilité de 300, il monte de 6 %, à 15 900.

### Paramètres

| Paramètre | Valeur | Statut | Provisoire |
| --- | --- | --- | --- |
| `per_mille` (échelle des proportions) | 1 000 | DÉCISION DE CONCEPTION | non |
| `zero`, `one` (constantes de calcul, aucun nombre n'étant écrit dans une expression) | 0, 1 | DÉCISION DE CONCEPTION | non |
| `floor_share` (prix minimal, en part du prix de référence) | 500 | DÉCISION DE CONCEPTION (JF, 2026-12-22) | oui : remplacé par un coût de production |

Sans prix minimal assez haut, un prix tombé près de zéro ne remonterait plus : la hausse entière serait arrondie à zéro. Une station qui produit un bien que rien ne prend sur place descend à ce prix minimal : le bien est bon marché là où il est produit. Aucun prix maximal (réponse de JF du 2026-11-27) : la hausse s'arrête d'elle-même quand plus rien n'est demandé.

La couverture (périodes) et la sensibilité du prix (pour mille de l'écart, par période) sont des données de chaque ligne de marché, posées par l'état initial ou le scénario. Valeurs des exemples : couverture 4, sensibilité 100 (textile) ou 300 (sucre), CHOIX FICTIF.

### Faits produits

- `market.price.assessed` : nouveau prix ; émetteur : moteur du monde, par cette règle.
- Lu : `market.flows.applied`.

### Comportement connu (simulation de conception du 2026-11-27, hors du noyau)

Prix de référence 15 000, consommation de référence 57 000 par période, couverture 4, sensibilité de la consommation 500, réserve initiale égale à la réserve voulue. Coupure de 52 périodes, puis 520 périodes de production rétablie.

| Production pendant la coupure | Sensibilité du prix | Prix à la période 4 | à la période 13 | à la période 52 | Stock vide à la période | Prix après le retour |
| --- | --- | --- | --- | --- | --- | --- |
| 100 % | 100 ou 300 | 15 000 | 15 000 | 15 000 | jamais | 15 000 |
| 80 % | 100 | 15 438 | 20 218 | 20 262 | jamais | 15 000 |
| 80 % | 300 | 16 254 | 23 373 | 20 965 | jamais | 15 000 |
| 50 % | 100 | 16 120 | 32 811 | 30 150 | 10 | 15 000 |
| 50 % | 300 | 18 323 | 32 554 | 30 005 | jamais | 15 001 |
| 0 % | 100 | 17 319 | 40 779 | 49 341 | 5 | 15 000 |

- La sensibilité du prix règle la **vitesse** de la réaction. Le niveau atteint pendant une coupure durable dépend surtout de la sensibilité de la consommation (à 50 % de production, prix à la période 52 : 53 216 pour 200, 30 150 pour 500, 22 483 pour 1 000).
- Coupure totale : le prix cesse de monter quand la demande tombe à zéro, près de 3,3 fois le prix de référence.
- Le prix n'est pas monotone pendant une coupure. La propriété attendue de `specs/cas-usage/C7-embargo.md` (C7-T08, « à confirmer ») ne tient pas pour cette forme.

## Sources

- Source principale : aucune ; sourçage écarté par JF le 2026-11-27.
- Pour mémoire, non invoqué comme source : l'idée d'une réserve voulue proportionnelle à la demande se trouve dans `whelan1996supplydemand`, lu pendant la conception.
- Fiction documentée : non.
- Simplifications, marquées `@simplification` dans le `.feature` et provisoires : sensibilité fixe par bien (remplacée par la réaction des marchands, cohortes A3) ; production constante, sans réponse au prix (remplacée par une règle de production).

## Validation

- Aucun cas historique : cette règle n'est pas validée au sens de R4 (`docs/decisions/2026-11-22-constitution-et-frontiere-des-regles.md`) et ne compte pas pour la porte G2.
- Comportements vérifiés par scénarios, dans `crates/kernel/tests/features/marche_de_station.feature`, à écrire après validation puis à faire valider par JF :

| Id | Comportement |
| --- | --- |
| MP-S1 | sans coupure, prix et stock ne bougent pas ; avec une coupure, le prix monte |
| MP-S2 | après le retour de l'approvisionnement, le prix revient près du prix de référence |
| MP-S3 | à manque égal, le bien le plus sensible renchérit plus vite |
| MP-S4 | la consommation recule quand le prix monte |

- Tests techniques : l'exemple ci-dessus ; le prix n'est jamais sous le prix minimal ; reproductibilité ; chargement du fichier de règle.

## Décisions du joueur

Aucune : la formation du prix est automatique.
