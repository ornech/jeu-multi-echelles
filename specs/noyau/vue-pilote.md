# Composant : vue pilote du client, pare-brise 3D et MFD (première brique)

- Statut : proposée par Claude le 2026-12-04, à valider par JF
- Date : 2026-12-04
- Porte visée : travaux du client sous dérogation (`docs/decisions/2026-11-26-client-godot.md`, C3)
- Origine : demande de JF du 2026-12-04 (« récupérer les MFD et la vue 3D du prototype ») ; réponses de JF du même jour aux questions fermées : la touche E au poste ouvre la vue pilote, qui remplace les onglets ; pare-brise en vraie scène 3D ; première brique limitée au pare-brise, à la page NAV et au radar en page de MFD
- Décisions servies : `docs/decisions/2026-12-02-prototype-visuel-godot.md` (acceptée : `tools/deck` est la référence visuelle) ; `docs/decisions/2026-12-04-radar-mfd.md` (RM3 : la vue rapprochée 3D vient ensuite ; cette brique en pose la scène)
- Modifie : `specs/noyau/bord-du-vaisseau.md`, section 3.5 et BV-T08 (E au poste ouvre la vue pilote, non plus des onglets)
- Suppose : `specs/noyau/radar-de-bord.md`, `specs/noyau/radar-mfd.md`, `specs/noyau/bord-du-vaisseau.md`, `specs/noyau/vol-et-carburant.md`, `specs/noyau/positions-orbitales.md`
- Source des règles : aucune règle de jeu ; une valeur du monde ajoutée (rayon des astres, 3.1), RÉEL

## 1. Objet

Assis au poste de la passerelle, le joueur voit ce que montrait le prototype `tools/deck/cockpit` : en haut, le pare-brise ; en dessous, trois MFD. Le prototype calculait lui-même le vol à partir des fichiers de la carte et avançait son propre temps. Ici, tout ce qui est montré vient du serveur, au rythme du monde.

Exemple : le personnage du compte de test est sur la passerelle d'un vaisseau en attente près de Kourou. Il s'approche du poste et appuie sur E. Par le pare-brise, il voit la Terre et, plus loin, la Lune, sur un ciel étoilé. Le MFD de gauche montre la page NAV : ni destination ni vol. Le MFD du centre montre le radar. Vers 5 minutes réelles, le cargo du ravitaillement quitte Kourou : il apparaît sur le radar et s'en éloigne. Échap ou E rend la vue du bord.

Hors périmètre, pour les briques suivantes :

- les pages PROP et DATA du prototype, et la lampe d'alarme ;
- les vaisseaux dessinés en modèles 3D dans le pare-brise (RM3) ;
- les textures des astres ;
- le Soleil, que le noyau ne place pas encore (3.2) ;
- toute commande depuis le poste.

Les commandes de temps du prototype (vitesses, saut) disparaissent : le temps du monde appartient au serveur.

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| vue pilote du prototype, ouverte par E au poste, sans onglets | réponses de JF du 2026-12-04 ; `2026-12-02-prototype-visuel-godot.md` |
| pare-brise en scène 3D, prête pour les modèles de vaisseaux | réponse de JF du 2026-12-04 ; RM3 |
| le client n'affiche que ce que le serveur envoie (A15) ; aucune chaîne en dur (A12) | `docs/decisions/2026-11-20-frontiere-client.md` |
| aucun nom d'astre, de classe ni de genre dans le code ou les tests | consigne de JF (paramètres corrigeables) |

## 3. Comportement

### 3.1 Donnée ajoutée : rayon des astres

Le catalogue `data/catalogue/corps.json` reçoit, pour chaque astre, la colonne `rayon_moyen` en mètres : rayon moyen, RÉEL, source `naifgenerickernels` (déjà citée par la table). Le fait de définition des astres la porte ; le noyau la garde sans s'en servir pour aucune règle.

### 3.2 Image du pilote (noyau)

`Kernel::pilot_view(character, time_ms)` rend, sans rien écrire :

- `Unavailable` si le personnage ne se tient pas dans une pièce du genre de consultation : même condition que le radar (`radar-de-bord.md`, 3.2) ;
- sinon `On`, avec les éléments suivants :
  - `frame` : la clé de désignation de l'astre central autour duquel se trouve le vaisseau ;
  - `velocity_mm_s` : la vitesse du vaisseau dans le plan commun, nulle hors d'un vol ;
  - `bodies` : l'astre central et chacun de ses satellites, avec sa clé de désignation, sa position relative `dx_m`, `dy_m` (astre moins vaisseau, en mètres entiers) et son rayon moyen ;
  - `flight` : en vol seulement, le nom de l'établissement de départ et celui d'arrivée, puis `departure_ms`, `switch_at_ms`, `arrival_ms`, `runs_dry`, et la position relative du point d'arrivée.

Un vaisseau amarré ou en attente reçoit aussi `On`, avec un `flight` absent. Seuls les astres du même astre central sont donnés : le noyau ne situe pas les astres centraux les uns par rapport aux autres. Les positions sont prises à `time_ms`, comme celles du radar.

Aucun identifiant d'entité n'est donné. Les noms d'établissement sont des données du monde, transmises comme les immatriculations du radar.

### 3.3 Envoi par le serveur

À chaque tick atteint, à côté des messages `radar` et `aboard`, chaque session authentifiée reçoit :

```json
{"type": "pilot", "tick": 812, "state": "on", "time_ms": 48720000,
 "frame": "body.earth", "velocity_mm_s": [0, 0],
 "bodies": [{"body": "body.earth", "dx_m": 0, "dy_m": 0, "radius_m": 6371000},
            {"body": "body.moon", "dx_m": -312000000, "dy_m": 221000000, "radius_m": 1737400}]}
```

En vol, le message porte en plus `"flight": {"from": "…", "to": "…", "departure_ms": …, "switch_at_ms": …, "arrival_ms": …, "runs_dry": false, "arrival_dx_m": …, "arrival_dy_m": …}`. Schéma : `pilot.schema.json`, à ajouter dans `schemas/protocol/`. L'agent `client follow` écrit aussi ces lignes.

### 3.4 Vue pilote (Godot)

À moins d'un mètre du poste, E ouvre la vue pilote par-dessus la vue du bord. Échap ou E la referme. Disposition reprise du prototype : pare-brise en haut, trois MFD en dessous, chacun avec six touches de chaque côté et ses touches de page.

**Pare-brise.** Une scène 3D de Godot est vue par une caméra placée au vaisseau, dans le plan commun, le haut de l'image étant la normale du plan. Elle contient :

- un ciel étoilé, dessin de fond sans valeur du monde ;
- une sphère pour chaque astre de `bodies`, de couleur réglée par `client/data/pilote.json`. Un astre absent du fichier reçoit une couleur neutre.

L'échelle de la scène est réduite : chaque astre est placé dans sa direction, à une distance bornée, et son rayon est réduit dans la même proportion. Sa taille apparente est donc exacte.

Direction de la caméra :

- en vol, vers le point d'arrivée ;
- sinon, vers l'astre central.

Si le vaisseau est à moins de 1,12 rayon du centre d'un astre, la caméra est reculée à 1,12 rayon, du côté opposé à sa direction de visée. Le cas est courant au départ : la genèse place les établissements au centre de leur astre (`2026-12-03-positions-de-la-genese.md`). Ce recul est un réglage d'affichage provisoire, à retirer quand les établissements auront leur position en latitude et longitude.

**MFD.** Trois écrans, dont les pages se choisissent par les touches de page :

- **NAV** (MFD de gauche par défaut), reprise de la page NAV du prototype dans ce qu'elle peut tirer du message :
  - une carte, nord en haut, avec le vaisseau, les astres de `bodies` et, en vol, le trait jusqu'au point d'arrivée ;
  - en vol : le départ et l'arrivée, la distance qui reste, la vitesse, l'heure de bascule de la poussée et l'heure d'arrivée, avec la mention « à sec » si `runs_dry` ;
  - hors d'un vol : la mention « aucun vol ».
- **RADAR** (MFD du centre par défaut) : le panneau de `radar-mfd.md`, dessiné dans l'écran du MFD, avec ses échelles sur les touches latérales.
- **FICHE**, **JOURNAL**, **POSITION** (MFD de droite, une page chacun) : les panneaux existants, dans l'écran du MFD, en attendant la page DATA du prototype.

Les réglages d'affichage (couleurs, distance bornée, pages par défaut) sont dans `client/data/pilote.json` : ce sont des réglages du client, pas des valeurs du monde. Chaque texte affiché vient de `client/locale/fr.po`.

## 4. Invariants

- **VP-I1.** Le pare-brise ne montre que les astres du dernier message `pilot` ; aucun astre n'est connu du client d'avance.
- **VP-I2.** La taille apparente d'un astre est celle que donnent sa distance et son rayon reçus, à un pour cent près.
- **VP-I3.** La vue pilote n'écrit rien dans le monde et n'envoie aucune requête.
- **VP-I4.** Aucun astre, aucune classe, aucun genre ni aucun établissement n'est écrit en littéral dans les scripts ni dans le code.
- **VP-I5.** Aucun identifiant d'entité n'est transmis dans `pilot`.

## 5. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| VP-T01 | 3.1 | Chaque astre du catalogue a un rayon moyen positif, avec son statut et sa source ; le fait de définition le porte. | propriété |
| VP-T02 | 3.2, VP-I5 | Sur un monde de test, un personnage sur la passerelle d'un vaisseau en vol reçoit `On` avec son astre central, chaque satellite à sa position relative et le vol jusqu'au point d'arrivée, sans identifiant d'entité. | exemple |
| VP-T03 | 3.2 | Le même personnage dans une autre pièce reçoit `Unavailable` ; à bord d'un vaisseau amarré ou en attente, il reçoit `On` sans `flight`. | négatif |
| VP-T04 | 3.3 | Sur le monde de départ, une session reçoit à chaque tick un `pilot` conforme à son schéma ; `client follow` écrit des lignes `radar`, `aboard` et `pilot`, et rien d'autre. | exemple |
| VP-T05 | 3.4 | Près du poste, E ouvre la vue pilote avec trois MFD aux pages NAV, RADAR et FICHE ; loin du poste, E n'ouvre rien ; Échap la referme. | exemple |
| VP-T06 | 3.4, VP-I1, VP-I2 | Pour un message donné, le pare-brise contient une sphère par astre reçu, et la taille apparente de chacune égale celle du message à un pour cent près. | propriété |
| VP-T07 | 3.4 | Un vaisseau au centre de son astre central voit l'astre devant lui, la caméra étant hors de la sphère. | exemple |
| VP-T08 | 3.4 | La page NAV affiche les heures et la distance du vol reçu ; hors d'un vol, la mention « aucun vol ». | exemple |
| VP-T09 | VP-I4, A12 | Les scripts de la vue pilote ne contiennent aucun astre, classe ni genre du catalogue ; chaque texte affiché vient de `client/locale/fr.po`. | propriété |

## 6. Cas limites

- Vaisseau hors de tout astre central connu (cas impossible au départ) : `bodies` vide, ciel seul.
- Message `pilot` en `unavailable` pendant que la vue est ouverte (le personnage a été déplacé) : la vue pilote se referme.
- L'agent de suivi s'arrête : les MFD et le pare-brise gardent la dernière image et affichent `client.feed_ended`, comme le radar.

## 7. Choix techniques (tranchés par Claude, signalés)

- **Préfixe et message.** Préfixe VP (vue pilote). Le message `pilot` est poussé à chaque tick, comme le radar.
- **Scène réduite.** Distance bornée et rayon réduit dans la même proportion. Les flottants de Godot ne tiennent pas les distances de la Terre à la Lune au mètre près, et la taille apparente reste exacte.
- **Direction de visée.** En vol, la visée va vers le point d'arrivée, et non dans l'axe de la poussée. Sinon, le pilote verrait l'arrière pendant la décélération. C'est un réglage d'affichage, à revoir quand l'orientation du vaisseau sera modélisée.
- **Pages en attente de DATA.** FICHE, JOURNAL et POSITION reprennent les panneaux existants sur le MFD de droite, pour qu'aucune vue ne disparaisse en attendant la page DATA.
- **Reprise du code.** Le code du prototype (`mfd_unit.gd`, `mfd_screen.gd`, `nav_page.gd`, disposition de `cockpit.gd`) est repris dans `client/` et adapté. `tools/deck` reste inchangé.

## 8. Questions ouvertes

Aucune.

## 9. Sources

Rayon moyen des astres : `naifgenerickernels` (déjà dans `docs/sources.bib`). Le reste est affichage.
