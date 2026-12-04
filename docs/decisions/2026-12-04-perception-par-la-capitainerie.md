# Décision : perception par l'écran de trafic de la capitainerie, transpondeur coupé par l'équipage

- **Date** : 2026-12-04
- **Statut** : proposée
- **Modifie** : `2026-12-03-perception-et-radar.md` (PR2 : être au dock ne suffit plus pour percevoir un départ)
- **Origine** : réponses de JF aux questions fermées du 2026-12-04, préalables à la brique 2 (perception) de l'étape « le monde vivant, vu par le joueur » (`docs/feuille-de-route.md`)
- **Concerne** : `2026-12-03-perception-et-radar.md` (PR3 : plot identifié ou plot seul selon le transpondeur) ; `specs/noyau/interieur-du-vaisseau.md` (plans intérieurs, pour les vaisseaux seulement)

## 1. Raison du changement

PR2 donnait la perception d'un départ aux personnages au dock et à ceux qui ont accès à un écran de trafic. Exemple posé à JF : un personnage à bord de son vaisseau amarré à Kourou quand le cargo part. Réponse de JF : il ne le voit pas ; seul l'écran de trafic de la capitainerie montre le trafic.

## 2. Décision

| N° | Choix |
|---|---|
| PC1 | Le trafic d'un établissement (départs, arrivées, vaisseaux à quai et en attente) n'est perçu que par les personnages qui se trouvent dans sa **capitainerie**, devant l'écran de trafic. Être à bord d'un vaisseau amarré ne suffit pas. |
| PC2 | L'écran de trafic montre les vaisseaux **à quai** et **en attente près de l'établissement**, et leurs départs et arrivées ; il ne montre pas les vaisseaux en vol. |
| PC3 | La capitainerie est une **pièce de la station**, créée avec les plans intérieurs des stations ; aucun lieu provisoire ne la remplace en attendant. |
| PC4 | Le transpondeur se **coupe et se rallume par une intention de l'équipage**. Ce module passe **avant** la perception. |

Statut des choix : DÉCISION DE CONCEPTION, non sourcée.

## 3. Conséquences

- Tant que les stations n'ont ni plans intérieurs ni capitainerie, et qu'un personnage ne peut pas s'y rendre, aucun personnage ne perçoit le trafic. La perception attend donc trois modules : transpondeur (PC4), plans intérieurs des stations avec leur capitainerie (PC3), déplacement d'un personnage dans une station.
- L'objectif démontrable de l'étape devient : un joueur **dans la capitainerie** voit un vaisseau quitter le dock, sans rien demander. Le test de bout en bout change de même.
- La brique 3 (vue du dock) se filtre par la même règle : elle ne répond qu'à un personnage dans la capitainerie.
- PC2 évite toute portée chiffrée : aucune distance n'est calculée pour l'écran de trafic.
- Le module du transpondeur décidera de la légalité d'un transpondeur coupé et de qui, dans l'équipage, peut le couper.
