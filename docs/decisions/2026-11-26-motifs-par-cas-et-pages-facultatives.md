# Décision : les motifs se comptent par cas historique, la page d'une source a-verifier est facultative

- **Date** : 2026-11-26
- **Statut** : acceptée (JF, 2026-11-26)
- **Modifie** : `2026-11-22-constitution-et-frontiere-des-regles.md` (R4, précisée) ; à l'acceptation : `.claude/agents/verificateur-sources.md`, `specs/_gabarit-regle.md`, `docs/glossaire.md` (motif à reproduire)
- **Concerne** : `2026-11-25-sourcage-par-question.md`, `docs/feuille-de-route.md` (porte G2)
- **Origine** : demande de JF du 2026-11-26 : la recherche d'un second motif et de pages exactes ralentit le travail sans le rendre plus juste.

## 1. Problème

R4 est lue règle par règle : chaque règle devrait porter deux motifs. Quand un cas historique donne deux motifs répartis sur deux règles liées (par exemple un droit et sa dérogation), cette lecture pousse à chercher des motifs faibles. Par ailleurs la page exacte d'une source `a-verifier` est exigée par le vérificateur, alors que seul JF peut passer la source à `verifiee`.

## 2. Décision

**M1.** R4 se vérifie par cas historique : un cas historique sourcé est reproduit par au moins deux motifs, portés par une ou plusieurs règles qu'il valide ensemble. Chaque règle déclare le cas auquel elle se rattache et les motifs qu'elle porte ; une règle peut n'en porter qu'un si son cas en a au moins deux au total.

**M2.** La page d'une source dont le statut est `a-verifier` est facultative. Une mention « page à préciser » n'est pas bloquante. La page devient exigée au passage à `verifiee`, que JF seul prononce (R6, inchangée).

**M3.** Claude ne lance pas de lecture supplémentaire d'une source pour trouver un motif ou une page sans demande de JF. Un motif tiré d'un résumé non lu mot à mot est signalé comme tel et ne compte pas pour M1.

## 3. Ce qui ne change pas

R2 (aucune référence inventée), R6 (`verifiee` par JF seul), le nombre minimal de deux motifs par cas historique, la porte G2.

## 4. Conséquences à vérifier

- Le vérificateur de sources (`.claude/agents/verificateur-sources.md`, ligne « moins de deux motifs ») compte par cas et ne signale plus une page absente comme bloquante.
- `specs/_gabarit-regle.md` : champ « cas historique rattaché » et « motifs portés ».
- `specs/regles/licences-et-derogations.md` : rattachée au Blocus continental avec LI-M1 ; avec `import_duty` (DD-M1 à DD-M3), le cas compte quatre motifs.
