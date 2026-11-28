# Règle : décision de départ d'un cargo de ravitaillement

- Statut : validée par JF le 2026-11-28
- Date : 2026-11-28
- Porte visée : aucune ; ne compte pour aucune porte
- Type : décision d'acteur
- Clé de la règle : `supply_departure` ; version 1
- Source : `aucune` ; statut DÉCISION DE CONCEPTION ; sourçage écarté par JF le 2026-11-28 (`docs/decisions/2026-11-28-choix-du-transport.md`)
- Règle sœur : `specs/regles/quantite-d-un-caisson.md`. Composant : `specs/noyau/service-de-ravitaillement.md`

## Vue d'ensemble

- Objet : un cargo vide décide de charger là où il est, d'aller à vide chercher une marchandise, ou d'attendre.
- Entités et variables d'état : quantité chargeable ici (vers l'autre lieu) et là-bas (vers ce lieu).
- Échelles touchées : vaisseau, station.
- Régime temporel : amplification (seuil).
- Déclenchement : fait `supply.call.due`, écrit par le composant aux moments de sa section 3.4.

## Concepts

- Ce qui émerge : des allers-retours dont le rythme suit les échéances des marchés, des attentes quand rien ne manque assez, des trajets à vide.
- Ce que les acteurs perçoivent : le cargo connaît stocks, caisses et prix des deux lieux sur-le-champ. Simplification provisoire, à remplacer par le modèle des connaissances.
- Part d'aléa : aucune.

## Détails

### Entrées

La **quantité chargeable** d'un lieu vers l'autre est ce que le second manque, que le premier a en trop et que le second peut payer, tous biens réunis. Le composant la calcule (sa section 3.3).

| Variable | Contenu | Unité |
| --- | --- | --- |
| `supply_loadable_here` | chargeable depuis le lieu où est le cargo | kg |
| `supply_loadable_there` | chargeable depuis l'autre lieu | kg |

### Forme de calcul

1. `ratio_here` = `floor_div(supply_loadable_here, departure_threshold)`.
2. `supply_load` = `one + ratio_here - max(one, ratio_here)` : 1 dès le seuil atteint, sinon 0.
3. `ratio_there` = `floor_div(supply_loadable_there, departure_threshold)`.
4. `supply_relocate` = `(one - supply_load) * (one + ratio_there - max(one, ratio_there))` : aller à vide, seulement s'il n'y a pas à charger ici.

### Exemple

Seuil 10 000 kg. Chargeable ici 6 000, là-bas 40 000 : pas de chargement, départ à vide. Chargeable ici 12 000 : chargement, quelle que soit la valeur là-bas. 6 000 et 9 999 : attente.

### Paramètres

| Paramètre | Valeur | Statut | Provisoire |
| --- | --- | --- | --- |
| `departure_threshold` (seuil de départ) | 10 000 kg | DÉCISION DE CONCEPTION (JF) | oui : remplacé par le choix d'un porteur selon son gain |
| `one` (constante de calcul) | 1 | DÉCISION DE CONCEPTION | non |

### Faits produits

`supply.call.assessed` : `load` (0 ou 1), `relocate` (0 ou 1). Émetteur : moteur du monde, par cette règle. Le composant agit selon ces deux valeurs.

## Sources

- Source principale : aucune ; sourçage écarté par JF.
- Fiction documentée : non.
- Simplifications provisoires, marquées `@simplification` : seuil fixe ; connaissance immédiate.

## Validation

Aucun cas historique. Comportements vérifiés par les scénarios de `specs/noyau/service-de-ravitaillement.md`. Tests techniques : les trois cas de l'exemple, aux bornes 9 999 et 10 000 ; reproductibilité ; chargement du fichier de règle.

## Décisions du joueur

Aucune : le cargo est conduit par un PNJ.
