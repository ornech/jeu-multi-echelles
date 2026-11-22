# Décision : la création d'un robot cite sa version de modèle installée

- **Date** : 2026-11-22
- **Statut** : acceptée (JF, 2026-11-22)
- **Concerne** : `2026-11-22-faits-de-creation-complets.md` (tableau des faits de création, `robot.creation.completed`) ; `2026-11-22-aucune-donnee-du-monde-dans-le-code.md` (points 8 et « Faits de définition »)
- **Origine** : décision de JF du 2026-11-22 (étape A, point 3)
- **Portée** : modifie `2026-11-22-faits-de-creation-complets.md` par ajout d'un lien obligatoire.

## Décision

1. `robot.creation.completed` porte, en plus des liens qu'il porte déjà, **`model_version`** : l'identifiant de la version de modèle de robot installée à la création. Le lien est obligatoire (cardinalité (1,1) du MCD, vue 7 : chaque robot a exactement une version installée).
2. Le fait de création est refusé si cette version n'est pas définie par un fait `robot.model_version.defined` antérieur.
3. L'installation d'une version sur un robot existant reste le fait daté `robot.model_version.installed` ; la version installée d'un robot est la dernière installée, ou à défaut celle de sa création.
4. Le schéma `schemas/facts/robot.creation.completed.v1.schema.json` est corrigé en place (décision citée, point 3 : aucun journal conservé).
