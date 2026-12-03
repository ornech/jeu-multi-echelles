# Étude de calibrage du Polo

- Statut : valeurs des sections 2 à 4 et implantation à l'étude validées par JF le 2026-12-02 ; mise en données provisoire autorisée avant vérification complète
- Date : 2026-12-02
- Porte visée : G3
- Origine : demande de JF de poursuivre les fiches et bilans nécessaires aux affectations de propulsion
- Cadre : `specs/noyau/classes-du-monde-de-depart.md`, `specs/noyau/gamme-de-propulsion.md`, `docs/decisions/2026-12-02-architecture-electrique-vaisseau.md`

## 1. Objet

Préparer une configuration du Polo, cargo léger capable d'accueillir six membres et équipé des deux PF-M validés. Polo reste une classe distincte du cargo témoin. JF autorise la mise en données provisoire sans attendre que la faisabilité soit démontrée ; les fiches de la classe, du préréglage et du radiateur sont dans `data/catalogue/`, sans modifier les vaisseaux existants. Cette étude ne définit pas de comportement simulé.

JF valide la reprise provisoire des dimensions, du plan et des emplacements du cargo témoin, avec un équipage de 1 à 6 personnes et le radiateur de Polo. L'adaptation effective des espaces à six personnes reste à vérifier.

Les valeurs nouvelles des sections 2 à 4 sont des **CHOIX FICTIFS validés par JF**, sans source, provisoires ; elles devront être remplacées après un calibrage complet des équipements, des masses et des échanges thermiques. Les hypothèses ci-dessous ne démontrent pas la faisabilité de leur fabrication.

## 2. Bilan de masse

Pour une première estimation seulement, reprendre les masses et équipements du cargo témoin (`specs/noyau/calibrage-du-cargo-temoin.md`), sauf son radiateur, remplacé par un radiateur de **40 000 kg**, y compris ses mécanismes et fluides. La masse de référence sans chargement ni carburant passe ainsi de 60 000 à **92 000 kg**. La capacité du réservoir reste celle du cargo témoin.

| Charge au départ | Masse, kg | Statut |
| --- | ---: | --- |
| Vaisseau équipé, réservoir vide | 92 000 | Calcul sur hypothèses validées |
| Matière de propulsion | 24 000 | Reprise provisoire du cargo témoin |
| Six membres et leurs effets | 600 | CHOIX FICTIF |
| Réserves supplémentaires | 400 | CHOIX FICTIF |
| Marchandises, au maximum pour ce bilan | 39 000 | CHOIX FICTIF |
| **Total** | **156 000** | Calcul |

La masse des six membres et des réserves est comptée ici en plus de la masse du vaisseau ; aucun espace de vie supplémentaire n'est réputé gratuit. Les volumes, l'aménagement et la masse effective des installations pour six personnes restent à définir. Les marchandises sont réparties dans les quatre caissons, sans dépasser la capacité de chacun.

À pleine poussée, l'accélération initiale vaut environ **7,80 m/s²**, soit **0,795 g**. Après consommation de matière, la poussée doit être réduite si nécessaire pour respecter la limite continue de 1 g. Dans l'approximation d'une fusée idéale et si toute la matière du réservoir est utilisable pour le jet, la variation totale de vitesse est d'environ **167 km/s** ; aucune réserve de trajet n'est comprise.

À pleine poussée constante, le débit des deux propulseurs viderait le réservoir en environ **5,48 heures**. C'est une borne idéale, sans réserve ni consommation de matière distincte pour le réacteur ; ce n'est pas une autonomie de voyage établie.

## 3. Bilan énergétique illustratif

Les valeurs de cette section sont des **CHOIX FICTIFS validés**, pas des propriétés déjà disponibles dans le catalogue. Le réacteur délivre une puissance totale de **640 GW**. Une branche alimente directement la propulsion ; une autre alimente le générateur et le bus, conformément à l'architecture électrique acceptée. À pleine poussée, pour l'estimation :

| Flux | Puissance, GW |
| --- | ---: |
| Énergie cinétique des deux jets | 608,22 |
| Chaleur issue de la branche propulsion | 29,78 |
| Entrée du générateur | 2 |
| **Total fourni par le réacteur** | **640** |

Le générateur transformerait ses 2 GW d'entrée en **1 GW électrique** et **1 GW de chaleur**. Si tout le courant fourni au bus finit en chaleur à bord, la chaleur totale à évacuer serait **31,78 GW**. Il s'agit d'une hypothèse de bilan à pleine charge, non d'une consommation réelle des équipements ni d'une règle de répartition de puissance. La batterie, le bus de secours, les charges et leurs priorités ne sont pas calibrés.

Chaque seconde, les 640 GW correspondent à 640 GJ et à environ **7,12 mg d'équivalent masse**. Cela ne détermine ni le combustible ni la quantité de matière qui doit réagir : ils dépendent de la réaction et de son rendement. Aucun apport de matière ou d'énergie n'est supposé gratuit.

## 4. Contrôle thermique idéal

Hypothèses validées pour ce contrôle idéal : surface émissive de **8 000 m²**, température uniforme de **3 000 K**, émissivité de **0,9**, rayonnement vers un fond à 0 K, sans obstruction ni apport solaire. La surface est comptée une fois par face émettrice ; elle n'est pas nécessairement la surface projetée.

Avec la loi de Stefan-Boltzmann, le radiateur idéal émettrait environ **33,07 GW**, soit davantage que les 31,78 GW de l'estimation. Les 40 tonnes correspondent à **5 kg par m² de surface émissive**, mécanismes et fluides compris.

Ce seul calcul ne prouve pas qu'un tel radiateur puisse être fabriqué ou installé : matériau à 3 000 K, circulation du fluide, gradients, résistance, protection, déploiement, ombrage et apports extérieurs restent à étudier. Le bilan ne tient pas non plus compte des variations de puissance ou des pannes.

La marge idéale est d'environ **1,29 GW**. À température et émissivité uniformes, il faut conserver au moins **96,10 %** de la puissance idéale après réduction nette par l'environnement ; ou, sans autre perte ni apport, une température uniforme d'au moins **2 970,3 K**. Une perte nette de 5 % suffirait à rendre ce bilan insuffisant. Il faut donc vérifier les conditions réelles d'orientation, d'ombrage et d'apports avant de retenir la configuration.

### Implantation à l'étude

L'implantation retenue à l'étude, **CHOIX FICTIF validé**, répartit la surface en quatre panneaux de **25 m × 40 m**, émettant sur leurs deux faces. Deux panneaux seraient disposés de chaque côté de la coque : leur longueur cumulée serait de 50 m par côté et leur déploiement atteindrait 40 m de chaque côté. Leurs mécanismes et fluides seraient compris dans la masse du radiateur déjà retenue.

Cette géométrie donne bien la surface émissive de l'hypothèse, mais elle ne garantit pas que les deux faces voient librement l'espace. Ses dimensions repliées, sa tenue sous poussée, la protection de l'équipage contre le rayonnement et les échanges avec la coque restent à démontrer ; la fiche de classe ne peut pas encore l'intégrer comme équipement vérifié.

Un contrôle illustratif prend une coque rectangulaire aux dimensions du cargo témoin (`data/catalogue/vaisseaux/light_freighter.json`), les panneaux dans son plan médian, leurs bords intérieurs contre les flancs et leurs deux panneaux successifs centrés sur la longueur. La coque est supposée opaque et absorbante, et les panneaux rayonnent de façon diffuse. Une intégration numérique du facteur de vue vers les deux flancs donne environ **7,7 %** de rayonnement intercepté, pour des pas de calcul de 1 m à 0,33 m.

Dans cette seule géométrie idéalisée, les panneaux émettraient directement vers l'espace environ **30,5 GW**, moins que les 31,78 GW à évacuer. La coque intercepterait le reste : sa propre réémission et ses autres échanges ne sont pas calculés. Ce résultat ne démontre pas l'échec de toutes les implantations, mais interdit de considérer la surface des panneaux comme entièrement exposée sans vérification.

Variante **validée par JF** : éloigner de **8 m** du flanc le bord intérieur de chaque panneau, sans changer sa taille ni sa température. Avec la même coque témoin et les mêmes hypothèses, le facteur de vue vers les flancs descend à environ **2,27 %** ; l'émission directe vers l'espace atteint environ **32,32 GW**. Les supports et conduites occupent l'intervalle, mais leur ombrage n'est pas compté dans ce calcul.

La marge directe n'est alors que d'environ **0,54 GW**. La tenue et la masse des supports et conduites, le rangement, l'ombrage résiduel, les apports extérieurs et le rayonnement intercepté par la coque restent à vérifier. Cette variante ne constitue donc pas encore une fiche techniquement démontrée.

En conservant les hypothèses géométriques de ce contrôle, une perte supplémentaire de **1,67 %** de l'émission directe épuiserait la marge, sans apport compensateur. Sans autre perte ni apport, la température uniforme minimale serait d'environ **2 987,4 K**. Ces seuils ne remplacent pas un bilan complet : la chaleur reçue par la coque et son éventuelle réémission doivent aussi être comptées.

La masse totale du radiateur impose par ailleurs une charge inertielle d'environ **312 kN** à l'accélération initiale du Polo chargé, et de **392 kN** à 1 g. Ce sont des efforts globaux, pas un dimensionnement des attaches : leur répartition, la flexion, les vibrations et les sollicitations des conduites restent à calculer.

## 5. Reste à définir et vérifier

- Vérifier les dimensions, le plan et les emplacements provisoires, les volumes et masses nécessaires aux six membres, ainsi que les autres équipements de sa dotation.
- Décrire la source d'énergie fictive et la matière consommée, sans création d'énergie ou de matière ; préciser les réservoirs nécessaires et leur masse. Les chiffres ci-dessus ne suffisent pas à établir l'autonomie du réacteur.
- Définir le réacteur, le générateur, le radiateur et leur couplage ; vérifier leur masse, leur intégration et leur bilan dans l'ensemble des régimes.
- Faire valider les caractéristiques encore à définir et les scénarios nécessaires avant tout code ; ne pas présenter ces contrôles comme déjà simulés.

## 6. Sources

Aucune : JF a demandé des choix fictifs de conception sans source. Les calculs sont des contrôles idéalisés, pas des valeurs réelles mesurées.
