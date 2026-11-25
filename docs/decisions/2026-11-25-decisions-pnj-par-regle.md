# Décision : les décisions des PNJ sont émises par des règles du moteur du monde

- **Date** : 2026-11-25
- **Statut** : acceptée
- **Modifie** : `2026-11-20-format-des-faits.md` (section 2, principe d'émission et ligne « Décision des PNJ » du tableau) à l'acceptation
- **Concerne** : `2026-11-25-typologie-des-regles.md` (type décision d'acteur) ; `2026-11-25-source-et-citation-des-regles.md` (C4) ; `docs/architecture.md` (section 16)
- **Origine** : réponse de JF du 2026-11-25 (« Directement un fait »), après rappel de la décision en vigueur

## 1. Problème

La décision du 2026-11-20 pose : aucun acteur n'émet de faits ; joueurs, PNJ et arbitre émettent des intentions que le validateur transforme en faits. JF choisit que la décision d'un PNJ (par exemple le partage du butin par un capitaine PNJ) devienne directement un fait.

## 2. Décision

**D1.** Un joueur reste soumis au principe : il émet des intentions ; le validateur émet les faits. Elles sont des ordres élémentaires (démarrer les moteurs, ajuster la poussée, déterminer le cap), jamais un but global comme « cap sur Mars ». L'arrivée est un fait de conséquence.

**D2.** Une règle de décision d'acteur (type de la typologie acceptée) s'exécute dans le moteur du monde et émet directement des faits `world`, avec pour `produced_by` la règle (clé, version). Un PNJ n'émet plus d'intention. Le moteur du monde reste le seul émetteur ; le PNJ n'est pas un émetteur.

**D3.** Les contrôles du noyau valent pour tout fait émis par une règle : conservation, faisabilité physique, déclaration des propriétés lues et écrites (admission), émetteurs autorisés du type de fait.

**D4.** Le contrôle C4 reconnaît trois catégories d'émetteurs d'un type de fait : règle, validateur d'intentions (faits issus des intentions des joueurs), noyau (horloge, tirage, définition).

## 3. Conséquences à traiter après acceptation

- Modifier la ligne « Décision des PNJ » du tableau d'émission de `2026-11-20-format-des-faits.md` et la section 16 de l'architecture.
- Réviser les cas d'usage qui parlent d'« intention de PNJ » (C1 à C11) et `schemas/intents/`, `schemas/facts/envelope.schema.json`, `crates/kernel/src/fact.rs`. Aucun n'est modifié ici ; chaque changement attend sa spécification et son test.
- Un `.feature` validé ne se modifie pas sans l'accord de JF.

## 4. Ce que cette décision ne dit pas

Elle ne change ni l'arbitre (qui émet des intentions structurées), ni le validateur des intentions des joueurs. Elle ne dit pas comment un joueur prend un PNJ en charge, ni si un PNJ matérialisé a un statut d'émetteur particulier.
