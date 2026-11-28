# Décision : constitution et frontière des règles de jeu

- **Date** : 2026-11-22
- **Statut** : acceptée, modifiée par `2026-11-23-fiction-documentee-technologique.md` (R5), `2026-11-25-valeurs-de-catalogue-sans-source.md` (R1, valeurs de catalogue), `2026-11-25-sourcage-par-question.md` (R1, remplacée), `2026-11-26-motifs-par-cas-et-pages-facultatives.md` (R4, précisée), `2026-11-28-duree-de-trajet-dans-le-noyau.md` (R3, précisée)
- **Concerne** : `CLAUDE.md` (règles non négociables, ligne sur les règles de jeu) ; `docs/architecture.md` (principes) ; `.claude/rules/regles-de-jeu.md` ; `.claude/agents/verificateur-sources.md` ; `specs/_gabarit-regle.md` ; `docs/feuille-de-route.md` (porte G2) ; `docs/decisions/2026-11-22-methode-juste-a-temps.md` (section 6, formats)
- **Origine** : décisions de JF du 2026-11-22
- **Remplace** : aucune décision. La constitution des règles n'avait jamais été consignée ici : elle était répétée, avec des écarts, dans six fichiers.

## 1. Problème

Six fichiers énonçaient chacun une version de la règle « aucune règle de jeu sans source ». Elles divergeaient (nombre de motifs et de cas historiques, exception de la fiction documentée, forme de la source, rôle du statut `verifiee`). Le choix des `.feature` pour les cas de validation (section 6 de `2026-11-22-methode-juste-a-temps.md`) change en outre l'endroit où vit le cas historique.

## 2. Constitution des règles de jeu

**R1. (remplacée par `2026-11-25-sourcage-par-question.md` : le sourçage d'un point sans source est décidé par JF sur question.) Ancien énoncé : aucune règle de jeu sans source.** Une source se cite par sa clé de `docs/sources.bib` suivie de la page. La notice complète n'existe que dans `docs/sources.bib` ; jamais de titre en texte libre.

**R2. Aucune référence inventée.** Une source non vérifiée porte le statut a-verifier.

**R3. Les règles sont des données.** Le moteur lit les règles dans `regles/`, il ne les contient pas.

**R4. Validation par motifs à reproduire.** Une règle est validée par au moins deux motifs à reproduire, extraits d'au moins un cas historique sourcé (modélisation orientée motifs [@grimm2005pattern]). Chaque motif devient un scénario ou une ligne d'exemples d'un fichier `.feature`, vérifié avec une tolérance fixée par JF quand le résultat est aléatoire.

**R5. Fiction documentée, provisoire.** Exception encadrée : une règle juridique dont aucune source n'est disponible peut être consignée comme fiction documentée, provisoire. Elle s'appuie sur la prospective publiée, est marquée comme telle dans sa fiche et dans `regles/`, liste ce qui manque pour la sourcer, et est remplacée par `/changer-decision` dès qu'une source est trouvée. Elle ne s'étend ni aux comportements sociaux, économiques, militaires ou politiques, ni à la physique du cadre. Cette prospective est un type de source reconnu, pas une source manquante. La règle est marquée « provisoire » ; ses cas de validation viennent de la même source prospective et sont aussi « provisoires ». Extension à la technologie, sous conditions : `docs/decisions/2026-11-23-fiction-documentee-technologique.md` (acceptée). 

**R6. Statut `verifiee`.** Seul JF l'attribue. On peut coder avec des sources a-verifier. Un module n'est « terminé » que si toutes les sources de ses règles sont `verifiee`.

## 3. Frontière entre `regles/`, `.feature` et décision

| Lieu | Contenu |
| --- | --- |
| `regles/` | les données de la règle : valeurs, paramètres, source (clé et page) de chaque valeur |
| `.feature` | le comportement attendu et les cas qui le vérifient, dont les cas historiques ; chaque ligne d'exemple cite sa source |
| décision (Markdown) | le pourquoi : justification et choix |

Le champ « cas historique de validation » de `regles/` devient un renvoi vers l'identifiant du scénario. La source d'une valeur (dans `regles/`) et la source d'un cas historique (dans le `.feature`) sont deux faits distincts.

Le format d'une règle (faits consommés et produits, régime temporel, paramètres « à vérifier ») n'appartient pas à la constitution : il vit seulement dans `specs/_gabarit-regle.md`.

## 4. Conséquences

- Les six fichiers qui répétaient la règle ne gardent que leur partie opérationnelle (contrôle à faire, gabarit) et renvoient à cette décision par son nom de fichier.
- Aucun fichier de `regles/` n'existe : rien à migrer. Les cas d'usage C1 à C11 mentionnent le cas historique en prose ; ils restent inchangés jusqu'à la reprise de leur module.
- Écart de contrôle : `tools/check_docs.py` ne lit pas les `.feature`. Rien ne vérifie encore qu'un renvoi vers un identifiant de scénario existe.
- `CLAUDE.md`, « Portée du réalisme », renvoie à R5, qui porte désormais l'énoncé complet de l'exception.

## 5. À vérifier

Les trois sources de la section 6 de la décision du 2026-11-22 (Adzic, Nicieja, cucumber-rs) : statut a-verifier.
