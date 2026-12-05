# Décision : le monde garde la tâche et la pièce, le client fait la marche

- **Date** : 2026-12-05
- **Statut** : acceptée (JF, 2026-12-05, question fermée)
- **Modifie** : `2026-12-04-presence-a-bord.md` (PB2 et PB3 : plus de trajet ni de vitesse de marche dans le monde) ; `2026-12-05-vie-de-l-equipage.md` (VE7 : le client anime aussi le chemin entre les pièces)
- **Origine** : remarque de JF du 2026-12-05 (« le serveur s'en fout un peu de savoir qui s'est déplacé dans un vaisseau ; ce qui compte, c'est la tâche que fait le PNJ ; en cas de déconnexion, le PNJ doit reprendre la tâche à laquelle il était assigné ») ; réponse de JF à la question fermée du 2026-12-05 : « Tâche au serveur »

## Décision

| N° | Énoncé | Statut |
| --- | --- | --- |
| TS1 | Le monde ne connaît, pour chaque personnage à bord, que sa **tâche** et la **pièce** où elle se fait. Un changement de pièce (ordre, routine, intention du joueur) prend effet **au tick où il est décidé** : il n'y a plus d'état « en chemin », ni de durée de trajet, ni de vitesse de marche dans le monde. | DÉCISION DE CONCEPTION, simplification provisoire : sera remplacée par le temps de trajet quand une règle en aura besoin (urgence, combat à bord) |
| TS2 | Le **client** calcule seul la marche : chemin, vitesse, évitement, portes, place dans la pièce. C'est un affichage, sans effet sur le monde. | DÉCISION DE CONCEPTION |
| TS3 | À la connexion ou à la reconnexion, chaque personnage apparaît **directement à la place de sa tâche** ; seuls les changements reçus ensuite sont animés. | DÉCISION DE CONCEPTION |

PB1 (pièce de départ) et PB4 (passerelle réservée à l'équipage) restent en vigueur : le contrôle des pièces réservées se fait sur le chemin par les portes, au moment de l'intention.

## Raison

La durée du trajet n'est lue par aucune règle aujourd'hui ; elle coûte deux faits par déplacement, un état intermédiaire que toutes les règles doivent traiter (ordre refusé « en chemin ») et un écart visible entre la marche du client et l'arrivée décidée par le monde. La tâche suffit à reprendre l'activité d'un PNJ après une déconnexion.

## Conséquences

- Noyau : `character.walk.started` et `character.room.reached` sont remplacés par un seul fait de changement de pièce ; `RoomOf::Walking` et la table `vitesse_de_marche.json` disparaissent ; le refus `presence.not_in_room` ne couvre plus le personnage en chemin.
- Message de bord : le champ `walking { from, to }` disparaît ; chaque équipier porte sa pièce (et sa tâche).
- Client : la marche entre pièces et la place selon la tâche relèvent de `specs/noyau/marche-de-l-equipage.md`.
- Spécifications à reprendre : `presence-a-bord.md` (3.1, 3.3 à 3.7, PA-I1, PA-I3, PA-T02, PA-T03, PA-T06, PA-T07), `routine-de-l-equipage.md`, `ordres-a-l-equipage.md`, `marche-de-l-equipage.md`, `bord-du-vaisseau.md`, glossaire (« en chemin », « trajet »).
