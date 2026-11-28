# Décision : données astronomiques de référence (corps, champs, source)

- **Date** : 2026-11-26
- **Statut** : acceptée, modifiée par 2026-11-26-carte-fichiers-locaux-export-direct.md (JF, 2026-11-26), 2026-11-27-positions-au-temps-zero.md (JF, 2026-11-27), 2026-11-26-carte-tous-les-satellites.md (JF, 2026-11-28), 2026-11-28-complements-de-l-export-astronomique.md (JF, 2026-11-28), 2026-11-28-orbites-derivees-au-depot.md (JF, 2026-11-28), 2026-11-28-taille-estimee-des-transneptuniens.md (JF, 2026-11-28)
- **Origine** : choix de JF, 2026-11-26 (deux séries de questions fermées) ; rédaction de Claude
- **Concerne** : `specs/cas-usage/C12-navigation-et-objets-mobiles.md` ; `2026-11-25-valeurs-de-catalogue-sans-source.md`
- **Raison** : afficher au plus tôt une carte du système fondée sur des données réelles, limitées à ce que le jeu utilise.

## 1. Corps retenus

- le Soleil et les huit planètes ;
- la Lune, Phobos et Deimos ;
- les astéroïdes de la ceinture principale (classes interne, centrale et externe de la base) de diamètre connu supérieur à 100 km : 210 au 2026-11-26 [@jplsbdbqueryapi].

Exclus à ce stade : géocroiseurs, troyens, autres satellites, objets transneptuniens. La liste résulte du critère à la date d'extraction ; la copie datée la fige.

## 2. Champs retenus

| Champ | Contenu |
| --- | --- |
| identité | nom, type, corps central |
| orbite | éléments orbitaux, avec leur époque et leur repère |
| taille | diamètre ou rayon moyen |
| composition | classe spectrale et albédo, quand ils existent |
| rotation | période |

La masse n'est pas retenue. Les réserves exploitables restent des valeurs du jeu : elles ne viennent pas de la base astronomique.

Couverture constatée le 2026-11-26 pour les 210 astéroïdes [@jplsbdbqueryapi] : période de rotation 210 ; classe spectrale 204 selon une classification, 154 selon l'autre. Une valeur absente reste absente : elle n'est ni estimée ni inventée.

## 3. Source

- Source : JPL [@jplsbdbqueryapi; @jplsatelements; @jplsatphyspar; @jplplanetphyspar; @jplplanetapproxpos].
- IMCCE [@imccessobft] : seulement en complément, si un champ retenu manque chez JPL.
- Chaque extraction est datée et garde, pour chaque valeur, sa source.

## 4. Propositions de Claude, confirmées par JF à l'acceptation (2026-11-26)

- Les valeurs reprises de la base portent le statut RÉEL, avec la date d'extraction.
- Les éléments des satellites sont des moyennes, que la source ne destine pas au calcul d'éphémérides [@jplsatelements] : simplification provisoire, à remplacer par des éphémérides précises.
- La carte montre d'abord des dates réelles ; la projection à l'époque du jeu reste ouverte (C12, Q2).

## 5. Points ouverts

| Point | Bloque |
| --- | --- |
| Licence : aucune licence ni droit de redistribution n'a été trouvé sur les pages de données consultées [@jplapiterms] | l'ajout des données au dépôt |
| Les planètes et les satellites ne sont publiés qu'en pages HTML sur les pages consultées : extraction ou saisie contrôlée | la spécification d'import |

## 6. Contact transmis à JPL

JPL exige un contact dans l'en-tête des requêtes automatiques [@jplapiterms]. Choix de JF du 2026-11-26 : son adresse de messagerie académique. L'outil d'import la lit dans une variable d'environnement ; elle n'est jamais écrite dans le dépôt ni dans la page ou les fichiers produits. Sans cette variable, l'outil refuse de se connecter. Elle n'est transmise à aucun autre service.

## Conséquences

- Aucun code ni aucune donnée n'est ajouté par cette décision.
- Le catalogue des astéroïdes existant (`data/catalogue/asteroide.json`) et les schémas ne changent pas avant la spécification d'import.
- Stockage : `2026-11-26-stockage-des-donnees-astronomiques.md`.
