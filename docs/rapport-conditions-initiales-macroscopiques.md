# Rapport d'expérimentation macroscopique

Campagne expérimentale du modèle à 17 variables. Les coefficients restent
des paramètres d'essai ; aucune conclusion de réalisme économique n'est tirée.

- configurations : 4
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
- **demographic_pressure** : manifestée.
- **criminality** : aucune manifestation.
- **territorial_rivalry** : aucune manifestation.

## Agrégats par configuration et horizon

| Configuration | Horizon | crises/an | durée moyenne (semaines) | récupérations | dimensions | implantations dégradées | signatures finales moyennes | dispersion sociale | semaines actives | plus longue période vide | domaines |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| reference | 20 | 0.5 | 1.4 | 9.0 | 2.0 | 0.0 | 20.0 | 713 | 44.0 | 201.0 | politique, société, transport |
| rivalites_politiques_securitaires | 20 | 0.4 | 1.5 | 8.0 | 5.0 | 0.0 | 25.3 | 1713 | 132.3 | 43.3 | commerce, politique, société, sécurité, transport |
| dependance_economique_industrielle | 20 | 1.1 | 3.4 | 21.7 | 6.0 | 0.0 | 27.7 | 34005 | 214.7 | 35.3 | commerce, politique, société, sécurité, transport |
| inegalites_demographie_technologie | 20 | 0.5 | 3.0 | 11.0 | 5.3 | 0.0 | 27.0 | 22488 | 163.3 | 33.0 | commerce, politique, société, sécurité, transport |

## Influence mesurée des interventions

Comparaison à graine et horizon identiques avec le scénario perturbé correspondant :


## Situations concrètes observées

- À l'horizon **20 ans**, dans `dependance_economique_industrielle/baseline` avec la graine `20261208`, 21 crises couvrent 12 implantations ; intensité maximale `1000000`. Opportunités : consolider la récupération avant une nouvelle perturbation, escorter un flux ou fournir une information de sécurité, livrer une implantation avant l'épuisement du stock, négocier une restriction ou ouvrir une route commerciale, soutenir, contester ou négocier avec le pouvoir, sécuriser une dépendance d'approvisionnement.
- À l'horizon **20 ans**, dans `dependance_economique_industrielle/baseline` avec la graine `20261209`, 24 crises couvrent 12 implantations ; intensité maximale `1000000`. Opportunités : consolider la récupération avant une nouvelle perturbation, escorter un flux ou fournir une information de sécurité, livrer une implantation avant l'épuisement du stock, négocier une restriction ou ouvrir une route commerciale, soutenir, contester ou négocier avec le pouvoir, sécuriser une dépendance d'approvisionnement.
- À l'horizon **20 ans**, dans `dependance_economique_industrielle/baseline` avec la graine `20261210`, 20 crises couvrent 12 implantations ; intensité maximale `1000000`. Opportunités : consolider la récupération avant une nouvelle perturbation, escorter un flux ou fournir une information de sécurité, livrer une implantation avant l'épuisement du stock, négocier une restriction ou ouvrir une route commerciale, soutenir, contester ou négocier avec le pouvoir, sécuriser une dépendance d'approvisionnement.
- À l'horizon **20 ans**, dans `inegalites_demographie_technologie/baseline` avec la graine `20261208`, 11 crises couvrent 7 implantations ; intensité maximale `1000000`. Opportunités : consolider la récupération avant une nouvelle perturbation, escorter un flux ou fournir une information de sécurité, livrer une implantation avant l'épuisement du stock, négocier une restriction ou ouvrir une route commerciale, soutenir, contester ou négocier avec le pouvoir, sécuriser une dépendance d'approvisionnement.
- À l'horizon **20 ans**, dans `inegalites_demographie_technologie/baseline` avec la graine `20261209`, 12 crises couvrent 7 implantations ; intensité maximale `1000000`. Opportunités : consolider la récupération avant une nouvelle perturbation, escorter un flux ou fournir une information de sécurité, livrer une implantation avant l'épuisement du stock, négocier une restriction ou ouvrir une route commerciale, soutenir, contester ou négocier avec le pouvoir, sécuriser une dépendance d'approvisionnement.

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

Les trajectoires annuelles complètes sont dans `reports/macro-initial-conditions-trajectories.csv`, les événements dans `reports/macro-initial-conditions-events.csv`. Les graphiques sont insérés ci-dessous.

![Trajectoires moyennes](figures/macro-initial-conditions-trajectories.svg)

![Diversité des implantations](figures/macro-initial-conditions-diversity.svg)

## Limites observées

Les domaines maintenance, piraterie, diplomatie, migration et recherche et technologie ne produisent aucune opportunité autonome dans cette expérience. Ils restent donc hors démonstration ludique actuelle.
