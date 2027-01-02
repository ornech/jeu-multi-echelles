# Composant du noyau : modes de pilotage AUTO et MANUEL, poussée en temps réel

- Statut : **validée par JF le 2026-12-17** (réponses en section 8), réalisée le 2026-12-25 (précisions en section 8 bis)
- Date : 2026-12-17
- Porte visée : aucune en propre ; dérogation de phase listée dans `docs/feuille-de-route.md` (« Portée des vaisseaux »)
- Origine : constat de JF, « la gestion de la poussée des réacteurs est dysfonctionnelle ; elle doit pouvoir être modifiée en temps réel », et son choix de deux modes de pilotage, AUTO et MANUEL (2026-12-17)
- Cadre : `docs/decisions/2026-12-17-portee-et-sauts.md` (section 6), `specs/noyau/trajectoire-a-bascule-libre.md`, `specs/noyau/vol-et-carburant.md`, `specs/noyau/programmation-et-depart-par-les-gaz.md`, `docs/decisions/2026-12-04-inversion-des-reacteurs.md`
- Source des règles : `aucune` ; statut DÉCISION DE CONCEPTION, provisoire

## 1. Objet

Aujourd'hui, la commande `thrust_setpoint` est acceptée puis mémorisée, mais elle n'agit pas : le vol suit le profil `constant_acceleration` calculé au départ. Le client, lui, perd les commandes rapprochées et remet le levier à zéro à chaque rafraîchissement.

Cette spécification fait de la poussée une entrée du vol, modifiable à tout instant, par **deux modes de pilotage** :

- **AUTO** : le vaisseau suit un plan calculé par le noyau (rendez-vous, bascule, arrivée à la vitesse du lieu visé). C'est le comportement actuel. Toute commande de poussée en vol fait **passer en MANUEL**.
- **MANUEL** : le pilote fixe la poussée ; le noyau intègre le mouvement. Le pilote freine lui-même, mais le noyau le **prévient par une alarme** avant le dernier instant où le freinage est encore possible (le « top de freinage »), et **reprend la main en AUTO** si le pilote n'a rien fait à ce top (réponse de JF, 2026-12-17).

Hors périmètre : orientation du vaisseau (le noyau ne la calcule pas, `2026-12-04-inversion-des-reacteurs.md`), pointes à 3 g, gravité, durée d'inversion des réacteurs, pilotage par l'équipage ou délégation (`2026-11-20-delegation-ordres.md`), interface graphique du levier (côté client, régime de `2026-12-17-regime-du-client-godot.md`).

## 2. Principes

1. **Une seule poussée, un seul fait.** Un changement de poussée est une intention du pilote, validée, qui produit un fait horodaté : `thrust_changed` (vaisseau, tick, mode, consigne). Le canal ne transporte jamais de coefficient.
2. **Le noyau calcule, le client affiche.** Le client envoie la consigne ; il ne reçoit que l'état résultant (position, vitesse, poussée appliquée, carburant).
3. **Poussée par morceaux.** Entre deux faits de poussée, l'accélération est constante : position et vitesse restent une formule fermée (comme `trajectoire-a-bascule-libre.md`, 3.3), recalculée au fait suivant. Pas d'intégration pas à pas.
4. **Consigne en entier.** La consigne est un entier de 0 à 10 000 (dix-millièmes de l'accélération maximale du vaisseau, valeur du catalogue déjà utilisée par `SETPOINT_MAX`). Aucun flottant pour ce qui se compte.
5. **Niveaux nommés = raccourcis.** Les crans du catalogue (`levels`) restent des consignes prédéfinies lues dans les données ; le noyau ne contient aucun nom de cran ni valeur de repli (le repli codé en dur pour `idle`, `cruise` et `full` est supprimé).

## 3. Mode AUTO

### 3.1 Départ

Inchangé : le plan de `trajectoire-a-bascule-libre.md` (section 3.2) est calculé avec l'accélération programmée *a*, au plus l'accélération maximale du vaisseau.

### 3.2 Commande de poussée en vol

Une commande de poussée émise pendant que le vaisseau est en AUTO **fait passer en MANUEL** (section 4.1) avec la consigne et le sens demandés. Le noyau ne recalcule pas de plan : le plan en cours est abandonné, mais sa destination est conservée pour le top de freinage (section 4.4). Position et vitesse ne changent pas au passage.

### 3.3 Consommation

Le carburant déjà brûlé reste brûlé. La consommation de chaque morceau suit l'équation de la fusée sur le Δv du morceau (`vol-et-carburant.md`, formule inchangée). Un changement de mode ne rend pas le carburant.

## 4. Mode MANUEL

### 4.1 Passage

Le passage AUTO → MANUEL se fait par toute commande de poussée du pilote (section 3.2). Le retour MANUEL → AUTO se fait de deux façons : sur demande du pilote, ou par reprise automatique au top de freinage (section 4.4). Le fait `thrust_changed` porte le nouveau mode et sa cause (`pilot` ou `braking_point`). Au passage, position et vitesse sont celles du moment : il n'y a aucune discontinuité.

### 4.2 Commande

En MANUEL, le pilote fixe :

- la **consigne** de poussée, entier de 0 à 10 000 (section 2, point 4) ;
- le **sens** : « avant » (accélérer vers la destination visée au départ) ou « arrière » (inversion des réacteurs, `2026-12-04-inversion-des-reacteurs.md`).

L'axe de poussée est celui de la destination du plan quitté (réponse de JF : axe fixe). Le cap n'est pas piloté (hors périmètre) ; il serait la spécification suivante, si JF veut une vraie navigation à deux dimensions.

L'accélération du morceau est *a_max* × consigne / 10 000, selon le sens. C'est la simplification `constant_acceleration` conservée : l'accélération ne dépend pas de la masse restante.

### 4.3 Arrivée et arrêt

Tant que le pilote agit, le noyau ne freine pas à sa place : les règles d'arrivée d'`ordre-de-depart.md` ne s'appliquent qu'en AUTO. Un vaisseau en MANUEL qui passe au point d'un lieu à une vitesse supérieure à la tolérance d'amarrage ne s'amarre pas : il continue. La collision vaisseau-astre reste calculée par le noyau (`2026-12-17-roles-client-et-moteur.md`), qui l'évite (section 4.5). Le filet de sécurité est le top de freinage (section 4.4).

### 4.4 Top de freinage, alarme et reprise en AUTO

Le **top de freinage** est le dernier instant où une poussée maximale vers l'arrière arrête encore le vaisseau au lieu de destination du plan quitté. Il se calcule en formule fermée sur le morceau de poussée en cours (distance restante contre *v²* / (2·*a_max*)). Il n'existe que si le vaisseau se rapproche de sa destination.

1. **Alarme.** Le noyau écrit un fait `braking_alarm` un préavis avant le top. Le préavis est une donnée du catalogue : 30 s de temps de jeu (réponse de JF). Le fait ne porte aucun texte ni son : le client choisit le signal (signal sobre, sans sirène). Il reste inscrit au tick de région, compté depuis la minute dans laquelle le top tombe : il peut donc précéder le préavis (JF, 2027-01-02).
2. **Action du pilote.** Toute commande de poussée acceptée entre l'alarme et le top qui change la consigne ou le sens compte comme une action ; une commande identique à l'état en cours (levier touché sans être déplacé) ne compte pas. Le noyau recalcule alors le top sur le nouveau morceau ; si le vaisseau freine déjà assez, il n'y a plus de top.
3. **Reprise en AUTO.** Si le top est atteint sans action, le noyau écrit `thrust_changed` (mode `auto`, cause `braking_point`) avec un plan calculé de la position et de la vitesse du moment vers la même destination, à l'accélération programmée du plan quitté si elle suffit, sinon à *a_max*. Le vaisseau finit alors son arrivée comme en AUTO.
4. **Freinage manqué.** Si aucun plan n'est réalisable (action tardive du pilote), le vaisseau reste en MANUEL et le noyau écrit un fait `braking_missed` ; la suite est celle du MANUEL (section 4.3).

### 4.4 Panne sèche

Inchangée : à la panne, position et vitesse sont figées dans le fait, puis dérive en ligne droite (`drift_straight_line`).

### 4.5 Astre sur la route : freinage de secours

Règle de JF du 2026-12-26 (`docs/decisions/2026-12-26-freinage-de-secours.md`). Elle vaut pour tout vaisseau qu'aucun plan ne conduit : en MANUEL, à la dérive, à couple d'un autre ou en rond autour d'un point.

1. **Veille.** Quand la route d'un tel vaisseau change, le noyau cherche le premier astre qu'elle touche, sur 90 jours au plus, puis le dernier tick auquel une poussée maximale contre la vitesse, vue de l'astre, arrête encore le vaisseau à 1 km du sol au moins. La reprise en AUTO de la section 4.4, si elle vient avant, met fin à la recherche.
2. **Alarme.** L'instant du freinage est annoncé avec le préavis du top de freinage. Aucun fait : il se déduit de l'état, le message `pilot` le porte (`ground_ms`).
3. **Freinage.** Au tick trouvé, si rien n'a changé, le noyau écrit `vessel.ground.avoided.v1` (`assisted` = 0) : le vaisseau s'arrête, puis va à sa destination si elle est dans le même système et que le carburant suffit, sinon au lieu le plus proche. Le reste du vol est un trajet ordinaire. Sa propulsion est endommagée, comme après un combat, et se répare de même.
4. **Remorqueur d'office.** Si le vaisseau ne peut plus freiner seul (réservoir vide, propulsion en panne, vitesse trop grande), le même fait porte `assisted` = 1 : un remorqueur le retient et le mène au lieu le plus proche. Son carburant n'est pas entamé, sa propulsion n'est pas endommagée. La facture est décrite en 3.12 de `service-de-depannage.md`.

Exemple : une navette à sec dérive vers la Lune à 3 km/s. L'alarme sonne 30 s avant l'instant limite ; à cet instant, un remorqueur la retient et la mène à la station la plus proche.

Une partie dont les définitions de faits ne contiennent pas `vessel.ground.avoided` n'est pas veillée : le vaisseau y traverse l'astre, comme avant.

## 5. Ce qui change dans l'état et les faits

- Nouveaux faits : `thrust_changed` (versionné) : vaisseau, tick, mode (`auto` | `manual`), cause (`pilot` | `braking_point`), consigne, sens, et, en AUTO, le plan recalculé (durée, bascule, accélérations) ; `braking_alarm` et `braking_missed` : vaisseau, tick, lieu de destination, top. Émetteur : le validateur d'intentions (les deux derniers, déclenchés par le temps, sont émis par le moteur du monde) ; kind : vol.
- Nouvelle intention : `ThrustCommand` (mode, consigne, sens). Le canal `system_control_set` / `thrust_setpoint` actuel est remplacé par elle pour la poussée ; la mémorisation hors FactLog de `self.propulsion` disparaît (l'état se déduit des faits, rejouable).
- Nouveaux refus : `thrust.not_pilot` (le personnage ne commande pas le vaisseau), `thrust.not_flying`, `thrust.value_out_of_range`, `autopilot.no_feasible_plan` (demande de retour en AUTO sans plan réalisable).
- Le niveau de poussée appliqué (consigne et accélération réelle) est une requête de lecture, sans effet sur l'état (FL-I6).

## 6. Simplifications (provisoires)

| Identifiant | Simplification | Remplacée par |
| --- | --- | --- |
| `constant_acceleration` | conservée : accélération indépendante de la masse | poussée constante, accélération variable avec la masse |
| `manual_fixed_axis` | MANUEL pousse sur l'axe de la destination du plan quitté | cap piloté |
| `instant_thrust_change` | la poussée change sans montée en régime | inertie du réacteur, limites de variation |
| `instant_reversal` | inversion sans durée (inchangée) | durée d'inversion |
| `rescue_always_in_time` | le remorqueur d'office arrive toujours à temps, quelle que soit la distance, avec la poussée qu'il faut | dépanneurs du monde, délai réel, perte du vaisseau |
| `braking_point_full_thrust` | le top suppose un freinage à *a_max* sur l'axe, sans inversion durable ni gravité | freinage réel (durée d'inversion, gravité) |

## 7. Invariants et critères d'acceptation

- **PM-I1** Mêmes faits, mêmes états, au rejeu complet comme depuis un instantané (poussée comprise).
- **PM-I2** Continuité : à chaque fait `thrust_changed`, position et vitesse juste avant et juste après sont égales.
- **PM-I3** Conservation : carburant à bord + carburant brûlé = plein initial + pleins ; le Δv de chaque morceau respecte l'équation de la fusée à l'arrondi du kilogramme (FL-I1).
- **PM-I4** AUTO sans changement de régime : trajectoire, durée et consommation strictement identiques à l'actuel (les scénarios validés de `trajectoire-a-bascule-libre.md` restent inchangés).
- **PM-I5** Aucun nom de cran, de classe ou de valeur de consigne dans le code.
- **PM-I6** Changements rapprochés : toute consigne acceptée est appliquée dans l'ordre des ticks ; aucune n'est perdue.
- **PM-T1** AUTO, commande de poussée en vol : le vaisseau passe en MANUEL sans discontinuité, avec la consigne demandée.
- **PM-T2** MANUEL, demande de retour en AUTO sans plan réalisable : refus `autopilot.no_feasible_plan`, mode inchangé.
- **PM-T6** MANUEL en approche, aucune action : `braking_alarm` un préavis avant le top, puis `thrust_changed` en AUTO (cause `braking_point`) au top ; le vaisseau s'arrête au lieu.
- **PM-T7** MANUEL, action du pilote après l'alarme : pas de reprise au top initial ; le top est recalculé sur le nouveau morceau.
- **PM-T8** MANUEL, action trop tardive : `braking_missed`, le vaisseau reste en MANUEL.
- **PM-T3** MANUEL, consigne 0 : vaisseau à la dérive sans panne ; consigne maximale « arrière » : décélère.
- **PM-T4** MANUEL, passage sur un lieu trop vite : pas d'amarrage.
- **PM-T9** À la dérive vers un astre, avec du carburant : le vaisseau freine seul, reste à plus de 1 km du sol et arrive à un lieu.
- **PM-T10** Même route sans carburant ou trop vite : un remorqueur le retient, son propriétaire est facturé, le reste en dette.
- **PM-T11** Un freinage de secours endommage la propulsion ; un remorqueur, non.
- **PM-T12** L'instant du freinage n'est annoncé que pendant le préavis ; une manœuvre du pilote qui dégage la route lève l'alarme.
- **PM-T5** Rejeu identique avec trois changements de consigne à des ticks différents.

Les scénarios sont dans `crates/kernel/tests/features/pilotage_auto_manuel.feature` ; ils reprennent PM-T1 à PM-T8. PM-T9 à PM-T12 sont des tests Rust (`crates/kernel/tests/ground.rs`, `rescue.rs`, `crates/server/tests/interception.rs`).

## 8. Réponses de JF

Réponses du 2026-12-17 : MANUEL à axe fixe ; en AUTO, une commande de poussée fait passer en MANUEL, avec alarme avant le top de freinage et reprise en AUTO si le pilote n'agit pas au top ; préavis de l'alarme de 30 s de temps de jeu (DÉCISION DE CONCEPTION, donnée du catalogue) ; amarrage refusé à vitesse excessive ; personnage aux commandes seul à commander la poussée ; seul un vrai changement de consigne ou de sens empêche la reprise en AUTO (un clic accidentel ne fait pas manquer l'arrivée).

Aucune question restante.

## 8 bis. Précisions de réalisation (2026-12-25)

- **Intention** `vessel.thrust.v1` : `setpoint` et `backward` pour un ordre en MANUEL ; vide, elle demande AUTO. Elle remplace `system.control.set`, supprimée. **Faits** : `vessel.thrust.changed.v1`, `vessel.braking.alarm.v1`, `vessel.braking.missed.v1`.
- **Préavis** : 30 s vécues par le joueur, soit 720 s du monde (12 ticks) au rythme 24 ; donnée `preavis_de_freinage` de la limite de vol. Trente secondes du monde dureraient à peine plus d'une seconde devant l'écran.
- **Refus** `thrust.in_manoeuvre` : pendant un dégagement, un remorquage ou le freinage qui précède un saut, la manette ne commande pas. `thrust.not_pilot` est rendu par le contrôle des droits du poste, commun à tous les ordres du vaisseau.
- **Horizon** : un vol à la main est calculé sur 90 jours au plus ; le client ne montre jamais cet horizon comme une arrivée.
- **Client** : la manette se tire vers l'avant ou vers l'arrière depuis le zéro central ; AUTO rend le vol au calculateur. L'alarme de freinage est la cellule « FREINAGE » et ses secondes, dans la bande d'état, au niveau de prudence. L'astre sur la route est « COLLISION : ASTRE » et « FREINAGE » avec ses secondes, au niveau de danger ; le remorqueur, « REMORQUEUR : ENGAGÉ », sans alarme.

## 9. Termes au glossaire

mode de pilotage (`piloting mode`), consigne de poussée (`thrust setpoint`), morceau de poussée (`thrust segment`), top de freinage (`braking point`). « Commande des gaz » existe déjà.

## 10. Sources

Aucune : DÉCISION DE CONCEPTION. L'équation de la fusée est celle de `vol-et-carburant.md`.
