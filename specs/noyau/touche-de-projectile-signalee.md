# Touche de projectile signalée par le client — premier raccordement

- Statut : validée par JF le 2026-12-14 pour le choix provisoire d'accepter les touches annoncées par le client avec contrôle de la pièce et de la cible.
- Portée : équipiers individualisés d'un même vaisseau ; avant le calcul des collisions côté serveur.
- Suite de `specs/noyau/consequences-locales-du-tir.md`, étape 1.

## Contrat

Le client émet `character.projectile.hit.report` v1, avec le numéro `member` de la cible dans la vue `aboard`. Le personnage tireur est celui de la session authentifiée ; aucun identifiant de tireur ni de fait ne vient de la charge utile. Un même identifiant d'intention accepté ne crée qu'un fait.

Le noyau refuse sans fait si le tireur n'est pas à bord, si le numéro ne désigne pas un membre de l'équipage de son vaisseau, si la cible est le tireur, ou si leurs pièces diffèrent au tick de l'intention. Un succès produit un fait `character.projectile.hit` v1 de nature `world`, portant tireur, cible, vaisseau et lieu intérieur ; son enveloppe porte le tick, l'exécuteur et l'intention d'origine. Le serveur ne reçoit pas les coordonnées du client et ne confirme pas la trajectoire.

Cette acceptation du rapport de touche est une **choix retenu** (`docs/decisions/2026-12-17-roles-client-et-moteur.md`, R6 et R7) : le client calcule la trajectoire et les obstacles et ne signale que la touche ; le serveur ne vérifie pas la trajectoire, un éventuel contrôle de plausibilité viendra avec le massif. Les refus actuels vérifient seulement la session, l'appartenance à l'équipage et la pièce commune. Les munitions restent locales ; la santé et la mort des équipiers relèvent désormais de `sante-des-equipiers-et-uniformes.md`. Les observations par témoins ou caméras et les réactions de faction restent absentes.

Le vendeur du comptoir suit désormais un rapport distinct, `commerce.clerk.hit.report` v1 : son comptoir sert d'identifiant pour le retrouver, mais seul le vendeur perd des points de vie. Le serveur vérifie la session, le vaisseau à quai et le comptoir de sa station, puis enregistre `commerce.clerk.hit` v1. Le vendeur possède trois points de vie dans ce prototype ; à zéro, toute nouvelle connexion reçoit cet état. Le comptoir et son terminal restent disponibles. La vérification spatiale précise du projectile reste provisoire.

## Garanties à tester

1. Une touche d'un équipier présent dans la même pièce produit un seul fait avec la bonne cible et le bon lieu, au tick de l'intention.
2. Une cible absente de l'équipage, le tireur lui-même ou une cible dans une autre pièce sont refusés sans fait.
3. La répétition du même identifiant d'intention ne crée pas une seconde touche ; un autre contenu avec cet identifiant est refusé.
4. Le serveur ne prend ni tireur ni cible par identifiant d'entité dans la charge du client ; le client annonce uniquement le numéro visible de l'équipier.
