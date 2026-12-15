# Rapport d'expérimentation macroscopique

Campagne expérimentale du modèle à 17 variables. Les coefficients restent
des paramètres d'essai ; aucune conclusion de réalisme économique n'est tirée.

- configurations : 2
- graines : 3
- horizons : 20 ans
- implantations : 50

Les tensions structurelles sont des lectures dérivées des états existants (stocks, capacités, disponibilité, légitimité, mécontentement, population, criminalité et restrictions). Elles ne sont pas ajoutées comme jauges. Une manifestation conditionnelle est tirée seulement si une tension dépasse son seuil ; elle peut modifier un état existant et la cause structurelle reste présente. Les crises sont évaluées à partir de la semaine 1 : l'état initial non évalué est exclu.

## Domaines effectivement produits

- **commerce** : produit.
- **transport** : produit.
- **industrie** : aucune situation produite.
- **maintenance** : aucune situation produite.
- **sécurité** : produit.
- **piraterie** : aucune situation produite.
- **politique** : produit.
- **diplomatie** : aucune situation produite.
- **migration** : aucune situation produite.
- **recherche et technologie** : aucune situation produite.

## Tensions structurelles effectivement manifestées

- **economic_dependency** : manifestée.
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
| prototype_actuel | 20 | 0.5 | 1.4 | 9.0 | 2.0 | 0.0 | 20.0 | 713 | 44.0 | 201.0 | politique, société, transport |
| tensions_structurelles | 20 | 0.3 | 1.0 | 7.0 | 5.0 | 0.0 | 24.0 | 11858 | 127.7 | 45.0 | commerce, politique, société, sécurité, transport |

## Influence mesurée des interventions

Comparaison à graine et horizon identiques avec le scénario perturbé correspondant :


## Situations concrètes observées

- À l'horizon **20 ans**, dans `prototype_actuel/baseline` avec la graine `20261208`, 9 crises couvrent 5 implantations ; intensité maximale `744648`. Opportunités : consolider la récupération avant une nouvelle perturbation, livrer une implantation avant l'épuisement du stock, soutenir, contester ou négocier avec le pouvoir.
- À l'horizon **20 ans**, dans `prototype_actuel/baseline` avec la graine `20261209`, 9 crises couvrent 5 implantations ; intensité maximale `744648`. Opportunités : consolider la récupération avant une nouvelle perturbation, livrer une implantation avant l'épuisement du stock, soutenir, contester ou négocier avec le pouvoir.
- À l'horizon **20 ans**, dans `prototype_actuel/baseline` avec la graine `20261210`, 9 crises couvrent 5 implantations ; intensité maximale `744648`. Opportunités : consolider la récupération avant une nouvelle perturbation, livrer une implantation avant l'épuisement du stock, soutenir, contester ou négocier avec le pouvoir.
- À l'horizon **20 ans**, dans `tensions_structurelles/baseline` avec la graine `20261210`, 7 crises couvrent 5 implantations ; intensité maximale `691950`. Opportunités : consolider la récupération avant une nouvelle perturbation, escorter un flux ou fournir une information de sécurité, livrer une implantation avant l'épuisement du stock, négocier une restriction ou ouvrir une route commerciale, soutenir, contester ou négocier avec le pouvoir, sécuriser une dépendance d'approvisionnement.
- À l'horizon **20 ans**, dans `tensions_structurelles/baseline` avec la graine `20261208`, 7 crises couvrent 5 implantations ; intensité maximale `668950`. Opportunités : consolider la récupération avant une nouvelle perturbation, escorter un flux ou fournir une information de sécurité, livrer une implantation avant l'épuisement du stock, négocier une restriction ou ouvrir une route commerciale, soutenir, contester ou négocier avec le pouvoir, sécuriser une dépendance d'approvisionnement.

## Situations exploitables effectivement générées

Une opportunité générique n'est retenue ici que si une manifestation lui donne un lieu, un pouvoir concerné, un objectif, des actions, des contraintes et des conséquences possibles.

- **S17 — approvisionnement alimentaire insuffisant** à `areo-60e`, organisation concernée `hellas` : objectif — rétablir un flux de marchandises ; actions — livrer, acheter, rationner ; contraintes — stock disponible, route sûre, restrictions commerciales ; conséquences — stock, prix, mécontentement, population.
- **S17 — approvisionnement alimentaire insuffisant** à `areo-70e`, organisation concernée `hellas` : objectif — rétablir un flux de marchandises ; actions — livrer, acheter, rationner ; contraintes — stock disponible, route sûre, restrictions commerciales ; conséquences — stock, prix, mécontentement, population.
- **S26 — approvisionnement alimentaire insuffisant** à `hellas`, organisation concernée `hellas` : objectif — rétablir un flux de marchandises ; actions — livrer, acheter, rationner ; contraintes — stock disponible, route sûre, restrictions commerciales ; conséquences — stock, prix, mécontentement, population.
- **S26 — approvisionnement alimentaire insuffisant** à `hadriacus`, organisation concernée `hellas` : objectif — rétablir un flux de marchandises ; actions — livrer, acheter, rationner ; contraintes — stock disponible, route sûre, restrictions commerciales ; conséquences — stock, prix, mécontentement, population.
- **S26 — approvisionnement alimentaire insuffisant** à `peneus`, organisation concernée `hellas` : objectif — rétablir un flux de marchandises ; actions — livrer, acheter, rationner ; contraintes — stock disponible, route sûre, restrictions commerciales ; conséquences — stock, prix, mécontentement, population.
- **S2 — escalade entre organisations** à `kourou`, organisation concernée `kourou` : objectif — éviter l'extension de la confrontation ; actions — désamorcer, escorter, imposer une restriction ; contraintes — capacité d'intervention, attribution, délai ; conséquences — sécurité, commerce, légitimité.
- **S10 — rivalité entre organisations** à `tycho`, organisation concernée `tycho` : objectif — préserver l'accès ou modifier le rapport de force ; actions — concurrencer, négocier, soutenir un allié ; contraintes — restriction, capacité industrielle, information ; conséquences — prix, flux, attitude.
- **S15 — tension structurelle devenue manifeste** à `station-lunaire-2`, organisation concernée `tycho` : objectif — réduire la dépendance sans supprimer sa cause ; actions — ravitailler, réparer, négocier, protéger ; contraintes — cause persistante, information, moyens disponibles ; conséquences — état de la tension, stocks, prix, légitimité.
- **S15 — tension structurelle devenue manifeste** à `vesta-l2`, organisation concernée `ceinture` : objectif — réduire la dépendance sans supprimer sa cause ; actions — ravitailler, réparer, négocier, protéger ; contraintes — cause persistante, information, moyens disponibles ; conséquences — état de la tension, stocks, prix, légitimité.
- **S16 — tension structurelle devenue manifeste** à `phobos-l2`, organisation concernée `tharsis` : objectif — réduire la dépendance sans supprimer sa cause ; actions — ravitailler, réparer, négocier, protéger ; contraintes — cause persistante, information, moyens disponibles ; conséquences — état de la tension, stocks, prix, légitimité.
- **S20 — tension structurelle devenue manifeste** à `ahuna`, organisation concernée `ceres` : objectif — réduire la dépendance sans supprimer sa cause ; actions — ravitailler, réparer, négocier, protéger ; contraintes — cause persistante, information, moyens disponibles ; conséquences — état de la tension, stocks, prix, légitimité.
- **S23 — tension structurelle devenue manifeste** à `phobos-l1`, organisation concernée `tharsis` : objectif — réduire la dépendance sans supprimer sa cause ; actions — ravitailler, réparer, négocier, protéger ; contraintes — cause persistante, information, moyens disponibles ; conséquences — état de la tension, stocks, prix, légitimité.

Les trajectoires annuelles complètes sont dans `reports/macro-structural-trajectories.csv`, les événements dans `reports/macro-structural-events.csv`. Les graphiques sont insérés ci-dessous.

![Trajectoires moyennes](figures/macro-structural-trajectories.svg)

![Diversité des implantations](figures/macro-structural-diversity.svg)

## Limites observées

Les domaines maintenance, piraterie, diplomatie, migration et recherche et technologie ne produisent aucune opportunité autonome dans cette expérience. Ils restent donc hors démonstration ludique actuelle.
