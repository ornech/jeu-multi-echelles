# Gamme de propulsion à fusion

- Statut : gamme, extrapolation indicative et affectations par classe **validées par JF** ; vérifications et affectations effectives en attente
- Date : 2026-12-02
- Porte visée : G3
- Origine : demande de JF de définir une gamme cohérente sans utiliser de source ; choix fictifs de conception
- Cadre : `docs/decisions/2026-11-25-acceleration-des-vaisseaux.md`, `docs/decisions/2026-11-29-module-et-systeme-embarque.md`, `docs/decisions/2026-12-02-architecture-electrique-vaisseau.md`, `specs/noyau/calibrage-du-cargo-temoin.md`

## 1. Périmètre

La gamme décrit des **propulseurs**, systèmes embarqués interchangeables. Le réacteur à fusion, le générateur, les radiateurs et les réservoirs sont distincts : aucun ne devient gratuit ou implicite. Plusieurs propulseurs peuvent être installés si la classe a les emplacements et si le reste de la configuration les alimente.

JF rappelle que la source d'énergie est fictive. Son fonctionnement et ses caractéristiques ne sont pas définis ici ; la propulsion à fusion reste celle du cadre accepté. Ce caractère fictif ne présume ni une puissance illimitée ni une exception aux lois de conservation.

Les valeurs nouvelles ci-dessous sont des **CHOIX FICTIFS**, sans source, validés par JF et provisoires. Elles ne constituent pas une démonstration de faisabilité : la fusion et l'ingénierie nécessaires restent spéculatives. Elles devront être remplacées par un calibrage validé tenant compte des masses, des réacteurs, des réservoirs et de l'évacuation de chaleur. La physique et la conservation restent applicables.

Le maximum de 1 g continu est une limite du cadre, pas une accélération garantie pour tous les vaisseaux. Une pointe à 3 g n'est pas ajoutée à cette gamme : ses conditions et sa durée restent à définir.

## 2. Propulseurs

La gamme standard conserve la vitesse d'éjection du cargo témoin et décline sa poussée par tailles ; les caractéristiques sont définies par propulseur dans les fiches du catalogue, pas par vaisseau. Le modèle M reprend exactement les trois propriétés du `thruster` actuel ; il ne remplace ni ne renomme sa fiche.

| Modèle | Usage visé, sans affectation imposée |
| --- | --- |
| PF-S | petits vaisseaux et servitudes |
| PF-M | cargo léger et vaisseaux comparables |
| PF-L | vaisseaux moyens et remorqueurs |
| PF-XL | vaisseaux lourds |
| PF-XXL | très gros vaisseaux |
| PF-M longue portée | vaisseaux moyens privilégiant l'économie de masse éjectée |

PF-M est une **DÉCISION DE CONCEPTION** provisoire déjà retenue pour le cargo témoin. Les cinq autres lignes, leurs noms et leurs usages sont des **CHOIX FICTIFS** validés. Les affectations par classe sont précisées ci-dessous et présentes dans les préréglages provisoires ; elles ne sont pas encore appliquées aux vaisseaux du monde de départ.

Les cinq nouvelles fiches de propulseur sont dans `data/catalogue/equipements/` sous les identifiants `thruster_pf_s`, `thruster_pf_l`, `thruster_pf_xl`, `thruster_pf_xxl` et `thruster_pf_m_long_range`. PF-M reste la fiche `thruster` existante.

## 3. Contrôles physiques

Pour estimer les ordres de grandeur, on suppose un jet uniforme dans le vide : débit de matière éjectée = poussée / vitesse d'éjection ; puissance cinétique du jet = poussée × vitesse d'éjection / 2. Ce sont des bilans idéalisés, pas des rendements ni des puissances électriques disponibles.

| Modèle | Débit à pleine poussée, kg/s | Puissance cinétique du jet, GW |
| --- | ---: | ---: |
| PF-S | 0,121644 | 60,822 |
| PF-M | 0,608220 | 304,11 |
| PF-L | 2,432880 | 1 216,44 |
| PF-XL | 9,731520 | 4 865,76 |
| PF-XXL | 38,926080 | 19 463,04 |
| PF-M longue portée | 0,202740 | 912,33 |

À poussée égale, le modèle longue portée éjecte trois fois moins de matière, mais son jet emporte trois fois plus de puissance. La puissance fournie à la propulsion doit au moins couvrir ce bilan ; pertes, alimentation des autres équipements et chaleur à évacuer s'ajoutent selon l'architecture retenue. Il ne faut pas additionner automatiquement cette puissance à la puissance électrique du bus : le couplage entre fusion, jet et génération électrique n'est pas défini.

Ces ordres de grandeur sont très élevés. Le catalogue actuel donne une masse au réacteur et au radiateur, mais pas de puissance, de rendement ni de capacité d'évacuation : la compatibilité des configurations avec la conservation de l'énergie et les contraintes thermiques n'est pas encore démontrée.

### Extrapolation indicative depuis Polo

JF valide ces **CHOIX FICTIFS provisoires**, calculés par propulseur à partir du bilan idéal de deux PF-M de `specs/noyau/calibrage-polo.md`. L'extrapolation suppose que toutes les branches du bilan, y compris le générateur et sa charge, ainsi que la masse et la surface du radiateur varient en proportion de la puissance cinétique du jet. Température, émissivité et rendements sont supposés identiques. Ces hypothèses ne dimensionnent pas un vaisseau réel et ne sont pas simulées.

| Propulseur | Puissance totale indicative du réacteur, GW | Masse indicative du radiateur, t |
| --- | ---: | ---: |
| PF-S | 64 | 4 |
| PF-M | 320 | 20 |
| PF-L | 1 280 | 80 |
| PF-XL | 5 120 | 320 |
| PF-XXL | 20 480 | 1 280 |
| PF-M longue portée | 960 | 60 |

Un vaisseau à plusieurs propulseurs demande le bilan de l'ensemble, y compris ses autres équipements. Les effets d'échelle, les structures, les ombrages, la capacité des réservoirs et l'intégration restent à vérifier ; ces chiffres ne garantissent pas la faisabilité ni l'autonomie.

### Affectations initiales par classe

JF demande une motorisation cohérente pour chaque vaisseau et valide les configurations ci-dessous comme **CHOIX FICTIFS provisoires**. Elles indiquent une base par classe, pas une affectation déjà faite à des vaisseaux immatriculés. Les classes et les équipements sont définis provisoirement ; leurs masses chargées et leur cohérence technique restent à vérifier.

| Classe | Propulseurs | Usage et réserve |
| --- | --- | --- |
| Polo | 2 × PF-M | Cargo léger ; reprend la poussée du cargo témoin, sans assimiler les deux classes. |
| Hellas | 4 × PF-XXL | Cargo lourd ; masse chargée à déterminer. |
| Gagarine | 4 × PF-L | Transport de passagers ; masse avec passagers et réserves à déterminer. |
| Pallas | 4 × PF-XL | Transport de minerai ; masse avec soute pleine à déterminer. |
| Encelade | 2 × PF-XL | Transport de glace ou de fluides ; masse avec cuves pleines à déterminer. |
| Cérès | 2 × PF-L | Extraction mobile ; masse des équipements et stocks à déterminer. |
| Hopper | 2 × PF-L | Remorquage et secours ; la masse remorquée s'ajoute à la masse du vaisseau. |
| Hypatie | 2 × PF-M longue portée | Recherche ; privilégie l'économie de matière éjectée, avec une puissance de jet plus élevée. |
| Cassini | 2 × PF-L | Patrouille de police ; masse et équipements à déterminer. |
| Jackson | 4 × PF-L | Corvette ; masse et équipements à déterminer. |
| Terechkova | 4 × PF-XL | Frégate ; masse et équipements à déterminer. |
| Copernic | 4 × PF-XXL | Croiseur ; masse et équipements à déterminer. |

Les seuils suivants sont calculés avec 1 g = 9,81 m/s², tous propulseurs fonctionnant à pleine poussée. La masse totale comprend la coque, les équipements, le carburant et la cargaison ; pour un remorquage, elle comprend aussi la masse remorquée. La puissance indiquée est celle du jet, et non celle du bus électrique.

| Configuration | Poussée totale, N | Masse maximale à 1 g, t | Débit éjecté, kg/s | Puissance cinétique du jet, GW |
| --- | ---: | ---: | ---: | ---: |
| 2 × PF-M | 1 216 440 | 124 | 1,216440 | 608,22 |
| 2 × PF-M longue portée | 1 216 440 | 124 | 0,405480 | 1 824,66 |
| 2 × PF-L | 4 865 760 | 496 | 4,865760 | 2 432,88 |
| 4 × PF-L | 9 731 520 | 992 | 9,731520 | 4 865,76 |
| 2 × PF-XL | 19 463 040 | 1 984 | 19,463040 | 9 731,52 |
| 4 × PF-XL | 38 926 080 | 3 968 | 38,926080 | 19 463,04 |
| 4 × PF-XXL | 155 704 320 | 15 872 | 155,704320 | 77 852,16 |

Ces seuils sont des plafonds pour atteindre 1 g, pas des masses de vaisseaux. Le choix du modèle et du nombre de propulseurs ne démontre à lui seul ni l'autonomie ni la compatibilité énergétique ou thermique.

### Portée du cargo témoin

Pour le cargo témoin chargé, plein fait, les données existantes donnent 124 000 kg au départ, 100 000 kg après consommation de ses 24 000 kg de carburant et une vitesse d'éjection de 1 000 000 m/s. Dans l'approximation d'une fusée idéale, cela donne environ 215 km/s de variation totale de vitesse.

À titre de contrôle seulement, un trajet rectiligne entre points immobiles, sans gravité et sans réserve, avec accélération constante de 1 g puis freinage symétrique, atteint au plus environ 1,18 million de km avec ce budget. Une distance de 225 millions de km demanderait environ 2 971 km/s et, à cette vitesse d'éjection, environ 95 % de la masse initiale en carburant. Ce calcul ne prédit pas un trajet orbital réel ; il montre que le cargo témoin actuel ne peut pas automatiquement effectuer ce trajet à 1 g avec son réservoir actuel.

## 4. À vérifier et intégrer

- Les modèles et leurs valeurs sont validés par JF ; la fiche existante du cargo témoin reste inchangée. JF autorise leur intégration provisoire avant les vérifications complètes, sans présumer leur résultat.
- Pour Polo, voir `specs/noyau/calibrage-polo.md`.
- Vérifier les réacteurs et les réservoirs provisoires ; définir le couplage au bus électrique et le bilan de chaleur. Vérifier les configurations complètes, pas seulement la poussée.
- Vérifier les caractéristiques, les emplacements et les affectations provisoires de chaque classe.
- Étude initiale de Polo, dont les valeurs de bilan et l'implantation sont validées mais l'intégration incomplète : `specs/noyau/calibrage-polo.md`.
- Spécifier les contrôles du moteur du monde avant de coder ou de présenter les bilans énergétiques comme des règles déjà simulées.

## 5. Sources

Aucune : JF a demandé des choix fictifs de conception sans source. Les calculs illustrent leurs conséquences et ne leur donnent pas le statut de valeurs réelles.
