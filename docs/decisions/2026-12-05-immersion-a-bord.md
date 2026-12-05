# Décision : immersion à bord (plan du prototype, déplacements, écrans)

- **Date** : 2026-12-05
- **Statut** : acceptée (JF, 2026-12-05, question fermée)
- **Modifie** : `2026-12-05-vie-de-l-equipage.md` (VE6 : le signe de tête n'est plus affiché)
- **Origine** : demande de JF du 2026-12-05 (« Le texte signe de la tête ne me plait pas ; supprime cela. […] les déplacements ne sont pas très intelligents. […] reprendre le plan du vaisseau du prototype que j'avais validé (remplacer le plan de la classe Polo) ainsi que tous les MFD associés, équipements, sons et éléments de décor afin de rendre le jeu plus immersif ») et réponses de JF aux questions fermées du même jour
- **Concerne** : `2026-12-05-vie-de-l-equipage.md` (VE6, VE7) ; `2026-12-05-tache-au-serveur.md`

## 1. Décision

| N° | Choix | Statut |
|---|---|---|
| IM1 | Le signe de tête n'est plus affiché : là où l'équipier saluait de la tête, il ne dit rien. | DÉCISION DE CONCEPTION |
| IM2 | Plan de la classe Polo : la **forme du prototype** (`tools/deck`) : coque, nez vitré, mobilier et aspect ; le Polo garde ses cabines et une pièce de systèmes par catégorie. | DÉCISION DE CONCEPTION |
| IM3 | Déplacements : gestes au poste (l'équipier fait face à son meuble), un équipier cède le passage, pauses dans la pièce (côté client) et **pauses hors de la pièce**, tirées par le noyau (hasard à compteur) et sans fait. | DÉCISION DE CONCEPTION ; valeurs CHOIX FICTIF, provisoire |
| IM4 | Écrans multifonctions, panneaux, équipements, sons et décor : **tout le prototype** est repris dans le client. Les valeurs affichées sont simulées par le client tant que les règles correspondantes ne sont pas codées. | DÉCISION DE CONCEPTION, provisoire (remplacé par les valeurs du monde, système par système) |

## 2. Conséquences

- IM3 : les pauses hors de la pièce se déduisent de la routine, sans fait, comme elle (`specs/noyau/routine-de-l-equipage.md`, 3.7).
- IM4 : les valeurs simulées sont affichage seul ; aucune ne remonte au noyau.
