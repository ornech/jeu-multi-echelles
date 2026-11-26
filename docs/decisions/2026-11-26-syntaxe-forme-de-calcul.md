# Décision : syntaxe de la forme de calcul et format des fichiers de règles

- **Date** : 2026-11-26
- **Statut** : acceptée (JF, 2026-11-26)
- **Précise** : `2026-11-25-forme-de-calcul-des-regles.md` (section 3, « ce que cette décision ne dit pas ») ; aucune décision acceptée n'est modifiée
- **Origine** : réponses de JF du 2026-11-26 (expression infixe textuelle ; TOML)

## 1. Problème

K1 à K4 fixent la nature de la forme de calcul, pas son écriture. Le dossier `regles/` reste vide tant que la syntaxe et le format de fichier ne sont pas décidés (porte G2).

## 2. Décision

**F1.** Un fichier de règle de `regles/` est un fichier TOML. Les entiers y sont des entiers TOML ; aucun flottant n'est admis (K2). Les commentaires TOML portent le statut et la source de chaque valeur (CLAUDE.md).

**F2.** La forme de calcul est une chaîne TOML contenant une expression infixe : noms de propriétés et de paramètres, opérateurs `+ - *`, appels aux opérations de K3 (`floor_div`, `min`, `max`, `lookup`, `threshold`), parenthèses. Une règle à plusieurs étapes écrit une expression par nom produit, évaluées dans l'ordre.

**F3.** Aucun littéral numérique dans l'expression : tout nombre est un paramètre déclaré (K2). Le chargement refuse un littéral, un nom non déclaré (K4), un flottant et tout appel hors K3. L'arrondi se déclare dans l'appel (`floor_div`, arrondi vers le bas).

**F4.** L'analyseur est un composant du noyau, spécifié et testé avant d'être écrit (aucun code sans spécification validée). La grammaire exacte et les tests de refus sont dans la spécification du chargeur de règles, à rédiger.

## 3. Conséquences

- Exemple conforme : `evaded = floor_div(mass * evasion_share, per_mille)`, où `per_mille` est un paramètre (1000, statut DÉCISION DE CONCEPTION).
- Les spécifications des règles (droits, licences) sont écrites dans cette forme au moment de créer leurs fichiers de `regles/`.
- Pas de nouvelle exception à R1 à R6.
