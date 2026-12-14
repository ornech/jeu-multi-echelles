# Contrôle des lieux du monde de départ — premier incrément

- Statut : validée par JF le 2026-12-14 pour les deux choix de contrôle (réponses : héritage du lieu englobant ; organisation propriétaire pour le vaisseau).
- Portée : état zéro du monde de départ. Le changement de contrôle en cours de partie et sa transmission aux clients feront l'objet d'un incrément distinct.
- Modifie pour ce monde la possibilité de laisser `organisation_au_pouvoir` nul dans `specs/noyau/cohortes.md`, section 3.1.

## Règle

Tout lieu jouable du monde de départ possède une organisation de contrôle au tick 0. Un établissement reçoit l'organisation indiquée par ses données. Un lieu contenu, sans contrôle distinct, hérite de celui de son lieu englobant ; c'est le cas des comptoirs actuels. L'intérieur d'un vaisseau reçoit l'organisation propriétaire du vaisseau, y compris lorsqu'il est à quai ; il ne prend pas celle du port.

Pour ce premier incrément, `starting_world` résout ces liens lors du développement des tables et renseigne `organisation_au_pouvoir` sur chaque ligne de `lieu`. Il n'invente aucune faction. Un établissement sans organisation de contrôle connue refuse la genèse. Le chargeur existant transmet ensuite ces autorités au noyau dans l'état zéro.

Ce renseignement au tick 0 ne représente pas encore un mécanisme de succession automatique : avant d'introduire un fait de prise de contrôle, le moteur devra résoudre à nouveau les dépendances des lieux contenus et les publier aux joueurs concernés. Aucun changement de contrôle n'est encore possible dans le jeu.

## Garanties

1. Aucun lieu du monde de départ ne reste sans organisation au pouvoir au tick 0 ; l'organisation existe dans les lignes importées.
2. Chaque comptoir reçoit le même contrôle initial que l'établissement qui le contient.
3. Chaque intérieur de vaisseau reçoit le contrôle initial de l'organisation propriétaire du vaisseau, même lorsque ce dernier est à quai sous l'autorité d'une autre organisation.
4. Les identifiants des lieux et des autres objets, les effectifs et les positions des vaisseaux restent identiques avec les mêmes données et la même racine de hasard.

## Hors périmètre

Les lieux de référence utilisés par les anciens tests ne représentent pas tous des lieux jouables et conservent leurs données. Les réactions des PNJ, les incidents, les relations entre factions et le flux d'information multijoueur ne sont pas modifiés dans cet incrément.
