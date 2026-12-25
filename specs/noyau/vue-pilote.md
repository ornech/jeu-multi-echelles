# Composant : vue pilote du client, pare-brise 3D et MFD (première brique)

- Statut : validée par JF le 2026-12-04 (« je valide », avec l'ajout de la barre de chargement, 3.6)
- Code : fait le 2026-12-04 (choix de réalisation en 7, « Réalisation »)
- Date : 2026-12-04
- Porte visée : travaux du client sous dérogation (`docs/decisions/2026-11-26-client-godot.md`, C3)
- Origine : demande de JF du 2026-12-04 (« récupérer les MFD et la vue 3D du prototype ») ; réponses de JF du même jour aux questions fermées : E au poste ouvre la vue pilote, qui remplace les onglets ; pare-brise en vraie scène 3D ; première brique limitée au pare-brise, à la page NAV et au radar ; caméra reculée hors de l'astre et visée vers l'arrivée ; partage « le client calcule l'affichage, le noyau tranche ce qui change le monde » ; barre de chargement montrant l'avancement et le type des données reçues
- Décisions servies : `docs/decisions/2026-12-02-prototype-visuel-godot.md` (acceptée : `tools/deck` est la référence visuelle) ; `docs/decisions/2026-12-04-radar-mfd.md` (RM3 : la vue rapprochée 3D vient ensuite ; cette brique en pose la scène)
- Modifie : `specs/noyau/bord-du-vaisseau.md`, section 3.5 et BV-T08 (E au poste ouvre la vue pilote, non plus des onglets) ; `specs/noyau/radar-mfd.md`, RF-I5 (l'agent de suivi écrit aussi les lignes `sky` et `pilot`)
- Modifiée par : `specs/noyau/mfd-pilote.md` (2026-12-04 : MFD repris du prototype, image du pilote enrichie, pages FICHE, JOURNAL et POSITION retirées) ; `specs/noyau/ordre-de-depart.md` (2026-12-04 : `sky` porte la liste des docks ; VP-I3 : la vue pilote envoie l'ordre de départ et aucune autre requête)
- Suppose : `specs/noyau/radar-de-bord.md`, `specs/noyau/radar-mfd.md`, `specs/noyau/bord-du-vaisseau.md`, `specs/noyau/vol-et-carburant.md`, `specs/noyau/positions-orbitales.md`
- Source des règles : aucune règle de jeu ; une valeur du monde ajoutée (rayon des astres, 3.1), RÉEL

## 1. Objet

Assis au poste de la passerelle, le joueur voit ce que montrait le prototype `tools/deck/cockpit` : le pare-brise et des MFD. Le prototype calculait lui-même le vol à partir des fichiers de la carte et avançait son propre temps. Ici, ce qui est montré vient du serveur ; le client ne fait que le calcul de l'affichage.

Exemple : le personnage du compte de test est sur la passerelle d'un vaisseau en attente près de Kourou. Il s'approche du poste et appuie sur E. Par le pare-brise, il voit la Terre et, plus loin, la Lune qui avance sur son orbite, sur un ciel étoilé. Le MFD de gauche montre la page NAV : ni destination ni vol. Le MFD du centre montre le radar. Vers 5 minutes réelles, le cargo du ravitaillement quitte Kourou : il apparaît sur le radar et s'en éloigne. Échap ou E rend la vue du bord.

**Partage du travail (réponse de JF du 2026-12-04).**
- **Le client** calcule tout ce qui n'est qu'affichage : la position des astres à chaque image, d'après leurs orbites connues de tous ; la scène 3D ; la caméra.
- **Le noyau** tranche tout ce qui change le monde. Le client n'émet jamais de fait, seulement des intentions.
- **Coût.** Le serveur n'envoie, à chaque tick, que l'état du vaisseau du personnage, ce qui coûte de l'ordre de la microseconde par session. Les orbites partent une seule fois, à la connexion.

Hors périmètre, pour les briques suivantes :

- les vaisseaux vus dans le pare-brise. Ils seront d'abord des parallélépipèdes à la taille tirée de leur classe, puis des modèles `.glb` (RM3) ;
- la position des bases en latitude et longitude, et la collision entre un vaisseau et un astre. Ce sont deux buts de la 3D posés par JF, mais ils relèvent du noyau, chacun dans sa spécification ; le client les montrera ;
- les textures des astres ;
- le Soleil, que le noyau ne place pas encore ;
- toute commande depuis le poste.

Les commandes de temps du prototype (vitesses, saut) disparaissent : le temps du monde appartient au serveur.

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| vue pilote du prototype, ouverte par E au poste, sans onglets | réponses de JF du 2026-12-04 ; `2026-12-02-prototype-visuel-godot.md` |
| pare-brise en scène 3D, prête pour les vaisseaux | réponse de JF du 2026-12-04 ; RM3 |
| affichage calculé par le client, monde tranché par le noyau | réponse de JF du 2026-12-04 ; `CLAUDE.md` (aucun acteur n'émet de fait) |
| le client n'affiche que ce que le serveur envoie (A15) ; aucune chaîne en dur (A12) | `docs/decisions/2026-11-20-frontiere-client.md` |
| aucun nom d'astre, de classe ni de genre dans le code ou les tests | consigne de JF (paramètres corrigeables) |

## 3. Comportement

### 3.1 Donnée ajoutée : rayon des astres

Le catalogue `data/catalogue/corps.json` reçoit, pour chaque astre, la colonne `rayon_moyen` en mètres : rayon moyen, RÉEL, avec la source de la ligne : `naifgenerickernels` pour les planètes et leurs lunes, `jplsbdbqueryapi` pour les astéroïdes, toutes deux déjà citées par la table. Le fait de définition des astres la porte. Aucune règle ne s'en sert encore ; la future collision avec un astre en aura besoin.

### 3.2 Ciel, envoyé une fois

Après l'authentification, chaque session reçoit un message `sky`, une seule fois :

```json
{"type": "sky", "time_rate": 24,
 "bodies": [{"body": "body.earth", "radius_m": 6371000,
             "rotation_initial_ndeg": 98796565077, "rotation_ndeg_per_day": 360985623500},
            {"body": "body.moon", "radius_m": 1737400, "centre": "body.earth",
             "orbit_radius_m": 384400000, "mean_motion_ndeg_per_day": 13176358000, "initial_phase_ndeg": 0}]}
```

Il porte chaque astre du catalogue, avec sa clé de désignation, son rayon et, pour un satellite, son orbite telle que le noyau la garde, sa rotation telle que le noyau la garde (angle du méridien de longitude 0 au temps 0 et vitesse), ainsi que le rapport `k` du temps du monde au temps réel. Ce sont des données connues de tous, non des croyances du personnage.

Il porte aussi les stations à quai (`docks` : `name`, `body`, `latitude_ndeg` au sol) et, pour celles qui ne sont pas au centre de leur astre, leur place autour de lui : `stand`, avec `distance_m`, `angle_ndeg` et `aligned`. L'angle part du méridien de longitude 0 ; pour un point de Lagrange (`aligned`), il part de la direction de l'astre vu de son astre central. Le client place ainsi chaque station où le noyau la place : radar, distances et vue extérieure.

### 3.3 Image du pilote, à chaque tick

`Kernel::pilot_view(character, time_ms)` rend, sans rien écrire :

- `Unavailable` si le personnage ne se tient pas dans une pièce du genre de consultation : même condition que le radar (`radar-de-bord.md`, 3.2) ;
- sinon `On`, avec les éléments suivants :
  - `frame` : la clé de l'astre central autour duquel se trouve le vaisseau ;
  - `x_m`, `y_m` : sa position autour de cet astre, dans le plan commun ;
  - `velocity_mm_s` : sa vitesse, nulle hors d'un vol ;
  - `flight` : en vol seulement, le nom de l'établissement de départ et celui d'arrivée, puis `departure_ms`, `switch_at_ms`, `arrival_ms`, `runs_dry` et le point d'arrivée.

Un vaisseau amarré ou en attente reçoit aussi `On`, sans `flight`.

`establishments` décrit, vus de l'extérieur, l'établissement quitté ou d'amarrage et celui de destination, s'ils sont habités : `name`, `inhabitants`, `docks` et `stocks` (`good`, clé de libellé, et `stock_kg`). Le pare-brise en dessine la base (3.5).

À chaque tick atteint, à côté des messages `radar` et `aboard`, chaque session authentifiée reçoit :

```json
{"type": "pilot", "tick": 812, "state": "on", "time_ms": 48720000, "frame": "body.earth",
 "x_m": 0, "y_m": 0, "velocity_mm_s": [0, 0]}
```

En vol, le message porte en plus `"flight": {"from": "…", "to": "…", "departure_ms": …, "switch_at_ms": …, "arrival_ms": …, "runs_dry": false, "arrival_x_m": …, "arrival_y_m": …}`. Aucun identifiant d'entité n'est transmis. Les noms d'établissement sont des données du monde, comme les immatriculations du radar.

Schémas : `sky.schema.json` et `pilot.schema.json`, à ajouter dans `schemas/protocol/`. L'agent `client follow` écrit aussi ces lignes.

### 3.4 Calculs du client

- **Temps affiché.** Le client garde le `time_ms` du dernier `pilot` reçu et l'instant réel de sa réception. Le temps affiché vaut ce `time_ms` plus le temps réel écoulé depuis, multiplié par `time_rate`.
- **Astres.** Pour un satellite, la position autour de son astre central vaut le rayon d'orbite, dans la direction donnée par la phase initiale augmentée du mouvement moyen multiplié par le temps : la même formule que le noyau (`positions-orbitales.md`), calculée en flottants. L'astre central est à l'origine.
- **Vaisseau.** Entre deux messages, sa position avance de sa vitesse multipliée par le temps écoulé. Elle est recalée à chaque message reçu.
- **Départ et approche.** Voir `mfd-nav.md`, 3.6.

### 3.5 Vue pilote (Godot)

À moins d'un mètre du poste, E ouvre la vue pilote par-dessus la vue du bord. Échap ou E la referme. Le pilote a **deux regards**, que la touche V ou la touche de la planche échange (choix de JF du 2026-12-25) : **dehors**, à l'ouverture, le pare-brise occupe presque toute la vue, dans une cabine dessinée, avec une planche basse (bande d'état, lampe, touches du HUD, gaz, saut) ; **à bord**, deux grands MFD sous une bande de pare-brise. La cabine et la planche sont de métal usé (demande de JF du 2026-12-25) : tôles vissées, peinture écaillée, bandes orange, marques peintes, lueur ambre sous la casquette ; ce décor ne prend rien de plus sur la vue extérieure et n'informe de rien. Le HUD : `mfd-pilote.md`, 3.9.

**Pare-brise.** C'est une scène 3D de Godot, vue par une caméra placée au vaisseau, dans le plan commun ; le haut de l'image est la normale du plan. Elle contient :

- un ciel étoilé, dessin de fond sans valeur du monde ;
- une sphère pour chaque astre du même astre central que le vaisseau. Sa surface suit `specs/noyau/carte-textures.md` (modification du 2026-12-04, demande de JF : « les planètes n'ont pas de textures ») : la carte réelle quand le catalogue de la carte (`tools/system_map/textures.json`) en nomme une, une surface générique de la famille réglée par `client/data/pilote.json` sinon ; si le fichier nommé manque, une couleur unie, réglée par le même fichier (couleur neutre pour un astre absent). La sphère tourne avec la rotation de l'astre (modification du 2026-12-20, demande de JF : à quai à Lagrange, la Terre montrait l'Australie) : le méridien de longitude 0 est à l'angle que le noyau calcule pour les points d'attache, le centre de la carte à la longitude `centre_longitude_deg` du catalogue de la carte ; un lieu à la longitude L voit donc sous lui la longitude L. À quai au sol, le globe est incliné à la latitude du lieu ; en vol, il passe de celle du départ à celle de l'arrivée (2026-12-24 ; affichage seul). Jupiter, Saturne, Uranus et Neptune ont leurs anneaux et leur axe réel (`client/data/rings.json`, 2026-12-24). Ailleurs, pôles vers la normale du plan : simplification provisoire `unknown_orientation`, remplacée par l'orientation réelle des corps en 3D.

L'échelle de la scène est réduite : chaque astre est placé dans sa direction, à une distance bornée, et son rayon est réduit dans la même proportion. Sa taille apparente est donc exacte.

Direction de la caméra (réponse de JF) :

- en vol, vers le point d'arrivée ;
- moteurs coupés en vol (RESET NAV, panne), dans la direction regardée au moment de la coupure : le vaisseau garde sa vitesse et son orientation ;
- sinon, vers l'horizon de l'astre qui occupe le plus le ciel : à un quai de la Lune, la Lune et non la Terre.

Près d'un astre, la visée s'abaisse pour garder l'horizon dans l'image (`horizon_deg`). L'angle de vue (`field_of_view`, 80°) est horizontal : la bande large du pare-brise ne déforme pas l'image.

La caméra ne descend jamais sous `eye_m` (25 m) au-dessus du sol d'un astre.

**Arrivée au sol** (demande de JF du 2026-12-25 : « on n'a plus l'impression d'avancer ») :

- **Trajectoire.** Une longue descente en pente douce, toujours vers la base, dans le repère du sol qui tourne ; aucun glissement de côté. Le changement de latitude du globe se fait plus haut, en route. Autour d'une lune, le trajet se calcule dans le repère de cette lune, puis se reporte dans celui de sa planète : même descente, sans à-coup d'arrondi.
- **Sol de près.** Sous 8 % du rayon, le sol est calculé au mètre et non plus peint sur la sphère : relief, parcelles là où la carte est verte, houle en mer, brume. Grain : `carte-textures.md`, 3.4.
- **Base.** À moins de 60 km, la base se dessine en volume, dans le même registre que les stations : aires d'atterrissage cernées de murs pare-souffle et de portiques de service (une par quai), aérogare blindée à trois hangars éclairés, tour, antennes, centrale, grues, balisage, logements selon le nombre d'habitants (sous dômes là où l'air manque), abris et relais autour. Le couloir d'approche reste dégagé. Ses **stocks réels** se comptent : un conteneur par tranche entamée de 10 t d'une marchandise, à sa couleur, une cuve par tranche de 40 t pour ce qui coule, 600 conteneurs et 24 cuves au plus. Disposition et aspect : CHOIX FICTIF, réglages `bases` de `client/data/pilote.json`.

**Stations en orbite** (demande de JF du 2026-12-25 : des infrastructures proches de Star Wars et de The Expanse). À moins de 60 km, une station se dessine en volume dans le repère du vaisseau : un noyau d'étages empilés, blindés et éclairés, des jetées d'accostage (une pour trois quais), des tambours de logements selon le nombre d'habitants, ses conteneurs et ses cuves (150 et 14 au plus), panneaux solaires, radiateurs et mâts. Le vaisseau accoste par bâbord, passerelle posée ; la station arrive donc par l'arrière quand il finit son freinage. En attente d'un quai, elle est vue de côté, à 1,2 km environ. Disposition et aspect : CHOIX FICTIF, tirés du nom de la station ; aucun vaisseau n'y est dessiné s'il n'existe pas. Pour une destination en orbite, distance et rapprochement sont comptés par rapport à la station, qui se déplace.

**MFD.** Spécifiés par `specs/noyau/mfd-pilote.md` : pages, sous-pages et convention des touches.

Les réglages d'affichage (couleurs, distance bornée, pages par défaut) sont dans `client/data/pilote.json` : ce sont des réglages du client, pas des valeurs du monde. Chaque texte affiché vient de `client/locale/fr.po`.

### 3.6 Chargement du monde (demande de JF)

Après « Se connecter », tant que le client n'a pas reçu ce qu'il lui faut pour afficher le monde, il montre une barre de progression (gaugebar) au lieu de la vue du bord.

- **Étapes.** Les types de données attendus sont, dans l'ordre : connexion de l'agent, ciel (`sky`), bord (`aboard`), pilote (`pilot`), radar (`radar`). La liste est dans `client/data/pilote.json`, réglage du client.
- **Avancement.** La barre avance d'un cran à la première réception de chaque type.
- **Libellé.** Sous la barre s'affiche le libellé traduit du type reçu en dernier, et le nombre de types reçus sur le nombre attendu. Exemple : « Bord reçu — 3 / 5 ».
- **Fin.** Quand tous les types sont reçus, la vue du bord remplace la barre.
- **Échec.** Si l'agent de suivi s'arrête avant, la barre reste et le motif s'affiche en dessous, avec `client.feed_ended`.

Détail (demande de JF du 2026-12-04 : « bien plus de granularité sur les informations chargées, chaque fichier ou donnée, mais en limitant les requêtes au serveur ») :

- **Élément chargé.** Sous la barre, sur une seule ligne, l'élément chargé en dernier ; le suivant le remplace (demande de JF du 2026-12-04). Les éléments, dans l'ordre d'arrivée :
  - chaque fichier local du client (textes, réglages du bord, de la vue pilote, du radar) ;
  - la position reçue à la connexion, avec le nom du lieu ;
  - chaque astre du ciel, avec son rayon ;
  - le plan du vaisseau (nombre de pièces et de portes), l'équipage (nombre de membres) et la pièce du personnage ;
  - l'astre central et le vol en cours, ou l'absence de vol ;
  - le nombre de plots du radar, ou son état.
- **Sans requête de plus.** Ces lignes sont tirées des messages déjà reçus, et seulement de la première réception de chaque type : le chargement n'ajoute aucune requête au serveur.
- **En attente.** Une ligne nomme les types encore attendus. Exemple : « En attente : ciel, pilote ».
- **Silence du serveur.** Si l'agent tourne et qu'un type manque encore après le délai de `pilote.json` (10 s), le motif s'affiche sous la barre. Exemple : « Le serveur n'a pas envoyé : ciel, pilote. Il est sans doute plus ancien que le client : relancez-le. »

## 4. Invariants

- **VP-I1.** Le pare-brise ne montre que les astres du message `sky`, placés au temps affiché. Le client ne connaît aucun astre d'avance.
- **VP-I2.** La taille apparente d'un astre est celle que donnent sa distance et son rayon, à un pour cent près.
- **VP-I3.** La vue pilote n'écrit rien dans le monde et n'envoie aucune requête.
- **VP-I4.** Aucun astre, aucune classe, aucun genre ni aucun établissement n'est écrit en littéral dans les scripts ni dans le code.
- **VP-I5.** Aucun identifiant d'entité n'est transmis dans `sky` ni dans `pilot`.

## 5. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| VP-T01 | 3.1 | Chaque astre du catalogue a un rayon moyen positif, avec son statut et sa source ; le fait de définition le porte. | propriété |
| VP-T02 | 3.2, VP-I5 | Une session authentifiée reçoit un seul `sky`, conforme à son schéma, avec chaque astre du catalogue et son orbite, sans identifiant d'entité. | exemple |
| VP-T03 | 3.3, VP-I5 | Sur un monde de test, un personnage sur la passerelle d'un vaisseau en vol reçoit `On` avec son astre central, sa position, sa vitesse et son vol, sans identifiant d'entité. | exemple |
| VP-T04 | 3.3 | Le même personnage dans une autre pièce reçoit `Unavailable` ; à bord d'un vaisseau amarré ou en attente, il reçoit `On` sans `flight`. | négatif |
| VP-T05 | 3.3 | Sur le monde de départ, une session reçoit à chaque tick un `pilot` conforme à son schéma ; lorsqu'elle est à bord, `client follow` écrit aussi la projection `systems` définie par `acces-aux-systemes-et-panneaux.md`, et rien d'autre. | exemple |
| VP-T06 | 3.4 | Pour chaque satellite et à plusieurs instants, la position calculée par le client est à moins de 10 m de celle du noyau (`place_position`). | propriété |
| VP-T07 | 3.5 | Près du poste, E ouvre la vue pilote, regard dehors, MFD masqués ; V montre deux MFD aux pages NAV et PROP (`mfd-pilote.md`) et masque la planche basse, V à nouveau revient dehors ; loin du poste, E n'ouvre rien ; Échap la referme. | exemple |
| VP-T08 | 3.5, VP-I1, VP-I2 | Pour des messages donnés, le pare-brise contient une sphère par astre du même astre central, et la taille apparente de chacune est exacte à un pour cent près. | propriété |
| VP-T09 | 3.5 | Un vaisseau au centre de son astre central voit l'astre devant lui, la caméra étant hors de la sphère. | exemple |
| VP-T10 | 3.5 | La page NAV affiche les heures et la distance du vol reçu ; hors d'un vol, la mention « aucun vol ». | exemple |
| VP-T12 | 3.6 | Une suite de messages donnée fait avancer la barre d'un cran par type reçu pour la première fois, affiche le libellé du dernier type reçu, et montre la vue du bord après le dernier type attendu, pas avant. | exemple |
| VP-T13 | 3.6 | La ligne du chargé affiche un seul élément à la fois ; la suite des éléments porte un par fichier local, une par astre du ciel, et les lignes du bord, du pilote et du radar, chacune une seule fois même si le type revient ; la ligne d'attente nomme les types manquants ; aucun appel à l'agent de vues n'est fait pendant le chargement. | exemple |
| VP-T14 | 3.6 | Un serveur qui n'envoie que `aboard` et `radar` laisse la barre en place et, passé le délai, affiche le motif nommant le ciel et le pilote. | négatif |
| VP-T15 | 3.3 | L'image porte l'établissement de départ et sa destination, avec habitants, quais et stocks. | exemple |
| VP-T16 | 3.5 | Sur plusieurs trajets vers une base au sol, sous 100 km le vaisseau avance toujours vers elle, sans dérive de côté, sur une pente de moins de 35 % ; la base apparaît avec le nombre de conteneurs et de cuves de ses stocks. | propriété |
| VP-T17 | 3.2 | Pour chaque station à quai et à plusieurs instants, la position tirée du `sky` est à moins de 1 km de celle du noyau (`place_position`). | propriété |
| VP-T18 | 3.5 | À quai en orbite, la station est dessinée à bâbord, passerelle posée, et aucun de ses points ne passe le plan de la coque ; au départ, la passerelle se retire ; au-delà de la distance d'affichage, la station disparaît ; quais, logements, conteneurs et cuves suivent ce qui est connu d'elle. | exemple |
| VP-T11 | VP-I4, A12 | Les scripts de la vue pilote ne contiennent aucun astre, classe ni genre du catalogue ; chaque texte affiché vient de `client/locale/fr.po`. | propriété |

## 6. Cas limites

- Vaisseau hors de tout astre central connu (cas impossible au départ) : ciel seul.
- Message `pilot` en `unavailable` pendant que la vue est ouverte (le personnage a été déplacé) : la vue pilote se referme.
- L'agent de suivi s'arrête : le temps affiché s'arrête au dernier message reçu, et les MFD affichent `client.feed_ended`, comme le radar.

## 7. Choix techniques (tranchés par Claude, signalés)

- **Préfixe et messages.** Préfixe VP (vue pilote). `pilot` est poussé à chaque tick, comme le radar ; `sky` est envoyé une seule fois.
- **Scène réduite.** Distance bornée et rayon réduit dans la même proportion : les flottants de Godot ne tiennent pas les distances de la Terre à la Lune au mètre près.
- **Concordance des orbites.** Le calcul est fait deux fois : en entiers dans le noyau, qui fait foi, et en flottants dans le client, pour l'affichage. VP-T06 vérifie qu'ils concordent.
- **Reprise du code.** Le code du prototype (`mfd_unit.gd`, `mfd_screen.gd`, `nav_page.gd`, disposition de `cockpit.gd`) est repris dans `client/` et adapté. `tools/deck` reste inchangé.

**Réalisation (2026-12-04).**

- Ciel lu une fois au démarrage du serveur, par la méthode `sky` du port du monde.
- VP-T06 : référence `client/tests/orbits.json`, vérifiée contre le noyau par un test Rust.
- Distance bornée : *B·d/(B+d)*, croissante, *B* dans `pilote.json`.

## 8. Questions ouvertes

Aucune.

## 9. Sources

Rayon moyen des astres : `naifgenerickernels` et `jplsbdbqueryapi` (déjà dans `docs/sources.bib`). Le reste est affichage.
