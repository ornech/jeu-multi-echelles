# Décision : `sources.bib` et le vérificateur de sources sont une aide, jamais un critère de porte

- **Date** : 2026-11-26
- **Statut** : acceptée (JF, 2026-11-26)
- **Modifie** : `docs/feuille-de-route.md` (porte G2, second critère) ; `.claude/agents/verificateur-sources.md` (gravité des constats)
- **Concerne** : `2026-11-22-constitution-et-frontiere-des-regles.md` (R2 et R6, inchangées), `2026-11-25-sourcage-par-question.md`, `2026-11-26-motifs-par-cas-et-pages-facultatives.md`
- **Origine** : demande de JF du 2026-11-26 : « sources.bib ne doit pas être bloquant, c'est une aide, pas une vérité absolue qui détermine le passage ou non d'une porte ».

## 1. Problème

Le second critère de G2 (« le sous-agent `verificateur-sources` ne signale rien de bloquant ») fait dépendre le franchissement d'une porte de l'état de vérification des sources. Or les sources `a-verifier` ne peuvent être passées à `verifiee` que par JF (R6) : le vérificateur en signale donc toujours, et le travail dérive vers la chasse aux pages et aux motifs. Le véritable goulot de G2 est ailleurs : fichiers de `regles/` et validations des `.feature` par JF.

## 2. Décision

**S1.** Le contenu de `docs/sources.bib` et les constats de `verificateur-sources` ne conditionnent jamais le franchissement d'une porte. Ils informent JF, qui juge.

**S2.** Le second critère de G2 est supprimé. G2 est franchie sur le seul critère des motifs reproduits par les scénarios (R4, comptée par cas : décision `motifs-par-cas-et-pages-facultatives`) ; le rapport du vérificateur est joint au compte rendu de franchissement, à titre d'information.

**S3.** Le vérificateur ne classe plus aucun constat « bloquant » ; il distingue « à corriger » (clé absente de `sources.bib`, citation sans clé) et « information » (statut `a-verifier`, page manquante). Il est lancé à la demande de JF ou à la déclaration « module terminé », pas à chaque règle.

**S4.** R2 (aucune référence inventée) et R6 (seul JF attribue `verifiee`) restent inchangées : ce sont des règles de conduite de Claude, pas des critères de porte.

## 3. Conséquences

| Fichier | Dépendance | Action |
| --- | --- | --- |
| `docs/feuille-de-route.md` (G2, lignes 125-127) | second critère | supprimer, après acceptation |
| `.claude/agents/verificateur-sources.md` | gravités « bloquant » (lignes 12, 21) | remplacer par « à corriger » / « information » |
| `docs/decisions/README.md` | index | ligne ajoutée (proposée) |
| `CLAUDE.md` | section Sources | aucune modification (R2, R6 inchangées) |
