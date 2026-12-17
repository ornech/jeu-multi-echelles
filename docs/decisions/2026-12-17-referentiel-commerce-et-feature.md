# Décision : le référentiel Commerce vit dans le dépôt ; règle de modification des `.feature`

- **Date** : 2026-12-17
- **Statut** : acceptée par JF le 2026-12-17
- **Modifie** : à l'acceptation : `CLAUDE.md` (section « Façon de travailler », ligne Commerce ; section « Spécification exécutable »)
- **Concerne** : `2026-12-10-jalon-commerce.md`, `2026-11-22-workflow-gherkin.md`
- **Origine** : demande de JF du 2026-12-17

## 1. Problème

CLAUDE.md fait primer « le référentiel du premier prompt de la session du 2026-12-10 », qui n'est dans aucun fichier : un agent d'une session neuve ne peut pas l'appliquer. La même ligne autorise Claude à mettre à jour un scénario validé, alors que « Spécification exécutable » dit qu'un `.feature` validé ne se modifie jamais sans accord explicite. Les deux textes coexistent sans hiérarchie.

## 2. Décision

**C1.** Le référentiel du jalon Commerce est `2026-12-10-jalon-commerce.md` et les spécifications des blocs B1 à B8 qu'il prévoit. CLAUDE.md renvoie à ce fichier et non à un prompt.

**C2.** Si une partie du référentiel d'origine manque dans ces fichiers, JF la dépose dans le dépôt, ou elle est réputée absente.

**C3.** Hiérarchie : pendant le jalon Commerce, un `.feature` validé qui contredit le référentiel (C1) ou une décision de données plus récente est mis à jour par Claude, et le compte rendu le signale. Hors jalon Commerce, un `.feature` validé ne se modifie jamais sans accord explicite de JF. La règle générale reste la règle ; C3 est son unique exception.

**C4.** Le jalon Commerce prend fin quand JF le déclare. L'exception C3 s'éteint alors.

## 3. Ce qui ne change pas

- La règle anti-conflit et la commande du workflow Gherkin.
- Les valeurs du monde et les règles de jeu : un conflit qui les touche reste une question à JF.
