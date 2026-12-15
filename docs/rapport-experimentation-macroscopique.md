# Rapport d'expérimentation macroscopique

Campagne expérimentale du modèle à 17 variables. Les coefficients restent
des paramètres d'essai ; aucune conclusion de réalisme économique n'est tirée.

- configurations : 3
- graines : 3
- horizons : 1 ans, 5 ans, 10 ans, 20 ans
- implantations : 50

Les tensions structurelles sont des lectures dérivées des états existants (stocks, capacités, disponibilité, légitimité, mécontentement, population, criminalité et restrictions). Elles ne sont pas ajoutées comme jauges. Une manifestation conditionnelle est tirée seulement si une tension dépasse son seuil ; elle peut modifier un état existant et la cause structurelle reste présente. Les crises sont évaluées à partir de la semaine 1 : l'état initial non évalué est exclu.

## Domaines effectivement produits

- **commerce** : produit.
- **transport** : produit.
- **industrie** : produit.
- **maintenance** : aucune situation produite.
- **sécurité** : produit.
- **piraterie** : aucune situation produite.
- **politique** : produit.
- **diplomatie** : aucune situation produite.
- **migration** : aucune situation produite.
- **recherche et technologie** : aucune situation produite.

## Tensions structurelles effectivement manifestées

- **economic_dependency** : aucune manifestation.
- **political_rivalry** : aucune manifestation.
- **industrial_competition** : aucune manifestation.
- **technology_dependency** : aucune manifestation.
- **social_inequality** : aucune manifestation.
- **demographic_pressure** : aucune manifestation.
- **criminality** : aucune manifestation.
- **territorial_rivalry** : aucune manifestation.

## Agrégats par configuration et horizon

| Configuration | Horizon | crises/an | durée moyenne (semaines) | récupérations | dimensions | implantations dégradées | signatures finales moyennes | dispersion sociale | semaines actives | plus longue période vide | domaines |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| sans_intervention | 1 | 9.0 | 1.4 | 9.0 | 2.0 | 0.0 | 21.0 | 165654 | 25.0 | 13.0 | politique, société, transport |
| sans_intervention | 5 | 1.8 | 1.4 | 9.0 | 2.0 | 0.0 | 19.0 | 42555 | 26.0 | 201.0 | politique, société, transport |
| sans_intervention | 10 | 0.9 | 1.4 | 9.0 | 2.0 | 0.0 | 21.0 | 1311 | 32.0 | 201.0 | politique, société, transport |
| sans_intervention | 20 | 0.5 | 1.4 | 9.0 | 2.0 | 0.0 | 20.0 | 713 | 44.0 | 201.0 | politique, société, transport |
| perturbations_conditionnelles | 1 | 9.0 | 2.1 | 8.7 | 3.3 | 0.2 | 21.0 | 354308 | 32.7 | 10.7 | commerce, industrie, politique, société, transport |
| perturbations_conditionnelles | 5 | 2.0 | 2.5 | 10.2 | 3.4 | 0.0 | 19.2 | 18547 | 137.7 | 104.1 | commerce, industrie, politique, société, transport |
| perturbations_conditionnelles | 10 | 1.0 | 2.4 | 10.5 | 3.4 | 0.0 | 19.5 | 9476 | 269.7 | 143.9 | commerce, industrie, politique, société, transport |
| perturbations_conditionnelles | 20 | 0.5 | 2.4 | 10.5 | 3.4 | 0.0 | 18.5 | 8539 | 532.9 | 143.9 | commerce, industrie, politique, société, transport |
| interventions_joueurs | 1 | 10.0 | 2.2 | 9.7 | 4.0 | 0.0 | 21.0 | 413407 | 34.3 | 11.7 | industrie, politique, société, sécurité, transport |
| interventions_joueurs | 5 | 2.5 | 2.6 | 12.3 | 4.0 | 0.0 | 19.3 | 18392 | 173.0 | 78.0 | industrie, politique, société, sécurité, transport |
| interventions_joueurs | 10 | 1.2 | 2.6 | 12.3 | 4.0 | 0.0 | 20.0 | 5758 | 347.0 | 99.3 | industrie, politique, société, sécurité, transport |
| interventions_joueurs | 20 | 0.6 | 2.6 | 12.3 | 4.0 | 0.0 | 19.3 | 4541 | 695.7 | 99.3 | industrie, politique, société, sécurité, transport |

## Influence mesurée des interventions

Comparaison à graine et horizon identiques avec le scénario perturbé correspondant :

- **livraison économique, 1 ans** : écart moyen de mécontentement `1531` et de durée de crise `0.0` semaines (valeur négative = amélioration).
- **livraison économique, 5 ans** : écart moyen de mécontentement `858` et de durée de crise `-6.0` semaines (valeur négative = amélioration).
- **livraison économique, 10 ans** : écart moyen de mécontentement `0` et de durée de crise `-6.0` semaines (valeur négative = amélioration).
- **livraison économique, 20 ans** : écart moyen de mécontentement `2381` et de durée de crise `-6.0` semaines (valeur négative = amélioration).
- **intervention sécuritaire, 1 ans** : écart moyen de mécontentement `5659` et de durée de crise `0.0` semaines (valeur négative = amélioration).
- **intervention sécuritaire, 5 ans** : écart moyen de mécontentement `0` et de durée de crise `0.0` semaines (valeur négative = amélioration).
- **intervention sécuritaire, 10 ans** : écart moyen de mécontentement `-734` et de durée de crise `0.0` semaines (valeur négative = amélioration).
- **intervention sécuritaire, 20 ans** : écart moyen de mécontentement `-6051` et de durée de crise `0.0` semaines (valeur négative = amélioration).
- **livraison de récupération, 1 ans** : écart moyen de mécontentement `-6682` et de durée de crise `-2.0` semaines (valeur négative = amélioration).
- **livraison de récupération, 5 ans** : écart moyen de mécontentement `-1349` et de durée de crise `-10.0` semaines (valeur négative = amélioration).
- **livraison de récupération, 10 ans** : écart moyen de mécontentement `2206` et de durée de crise `-10.0` semaines (valeur négative = amélioration).
- **livraison de récupération, 20 ans** : écart moyen de mécontentement `0` et de durée de crise `-10.0` semaines (valeur négative = amélioration).

## Situations concrètes observées

- À l'horizon **1 ans**, dans `perturbations_conditionnelles/food_shortage` avec la graine `20261208`, 11 crises couvrent 6 implantations ; intensité maximale `1000000`. Opportunités : consolider la récupération avant une nouvelle perturbation, livrer une implantation avant l'épuisement du stock, réparer, remplacer ou protéger une capacité industrielle, soutenir, contester ou négocier avec le pouvoir.
- À l'horizon **5 ans**, dans `perturbations_conditionnelles/food_shortage` avec la graine `20261208`, 15 crises couvrent 6 implantations ; intensité maximale `1000000`. Opportunités : consolider la récupération avant une nouvelle perturbation, livrer une implantation avant l'épuisement du stock, réparer, remplacer ou protéger une capacité industrielle, soutenir, contester ou négocier avec le pouvoir.
- À l'horizon **10 ans**, dans `perturbations_conditionnelles/food_shortage` avec la graine `20261208`, 15 crises couvrent 6 implantations ; intensité maximale `1000000`. Opportunités : consolider la récupération avant une nouvelle perturbation, livrer une implantation avant l'épuisement du stock, réparer, remplacer ou protéger une capacité industrielle, soutenir, contester ou négocier avec le pouvoir.
- À l'horizon **20 ans**, dans `perturbations_conditionnelles/food_shortage` avec la graine `20261208`, 15 crises couvrent 6 implantations ; intensité maximale `1000000`. Opportunités : consolider la récupération avant une nouvelle perturbation, livrer une implantation avant l'épuisement du stock, réparer, remplacer ou protéger une capacité industrielle, soutenir, contester ou négocier avec le pouvoir.
- À l'horizon **1 ans**, dans `perturbations_conditionnelles/food_shortage` avec la graine `20261209`, 11 crises couvrent 6 implantations ; intensité maximale `1000000`. Opportunités : consolider la récupération avant une nouvelle perturbation, livrer une implantation avant l'épuisement du stock, réparer, remplacer ou protéger une capacité industrielle, soutenir, contester ou négocier avec le pouvoir.

Les trajectoires annuelles complètes sont dans `reports/macro-experiment-trajectories.csv`, les événements dans `reports/macro-experiment-events.csv`. Les graphiques sont insérés ci-dessous.

![Trajectoires moyennes](figures/macro-trajectories.svg)

![Diversité des implantations](figures/macro-diversity.svg)

## Limites observées

Les domaines maintenance, piraterie, diplomatie, migration et recherche et technologie ne produisent aucune opportunité autonome dans cette expérience. Ils restent donc hors démonstration ludique actuelle.
