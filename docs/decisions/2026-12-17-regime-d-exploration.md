# Décision : régime d'exploration pour l'essai et l'erreur

- **Date** : 2026-12-17
- **Statut** : acceptée par JF le 2026-12-17
- **Modifie** : à l'acceptation : `CLAUDE.md` (sections « Règles non négociables », dernière ligne ; « Décisions »)
- **Concerne** : `2026-11-22-methode-juste-a-temps.md`, `2026-11-23-garde-fous-et-tests-massif.md`, `2026-12-17-regime-du-client-godot.md`
- **Origine** : demande de JF du 2026-12-17 : il travaille beaucoup par essai et erreur ; la recherche de doublons et de code mort à chaque correction le gêne

## 1. Problème

« N'écrire que le code exigé par un test », clippy `-D warnings` et `cargo machete` imposent de nettoyer le code mort avant chaque commit. Un changement de stratégie passe par une nouvelle décision (on n'efface jamais une décision). La recherche de doublons n'a aucun outil : elle dépend de l'initiative de l'agent, et élargit chaque correction.

## 2. Décision

**E1.** Un essai se fait sur une branche `essai/<sujet>` ou dans un arbre isolé. JF ou l'agent la crée ; la portée est tout le dépôt (choix de Claude, non précisé par JF).

**E2.** Pendant l'essai : ni spécification, ni décision, ni balayage de code mort ou de doublons. Seuls le formatage et la compilation sont exigés.

**E3.** Piste abandonnée : la branche est supprimée. Aucune décision ni trace n'est requise.

**E4.** Piste gardée : une passe unique de consolidation, limitée aux fichiers de la branche : spécification et `.feature` (noyau), test (noyau et client), code mort, doublons. La recherche de doublons est faite par l'agent et rapportée à JF sans correction automatique.

**E5.** La fusion dans `main` exige la passe E4 faite. Un essai n'est jamais fusionné sans elle.

**E6.** Un changement de stratégie sur une décision acceptée garde la procédure `/changer-decision` au moment de la consolidation, pas pendant l'essai.

## 3. Piège

Les essais gardés sans consolidation. E5 en est le seul verrou.
