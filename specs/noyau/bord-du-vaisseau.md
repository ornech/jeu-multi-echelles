# Composant : le bord du vaisseau dans le client, vu de dessus comme `tools/deck`

- Statut : validée par JF le 2026-12-04
- Modifiée par : `specs/noyau/porte-exterieure.md` (2026-12-05 : `plan.exterior_doors`, porte extérieure dessinée fermée sur la cloison de sa pièce) ; `specs/noyau/marche-de-l-equipage.md` (2026-12-05, proposée : champs de `crew` et `speech`, marche et places des équipiers, ordres) ; `specs/noyau/vue-pilote.md` (2026-12-04 : E au poste ouvre la vue pilote, pare-brise et deux MFD, à la place des onglets de 3.5 ; BV-T08 remplacé par VP-T07 ; une barre de chargement précède la vue du bord) ; validation JF du 2026-12-06 : régime d'accès explicite ; précisions de Claude du 2026-12-06, affichage seul et non validées : interaction contextuelle, postes spécialisés (`mfd` + `page`), places (`sit`) et vie à bord, 3.4 et 3.5, BV-T12
- Date : 2026-12-04
- Porte visée : travaux du client sous dérogation (`docs/decisions/2026-11-26-client-godot.md`, C3)
- Décisions servies : `docs/decisions/2026-12-02-prototype-visuel-godot.md` (acceptée : PG1, PG2) ; `docs/decisions/2026-11-29-vue-de-dessus.md` (acceptée : VD2, 2D en couches) ; `docs/decisions/2026-12-04-radar-de-bord.md` (RB1 : radar vu depuis la passerelle)
- Suppose : `specs/noyau/presence-a-bord.md` (validée : pièce de chaque personnage, marche, `character.room.move`) ; `specs/noyau/connexion-locale.md` ; `specs/noyau/radar-mfd.md`
- Modifie : `specs/noyau/radar-mfd.md` (3.1 et RF-I5 : l'agent de suivi écrit aussi les lignes `aboard`) ; `specs/noyau/client-connexion.md` (après la connexion, plus de liste de vues)
- Source des règles : aucune ; affichage, et une règle de perception tranchée par JF (3.2)

## 1. Objet

Après « Se connecter », le joueur voit son personnage dans son vaisseau, de dessus, dessiné comme le prototype `tools/deck`, mais d'après le plan que le serveur envoie et non un plan écrit à la main. Exemple : le personnage est sur la passerelle d'un Polo amarré ; le joueur le fait marcher (ZQSD ou flèches) jusqu'à la coursive ; en passant la porte, le client demande au serveur le déplacement vers la coursive ; les autres membres d'équipage sont dessinés dans leur pièce. Revenu au poste de la passerelle, il appuie sur E : les écrans du poste s'ouvrent sur le radar, la fiche du vaisseau et le journal de bord.

Première de quatre briques, ordre fixé par JF le 2026-12-04 : bord (ce composant), électricité (nouvelle règle du monde), soute, salle des machines. Le décor est statique ici ; il deviendra dynamique avec ces briques.

Hors périmètre : électricité, incendie, repas, sommeil, ordres à l'équipage, sons d'état (briques suivantes ou plus tard) ; marche des PNJ (affectation provisoire : tous sur la passerelle) ; stations et colonies ; vue 3D du cockpit (RM3).

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| vue de dessus du prototype, référence visuelle | PG1, PG2 |
| une seule direction après la connexion ; autres vues sur les écrans de la passerelle | réponses de JF du 2026-12-04 |
| tout l'équipage à bord est vu dans sa pièce | réponse de JF du 2026-12-04 |
| le client n'affiche que ce que le serveur envoie (A15) ; aucune chaîne en dur (A12) | `docs/decisions/2026-11-20-frontiere-client.md` |
| aucun nom de genre, de classe ni de pièce dans le code ou les tests | consigne de JF (paramètres corrigeables) |

## 3. Comportement

### 3.1 Message `aboard` (serveur)

À chaque tick atteint, à côté de l'image du radar, chaque session authentifiée reçoit :

```json
{"type": "aboard", "tick": 812, "state": "aboard", "access": "docked", "vessel_class": "vessel_class.polo",
 "plan": {"pieces": [...]},
 "me": {"room": "bridge"},
 "crew": [{"name": "Alma", "room": "corridor"}, {"name": "Iris", "room": "mess"}]}
```

- `plan` : le plan de la classe, au format de la vue `vessel` ;
- `me` : `room`, la pièce où se tient le personnage (`room_of` ; `docs/decisions/2026-12-05-tache-au-serveur.md`) ;
- `crew` : chaque autre membre d'équipage à bord du même vaisseau, avec son nom et sa pièce ou sa destination (règle de perception, 3.2) ;
- `state` : `aboard` ; hors d'un vaisseau, le message porte `"state": "ashore"` avec `type`, `tick`, `world_time_ms` et les quêtes personnelles perceptibles, lorsqu’il y en a.
- `access` : pour un personnage à bord, `docked` si le vaisseau est amarré, `holding` s'il attend près d'une station sans quai, et `in_flight` dans les autres situations non amarrées. Ce champ est absent à terre. Seul `docked` autorise le décor, les collisions et les interactions de station.

Aucun identifiant interne du personnage ou de son vaisseau. Les désignations nécessaires aux actions sur les objets et les contrats sont définies par leurs propres spécifications. Les contacts utilisent les indicateurs relatifs au joueur de `contact-et-degradation.md` (validation de JF du 2026-12-22). Schéma : `schemas/protocol/aboard.schema.json`.

### 3.2 Règle de perception

Un personnage à bord perçoit tout l'équipage de son vaisseau, dans sa pièce (réponse de JF, 2026-12-04). Statut : DÉCISION DE CONCEPTION, provisoire ; remplacée par : perception par pièce et par capteur quand des personnes pourront se cacher à bord.

### 3.3 Agent

- `client follow` remplace `client radar` : il écrit chaque message `radar` et `aboard`, une ligne chacun.
- `client move --room <pièce>` soumet `character.room.move` v1 et écrit le résultat de l'intention sur une ligne.

### 3.4 Vue du bord (Godot)

Après la connexion, l'écran est la vue du bord, sans liste. Elle reprend de `tools/deck`, en les adaptant à un plan reçu :

- dessin en couches : coque, sols, mobilier, cloisons, portes, lumières, d'après `plan` ;
- lampes des pièces peintes d'avance dans une carte de lumière que les couches lisent ; elle n'est refaite que quand une porte bouge ou que l'éclairage change, à dix images par seconde au plus en vue du joueur. Aucune lampe de pièce n'éclaire directement une couche de la taille du pont ;
- coque générée autour des pièces (enveloppe à marge fixe) ;
- nez vitré devant la pièce dont le genre en a un dans `client/data/bord.json` : posé sur sa cloison tournée à l'opposé du milieu du vaisseau, cloison ouverte sur toute la largeur du nez, segments vitrés et seuil repris du prototype, compris dans la coque (modifiée par `docs/decisions/2026-12-05-immersion-a-bord.md`, IM2) ;
- mobilier et apparence de chaque genre de pièce lus dans `client/data/bord.json` (réglage d'affichage, non valeur du monde) ; un genre absent du fichier reçoit un sol neutre sans mobilier ;
- caméra qui suit le personnage, zoom à la molette, cloisons et mobilier qui bloquent ;
- portes qui s'ouvrent à l'approche.

Le personnage marche librement dans sa pièce ; cette position n'est qu'affichage, le monde ne connaît que la pièce. Quand il passe une porte vers une autre pièce, le client lance `move` vers cette pièce. Refus du serveur : le personnage revient dans la pièce quittée, et le motif traduit s'affiche une ligne. Au premier message, le personnage est placé au centre de sa pièce ; ensuite, un `me.room` différent de la pièce affichée le replace au centre de celle-ci.

Chaque membre de `crew` est dessiné au centre de sa pièce, décalé pour ne pas se superposer ; en marche, à la porte de sa destination.

**Interaction contextuelle (précision de Claude, 2026-12-06, affichage seul).** Une seule fonction choisit l'objet interactif le plus proche parmi ceux que l'état d'accès autorise (poste, caisson, écoutille de soute, sortie de vaisseau, quai). Sa décision alimente à la fois la ligne d'invite et la touche E : l'objet annoncé est celui qui réagit, jamais un autre. Aucun objet de station n'est proposé hors de l'état `docked`. La touche F reste réservée aux ordres à un équipier proche (3.7 de `marche-de-l-equipage.md`) et ne peut donc pas être prise par un objet.

Tout meuble du plan qui porte un `interaction_id` est proposé : le client émet cet identifiant et le `screen` qu'il ouvre, et associe lui-même l'écran (`pilot`, `cargo`, `mfd`). Un `mfd` nomme en outre sa `page` (NAV, PROP, DATA, COMM) et s'ouvre seul, en lecture seule, sans pare-brise ni vue pilote : c'est l'écran d'un poste spécialisé (3.5). Un meuble peut aussi porter `action: "sit"` au lieu d'un écran : E y assoit le personnage, E de nouveau le relève, et marcher le relève. Un `interaction_id` connu du catalogue a son libellé propre (`client.interaction.<id>`) ; un autre reçoit un libellé générique. Le poste qu'un genre porte reste offert quand le plan ne le déclare pas. Le caisson suit la même voie pour ouvrir son écran ; il n'en diffère que par le geste de portage, qui ne change que l'affichage.

**Vie à bord (précision de Claude, 2026-12-06, affichage seul).** Un équipier dont l'activité est dessinée assise (`places.seated` de `client/data/bord.json` : repas, détente) est assis à sa place tant qu'il ne marche pas, et se lève pour aller ailleurs. Le personnage peut s'asseoir comme lui. Ces poses ne changent rien à ce que le monde sait : la pièce seule compte.

L'invite porte une ligne par touche : celle de E, puis celle de F quand un équipier est à portée (3.7 de `marche-de-l-equipage.md`). Un objet ne masque donc plus l'ordre, ni l'ordre l'objet. Le menu d'ordres ouvert remplace les deux.

Le repli d'affichage d'une pièce étroite (`display_fallback` de `client/data/bord.json`) ne touche jamais la pièce où se tient le personnage, ni comme source, ni comme destination. Ce qui est dessiné autour de lui est donc exactement l'équipage que le monde y met, et un ordre proposé par F correspond à une pièce que le monde acceptera.

### 3.5 Écrans de la passerelle

Le mobilier du genre de consultation du radar porte un poste (`console` dans `bord.json`). À moins d'un mètre du poste, E ouvre la vue pilote par-dessus la vue du bord (`vue-pilote.md`, 3.5) : pare-brise et deux MFD, radar compris. Échap ou E la referme. Le panneau radar reçoit les images du flux de suivi.

**Postes spécialisés (précision de Claude, 2026-12-06, affichage seul).** Un meuble du plan peut déclarer `screen: "mfd"` et une `page` (`nav`, `prop`, `data`, `comm`) : E y ouvre cette seule page MFD, en lecture seule, sans pare-brise ni vue pilote, par-dessus la vue du bord. Échap ou E la referme. Une page inconnue du client n'ouvre rien. Ces postes sont des réglages de `client/interieurs/` (voir les champs des meubles dans `amenagement-des-classes.md`, 3.1) : ni le noyau ni le serveur ne les connaissent.

## 4. Invariants

- **BV-I1.** Le client ne dessine que des pièces, portes et personnes reçues dans le dernier message `aboard`.
- **BV-I2.** La seule écriture dans le monde est `character.room.move`, à la traversée d'une porte.
- **BV-I3.** Aucun genre, aucune classe, aucune pièce littéraux dans les scripts du bord.
- **BV-I4.** Aucun identifiant d'entité de personne ou du vaisseau occupé dans `aboard`. Les contacts n'exposent ni l'identifiant de l'agresseur ni celui du joueur cible.

## 5. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| BV-T01 | 3.1, 3.2, BV-I4 | Sur le monde de départ, une session reçoit à chaque tick un `aboard` conforme à son schéma, avec sa pièce et chaque autre membre de l'équipage dans la sienne, sans identifiant. | exemple |
| BV-T02 | 3.1 | Un personnage hors de tout vaisseau reçoit `state: ashore`. | négatif |
| BV-T03 | 3.3 | `client move` vers une pièce voisine écrit un résultat accepté ; vers la pièce où il se tient, le refus `presence.same_room`. | exemple |
| BV-T04 | 3.3, SP | `client follow` écrit les lignes `radar`, `aboard` et `pilot` à chaque tick ; quand le personnage est à bord, il reçoit aussi `systems` ; `sky` est reçu une fois, et rien d'autre. | exemple |
| BV-T05 | 3.4, BV-I1 | Pour le plan d'une classe du catalogue, la vue dessine une salle par pièce, une porte par porte, et l'équipage dans ses pièces. | exemple |
| BV-T06 | 3.4, BV-I2 | Faire passer le personnage par une porte lance un seul `move` vers la pièce d'arrivée ; un refus le ramène dans la pièce que le serveur lui donne (la pièce quittée), sauf `presence.same_room` (le serveur l'y tient déjà : rien à défaire) et un refus qui ne répond à aucun déplacement en cours (périmé : rien à défaire). Une vue du serveur qui répète l'ancienne pièce ne ramène jamais le personnage : le déplacement est redemandé et la réponse tranche ; seul un changement de pièce décidé par le serveur le place ailleurs. | exemple |
| BV-T07 | 3.4 | Le personnage ne traverse ni cloison ni mobilier bloquant. | propriété |
| BV-T08 | 3.5 | Près du poste, E ouvre la vue pilote (`vue-pilote.md`, VP-T07) ; loin du poste, E n'ouvre rien ; Échap la referme. | exemple |
| BV-T09 | BV-I3, A12 | Les scripts du bord ne contiennent aucun genre ni classe du catalogue ; chaque texte affiché vient de `client/locale/fr.po`. | propriété |
| BV-T10 | 3.4 | Après la connexion, la vue du bord est affichée, sans liste de vues. | exemple |
| BV-T11 | 3.4 | La pièce dont le genre a un nez le reçoit du côté opposé au milieu du vaisseau, hors de toute pièce et dans la coque ; sa cloison est ouverte devant le nez. | exemple |
| BV-T12 | 3.4, 3.5 | Un poste `mfd` du plan ouvre sa seule page, en lecture seule ; une page inconnue n'ouvre rien ; une place `sit` assoit puis relève le personnage, sans requête au monde. | exemple |
| BV-T13 | 3.4 | Avec un port de plusieurs dizaines de lampes, aucune n'éclaire les couches du pont ; la carte de lumière est refaite quand une porte bouge, et pas quand rien ne change. | exemple |

## 6. Cas limites

- Plan sans pièce du genre de consultation : aucun poste ; les écrans ne s'ouvrent pas.
- Deux portes entre les mêmes pièces : chacune est dessinée et franchissable.
- Message `aboard` d'un autre vaisseau (changement de bord) : la vue est reconstruite.

## 7. Choix techniques (tranchés par Claude, signalés)

- Préfixe BV (bord du vaisseau).
- Message poussé à chaque tick, comme le radar, plutôt qu'une vue demandée : l'équipage bouge sans que le joueur demande rien.
- Le code du prototype est repris dans `client/deck/` et adapté ; `tools/deck` reste la maquette de référence, inchangée.
- Ordre de JF du 2026-12-04, relayé par la session voisine : la vue 2D à sprites (`client/panels/vessel_plan.gd`, `client/assets/deck/`) est supprimée et `specs/noyau/interieur-du-vaisseau.md` retirée ; la liste des vues et le mode `-- --examples` du client disparaissent ; la fiche du vaisseau ne garde que son texte.
- Le nom de chaque membre d'équipage est écrit au-dessus de lui, droit quel que soit son cap.
- BV-T03 tourne sur le monde de départ avec une horloge placée après le premier tick : le tick du chargement est fermé, et une soumission y est refusée (`log.write_refused`). Avec le vrai serveur, ce cas ne se présente que si le joueur bouge pendant le premier tick après le démarrage.

## 8. Questions ouvertes

Aucune.

## 9. Sources

Composant d'affichage ; la règle de perception (3.2) est une décision de conception de JF.
