# Décision : équipage de joueurs et gestion du serveur

- **Date** : 2026-12-24
- **Statut** : proposée
- **Concerne** : `2026-12-17-roles-client-et-moteur.md` ; `specs/noyau/connexion-locale.md` ; `specs/noyau/ordres-a-l-equipage.md`
- **Origine** : réponses de JF du 2026-12-24 aux questions fermées, et sa demande d'une interface de gestion du serveur et d'un écran de connexion ; conception de détail par Claude

## 1. Choix de JF
- Chaque joueur a son personnage. Un capitaine invite un joueur présent dans le même port ; celui-ci accepte ou refuse, puis peut partir ou être renvoyé.
- Le capitaine garde les décisions : départ, saut, contrats, achats, argent et systèmes du vaisseau. Un membre d'équipage tient la tourelle, manutentionne et répare.
- La contestation du commandement (vote, mutinerie) est abandonnée.
- Deux vaisseaux de joueurs qui se croisent se voient et s'entraident ; ils ne se combattent pas.
- Une interface gère le serveur : lancement, nouvelle partie, sauvegardes, utilisateurs et choix de leur vaisseau. Le client a un écran de connexion.

## 2. Conception proposée par Claude
### Équipage
- L'invitation, l'entrée et le départ sont des faits. Ils demandent un vaisseau à quai et une place libre.
- Le vaisseau de l'invité l'attend. À son départ, l'invité le retrouve aussitôt, même dans un autre port (simplification provisoire : une ligne régulière, avec sa durée, la remplacera).
- Le capitaine ne change pas de vaisseau tant qu'un invité est à bord.

### Ce que les joueurs se disent
- Position, allure et paroles passent d'un client à l'autre par le serveur, entre joueurs du même port ou du même vaisseau. Le serveur les relaie sans les enregistrer : le monde n'en dépend pas.
- Pendant une attaque, le client d'un seul joueur du bord conduit le combat et les autres le suivent.

### Deux vaisseaux de joueurs
- Deux vaisseaux de joueurs en vol autour du même corps central sont à portée de radio : la page DATA les montre l'un à l'autre, et ce qu'un joueur dit s'entend dans l'autre vaisseau.
- Pour rejoindre un vaisseau, il faut qu'il ait coupé ses moteurs. Le capitaine qui rejoint part d'un quai ou de sa dérive, et finit à couple.
- À couple, le capitaine qui a rejoint l'autre peut lui donner du carburant, pas l'inverse (règle RT existante, `reprise_et_remorquage.feature`). C'est un don, sans paiement.
- Un dépanneur déjà en route n'est pas rappelé quand un ami fait le plein à sa place : il vient et se fait payer (simplification provisoire : l'annulation de l'appel la remplacera).
- On ne passe pas à pied d'un vaisseau à l'autre à couple (simplification provisoire).

### Serveur
- `server manage` sert une page sur la machine du serveur seulement. Elle lance et arrête le serveur, garde ou restaure une partie, et inscrit les utilisateurs.
- Restaurer garde la sauvegarde ; la partie en cours rejoint les sauvegardes.
- La page supprime une sauvegarde, ou d'un coup toutes celles qu'une évolution des données du monde a rendues impossibles à reprendre. Une partie devenue impossible à reprendre n'est pas gardée quand une nouvelle la remplace ; la page l'annonce avant.
- Un utilisateur a un nom, un vaisseau de départ et une invitation personnelle, créée par le serveur. Un utilisateur ajouté entre tout de suite dans la partie en cours, et son personnage porte son nom. Changer le vaisseau de quelqu'un qui joue déjà demande une nouvelle partie ; une nouvelle invitation vaut aussitôt.
- Les types de vaisseaux proposés sont une donnée : `vaisseaux_proposes` dans `data/monde-depart/partie.toml`.
- Un utilisateur peut partir seul à bord : les autres places du vaisseau restent libres pour des joueurs.

### Connexion
- Le certificat du serveur est conservé d'un lancement à l'autre.
- L'invitation est une ligne : l'adresse, le certificat du serveur, puis un code personnel. Le joueur la colle dans l'écran de connexion ; rien n'est à renvoyer, aucune clé n'est montrée. Exemple : JF ajoute Titi et lui envoie son invitation ; Titi la colle et joue.
- L'invitation sert autant de fois que voulu, sur n'importe quel ordinateur (`2026-12-24-cle-tiree-de-l-invitation.md`).

## 3. Conséquences
- Une partie commencée avec une version précédente du monde ne se reprend pas : la page le dit et propose une nouvelle partie.
- La clé de la machine n'est pas protégée par une phrase secrète : à traiter avant une ouverture au public.
