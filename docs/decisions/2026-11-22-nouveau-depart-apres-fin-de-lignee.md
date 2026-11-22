# Décision : nouveau départ du compte après une fin de lignée

- **Date** : 2026-11-22
- **Statut** : acceptée
- **Modifie** : `2026-11-22-personnage-unique-et-journal-transmis.md` (point 2 : « La transmission du journal de bord est le seul moyen de changer de personnage »)
- **Origine** : décision de JF du 2026-11-22 (confirmation du contenu de `personnage-unique-et-journal-transmis`, avec une exception)
- **Raison du changement** : le point 2 ne dit pas ce qui arrive au compte quand plus aucun personnage n'est jouable. Sans exception, le compte resterait sans personnage.

## Décision

- Le point 2 de `personnage-unique-et-journal-transmis` garde sa règle : tant que la lignée continue, seule la transmission du journal de bord change le personnage.
- **Exception** : après une fin de lignée (fait `player.lineage.ended`, glossaire : plus de personnage jouable, pas la fin du monde), le compte peut recommencer avec un nouveau personnage : c'est un **nouveau départ**.
- Le reste de la décision est inchangé (un seul personnage à la fois, point 1).

## Conséquences

- Un nouveau départ n'est pas une transmission : aucun journal n'est transmis. Le nouveau personnage est créé avec son propre journal. Ce qu'il reçoit au départ (point de départ, ressources) n'est pas fixé ici ; une contrainte d'équilibrage existe déjà dans `personnage-unique-et-journal-transmis` (point 7, prix du robot de base, accessibilité depuis tout point de départ).
- **Risque d'abus** : un joueur endetté ou poursuivi pourrait provoquer sa propre fin de lignée (abandon, ou mort sans équipage) pour repartir sans dettes ni ennemis. Le coût éventuel d'un nouveau départ se tranchera avec la règle de fin de lignée, sources à l'appui ; il n'est pas fixé ici.
- Le fait qui acte le nouveau départ n'existe pas encore ; son nom est à proposer au codage de la règle (convention `domaine.objet.verbe_au_passé`).
- `personnage.feature` et `succession.feature` ne couvrent pas ce cas ; aucun scénario n'est ajouté sans l'accord de JF.
