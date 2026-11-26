# Décision : les fichiers de règles sont en TOML (F3 de la décision du catalogue des types de faits)

- **Date** : 2026-11-26
- **Statut** : proposée
- **Remplace** : `2026-11-25-catalogue-des-types-de-faits.md`, F3 seulement (F1, F2 et F4 inchangées)
- **Précise** : `2026-11-26-syntaxe-forme-de-calcul.md` (F1)
- **Raison du changement** : choix de JF du 2026-11-26 (TOML). F3 prescrivait du JSON ; la forme de calcul en expression infixe se lit mal dans du JSON, et le TOML admet des commentaires pour consigner le statut et la source de chaque valeur.

## Décision

**F3 (nouvelle).** Les règles sont saisies dans des fichiers TOML versionnés dans le dépôt (un fichier par règle), relus dans git. Le format des catalogues de données du monde (`data/catalogue/`) n'est pas modifié. F4 est inchangée : le noyau ne lit jamais de fichier, le chargeur extérieur produit le fait `rule.defined`.

## Conséquences

| Fichier | Dépendance | Action |
| --- | --- | --- |
| `docs/decisions/2026-11-25-catalogue-des-types-de-faits.md` | F3 écrit « JSON » | statut seul : « acceptée, modifiée par » cette décision |
| `docs/decisions/README.md` | index | ligne ajoutée ; statut de l'ancienne mis à jour |
| `specs/noyau/definition-des-regles.md` (section 3) | « un seul fichier JSON versionné » | remplacer par « fichier TOML » |
| `specs/noyau/chargeur-de-regles.md` (section 9, question 1) | question ouverte | la clore |
