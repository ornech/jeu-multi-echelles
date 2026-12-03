# Règle : démographie d'une cohorte

- Statut : validée par JF le 2026-11-27 (choix de fond et validation par questions fermées)
- Date : 2026-11-27
- Porte visée : G3 ; ne compte pour aucune porte tant qu'aucun cas historique n'y est rattaché
- Suppose : `specs/noyau/cohortes.md`, `specs/regles/depart-pour-privation.md`
- Décision servie : `docs/decisions/2026-11-27-demographie-remplace-la-migration.md` (acceptée)
- Règle : `regles/cohort_demography.toml` (créée après validation)
- Scénarios : `crates/kernel/tests/features/demographie.feature`

## Vue d'ensemble

- Objet : les naissances, les morts et le passage à l'âge adulte des habitants d'une station.
- Entités et variables d'état : adultes et enfants de la cohorte, naissances à rattraper, restes de calcul.
- Échelles touchées : station.
- Régime temporel : accumulation ; les naissances manquées forment une dette qui se rend peu à peu.
- Déclenchement : à chaque période, après les départs de la station à ce tick.

## Concepts

- Ce qui émerge : une station qui se renouvelle lentement, un creux de naissances en crise, puis un rattrapage, et une génération moins nombreuse des années plus tard.
- Ce que les acteurs perçoivent : rien par cette règle. Les joueurs n'ont jamais accès aux données d'une cohorte.
- Part d'aléa : aucune. Les flux sont des moyennes, sans tirage.

## Détails

Les **adultes** sont l'effectif actuel de la cohorte. Les **enfants** sont un second effectif de la même cohorte. Les **naissances à rattraper** sont les naissances manquées en crise qui pourront encore avoir lieu.

### Consommation, départs et arrivées

- Un enfant consomme une part de la consommation d'un adulte, en pour mille, donnée par sa catégorie.
- Consommation de référence d'un bien, et besoin d'un rang : somme des `(adultes × 1000 + enfants × part) × quantité pour 1000 habitants`, divisée par 1 000 000, arrondie vers le bas une seule fois. Sans enfants, la valeur est celle d'aujourd'hui.
- Les enfants partent dans la même proportion que les adultes partis pour privation : `enfants × adultes partis / adultes avant le départ`, arrondi vers le bas. Si tous les adultes partent, tous les enfants partent.
- La part partie, qui nourrit la contagion, ne compte que les adultes.
- À chaque départ d'adultes, pour privation ou par mouvement, les naissances à rattraper perdent la même proportion : `D × adultes partis / adultes avant le départ`, arrondi vers le bas, est retiré (JF, 2026-11-27). Si tous les adultes partent, la dette est nulle.
- Les adultes qui arrivent n'apportent aucune naissance à rattraper.

### Formule (règle `cohort_demography`)

| Symbole | Sens | Origine |
| --- | --- | --- |
| A, C | adultes et enfants après les départs | composant |
| H | privation de la période | composant (départ pour privation) |
| P | durée de la période, en millisecondes | composant |
| An | durée d'une année du monde, 31 557 600 000 ms | paramètre |
| n, m | naissances pour 1000 adultes, morts pour 1000 habitants, par an | données de la catégorie |
| M | surmortalité, pour 1000 par an | paramètre, 0, provisoire |
| E | années d'enfance | donnée de la catégorie |
| S | seuil de crise des naissances | donnée de la catégorie |
| q | part rattrapable des naissances manquées, pour mille | donnée de la catégorie |
| v | part de la dette rendue par période sans crise, pour mille | donnée de la catégorie |
| D | naissances à rattraper | état |

Toutes les quantités sont entières. Les flux se calculent en milliardièmes de personne, et chaque reste est gardé pour la période suivante : aucune naissance ni mort ne se perd par arrondi.

1. Part de l'année : `a = P × 1 000 000 / An`, arrondie vers le bas (une semaine : 19 164).
2. Naissances normales : `N = A × n × a`.
3. Crise : excès `X = H − S`, borné à zéro. Il y a crise si X est positif.
4. Naissances manquées : `N × X / (1000 − S)`. La dette augmente de `manquées × q / 1000`.
5. Rattrapage, sans crise et s'il reste un adulte : `D × v / 1000`, retiré de la dette.
6. Naissances : `N − manquées + rattrapage`, plus le reste précédent ; les personnes entières naissent.
7. Morts des adultes : `A × (m + M) × a` ; morts des enfants : `C × (m + M) × a` ; mêmes restes.
8. Passage à l'âge adulte : `C × a × 1000 / E`, avec son reste.

Les morts d'abord : le passage à l'âge adulte ne dépasse pas les enfants qui restent. Puis `adultes = A − morts adultes + passages` et `enfants = C + naissances − morts enfants − passages`.

Exemple, travailleurs du monde de référence, une semaine sans crise : environ 10 naissances, 10 morts et 8 passages à l'âge adulte. Avec H = 200 et S = 150, les naissances baissent d'environ 6 %.

### Valeurs du monde de référence

CHOIX FICTIF, provisoires, sans source (JF, 2026-11-27).

| Catégorie | Adultes | Enfants | n | m | E | Part d'un enfant | S | q | v |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| travailleurs | 36 000 | 8 000 | 15 | 12 | 18 | 500 | 150 | 500 | 10 |
| cadres | 9 000 | 2 000 | 15 | 12 | 18 | 500 | 50 | 500 | 10 |

La demande de départ reste 57 000 kg par semaine et par bien. La population est presque stable sans crise. La pénurie de sucre (privation d'environ 100) met les cadres en légère crise permanente : leurs naissances baissent d'environ 5 %.

### Faits produits

| Type | Contenu | Émis par |
| --- | --- | --- |
| `population.demography.defined` | catégorie, n, m, E, part d'un enfant, S, q, v, motifs de naissance et de mort | amorçage |
| `cohort.children.declared` | cohorte, enfants | amorçage, scénario |
| `cohort.demography.due` | cohorte, adultes, enfants, privation, période, paramètres, dette, restes | composant |
| `cohort.demography.assessed` | naissances, morts des adultes et des enfants, passages, dette, restes | règle |
| `cohort.demography.applied` | cohorte, naissances, morts des adultes et des enfants, passages, motifs | composant |
| `cohort.children.left` | cohorte, enfants, motif de départ | composant |

Tous en version 1, de nature `world` ; la définition porte aussi le motif de création du chargement. Les cohortes se traitent par identifiant croissant. Les mouvements de scénario existants ne concernent que les adultes.

### Données, stockage et activation

- `categorie_de_population.json` reçoit les colonnes facultatives `taux_de_naissance`, `taux_de_mort`, `annees_d_enfance`, `consommation_d_un_enfant`, `seuil_de_crise_des_naissances`, `part_rattrapable`, `rythme_de_rattrapage`, `motif_de_naissance`, `motif_de_mort` : toutes les neuf, ou aucune ;
- `cohorte.json` reçoit la colonne facultative `enfants` ;
- motifs `population.birth` (création) et `population.death` (destruction) au registre ; les enfants déclarés sont créés au motif de la convention de population (`population.initial`, `specs/noyau/cohortes.md`) ;
- vue `specs/noyau/mcd/10-population.mcd` : ces attributs facultatifs sur CATÉGORIE_DE_POPULATION et COHORTE, associations facultatives vers MOTIF_COMPTABLE ;
- la règle `cohort_demography` version 1 entre dans les règles actives.

À la validation, `specs/noyau/cohortes.md` reçoit les nouveaux effectifs (section 3.1), et son critère CH-T01 ne demande 57 000 qu'à la première échéance.

### Refus et cas limites

| Code ou cas | Traitement |
| --- | --- |
| `population_bad_demography` | valeur négative ; taux, part ou rythme au-dessus de 1000 ; années d'enfance nulles ; seuil égal à 1000 ou plus |
| `population_demography_exists` | seconde définition pour une catégorie |
| `population_demography_without_departure` | démographie d'une catégorie sans paramètres de départ (elle donne la privation) |
| `population_missing_demography` | enfants déclarés dans une catégorie sans démographie |
| `cohort_bad_count` | nombre d'enfants négatif |
| `cohort_children_exists` | seconde déclaration d'enfants |
| `cohort_unknown`, `population_unknown_category`, `unknown_reason` | comme pour les cohortes |
| station non évaluée à une période | aucune démographie pour cette période |
| aucun adulte | aucune naissance ; la dette qui reste est gardée ; les enfants vieillissent |
| règle absente ou en échec | rien ne change ; l'erreur remonte à l'appelant |

### Simplifications provisoires

| Simplification | Remplacée par |
| --- | --- |
| flux moyens, sans hasard | tirages de cohorte (A5) |
| même taux de mort à tout âge | taux par classe d'âge |
| passage à l'âge adulte par fraction, sans âge individuel | classes d'âge |
| surmortalité nulle | règle d'émeute |
| crise mesurée par la seule privation | crise tenant compte des violences |
| naissances à rattraper jamais oubliées avec le temps, ni réduites par les morts | classes d'âge |

### Choix techniques (tranchés par Claude, signalés)

- La démographie suit les départs : elle s'applique à ceux qui restent, avec la privation mesurée avant les départs.
- Les restes et la dette font partie de l'état : rejeu et instantané les redonnent.
- La durée d'une année est un paramètre de la règle (365,25 jours).
- La dette diminue à l'application du fait de départ d'adultes, sans fait propre : le rejeu la redonne.

## Sources

- Statut de la règle : SOURCE À VÉRIFIER (JF, 2026-11-27).
- Source principale : `sobotka2011recession`, page non relevée. Entrée de bibliographie au statut a-verifier ; texte non lu, seuls des résumés ont été vus le 2026-11-27.
- Source complémentaire : `preston2001demography`, chapitre de projection par cohortes, même statut.
- Fiction documentée, provisoire : non.
- Passage du texte au modèle : le bilan des naissances, des morts et du vieillissement relève de la seconde source ; la baisse des naissances en crise et leur report sont tirés de la première, qui étudie des récessions économiques dans des pays développés, non des pénuries de biens. La formule (baisse proportionnelle à l'excès de privation, dette rendue par fraction, dette emportée par les partants) et toutes les valeurs ne viennent d'aucune source : choix fictifs.
- Reste à faire : lire les textes, relever les pages, et confirmer que le rattrapage après la crise y est établi.

## Validation

Aucun cas historique rattaché à ce stade ; aucun motif à reproduire.

## Décisions du joueur

Aucune directe : le joueur agit sur l'approvisionnement et en voit les effets. La remigration par l'organisation attend ses décisions.

## Critères d'acceptation

| Id | Test (une phrase) | Nature |
| --- | --- | --- |
| DM-T01 | Après des périodes et des mouvements tirés au hasard, adultes et enfants valent l'initial, plus les entrées et les naissances, moins les sorties et les morts. | propriété |
| DM-T02 | Rejeu et instantané redonnent effectifs, dettes et restes. | métamorphique |
| DM-T03 | Permuter la déclaration des cohortes donne les mêmes faits de démographie. | métamorphique |
| DM-T04 | Chaque code de refus est obtenu, l'état restant inchangé. | négatif |
| DM-T05 | Aucun fait de la règle n'est de nature `perception`. | négatif |
| DM-T06 | Sur 520 périodes à effectif d'adultes constant, les naissances cumulées valent la partie entière de la somme exacte. | propriété |
| DM-T07 | Sans donnée de démographie, les faits sont ceux d'avant cette règle. | métamorphique |
| DM-T08 | Le monde de référence demande 57 000 à la première échéance, et chaque effectif varie de moins de 1 % en 52 semaines. | exemple |
| DM-T09 | Un départ d'adultes, de l'une ou l'autre origine, retire la même part des naissances à rattraper ; une arrivée n'en ajoute aucune. | propriété |

Les scénarios DM-S1 à DM-S4 portent le renouvellement, les enfants à charge, la crise des naissances et le rattrapage.
