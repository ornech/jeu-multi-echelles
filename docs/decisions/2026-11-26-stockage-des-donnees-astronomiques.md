# Décision : données astronomiques dans PostgreSQL, alimentées depuis des fichiers

- **Date** : 2026-11-26
- **Statut** : acceptée, modifiée par 2026-11-26-carte-fichiers-locaux-export-direct.md (JF, 2026-11-26)
- **Origine** : choix de JF, 2026-11-26 (question fermée : « PostgreSQL dès maintenant ») ; rédaction de Claude
- **Précise** : `2026-11-24-support-du-journal-postgresql.md` (§6 : stockage des données du monde non décidé), pour les seules données astronomiques
- **Raison** : requêtes sur la sélection et possibilité de volumes plus grands, dès le premier lot.

## Décision

1. Les données astronomiques de référence (`2026-11-26-donnees-astronomiques-de-reference.md`) sont stockées dans des tables PostgreSQL.
2. La source de vérité est une **copie datée en fichiers**. Les tables en sont dérivées par un outil d'import et peuvent être reconstruites à tout moment. La base n'est jamais modifiée à la main.
3. La carte lit un export de la base.
4. Le noyau n'a aucun accès à la base. Quand le jeu utilisera ces corps, ils lui seront transmis sous forme de faits de définition.

## Hors de cette décision

- Le format des fichiers de la copie datée et le schéma des tables : à proposer dans la spécification d'import, à valider par JF.
- Les autres catalogues et l'état initial du monde : stockage toujours non décidé.
- Le FactLog : inchangé (`2026-11-24-support-du-journal-postgresql.md`).

## Avantages et coûts acceptés

| Avantage | Coût ou piège |
| --- | --- |
| requêtes de sélection ; volumes plus grands sans changer d'outil | schéma et outil d'import avant la première image ; PostgreSQL requis pour régénérer la carte |
| copie datée : import reproductible | deux représentations ; la règle 2 évite deux sources de vérité, encore faut-il la contrôler par un test |

## Conséquences

- Aucun code n'est écrit par cette décision.
- À l'acceptation : la phrase de `CLAUDE.md` sur le format et le stockage non décidés renvoie à cette décision pour les données astronomiques (modification soumise à JF).
