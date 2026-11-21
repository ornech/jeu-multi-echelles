# Décision : sécurité des dialogues générés (injection et usurpation)

- **Date** : 2026-11-21
- **Statut** : proposée
- **Concerne** : `docs/decisions/2026-11-21-dialogues-generes.md` (proposée) ; architecture A8, A15
- **Origine** : session claude.ai du 2026-11-21 ; exigence décidée par JF, règles proposées

## Contexte

Un modèle de langage qui lit du texte venu des joueurs ou du monde peut être détourné (injection de consignes, usurpation d'identité). **Exigence décidée par JF : rendre impossible, dès le départ, toute injection ou usurpation.** Les règles R1 à R7 ci-dessous sont **seulement proposées**.

## Propriété visée

> Une injection réussie ne produit **aucun effet au-delà de ce que le joueur pouvait déjà faire sans modèle**.

La sécurité ne repose pas sur la détection de l'attaque, mais sur l'absence de pouvoir du modèle.

## Règles proposées

- **R1** : tout texte venu d'un joueur ou du monde est de type **`TexteNonFiable`**, jamais mêlé aux consignes.
- **R2** : le modèle ne reçoit que la **vue de connaissances** de l'agent (sous-ensemble de ses connaissances).
- **R3** : le modèle n'a **aucun outil** et ne déclenche aucune action du moteur ; il ne produit qu'un acte structuré.
- **R4** : sortie **contrainte par grammaire** ; tout ce qui sort du format est rejeté.
- **R5** : **validateur déterministe** de l'acte sur la seule section « contexte de l'agent ».
- **R6** : le modèle est identifié par l'**empreinte SHA-256** de son fichier ; un autre modèle est refusé.
- **R7** : le texte d'un modèle n'est jamais réinjecté comme consigne ; il est affiché, non exécuté.

## Raisons

- L'approche à deux modèles (privilégié et mis en quarantaine) et la séparation des données et des consignes sont connues : [@willison2023dualllm], [@beurerkellner2025arxiv2506], [@owasp2025llm01] (références à vérifier).
- Conformité avec `CLAUDE.md` : le canal transporte des faits, jamais des coefficients ; seul le moteur calcule.

## Points ouverts

- **Statut des règles R1 à R7** : seule l'exigence est décidée ; les règles et leur suffisance restent à valider.
- **Preuve de la propriété** : à exprimer en test (propriétés, `proptest`) : toute sortie du modèle, quelle qu'elle soit, ne change pas l'état du monde au-delà des actions déjà permises au joueur.
- **Usurpation** : définition précise (se faire passer pour un personnage, une autorité, le système) et traitement par les accréditations (`2026-11-21-protocole-commun-robots.md`).
- **Canaux annexes** : texte généré servant de canal caché, longueur et contenu de l'acte.
- **Références** : toutes à vérifier ; aucune n'est établie.
