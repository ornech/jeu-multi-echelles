# Règle : départ d'une cohorte pour privation

- Statut : validée par JF le 2026-11-27, avec la modification sur la production acceptée le même jour ; arrondi du besoin, interdiction du mélange, activation et stockage tranchés par JF le 2026-11-27 (questions fermées)
- Date : 2026-11-27
- Porte visée : G3 ; ne compte pour aucune porte tant qu'aucun cas historique n'y est rattaché
- Suppose : `specs/noyau/cohortes.md` (à coder d'abord), `specs/noyau/marche-de-station.md`
- Règle : `regles/cohort_departure.toml` (créée après validation)
- Scénarios : `crates/kernel/tests/features/depart_pour_privation.feature`

## Vue d'ensemble

- Objet : au-delà de son seuil de cohésion, des membres d'une cohorte privée veulent partir, après des troubles ; ceux qui le peuvent partent.
- Entités et variables d'état : effectif de la cohorte, départs et effectif de sa période précédente, niveau de troubles.
- Échelles touchées : station.
- Régime temporel : amplification (seuil) ; les départs s'accumulent et ne reviennent pas.
- Déclenchement : à chaque période, après la dernière échéance de marché de la station à ce tick.

## Concepts

- Ce qui émerge : le dépeuplement progressif d'une station mal approvisionnée, puis la baisse de sa consommation.
- Ce que les acteurs perçoivent : rien par cette règle. Les rumeurs et les estimations, qui peuvent être fausses, relèvent d'une règle à venir (JF, 2026-11-27).
- Part d'aléa : aucune.

Un **seuil de cohésion** est la privation qu'une catégorie supporte avant que ses membres commencent à partir. Les **troubles** sont le mécontentement qui apparaît à un seuil plus bas.

## Détails

Toutes les proportions sont des entiers en pour mille. Chaque quotient est arrondi vers le bas.

### Entrée : la privation (calculée par le composant)

1. Pour chaque bien consommé par une catégorie (il a toujours une ligne dans la station) : le besoin d'un rang est le quotient par 1 000, arrondi vers le bas, de la somme des `effectif × quantité pour 1 000 habitants` de ses cohortes. Il est entier, dans l'unité du bien : un rang entièrement servi n'est jamais privé.
2. La quantité consommée par la station pendant la période sert les rangs de service dans l'ordre croissant : chaque rang reçoit au plus son besoin. Les cohortes d'un même rang subissent la même privation.
3. Privation du bien : `1000 × (besoin − reçu) / besoin`, nulle si le besoin est nul.
4. Privation H de la cohorte : moyenne des privations par bien, pondérée par les poids de sa catégorie ; nulle si la somme des poids est nulle.

Un bien ni produit ni en stock manque donc entièrement. Un bien sans poids déclaré pèse 0. Une baisse d'achat due au prix compte comme une privation (JF, 2026-11-27).

### Formule (règle `cohort_departure`)

| Symbole | Sens | Origine |
| --- | --- | --- |
| H | privation | composant |
| L | légitimité de l'autorité | paramètre, 0, provisoire |
| D | part de la cohorte partie à la période précédente | composant |
| C | poids de la contagion | donnée de la catégorie |
| R, Ru | risque encouru pour partir, pour protester | paramètres, 0, provisoires |
| S, T | seuil de départ, seuil de troubles (`T ≤ S < 1000`) | données de la catégorie |
| V | rythme maximal de départ par période | donnée de la catégorie |
| N | effectif | composant |

1. Grief : `G = H × (1000 − L) / 1000 + C × D / 1000`.
2. Excès de départ : `X = G − R − S`, borné entre 0 et `1000 − S`.
3. Candidats au départ : `N × X × V / ((1000 − S) × 1000)`, un seul arrondi.
4. Excès de troubles : `Y = G − Ru − T`, borné entre 0 et `1000 − T` ; niveau de troubles `1000 × Y / (1000 − T)`.

La règle calcule qui veut partir ; le composant fait partir ceux qui le peuvent. Dans cet incrément, tous les candidats partent : les partants sortent du monde. La migration, qui devait limiter ces départs, est supprimée (JF, 2026-11-27, `docs/decisions/2026-11-27-demographie-remplace-la-migration.md`) ; une limite viendrait d'une force présente (R).

Les candidatures se répètent à chaque période sur l'effectif restant tant que le grief dépasse le seuil. La part D vaut `1000 × départs réels / effectif` de la période précédente, 0 à la première période ou pour un effectif nul.

Exemple : la station a besoin de 57 000 kg de chaque bien et en consomme 34 200 ; à rang égal, H = 400. Travailleurs (S = 300, V = 30, 40 000) : 171 candidats, donc 171 départs. Cadres (S = 150, V = 50, 10 000) : 147.

### Paramètres de l'organisation de test

CHOIX FICTIF, provisoires, sans source (JF, 2026-11-27 : « cadres plus mobiles »).

| Catégorie | Rang | Seuil de troubles T | Seuil de départ S | Rythme V | Contagion C | Poids textile, sucre |
| --- | --- | --- | --- | --- | --- | --- |
| travailleurs | 1 | 150 | 300 | 30 | 0 | 1, 1 |
| cadres | 1 | 50 | 150 | 50 | 0 | 1, 1 |

Légitimité et risques valent 0 tant qu'aucune règle ne les calcule ; ils seront remplacés par la légitimité de l'autorité et par la présence d'une force, sans changer la formule.

### Faits produits

| Type | Contenu | Émis par |
| --- | --- | --- |
| `population.departure.defined` | catégorie, rang, seuil de troubles, seuil de départ, rythme, contagion, motif de départ | amorçage |
| `population.weight.defined` | catégorie, bien, poids | amorçage |
| `cohort.period.due` | cohorte, effectif, privation, part partie, seuils, rythme, contagion | composant |
| `cohort.departure.assessed` | candidats au départ, niveau de troubles | règle |
| `cohort.members.left` | cohorte, nombre, motif `population.emigration` | composant, si des candidats peuvent partir |

Tous en version 1, de nature `world` ; les deux définitions portent aussi le motif de création du chargement. Les cohortes se traitent par identifiant croissant. Les départs comptent à partir des échéances suivantes. Une catégorie sans `population.departure.defined` ne subit pas la règle.

Dans une station, les catégories **consommatrices** de ses cohortes (celles qui déclarent au moins une consommation) ont toutes des paramètres de départ, ou aucune : le mélange est refusé.

### Données, stockage et activation

Aucun fichier nouveau (JF, 2026-11-27) :

- `data/monde-reference/categorie_de_population.json` reçoit les colonnes facultatives `rang_de_service`, `seuil_de_troubles`, `seuil_de_depart`, `rythme_de_depart`, `poids_de_contagion` et `motif_de_depart` : toutes les six, ou aucune ;
- `data/monde-reference/consommation_par_habitant.json` reçoit la colonne facultative `poids_de_privation` ; un poids ne se donne en données que pour un bien consommé ;
- le motif `population.emigration` (destruction) entre au registre des motifs comptables ;
- vue `specs/noyau/mcd/10-population.mcd` : attributs facultatifs sur CATÉGORIE_DE_POPULATION et sur CONSOMMER, association facultative vers MOTIF_COMPTABLE pour le motif de départ ;
- la règle `cohort_departure` version 1 entre dans les règles actives : le monde de référence la subit.

### Refus et cas limites

| Code ou cas | Traitement |
| --- | --- |
| `population_bad_departure` | `T > S`, S égal à 1000 ou plus, valeur négative, rythme supérieur à 1000 ou rang nul : donnée refusée |
| `population_bad_weight` | poids négatif |
| `population_departure_exists` | seconde définition pour une catégorie, ou pour un couple catégorie et bien |
| `population_unknown_category` | catégorie non définie |
| `population_missing_departure` | dans une station, une catégorie consommatrice a des paramètres de départ et une autre non |
| `market_unknown_good` | poids d'un bien non défini |
| `unknown_reason` | motif de départ absent du registre, ou qui n'est pas de destruction |
| lignes d'une station consommées par ses cohortes à des échéances différentes | refus `cohort_deadline_mismatch` |
| échéance de marché sans flux (règle de demande en échec) | aucune évaluation de la station pour cette période |
| règle de départ absente ou en échec | aucun départ ; l'erreur remonte à l'appelant |
| candidats calculés inférieurs à 1 | aucun candidat (simplification provisoire, remplacée par un tirage, A5) |

### Choix techniques (tranchés par Claude, signalés)

- Une station est évaluée quand tous les biens consommés par ses cohortes ont eu leurs flux à ce tick ; une station dont aucune cohorte ne consomme n'est jamais évaluée.
- La part D vaut 0 si la période précédente n'a pas été évaluée.
- `min(a, b)` s'écrit `a + b − max(a, b)` : l'opération `min` reste différée dans le chargeur de règles.
- Les refus `cohort_deadline_mismatch` et `population_missing_departure` sont contrôlés à chaque déclaration qui pourrait les créer ; à l'amorçage, les paramètres de départ précèdent donc les cohortes.
- Les types de faits du composant entrent au lancement quand des paramètres de départ existent dans les données.

## Sources

- `epstein2001civil` (a-verifier), document de travail, p. 3 à 5 : grief `G = H(1 − L)`, risque net N, un agent agit si `G − N > T`. Le texte traite de la rébellion contre une autorité, pas du départ. La version publiée (`epstein2002modeling`) n'a pas été lue.
- `granovetter1978threshold` (a-verifier), p. 1422 : le seuil d'une personne est la proportion du groupe qui doit agir avant elle ; p. 1424 : la migration figure parmi les applications, ceux dont le seuil de migration est bas ayant probablement plus de ressources psychologiques et économiques ; p. 1424 et 1425 : seuils répartis uniformément, récurrence `r(t + 1) = F[r(t)]`.
- Fiction documentée, provisoire : non.
- Passage du texte au modèle, déduit par Claude et choisi par JF : le grief et le risque viennent d'Epstein ; des seuils répartis uniformément entre S et 1000 chez les membres donnent la part concernée `X / (1000 − S)`, alors que Granovetter répartit des seuils portant sur le nombre d'autres acteurs. La contagion reprend son idée sous la forme d'un terme ajouté au grief, non de sa récurrence. Chez Epstein, l'hétérogénéité porte sur H et R, ici sur le seuil ; un agent actif peut redevenir calme, ici un départ est définitif. La privation mesurée sur le marché, la moyenne pondérée, le rang de service, le rythme V, toutes les valeurs et le mot « cohésion » n'ont aucune source.
- Statut de la règle : SOURCE À VÉRIFIER.

## Validation

Aucun cas historique rattaché à ce stade ; aucun motif à reproduire. Le cas `specs/cas-usage/C10-crise-sans-joueur.md` (exode, variante V10) emploiera cette règle.

## Décisions du joueur

Aucune directe : le joueur agit sur l'approvisionnement et les prix, et voit des effets.

## Critères d'acceptation

| Id | Test (une phrase) | Nature |
| --- | --- | --- |
| DP-T01 | Après des périodes et des mouvements tirés au hasard, l'effectif total vaut l'initial, plus les entrées, moins les sorties, et reste positif ou nul. | propriété |
| DP-T02 | Rejeu et instantané redonnent effectifs, parts parties et troubles. | métamorphique |
| DP-T03 | Permuter la déclaration des cohortes donne les mêmes départs. | métamorphique |
| DP-T04 | Chaque code de refus est obtenu, l'état restant inchangé. | négatif |
| DP-T05 | Aucun fait de la règle n'est de nature `perception`. | négatif |

Les scénarios DP-S1 à DP-S5 portent la privation, les départs, les troubles, le rang de service et la contagion.
