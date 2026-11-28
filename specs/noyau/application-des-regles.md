# Composant du noyau : application des règles

- Statut : validée par JF le 2026-11-26
- Date : 2026-11-26
- Porte visée : G2 (première règle sourcée)
- Suppose : `docs/decisions/2026-11-26-fait-sans-lecteur-avertissement.md` et `docs/decisions/2026-11-26-proprietaire-de-variable-regle-ou-fait.md`
- Complète : `specs/noyau/definition-des-regles.md` (ce qu'est une règle, contrôles au chargement) et `specs/noyau/chargeur-de-regles.md` (fichier de règle, expression)

## 1. Objet

Quand un fait déclencheur est enregistré, le noyau applique les règles en vigueur qui l'attendent : il lit leurs entrées, évalue leurs expressions et enregistre les faits qu'elles déclarent. Le résultat ne dépend que des faits déjà enregistrés.

Hors périmètre, à spécifier avec la première règle ou le premier module qui l'exige :

- les producteurs des faits déclencheurs et des faits sources (validateur d'intentions, règle de transport) ; les tests les injectent par le support de test du noyau ;
- les règles déclenchées par le temps ;
- la lecture, au moment d'appliquer une règle, d'une propriété de catalogue ou d'une valeur d'état d'une entité ;
- la conversion entre versions d'un type de fait ;
- les contrôles de conservation et de faisabilité physique des faits de règle (`docs/decisions/2026-11-25-decisions-pnj-par-regle.md`, D3), à écrire avec la première règle qui déplace une quantité comptée ;
- la propagation des définitions et des tables d'une région à une autre ;
- la révocation d'une valeur de table et sa date d'effet future ;
- le catalogue qui donne un nom aux codes de classes.

## 2. Exigences couvertes

| Exigence | Renvoi à l'architecture | Décision(s) qui la précisent |
| --- | --- | --- |
| A1, A3, A4 (admission), C3 (règles liées par type de fait) | section 16 | `docs/decisions/2026-11-25-admission-des-regles.md`, `docs/decisions/2026-11-25-source-et-citation-des-regles.md` |
| A2, C4 modifiées | section 16 | les deux décisions citées en tête |
| K1 à K4 (forme de calcul) | section 16 | `docs/decisions/2026-11-25-forme-de-calcul-des-regles.md`, `docs/decisions/2026-11-26-syntaxe-forme-de-calcul.md` |
| D2 à D4 (faits émis par des règles) | section 16 | `docs/decisions/2026-11-25-decisions-pnj-par-regle.md` |
| F2, F4 (versions de types, noyau sans fichier) | section 16 | `docs/decisions/2026-11-25-catalogue-des-types-de-faits.md` |

## 3. Entrées et sorties

| Sens | Nom | Contenu (types abstraits : entier, identifiant, fait) |
| --- | --- | --- |
| entrée | définition de type de fait (`fact_type.defined`) | type, version, émetteurs, champs, variables apportées |
| entrée | définition de règle (`rule.defined`) | contenu produit par le chargeur |
| entrée | fait source ou déclencheur | type, version, champs entiers |
| sortie | faits de règle | faits `world` enregistrés dans le FactLog |
| sortie | refus de chargement | code, noms en cause |
| sortie | avertissement | code, noms en cause |
| sortie | erreur d'application | règle, version, étape, cause, fait déclencheur |

### 3.1 Types de faits traités par les règles

Le noyau ne lit aucun fichier (F4). Un chargeur extérieur transforme chaque schéma de `schemas/facts/` utile aux règles (cité par une règle, ou apportant une variable) en un fait de définition `fact_type.defined`, comme chaque fichier de règle devient un `rule.defined`.

Les faits de ces types partagent une seule forme dans le noyau : type, version, champs à plat dont les valeurs sont des entiers (identifiants d'entités et codes de classes compris). Un type nouveau n'exige donc aucun code. À l'écriture, le noyau refuse un fait de ce genre dont l'émetteur n'est pas autorisé, ou dont les champs ne sont pas exactement ceux de sa définition.

Les types qui ont déjà une forme propre dans le noyau (définitions, créations, départ d'un vaisseau, Logbook) ne peuvent ni déclencher une règle ni être émis par elle dans cette version.

### 3.2 Enregistrement des définitions

Les définitions s'enregistrent par lot : types, puis règles. Le noyau contrôle le lot entier, avec les définitions déjà enregistrées, avant d'en écrire le premier fait. Un seul refus : aucun fait du lot n'est enregistré.

Aux contrôles de `specs/noyau/definition-des-regles.md` (section 4) s'ajoutent ceux qu'exige l'application. Les contrôles sur les cycles et les types portent sur toutes les versions des règles.

| Code | Cas refusé |
| --- | --- |
| `type_non_traitable` | un type défini par le lot ou cité par une règle a déjà une forme propre dans le noyau, ou un champ d'un type cité n'est pas un entier |
| `champs_non_conformes` | les champs d'une émission ne sont pas exactement ceux du type émis |
| `emetteur_non_moteur` | un type émis par une règle n'admet pas le moteur du monde comme émetteur |
| `variable_apportee_par_une_regle` | un type qui apporte des variables figure dans les émissions d'une règle |
| `lecture_non_resoluble` | une variable lue ne relève d'aucun cas de la section 3.3, ou son type source n'est pas dans les types lus par la règle |
| `nature_incompatible` | une table utilisée ailleurs qu'en premier argument de `lookup`, ou avec un nombre de clés différent du sien ; une valeur simple en premier argument de `lookup` |
| `cycle_de_declenchement` | le graphe « type déclencheur vers types émis » contient un cycle |

### 3.3 Lecture des variables

| Cas | Déclaration | Valeur lue |
| --- | --- | --- |
| valeur apportée par le déclencheur | le type déclencheur apporte la variable, sans clé | le champ désigné, dans le fait déclencheur |
| valeur transmise par une règle | la règle propriétaire est la seule à émettre le type déclencheur, et chacune de ses émissions de ce type porte la variable dans un même champ | ce champ, dans le fait déclencheur (C3) |
| table | un type source apporte la variable, avec des clés | pour chaque suite de clés, la valeur du dernier fait source enregistré |

« Dernier » s'entend dans l'ordre du FactLog, parmi les faits enregistrés avant le déclencheur : un décret enregistré après l'arrivée d'un flux ne s'applique pas à ce flux, même au même tick. Une suite de clés sans fait source donne l'erreur `cle_absente`, sans valeur de repli.

Une propriété de catalogue est contrôlée au chargement (A1) ; sa lecture à l'application n'est pas spécifiée et donne `propriete_absente`.

Les valeurs des séries qu'une règle déclare, et le cas où elle ne s'applique pas encore, sont dans `specs/noyau/series-des-regles.md`.

### 3.4 Application

1. Un fait est enregistré au tick *t*. S'il est d'un type et d'une version qu'une règle déclare comme déclencheur, le noyau l'applique dans le même appel.
2. Pour chaque clé de règle, la version en vigueur est celle dont le tick d'entrée est le plus grand inférieur ou égal à *t*, parmi les définitions déjà enregistrées. La règle est retenue si cette version attend ce déclencheur. Aucune application rétroactive.
3. Les règles retenues s'appliquent dans l'ordre des octets de leur clé.
4. Pour une règle : lecture des variables, évaluation des étapes, évaluation des conditions, calcul de toutes les émissions ; puis enregistrement, dans l'ordre du fichier.
5. Les faits produits sont traités à leur tour, en file, dans l'ordre de leur enregistrement (largeur d'abord). Une règle s'applique une seule fois à un déclencheur donné.

Chaque fait produit a :

| Champ de l'enveloppe | Valeur |
| --- | --- |
| nature | `world` |
| tick, région, lieu, `correlation_id` | ceux du déclencheur |
| `causation_id` | identifiant du déclencheur |
| `produced_by` | règle (clé, version) |
| émetteur | moteur du monde |
| `executor`, `orderer` | nuls : l'autorité qui décide se lit dans le déclencheur désigné par la cause (réponse de JF du 2026-11-26) |

### 3.5 Erreurs d'application

Une erreur d'évaluation (codes de `specs/noyau/chargeur-de-regles.md`, section 4) ne produit aucun fait de la règle concernée pour ce déclencheur. Le déclencheur reste enregistré et les autres règles s'appliquent. L'appelant reçoit l'erreur typée. L'erreur n'entre pas dans le FactLog ; sa consignation ailleurs n'est pas spécifiée ici.

Un flux sans tarif décrété pour son produit et son origine est une telle erreur (`cle_absente`) : le libre-échange se décrète au taux zéro (réponse de JF du 2026-11-26).

### 3.6 Rejeu

Le rejeu applique les faits enregistrés ; il ne réexécute aucune règle. Les règles connues, les types connus et les valeurs des tables se déduisent des seuls faits enregistrés, à l'identique après un rejeu complet et après un rejeu depuis un instantané.

### 3.7 Données à créer pour les deux règles de G2

Schémas créés avec le code, après validation (C4). Aucune valeur du monde n'est posée ici.

| Type (version 1) | Émetteur | Champs | Variables apportées (clés) |
| --- | --- | --- | --- |
| `goods.flow.arrived` | moteur du monde | masse, produit, origine, juridiction | `flow_mass`, `flow_product_class`, `flow_origin_class`, `flow_jurisdiction` |
| `tariff.decreed` | validateur d'intentions | juridiction, produit, origine, taux | `tariff_table` (juridiction, produit, origine) |
| `duty.assessed` | moteur du monde | droit dû, masse déclarée | aucune |
| `goods.flow.evaded` | moteur du monde | masse contournée | aucune |
| `licence.requested` | validateur d'intentions | autorité, classe du demandeur, produit, origine | `request_authority`, `requester_class`, `request_product_class`, `request_origin_class` |
| `licence.statute.declared` | moteur du monde (état initial, scénario) | autorité, demandeur, produit, origine, décision | `licence_statute` (autorité, demandeur, produit, origine) |
| `licence.granted`, `licence.denied` | moteur du monde | aucun | aucune |

Les fichiers de `regles/` changent en conséquence et restent en version 1 (`docs/decisions/2026-11-26-version-de-regle-avant-premier-monde.md`) : le tarif devient une étape qui consulte `tariff_table` ; la décision de licence consulte `licence_statute` avec l'autorité comme première clé. Le contenu des deux règles validées (entrées, calcul, résultats) ne change pas. La modification du statut d'une autorité en cours de partie est hors périmètre.

## 4. Invariants

- **AR-I1** Les faits produits ne dépendent que des faits enregistrés avant eux : mêmes faits, mêmes faits produits, mêmes identifiants, même ordre.
- **AR-I2** Tout fait de règle porte la clé et la version en vigueur à son tick, et pour cause son déclencheur.
- **AR-I3** Le type d'un fait de règle figure dans les émissions de cette version ; le noyau n'offre aucun autre moyen d'enregistrer un fait produit par une règle.
- **AR-I4** Une règle produit pour un déclencheur tous ses faits, ou aucun.
- **AR-I5** Aucune valeur de repli : une lecture impossible est un refus au chargement ou une erreur d'application.
- **AR-I6** Le rejeu ne réexécute pas les règles et reconstruit les mêmes règles, types et tables.
- **AR-I7** Un lot de définitions refusé laisse le FactLog inchangé.

## 5. Critères d'acceptation

| Id | Exigence ou porte | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| AR-T01 | porte G2 | Les scénarios DD-M1, DD-M2, DD-M3 et LI-M1 passent sur le noyau, avec les fichiers de `regles/`. | porte |
| AR-T02 | AR-I1 | La même suite de faits injectée deux fois donne les mêmes octets de FactLog. | propriété |
| AR-T03 | AR-I2 | Avec deux versions d'une règle, les déclencheurs avant et après le tick d'entrée produisent des faits portant chacun la bonne version et leur cause. | propriété |
| AR-T04 | AR-I3 | Aucun fait produit par une règle n'a un type absent de ses émissions. | propriété |
| AR-T05 | AR-I4 | Une règle dont la seconde émission échoue à l'évaluation n'enregistre pas la première, et une autre règle sur le même déclencheur s'applique. | négatif |
| AR-T06 | AR-I5 | Un flux sans tarif décrété donne `cle_absente`, sans aucun fait de droit. | négatif |
| AR-T07 | section 3.3 | Un décret enregistré après un flux au même tick ne change pas le droit de ce flux et s'applique au suivant. | propriété |
| AR-T08 | AR-I6 | Rejeu complet et rejeu depuis un instantané donnent le même état, et le flux injecté ensuite produit le même fait dans les deux cas. | métamorphique |
| AR-T09 | AR-I7 | Pour chaque code de la section 3.2, un lot fautif est refusé avec ce code et le FactLog est inchangé. | négatif |
| AR-T10 | section 3.4 | Deux règles sur un même déclencheur produisent leurs faits dans l'ordre des clés, quel que soit l'ordre du lot. | métamorphique |
| AR-T11 | section 3.4 | Une chaîne de deux règles enregistre ses faits en largeur d'abord, au même tick. | propriété |
| AR-T12 | section 3.1 | Un fait générique avec un champ manquant, un champ en trop ou un émetteur non autorisé est refusé à l'écriture. | négatif |

## 6. Cas limites

| Situation | Comportement | Critère ou question |
| --- | --- | --- |
| masse nulle ou part contournée nulle | les faits sont émis avec la valeur zéro | AR-T01 |
| condition ni 0 ni 1 | erreur `condition_non_booleenne`, aucun fait de la règle | AR-T05 |
| aucune règle en vigueur au tick du déclencheur | aucun fait, aucune erreur | AR-T03 |
| définition enregistrée après le déclencheur, même tick | ne s'applique pas à lui | AR-T03 |
| deux faits sources pour la même suite de clés | le dernier enregistré vaut | AR-T07 |
| dépassement d'entier | erreur `depassement`, état inchangé | AR-T05 |

## 7. Questions ouvertes

- **Q4** Un PNJ demandeur de licence, ou une règle de transport qui produit les arrivées, émettrait un type qui apporte des variables : la décision sur le propriétaire l'interdit. Bloque : ces règles futures.

## 8. Sources

Aucune : composant technique, sans règle de jeu. Les sources des deux règles sont dans leurs spécifications.
