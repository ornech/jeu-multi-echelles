# Composant : placement du vaisseau sur son poste à quai (client)

- Statut : à valider par JF
- Date : 2026-12-13
- Porte visée : jalon Commerce (phase 3 bis), vue du bord
- Origine : décision `docs/decisions/2026-12-13-placement-a-quai-cote-client.md` ; réponse de JF du 2026-12-13 : sas prioritaire, rampe signalée
- Suppose : `specs/noyau/marquages-du-tarmac.md`, `specs/noyau/manutention-et-chargement.md`

## 1. Objet

À quai, le plan de la station est décalé pour que sa porte de jonction touche la porte extérieure du sas du vaisseau (client, `_station_shift`). La rampe cargo se trouve ailleurs sur la coque : sa zone de déchargement peut se superposer à un bâtiment de la station. Cette spécification fixe qui décide et ce qui est signalé. Aucun fait, aucun message du serveur n'y intervient.

## 2. Règles

- **PQ-R1.** Le décalage est calculé par le client seul, à partir de la scène du vaisseau et du plan de la station.
- **PQ-R2.** Le sas est prioritaire : le décalage aligne la porte de jonction de la station sur la porte extérieure du sas, comme avant.
- **PQ-R3.** La zone de déchargement de la rampe est le rectangle qui va du seuil de la rampe jusqu'à son pied, sur la largeur de la porte ; les places des conteneurs, au-delà, évitent d'elles-mêmes les bâtiments (`conteneurs.md`, R17 bis). Si elle recouvre une pièce de la station, le client le signale (une fois par poste et par classe) comme défaut de scène ; il ne déplace rien de plus.

## 3. Tests

| Repère | Règle | Énoncé | Type |
| --- | --- | --- | --- |
| PQ-T01 | PQ-R2 | Avec une station nommant une pièce du vaisseau, la porte de jonction touche la porte extérieure de cette pièce. | exemple |
| PQ-T02 | PQ-R3 | Une station dont une pièce recouvre la zone de la rampe provoque un signalement ; une station qui ne la recouvre pas n'en provoque aucun. | exemple |
