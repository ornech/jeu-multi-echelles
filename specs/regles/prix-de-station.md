# Règle : prix d'un bien dans une station selon le stock

- Statut : proposée, à valider par JF
- Date : 2026-11-27
- Porte visée : G2 (règle économique sourcée)
- Type : dynamique
- Clé de la règle : `station_price` ; version 1
- Règle sœur : `specs/regles/consommation-selon-le-prix.md`. Composant : `specs/noyau/marche-de-station.md`

## Vue d'ensemble

- Objet : après les flux d'une échéance, le prix affiché d'un bien monte quand le stock est inférieur au stock désiré et baisse quand il lui est supérieur.
- Entités et variables d'état : stock, demande de la période, prix affiché, stock désiré (calculé).
- Échelles touchées : station.
- Régime temporel : accumulation ; le prix ne change que par le fait `market.price.assessed`.
- Déclenchement : fait `market.flows.applied`, un par échéance et par ligne de marché.

## Concepts

- Ce qui émerge : la hausse pendant une coupure d'approvisionnement, le dépassement puis les oscillations, le retour au prix d'équilibre quand l'approvisionnement revient, des écarts de prix entre biens inégalement touchés.
- Ce que les acteurs perçoivent : le prix affiché. Le stock, le stock désiré et le ratio sont des vérités du moteur.
- Part d'aléa : aucune.

## Détails

### Propriétés

Lues : `flows_opening_stock`, `flows_demand`, `flows_price`, `flows_period`. Écrite : `new_price`. Table de la règle : `price_effect`.

### Forme de calcul

1. `desired_stock` = `floor_div(flows_demand * coverage_duration, flows_period)` : la demande de la durée de couverture.
2. `ratio` = `floor_div(flows_opening_stock * per_mille, desired_stock)`.
3. `x` = `max(ratio_min, min(ratio, ratio_max))`.
4. `lo` = `min(ratio_min + floor_div(x - ratio_min, ratio_step) * ratio_step, ratio_max - ratio_step)`.
5. `effect` = interpolation de `price_effect` entre `lo` et `lo + ratio_step`, comme pour le barème de demande.
6. `target` = `floor_div(flows_price * effect, per_mille)` : le prix désiré.
7. `moved` = `flows_price + floor_div(target - flows_price, floor_div(adjustment_delay, flows_period))` : le prix fait une fraction du chemin.
8. `new_price` = `max(price_floor, moved)`.

Le ratio se calcule sur le stock, la demande et le prix du début de la période, comme dans la source, où tous les flux d'un pas se calculent sur l'état du début du pas.

### Exemple

Prix 15 000 (15 crédits), demande 57 par semaine, couverture 4 semaines : stock désiré 228. Stock 182 : ratio 798, coefficient 1 354, prix désiré 20 310. Avec un délai de 15 semaines, le prix de la semaine suivante est 15 000 + 354 = 15 354.

### Paramètres

Valeurs proposées, soumises à JF (question Q1).

| Paramètre | Valeur | Statut | Provisoire |
| --- | --- | --- | --- |
| `coverage_duration` (couverture désirée) | 4 semaines, soit 2 419 200 000 ms | DÉCISION DE CONCEPTION, valeur de l'exemple de la source | oui : remplacée par une couverture tirée d'une série sourcée, propre à chaque bien |
| `adjustment_delay` (délai d'ajustement) | 15 semaines, soit 9 072 000 000 ms | idem | oui : remplacé par un délai estimé sur une série de prix sourcée |
| `per_mille` (échelle des proportions) | 1 000 | DÉCISION DE CONCEPTION | non |
| `ratio_min`, `ratio_max`, `ratio_step` (grille de la courbe) | 500, 1 500, 100 pour mille | DÉCISION DE CONCEPTION, grille de la source | non |
| `price_floor` (prix minimal) | 1 (un millième de crédit) | DÉCISION DE CONCEPTION (question Q4) | oui : remplacé par un coût de production |

Courbe `price_effect` (question Q1) : ratio de stock vers coefficient de prix, en pour mille. DÉCISION DE CONCEPTION, valeurs de l'annexe de la source ; provisoire : remplacée par une courbe estimée sur une série sourcée.

| Ratio | 500 | 600 | 700 | 800 | 900 | 1 000 | 1 100 | 1 200 | 1 300 | 1 400 | 1 500 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Coefficient | 2 000 | 1 800 | 1 550 | 1 350 | 1 150 | 1 000 | 875 | 750 | 650 | 550 | 500 |

La durée de période est une donnée de chaque ligne de marché (une semaine dans les scénarios). Le délai d'ajustement doit être au moins égal à la période, sinon la règle échoue (`division_par_zero`).

### Faits produits

- `market.price.assessed` : nouveau prix ; émetteur : moteur du monde, par cette règle.
- Lu : `market.flows.applied`.

### Comportement connu (simulation de conception, hors du noyau)

Simulation entière du 2026-11-27, barème et courbe de la source, quantités en millièmes, équilibre à 15 crédits.

| Production pendant 52 semaines | Prix à la semaine 52 | Stock vide | Prix après 520 semaines de retour |
| --- | --- | --- | --- |
| 100 % de la demande d'équilibre | 15 000 | jamais | 15 000 |
| 75 % | 21 139 | jamais | 14 999 |
| 50 % | 27 941 | semaine 11 | 14 999 |
| 20 % | 205 614 | semaine 6 | 15 002 |

- Le prix ne monte pas de façon monotone : il dépasse puis redescend, car la demande recule. La propriété attendue de `specs/cas-usage/C7-embargo.md` (C7-T08, « à confirmer ») ne tient pas pour cette forme.
- Quand la production reste inférieure à la plus petite demande du barème, la pénurie ne finit pas et le prix croît sans limite, jusqu’à l’erreur `depassement` (au-delà de sept ans pour une coupure totale). Le prix reste alors à sa dernière valeur (question Q4).

## Sources

- Source principale : `whelan1996supplydemand`, pages 5 (le prix suit les stocks), 15 (stock désiré, ratio), 18-19 (le prix comme moyen de rétablir le stock), 32-33 (équations et courbe de l'annexe).
- Choix de JF du 2026-11-27 : ce support de cours, plutôt qu'une source mesurée.
- Fiction documentée : non.
- Passage du texte au modèle :
  - repris : stock désiré proportionnel à la demande, coefficient de prix lu dans une courbe décroissante du ratio de stock, ajustement du prix avec un délai ;
  - ajouté : le prix minimal (la source suppose un prix continu qui n'atteint pas zéro ; en entiers, un prix nul ne pourrait plus remonter) ; les arrondis vers le bas ; le pas de calcul égal à la période de la ligne ;
  - simplifié : production constante, sans réponse de l'offre au prix (provisoire : règle de production) ; stock jamais négatif et demande non servie perdue, là où la source admet un stock négatif, c'est-à-dire des commandes en attente (page 26 ; provisoire : commandes en attente). Le `.feature` porte `@simplification` sur ces deux points.
- Limites : support de cours, tableaux illustratifs ; un relecteur peut le juger faible. Confrontation ultérieure possible à `sterman2000business`. Statut : a-verifier.

## Validation

- Cas historique rattaché : blocus napoléonien, 1807-1814 (`orourke2005napoleonic`, tableaux 1 et 3 ; statut a-verifier).
- Motifs portés par cette règle et la règle de consommation, ensemble. Scénarios dans `crates/kernel/tests/features/marche_de_station.feature`, à écrire après validation puis à faire valider par JF.

| Id | Motif | Critère | Origine |
| --- | --- | --- | --- |
| PX-M1 | Le prix d'un bien monte quand son approvisionnement est coupé | pendant la coupure, le prix dépasse son niveau initial ; sans coupure, il ne bouge pas | tableau 3 (prix relatifs sous blocus) |
| PX-M2 | Le sucre importé renchérit plus que les textiles en France | à la fin de la coupure, le rapport du prix du sucre à celui du textile dépasse son niveau initial | tableau 3, « Sugar/textiles France » |

- Limite des motifs, signalée à JF : la source ne donne pas la coupure bien par bien. Les scénarios coupent plus fortement le sucre (choix de conception), si bien que PX-M2 est presque acquis par construction. Les grandeurs mesurées ne sont pas reproduites : seul le sens est vérifié.
- Quantités et productions des scénarios : CHOIX FICTIF, marqués dans le `.feature`.
- Tests techniques : l'exemple ci-dessus ; à l'équilibre le prix est constant ; le prix n'est jamais inférieur au prix minimal ; reproductibilité ; chargement du fichier de règle.

## Décisions du joueur

Aucune : la formation du prix est automatique.

## Questions ouvertes

- **Q1** Valeurs de la couverture, du délai et de la courbe.
- **Q4** Prix minimal et absence de plafond.
