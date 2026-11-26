# Décision : un type de fait que personne ne lit est signalé, sans refus (C4 de la décision source, statut et citation)

- **Date** : 2026-11-26
- **Statut** : acceptée
- **Remplace** : `2026-11-25-source-et-citation-des-regles.md`, C4 seulement, pour la clause « ou que personne ne lit » (C1, C2, C3 et le reste de C4 inchangés)
- **Origine** : réponse de JF du 2026-11-26 (« Simple avertissement »)
- **Raison du changement** : une règle produit des faits avant que la règle qui les lira existe. Les deux règles validées pour la porte G2 émettent quatre types (`duty.assessed`, `goods.flow.evaded`, `licence.granted`, `licence.denied`) qu'aucune règle ne lit : C4, tel qu'écrit, refuse de les charger.

## Décision

**C4 (nouvelle).** Les types de faits forment un catalogue. Au chargement, le moteur refuse un type de fait que personne n'émet. Un type de fait que personne ne lit est admis : le moteur émet un avertissement qui le nomme.

## Conséquences

Piège accepté : un fait produit pour rien (nom mal saisi dans une déclaration de lecture, règle lectrice oubliée) ne bloque plus le chargement ; seul l'avertissement le montre.

| Fichier | Dépendance | Action |
| --- | --- | --- |
| `docs/decisions/2026-11-25-source-et-citation-des-regles.md` | C4 refuse un type sans lecteur | statut seul : « acceptée, modifiée par » cette décision |
| `docs/decisions/README.md` | index | ligne ajoutée ; statut de l'ancienne mis à jour |
| `specs/noyau/definition-des-regles.md` (sections 4 et 8) | contrôle « type de fait sans lecteur » | refus remplacé par un avertissement |
| `crates/kernel/tests/features/definition_des_regles.feature` (non validé) | exemple « Type de fait que personne ne lit » | chargement accepté avec avertissement |
