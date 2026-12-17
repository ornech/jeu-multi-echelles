# Décision : vérification par niveaux, légère au commit, complète à la fusion

- **Date** : 2026-12-17
- **Statut** : acceptée par JF le 2026-12-17
- **Modifie** : à l'acceptation : `2026-11-23-garde-fous-et-tests-massif.md` (cadence « chaque commit »), `2026-11-22-workflow-gherkin.md` (section 8), `CLAUDE.md` (section « Vérification »), `tools/verifier.sh`
- **Origine** : demande de JF du 2026-12-17 : `tools/verifier.sh` impose plusieurs minutes d'attente avant chaque commit ; JF l'a désactivé, ce qui supprime aussi les gardes qui protègent le noyau

## 1. Problème

Sans argument, `tools/verifier.sh` lance `full` : tests debug du workspace, garanties de durée en release (10 ans inclus), acceptation hors `@wip` puis en `@wip` (qui ne bloque jamais), deux suites Godot, une dizaine de gardes. Les modes `quick` et `intermediate` existent mais ne sont pas le défaut. Désactivé en entier, le script ne protège plus rien.

## 2. Décision

**V1.** Au commit, le mode par défaut est `intermediate`, ciblé sur les fichiers modifiés : formatage, compilation, clippy et tests des crates touchés.

**V2.** Les suites Godot ne tournent que si `client/` ou `tools/system_map` a changé. Une garde ne tourne que si les fichiers qu'elle surveille ont changé. Les gardes du noyau (flottants, `unsafe`, dépendance au banc) tournent chaque fois que `crates/kernel` change.

**V3.** `full` tourne à la fusion dans `main` et sur demande, avec les tests de durée en release. Le workflow d'intégration continue reste identique.

**V4.** La suite `@wip` sort du chemin de commit : elle ne bloque jamais et ne sert que d'indicateur d'avancement, lancé sur demande.

**V5.** La règle « vérifier avant de commiter » devient : `intermediate` au commit, `full` à la fusion. `tools/check_docs.py` reste exigé après toute modification de `docs/`, `specs/` ou `schemas/`.

**V6.** Avant d'écrire le code, une exécution complète mesure la durée de chaque étape (le script les affiche). Les étapes retenues pour `intermediate` sont ajustées sur ces mesures.

## 3. Ce qui ne change pas

- Aucune garde n'est supprimée ; seule sa cadence change.
- Un échec n'est jamais masqué ; une dérogation reste à JF.

## 4. Piège

Un défaut accroché à `intermediate` laisse passer une régression qui ne se voit qu'en `full`. Elle est attrapée à la fusion, plus tard et plus loin de sa cause.
