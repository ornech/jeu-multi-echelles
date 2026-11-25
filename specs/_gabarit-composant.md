# Composant du noyau : <nom>

- Statut : brouillon, à valider par JF
- Date :
- Porte visée : (G1 à G5, feuille de route)

## 1. Objet

Ce que le composant garantit, en deux ou trois phrases. Aucun choix de langage ni de structure de données, sauf s'il est imposé par une décision acceptée.

## 2. Exigences couvertes

| Exigence | Renvoi à l'architecture | Décision(s) qui la précisent |
| --- | --- | --- |
| A… | `docs/architecture.md` §… | `docs/decisions/<fichier>.md` |

## 3. Entrées et sorties

| Sens | Nom | Contenu (types abstraits : entier, identifiant, fait) |
| --- | --- | --- |
| entrée | | |
| sortie | | |

## 4. Invariants

Propriétés vraies en tout état du composant. Chacune est numérotée (`<préfixe>-I1`, …) et vérifiée par au moins un critère de la section 5.

## 5. Critères d'acceptation

Un critère est un test exécutable décrit en une phrase : une propriété, ou un test métamorphique sur N racines de hasard (N : paramètre de la question ouverte correspondante).

| Id | Exigence ou porte | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| `<préfixe>-T01` | | | propriété / métamorphique / négatif / porte |

## 6. Cas limites

Situations aux bornes, à couvrir par un critère ou une question ouverte.

## 7. Questions ouvertes

Numérotées `Q1`, `Q2`, … Une ambiguïté devient une question ; aucune supposition. Chaque question dit ce qu'elle bloque.

## 8. Sources

Uniquement des clés de `docs/sources.bib` (citation au format arobase-crochets de la bibliographie), avec leur statut et la page à préciser ; sinon « source à trouver ». Les sources d'un composant technique justifient une technique, jamais une règle de jeu.
