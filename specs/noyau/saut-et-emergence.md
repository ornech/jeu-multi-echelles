# Composant du noyau : saut, charge et émergence au contrôle de la destination

- Statut : **proposée par Claude, à valider par JF** ; l'exception à la physique qu'elle suppose est consignée dans `docs/decisions/2026-12-17-exception-du-saut.md` (proposée)
- Date : 2026-12-17
- Porte visée : aucune en propre ; étape 2 de `docs/decisions/2026-12-17-portee-et-sauts.md` (dérogation de phase à lister)
- Origine : demande de JF (hyperespace crédible : on ne sort pas d'un saut à grande vitesse, on doit avoir le temps de prendre contact avec le contrôle de la destination) ; réponses de JF du 2026-12-17 (section 7)
- Cadre : `docs/decisions/2026-11-28-approche-et-controle-de-station.md` (séquence CONTACT à DOCKED), `specs/noyau/avance-du-monde.md`, `specs/noyau/vol-et-carburant.md`, `specs/noyau/propulsion-longue-portee.md`
- Source des règles : `aucune` ; CHOIX FICTIFS provisoires. Tous les nombres ci-dessous sont des propositions de données, jamais du code.

## 1. Objet

Le propulseur longue portée (étape 1) ne dessert pas les bases au-delà de Mars dans un temps de jeu acceptable. Le saut est un déplacement hors de l'espace ordinaire entre deux **lieux** (station, base). Il est conçu pour que l'arrivée reste une affaire de contrôle de trafic, non un téléport : on ne ressort jamais lancé, et le premier acte à l'arrivée est l'appel au contrôle.

## 2. Règles

1. **Entrée.** Un saut est une intention `jump_request` vers un lieu de destination. Il est refusé si l'une des conditions manque :
   - la **réserve de saut** du vaisseau couvre la distance (règle 3) ;
   - la **vitesse relative** au référentiel de départ est au plus `entry_speed_max` (donnée) ;
   - le vaisseau est à au moins `clearance_distance` du lieu de départ, mesurée dans le **référentiel de départ** (position et vitesse du lieu au moment où le vaisseau s'en est éloigné, prolongées en ligne droite) ; un vaisseau à quai ou en attente est toujours trop près ;
   - la destination est un lieu connu du personnage.
   Simplification provisoire : aucun rayon d'exclusion autour des astres (`@simplification`, remplacé par la profondeur du puits de champ). Raisons de refus distinctes : trop près, réserve insuffisante, carburant insuffisant pour freiner. Ni la poussée ni la vitesse n'empêchent l'ordre : voir la règle 1 ter.
1 bis. **Dégagement.** Le joueur planifie le saut sur la page PLAN avec la même touche qu'un vol ordinaire : DÉPART, à quai et en mode saut, vise la destination et programme un **dégagement**, une courte poussée qui amène le vaisseau à la distance choisie par le joueur (touche DIST, au moins `clearance_distance`) du lieu de départ, à l'accélération choisie (ACC), abaissée s'il le faut pour que le dégagement dure au moins `clearance_duration`, en direction de la destination, à vitesse relative nulle. Le dégagement consomme du carburant comme tout vol ; aucune limite de carburant ne porte sur le saut lui-même. À la fin du dégagement, le vaisseau dérive au point atteint, et une seule commande reste, TIRER, sur la **manette de saut** du poste de pilotage : elle émet l'intention de saut. Son voyant dit l'étape en cours ou ce qui retient le saut, dans l'ordre : À QUAI, DÉGAGEMENT et le temps restant, la raison du noyau (trop près, propulsion hors service, ennemi à portée…), CHARGE n %, PRÊT. TIRER ne s'allume que lorsque le saut peut partir, freinage de la règle 1 ter compris. La raison vient du noyau (`jump_hold` de la vue du pilote), dans les termes du refus qu'il rendrait ; le client ne la recalcule pas. Le saut ne part jamais seul : un vaisseau oublié après son dégagement dérive. Hors quai, DÉPART en mode saut donne la destination à la manette, sans dégagement ; un départ ordinaire ou RESET NAV l'efface. Le dégagement est refusé rampe ouverte ou si un joueur de l'équipage est resté dans la station, avec sa raison.
1 ter. **Freinage automatique.** TIRER coupe les moteurs : le vol en cours s'arrête là. Sous `entry_speed_max`, le saut part aussitôt. Au-dessus, le vaisseau freine en ligne droite, à son accélération maximale, jusqu'à `braked_speed` dans le référentiel de départ, puis le moteur écrit le saut sans autre ordre. La réserve, la distance et le carburant du freinage sont vérifiés à l'ordre : s'il en manque, rien n'est écrit. RESET NAV pendant le freinage annule le saut. Si la propulsion est endommagée avant la fin du freinage, le saut est perdu et le vaisseau dérive. Un vaisseau qui en remorque un autre ne saute pas.
2. **Vitesse.** Le vaisseau en sort à la vitesse qu'il avait à l'entrée, exprimée dans le référentiel de la destination : jamais plus que `entry_speed_max`. Pour partir, un vaisseau lancé freine donc d'abord (règle 1 ter), ce qui coûte du carburant et du temps.
3. **Réserve de saut.** L'hyperdrive a une réserve propre, exprimée en distance de saut (entier, mètres), distincte du carburant de propulsion. Le réacteur la recharge linéairement, à quai comme en vol, de vide à pleine en `charge_duration` ; elle est pleine au départ du monde. Le saut consomme sa distance multipliée par sa surcharge (règle 4) ; la réserve se déduit des faits (dernier saut et temps écoulé), sans fait de charge. Distance d'un saut depuis une dérive : celle du lieu de départ à la destination (approximation provisoire, `@simplification`, remplacée par la position réelle du vaisseau).
4. **Transit.** Durée = distance ÷ (`jump_speed` × surcharge), traitée par l'avance du monde. La **surcharge** est choisie par le joueur dans l'ordre de saut parmi les niveaux de `jump_overdrives` (énergie contre temps) : à surcharge 2, le saut dure deux fois moins et consomme deux fois plus de réserve. Un ordre sans surcharge vaut surcharge 1 ; un niveau absent de la liste est refusé. Pendant le transit le vaisseau est absent des radars, des poursuites et des secours ; sa position n'est pas définie, seules sont enregistrées l'entrée et la sortie. Le monde, l'équipage et le joueur continuent à vivre à bord.
5. **Émergence.** Le vaisseau réapparaît au **point d'émergence** : sur le segment départ-destination, à la limite de la zone de contrôle de la destination (rayon dans les données de chaque lieu, valeur par défaut par type de lieu), face au lieu, à la vitesse de la règle 2.
6. **Contact avant approche.** Le propulseur de saut est inutilisable pendant `cooldown` (donnée) après l'émergence. Entrer dans la zone d'approche exige l'autorisation du contrôle : la séquence d'approche existante commence à CONTACT (`approche-et-controle-de-station.md`). Le trajet du point d'émergence à la zone d'approche donne le temps de joindre « <station> Control » ; le délai radio est la distance divisée par c.
   *Simplification provisoire (2026-12-20, choix de JF) :* tant que la séquence CONTACT n'existe pas, le vaisseau émerge à la limite de la zone de contrôle du côté du lieu quitté (à mi-chemin si ce lieu est plus proche que deux rayons), glisse en ligne droite à vitesse constante jusqu'au lieu en `approach_duration`, puis s'amarre au tick où le glissement s'achève au plus petit dock libre compatible, comme à l'arrivée d'un vol (`attente-et-docks.md`, règle 1) ; sans dock libre, il passe en attente. La vue pilote montre ce glissement comme un vol sans poussée. Remplacée par la séquence d'approche commençant à CONTACT.
7. **Destination sans contrôle** (base minière, lieu sans équipage) : l'émergence a lieu à la limite de la zone du lieu ; l'approche suit les règles des lieux sans contrôle déjà en place. Aucun saut ne mène à un point libre ; autour d'un astre sans station, il mène à une orbite (`mise-en-orbite.md`).
8. **PNJ et joueurs** : mêmes règles. Un transporteur du monde vole quand son réservoir suffit jusqu'à l'arrivée ; sinon il se dégage à `clearance_distance` et saute, à surcharge 1. Il livre quand il s'amarre ou passe en attente. Sans joueur dans le secteur de destination, l'émergence et l'approche se résolvent par l'avance du monde, sans simulation fine.

## 3. Faits

- `vessel.clearance.programmed` (vaisseau, destination, accélération, distance) : dégagement accepté ;
- `vessel.clearance.completed` (vaisseau) : écrit par le moteur à la fin du dégagement ; le vaisseau dérive ;
- `vessel.jump.programmed` (vaisseau, destination, accélération, surcharge) : freinage avant saut accepté ;
- `vessel.jump.started` (vaisseau, destination, tick d'émergence, surcharge en pour cent, 100 si absente) : écrit à l'ordre, ou par le moteur à la fin du freinage ; la réserve consommée se déduit de la distance et de la surcharge ;
- `vessel.jump.emerged` (vaisseau, lieu).

Schémas versionnés, `x-emitters` et `x-kinds` déclarés ; le client n'envoie que l'intention.

Projection pilote : pendant le transit, l'objet vaisseau porte `jump` (début et émergence, en millisecondes du monde), déduit de `vessel.jump.started`. Le poste de pilotage en tire le passage en hyperespace sur le pare-brise : charge, tunnel jusqu'à l'émergence fixée par le moteur, puis éclair de sortie. Les durées de la charge et de l'éclair sont des réglages d'affichage du client (`pilote.json`), pas des valeurs du monde.

## 4. Valeurs proposées (CHOIX FICTIFS provisoires)

| Donnée | Proposition | Remplaçable par |
| --- | --- | --- |
| `entry_speed_max` | 10 km/s | contrainte de sécurité d'un champ de saut |
| `braked_speed` | 9,9 km/s : un peu sous `entry_speed_max`, pour que l'arrondi ne refuse pas le saut | `entry_speed_max` |
| `clearance_distance` | 100 km du lieu de départ, au minimum ; au-delà, au choix du joueur | profondeur du puits de champ |
| capacité de réserve | 8 ua | données du module de saut |
| `charge_duration` | 1 heure de jeu, de vide à pleine | puissance du réacteur |
| rayon de zone de contrôle | 200 000 km par défaut | portée du contrôle de trafic |
| `clearance_duration` | 30 min de jeu au moins, soit 75 s réelles à k = 24 (CHOIX FICTIF provisoire, JF, 2026-12-20 : retenu pour le rendu) | séquence de départ commandée par le contrôle de trafic |
| `approach_duration` | 30 min de jeu, soit 75 s réelles à k = 24, de la limite de la zone au lieu (CHOIX FICTIF provisoire, JF, 2026-12-20 : vitesse irréaliste, retenue pour le rendu) | séquence d'approche commençant à CONTACT |
| `jump_speed` | 24 ua par jour de jeu (Terre–Cérès à 2,8 ua : 7 min réelles) | physique du champ |
| `jump_overdrives` | 1 ; 1,5 ; 2 (DÉCISION DE CONCEPTION provisoire) | rendement du champ selon la puissance injectée |
| `cooldown` | 1 heure de jeu | refroidissement du champ |

## 5. Scénarios attendus (à rédiger en `.feature` après validation)

- SE-1 : un saut accepté ressort à la limite de la zone, à la vitesse d'entrée, face à la destination.
- SE-2 : un saut trop près du lieu de départ, avec une réserve insuffisante ou vers un lieu inconnu est refusé, avec sa raison.
- SE-3 : la réserve baisse de la distance sautée multipliée par la surcharge, puis se recharge en `charge_duration`.
- SE-10 : à surcharge 2, l'émergence vient deux fois plus tôt qu'à surcharge 1 ; une surcharge hors de `jump_overdrives` est refusée sans fait écrit.
- SE-7 : un dégagement amène le vaisseau à `clearance_distance`, à vitesse relative nulle, puis le laisse dériver ; le saut est alors accepté.
- SE-7b : un dégagement dure entre 1 min et 1 min 30 s réelles, quelle que soit sa distance.
- SE-8 : la distance de dégagement choisie est acceptée à partir de `clearance_distance` ; une distance plus courte est refusée comme trop près, sans fait écrit.
- SE-1b : après l'émergence, le vaisseau glisse jusqu'au lieu en `approach_duration`, puis s'amarre ou passe en attente.
- SE-9 : pendant le transit, la vue pilote donne le début et l'émergence du saut ; rien avant le saut ni après l'émergence.
- SE-12 : un transporteur du monde dont le réservoir ne suffit pas saute vers la station de son contrat et y livre.
- SE-13 : en vol sous `entry_speed_max`, l'ordre de saut coupe les moteurs et le saut part aussitôt.
- SE-14 : au-dessus, le vaisseau freine, puis saute seul à la surcharge demandée.
- SE-15 : RESET NAV pendant le freinage annule le saut.
- SE-16 : sans le carburant du freinage, le saut est refusé sans fait écrit.
- SE-4 : le vaisseau est absent du radar pendant le transit.
- SE-5 : l'approche commence par CONTACT, sans amarrage possible avant l'autorisation.
- SE-6 : même racine de hasard, mêmes faits (reproductibilité).

## 6. Hors cadre

Sauts hors du système, combat en transit, interception à l'émergence, carte des routes.

## 7. Réponses de JF (2026-12-17)

Émergence à la limite de la zone de contrôle ; vitesse faible imposée à l'entrée ; durée proportionnelle à la distance par l'avance du monde ; contraintes retenues : charge préalable et coût en énergie de saut. Les contraintes « hors puits de gravité » (règle 1) et « matériel rare » ne sont pas encore tranchées : la première est proposée par Claude, la seconde reste à décider.

Seconde série (2026-12-17) : le saut se planifie comme un vol, sans limite de carburant si la réserve suffit, puis une manette l'active. Point de saut : court dégagement de 5 000 km, sans rayon d'exclusion planétaire (provisoire). Réserve propre de 4 ua chargée en 1 h, à quai comme en vol. Manette en deux temps, ARMER puis TIRER, avec voyant. Le rayon d'exclusion par astre de la première série est remplacé par le dégagement.

Troisième série (2026-12-17) : un dégagement de 5 000 km durait 17 minutes, trop long. Minimum 100 km (environ 3 min 20 s à 1 g), distance au choix du joueur au-delà, avec l'accélération réglable. L'ajustement de la vitesse en cours de dégagement viendra avec le mode MANUEL (`pilotage-auto-manuel.md`).

Quatrième série (2026-12-17) : le passage en hyperespace se joue sur le pare-brise du poste de pilotage pendant le saut, à partir de la projection pilote.

Cinquième série (2026-12-17) : Terre–Cérès durait trop longtemps ; 10 minutes au plus. Énergie contre temps : `jump_speed` portée à 24 ua par jour de jeu, réserve à 8 ua, recharge toujours en 1 h, surcharge au choix parmi 1, 1,5 et 2.

Sixième série (2026-12-20) : le départ et l'approche passaient en quelques secondes réelles (30 s de jeu à k = 24). Les deux durent désormais 1 min à 1 min 30 s réelles : `approach_duration` à 30 min de jeu, et l'accélération du dégagement abaissée pour durer au moins `clearance_duration`.

Septième série (2026-12-24) : le verrou « moteurs en marche » est levé et un vaisseau trop rapide freine de lui-même avant de sauter (règle 1 ter). La limite de vitesse à l'entrée est conservée : la vitesse garde un coût.

Huitième série (2026-12-25) : « Préparer, puis tirer ». DÉPART sur PLAN prépare, TIRER déclenche ; ARMER, DÉGAGER et CIBLE disparaissent (règle 1 bis). Écarté : le saut qui part de lui-même à la fin du dégagement.
