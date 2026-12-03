# Composant : cohortes et consommation de référence

- Statut : validée par JF le 2026-11-27, avec la modification sur la production acceptée le même jour ; période unique par station ajoutée le même jour (choix de JF, question fermée)
- Amendement du 2026-12-03, à la demande de JF : le motif des effectifs déclarés passe dans la convention de population (§3.1, 3.3, 3.4)
- Date : 2026-11-27
- Porte visée : G3 (premier incrément des exigences A3 ; A5 non couverte)
- Suppose : `specs/noyau/marche-de-station.md`, `specs/noyau/marche-au-lancement.md`, `specs/noyau/conservation.md`
- Scénarios : `crates/kernel/tests/features/cohortes.feature`

## 1. Objet

Une **cohorte** est un groupe d'habitants d'une station dont le moteur tient l'effectif, sans simuler ses membres un par un. Sa **catégorie sociale** est définie par l'organisation au pouvoir dans la station. Dans ce premier incrément, les cohortes fixent la consommation de référence du marché de leur station.

Réponses de JF du 2026-11-27 : premier usage, la consommation ; une cohorte est un lieu, une catégorie et un effectif ; elle agit sur la quantité seule ; les effectifs changent par des faits (déplacement, entrée, sortie) ; les catégories viennent des données de l'organisation au pouvoir, désignée par son nom dans un champ de la station distinct du propriétaire. Une organisation de test est créée, à corriger plus tard.

Hors périmètre : seuil de cohésion et départs qu'il provoque (`specs/regles/depart-pour-privation.md`), changement de l'organisation au pouvoir, statuts de l'organisation, rumeurs et estimations, traits et distributions, matérialisation d'individus, tirages de cohorte (A5), effet d'une pénurie sur la population, revenus, sensibilité au prix propre à une catégorie, durée d'un trajet, affichage des effectifs.

## 2. Exigences couvertes

| Exigence | Renvoi | Décision(s) |
| --- | --- | --- |
| A3 (en partie : effectifs agrégés, aucune matérialisation) | architecture §12 | `docs/decisions/2026-11-27-reports-avant-porte-g2.md` |
| A2 entiers et conservation | architecture §8 | `specs/noyau/conservation.md` |
| aucune donnée du monde dans le code | `CLAUDE.md` | `docs/decisions/2026-11-22-aucune-donnee-du-monde-dans-le-code.md` |
| A12 aucune chaîne affichable | architecture | `docs/decisions/2026-11-20-internationalisation.md` |
| A15 le joueur ne reçoit que des croyances | architecture | section 3.7 |

## 3. Entrées et sorties

### 3.1 Données de départ

| Fichier | Contenu |
| --- | --- |
| `data/monde-reference/organisation.json` | identifiant, nom unique, type, identifiant des statuts |
| `data/monde-reference/lieu.json` | ajout du champ `organisation_au_pouvoir` : nom d'une organisation, ou nul |
| `data/monde-reference/categorie_de_population.json` | identifiant, code, désignation (clé de libellé), nom de l'organisation |
| `data/monde-reference/consommation_par_habitant.json` | catégorie, bien, quantité pour 1 000 habitants et par période, durée de la période |
| `data/monde-reference/cohorte.json` | identifiant, lieu, catégorie, effectif ; enfants, facultatif (`specs/regles/demographie.md`) |
| `data/catalogue/motif_comptable.json` | ajout du sens de chaque motif (création ou destruction) et du motif `population.initial` (création) |
| `data/catalogue/convention_de_population.json` | motif des effectifs déclarés (`population.initial`), DÉCISION DE CONCEPTION ; entité CONVENTION_DE_POPULATION de la vue 10 |

Statut de toutes les valeurs : CHOIX FICTIF, sans source (`docs/decisions/2026-11-25-valeurs-de-catalogue-sans-source.md`) ; l'organisation de test et ses catégories sont provisoires.

Organisation de test : identifiant 35, nom `regie_test_b1`, type `test`, statuts 36 sans aucun attribut ; au pouvoir à la station B1 (lieu 1). Le propriétaire du lieu ne change pas.

| Catégorie | Code | Désignation | Effectif à B1 | Identifiant de cohorte |
| --- | --- | --- | --- | --- |
| `worker` (travailleurs) | 1 | `population.worker` | 36 000 | 33 |
| `manager` (cadres) | 2 | `population.manager` | 9 000 | 34 |

| Catégorie | Textile, kg pour 1 000 habitants | Sucre, kg pour 1 000 habitants | Période |
| --- | --- | --- | --- |
| `worker` | 1 000 | 1 000 | 604 800 000 ms |
| `manager` | 1 700 | 1 700 | 604 800 000 ms |

Avec les enfants de ces cohortes (`specs/regles/demographie.md`, valeurs du monde de référence), la consommation de référence de chaque bien à B1 vaut 57 000 kg à la première échéance, comme les lignes de marché ; elle suit ensuite la population.

### 3.2 Consommation de référence

À chaque échéance d'une ligne (station, bien) :

1. Les cohortes **consommatrices** sont celles de la station dont la catégorie déclare une consommation de ce bien, effectif nul compris.
2. S'il n'y en a aucune, la consommation de référence est celle de la ligne.
3. Sinon, elle vaut le quotient entier, arrondi vers le bas, de la somme des `effectif × quantité pour 1 000 habitants` par 1 000. Un seul arrondi, sur la somme. La valeur de la ligne est alors ignorée. La part des enfants dans cette somme est donnée par `specs/regles/demographie.md`.
4. `market.period.due` porte la valeur retenue. Les règles `station_demand` et `station_price` ne changent pas.

La valeur de la ligne est une simplification provisoire, employée tant que la station n'a pas d'habitants déclarés. La somme est une DÉCISION DE CONCEPTION, source `aucune`, sourçage écarté par JF le 2026-11-27 ; simplification provisoire, remplacée par un modèle de demande fondé. Le `.feature` porte `@simplification`.

### 3.3 Faits

| Type | Contenu | Émis par |
| --- | --- | --- |
| `organization.declared` | organisation, nom, type | amorçage |
| `place.authority.declared` | lieu, nom de l'organisation au pouvoir | amorçage |
| `population.category.defined` | code, désignation, nom de l'organisation, motif de création | amorçage |
| `population.consumption.defined` | code de catégorie, code de bien, quantité pour 1 000 habitants, période, motif de création | amorçage |
| `population.convention.defined` (définition) | motif des effectifs déclarés, motif de création | amorçage, après les motifs |
| `cohort.declared` | cohorte, station, code de catégorie, effectif | moteur du monde (état initial, scénario) |
| `cohort.members.moved` | cohorte de départ, cohorte d'arrivée, nombre | moteur du monde (scénario) |
| `cohort.members.entered` | cohorte, nombre, motif de création | moteur du monde (scénario) |
| `cohort.members.left` | cohorte, nombre, motif de destruction | moteur du monde (scénario) |

Tous en version 1, de nature `world`, avec leur schéma créé avec le code. Les définitions portent le motif de création du chargement, comme les autres définitions du catalogue.

- L'effectif déclaré est une création au motif que nomme la convention de population ; le code ne le nomme pas.
- Un déplacement ne crée ni ne détruit personne ; il relie deux cohortes quelconques, de stations et de catégories égales ou non, sans durée (simplification provisoire, remplacée par le transport).
- Une entrée ou une sortie du monde porte un motif du registre, dans le bon sens.
- Un mouvement compte à partir de la première échéance traitée après lui ; les échéances au tick du mouvement ou avant passent d'abord.
- En production, seuls les faits d'amorçage existent : aucun point d'écriture publique n'émet de mouvement. Les scénarios les injectent.

Ordre d'amorçage, inséré dans celui de `specs/noyau/marche-au-lancement.md` : après les biens, les organisations, les catégories puis les consommations ; après les lignes de marché, les pouvoirs sur les lieux puis les cohortes. Chaque groupe suit les identifiants croissants.

### 3.4 Refus

| Code | Cas |
| --- | --- |
| `organization_exists` | identifiant ou nom d'organisation déjà pris |
| `organization_unknown` | catégorie ou pouvoir qui nomme une organisation non déclarée |
| `place_authority_exists` | second pouvoir déclaré sur un lieu |
| `population_convention_exists` | convention définie deux fois |
| `unknown_reason` | convention dont le motif est absent du registre ou de destruction |
| `population_convention_missing` | cohorte ou enfants déclarés sans convention de population |
| `population_category_exists` | catégorie définie deux fois |
| `population_unknown_category` | consommation ou cohorte d'une catégorie non définie |
| `population_consumption_exists` | consommation définie deux fois pour un couple catégorie et bien |
| `market_unknown_good` | consommation d'un bien non défini |
| `population_bad_consumption` | quantité négative, ou période nulle |
| `cohort_exists` | identifiant déjà pris, ou seconde cohorte de la même catégorie dans la station |
| `cohort_unknown_station` | station, ou lieu d'un pouvoir, qui n'est pas un lieu créé |
| `cohort_foreign_category` | catégorie d'une autre organisation que celle au pouvoir, ou station sans organisation au pouvoir |
| `cohort_missing_line` | un bien consommé par la catégorie n'a pas de ligne dans la station, à la déclaration d'une cohorte ou d'une consommation |
| `cohort_period_mismatch` | une cohorte consommatrice et une ligne de la station n'ont pas la même période, ou deux biens consommés dans la station n'ont pas la même période |
| `cohort_unknown` | mouvement d'une cohorte inconnue |
| `cohort_bad_count` | effectif déclaré négatif, ou mouvement d'un nombre nul ou négatif |
| `cohort_same` | déplacement d'une cohorte vers elle-même |
| `cohort_insufficient_headcount` | plus de partants que l'effectif |
| `unknown_reason` | motif absent du registre, ou de mauvais sens |

Un dépassement d'entier, à un mouvement ou à une échéance, est l'erreur `depassement` ; l'état est inchangé. Un refus à l'amorçage annule le lancement entier.

### 3.5 État et rejeu

Organisations, pouvoirs, catégories, consommations et effectifs se déduisent des seuls faits ; ils figurent dans l'instantané et l'empreinte d'état.

### 3.6 Données du monde stockées

Les tables nouvelles suivent `specs/noyau/stockage-du-monde-postgresql.md`. Modifications du modèle de données :

- vue 1 : l'entité ORGANISATION reçoit l'attribut `nom`, unique ;
- vue 9 : l'entité MOTIF_COMPTABLE reçoit l'attribut `sens`, création ou destruction (choisi par JF le 2026-11-27, question fermée) ; le fait `ledger.reason.defined` le porte, en version 1 amendée, aucun FactLog n'étant conservé ;
- vue nouvelle `specs/noyau/mcd/10-population.mcd` : CATÉGORIE_DE_POPULATION (identifiant, code, désignation), COHORTE (identifiant, effectif) ; EXERCER_LE_POUVOIR (un lieu a au plus une organisation au pouvoir), DÉFINIR (chaque catégorie relève d'une organisation), HABITER (cohorte, lieu), RELEVER_DE (cohorte, catégorie), CONSOMMER (catégorie, bien : quantité pour 1 000 habitants, période).

### 3.7 Ce que le joueur peut savoir

Réponses de JF du 2026-11-27 : le joueur n'accède jamais aux données d'une cohorte (effectif, consommation, seuils) ; il en voit les effets et peut tenter de l'influencer, par exemple par un blocus. Son personnage peut entendre des rumeurs (« les dockers grondent ») ou estimer une foule : ce sont des croyances, qui peuvent être fausses (exigence A15). Ce composant n'écrit aucun fait de perception.

## 4. Invariants

- **CH-I1** L'effectif total vaut l'effectif initial, plus les entrées, moins les sorties.
- **CH-I2** Aucun effectif n'est négatif ; tout effectif est un entier.
- **CH-I3** Le FactLog seul redonne catégories, consommations et cohortes.
- **CH-I4** Une station sans cohorte consommatrice se comporte comme avant ce composant.
- **CH-I5** L'ordre de déclaration des cohortes ne change pas la consommation de référence.
- **CH-I6** Aucun nom de catégorie ni d'organisation de la section 3.1 dans le code hors tests.
- **CH-I8** La catégorie de chaque cohorte relève de l'organisation au pouvoir dans sa station.
- **CH-I9** Dans chaque station peuplée, chaque bien consommé a une ligne ; sa production peut être nulle (JF, 2026-11-27 : la station doit produire ce que ses habitants consomment).
- **CH-I10** Dans chaque station, tous les biens consommés ont la même période (JF, 2026-11-27, question fermée).
- **CH-I7** Aucun fait de population n'est de nature `perception` : aucune donnée de cohorte n'atteint un personnage par ce composant.

## 5. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| CH-T01 | section 3.1 | Le monde de référence se charge avec l'organisation de test, deux catégories, deux cohortes à B1 et deux à la colonie, et la première échéance de B1 porte 57 000. | exemple |
| CH-T02 | CH-I1 | Après une suite de mouvements, acceptés et refusés, le total suit les entrées et les sorties. | propriété |
| CH-T03 | CH-I3 | Le rejeu et l'instantané redonnent les mêmes effectifs et la même empreinte. | métamorphique |
| CH-T04 | section 3.1 | La base et les fichiers donnent les mêmes octets de FactLog. | propriété |
| CH-T05 | section 3.4 | Chaque code de refus est obtenu, l'état restant inchangé. | négatif |
| CH-T06 | CH-I4, CH-I5 | Sans cohorte, les faits de marché sont inchangés ; permuter les cohortes ne change pas la valeur. | métamorphique |
| CH-T07 | section 3.3 | Le garde d'écriture n'admet aucune écriture publique de mouvement. | négatif |
| CH-T08 | CH-I7 | Le schéma de chaque fait de population n'admet que la nature `world`. | négatif |
| CH-T09 | CH-I10 | Deux biens de périodes différentes consommés dans une station sont refusés, à la déclaration d'une consommation comme d'une cohorte, même à échéances alors égales ; deux stations peuvent avoir des périodes différentes. | négatif |

Les scénarios CH-S1 à CH-S4 portent la consommation de référence, les mouvements, les catégories de l'organisation au pouvoir et les lignes exigées. CH-I8 et CH-I9 sont couverts par CH-S3, CH-S4 et CH-T05.

## 6. Cas limites

| Cas | Traitement |
| --- | --- |
| toutes les cohortes consommatrices à zéro | consommation de référence nulle ; le prix suit la règle |
| station sans marché | seules les cohortes d'une catégorie sans consommation y sont admises |
| catégorie sans consommation | ses cohortes ne sont consommatrices d'aucun bien |
| mouvement à zéro après le départ de tous | la cohorte reste, d'effectif nul |

## 7. Choix techniques (tranchés par Claude, signalés)

- La somme est calculée par le composant, pas par une règle de `regles/` : la forme restreinte des règles n'additionne pas une liste.
- La consommation est donnée pour 1 000 habitants, dans l'unité du bien : aucune conversion d'unité dans le code.
- La consommation par habitant est attachée à la catégorie, la même dans toutes les stations qui la comptent.
- Le nom de l'organisation est un identifiant sans espace, pas une chaîne affichée (A12). Le code de catégorie est unique dans tout le monde.
- Les statuts vides de l'organisation de test existent parce que le modèle de données en exige ; leur contenu attend sa spécification.
- Termes à ajouter au glossaire avant le code : catégorie de population (`PopulationCategory`), effectif (`headcount`), consommation par habitant (`PerCapitaConsumption`), cohorte consommatrice (`consuming cohort`), mouvement de population (`PopulationMovement`), organisation au pouvoir (`PlaceAuthority`).

## 8. Questions ouvertes

Aucune question ouverte.

## 9. Sources

Aucune : la forme de calcul est une décision de conception (sourçage écarté par JF le 2026-11-27).
