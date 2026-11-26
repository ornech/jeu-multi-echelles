# Décision : le chargeur de règles dépend de la bibliothèque `toml`

- **Date** : 2026-11-26
- **Statut** : proposée
- **Précise** : `2026-11-26-syntaxe-forme-de-calcul.md` (F1). Application de `specs/noyau/outillage-du-depot.md`, section 2.2.

## Besoin

Le chargeur de règles (`specs/noyau/chargeur-de-regles.md`) lit des fichiers TOML. Il est hors du noyau et utilise `std`.

## Décision

Le crate `rule_loader` dépend de `toml`, version fixée à `=1.2.3` (licence MIT ou Apache-2.0), fonctionnalités `parse`, `serde` et `std` seulement. Le noyau n'en dépend pas.

## Alternative écartée

Un lecteur TOML écrit dans le dépôt : à spécifier et à tester pour un format déjà normalisé, sans rien apporter au jeu.

## Conséquences

| Fichier | Dépendance | Action |
| --- | --- | --- |
| `crates/rule_loader/Cargo.toml` | version de la bibliothèque | fixée à `=1.2.3` |
| `Cargo.lock` | dépendances transitives | mis à jour |
