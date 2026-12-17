# Décision : autonomie bornée, exceptions écrites dans CLAUDE.md

- **Date** : 2026-12-17
- **Statut** : acceptée par JF le 2026-12-17
- **Modifie** : à l'acceptation : `CLAUDE.md` (section « Façon de travailler », première ligne)
- **Origine** : demande de JF du 2026-12-17. Ses retours du 2026-11-28 (« c'est évident ») et du 2026-12-03 (« cas de figure encore lointains ») ne figurent que dans la mémoire de Claude, pas dans CLAUDE.md

## 1. Problème

CLAUDE.md dit de s'arrêter et de poser la question dès qu'une ambiguïté touche une règle, une valeur ou une décision. Un agent qui ne lit pas la mémoire de Claude applique la version stricte et pose des questions que JF juge inutiles.

## 2. Décision

**A1.** Les trois cas d'arrêt ne changent pas : règle du jeu, valeur du monde, décision acceptée.

**A2.** Pas de question sur ce qui découle de la physique ou d'une conception que JF vient de donner. L'agent applique la conception telle quelle et décide seul le découpage et l'ordre du travail.

**A3.** Pas de question sur un cas non nécessaire à l'étape en cours. Il est noté comme point ouvert, sans code ni règle.

**A4.** Toute décision prise seul est signalée dans le compte rendu, pour que JF puisse la corriger.

## 3. Piège

Un agent peut ranger à tort dans « évident » un point qui touche une valeur du monde. En cas de doute sur A1, la question est posée.
