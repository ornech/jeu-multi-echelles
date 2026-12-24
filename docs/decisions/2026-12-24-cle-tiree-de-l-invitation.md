# Décision : la clé d'un joueur invité vient de son invitation

- **Date** : 2026-12-24
- **Statut** : acceptée (JF, 2026-12-24)
- **Remplace** : `2026-11-20-authentification.md`, point 1, pour les joueurs invités ; les autres points restent
- **Raison du changement** : JF, le 2026-12-24 : « Je ne comprends rien à ta gestion des clé, il faut automatiser cela », puis, sur la clé créée par la machine du joueur et qui ne la quitte jamais : « cette décision que j'avais prise était débile ». Conception de détail par Claude

## Décision

1. L'invitation suffit à elle seule. Elle contient un code personnel, tiré au hasard par le serveur ; la machine du joueur et le serveur en calculent chacun la même clé.
2. Elle sert autant de fois que le joueur le veut, sur n'importe quel ordinateur. Exemple : Titi colle son invitation chez lui, puis le lendemain sur son portable ; rien n'est à renvoyer à JF.
3. Aucune clé n'est montrée au joueur ni à celui qui tient le serveur.
4. Une nouvelle invitation annule la précédente au prochain lancement du serveur.
5. Le joueur qui tient le serveur garde la clé de sa machine, créée sans qu'il la voie.

## Conséquences

- L'invitation vaut un mot de passe : qui la possède joue à la place de son destinataire. Elle se transmet donc par un moyen privé, et se remplace si elle a circulé.
- Le serveur garde les codes dans `users.json` : il pourrait donc jouer à la place d'un invité. C'est accepté entre joueurs qui se connaissent ; l'ouverture à un public large demandera l'authentification du compte (`2026-11-20-authentification.md`, points 3 et 6).
- Le défi signé, la preuve à chaque requête et TLS 1.3 ne changent pas : le code ne passe jamais par la connexion au jeu.
