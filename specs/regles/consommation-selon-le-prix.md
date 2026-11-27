# Règle : consommation d'une station selon le prix

- Statut : validée par JF le 2026-11-27
- Date : 2026-11-27
- Porte visée : phase 2 (livrable « marché d'une station »)
- Type : dynamique
- Clé de la règle : `station_demand` ; version 1
- Source : `aucune` ; statut DÉCISION DE CONCEPTION ; sourçage écarté par JF le 2026-11-27
- Règle sœur : `specs/regles/prix-de-station.md`. Composant : `specs/noyau/marche-de-station.md`

## Vue d'ensemble

- Objet : à chaque échéance de marché, la quantité d'un bien demandée par une station recule quand le prix dépasse le prix de référence et augmente quand il passe dessous.
- Entités et variables d'état : prix affiché ; consommation de référence, prix de référence et sensibilité de la consommation (données de la ligne de marché).
- Échelles touchées : station.
- Régime temporel : sans mémoire ; la règle s'évalue une fois par échéance.
- Déclenchement : fait `market.period.due`.

## Concepts

- Ce qui émerge : la consommation qui se réduit en pénurie et freine la hausse des prix. Rien de cela n'est codé.
- Ce que les acteurs perçoivent : le prix affiché. La quantité demandée et la quantité non servie sont des vérités du moteur.
- Part d'aléa : aucune.

## Détails

### Propriétés

Lues : `due_price`, `due_reference_demand`, `due_reference_price`, `due_demand_sensitivity`. Écrite : `quantity_demanded`.

### Forme de calcul

1. `demand_gap` = `floor_div(due_reference_demand * (due_price - due_reference_price), due_reference_price)` : la quantité que représente l'écart de prix, à proportion égale.
2. `drop` = `floor_div(demand_gap * due_demand_sensitivity, per_mille)`.
3. `quantity_demanded` = `max(zero, due_reference_demand - drop)`.

Les quotients sont arrondis vers le bas. L'opération `max`, admise (K3) mais pas encore réalisée, est décrite dans `specs/noyau/chargeur-de-regles.md`, section 11.

### Exemple

Référence : 57 000 unités au prix 15 000 ; sensibilité 500. Au prix 16 500 (+10 %) : écart 5 700, recul 2 850, demande 54 150 (−5 %). Au prix 45 000 ou plus, la demande est nulle.

### Paramètres

| Paramètre | Valeur | Statut | Provisoire |
| --- | --- | --- | --- |
| `per_mille` (échelle des proportions) | 1 000 | DÉCISION DE CONCEPTION | non |
| `zero` (constante de calcul) | 0 | DÉCISION DE CONCEPTION | non |

Consommation de référence, prix de référence et sensibilité de la consommation sont des données de chaque ligne de marché. Valeurs des exemples : CHOIX FICTIF. Aucune valeur du monde de jeu n'est posée par cette spécification.

### Faits produits

- `market.demand.assessed` : quantité demandée ; émetteur : moteur du monde, par cette règle.
- Lu : `market.period.due`.

## Sources

- Source principale : aucune ; sourçage écarté par JF le 2026-11-27.
- Fiction documentée : non.
- Simplification, marquée `@simplification` dans le `.feature` et provisoire : demande linéaire autour d'une référence, sans revenu, population ni substitution entre biens ; remplacée par la demande des cohortes (A3).

## Validation

- Aucun cas historique : règle non validée au sens de R4, hors de la porte G2.
- Scénario porté : MP-S4, défini dans `specs/regles/prix-de-station.md`.
- Tests techniques : au prix de référence, la demande égale la référence ; elle ne croît jamais avec le prix ; elle n'est jamais négative ; l'exemple ci-dessus.

## Décisions du joueur

Aucune : la consommation est automatique.
