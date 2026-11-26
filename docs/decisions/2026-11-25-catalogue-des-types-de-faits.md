# Décision : catalogue des types de faits, version des types, format et chargement des règles

- **Date** : 2026-11-25
- **Statut** : acceptée, modifiée par 2026-11-26-format-des-fichiers-de-regles.md
- **Concerne** : `2026-11-25-source-et-citation-des-regles.md` (C4) ; `2026-11-25-admission-des-regles.md` (A4) ; `2026-11-20-format-des-faits.md` (section 4, évolution)
- **Origine** : réponses de JF du 2026-11-25 (situations de jeu concrètes)

## 1. Problème

C4 impose un catalogue des types de faits sans dire comment un type est découpé, comment il évolue, ni sous quelle forme les règles et le catalogue arrivent au moteur.

## 2. Décision

**F1.** Un type de fait par phénomène. Son nom est stable : renommer un type casse le rejeu. Tout terme nouveau entre d'abord au glossaire (`docs/glossaire.md`), avant le code.

**F2.** Un type évolue par une nouvelle version du type (`type_version`). La version 1 reste lisible (conversion à la lecture, `2026-11-20-format-des-faits.md` section 4). Une règle déclare la version qu'elle lit. Au chargement, le moteur signale une règle qui lit une version ancienne alors qu'une version plus récente apporte une distinction qu'elle ignore.

**F3.** Les règles sont saisies dans des fichiers texte versionnés dans le dépôt (un fichier par règle, JSON comme `data/catalogue/`), relus dans git.

**F4.** Le noyau ne lit jamais de fichier. Un chargeur extérieur au noyau transforme chaque règle en fait de définition (`rule.defined`), conformément à A4 et à CLAUDE.md. Le schéma du fait impose les champs ; le format de fichier reste secondaire.

## 3. Ce que cette décision ne dit pas

Le schéma de `rule.defined`, le nom exact des fichiers, l'emplacement du catalogue des types de faits et la déclaration d'un type émis seulement par le monde (entrée du joueur) restent à spécifier dans la spécification du module.
