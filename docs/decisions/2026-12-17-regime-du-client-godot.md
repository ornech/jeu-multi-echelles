# Décision : régime du client Godot, jouable d'abord

- **Date** : 2026-12-17
- **Statut** : acceptée par JF le 2026-12-17
- **Modifie** : à l'acceptation : `CLAUDE.md` (sections « Statut », « Règles non négociables », « Code Godot »)
- **Concerne** : `2026-11-22-methode-juste-a-temps.md`, `2026-11-26-client-godot.md`, `2026-11-22-workflow-gherkin.md`
- **Origine** : demande de JF du 2026-12-17. Constat : depuis décembre, environ 56 commits « fix » sur 190, beaucoup sur le client, trouvés en jouant et non en lisant une spécification

## 1. Problème

« AUCUN code sans spécification validée » et « chaque exigence devient un test » conviennent au noyau. Sur le client, le besoin se découvre en jouant (courses sur les caisses, rampe, refus du serveur). La section « Code Godot » demande déjà d'itérer à partir d'un besoin jouable ; les règles de tête la contredisent.

## 2. Décision

**G1.** Noyau, serveur, données du monde et règles du jeu : régime inchangé (spécification validée, scénario, test).

**G2.** Client Godot : on part d'un besoin jouable. La spécification n'est pas un préalable du code. Elle est écrite, et le test ajouté, quand la piste est gardée.

**G3.** Tout bug du client corrigé reçoit un test de non-régression dans `client/tests/`, dans le même commit.

**G4.** Le client ne contient toujours aucune règle de jeu, aucune donnée du monde en dur, aucune chaîne affichable hors catalogue de langue. Une exigence qui touche une règle du jeu ou une valeur du monde reste une question à JF.

**G5.** En cas de conflit entre ce régime et « chaque exigence devient un test », G2 prévaut pour le client.

## 3. Piège

Le client peut dériver de la spécification du noyau. G3 et G4 sont les seuls verrous ; la passe de consolidation du régime d'exploration (`2026-12-17-regime-d-exploration.md`) vérifie l'accord avec les spécifications.
