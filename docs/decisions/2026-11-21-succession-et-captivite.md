# Décision : mort, succession par l'équipage et captivité du capitaine

- **Date** : 2026-11-21
- **Statut** : acceptée
- **Concerne** : `docs/decisions/2026-11-20-mort-et-persistance.md` (acceptée, modifiée par cette fiche) ; `docs/decisions/2026-11-20-transmission-journal.md` (acceptée, modifiée par cette fiche) ; `docs/decisions/2026-11-20-assistant-personnel.md` (condition 3) ; `docs/decisions/2026-11-20-gouvernance-statuts.md` (inchangée) ; `docs/decisions/2026-11-20-acces-aux-echelles.md` (inchangée)
- **Origine** : décisions de JF du 2026-11-21 (sections 11 et 12 du texte de la session) ; arbitrages de JF du 2026-11-22 (a, b, c, d, e, f, l, m, o)

## Contexte

`2026-11-20-mort-et-persistance.md` prévoit un successeur désigné par contrat ou par le droit, et, sans successeur, un nouveau départ (`acces-aux-echelles`). `2026-11-20-transmission-journal.md` permet de transmettre le journal à un membre d'équipage, à la famille ou à un associé, avec l'acceptation du destinataire et un canal. Le texte du 2026-11-21 limite le successeur à l'équipage, fait de l'abandon un déclencheur et change la fin sans successeur. **Le nouveau texte prévaut** (arbitrages a, b, c du 2026-11-22).

## Décision

### Succession

1. À la mort du personnage, il est proposé au joueur de poursuivre en **transférant les droits sur le journal de bord, et donc le robot qui va avec, à un membre de son équipage**.
2. Le **successeur est limité à l'équipage** (et non plus : famille, associé). Il est **désigné par les statuts de l'équipage** (arbitrage l ; `gouvernance-statuts` inchangé : recevoir un journal ne donne aucune autorité, les statuts désignent l'intérim et la succession).
3. Le successeur reçoit le **robot complet** (corps, modules, mémoire), **sans perte**.
4. Le successeur **garde tout son passé** : compétences, relations, connaissances.
5. **Sans équipage disponible : fin de partie** (modalités à définir). Cela remplace « repart d'un point de départ » de `2026-11-20-mort-et-persistance.md` pour ce cas ; `acces-aux-echelles` n'est pas modifiée (arbitrage m).
6. Le joueur peut **abandonner son personnage à tout moment**, ce qui **déclenche la succession par l'équipage**, **sans acceptation du destinataire** (arbitrage c : remplace « acceptation du destinataire selon ses propres intérêts » de `transmission-journal`).

### Captivité

7. Le robot présent au moment de la capture est **capturé avec le capitaine**.
8. Les ravisseurs **ne peuvent pas lire** la copie du journal détenue par le robot (inviolable ; mécanisme : `2026-11-21-complement-robot-assistant.md`, point 8).
9. Le capitaine captif **n'a plus accès à son tableau de bord**, donc plus à l'original du journal. Il peut consulter la **copie du robot**, à jour de sa dernière synchronisation, si le robot est avec lui, ou un **terminal** si on lui en laisse l'accès.
10. Les **autorités** obtiennent la mémoire en saisissant le robot, qui répond aux contrôles légaux sans mentir (fiction documentée, provisoire ; voir la fiche précédente). Les ravisseurs ne le peuvent pas.
11. Mémoire à la destruction du robot : module de mémoire **intact** : récupérable et transférable ; module **détruit** : perte de ce qui n'était pas synchronisé.
12. Le canal exigé par `transmission-journal` (« robot non saisi, avocat, message passé en fraude ») est **bloqué par la captivité** quand le robot est capturé avec le capitaine : la ligne « robot non saisi » ne vaut plus dans ce cas.

## Effet sur les décisions antérieures

- `2026-11-20-mort-et-persistance.md` : « acceptée, modifiée par » cette fiche (fin de partie sans équipage ; mort et succession).
- `2026-11-20-transmission-journal.md` : « acceptée, modifiée par » cette fiche (destinataire limité à l'équipage ; abandon sans acceptation ; « saisir le journal donne aussi accès à la mémoire du robot » remplacé par le mécanisme d'interrogatoire ; canal bloqué par la captivité).
- `2026-11-20-assistant-personnel.md` : condition 3 modifiée (voir `complement-robot-assistant`).
- Inchangé : un seul personnage par joueur ; l'ancien personnage devient un PNJ ; crédits, vaisseau et biens restent attachés à l'ancien personnage tant qu'aucun acte légal ne les transmet (`transmission-journal`, tableau « ce qui est transmis »).
- Entités du noyau : `specs/noyau/entites.md` (Q3, EN-E17, EN-E18, fait `control.reassigned`) dépend de la transmission ; voir l'étape 3 de la mission.

## Points ouverts

- **Modalités de la fin de partie (zone d'ombre 1)** : que reste-t-il au joueur (compte, observation, nouveau départ sur un autre compte ?) ; que devient le personnage ?
- **Abandon pendant la captivité (zone d'ombre 5, rattachée à la ligne o)** : vérifier que l'abandon ne permet pas d'**échapper aux conséquences d'une capture**. Si le robot a été capturé avec le capitaine, le successeur hérite d'un **robot détenu par les ravisseurs**, qui cherchera à revenir. Analyse de l'assistant, sans trancher : (i) le joueur abandonne un capitaine captif, puis joue le successeur libre : la capture ne coûte alors que le personnage, à l'inverse de la décision `transmission-journal` qui laissait ennemis, dettes et biens à l'ancien personnage ; (ii) le successeur reçoit un robot qui n'est pas avec lui, ce qui rend la règle « robot complet, sans perte » inapplicable tant que le robot est détenu ; (iii) la rançon, la reddition et l'évasion perdent leur enjeu si l'abandon est gratuit. Pistes à examiner : délai ou condition avant l'abandon d'un captif, ou conséquences attachées au journal et au robot plutôt qu'au personnage.
- **Droits ou connaissance du successeur (zone d'ombre 2)** : connaît-il le contenu du journal dès la succession, ou seulement après l'avoir consulté ?
- **Abandon et équipage** : le successeur est désigné par les statuts ; que se passe-t-il si les statuts n'en désignent aucun ou si le membre désigné est un PNJ absent ? Dépend de `gouvernance-statuts`.
- **Biens, dettes, ennemis, réputation** : le texte du 2026-11-21 ne les mentionne pas ; les règles de `mort-et-persistance` et `transmission-journal` restent en vigueur, sauf contradiction à signaler par JF (par exemple « garde tout son passé » contre « réputation partiellement transmise »).
- **Source** : droit successoral et statut des données d'un robot saisi, sans source disponible ; toute règle juridique ici est soit sourcée, soit marquée « fiction documentée, provisoire ».
