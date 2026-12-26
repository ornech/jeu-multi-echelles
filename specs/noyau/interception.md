# Interception d'un vaisseau par des pirates

Statut : proposée par Claude le 2026-12-23, d'après les réponses de JF du même jour (« pillé et endommagé », le conflit avant les améliorations). Décision : `docs/decisions/2026-12-23-conflit-spatial-et-petit-vaisseau.md`.

## 1. Objet
Donner un risque aux trajets. Un vaisseau peut être attaqué, chargé ou non ; l'équipage fuit, se rend ou se bat. Le noyau décide de l'attaque et de ses conséquences ; le client joue le combat et envoie seulement son issue (`docs/decisions/2026-12-17-roles-client-et-moteur.md`).

## 2. Quand un vaisseau est attaqué
- **Moments** : après le départ, pendant l'éloignement ou au début d'un vol ordinaire ; après l'émergence, pendant l'approche. Le trajet du vaisseau n'est pas modifié.
- **Cible** : un vaisseau qui porte un personnage joué présent (session ouverte), condition vérifiée au début de la fenêtre et de nouveau au moment de l'attaque. La soute ne compte pas (choix de JF du 2026-12-24) : les pirates qui la trouvent vide n'emportent rien, il reste les dégâts.
- **Tirage** : hasard à compteur, une seule fois par fenêtre. L'agresseur est un vaisseau existant d'une bande pirate, d'une classe autorisée. Après une attaque, un répit protège le vaisseau.
- **Danger du lieu** : la probabilité dépend du lieu quitté ou rejoint. `dangers` est une liste ordonnée de conditions (zone, genre d'établissement, présence d'un État) ; la première qui convient donne `rencontres_pour_mille`. Un établissement qu'aucune ligne ne couvre fait échouer le chargement.
- **Bandes** : les bandes dont le siège est dans le lieu y attaquent en premier ; sans elles, toutes le peuvent. Une bande n'attaque pas ses propres vaisseaux, et un vaisseau dont le propriétaire a son siège dans le lieu n'y risque rien.
- **Proie** : `proies` ne laisse courir à certaines classes qu'une part du danger du lieu.
- **Équipements** : `detection` retire une part du danger du lieu, `evasion` une part de la durée de l'attaque, `armor` une part des dégâts reçus et du risque de blessure ; `cannon_power` ajoute une part aux dégâts infligés, `cannon_rate` une part à la cadence du canon (`docs/decisions/2026-12-24-ameliorations-de-vaisseau.md`, `docs/decisions/2026-12-25-canons-et-torpilles.md`).
- `@simplification` : la position réelle de l'agresseur n'est pas prise en compte. Remplacée par les déplacements des vaisseaux pirates et le choix de leurs proies.

- **Approche** : l'agresseur est détecté avant d'être à portée. L'attaque commence par un délai d'approche (`approche`), pendant lequel il ne tire pas ; la durée à tenir et le délai de réponse courent à partir de la fin de ce délai. L'équipage peut déjà répondre. La règle vaut aussi pour la marine, dont la sommation suit l'approche.

- **Fuite par le saut** (choix de JF du 2026-12-24) : tant que l'agresseur n'est pas à portée, un saut prêt est accepté et met fin à l'attaque, comme échappée. À portée, il est refusé (`interception.in_range`). Fuir ne rapporte rien et un contrat de chasse reste ouvert.

### Rejoindre des pirates
Choix de JF du 2026-12-24. Un joueur rejoint un vaisseau pirate vu au radar (`specs/noyau/rendez-vous.md`, 3.4 bis). La rencontre a lieu dès l'arrivée, à portée, sans approche ; la probabilité du lieu et le répit ne jouent pas.

- **Transpondeur coupé** : les pirates ne reconnaissent pas le vaisseau. Ils ne tirent qu'après `surprise` ticks ; l'équipage peut tirer aussitôt.
- **Transpondeur allumé** : ils l'ont vu venir. Ils fuient (`fuite_pour_mille`), ce qui ne rapporte rien, ou ouvrent le feu aussitôt.
- La même bande ne rapporte pas une deuxième prime avant la fin du répit.

## 3. Issues
| Issue | Comment | Conséquence |
|---|---|---|
| repoussée | l'agresseur est touché assez de fois | cargaison gardée |
| échappée | le vaisseau tient jusqu'à la fin de l'attaque | cargaison gardée |
| cédée | l'équipage se rend, ou personne ne répond dans le délai | cargaison perdue s'il y en a, le vol continue |
| perdue | le vaisseau ne peut plus se défendre | cargaison perdue s'il y en a, propulsion endommagée |

- Toute issue peut endommager la propulsion, la tourelle ou le radar. Une défaite endommage toujours la propulsion.
- Chaque personnage à bord peut donner l'issue ; la première réponse compte. Sans attaque en cours, elle est refusée.
- Une déconnexion pendant l'attaque revient à se rendre.
- `@simplification` : la cargaison volée sort du monde comme une perte. Remplacée par sa revente par les pirates.

### Prime
- Un agresseur repoussé ou détruit rapporte une prime d'un montant unique, partagée entre les joueurs à bord (`docs/decisions/2026-12-26-partage-des-gains-du-combat.md`).
- L'État qui contrôle le lieu quitté ou rejoint la paie sur son compte. Sans État, pas de prime.
- Un trésor insuffisant verse ce qu'il contient ; le joueur voit la somme due et la somme versée.

### Blessés
Chaque système endommagé peut blesser chaque personne à bord, par tirage. La blessure retire des points de vie comme un coup reçu, jamais le dernier.

### Réputation
- Des points cachés, partout et par client, suivent les livraisons, les défauts, les agresseurs repoussés et les cargaisons cédées. Une cargaison prise après une défaite n'en coûte pas.
- Au-dessus d'un certain paiement, un client réserve son contrat aux transporteurs qui ont assez de points : l'offre reste visible, marquée comme réservée, et le noyau refuse son acceptation (`delivery_reputation_insufficient`).
- Un contrat de chasse rempli rapporte des points auprès de l'État qui l'a émis (`chasse_remplie`), en plus de ceux de l'agresseur repoussé.
- Sous le premier palier, tout contrat reste ouvert.
- `@simplification` : tous les clients connaissent aussitôt les faits. Remplacée par le jugement des organisations d'après les faits qu'elles connaissent.

### Contrat de chasse
- Choix de JF du 2026-12-24. Un État demande qu'une bande signalée près d'un de ses lieux soit mise en fuite. Le contrat est un gabarit de quête (`specs/noyau/quete-du-colis-personnel.md`, QC-R1 bis), proposé aux guichets de police d'un lieu de cet État, qui nomment la bande, le lieu, la somme et le délai. Un lieu sans guichet de police le propose par une personne du hall. La police ne reçoit pas une personne avec qui elle a une affaire en cours. Le lieu visé est un autre lieu du même État, ou le lieu même s'il est seul.
- Pour le vaisseau du preneur, la bande attaque à coup sûr autour du lieu visé : après l'émergence, au départ, ou avant la fin d'un vol ordinaire, assez tôt pour que le vol continue après le combat (`vol_apres_la_chasse`) ; un vol plus court place la rencontre peu après le départ. Ni la probabilité du lieu, ni le répit, ni la taille du vaisseau ne jouent. La marine garde la priorité.
- Repousser cette bande à cet endroit remplit le contrat : l'État doit la somme promise, en plus de la prime. Fuir, se rendre ou perdre laisse le contrat ouvert jusqu'à son échéance.

## 3 bis. Marine et transpondeur
Choix de JF du 2026-12-24.

- **Qui poursuit** : la marine d'un État qui recherche un personnage joué à bord, autour des lieux de cet État. Un État sans marine ne poursuit pas dans l'espace. La soute ne compte pas ; la marine passe avant les pirates.
- **Transpondeur allumé** : nom et position connus, contrôle presque certain. **Coupé** : simple écho radar sans nom, contrôle plus rare. Seul celui qui commande le vaisseau, à la passerelle, le règle (`vessel.transponder.set`).
- **Docks** : une base d'un État ne donne pas de dock à un vaisseau muet, ni à un vaisseau que sa marine cherche ou contrôle. Il attend près de la base ; l'amarrage est redemandé dès que la cause disparaît.
- **Sommation** : la marine laisse un délai avant d'ouvrir le feu, sauf si le vaisseau la touche le premier. L'équipage ne tire pas de lui-même sur elle.
- **Reddition, défaite ou absence de réponse** : la caution est prélevée, le reste devient une dette envers l'État et l'avis est levé. La cargaison n'est pas touchée.
- **Marine repoussée ou distancée** : l'avis reste, sans prime ni majoration.
- La page COMM dit l'état du transpondeur, son effet, la cause d'un dock refusé et la façon de mettre fin à un avis.
- `@simplification` : la position des vaisseaux de la marine n'est pas prise en compte. Remplacée par leurs patrouilles réelles.

## 3 ter. Discrétion
Choix de JF du 2026-12-25 : l'équipage décide de ce qu'il montre. Tout couper divise le danger par quatre environ.

- **Signature** : ce que le vaisseau montre, en pour cent. Moteurs, transpondeur et radar en laissent chacun une part une fois coupés (`discretion`) ; un radar en panne compte comme coupé. Elle multiplie le danger des pirates.
- **Passages** : le danger d'un départ se partage entre plusieurs passages (`passages_au_depart`), une arrivée n'en a qu'un.
- **Moteurs** : coupés à la dérive, en orbite ou manette à zéro ; allumés pendant un dégagement. L'approche automatique après un saut les allume, sauf transpondeur et radar coupés.
- **Radar passif** (`vessel.radar.set`) : il ne voit que les vaisseaux au transpondeur allumé. Des pirates en approche, qui n'émettent rien, ne sont alors connus qu'une fois à portée.
- **Perdre des pirates en approche** : si tout est coupé quand ils arrivent à portée, ils perdent la trace une fois sur deux (`perte_de_trace_pour_mille`) (issue `lost`). Sinon le combat commence.
- **Vaisseau muet et marine** : un vaisseau muet trouvé près d'un lieu d'un État, sans personne de recherché à bord, est sommé de rallumer son transpondeur. Passé le délai (`delai_de_rallumage`), celui qui commande doit une amende (`amende_credits`) ; le reste devient une dette. Partir par un saut n'annule pas la sommation.

## 4. Ce que sait l'équipage
Le message `aboard` donne la signature, l'état du radar, la sommation et son échéance, puis l'amende. Il donne la classe et l'immatriculation de l'agresseur, le début de l'attaque, l'heure où il sera à portée et la fin de l'attaque, puis les systèmes en panne et l'heure de leur réparation. Après l'attaque, il donne aussi la prime, les blessés et la cargaison perdue, le temps d'une réparation. Le client les annonce une fois, avec un son discret pour chacun.

L'agresseur suit les niveaux d'alerte de proximité (`radar-mfd.md`, 3.5), avec le mot AGRESSEUR : « attention » pendant son approche, avec DIST et TIR (temps avant qu'il soit à portée), « danger » dès qu'il peut tirer, avec COQUE, ENNEMI et FUITE. La touche SE RENDRE (PAYER face à une marine) est sur la bande d'état des MFD. Son alarme s'entend dans tout le vaisseau, et radar en panne aussi. Après les trois appels du danger, l'éclairage passe au rouge dans le cockpit comme sur le pont, jusqu'à la fin du danger ; les écrans et les touches gardent leurs couleurs.

## 5. Systèmes endommagés
L'équipage répare seul, en un temps fixe. D'ici là : propulsion en panne, ni départ, ni dégagement, ni saut ; radar en panne, plus d'image ; tourelle en panne, plus de tir. Un vol déjà lancé va à son terme.

## 6. Poste du tireur
Côté client seulement ; le noyau ne reçoit que l'issue de l'attaque.

- La tourelle suit la souris à la vitesse de ses moteurs. L'azimut et le site sont relatifs au vaisseau : l'azimut se lit sur le pourtour du radar, le site sur l'échelle à sa droite.
- Les instruments sont dessinés sur la vue, sans panneau qui la masque.
- Le radar a plusieurs portées (touche R) ; il ne montre et ne propose que ce qui est à portée. À l'apparition d'un agresseur, il prend la plus petite portée qui le contient.
- Accrochage : le clic droit accroche la cible choisie, la plus proche du viseur à défaut. La tourelle la suit alors seule, à la vitesse de ses moteurs, et vise le point de rencontre pour un agresseur ; le tireur garde la détente. Un second clic droit la relâche. L'accrochage est perdu sans radar, sans tourelle ou sans cible. Son tir est moins précis qu'une visée manuelle parfaite.
- Les chances de toucher notre vaisseau croissent avec sa longueur, jusqu'à un plafond.
- La fin du vol est annoncée à l'écran, avec le lieu d'amarrage ; le temps restant se lit à la tourelle.
- Le radar propose l'agresseur, puis les vaisseaux qu'il détecte. La cible choisie donne sa distance, sa vitesse d'approche et le temps de vol du projectile. Contre l'agresseur, le viseur marque le point à viser.
- Un vaisseau sans tourelle ne riposte pas : il cède ou tient jusqu'à la fin. Plus il est court, moins il est touché.
- Le tir est libre hors attaque et reste sans effet sur les autres vaisseaux. Il est verrouillé à quai et impossible quand la tourelle est en panne.
- Le tireur voit la coque de son vaisseau sous lui, et les impacts reçus sur son pont. À quai, les radiateurs sont repliés et les moteurs éteints.
- Radar en panne : aucune cible, visée à l'œil.
- Les vaisseaux repérés sont les mêmes qu'au poste de pilotage : ceux à moins de 1 000 km, la cible, l'agresseur et les dangers, au-delà.
- **Torpille** (touche T) : seulement contre l'agresseur accroché, à portée. Elle le suit tant que l'accrochage tient, puis va tout droit. Un délai sépare deux tirs. Chaque torpille quitte le vaisseau pour de bon : l'intention `vessel.torpedo.launch` en retire une, refusée sans attaque ou sans torpille (`interception.no_torpedo`). L'équipage géré par le jeu n'en tire pas.

## 7. Valeurs
`data/monde-depart/pirates.json`, `data/monde-depart/marine.json`, `data/monde-depart/reputation.json`, le trésor des États dans `data/monde-depart/etats.toml` et `client/data/combat.json` (DÉCISION DE CONCEPTION, provisoire). Un tick vaut 2,5 s réelles.

## 8. Garanties
Tests `crates/server/tests/interception.rs`.

- IN-T01 : un vaisseau rencontre un pirate connu par sa classe et son immatriculation ; le même tirage donne le même pirate.
- IN-T02 : probabilité nulle ou joueur absent : aucune attaque.
- IN-T03 : attaque repoussée ou échappée : cargaison gardée, une seule attaque.
- IN-T04 : cargaison cédée, ou personne ne répond : cargaison perdue, vol poursuivi.
- IN-T05 : défaite : cargaison perdue, propulsion en panne puis réparée.
- IN-T06 : aucune réponse admise sans attaque.
- IN-T07 : une attaque restaurée depuis un instantané continue à l'identique.
- IN-T08 : la bande qui a son siège dans le lieu attaque avant les autres.
- IN-T09 : une bande épargne ses propres vaisseaux.
- IN-T10 : une arrivée dépend du lieu rejoint, pas du lieu quitté.
- IN-T11 : chaque établissement a son danger ; ceinture et relais sont plus dangereux que les capitales, la ceinture sans État plus que celle d'un État.
- IN-T12 : une classe déclarée dans `proies` ne court que sa part du danger ; celle du vaisseau de départ est inférieure à 100 %.
- IN-T13 : la prime passe du compte de l'État à celui du joueur ; une fuite ne rapporte rien.
- IN-T14 : un trésor ne verse pas plus qu'il ne contient ; sans État, pas de prime.
- IN-T15 : un système endommagé blesse sans tuer, toujours les mêmes personnes pour le même tirage.
- IN-T16 : les suites de l'attaque restent connues le temps d'une réparation, même après un redémarrage.
- IN-T17 : un agresseur repoussé ouvre des contrats réservés.
- IN-T18 : les équipements changent la rencontre : détection totale, aucune attaque ; esquive, attaque plus courte ; blindage total, aucun blessé.
- IN-T19 : la marine contrôle une personne recherchée même à soute vide ; la reddition prélève la caution, le reste devient une dette, la cargaison reste.
- IN-T20 : elle ignore les autres ; la repousser ne rapporte rien et l'avis reste.
- IN-T21 : un vaisseau muet n'est qu'un écho ; rallumer près du lieu le nomme à la marine.
- IN-T22 : un lieu sous un État laisse attendre un vaisseau muet, puis la personne recherchée jusqu'à la fin du contrôle.
- IN-T23 : un lieu sans État accueille un vaisseau muet.
- IN-T24 : chaque État a une marine et sa flotte ; un vaisseau muet est trouvé moins souvent.
- IN-T25 : une soute vide est attaquée ; se rendre n'y coûte rien.
- IN-T26 : le départ d'un vol ordinaire expose comme un éloignement.
- IN-T27 : la bande d'un contrat de chasse attaque son preneur au lieu visé ; la repousser paie la prime et la somme, lui échapper laisse le contrat ouvert.
- IN-T28 : sur un vol ordinaire, la rencontre a lieu avant l'arrivée, et le vol continue après elle.
- IN-T29 : seul un État propose une chasse, autour d'un de ses lieux.
- IN-T30 : ni les pirates ni la marine ne tirent avant la fin de l'approche ; la durée à tenir court ensuite.
- IN-T31 : une chasse remplie ouvre les contrats réservés de l'État qui l'a émise, pas ceux des autres clients.

- IN-T32 : un saut est accepté pendant l'approche et met fin à l'attaque ; à portée, il est refusé.
- IN-T33 : le radar nomme la bande des pirates ; rejoints transpondeur coupé, ils sont à portée et ne tirent qu'après la surprise ; pas de deuxième prime pendant le répit ; le vaisseau reste ensuite à la dérive.
- IN-T34 : rejoints transpondeur allumé, ils fuient ou tirent aussitôt.
- IN-T35 : une torpille se lance pendant une attaque seulement ; chaque tir en retire une, et sans torpille il est refusé (`crates/world/tests/shipyard.rs`).
- IN-T36 : moteurs, transpondeur et radar coupés divisent par quatre le danger d'un départ.
- IN-T37 : un radar passif ne montre que les transpondeurs allumés, jamais les pirates en approche.
- IN-T38 : tout coupé avant qu'ils soient à portée, les pirates perdent parfois la trace ; sinon ils attaquent.
- IN-T39 : une sommation obéie n'a pas de suite ; ignorée, elle coûte une amende, le reste en dette ; elle survit à un instantané.
- IN-T40 : l'approche qui suit un saut montre les moteurs, sauf transpondeur et radar coupés.

## 9. Hors périmètre
Attaque des établissements eux-mêmes, réparation par le joueur, combat entre joueurs.
