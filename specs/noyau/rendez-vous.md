# Composant du noyau : coupure de propulsion et rendez-vous

- Statut : validée par Claude sur délégation de JF du 2026-11-29, accord compris pour les scénarios de la section 7
- Date : 2026-11-29
- Code : fait le 2026-11-29 (RV-T01 à T08, scénarios de la section 7 réussis)
- Porte visée : aucune en propre ; deuxième des trois modules du secours (appels, rendez-vous, secours payant)
- Met en œuvre `docs/decisions/2026-11-29-secours-payant.md` (acceptée : un vaisseau en vol coupe d'abord sa propulsion) et `docs/decisions/2026-11-28-vol-carburant-et-panne.md` (acceptée : rendez-vous spécifié avec la navigation)
- Complète : `specs/noyau/vol-et-carburant.md` ; remplace, en section 3.4, « à la dérive, le réservoir est vide »
- Suppose : `specs/noyau/trajectoire-a-bascule-libre.md`
- Source des règles : `aucune` ; statut DÉCISION DE CONCEPTION

## 1. Objet

Permettre à un vaisseau en vol de **couper sa propulsion**, et à un vaisseau à quai de **rejoindre** un vaisseau à la dérive pour se placer **à couple** : même position, même vitesse.

Exemple : l'Aube, touchée par une fuite entre Deimos et Phobos, coupe sa propulsion au bout de 10 minutes et dérive à 5,5 km/s. Un autre vaisseau, parti de la station de Deimos 10 minutes plus tard, la rejoint en 37 minutes 56 secondes.

Hors périmètre : intervention à bord, transfert de carburant, remorquage, retour et paiement ; quitter un couple ; repartir depuis la dérive ; rejoindre un vaisseau sous poussée ; collisions ; qui a le droit de rejoindre qui ; carte, journal de bord et client.

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| noyau déterministe, sans flottant | `CLAUDE.md` ; `specs/noyau/outillage-du-depot.md` |
| le canal transporte des faits ; le moteur calcule les conséquences | `CLAUDE.md` |
| conservation du carburant | `specs/noyau/vol-et-carburant.md`, FL-I1 |

## 3. Comportement

### 3.1 Faits

Genre `world`, émetteur : moteur du monde, version 1, champs entiers.

| Type | Champs | Origine |
| --- | --- | --- |
| `vessel.engine.cut` | vaisseau | source |
| `vessel.rendezvous.programmed` | vaisseau, cible, accélération (mm/s²) | source |
| `vessel.circling.programmed` | vaisseau, rayon (m), durée d'un tour (s), sens rétrograde (0 ou 1) | source |
| `vessel.rendezvous.completed` | vaisseau, cible, heure d'arrivée (ms), carburant brûlé | écrit par le moteur ; cause : la programmation |

Un monde qui définit les types de faits du vol définit ceux-ci. Aucune règle n'émet ces faits ; le fait du moteur ne peut pas être injecté.

### 3.2 États

S'ajoute à `specs/noyau/vol-et-carburant.md`, section 3.2 :

| État | Entrée | Sortie |
| --- | --- | --- |
| à la dérive | panne sèche ou coupure | aucune dans ce composant |
| en vol vers un vaisseau | départ vers un rendez-vous | à couple, panne sèche ou coupure |
| à couple (cible) | fin du rendez-vous | aucune dans ce composant |

### 3.3 Coupure de propulsion

Acceptée d'un vaisseau **en vol**, vers une station comme vers un vaisseau. À l'heure *t* du fait (tick × durée du tick) :

1. le brûlé jusqu'à *t* quitte le réservoir (section 3.5 du vol) ; le reste y demeure ;
2. le vaisseau dérive en ligne droite depuis sa position et avec sa vitesse à *t*.

Aucun autre fait n'est écrit. La destination programmée reste inscrite. Programmer une destination à la dérive reste accepté et ne fait pas bouger, réservoir plein ou vide. Une coupure n'émet aucun appel de détresse. Seul le RESET NAV du pilote oublie la destination ; il est accepté aussi à la dérive, tant qu'une destination est programmée, et ne fait alors rien d'autre (`saut-et-emergence.md`, règle 1).

### 3.4 Rendez-vous

Programmer un rendez-vous fait partir le vaisseau. Conditions :

- le vaisseau est **à quai**, **à la dérive** ou **à couple** d'un autre que la cible (étendu le 2026-12-24, `docs/decisions/2026-12-24-equipage-de-joueurs.md`) ; la cible est un vaisseau **à la dérive** ;
- la cible dérive autour du même corps central que la station de départ ;
- accélération bornée comme pour un vol ; réservoir **non vide**.

La trajectoire est celle de `specs/noyau/trajectoire-a-bascule-libre.md`, section 3.2, l'arrivée visée étant la position et la vitesse qu'aura la cible. Consommation, panne sèche et dérive sont celles d'un vol ; l'appel de détresse à la panne aussi.

Le départ efface la destination programmée. À la date d'arrivée, le moteur écrit `vessel.rendezvous.completed`, au même moment du tick qu'une arrivée. Le vaisseau est **à couple** : sa position est celle de la cible, il ne brûle rien. Plusieurs vaisseaux peuvent rejoindre la même cible.

À couple, un vaisseau peut repartir vers un autre rendez-vous (3.4) ; aucun plein n'est reçu, aucune coupure n'est acceptée.

### 3.4 bis Rejoindre un vaisseau détecté

Choix de JF du 2026-12-24 : un joueur rejoint **tout vaisseau que son radar détecte et nomme**, joueur, marchand ou pirate, par la même règle.

- Le vaisseau part d'un quai, d'une dérive ou d'un vol en cours ; la cible est à la dérive, en vol ou en attente près d'une station. À quai ou en saut, elle ne peut pas être rejointe.
- Un vaisseau hors de portée du radar, ou dont le transpondeur est coupé, est refusé (`departure.not_detected`).
- Le fait est `vessel.rendezvous.programmed` avec le champ `pursuit`. L'arrivée vise la position et la vitesse qu'aura la cible.
- Cible à la dérive : le vaisseau finit à couple (3.4). Sinon, il finit **à la dérive près d'elle**, sans demander de dock.
- Cible en attente près d'une station, ou qui y arrive avant lui : le vaisseau finit **12 km au-dessus de la station**, tenu là par ses moteurs et prêt au saut, jusqu'à son prochain départ ou une coupure (bug signalé par JF le 2026-12-26 : la cible attendait une base au sol, le vaisseau percutait l'astre). Il en va de même quand la cible va vers une station et que la dérive près d'elle rencontrerait un astre en moins d'une heure.
- `@simplification` : le trajet de la cible est celui connu au départ. Si elle en change, le rendez-vous la manque ; encore sous poussée, elle s'éloigne ensuite. Remplacée par une correction du trajet en route.

### 3.4 ter Trajectoire circulaire autour du vaisseau rejoint

Demande de JF du 2026-12-25 : après un rendez-vous, tourner autour de l'autre vaisseau, dont la gravité est trop faible pour tenir une orbite. Les moteurs font ce que la gravité ne fait pas : une poussée constante vers le centre, a = 4π²·r / T² pour un rayon r et un tour de durée T.

Exemple : à 1 km, un tour en 10 minutes demande 0,11 m/s² ; à 5 km, en 5 minutes, 2,2 m/s².

- Le vaisseau est **à couple** (3.4), son réservoir n'est pas vide. Le pilote choisit le rayon, la durée du tour et le sens.
- Le premier tour s'écarte en spirale du vaisseau rejoint jusqu'au rayon choisi ; ensuite le cercle est exact.
- Le centre suit la dérive du vaisseau rejoint. S'il part, le cercle continue autour du point où il aurait dérivé.
- Le carburant brûle sans arrêt, au débit d'un vol à la même accélération.
- On en sort par une coupure (3.3), un nouveau rendez-vous ou un saut. Une coupure et la panne sèche laissent partir le vaisseau en ligne droite, à la vitesse du moment ; la panne écrit `vessel.flight.exhausted`.
- Pendant le cercle, ni programmation d'une destination, ni don de carburant, ni ravitailleur : couper d'abord.
- Au client, l'ordre se donne sur RADAR (`radar-mfd.md`, 3.3), avec des tours de 10 minutes au moins : plus vite, la vue tournerait trop. Le nez reste vers le centre ; NAV et PROP montrent le cercle, la poussée et le débit.

### 3.5 Requêtes

L'état rend « en vol » avec pour destination la cible, puis « à couple » avec la cible. La progression d'un vol et la position à l'heure *t* valent pour un rendez-vous ; à couple, la position est celle de la cible.

### 3.6 Refus

Un fait refusé ne change ni l'état ni le FactLog. S'ajoutent à ceux du vol, qui s'appliquent (`flight_unknown_vessel` vaut pour le vaisseau comme pour la cible) :

| Code | Fait | Cas |
| --- | --- | --- |
| `flight_not_flying` | coupure | vaisseau pas en vol |
| `flight_not_moored` | rendez-vous | vaisseau ni à quai, ni à la dérive, ni à couple |
| `flight_target_not_adrift` | rendez-vous | cible pas à la dérive |
| `flight_empty_tank` | rendez-vous | réservoir vide |
| `flight_not_alongside` | cercle | vaisseau pas à couple |
| `flight_bad_orbit` | cercle | rayon ou durée du tour hors des bornes (section 4) |
| `flight_acceleration_too_high` | cercle | accélération au-delà de celle du vaisseau |
| `flight_empty_tank` | cercle | réservoir vide |
| `travel_different_center` | rendez-vous | cible autour d'un autre corps central |

### 3.7 Précision et valeurs de contrôle

Écarts de `specs/noyau/vol-et-carburant.md`, section 3.10. Relevées dans le noyau le 2026-12-26, pour deux vaisseaux de 84 000 kg, réservoir plein, à 9 810 mm/s².

| Étape | Résultat |
| --- | --- |
| Deimos → Phobos au temps 0, coupure à 600 000 ms | 367 kg brûlés ; position (−21 843 123 ; −7 355 120) m ; vitesse (2 617 938 ; 658 124) mm/s |
| rendez-vous depuis Deimos à 1 200 000 ms | durée 1 646 052 ms ; fin au tick 48 ; 1 660 kg brûlés |
| à couple, à 7 080 000 ms | position (−4 878 885 ; −3 090 476) m |
| même rendez-vous avec 1 000 kg | panne à 2 101 026 ms, au tick 36 |

## 4. Simplifications

| Identifiant | Simplification (provisoire) | Remplacée par |
| --- | --- | --- |
| `instant_cut` | propulsion coupée sans durée, toujours possible | pannes des commandes de propulsion |
| `no_restart_adrift` | un vaisseau à la dérive ne repart pas | départ depuis la dérive |
| `endless_alongside` | un vaisseau à couple y reste | intervention, retour et remorquage (secours) |
| `free_rendezvous` | on rejoint tout vaisseau, sans manœuvre d'approche ni collision | manœuvres d'approche, abordage et droits |

| `constant_circle` | la poussée du cercle est constante dès le départ, spirale comprise, et la masse brûlée n'en change pas le débit | pilotage de la poussée |

S'ajoutent celles du vol et du trajet.

Bornes du cercle, CHOIX FICTIF provisoire : rayon de 500 m à 5 km, tour de 5 à 30 minutes.

## 5. Invariants

- **RV-I1** Le bilan du carburant (FL-I1, FL-I2) tient à travers coupures et rendez-vous.
- **RV-I2** À la fin d'un rendez-vous, le vaisseau a la position et la vitesse de sa cible, aux écarts de la section 3.7.
- **RV-I3** Un vaisseau immatriculé est dans un seul état ; un départ a une seule fin : arrivée, rendez-vous, panne ou coupure.
- **RV-I4** Mêmes faits, mêmes états, au rejeu complet comme depuis un instantané.
- **RV-I5** Un monde sans ces faits garde les mêmes états et les empreintes de référence.

## 6. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| RV-T01 | 3.7 | Les valeurs de contrôle sont retrouvées aux écarts près. | exemple |
| RV-T02 | RV-I2 | Sur des coupures et des départs tirés au hasard, le vaisseau finit à la position et à la vitesse de sa cible. | propriété |
| RV-T03 | 3.6 | Chaque refus est obtenu, l'état et le FactLog restant inchangés. | négatif |
| RV-T04 | RV-I1, RV-I3 | Sur des suites tirées au hasard de programmations, de coupures et de rendez-vous, le bilan est nul et chaque départ a une seule fin. | propriété |
| RV-T05 | RV-I4 | Rejeu complet et rejeu depuis un instantané pris en rendez-vous ou à couple donnent les mêmes faits. | métamorphique |
| RV-T06 | 3.1 | Une règle qui émet un de ces faits est refusée, et le fait du moteur ne s'injecte pas. | négatif |
| RV-T07 | 3.4 | Un rendez-vous à court de carburant finit en panne sèche, avec son appel de détresse. | exemple |
| RV-T08 | RV-I5 | Les empreintes de référence existantes sont inchangées. | porte |
| RV-T09 | 3.4 bis | Un vaisseau sous poussée est rejoint là où il se trouve à l'arrivée ; celui qui le rejoint reste à la dérive. | exemple |
| RV-T10 | 3.4 bis | Un vaisseau en vol se détourne vers celui qu'il rejoint ; une cible à quai est refusée. | exemple |
| RV-T11 | 3.4 ter | Le cercle tient son rayon, brûle au débit de son accélération et finit en ligne droite, à la coupure comme à la panne sèche ; chaque refus est obtenu et le rejeu est identique. | exemple |
| RV-T12 | 3.4 ter | Au client, le cercle n'est proposé que bord à bord et si les moteurs le tiennent ; le vaisseau entouré est vu à sa distance et n'est jamais signalé comme trafic. | exemple |
| RV-T13 | 3.4 bis | Un vaisseau qui attend une base au sol est rejoint au-dessus d'elle, et celui qui le rejoint y reste. | exemple |

## 7. Scénarios d'acceptation

`crates/kernel/tests/features/rendez_vous.feature`.

| Id | Règle |
| --- | --- |
| RV-S1 | la coupure laisse le vaisseau dériver à la vitesse atteinte, avec son carburant restant |
| RV-S2 | un vaisseau à quai rejoint un vaisseau à la dérive et reste à couple |
| RV-S3 | un rendez-vous impossible est refusé ou finit en panne sèche |

## 8. Termes à ajouter au glossaire avec le code

| Français | Anglais proposé |
| --- | --- |
| coupure de propulsion | `engine cut` |
| rendez-vous | `rendezvous` |
| à couple | `alongside` |
| cible | `target` |
| trajectoire circulaire propulsée | `circling` |

## 9. Sources

Aucune : DÉCISION DE CONCEPTION.
