# Décision : le journal de bord

- **Date** : 2026-11-20
- **Statut** : acceptée, modifiée par `2026-11-20-transmission-journal.md`, `2026-11-21-journal-original-copie-acces.md`, `2026-11-22-consignation-reactive-du-robot.md`, `2026-11-22-auteurs-du-journal.md`, `2026-11-22-entrees-structurees-du-journal.md` (proposée)
- **Remplace** : la notion de « carnet du joueur » (`docs/experience-joueur.md`, section 3.3)
- **Modifie** : `2026-11-20-mort-et-persistance.md`, `2026-11-20-liberte-d-action.md`, `2026-11-20-assistant-personnel.md` (mentions du carnet)

## Décision

- Le journal de bord est un document du monde où sont consignés les faits que le joueur veut conserver.
- Il est rempli :
  - par le joueur : notes libres, hypothèses, ambitions ;
  - à défaut, par le robot, pour les tâches quotidiennes de gestion d'un appareil, selon un protocole connu des robots.
- Chaque entrée porte son auteur (joueur, robot, autre).
- Le journal de bord est transmis au successeur à la mort du personnage.

## Protocole de consignation des robots

- Exemples d'entrées : heures de décollage et d'appontage, trajectoire, perturbations enregistrées, quarts des membres d'équipage, avaries.
- Le protocole est défini en données. Il varie selon le modèle de robot et ses mises à jour.
- Le détail du protocole fera l'objet d'une spécification.
- Bases réelles possibles (à vérifier) : journal de bord maritime ; carnet de route et compte rendu matériel en aéronautique.
- Les entrées du robot sont stockées sous forme d'identifiant de message et de paramètres (exigence A12), jamais en texte.

## Points complémentaires (décidés le 2026-11-20)

1. **Inspection et saisie** : le journal peut être exigé ou saisi par les autorités là où la loi locale le prévoit. Une copie est possible ; la faire, et la garder, est un choix avec ses propres risques.
2. **Falsification** : le robot de base tient un journal fidèle (lecture A). Le joueur peut écrire de fausses entrées ou tenir un second journal secret ; ce sont des faits, avec le risque d'être découverts.
3. **Ce qui n'est pas consigné** n'existe que dans la mémoire du joueur. Une mise à jour du robot peut étendre ce qu'il consigne.
