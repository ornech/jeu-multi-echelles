# Décision : le chargeur de règles dépend de la bibliothèque `serde_json`

- **Date** : 2026-11-26
- **Statut** : proposée
- **Précise** : `2026-11-26-dependance-toml-du-chargeur-de-regles.md`. Application de `specs/noyau/outillage-du-depot.md`, section 2.2.

## Besoin

Un chargeur externe au noyau transforme chaque schéma de `schemas/facts/` utile aux règles en définition de type de fait (`specs/noyau/application-des-regles.md`, section 3.1). Les schémas sont des fichiers JSON.

## Décision

Le crate `rule_loader` dépend de `serde_json`, version fixée à `=1.0.154` (licence MIT ou Apache-2.0), déjà présente dans `Cargo.lock`. Le noyau n'en dépend pas.

## Alternative écartée

Un lecteur JSON écrit dans le dépôt : à spécifier et à tester pour un format normalisé, alors que la bibliothèque est déjà utilisée par d'autres crates et par les tests.

## Conséquences

| Fichier | Dépendance | Action |
| --- | --- | --- |
| `crates/rule_loader/Cargo.toml` | version de la bibliothèque | fixée à `=1.0.154` |
