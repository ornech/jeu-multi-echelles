# Composant : placement du vaisseau sur son poste à quai (client)

- Statut : à valider par JF
- Date : 2026-12-13
- Porte visée : jalon Commerce (phase 3 bis), vue du bord
- Origine : décision `docs/decisions/2026-12-13-placement-a-quai-cote-client.md` ; réponse de JF du 2026-12-13 : sas prioritaire, rampe signalée
- Origine de la section 2 bis : demande de JF du 2026-12-26 (fermer la porte du sas rétracte la passerelle d'accès, comme la rampe cargo)
- Suppose : `specs/noyau/marquages-du-tarmac.md`, `specs/noyau/manutention-et-chargement.md`

## 1. Objet

À quai, le plan de la station est décalé pour que sa porte de jonction touche la porte extérieure du sas du vaisseau (client, `_station_shift`). La rampe cargo se trouve ailleurs sur la coque : sa zone de déchargement peut se superposer à un bâtiment de la station. Cette spécification fixe qui décide et ce qui est signalé. Aucun fait, aucun message du serveur n'y intervient.

## 2. Règles

- **PQ-R1.** Le décalage est calculé par le client seul, à partir de la scène du vaisseau et du plan de la station.
- **PQ-R2.** Le sas est prioritaire : le décalage aligne la porte de jonction de la station sur la porte extérieure du sas, comme avant.
- **PQ-R3.** La zone de déchargement de la rampe est le rectangle qui va du seuil de la rampe jusqu'à son pied, sur la largeur de la porte ; les places des conteneurs, au-delà, évitent d'elles-mêmes les bâtiments (`conteneurs.md`, R17 bis). Si elle recouvre une pièce de la station, le client le signale (une fois par poste et par classe) comme défaut de scène ; il ne déplace rien de plus.

## 2 bis. Porte du sas et passerelle d'accès

L'action « rejoindre la station » est supprimée : on passe à pied par le sas. Comme pour la rampe cargo, la porte et la passerelle d'accès sont un geste local (`docs/decisions/2026-12-12-manutention-geste-local-fait-unique.md`) : ni fait, ni message au serveur ; chaque joueur voit donc l'état de sa propre passerelle.

- **PQ-R4.** Près de la porte du sas ou de la porte du quai, une seule action ouvre ou ferme la porte du sas. Elle n'est proposée ni en vol, ni sur la passerelle d'accès.
- **PQ-R5.** Fermer : les deux portes se ferment, puis la passerelle rentre dans le quai. Ouvrir : la passerelle se pose, puis les deux portes s'ouvrent. On ne passe que lorsqu'elle est posée.
- **PQ-R6.** La passerelle ne bouge jamais sous quelqu'un : si une personne s'y trouve, la fermeture est refusée ; si quelqu'un s'y engage pendant la fermeture, elle se rouvre.
- **PQ-R7.** À chaque arrivée à quai, la passerelle est posée et le sas ouvert. Voyant du sas : vert clignotant = ouvert ; ambre = mouvement ; rouge = fermé ; rouge faible = hors du quai.

Représentation en primitives, provisoire, comme la rampe cargo ; elle sera remplacée par les images définitives du sas.

## 3. Tests

| Repère | Règle | Énoncé | Type |
| --- | --- | --- | --- |
| PQ-T01 | PQ-R2 | Avec une station nommant une pièce du vaisseau, la porte de jonction touche la porte extérieure de cette pièce. | exemple |
| PQ-T02 | PQ-R3 | Une station dont une pièce recouvre la zone de la rampe provoque un signalement ; une station qui ne la recouvre pas n'en provoque aucun. | exemple |
| PQ-T03 | PQ-R4, PQ-R5 | Fermer le sas ferme les deux portes, puis fait disparaître le passage ; l'ouvrir le rétablit, d'un côté comme de l'autre. | exemple |
| PQ-T04 | PQ-R6 | Une personne sur la passerelle empêche sa fermeture. | exemple |
| PQ-T05 | PQ-R7 | Après un départ et une nouvelle arrivée, la passerelle est posée. | exemple |
