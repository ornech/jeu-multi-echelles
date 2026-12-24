# Composant : MFD de la vue pilote, repris du prototype

- Statut : proposition de mise à jour après validation de JF du 2026-12-07 ; séparation PLAN/PROG, DATA LINK et transpondeur à intégrer
- Modifiée par : `specs/noyau/ordre-de-depart.md` (2026-12-04 : bloc `vessel` enrichi de `berth` et `max_acceleration_mm_s2` ; page PLAN ajoutée après COMM) ; `specs/noyau/plan-visuel-du-vol.md` (2026-12-07 : timeline, trajectoire et état visuel du vol) ; validation JF du 2026-12-07 (séparation des pages et liaison de données)
- Date : 2026-12-04
- Porte visée : travaux du client sous dérogation (`docs/decisions/2026-11-26-client-godot.md`, C3)
- Origine : demande de JF du 2026-12-04 : « les MFD ne respectent pas ce que j'ai mis en place dans le prototype. Ces MFD se sont inspirés du dépôt Orbiter, certains ont été totalement réécrits. C'est ce que je veux, mais ce travail a déjà été fait. »
- Décisions servies : `docs/decisions/2026-12-02-prototype-visuel-godot.md` (acceptée : `tools/deck` est la référence visuelle)
- Modifie : `specs/noyau/vue-pilote.md` : 1 (PROP, DATA et la lampe d'alarme entrent dans le périmètre) ; 3.3 (image du pilote enrichie) ; 3.5, partie MFD (remplacée par la présente spécification) ; VP-T07 (pages initiales) ; VP-I3 reste vrai : la vue pilote n'envoie plus aucune requête
- Suppose : `specs/noyau/vue-pilote.md`, `specs/noyau/vol-et-carburant.md`, `specs/noyau/trajectoire-a-bascule-libre.md`, `specs/noyau/radar-mfd.md`
- Source des règles : aucune règle de jeu ni valeur du monde ajoutée. Les grandeurs affichées viennent du noyau ; le client n'en tire que des calculs d'affichage (équation de la fusée, retards de la lumière), avec deux constantes physiques, RÉEL : g₀ = 9,806 65 m/s² et c = 299 792 458 m/s.

## 1. Objet

Les MFD de la vue pilote reprennent ceux du prototype `tools/deck/mfd`, eux-mêmes dessinés d'après les MFD d'Orbiter (licence MIT). Même écran, mêmes couleurs et mêmes touches latérales. Les pages sont séparées entre préparation, progression, instruments et communications ; ici, tout vient du serveur.

Exemple : le personnage s'assoit au poste d'un cargo en vol vers Mars. Le MFD de gauche montre NAV : la carte du trajet, la destination en chiffres, les profils du vol, l'horaire. Celui du centre montre PROP : la jauge du réservoir, le débit, le cap de poussée, le budget de carburant. Celui de droite montre DATA : identité, caissons de la soute, équipements. Un clic sur RADAR, sous un écran, y affiche le radar.

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| MFD du prototype, pages et touches comprises | demande de JF du 2026-12-04 ; `2026-12-02-prototype-visuel-godot.md` |
| valeurs de PROP et DATA envoyées par le serveur | réponse de JF du 2026-12-04 |
| page RADAR ajoutée ; écrans ouverts sur NAV, PROP, DATA | réponse de JF du 2026-12-04 |
| le client n'affiche que ce que le serveur envoie (A15) ; aucune chaîne en dur (A12) | `docs/decisions/2026-11-20-frontiere-client.md` |

## 3. Comportement

### 3.1 Image du pilote enrichie

`PilotImage` (`vue-pilote.md`, 3.3) porte en plus, sans identifiant d'entité :

- `vessel` : le vaisseau du personnage :
  - `name` (nom propre), `class` (clé de libellé de la classe) ;
  - `fuel_kg` (carburant au temps demandé), `tank_capacity_kg`, `fuel_flow_g_s` (débit au plafond d'accélération), `max_acceleration_mm_s2` (plafond) ; aucune masse (`docs/decisions/2026-12-11-masse-sans-effet.md`) ;
  - `containers` : un élément par caisson, dans l'ordre des identifiants : `quantity_kg`, `capacity_kg` et, s'il est plein, `recipient`, le nom de l'établissement destinataire ;
  - `modules` : un élément par modèle de module à bord, `designation` (clé de libellé) et `count`.
- dans `flight`, en plus :
  - `from_body`, `to_body` : clés de libellé des astres où se trouvent le départ et l'arrivée ;
  - `end_ms` : fin du vol, l'arrivée ou la panne sèche ;
  - `departure_x_m`, `departure_y_m`, `departure_velocity_um_s`, `arrival_velocity_um_s` (en µm/s) ;
  - `thrust_nm_s2` : les deux accélérations, avant et après la bascule, en nm/s² ;
  - `departure_fuel_kg`, `end_fuel_kg` : carburant au départ, carburant restant à la fin du vol.

Ce sont les valeurs mêmes du noyau, à sa précision interne. Avec elles, le client retrace la trajectoire à bascule (`trajectoire-a-bascule-libre.md`) sans la recalculer : avant la bascule, depuis le départ ; après, à rebours depuis l'arrivée, comme le noyau. Arrondies au mm/s², les poussées feraient dériver le tracé de plusieurs kilomètres sur un vol de quelques heures.

Un vaisseau dont la classe ne déclare pas une propriété de la convention du vol n'a pas de bloc `vessel`.

### 3.2 Écran et touches

Repris de `tools/deck/mfd/mfd_screen.gd` et `mfd_unit.gd` :

- écran carré de 600 unités de dessin, mis à l'échelle ; fond noir ; police à chasse fixe ; couleurs d'Orbiter (vert, vert sombre, jaune, gris, rouge, ambre) ;
- au-dessus de la page, la **bande d'état** : alertes en paramètres et valeurs (`radar-mfd.md`, 3.5) ; celle du dernier MFD porte aussi les messages du jeu (radio, amarrage) ;
- en-tête : « PAGE : nom du vaisseau », et l'heure du monde affichée ;
- six touches de chaque côté, dont les libellés et voyants suivent la page ;
- touches LUM − et LUM + sur chaque page : luminosité de l'écran ;
- sous l'écran : les touches de page NAV, PROP, DATA, RADAR, COMM, puis AGRANDIR. AGRANDIR affiche le MFD en grand au centre, le reste assombri ; un second appui ou Échap le rend à sa place.

Les trois écrans s'ouvrent sur NAV, PROP et DATA ; la liste est dans `client/data/pilote.json`.

### 3.3 NAV

Reprise de `nav_page.gd` :

- **Carte**, nord en haut, en trois vues (touches SYST, TRAJ, APPR) :
  - SYST, tout le système de l'astre central ;
  - TRAJ, le trajet entier ;
  - APPR, centrée sur la destination.
- **Réglages de la carte** : ZOOM + et ZOOM − (agrandie, la carte suit le vaisseau) ; VECT pour les flèches de vitesse et de poussée ; ORB pour les orbites. La carte montre aussi les astres, le trajet parcouru et à venir, la bascule, le départ et le point d'arrivée, la ligne de visée vers la destination et une échelle.
- **DESTINATION** : distance, vitesse de rapprochement, vitesse relative, vitesse latérale, rotation de la ligne de visée, gisement.
- **VAISSEAU** : vitesse, cap de la vitesse, cap de la poussée, accélération, distance au centre de l'astre, altitude, x, y.
- **Profils** de la distance à la destination et de la vitesse relative sur tout le vol, avec la bascule et l'instant affiché.
- **HORAIRE** : départ, bascule, arrivée, temps restant.
- **LUMIÈRE** : retard de la lumière vers le départ, vers la destination, vers l'astre de référence de `pilote.json`, et aller-retour vers ce dernier.
- **VEILLE** : l'astre, autre que ceux du départ et de l'arrivée, dont le trajet passe le plus près ; distance actuelle, distance au plus près, heure du passage.

La destination est l'astre `to_body` ; sa position vient du ciel (`vue-pilote.md`, 3.4).

Hors d'un vol, la page affiche la carte SYST et la mention « aucun vol ».

### 3.4 PROP

Reprise de `prop_page.gd` et `propulsion.gd` :

- **Instruments** : la jauge du réservoir, avec le niveau prévu à l'arrivée ; le cadran de débit, en pourcentage du plafond d'accélération et en kg/s ; le cap de poussée, avec celui de l'autre phase, l'inversion des réacteurs à la bascule et la correction de cap qui l'accompagne (`2026-12-04-inversion-des-reacteurs.md`) ; le vaisseau ne se retourne pas.
- **Budget de carburant au départ** : barre en trois parts, dépensé, reste du vol, marge à l'arrivée ; puis la barre des deux phases de poussée.
- **MOTEUR** : nombre de moteurs, accélération, accélération maximale, part du plafond, débit, débit au plafond.
- **BILAN** : carburant, autonomie, reste du vol, marge, carburant à l'arrivée, nombre de trajets encore possibles.

Touches : ACC, pour l'unité de l'accélération (g ou m/s²) ; DÉB, pour l'unité du débit (% ou kg/s).

Calculs d'affichage, sans conséquence sur le monde, tous faits par le client avec ce que le serveur envoie déjà (le serveur n'ajoute rien) :

- part du plafond = accélération ÷ plafond ;
- débit = débit au plafond × part du plafond ;
- autonomie = carburant ÷ débit ;
- carburant brûlé d'un vol = carburant au départ − carburant à la fin ; reste du vol = brûlé × (temps restant ÷ durée) ;
- marge = carburant − reste du vol ; trajets encore possibles = marge ÷ brûlé.

Le carburant affiché est toujours celui du noyau.

### 3.5 PLAN et PROG

`PLAN` prépare un départ uniquement :

- recherche et sélection d'une destination parmi les stations détectées ;
- choix de l'accélération par les touches latérales ;
- estimation du trajet ;
- `EXEC` prépare l'ordre ; le départ effectif nécessite ensuite la commande des gaz ;
- aucune trajectoire, timeline ou journal de vol actif n'est affiché sur cette page.

`PROG` est en lecture seule pendant un vol :

- état et destination ;
- horaires de départ, bascule et arrivée ;
- temps restant ;
- carburant au départ, actuel, brûlé et prévu à l'arrivée ;
- séquence des étapes et journal de progression.

### 3.6 DATA LINK

Première version jouable (2026-12-24, `docs/decisions/2026-12-24-equipage-de-joueurs.md`) : `DATA` liste les vaisseaux de joueurs à portée, permet d'en rejoindre un à la dérive et de lui donner du carburant à couple. Le défi et le transpondeur ci-dessous restent à construire.

En vol, `DATA` montre aussi le ravitailleur disponible : heure d'arrivée, quantité et prix. La touche RAVIT. puis CONFIRMER l'appelle ; la page suit ensuite sa venue et le plein (`specs/noyau/service-de-depannage.md`, section 3.11).

`DATA` ne présente plus la fiche technique du vaisseau. Elle sert à la liaison de données :

- cibles limitées aux stations et vaisseaux détectés à portée ;
- demande de liaison vers une cible ;
- la cible génère le défi unique ;
- l'autorité fournit au joueur le code de réponse au défi ;
- saisie de ce code dans le scratchpad par le clavier réel ;
- envoi de la réponse et affichage des états `OFF`, `CONNECTING`, `CHALLENGE`, `AUTHENTICATED` ou `DENIED`.
- après un refus, l'état reste `DENIED` jusqu'à une nouvelle demande explicite de défi.

Le protocole de liaison, les faits produits et la validation serveur doivent être spécifiés avant leur implantation.

### 3.7 DATA — contenu historique

La fiche technique du vaisseau, les masses, la cargaison et les équipements ne font plus partie de DATA LINK. Ils restent disponibles dans les projections existantes jusqu'à la création d'une page STATUS dédiée.

### 3.8 RADAR et COMM

- **RADAR** : le panneau de `radar-mfd.md`, dans l'écran, sans boutons propres ; deux touches latérales le règlent (consigne de JF du 2026-12-04) :
  - **PORTÉE** : un appui passe de l'échelle automatique aux échelles fixes de `client/data/radar.json`, puis revient à l'automatique ; la touche affiche l'échelle en cours ;
  - **ÉTIQ.** : un appui ajoute un élément aux plots, dans l'ordre IMMAT (immatriculation), NOM (libellé de la classe, ex. « Polo »), VECTEUR (vecteur vitesse) ; après VECTEUR, un appui efface tout. Le radar s'ouvre sur IMMAT (réponses de JF du 2026-12-04). Les 20 étiquettes au plus restent sur les plus proches.
  - **VAISS ▲ / ▼** : choisit un vaisseau nommé, les dangers d'abord puis du plus proche au plus lointain, à toute échelle ; l'écran l'encadre et donne sa classe, son immatriculation, sa distance et, pour un pirate, sa bande ;
  - **JOINDRE** : ordonne de rejoindre ce vaisseau (`rendez-vous.md`, 3.4 bis) ; l'accord ou la raison du refus s'affiche sur la page (choix de JF du 2026-12-24).
- **COMM** : communications vocales et textuelles, plus gestion du transpondeur. Le code et l'état du transpondeur sont modifiables depuis COMM ; le serveur valide tout changement. Les états sont `OFF`, `STBY`, `ON` et `IDENT`.

### 3.9 Lampe d'alarme et symboles du pare-brise

Reprise de `tools/deck/cockpit/cockpit.gd` :

- **Lampe d'alarme** « ALARME », sur la planche de bord, entre les deux MFD. Elle s'allume aux niveaux 2 et 3 des alertes et quand le vol finit à sec (`runs_dry`) après `end_ms`. Un clic coupe le son ; la raison est écrite sur la bande d'état des MFD (`radar-mfd.md`, 3.5).
- **Symboles sur le pare-brise** :
  - le réticule au centre ;
  - un cadre d'angles sur chaque astre visible, avec son nom et sa distance ; plus marqué pour l'astre de destination ;
  - quand cet astre est hors du champ, une flèche sur le bord, avec son nom et l'angle à tourner.

### 3.10 Ce qui n'est pas repris

- **Pannes simulées des capteurs** : touches PANNE CAPT. et VRAIE VAL., hachures « DOUTEUX », valeurs figées « vu à ». Le monde n'a pas de capteurs.
- **Barre de la maquette** : vitesse du temps et saut de vol. Le temps du monde appartient au serveur.
- **Choix de la police** : la première police installée de la liste est retenue.
- **Pages FICHE, JOURNAL et POSITION** de la première brique. DATA remplace la fiche, NAV la position. Le journal de bord sera consulté par le robot personnel (réponse de JF du 2026-12-04).

## 4. Invariants

- **MP-I1.** Toute valeur du monde affichée vient du dernier message `pilot`, du ciel ou du radar ; le client n'invente aucune grandeur. Seule exception, provisoire et pour l'œil seul : le monde du noyau est un plan, donc le pare-brise montre chaque vaisseau à un écart propre autour de sa direction, tiré de son immatriculation (`contacts` de `client/data/pilote.json`), nul à l'approche. Radar, distances et noyau l'ignorent. Une vraie troisième dimension la remplacera.
- **MP-I2.** Aucun astre, aucune classe, aucun module, aucun établissement n'est écrit en littéral dans les scripts ; chaque texte vient de `client/locale/fr.po`.
- **MP-I3.** Aucun identifiant d'entité dans `pilot`.

## 5. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| MP-T01 | 3.1, MP-I3 | Sur un monde de test, un personnage au poste d'un vaisseau en vol reçoit le bloc `vessel` (carburant du noyau au temps demandé, débit et plafond d'accélération, caissons, modules) et, dans `flight`, les astres, les deux poussées, la fin, le carburant du départ et de l'arrivée, sans identifiant d'entité. | exemple |
| MP-T02 | 3.1 | La position retracée par le client à partir des deux poussées concorde avec celle du noyau à 10 m près, à plusieurs instants de vols de test. | propriété |
| MP-T03 | 3.1 | Sur le monde de départ, chaque `pilot` est conforme à son schéma. | exemple |
| MP-T04 | 3.2 | La vue pilote ouvre trois MFD aux pages NAV, PROP, DATA ; chaque écran offre les touches de page NAV, PROP, DATA, RADAR, COMM et AGRANDIR ; AGRANDIR agrandit l'écran, un second appui le rend. | exemple |
| MP-T05 | 3.3 | Pour un vol donné, NAV affiche distance, horaire et veille calculés depuis le message ; les touches SYST, TRAJ, APPR, VECT, ORB changent leur voyant. | exemple |
| MP-T06 | 3.4 | Pour un vol donné, PROP affiche le carburant reçu et ce que le client en dérive (part du plafond, débit, autonomie), sans lire aucune masse ; ACC et DÉB changent d'unité ; une page PROP s'ouvre sans erreur sur un vaisseau sans vol. | exemple |
| MP-T07 | 3.5 | PLAN ne dessine aucun suivi de vol actif ; PROG affiche l'état, les horaires, le carburant et la séquence d'un vol reçu. | exemple |
| MP-T08 | 3.9 | La lampe est éteinte sur un vol qui arrive ; allumée sur un vol à sec après sa fin. | exemple |
| MP-T09 | MP-I2 | Les scripts des MFD ne contiennent aucun astre, classe ni module du catalogue ; chaque texte affiché vient de `fr.po`. | propriété |
| MP-T10 | 3.8 | PORTÉE fait défiler toutes les échelles et revient à la première ; ÉTIQ. passe d'IMMAT à IMMAT et NOM, puis à IMMAT, NOM et VECTEUR, puis à rien ; chaque cran montre exactement ces éléments. | exemple |

## 6. Cas limites

- Vaisseau amarré ou en attente : NAV sans vol, PROP sans budget ni phases, moteurs coupés.
- Pas de bloc `vessel` : PROP et DATA affichent la mention « données du vaisseau indisponibles ».
- L'agent de suivi s'arrête : les MFD figent leur dernière image, avec `client.feed_ended`.

## 7. Choix techniques (tranchés par Claude, signalés)

- **Préfixe** MP (MFD du pilote).
- **Une seule voie** : PROP et DATA se nourrissent du message poussé à chaque tick. La vue pilote n'envoie aucune requête ; quelques centaines d'octets de plus par tick et par session.
- **Reprise du code** : les scripts du prototype sont copiés dans `client/pilot/mfd/` et adaptés ; `tools/deck` reste inchangé.

## 8. Questions ouvertes

- Le protocole DATA LINK et ses intentions/faits restent à spécifier.
- Les droits précis de modification du transpondeur restent à spécifier.

## 9. Sources

Constantes physiques g₀ et c : valeurs exactes par définition (SI). Aucune autre source.
