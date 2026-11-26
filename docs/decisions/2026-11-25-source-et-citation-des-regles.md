# Décision : source, statut et citation entre règles

- **Date** : 2026-11-25
- **Statut** : acceptée, modifiée par `2026-11-26-fait-sans-lecteur-avertissement.md` (C4, type sans lecteur)
- **Concerne** : `2026-11-25-admission-des-regles.md` ; `2026-11-22-constitution-et-frontiere-des-regles.md` ; `2026-11-25-valeurs-de-catalogue-sans-source.md`
- **Origine** : réponses de JF du 2026-11-25 (situations de jeu concrètes)

## 1. Problème

Il faut dire où une règle déclare sa source et son statut, et comment deux règles liées se répondent sans se connaître.

## 2. Décision

**C1.** Une règle déclare sa source et son statut pour sa forme. Chacun de ses paramètres déclare son propre statut, et, s'il est provisoire, le phénomène qui le remplacera. Un statut ne s'applique donc jamais à la règle entière.

**C2.** Une règle dont la forme est elle-même fictive n'est admise que si elle relève d'une exception déjà consignée (fiction documentée, R5 et son extension technologique). Sinon le moteur la refuse.

**C3.** Les règles ne se citent pas entre elles. Une règle émet des faits d'un type déclaré ; une autre déclare lire les faits de ce type. Une règle peut être remplacée ou versionnée sans toucher à celles qui lisent ses faits.

**C4.** Les types de faits forment un catalogue. Au chargement, le moteur refuse un type de fait que personne n'émet ou que personne ne lit.

## 3. Ce que cette décision ne dit pas

Le format de fichier des règles, le stockage, la forme du catalogue des types de faits et la déclaration d'un type de fait émis seulement par le monde (entrée du joueur) restent à spécifier.
