# Décision : les données du monde dans PostgreSQL, alimentées depuis des fichiers

- **Date** : 2026-11-27
- **Statut** : proposée
- **Modifie** : `2026-11-22-aucune-donnee-du-monde-dans-le-code.md` (point 4)
- **Précise** : `2026-11-26-stockage-des-donnees-astronomiques.md` (autres catalogues et état initial, non décidés) ; `2026-11-24-support-du-journal-postgresql.md` (§6)
- **Origine** : réponses de JF du 2026-11-27 à des questions fermées sur l'état initial du marché de station ; rédaction de Claude

## 1. Décision (choix de JF)

1. Le catalogue, le monde de référence et le marché de départ sont stockés dans des tables PostgreSQL.
2. Ces tables dérivent du MLD, lui-même engendré du MCD. Le marché est donc décrit dans le MCD avant tout code.
3. La source de vérité reste les fichiers JSON suivis par git. Un outil d'import en tire les tables, qui peuvent être reconstruites à tout moment. La base n'est jamais modifiée à la main.
4. Le jeu lit la base au lancement.

## 2. Ce qui ne change pas

- Le noyau n'a aucun accès à la base. Le chargeur traduit les lignes lues en faits ; le rejeu ne lit que le FactLog.
- Les données astronomiques : leur stockage reste celui de `2026-11-26-stockage-des-donnees-astronomiques.md` et de `2026-11-26-carte-fichiers-locaux-export-direct.md` (tables après la carte).
- Le support durable du FactLog : hors de cette décision.

## 3. À fixer dans la spécification

Schéma des tables, types des colonnes (le MCD n'en déclare pas), outil d'import, configuration de connexion (hors du dépôt), sort des fichiers de paramètres du monde de référence, tests sur un poste sans serveur.

## 4. Conséquences

| Avantage | Coût ou piège |
| --- | --- |
| un seul chemin pour toutes les données du monde | toutes les tables existantes à importer et contrôler avant la première courbe |
| la base peut être reconstruite depuis git | deux représentations ; un test doit contrôler leur égalité |
| liens entre tables contrôlés par la base | le serveur de jeu a besoin d'un PostgreSQL en marche au lancement |

- Aucun code n'est écrit par cette décision.
- À l'acceptation : la phrase de `CLAUDE.md` sur le format et le stockage non décidés est à mettre à jour (modification soumise à JF).
