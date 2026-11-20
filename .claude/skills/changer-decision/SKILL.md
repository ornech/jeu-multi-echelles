---
name: changer-decision
description: Remplace une décision existante de docs/decisions/ par une nouvelle, sans effacer l'ancienne.
disable-model-invocation: true
argument-hint: [fichier-de-la-decision-a-remplacer]
---

1. Lis `docs/decisions/$ARGUMENTS` et l'index `docs/decisions/README.md`.
2. Demande à JF la nouvelle décision et la raison du changement. Ne suppose rien.
3. Crée un nouveau fichier `docs/decisions/<date>-<sujet>.md` avec les champs Date, Statut (acceptée), Remplace (`$ARGUMENTS`), Raison du changement, Décision, Conséquences.
4. Dans l'ancien fichier, modifie uniquement la ligne Statut : « remplacée par <nouveau fichier> ». Ne touche à rien d'autre.
5. Mets à jour l'index et les statuts qui renvoient à l'ancienne décision (`docs/experience-joueur.md`, `CLAUDE.md`, etc.).
6. Cherche dans `specs/`, `regles/`, `src/` et `tests/` tout ce qui dépend de l'ancienne décision. Liste-le à JF sous forme de tableau : fichier | dépendance | action proposée. Ne modifie aucun de ces fichiers sans validation.
7. Ne fais pas de commit : JF relit et commite lui-même.
