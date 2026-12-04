# Décision : présence d'un personnage dans les pièces de son vaisseau

- **Date** : 2026-12-04
- **Statut** : proposée
- **Modifie** : `2026-11-30-plan-du-vaisseau-a-l-ecran.md` (IJ3 : pour les vaisseaux, le monde sait désormais dans quelle pièce se tient un personnage ; la marche locale du client sera remplacée par l'intention de déplacement)
- **Origine** : `2026-12-04-radar-de-bord.md` (RB1 : radar vu depuis la passerelle seulement) ; réponses de JF aux questions fermées du 2026-12-04

## 1. Décision

| N° | Choix | Statut |
|---|---|---|
| PB1 | À l'état zéro, chaque membre d'équipage d'un vaisseau se tient **sur la passerelle**. La pièce de départ est une donnée. | DÉCISION DE CONCEPTION, simplification provisoire : sera remplacée par l'**affectation selon le métier** |
| PB2 | Un personnage change de pièce par une intention ; le trajet **prend du temps**, selon la distance parcourue par les portes et une vitesse de marche. | DÉCISION DE CONCEPTION |
| PB3 | La vitesse de marche à bord est de **1,4 m/s**. | CHOIX FICTIF, provisoire |
| PB4 | Seuls les **membres de l'équipage** du vaisseau entrent sur la passerelle. | DÉCISION DE CONCEPTION |

## 2. Affectation des personnages (consigne de JF)

JF tient l'affectation des personnages pour un mécanisme majeur, à traiter plus tard : elle touchera tous les PNJ et implique grade, métier, lieu de travail, lieu de vie et participation au mécanisme de graines (liste non exhaustive). Elle devra pouvoir être **corrigée facilement après les tests des bêta-testeurs**. D'où PB1 : la pièce de départ est une donnée, marquée provisoire, que la règle d'affectation remplacera sans toucher au code.

## 3. Conséquences

- Un module « présence à bord » (`specs/noyau/presence-a-bord.md`) précède le radar de bord.
- Les genres de pièce réservés à l'équipage (PB4) sont une donnée : d'autres pourront s'y ajouter sans code.
- Les autres questions de l'accès (portes verrouillées, droits délégués, prisonniers) restent hors de cette décision.
