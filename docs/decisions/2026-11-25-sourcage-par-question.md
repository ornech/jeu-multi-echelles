# Décision : le sourçage d'une règle est décidé par JF, sur question

- **Date** : 2026-11-25
- **Statut** : acceptée
- **Modifie** : `2026-11-22-constitution-et-frontiere-des-regles.md` (R1) ; à l'acceptation : `CLAUDE.md` (« Règles non négociables », première ligne), `.claude/rules/regles-de-jeu.md`
- **Concerne** : `2026-11-25-source-et-citation-des-regles.md` (C1, C2), `2026-11-25-valeurs-de-catalogue-sans-source.md`, `.claude/agents/verificateur-sources.md`
- **Origine** : demande de JF du 2026-11-25 : remplacer « aucune règle non sourcée » par « demande à JF, sous forme de question, si ce problème doit être sourcé »

## 1. Problème

R1 interdit toute règle de jeu sans source. Une règle peut avoir une part sans source utile (par exemple la proportion de marchandise qui contourne un embargo). L'interdit force soit à fabriquer une source, soit à arrêter le travail.

## 2. Décision

**Q1.** R1 est remplacée. Quand une règle, une forme de calcul ou un paramètre n'a pas de source, Claude ne le refuse pas et ne l'invente pas : il pose la question à JF (outil de questions fermées, avec avantages, inconvénients et pièges) : « ce point doit-il être sourcé ? ».

**Q2.** Si JF répond oui, le point reste bloquant jusqu'à ce qu'une clé de `docs/sources.bib` le fonde (R2 inchangée : aucune référence inventée).

**Q3.** Si JF répond non, le point est consigné sans source (champ source égal à `aucune`) avec un statut obligatoire, DÉCISION DE CONCEPTION ou CHOIX FICTIF, et la mention « sourçage écarté par JF le <date> » dans la spécification et dans `regles/`. Si le point est une simplification, le champ `provisoire` reste exigé.

**Q4.** Une réponse de JF vaut pour le point posé seulement, pas pour les autres points ni pour d'autres règles.

## 3. Ce qui ne change pas

- R2 (aucune référence inventée), R4 (au moins deux motifs d'un cas historique sourcé pour valider une règle), R6 (seul JF attribue `verifiee`).
- R5 : la fiction documentée reste limitée aux règles juridiques et technologiques décrites ; un comportement économique sans source passe par Q3, pas par R5.
- La décision `valeurs-de-catalogue-sans-source` : ses valeurs de catalogue restent sans source sans question.

## 4. Conséquences à vérifier

- Le critère G2 « au moins deux motifs extraits d'un cas historique sourcé » (R4) reste inchangé : une règle dont tous les points sont écartés du sourçage ne peut pas franchir G2.
- `verificateur-sources` doit signaler un point sans source comme « écarté par JF » et non comme un manque, quand la mention de Q3 est présente.
- C2 (forme fictive seulement sous exception consignée) doit être relue : Q3 en élargit-elle la portée ?
