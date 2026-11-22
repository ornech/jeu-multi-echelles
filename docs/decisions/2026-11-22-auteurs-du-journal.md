# Décision : auteurs du journal de bord (personnage ou robot, jamais un autre)

- **Date** : 2026-11-22
- **Statut** : acceptée
- **Modifie** : `2026-11-20-journal-de-bord.md` (section « Décision », ligne « Chaque entrée porte son auteur (joueur, robot, autre) »)
- **Origine** : décision de JF du 2026-11-22, série 15 du relevé (fichier « reponses » de `specs/noyau/mcd/`)
- **Raison du changement** : la mention « autre » ne désigne aucun acteur du monde. Dans le MCD validé, l'auteur d'une entrée est un personnage ou un robot, exactement l'un des deux (vue `4-journal-robot.mcd`, associations ÉCRIRE_PERSONNAGE et ÉCRIRE_ROBOT).

## Décision

- Chaque entrée porte son auteur : **un personnage ou un robot**, exactement l'un des deux. Personne d'autre n'écrit dans le journal.
- Le reste de `2026-11-20-journal-de-bord.md` est inchangé, sous réserve des décisions qui le modifient déjà (`2026-11-20-transmission-journal.md`, `2026-11-21-journal-original-copie-acces.md`, `2026-11-22-consignation-reactive-du-robot.md`).
- « Le joueur » de cette décision se lit « le personnage du joueur » (`2026-11-22-rattachements-tranche-verticale.md`, point 1).

## Conséquences

- Exigence MCD-19 de `specs/noyau/mcd-tranche-verticale.md` : une entrée sans auteur, avec deux auteurs ou avec un auteur « autre » est refusée.
- Toute mention d'un auteur « autre » dans le code, les schémas et les `.feature` est à reprendre après validation de JF (voir le tableau des impacts, section 4 de `specs/noyau/mcd-tranche-verticale.md`).
- Le statut de l'ancienne décision porte un renvoi vers la présente ; elle reste en vigueur pour le reste de son contenu.
