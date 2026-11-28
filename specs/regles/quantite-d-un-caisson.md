# Règle : quantité achetée pour un caisson

- Statut : validée par JF le 2026-11-28
- Date : 2026-11-28
- Porte visée : aucune ; ne compte pour aucune porte
- Type : décision d'acteur
- Clé de la règle : `supply_container` ; version 1
- Source : `aucune` ; statut DÉCISION DE CONCEPTION ; sourçage écarté par JF le 2026-11-28 (`docs/decisions/2026-11-28-choix-du-transport.md`)
- Règle sœur : `specs/regles/depart-de-ravitaillement.md`. Composant : `specs/noyau/service-de-ravitaillement.md`

## Vue d'ensemble

- Objet : à la fin du chargement d'un caisson, la quantité achetée est la plus petite des quatre limites : le manque, le surplus, la capacité et ce que l'acheteuse peut payer.
- Entités et variables d'état : ces quatre quantités, pour un bien.
- Échelles touchées : vaisseau, station.
- Régime temporel : accumulation.
- Déclenchement : fait `supply.container.due`, un par caisson à remplir.

## Concepts

- Ce qui émerge : des caissons partiellement pleins, des livraisons qui cessent quand l'exportateur entame sa réserve ou que l'acheteuse n'a plus d'argent.
- Ce que les acteurs perçoivent : les quantités exactes, sur-le-champ (simplification provisoire).
- Part d'aléa : aucune.

## Détails

### Entrées (calculées par le composant, section 3.3)

| Variable | Contenu | Unité |
| --- | --- | --- |
| `supply_shortage` | manque du bien chez l'acheteuse | kg |
| `supply_surplus` | surplus du bien chez la vendeuse | kg |
| `supply_capacity` | capacité du caisson | kg |
| `supply_affordable` | quantité payable par l'acheteuse | kg |

Les quatre sont positives ou nulles. Le choix du bien est fait par le composant (sa section 3.5).

### Forme de calcul

1. `needed` = `supply_shortage + supply_surplus - max(supply_shortage, supply_surplus)`.
2. `fitting` = `needed + supply_capacity - max(needed, supply_capacity)`.
3. `supply_quantity` = `fitting + supply_affordable - max(fitting, supply_affordable)`.

### Exemple

Manque 25 000, surplus 57 000, capacité 10 000, payable 80 000 : 10 000. Manque 7 000 : 7 000. Payable 4 000 : 4 000. Surplus 0 : 0.

### Paramètres

Aucun.

### Faits produits

`supply.container.assessed` : `quantity`. Émetteur : moteur du monde, par cette règle. Si elle est positive, le composant écrit l'achat.

## Sources

- Source principale : aucune ; sourçage écarté par JF.
- Fiction documentée : non.
- Simplifications provisoires, marquées `@simplification` : connaissance immédiate ; achat au prix affiché, sans négociation.

## Validation

Aucun cas historique. Comportements vérifiés par les scénarios du service. Tests techniques : l'exemple ; sur des valeurs tirées au hasard, le résultat est le plus petit des quatre ; reproductibilité ; chargement du fichier de règle.

## Décisions du joueur

Aucune : le cargo est conduit par un PNJ.
