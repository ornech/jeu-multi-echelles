# Décision : forme de calcul d'une règle (formule déclarative restreinte)

- **Date** : 2026-11-25
- **Statut** : acceptée, modifiée par `2026-11-28-series-des-regles.md` (K2 : l'expression porte aussi sur les séries de la règle)
- **Concerne** : `2026-11-25-admission-des-regles.md` (A1, A3) ; `2026-11-25-typologie-des-regles.md` ; `specs/noyau/definition-des-regles.md` (section 7, question 1)
- **Origine** : réponse de JF du 2026-11-25 (« formule déclarative restreinte »)

## 1. Problème

Une règle dynamique doit exprimer son calcul sans code ni nombre dans la forme. La spécification `definition-des-regles.md` laissait cette forme ouverte.

## 2. Décision

**K1.** La forme de calcul d'une règle est une expression déclarative restreinte, écrite dans le fichier de la règle et évaluée par le noyau. Elle ne contient ni code, ni boucle non bornée, ni appel à l'extérieur.

**K2.** L'expression porte sur des propriétés lues (A1) et des paramètres de donnée (A3), jamais sur un nombre écrit dans la forme. Les valeurs sont des entiers ou de la virgule fixe, jamais un flottant.

**K3.** Les opérations admises au départ sont : somme, différence, produit, quotient entier avec règle d'arrondi déclarée, minimum, maximum, seuil, table de correspondance. Toute opération nouvelle exige une spécification et un test avant d'entrer dans le noyau.

**K4.** Le moteur vérifie au chargement que chaque propriété et chaque paramètre cités dans l'expression sont déclarés par la règle, et que l'expression se calcule sans hasard implicite : un tirage éventuel passe par le hasard à compteur et doit être exigé par la source (typologie, règle de conséquence).

## 3. Ce que cette décision ne dit pas

La syntaxe exacte de l'expression, la règle d'arrondi par défaut et la liste complète des seuils et tables sont spécifiées avec la première règle sourcée, sur un cas concret.
