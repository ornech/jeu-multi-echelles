# Composant : chargeur de règles (fichier TOML → fait `rule.defined`)

- Statut : validée par JF le 2026-11-26 (accord donné en demandant la suite du travail ; opérations `min`, `max`, `seuil` différées) ; modifications du 2026-11-26 (déclencheur, émissions, placement de l'analyseur) validées par JF le 2026-11-26, réalisées
- Date : 2026-11-26
- Porte visée : phase 2 (première règle sourcée, porte G2)
- Origine : décisions acceptées `2026-11-25-forme-de-calcul-des-regles.md` (K1 à K4) et `2026-11-26-syntaxe-forme-de-calcul.md` (F1 à F4) ; `specs/noyau/definition-des-regles.md` (validée : contenu d'une règle, contrôles au chargement)

## 1. Objet

Lire un fichier de `regles/`, en vérifier la syntaxe et la forme, et produire le contenu du fait `rule.defined` que le noyau recevra. Le chargeur est extérieur au noyau (le noyau ne lit jamais de fichier). L'analyseur et l'évaluateur d'expression sont des composants du noyau (F4) ; le moteur les applique selon `specs/noyau/application-des-regles.md`.

Partage des contrôles (un fait à un seul endroit) :
- le chargeur contrôle ce que le fichier seul permet de dire : syntaxe TOML, structure, noms déclarés, absence de littéral numérique, de flottant et d'opération inconnue ;
- le moteur garde les contrôles de `definition-des-regles.md` section 4, qui exigent les catalogues et les autres règles (propriété présente au catalogue, propriétaire unique, émetteurs, versions).

Hors périmètre : le schéma JSON définitif de `rule.defined`, le catalogue des types de faits, la virgule fixe (les valeurs sont des entiers ; une échelle est un paramètre entier, comme `per_mille`).

## 2. Structure d'un fichier de règle

Un fichier TOML par règle, dans `regles/`. Le nom du fichier est la clé de la règle.

| Champ | Contenu | Obligatoire |
| --- | --- | --- |
| `key`, `version`, `entry_tick` | clé stable, version, tick d'entrée en vigueur (entiers) | oui |
| `type` | `dynamic`, `consequence`, `information` ou `actor_decision` | oui |
| `reads`, `writes` | listes de noms de propriétés | oui (peut être vide) |
| `consumes` | types de faits lus, avec version : `"goods.flow.arrived@1"` | oui |
| `trigger` | le type de fait, avec version, qui déclenche la règle ; il figure dans `consumes` | oui |
| `[source]` | `key` (clé de `docs/sources.bib`), `page` facultative, `status` (statut de la forme) | oui |
| `[[parameters]]` | `name`, `value` (entier), `unit`, `status`, `provisional`, `replaced_by` (exigé si `provisional`) | autant que de paramètres |
| `[[steps]]` | `name`, `expr` : une expression par nom produit, dans l'ordre d'évaluation | au moins une |
| `[[emissions]]` | `fact` (type avec version), `fields` (facultatif), `when` ou `unless` (facultatif, un seul des deux) | au moins une |

Une émission déclare un fait que la règle produit :

- `fields` associe chaque champ du fait à une étape ou à une propriété simple lue ;
- `when = "x"` : le fait n'est produit que si `x` vaut 1 ; `unless = "x"` : que si `x` vaut 0 ;
- un même type peut figurer dans plusieurs émissions ;
- chaque nom de `writes` est une étape, citée par un champ ou une condition.

```toml
[[emissions]]
fact = "licence.denied@1"
unless = "request_state"
```

Les commentaires TOML portent la source et le statut de chaque valeur (CLAUDE.md) ; le champ `status` du paramètre en est la forme lisible par machine.

## 3. Grammaire de l'expression

```
expr    = term { ("+" | "-") term }
term    = factor { "*" factor }
factor  = name | "(" expr ")" | call
call    = op "(" expr { "," expr } ")"
name    = lettre minuscule { lettre minuscule | chiffre | "_" }
op      = "floor_div" | "lookup"
```

- Priorité : `*` avant `+` et `-` ; associativité à gauche ; pas de moins unaire.
- Aucun littéral numérique : un chiffre hors d'un nom est un refus (F3). Un nombre est un paramètre.
- Un nom désigne une propriété de `reads`, un paramètre, ou une étape précédente. Une étape ne peut pas porter le nom d'une propriété ou d'un paramètre.
- Les étapes s'évaluent dans l'ordre du fichier ; une étape ne lit que les précédentes (pas de cycle possible).

Opérations admises dans cette version, celles qu'exigent les deux règles de G2 :
- `floor_div(a, b)` : quotient entier arrondi vers le bas (vers moins l'infini), division par zéro = erreur d'évaluation ;
- `lookup(t, k1, …, kn)` : valeur de la table `t` (propriété de `reads`, de nature table, donnée du monde) à la clé `(k1, …, kn)` ; clé absente = erreur d'évaluation, aucune valeur de repli. Une décision booléenne se code 0 ou 1.

`min`, `max` et `seuil` de K3 ne sont pas admis tant qu'une règle ne les exige pas : l'opération arrive avec sa spécification et son test (K3). Une opération hors liste est un refus nommant l'opération.

## 4. Évaluation

- Entiers signés de 64 bits. Chaque `+ - *` est contrôlé : un dépassement est une erreur d'évaluation, jamais un enroulement silencieux.
- L'évaluation est pure : mêmes entrées, même résultat, aucun hasard (K4), aucune lecture hors des noms déclarés.
- L'évaluation rend les faits à produire (type, version, valeurs des champs), dans l'ordre des émissions du fichier.
- Une erreur d'évaluation nomme la règle, sa version, l'étape ou l'émission et la cause (code d'erreur, jamais une chaîne affichable : A12). Codes : `division_par_zero`, `depassement`, `cle_absente`, `propriete_absente` (une propriété lue manque aux entrées), `condition_non_booleenne` (une condition vaut autre chose que 0 ou 1).

## 5. Refus au chargement

Le chargeur refuse le fichier et nomme la cause par un code d'erreur :

| Code | Cas |
| --- | --- |
| `toml_invalide` | fichier illisible ou non TOML |
| `champ_manquant`, `champ_inconnu` | champ obligatoire absent ; champ non prévu à la section 2 |
| `champ_invalide` | valeur d'un autre genre que celui de la section 2 (texte, entier non négatif, liste), `type` hors liste, nom de paramètre ou d'étape hors grammaire, liste d'émissions vide, `when` et `unless` dans la même émission |
| `flottant` | une valeur est un flottant (K2, F1) |
| `litteral_numerique` | un chiffre dans une expression hors d'un nom (F3) |
| `nom_non_declare` | un nom qui n'est ni propriété lue, ni paramètre, ni étape précédente (K4) |
| `nom_en_double` | deux paramètres ou étapes de même nom, ou une étape ou un paramètre portant le nom d'une propriété lue, ou une étape le nom d'un paramètre |
| `operation_inconnue` | appel d'une opération hors de la section 3 |
| `expression_invalide` | erreur de grammaire ; arité fausse d'une opération |
| `provisoire_sans_remplacement` | `provisional` vrai sans `replaced_by` (A3, C1) |
| `sortie_inconnue` | un champ ou une condition d'émission cite un nom qui n'est ni une étape ni une propriété lue |
| `declencheur_non_lu` | `trigger` ne figure pas dans `consumes` |
| `ecriture_sans_fait` | un nom de `writes` n'est pas une étape, ou aucune émission ne le cite |
| `forme_fictive_hors_exception` | le statut de la source est CHOIX FICTIF : une forme fictive n'est admise que sous une exception consignée (C2), qui porte son propre statut (FICTION DOCUMENTÉE PROVISOIRE) |
| `json_invalide` | le texte d'un schéma de type de fait n'est pas un objet JSON |

Un refus qui porte sur un paramètre nomme ce paramètre. Un fichier ne produit un `rule.defined` que s'il passe tous les contrôles ; il n'y a pas de chargement partiel.

## 6. Sortie

Le chargeur renvoie, pour un fichier valide, la structure du contenu de `rule.defined` : les champs de la section 2 et l'arbre syntaxique de chaque expression. Le même fichier donne toujours la même structure, dans le même ordre (déterminisme). L'arbre, et non le texte, est ce que le noyau évalue et conserve dans le FactLog.

Le chargeur lit aussi le texte d'un schéma de `schemas/facts/` et rend la définition de son type de fait (`specs/noyau/application-des-regles.md`, section 3.1). Nom et version viennent de `$id`, les émetteurs de `x-emitters`, les variables apportées de `x-variables` ; un champ dont le type n'est pas `integer` est marqué comme tel, jamais converti. Les refus reprennent les codes de la section 5.

## 7. Scénarios d'acceptation (à écrire en `.feature` après validation)

1. un fichier conforme (la forme du droit de douane : `evaded = floor_div(mass * evasion_share, per_mille)`) est chargé ; l'évaluation donne le quotient arrondi vers le bas ;
2. un littéral numérique dans l'expression : refus `litteral_numerique` ;
3. un nom non déclaré : refus `nom_non_declare` ;
4. un flottant en valeur de paramètre : refus `flottant` ;
5. une opération `min` non admise : refus `operation_inconnue` ;
6. une étape qui lit une étape postérieure : refus `nom_non_declare` ;
7. un paramètre provisoire sans `replaced_by` : refus `provisoire_sans_remplacement` ;
8. une division par zéro à l'évaluation : erreur d'évaluation nommant l'étape ;
9. `lookup` sur une clé absente : erreur d'évaluation, aucune valeur de repli ;
10. une émission qui cite un nom inconnu : refus `sortie_inconnue` ;
11. un déclencheur absent de `consumes` : refus `declencheur_non_lu` ;
12. un nom écrit qu'aucune émission ne cite : refus `ecriture_sans_fait` ;
13. selon la valeur de la condition, un fait ou l'autre est rendu ; une valeur de 2 donne `condition_non_booleenne`.

## 8. Tests techniques

| Id | Garantie | Nature |
| --- | --- | --- |
| CR-T01 | même fichier, même structure de sortie, même ordre (chargement répété) | propriété |
| CR-T02 | l'évaluation est reproductible sur une grille d'entrées, y compris négatives (quotient vers le bas) | propriété |
| CR-T03 | la conservation `déclarée + contournée = masse` tient pour la forme du droit de douane, quelles que soient les entrées | propriété |
| CR-T04 | un dépassement d'entier est une erreur d'évaluation, jamais un résultat | exemple |
| CR-T05 | aucun refus ni erreur ne dépend d'une chaîne affichable | propriété |
| CR-T06 | le chargeur ne figure pas parmi les dépendances du noyau, hors dépendances de test (le noyau ne lit aucun fichier) | structure |
| CR-T07 | chaque fichier de `regles/` est accepté et son nom est la clé de la règle | structure |
| CR-T08 | un schéma donne la définition de son type ; un schéma incohérent est refusé ; chaque schéma de `schemas/facts/` se charge sous le nom de son fichier | exemple, structure |
| CR-T09 | une forme de statut CHOIX FICTIF est refusée, la fiction documentée est admise ; un refus de paramètre le nomme | exemple |

## 9. Questions closes

1. Format TOML : décision `2026-11-26-format-des-fichiers-de-regles.md` (remplace F3 du catalogue des types de faits ; proposée).
2. Opérations : `floor_div` et `lookup` seules, `min`, `max` et `seuil` attendent une règle qui les exige.

## 10. Réalisation

Crate `crates/rule_loader` (bibliothèque `std`), scénarios dans `crates/rule_loader/tests/features/`. Dépendances externes : `toml` (décision `2026-11-26-dependance-toml-du-chargeur-de-regles.md`) et `serde_json` pour les schémas (décision `2026-11-26-dependance-serde-json-du-chargeur-de-regles.md`, proposée). L'arbre d'expression, son analyseur et l'évaluateur sont dans le noyau (`no_std`) ; le chargeur dépend du noyau, jamais l'inverse (CR-T06).

## 11. Extension pour le marché de station (proposée le 2026-11-27, à valider par JF)

Exigée par les règles `station_demand` et `station_price` (`specs/regles/consommation-selon-le-prix.md`, `specs/regles/prix-de-station.md`). Les sections précédentes restent en vigueur ; `seuil` reste différé.

### 11.1 Opérations `min` et `max`

`min(a, b)` rend le plus petit de deux entiers, `max(a, b)` le plus grand ; exactement deux arguments. Elles sont admises par K3 et entrent dans le noyau avec cette spécification et leurs tests. La grammaire devient `op = "floor_div" | "lookup" | "min" | "max"`.

### 11.2 Table de règle

Une courbe qui appartient à la règle est écrite dans son fichier, avec sa source, et non transmise comme un fait du monde.

| Champ de `[[tables]]` (facultatif) | Contenu |
| --- | --- |
| `name` | nom, même grammaire qu'un paramètre, unique parmi les propriétés lues, paramètres, étapes et tables |
| `points` | liste non vide de couples d'entiers `[clé, valeur]`, clés strictement croissantes |
| `unit`, `status`, `provisional`, `replaced_by` | comme pour un paramètre |

Un nom de table de règle n'est admis que comme premier argument de `lookup`, avec une seule clé. Une clé absente donne `cle_absente`. Le contenu de `rule.defined` porte les tables ; une table ou une valeur modifiée exige une nouvelle version, comme un paramètre.

Refus : `flottant` ; `nom_en_double` ; `champ_invalide` (liste vide, couple mal formé, clés non strictement croissantes) ; `provisoire_sans_remplacement` ; côté moteur, `nature_incompatible` pour tout autre emploi.

### 11.3 Tests

| Id | Garantie | Nature |
| --- | --- | --- |
| CR-T10 | `min` et `max` rendent le résultat d'une référence sur une grille d'entiers, bornes comprises ; une autre arité est refusée | propriété, négatif |
| CR-T11 | une table de règle est chargée, consultée à chacune de ses clés, et une clé absente donne `cle_absente` | exemple |
| CR-T12 | chaque cas de refus de 11.2 rend son code | négatif |
| CR-T13 | un rejeu redonne les mêmes tables de règle | métamorphique |

Le scénario 5 de la section 7, qui prend `min` pour exemple d'opération refusée, prendra `seuil` : le `.feature` concerné ne sera modifié qu'avec l'accord explicite de JF.

