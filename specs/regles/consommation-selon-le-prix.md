# Règle : consommation d'une station selon le prix

- Statut : proposée, à valider par JF
- Date : 2026-11-27
- Porte visée : G2
- Type : dynamique
- Clé de la règle : `station_demand` ; version 1
- Règle sœur : `specs/regles/prix-de-station.md`. Composant : `specs/noyau/marche-de-station.md`

## Vue d'ensemble

- Objet : à chaque échéance de marché, la quantité d'un bien demandée par une station, d'autant plus faible que le prix affiché est élevé.
- Entités et variables d'état : station, bien, prix affiché, barème de demande de la station pour ce bien (donnée du monde).
- Échelles touchées : station.
- Régime temporel : sans mémoire ; la règle s'évalue une fois par échéance.
- Déclenchement : fait `market.period.due`.

## Concepts

- Ce qui émerge : la consommation qui se réduit en pénurie, le retour vers un équilibre quand le prix a monté. Rien de cela n'est codé.
- Ce que les acteurs perçoivent : le prix affiché. La quantité demandée et la quantité non servie sont des vérités du moteur.
- Part d'aléa : aucune.

## Détails

### Propriétés

Lues : `due_station`, `due_good`, `due_price`, `due_grid_min`, `due_grid_max`, `due_grid_step`, table `demand_schedule` (station, bien, prix). Écrite : `quantity_demanded`.

### Forme de calcul

Le barème donne une quantité pour des prix régulièrement espacés. Entre deux points, la quantité s'obtient par interpolation linéaire ; hors de la grille, elle vaut celle du point extrême (question Q2).

1. `x` = prix ramené dans la grille : `max(due_grid_min, min(due_price, due_grid_max))`.
2. `lo` = point du barème au-dessous de `x` : `min(due_grid_min + floor_div(x - due_grid_min, due_grid_step) * due_grid_step, due_grid_max - due_grid_step)`.
3. `low_value` = `lookup(demand_schedule, due_station, due_good, lo)`.
4. `high_value` = `lookup(demand_schedule, due_station, due_good, lo + due_grid_step)`.
5. `quantity_demanded` = `low_value + floor_div((high_value - low_value) * (x - lo), due_grid_step)`.

Les quotients sont arrondis vers le bas. `min` et `max` sont des opérations déjà admises (K3) mais pas encore réalisées : voir `specs/noyau/chargeur-de-regles.md`, section 11.

Exemple, avec le barème de la source (chemises par semaine) : 73 à 10, 57 à 15. À un prix de 12,500 : 73 + (57 − 73) × 2,5 / 5 = 65.

### Paramètres

Aucun paramètre dans la règle. Le barème est une donnée du monde, propre à chaque station et à chaque bien : ses valeurs entrent par les faits `market.demand_point.declared`.

| Donnée | Valeur | Statut | Provisoire |
| --- | --- | --- | --- |
| barème de demande | posé par chaque scénario ; la source donne un exemple pour un bien (annexe) | DÉCISION DE CONCEPTION (chiffres) ; forme sourcée | oui : remplacé par un barème tiré d'une série sourcée, ou par la demande des cohortes (A3) |

Aucune valeur du monde de jeu n'est posée par cette spécification.

### Faits produits

- `market.demand.assessed` : quantité demandée ; émetteur : moteur du monde, par cette règle.
- Lus : `market.period.due`, `market.demand_point.declared`.

## Sources

- Source principale : `whelan1996supplydemand`, pages 13 à 15 (barème de demande décroissant) et 32 (tableau de l'annexe).
- Choix de JF du 2026-11-27 : la source fonde la forme (un tableau décroissant) ; les chiffres sont des décisions de conception.
- Fiction documentée : non.
- Passage du texte au modèle :
  - repris : la demande lue dans un tableau décroissant en fonction du prix ;
  - ajouté : l'arrondi entier. L'interpolation linéaire et le maintien de la valeur extrême sont ceux des fonctions graphiques de l'outil de simulation employé par le cours ; le texte ne les énonce pas (question Q2) ;
  - simplifié : un seul barème, sans revenu, population ni substitution entre biens ; la source écarte les biens non conservables (page 26). Provisoire : remplacé par la demande des cohortes (A3). Le `.feature` porte `@simplification`.
  - non repris : l'échelon de demande ajouté dans l'exemple de la source.
- Limite : support de cours, tableaux non mesurés. Statut de la source : a-verifier.

## Validation

- Cas historique rattaché : blocus napoléonien, 1807-1814 (`orourke2005napoleonic`).
- Motifs portés, avec la règle de prix : PX-M1 et PX-M2, définis dans `specs/regles/prix-de-station.md`.
- Tests techniques : aux points du barème, la règle rend la valeur du barème ; entre deux points, la valeur est comprise entre les deux ; elle ne croît jamais avec le prix si le barème ne croît pas ; hors grille, valeur extrême ; point manquant, `cle_absente`.

## Décisions du joueur

Aucune : la consommation est automatique.

## Questions ouvertes

- **Q2** Interpolation entre les points du barème (proposée) ou paliers.
