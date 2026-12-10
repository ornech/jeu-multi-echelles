# Composant : l'équipage dans la vue du bord (marche, places, ordres, bulles)

- Statut : validée par JF le 2026-12-05 (question fermée : vitesse d'affichage de 1,8 m/s distincte de celle du monde)
- Modifiée par : `docs/decisions/2026-12-05-tache-au-serveur.md` (2026-12-05, acceptée : plus de champ `walking`, le client anime le changement de pièce ; TS3 à la connexion)
- Date : 2026-12-05
- Code : MQ-T01 fait le 2026-12-05 (champs `handle`, `activity`, `walking` du message `aboard`, avec les ordres) ; MQ-T03 à MQ-T06 faits le 2026-12-05 (chemin lissé, évitement, destination hors d'atteinte, portes : `client/deck/walk_grid.gd`, `walker.gd`, `crowd.gd`, réglages `walk` de `client/data/bord.json`) ; MQ-T07 et le menu des ordres (3.7, 3.9) faits le 2026-12-05 (`client order`, réglages `orders`) ; MQ-T02, MQ-T08 et MQ-T10 faits le 2026-12-05 (places, bulles, mouvements au poste : `client/deck/places.gd`, `stroll.gd`, `bubble.gd`, réglages `places`, `stroll`, `bubble`) ; MQ-T11 à MQ-T13 faits le 2026-12-05 (gestes, pauses, cession anticipée : `avatar.gd`, `stroll.gd`, `crowd.gd`) ; extension visuelle des attitudes validée le 2026-12-07 : variantes café, lecture, tablette, repas, caisse à outils, sommeil et indicateurs courts, avec portée des bulles limitée au même lieu et à 6 m
- Porte visée : travaux du client sous dérogation (`docs/decisions/2026-11-26-client-godot.md`, C3)
- Décisions servies : `docs/decisions/2026-12-05-vie-de-l-equipage.md` (VE7, proposée) ; `docs/decisions/2026-12-02-prototype-visuel-godot.md` (acceptée : PG1, PG2)
- Modifie : `specs/noyau/bord-du-vaisseau.md` (3.1 : champs de `crew` et `speech` ; 3.4 : les équipiers marchent et se placent au lieu d'être dessinés au centre ; BV-I2 : `crew.order.give` s'ajoute à `character.room.move`)
- Suppose : `specs/noyau/routine-de-l-equipage.md`, `specs/noyau/ordres-a-l-equipage.md`, `specs/noyau/paroles-de-l-equipage.md`
- Source des règles : aucune ; affichage, aucune valeur du monde

## 1. Objet

Dans la vue du bord, les équipiers marchent d'une pièce à l'autre, prennent place au poste, à table ou à leur couchette selon leur activité, s'évitent, parlent dans des bulles et reçoivent les ordres du joueur. Le client anime ; le monde décide de la pièce, de l'activité et des paroles.

Exemple : la routine du mécanicien passe du repas au travail. Le message `aboard` le donne désormais dans la propulsion. Dans le client, il se lève de table, contourne le joueur dans la coursive et ouvre la porte. Il s'installe ensuite au pupitre de la salle de propulsion.

## 2. Ce que le prototype fait, et ce qui change

| Prototype (`tools/deck/crew.gd`) | Ici |
| --- | --- |
| tour fixe écrit dans le script | pièce et activité reçues du monde |
| places en coordonnées écrites à la main | places tirées du mobilier de `client/data/bord.json` selon l'activité |
| seul le joueur est évité | tout le monde s'évite, avec une priorité de passage |
| bloqué 1,5 s, il traverse l'autre | il se décale, cède le passage ou recalcule son chemin ; jamais de traversée |
| chemin en escalier sur une grille de 10 cm | chemin lissé en lignes droites |
| destination inaccessible tenue pour atteinte | nouvel essai, puis arrêt au point atteignable le plus proche |
| portes ouvertes pour le joueur seul | portes ouvertes pour toute personne qui s'en approche |
| trois phrases en dur | clés reçues du monde, traduites (A12) |

## 3. Comportement

### 3.1 Message `aboard`

Chaque entrée de `crew` porte :
- `handle` : le numéro d'équipier ;
- `name` ;
- `activity` : la clé d'activité de la routine, ou celle de l'ordre ;
- `room` : la pièce de sa tâche (TS1).

Le message porte aussi `speech` (`paroles-de-l-equipage.md`, 3.4). Le schéma `schemas/protocol/aboard` est mis à jour.

### 3.2 Vitesse affichée

Le monde change la pièce d'un équipier au tick de la décision (TS1). Quand deux `aboard` successifs donnent deux pièces différentes, le client anime la marche à une vitesse d'affichage lue dans `client/data/bord.json` (1,8 m/s, celle du prototype). La position affichée peut donc être en retard sur la pièce du monde, sans effet : le monde ne connaît que la pièce. Une nouvelle destination reçue pendant la marche repart de la position affichée. Au premier `aboard` d'une connexion ou d'une reconnexion, chaque équipier est posé directement à la place de sa tâche, sans marche (TS3).

### 3.3 Places selon l'activité

`client/data/bord.json` reçoit une table `places`, qui associe une activité à une liste de genres de mobilier. Exemple : `watch` au pupitre ou au poste, `meal` et `leisure` à la table, `work` au poste, au pupitre, à la cuisine ou aux caisses, `sleep` à la couchette. Le premier genre de la liste présent dans la pièce donne les places de l'activité.

Une place est un point libre au bord d'un meuble, du côté du sol libre ; un meuble long en offre plusieurs, espacées d'au moins `places.spacing` (les sièges d'une table). Deux personnes ne prennent pas la même place : la suivante libre est prise, par ordre de `handle` ; à défaut, une place libre au sol de la pièce. Une activité absente de la table, ou une pièce sans mobilier de ses genres, donne une place libre au sol, près du centre de la pièce.

### 3.4 Chemin

Le chemin est calculé sur la grille de marche du prototype, toutes portes ouvertes. Il est ensuite lissé : un point intermédiaire est retiré quand la ligne droite entre ses voisins ne touche aucun obstacle.

Si la destination est inaccessible, le client recalcule une fois par seconde pendant 5 s. Puis il arrête la personne au point atteignable le plus proche, et écrit une ligne dans la sortie de diagnostic.

### 3.5 Évitement

Toute personne debout est un obstacle pour les autres. Personne ne passe à moins de 0,5 m d'une autre.

Quand le pas suivant est bloqué, celui qui n'a pas la priorité se décale perpendiculairement à sa marche, jusqu'à 0,6 m, ou attend. La priorité va, dans l'ordre : au joueur ; à celui qui marche vers une porte ; à celui qui marche ; à celui qui est arrêté. À égalité, le plus petit numéro d'équipier passe.

Bloqué plus de 3 s, il recalcule son chemin en tenant l'autre pour un obstacle. Aucune personne ne traverse une autre.

Cession anticipée : un équipier arrêté qui se trouve sur le chemin d'un marcheur prioritaire, à moins de quelques mètres devant lui, s'écarte avant d'être atteint. Il fait un pas de côté, attend à l’écart tant que le marcheur n’est pas passé, puis revient à sa place. Cette distance est fixée dans `walk.yield_ahead`.

### 3.6 Portes

Une porte s'ouvre quand une personne, joueur ou équipier, est à moins de la distance d'ouverture du prototype, et se referme quand plus personne n'y est.

### 3.7 Ordres

À moins de 1,6 m d'un équipier éveillé, dans la même pièce, la touche F ouvre le menu des ordres. La distance est un réglage d'affichage ; le monde, lui, ne demande que la même pièce. Les choix se font aux touches 1 à 5 :

1. Travailler à un poste : une seconde liste propose les pièces du plan ;
2. Prendre la veille ;
3. Faire une pause : le noyau place l'équipier dans le genre de pièce de pause, actuellement `common`, et le client le conduit à une place assise libre autour d'une table ;
4. Me suivre, remplacé par Libérer quand l'équipier vous suit.

Le client envoie `crew.order.give` v1. Un refus est traduit sur une ligne. L'acceptation n'affiche rien d'autre que la parole `order_ack` reçue du monde.

### 3.8 Bulles

Chaque parole de `speech` s'affiche dans une bulle de bande dessinée au-dessus de son locuteur : cadre clair aux coins arrondis, texte sombre, pointe dirigée vers le locuteur, largeur bornée (le texte passe à la ligne). La bulle suit le locuteur qui marche ; une nouvelle parole du même locuteur remplace la précédente. Durée : max(2,8 s, 0,055 s par caractère), comme dans le prototype. Toutes ces valeurs (durée, largeur, couleurs) sont dans `client/data/bord.json`, section `bubble`.

### 3.9 Agent

`client order --member <n> --kind <work|watch|pause|follow|release> [--room <pièce>]` soumet `crew.order.give` v1 et écrit le résultat sur une ligne.

### 3.10 Gestes au poste

Un équipier éveillé ne reste pas figé à sa place. Il se tient face à l'équipement le plus proche, qu'il s'agisse d'une console, d'un plan de travail ou d'une caisse, et ses mains travaillent. À intervalle tiré entre deux bornes, il passe à une autre place de sa pièce, en choisissant une place libre de toute autre personne. Ce peut être une place d'un autre genre de la liste de son activité, ou une autre place du même genre. À défaut, il prend un point libre du sol à moins de quelques mètres. Il fait de nouveau face à l'équipement, y reste une pause tirée entre deux bornes, puis revient à sa place. Une activité de la liste `still` (le sommeil) ne bouge pas. Un ordre ou un changement de pièce interrompt ce mouvement.

C'est un affichage. Le tirage se fait localement, dans le client. Chaque équipier a son propre générateur, initialisé par son `handle`, ce qui rend les tests reproductibles. Bornes, listes et portée de l'équipement sont dans `client/data/bord.json`, sections `stroll` et `places`.

Les poses de travail peuvent varier entre mains sur l'équipement, tablette et caisse à outils. La variante est un choix d'affichage local et ne change pas `activity`.

### 3.11 Pauses dans la pièce

Au lieu de changer de place, un équipier fait parfois une pause, selon la probabilité `stroll.break_chance`. Il en existe trois sortes, chacune avec sa propre durée tirée entre deux bornes :

- **s'étirer** : sur un point libre du sol, les bras levés ;
- **tablette** : sur un point libre du sol, une tablette en main ;
- **discuter** : il rejoint l'équipier arrêté le plus proche dans la pièce et s'arrête à une distance de conversation, face à lui. Le voisin se tourne vers lui et gesticule aussi. S'il n'a aucun voisin arrêté, il change de place comme en 3.10.

Les pauses peuvent aussi montrer un équipier assis qui boit un café fumant, lit un journal ou consulte une tablette. Le repas conserve une pose assise avec ustensile ou plateau. Le sommeil reste immobile et peut être accompagné de l'indicateur court `Zzzz`.

Le café, la lecture et le repos sont réservés à la pièce de genre `common`, qui est la salle de repos. Dans cette pièce, les places sont fournies par des banquettes latérales et des tables collectives ; l'axe central de circulation reste libre. Hors de cette pièce, ces variantes sont remplacées par une pose liée à l'activité courante.

Les indicateurs courts d'attitude ou d'activité sont des éléments d'affichage local : ils peuvent afficher `...`, `Zzzz`, `!`, `?` ou un symbole de travail. Ils ne constituent pas des paroles et ne sont pas envoyés par le noyau.

Une bulle d'indicateur ou de conversation n'est visible que si le locuteur est dans la même pièce que le personnage joueur et à au plus 6 m de sa position affichée. Elle est masquée immédiatement au-delà de cette portée.

Ces pauses restent un affichage. Les pauses qui font sortir de la pièce (boire, toilettes) relèvent du monde : voir `specs/noyau/routine-de-l-equipage.md`.

## 4. Invariants

- **MQ-I1.** La pièce dessinée d'un équipier arrêté est celle du dernier `aboard` ; s'il marche, sa destination est celle du dernier `aboard`.
- **MQ-I2.** Deux personnes affichées ne se superposent jamais à moins de 0,5 m pendant plus d'une image.
- **MQ-I3.** Le client n'écrit dans le monde que `character.room.move` et `crew.order.give`.
- **MQ-I4.** Aucune phrase, activité, genre ni pièce littéraux dans les scripts du bord.

## 5. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| MQ-T01 | 3.1 | Sur le monde de départ avancé d'une heure, chaque `aboard` est conforme à son schéma et porte `handle`, `activity` et `room` pour chaque équipier. | exemple |
| MQ-T02 | 3.3 | Test Godot : deux équipiers à l'activité de repas prennent deux places distinctes au bord de la table, toutes deux libres. | exemple |
| MQ-T03 | 3.4 | Test Godot : le chemin lissé entre deux pièces d'un plan de test a moins de points que celui de la grille, et aucun de ses segments ne touche un obstacle. | propriété |
| MQ-T04 | 3.5, MQ-I2 | Test Godot : deux équipiers qui se croisent dans une coursive de test arrivent tous deux à destination sans jamais être à moins de 0,5 m. | propriété |
| MQ-T05 | 3.4 | Test Godot : une destination inaccessible laisse l'équipier arrêté au point atteignable le plus proche après 5 s. | négatif |
| MQ-T06 | 3.6 | Test Godot : une porte s'ouvre devant un équipier seul. | exemple |
| MQ-T07 | 3.7, 3.9 | `client order` d'un `work` vers une pièce voisine écrit un résultat accepté ; vers un équipier endormi, le refus `crew.asleep`. | exemple |
| MQ-T08 | 3.8 | Test Godot : une parole reçue s'affiche, traduite, dans une bulle à pointe au-dessus de son locuteur, la suit quand il marche et disparaît après la durée calculée. | exemple |
| MQ-T09 | MQ-I4 | Les scripts de `client/deck` ne contiennent aucune clé d'activité, de genre, de pièce ni de phrase littérale. | propriété |
| MQ-T10 | 3.10 | Test Godot : un équipier au travail quitte sa place dans la borne haute de l'intervalle, puis y revient ; un équipier endormi ne bouge pas. | exemple |
| MQ-T11 | 3.10 | Test Godot : un équipier au travail arrêté à sa place a la pose de travail et fait face au meuble le plus proche. | exemple |
| MQ-T12 | 3.11 | Test Godot : avec une probabilité de pause de 1 et la seule sorte « discuter », deux équipiers de la même pièce finissent face à face à la distance de conversation, tous deux en pose de discussion. | exemple |
| MQ-T13 | 3.5 | Test Godot : un équipier arrêté au milieu d'une coursive de test s'écarte avant que le marcheur ne l'atteigne, jamais à moins de 0,5 m de lui, puis revient à sa place. | propriété |
| MQ-T14 | 3.10, 3.11 | Test Godot : les poses locales montrent au moins café fumant, journal, tablette, repas, caisse à outils et sommeil, sans modifier l'activité reçue. | exemple |
| MQ-T15 | 3.11 | Test Godot : deux équipiers en discussion alternent l'indicateur `...` et prennent la pose de conversation. | exemple |
| MQ-T16 | 3.11 | Test Godot : une bulle d'indicateur est visible à 6 m dans la même pièce, puis masquée au-delà ou dans une autre pièce. | limite |

## 6. Choix techniques (tranchés par Claude, signalés)

- **Vitesse affichée distincte de celle du monde** : à k = 24, la vitesse du monde est illisible à l'écran. Le retard d'affichage est sans conséquence, car le monde ne connaît que la pièce. Le ralentissement du temps local relèvera des bulles (phase 4).
- Grille et lissage plutôt qu'un maillage de navigation : c'est la grille du prototype, déjà éprouvée, et le lissage suffit à supprimer l'escalier.
- Priorité au joueur : il ne doit jamais être bloqué par l'équipage.
- Gestes et pauses dessinés par la pose des mains de l'avatar, sans animation image par image : c'est la forme du prototype, lisible à l'échelle de la vue.
- Les accessoires et la vapeur sont dessinés par l'avatar, sans ressources externes ; les variantes sont tirées localement par le générateur propre à chaque équipier.

## 7. Questions ouvertes

Aucune.

## 8. Sources

Composant d'affichage, sans source.
