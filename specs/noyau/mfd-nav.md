# Composant du noyau : page NAV, suivi de navigation

- Statut : validée par JF le 2026-12-17 (choix des quatre éléments ; détail délégué)
- Date : 2026-12-17
- Code : client : `client/pilot/mfd/nav_page.gd`, `client/pilot/mfd/flight.gd` ; noyau : `crates/kernel/src/pilot.rs`, `crates/kernel/src/flight.rs` ; protocole : `crates/protocol/src/message.rs`
- Suppose : `specs/noyau/mfd-pilote.md` (3.3, carte et chiffres de NAV), `specs/noyau/saut-et-emergence.md`, `specs/noyau/trajectoire-a-bascule-libre.md`
- Source des règles : réponses de JF du 2026-12-17 (« les pages NAV et PROG n'indiquent rien de pertinent »), quatre éléments choisis parmi les propositions

## 1. Objet

La page NAV montrait les mêmes chiffres dans toutes les situations : à quai, des vitesses nulles et une altitude « sous le sol » ; en saut, « aucun vol ». Elle doit dire au pilote, dans chaque situation, ce qui compte pour la suite du trajet :

1. en vol, un **indicateur de route** ;
2. en vol et en saut, le **prochain point** du trajet ;
3. en saut, la progression du **transit** ;
4. à quai ou en attente, la **situation à quai**.

La carte (SYST, TRAJ, APPR), ses touches et les sous-pages de la section 3.3 de `mfd-pilote.md` restent en vol. Tout est calculé par le client à partir du message pilote ; rien n'a de conséquence sur le monde.

## 2. Périmètre

Inclus : les quatre éléments, et deux champs ajoutés à la projection pilote (3.5). Exclus : les points de route choisis par le joueur (spécification du noyau à venir), la page PROG, la zone de contrôle réelle de chaque lieu.

## 3. Règles

### 3.1 Indicateur de route (en vol)

Il remplace le bloc DESTINATION à droite de la carte. Le vaisseau est au centre, nord en haut. Un trait part vers la destination du vol : vers la fin de la trajectoire affichée pour un départ ou une approche (section 3.6), vers le point d'arrivée pour un autre dégagement, et sinon vers l'astre de destination quand il est dans le repère. Une flèche donne la vitesse relative à la destination. Sous le dessin :

- distance et vitesse de rapprochement ;
- **écart de route** : l'angle signé entre la ligne de visée et la vitesse relative, à gauche ou à droite ;
- **correction** : l'angle opposé, soit le cap à prendre pour annuler l'écart ;
- passage sans correction : la distance à laquelle le vaisseau passerait de la destination en ligne droite (distance × sinus de l'écart, tant que l'écart est inférieur à 90°). Au-delà de 90°, le vaisseau s'éloigne ; c'est indiqué.

Sous 100 m, la ligne de visée n'a plus de sens : l'écart et la correction affichent « — ».

### 3.2 Prochain point (en vol et en saut)

Une ligne sous la carte. Elle donne le nom du prochain événement, la distance qui reste jusqu'à lui, le temps qui reste et la vitesse visée en ce point :

| Situation | Prochain point | Vitesse visée |
| --- | --- | --- |
| dégagement en cours | fin du dégagement | 0 relative au départ |
| vol, pendant un virage d'approche | fin du virage | vitesse à la fin du virage |
| vol, avant la bascule | inversion | vitesse à la bascule |
| vol, après la bascule | arrivée | vitesse d'arrivée |
| saut | émergence | vitesse d'entrée conservée (règle 2 du saut) |
| vol terminé, à sec | aucun : « dérive » | — |

En saut, la position n'est pas définie : la distance affiche « — ».

### 3.3 Transit en saut

Pendant un saut, la carte n'a plus de sens, puisque la position n'est pas définie. Le cadre de la carte montre alors :

- la destination du saut ;
- une barre de progression, avec le pourcentage écoulé entre le début et l'émergence ;
- le temps qui reste jusqu'à l'émergence et son heure ;
- la **zone d'émergence** : « limite de la zone de contrôle de <destination> » ;
- un rappel : à l'émergence, appeler le contrôle.

### 3.4 Situation à quai (à quai ou en attente, sans vol ni saut)

Le bloc VAISSEAU, fait de vitesses nulles et d'une altitude « sous le sol », est remplacé par :

- la station du quai ;
- l'astre de la station, d'après la liste des docks du ciel ;
- le contrôle de trafic : « <station> Control », l'indicatif à appeler ;
- la distance de dégagement choisie sur PLAN (touche DIST), et son minimum ;
- la réserve de saut : la distance en ua, puis le pourcentage de la capacité.

Simplification provisoire (`@simplification`) : toute station dotée d'un dock est réputée contrôlée. Elle sera remplacée par l'attribut de contrôle du lieu quand la zone de contrôle sera dans les données (règle 7 du saut).

Le titre de la page devient « À QUAI : <station> » au lieu de « aucun vol ». Sans quai, le titre reste « aucun vol ».

### 3.5 Projection pilote

Deux champs s'ajoutent. Ils sont facultatifs dans le message (valeur par défaut à la lecture) :

- `flight.clearance` (booléen) : le vol est un dégagement avant un saut. Sa destination nommée est alors la station du saut, et son point d'arrivée le point de dérive ;
- `vessel.jump.to` (nom du lieu) : la destination du saut en cours ;
- `vessel.destination` (nom, distance du saut, et obstacle sur la ligne s'il y en a un) : la destination de l'ordinateur de bord, hors d'un saut (`saut-et-emergence.md`, règles 1 bis et 1 quater). Le HUD la montre avec sa distance même sans vol.

Les deux sont déduits de l'état du moteur (cours du vaisseau). Ce sont des croyances du personnage, puisqu'il a lui-même donné l'ordre (A15).

### 3.6 Trajectoire de départ et d'approche

Pour l'affichage seul, au pare-brise comme sur NAV, le client remplace la droite du noyau, qui traverse l'astre, par une trajectoire continue en position, en vitesse et en orientation. Elle vaut pour les approches et les trajets entre deux lieux du même astre. Un départ, lui, suit la trajectoire du noyau, qui ne traverse jamais l'astre quitté, et la dérive qui la suit aussi.

- **Chemin** : le plus court. En ligne droite tant que l'astre ne gêne pas ; sinon le long d'une orbite basse, dans le sens le plus court ; montée depuis une base ou descente vers elle sur un arc de 40° (`landing_arc_deg`), en pente douce.
- **Vitesse** : un départ pousse, freine, puis dérive jusqu'au saut, là où le noyau place le vaisseau ; une approche ralentit du début à la fin ; un trajet autour du même astre accélère jusqu'à mi-parcours, puis ralentit. L'arrivée se fait toujours à vitesse nulle.

- **Reprise depuis une dérive** : un vol repris près de l'astre suit ce même chemin dès que la trajectoire du noyau traverse l'astre, courbe d'approche comprise. Il part au plus bas de l'orbite basse. Un vaisseau à la dérive, ou au départ d'une base, que le noyau place sous cette orbite est montré élevé jusqu'à elle, sans autre écart avec le noyau. Un nouvel ordre ou RESET NAV ne déplace donc pas le vaisseau.

La durée reste celle du noyau. La carte dessine cette trajectoire et s'ouvre sur TRAJ ; les touches choisissent ensuite la vue. Réglages : `route` dans `client/data/pilote.json`.

## 4. Intentions et faits

Aucun.

## 5. Tests

- NV-1 (client) : à quai, NAV titre « À QUAI » et montre la station, son astre, « <station> Control », la distance de dégagement et la réserve ; ni « sous le sol » ni bloc VAISSEAU.
- NV-2 (client) : en vol avant la bascule, le prochain point est l'inversion, avec un temps restant égal à la bascule moins l'heure ; après la bascule, c'est l'arrivée.
- NV-3 (client) : un dégagement a pour prochain point la fin du dégagement, et l'indicateur vise le point d'arrivée.
- NV-4 (client) : une vitesse relative déviée de 10° vers la gauche de la visée affiche un écart de 10° à gauche et une correction de 10° à droite.
- NV-5 (client) : en saut, à mi-chemin entre le début et l'émergence, la page affiche 50 %, la destination du saut et la zone d'émergence ; aucune carte n'est dessinée.
- NV-6 (noyau) : la projection pilote porte `jump.to` pendant un saut et `flight.clearance` pendant un dégagement ; un vol ordinaire porte `clearance` à faux.
