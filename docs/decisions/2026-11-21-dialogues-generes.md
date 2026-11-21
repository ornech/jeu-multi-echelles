# Décision : dialogues générés par un petit modèle de langage

- **Date** : 2026-11-21
- **Statut** : proposée
- **Concerne** : `docs/decisions/2026-11-21-complement-robot-assistant.md` (point 4, langues et traduction) ; `docs/decisions/2026-11-21-securite-dialogues-generes.md` (proposée) ; `docs/decisions/2026-11-20-internationalisation.md` (exigence A12) ; architecture A8, A15
- **Origine** : propositions de la session claude.ai du 2026-11-21 ; mesures du bloc A (llama.cpp, 2026-11-21)

## Contexte

Les dialogues du robot et des personnages non joueurs doivent pouvoir varier sans que le noyau ni le serveur ne contiennent de chaîne affichable (A12). Un petit modèle de langage local pourrait rédiger le texte à partir d'une vue de connaissances, sans jamais décider d'une conséquence : seul le moteur du monde calcule (`CLAUDE.md`). Cette fiche est une **proposition**, non une décision.

## Proposition

1. Le modèle de langage tourne **hors du noyau et hors du serveur** (arbitrage n de JF). Il ne reçoit qu'une **vue** de connaissances (A15) et produit un **acte de langage structuré**, non un effet.
2. Sortie **contrainte par grammaire** (format GBNF de llama.cpp, [@llamacpp2026grammars], à vérifier) : une structure d'acte (type, paramètres, identifiants de messages), puis le texte.
3. Un **validateur déterministe** contrôle l'acte **sur la seule section « contexte de l'agent »** de la vue : tout fait cité doit s'y trouver ; sinon l'acte est rejeté.
4. **Repli** : en cas de rejet, de dépassement de délai ou d'absence de modèle, le texte vient des **modèles gettext (`.po`)** de l'internationalisation. Le jeu reste jouable sans modèle.
5. Le noyau et le serveur ne transportent que des **identifiants de message et des paramètres** ; le texte généré n'entre jamais dans l'état du monde.

## Mesures du bloc A

Llama.cpp, build e6d624b9a, 6 threads, processeur seul, 2026-11-21.

| Modèle | Lecture (jetons/s) | Génération (jetons/s) | Qualité |
|---|---|---|---|
| Llama 3.2 3B | 147,8 | 18,8 | non testée |
| LFM2.5 1.2B | 404,8 | 52,8 | 0/2 |
| Qwen3.5 0.8B | 589,3 | 55,1 | 1/5 |
| Qwen3.5 2B | 281,6 | 26,4 | 2/3 |
| Qwen3.5 4B | ≈ 113 | ≈ 10,5 | 5/5 |

- Cache du préfixe (2B) : 928 ms à la première requête, 60 à 68 ms ensuite.
- **Seuil sans affinage : environ 4 milliards de paramètres (environ 3 Go de RAM).** Alternative : affiner un modèle de 2 milliards.
- Le nombre d'essais est faible : ces résultats sont indicatifs.

## Condition d'activation

Un **jeu d'évaluation d'une vingtaine d'actes**, **5 essais chacun**, **sous charge réelle**, avant toute activation. Sans ce jeu, le repli `.po` reste la seule voie.

## Points ouverts

- **Phase** : aucune phase de la feuille de route (`docs/feuille-de-route.md`) n'est prévue ; la fiche n'en crée pas (arbitrage n).
- **Compatibilité avec A12** à trancher : un texte produit par un modèle n'est pas une chaîne de catalogue gettext ; est-il admis hors noyau et hors serveur, côté client ?
- **Langues** : qualité par langue non mesurée ; lien avec la clause A14 (langues du monde et traduction).
- **Déterminisme** : le modèle n'est pas dans le noyau, mais un rejeu doit rester possible : conservation de l'acte structuré, non du texte ?
- **Qualité** : critères d'évaluation de l'acte à définir ; les mesures ci-dessus ne portent que sur quelques essais.
- **Références à vérifier** : [@braas2025arxiv2511], [@munk2026arxiv2601], [@llamacpp2026grammars]. Aucune n'est établie.
