# Composant : définition et admission des règles

- Statut : validée par JF le 2026-11-25 ; modifications du 2026-11-26 (propriétaire d'une variable, type sans lecteur, déclencheur) validées par JF le 2026-11-26 ; scénarios : `crates/kernel/tests/features/definition_des_regles.feature` (à valider)
- Date : 2026-11-25
- Porte visée : phase 2 (première règle sourcée, porte G2)
- Origine : décisions acceptées du 2026-11-25 : `typologie-des-regles`, `admission-des-regles`, `source-et-citation-des-regles`, `decisions-pnj-par-regle`, `catalogue-des-types-de-faits` ; réponses de JF du 2026-11-25

## 1. Objet

Dire ce qu'est une règle déclarée, ce que le moteur contrôle avant de l'accepter et comment elle lui parvient. Aucune règle de jeu n'est écrite ici : la première règle sourcée de G2 en sera la première utilisatrice, dans sa propre spécification (`specs/regles/`).

Hors périmètre : l'expression du calcul d'une règle (section 7), le schéma JSON définitif de `rule.defined`, le validateur d'intentions, le chargeur (code).

## 2. Concepts

| Terme | Sens |
| --- | --- |
| règle | définition d'un phénomène, d'un des quatre types : dynamique, conséquence, information, décision d'acteur |
| version de règle | état daté d'une règle ; une règle a une ou plusieurs versions, chacune en vigueur à partir d'un tick |
| fait `rule.defined` | fait de définition portant une version de règle ; le noyau ne lit jamais de fichier |
| propriété déclarée | variable du monde ou propriété de catalogue qu'une règle lit ou écrit |
| paramètre | valeur numérique de donnée, avec son statut ; jamais écrite dans la forme |
| catalogue des types de faits | ensemble des schémas `schemas/facts/*.v<N>.schema.json` |
| émetteur | catégorie qui produit un type de fait : règle, validateur d'intentions, noyau |

## 3. Ce que contient une règle

Une règle tient en un seul fichier TOML versionné dans le dépôt (décision `format-des-fichiers-de-regles`, qui remplace F3 de `catalogue-des-types-de-faits`), chargé comme un seul fait `rule.defined` (F4). Elle déclare :

1. une clé stable, une version, le tick d'entrée en vigueur ;
2. son type (un seul des quatre) ;
3. les propriétés qu'elle lit et celles qu'elle écrit (A1) ;
4. le type de fait qui la déclenche, les types qu'elle émet et ceux qu'elle lit, avec la version de chaque type (A2, C3, F2 ; `specs/noyau/chargeur-de-regles.md`, section 2) ;
5. la source et le statut de sa forme (C1) ;
6. ses paramètres, chacun avec valeur, unité, statut et, s'il est provisoire, le phénomène qui le remplacera (A3, C1) ;
7. sa forme de calcul (section 7).

Une règle de décision d'acteur émet des faits `world` avec `produced_by` = (clé, version) de la règle (D2).

## 4. Contrôles au chargement

Le moteur refuse de démarrer, et nomme la cause, dans chacun des cas suivants. Aucune valeur de repli n'existe.

| Contrôle | Cas refusé | Origine |
| --- | --- | --- |
| propriété lue | une feuille de catalogue n'a pas la propriété que la règle lit | A1 |
| propriétaire d'une variable | une variable lue ou écrite, hors propriété de catalogue, a zéro ou deux propriétaires (règle qui l'écrit, ou type de fait qui l'apporte ; les versions d'une même règle ou d'un même type comptent pour un) | A2, décision `2026-11-26-proprietaire-de-variable-regle-ou-fait.md` |
| paramètre | un nombre figure dans la forme au lieu d'un paramètre ; un paramètre sans statut ; un paramètre provisoire sans phénomène de remplacement | A3, C1 |
| forme fictive | forme fictive qui ne relève d'aucune exception consignée | C2 |
| type de fait sans émetteur | un type que ni une règle, ni le validateur d'intentions, ni le noyau n'émet | C4, D4 |
| émetteur non autorisé | un fait émis par une règle hors de ses types déclarés | D3 |
| version de règle | deux versions d'une même règle avec le même tick d'entrée ; une version sans tick | A4 |
| version de type | une règle déclare lire une version de type qui n'existe pas | F2 |

Avertissements, sans refus :

- une règle lit la version v1 d'un type alors qu'une version plus récente existe (F2) ; l'avertissement nomme la règle, le type et les deux versions ;
- aucune règle ne lit un type de fait (C4, décision `2026-11-26-fait-sans-lecteur-avertissement.md`) ; l'avertissement nomme le type.

Les contrôles propres à l'application d'une règle (champs émis, lecture des variables, cycles) sont dans `specs/noyau/application-des-regles.md`, section 3.2.

## 5. Catalogue des types de faits et émetteurs

Le catalogue des types de faits est l'ensemble des schémas existants dans `schemas/facts/` ; aucun index séparé (réponse de JF). Le contrôle C4 le lit :

- les émetteurs d'un type viennent de `x-emitters` dans son schéma ;
- les variables qu'il apporte viennent de `x-variables` dans son schéma : pour chaque nom de variable, le champ qui porte sa valeur et, pour une table, les champs qui forment ses clés ;
- les lecteurs viennent des déclarations des règles.

Un type né d'un ordre du joueur (exemple : démarrage des moteurs) déclare l'émetteur « validateur d'intentions » dans `x-emitters`. Il n'est donc pas exempté de C4. Qui émet le fait « ordre reçu » reste supposé être le validateur ; à confirmer à la spécification du validateur.

## 6. Version datée et rejeu

Au rejeu, la version d'une règle appliquée à un tick est celle en vigueur à ce tick (A4). Les faits `rule.defined` sont horodatés dans le FactLog : le rejeu complet et le rejeu depuis un instantané appliquent les mêmes versions. Un fait émis par une règle porte la version qui l'a produit.

Un changement de forme crée une nouvelle version. Un changement de valeur de paramètre en crée aussi une, pour que le rejeu reste identique.

## 7. Questions ouvertes pour JF

1. **Expression du calcul.** Tranchée le 2026-11-25 par JF : formule déclarative restreinte (décision `2026-11-25-forme-de-calcul-des-regles.md`, acceptée). Syntaxe à spécifier avec la première règle.
2. **Prise en charge d'un PNJ** par un joueur (D1) : hors de ce module.

## 8. Scénarios d'acceptation (à écrire en `.feature` après validation)

Liste, sans Gherkin tant que la spécification n'est pas validée :

1. une règle qui lit une propriété absente du catalogue : démarrage refusé, la feuille est nommée ;
2. une variable avec deux propriétaires, ou sans propriétaire : démarrage refusé ; une variable apportée par un seul type de fait est acceptée ;
3. un nombre écrit dans la forme au lieu d'un paramètre : démarrage refusé ;
4. un paramètre provisoire sans phénomène de remplacement : démarrage refusé ;
5. un type de fait que personne n'émet : démarrage refusé ; un type émis par le validateur d'intentions est accepté ;
6. un type de fait que personne ne lit : chargement accepté, avertissement nommant le type ;
7. une règle qui lit v1 d'un type ayant une v2 : avertissement nommant la règle et le type ;
8. deux versions de règle, rejeu complet et rejeu depuis instantané : même état à chaque tick ;
9. une règle de décision d'acteur : ses faits portent la clé et la version de la règle.

## 9. Tests techniques

- le fait `rule.defined` est refusé s'il contient un flottant pour une valeur qui se compte ;
- le chargement est déterministe : mêmes fichiers, mêmes faits de définition, même ordre ;
- aucun contrôle de la section 4 ne dépend d'une chaîne affichable (A12).
