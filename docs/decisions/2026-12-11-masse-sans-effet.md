# Décision proposée : aucune masse n'intervient dans le jeu

- **Date** : 2026-12-11
- **Statut** : proposée ; seul JF peut la passer au statut acceptée
- **Origine** : consigne de JF du 2026-12-11 (« plus d'influence du poids, ni de gestion des masses des vaisseaux ou des réacteurs pour quoi que ce soit, c'est un choix de conception »). Remplace `2026-12-10-masse-cargo-sans-effet.md` ; complète `2026-11-28-vol-carburant-et-panne.md` et `2026-11-25-acceleration-des-vaisseaux.md`.

## Décision

Choix de conception : la masse n'existe pas dans le jeu. Ni la masse à vide, ni celle de la cargaison, du carburant, des équipements, des propulseurs ou d'un vaisseau remorqué n'entre dans un calcul.

1. **Accélération** : choisie par le pilote, de 1 mm/s² jusqu'à un plafond fixé par la classe. Elle ne dépend plus d'un rapport poussée/masse.
2. **Carburant** : chaque propulseur déclare un débit (propriété `fuel_flow`, en g/s, à pleine accélération). Le débit d'un vaisseau est la somme de ses propulseurs, proportionnel à l'accélération choisie : brûlé = débit × (accélération ÷ plafond) × durée, en entiers, arrondi au kg supérieur. Panne sèche quand le réservoir est vide.
3. **Remorquage** : sans aucun effet sur l'accélération ni sur la consommation.
4. **Valeurs** : tirées du calibrage existant (débit = poussée ÷ vitesse d'éjection de chaque propulseur ; plafond de 9 810 mm/s² pour toutes les classes). Statut : CHOIX FICTIF.
5. Poussée, vitesse d'éjection et masses disparaissent des données et des faits.

## Conséquences

- Specs et `.feature` touchant la masse sont réécrits ; JF a donné son accord pour modifier les `.feature` validés concernés.
- Plus d'équation de la fusée : la consommation est linéaire.
