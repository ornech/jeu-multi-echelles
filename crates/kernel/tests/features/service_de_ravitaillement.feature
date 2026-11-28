# language: fr
# Conventions : docs/decisions/2026-11-22-workflow-gherkin.md, section 9. Origine : specs/noyau/service-de-ravitaillement.md,
# specs/regles/depart-de-ravitaillement.md et specs/regles/quantite-d-un-caisson.md (validées par JF le 2026-11-28).
# Règles sans source : sourçage écarté par JF le 2026-11-28 (docs/decisions/2026-11-28-choix-du-transport.md) ; seuil de
# départ de 10000 kg : DÉCISION DE CONCEPTION, provisoire. Orbites : RÉEL (clé naifgenerickernels, a-verifier). Masses,
# poussée, vitesse d'éjection, réservoir et caissons : specs/noyau/calibrage-du-cargo-temoin.md (DÉCISION DE CONCEPTION,
# provisoire). Stations, stocks, consommations, prix et caisses des exemples : CHOIX FICTIF. Les quantités et les ticks
# attendus sont calculés hors du noyau. Chaque station consomme une période à l'échéance du tick 1 ; la réserve normale
# vaut la consommation par période multipliée par la couverture. Marchandises et carburant en kilogrammes, prix en
# crédits par kilogramme, un tick par minute. Scénarios validés par JF le 2026-11-28.

Fonctionnalité: Service de ravitaillement
  Un cargo conduit par un personnage non joueur fait circuler sans joueur les marchandises entre deux stations.

  Contexte:
    Étant donné ces propriétés de modules
      | propriété          | unité                  | agrégation | exigée |
      | mass               | unit.kilogram          | somme      | oui    |
      | thrust             | unit.newton            | somme      | non    |
      | exhaust_velocity   | unit.metre_per_second  | minimum    | non    |
      | fuel_capacity      | unit.kilogram          | somme      | non    |
      | container_slots    | unit.container         | somme      | non    |
      | container_capacity | unit.kilogram          | minimum    | non    |
    Et ces modèles d'équipement avec leurs valeurs
      | modèle          | mass  | thrust | exhaust_velocity | fuel_capacity | container_slots | container_capacity |
      | hull            | 15000 |        |                  |               |                 |                    |
      | fusion_reactor  | 15000 |        |                  |               |                 |                    |
      | thruster        | 4000  | 608220 | 1000000          |               |                 |                    |
      | radiator        | 8000  |        |                  |               |                 |                    |
      | hold            | 3500  |        |                  |               | 4               | 10000              |
      | generator       | 3000  |        |                  |               |                 |                    |
      | recycler        | 2000  |        |                  |               |                 |                    |
      | fuel_tank       | 2000  |        |                  | 24000         |                 |                    |
      | infirmary       | 1500  |        |                  |               |                 |                    |
      | airlock_control | 1000  |        |                  |               |                 |                    |
      | flight_computer | 500   |        |                  |               |                 |                    |
      | antenna         | 500   |        |                  |               |                 |                    |
    Et ces corps célestes
      | corps  | corps central | rayon d'orbite (m) | mouvement moyen (ndeg/jour) | phase initiale (ndeg) |
      | mars   |               |                    |                             |                       |
      | phobos | mars          | 9378562            | 1127970594380               | 42245105582           |
      | deimos | mars          | 23458413           | 285137431840                | 197050705314          |
    Et une station "B1" rattachée à "deimos"
    Et une station "P1" rattachée à "phobos"
    Et un vaisseau "Aube" amarré à "B1" avec ces modules
      | modèle          | quantité |
      | hull            | 1        |
      | fusion_reactor  | 1        |
      | thruster        | 2        |
      | radiator        | 1        |
      | hold            | 1        |
      | generator       | 1        |
      | recycler        | 1        |
      | fuel_tank       | 1        |
      | infirmary       | 1        |
      | airlock_control | 1        |
      | flight_computer | 1        |
      | antenna         | 1        |
    Et la limite de vol de 9810 mm/s²
    Et 4 caissons vides dans la soute de "Aube"

  Règle: Un porteur charge quand l'autre station manque d'au moins le seuil, tous biens réunis (RS-S1)
    # Validée par JF le 2026-11-28

    Contexte:
      Étant donné le réservoir de "Aube" rempli de 24000 kg
      Et la caisse de "B1" ouverte avec 10000000 crédits
      Et la caisse de "P1" ouverte avec 10000000 crédits
      Et le service de ravitaillement de "Aube" entre "B1" et "P1", à 9810 mm/s² et 15 minutes par caisson

    @simplification
    Exemple: Deux manques réunis atteignent le seuil
      Étant donné ces marchés, de couverture 4, à échéance au tick 1
        | station | bien    | stock | consommation | prix |
        | B1      | sucre   | 85000 | 5000         | 15   |
        | B1      | textile | 85000 | 5000         | 15   |
        | P1      | sucre   | 19000 | 5000         | 15   |
        | P1      | textile | 21000 | 5000         | 15   |
      Quand le monde avance jusqu'au tick 31
      Alors "Aube" décide de charger au tick 1
      Et le caisson "C1" contient 6000 de sucre
      Et le caisson "C2" contient 4000 de textile
      Et "Aube" est en vol de "B1" vers "P1"

    @simplification
    Exemple: Sous le seuil, le porteur attend
      Étant donné ces marchés, de couverture 4, à échéance au tick 1
        | station | bien    | stock | consommation | prix |
        | B1      | sucre   | 85000 | 5000         | 15   |
        | B1      | textile | 85000 | 5000         | 15   |
        | P1      | sucre   | 19000 | 5000         | 15   |
        | P1      | textile | 21001 | 5000         | 15   |
      Quand le monde avance jusqu'au tick 200
      Alors "Aube" décide d'attendre au tick 1
      Et aucun achat n'est enregistré
      Et "Aube" est à quai à "B1"

  Règle: Un porteur va à vide chercher la marchandise quand elle est à l'autre station (RS-S2)
    # Validée par JF le 2026-11-28

    Contexte:
      Étant donné le réservoir de "Aube" rempli de 24000 kg
      Et la caisse de "B1" ouverte avec 10000000 crédits
      Et la caisse de "P1" ouverte avec 10000000 crédits
      Et le service de ravitaillement de "Aube" entre "B1" et "P1", à 9810 mm/s² et 15 minutes par caisson

    @simplification
    Exemple: Rien à prendre ici, assez à prendre là-bas : il part à vide
      Étant donné ces marchés, de couverture 4, à échéance au tick 1
        | station | bien  | stock | consommation | prix |
        | B1      | sucre | 15000 | 5000         | 15   |
        | P1      | sucre | 85000 | 5000         | 15   |
      Quand le monde avance jusqu'au tick 1
      Alors "Aube" décide d'aller à vide au tick 1
      Et "Aube" est en vol de "B1" vers "P1"
      Et aucun achat n'est enregistré

    @simplification
    Exemple: Arrivé à vide, il charge pour la station qu'il vient de quitter
      Étant donné ces marchés, de couverture 4, à échéance au tick 1
        | station | bien  | stock | consommation | prix |
        | B1      | sucre | 15000 | 5000         | 15   |
        | P1      | sucre | 85000 | 5000         | 15   |
      Quand le monde avance jusqu'au tick 76
      Alors le caisson "C1" contient 10000 de sucre
      Et le contenu du caisson "C1" appartient à "B1"
      Et "Aube" est en vol de "P1" vers "B1"

    @simplification
    Exemple: Sous le seuil là-bas aussi, il reste à quai
      Étant donné ces marchés, de couverture 4, à échéance au tick 1
        | station | bien  | stock | consommation | prix |
        | B1      | sucre | 15001 | 5000         | 15   |
        | P1      | sucre | 85000 | 5000         | 15   |
      Quand le monde avance jusqu'au tick 200
      Alors "Aube" décide d'attendre au tick 1
      Et "Aube" est à quai à "B1"

  Règle: Chaque caisson reçoit le bien qui manque le plus, sans entamer la réserve de la vendeuse (RS-S3)
    # Validée par JF le 2026-11-28

    Contexte:
      Étant donné le réservoir de "Aube" rempli de 24000 kg
      Et la caisse de "B1" ouverte avec 10000000 crédits
      Et la caisse de "P1" ouverte avec 10000000 crédits
      Et le service de ravitaillement de "Aube" entre "B1" et "P1", à 9810 mm/s² et 15 minutes par caisson

    @simplification
    Exemple: Le bien qui manque le plus passe d'abord, le surplus limite l'autre
      Étant donné ces marchés, de couverture 4, à échéance au tick 1
        | station | bien    | stock | consommation | prix |
        | B1      | sucre   | 85000 | 5000         | 15   |
        | B1      | textile | 28000 | 5000         | 15   |
        | P1      | sucre   | 10000 | 5000         | 15   |
        | P1      | textile | 17000 | 5000         | 15   |
      Quand le monde avance jusqu'au tick 46
      Alors le caisson "C1" contient 10000 de sucre
      Et le caisson "C2" contient 3000 de textile
      Et le caisson "C3" contient 5000 de sucre
      Et le caisson "C4" est vide
      Et le stock de textile à "B1" est 20000
      Et le stock de sucre à "B1" est 65000
      Et "Aube" est en vol de "B1" vers "P1"

    @simplification
    Exemple: Une vendeuse sans surplus d'un bien n'en cède rien
      Étant donné ces marchés, de couverture 4, à échéance au tick 1
        | station | bien    | stock | consommation | prix |
        | B1      | sucre   | 85000 | 5000         | 15   |
        | B1      | textile | 25000 | 5000         | 15   |
        | P1      | sucre   | 10000 | 5000         | 15   |
        | P1      | textile | 17000 | 5000         | 15   |
      Quand le monde avance jusqu'au tick 31
      Alors le caisson "C1" contient 10000 de sucre
      Et le caisson "C2" contient 5000 de sucre
      Et le caisson "C3" est vide
      Et le stock de textile à "B1" est 20000

  Règle: Un porteur ne charge que ce que l'acheteuse peut payer, et part chercher des recettes pour elle si elle ne peut rien payer (RS-S4)
    # Validée par JF le 2026-11-28

    Contexte:
      Étant donné le réservoir de "Aube" rempli de 24000 kg

    @simplification
    Exemple: La caisse limite le chargement
      Étant donné la caisse de "B1" ouverte avec 10000000 crédits
      Et la caisse de "P1" ouverte avec 180000 crédits
      Et le service de ravitaillement de "Aube" entre "B1" et "P1", à 9810 mm/s² et 15 minutes par caisson
      Et ces marchés, de couverture 4, à échéance au tick 1
        | station | bien  | stock  | consommation | prix |
        | B1      | sucre | 250000 | 10000        | 15   |
        | P1      | sucre | 25000  | 10000        | 15   |
      Quand le monde avance jusqu'au tick 31
      Alors le caisson "C1" contient 10000 de sucre
      Et le caisson "C2" contient 2000 de sucre
      Et le caisson "C3" est vide
      Et la caisse de "P1" contient 0 crédits
      Et la caisse de "B1" contient 10180000 crédits
      Et "Aube" est en vol de "B1" vers "P1"

    @simplification
    Exemple: Sans argent chez l'acheteuse, il va chercher ce que l'autre station peut lui acheter
      Étant donné la caisse de "B1" ouverte avec 10000000 crédits
      Et la caisse de "P1" ouverte avec 0 crédits
      Et le service de ravitaillement de "Aube" entre "B1" et "P1", à 9810 mm/s² et 15 minutes par caisson
      Et ces marchés, de couverture 4, à échéance au tick 1
        | station | bien    | stock | consommation | prix |
        | B1      | sucre   | 85000 | 5000         | 15   |
        | B1      | textile | 15000 | 5000         | 15   |
        | P1      | sucre   | 10000 | 5000         | 15   |
        | P1      | textile | 85000 | 5000         | 15   |
      Quand le monde avance jusqu'au tick 1
      Alors "Aube" décide d'aller à vide au tick 1
      Et "Aube" est en vol de "B1" vers "P1"
      Et aucun achat n'est enregistré

    @simplification
    Exemple: Les deux caisses vides, il attend
      Étant donné la caisse de "B1" ouverte avec 0 crédits
      Et la caisse de "P1" ouverte avec 0 crédits
      Et le service de ravitaillement de "Aube" entre "B1" et "P1", à 9810 mm/s² et 15 minutes par caisson
      Et ces marchés, de couverture 4, à échéance au tick 1
        | station | bien    | stock | consommation | prix |
        | B1      | sucre   | 85000 | 5000         | 15   |
        | B1      | textile | 15000 | 5000         | 15   |
        | P1      | sucre   | 10000 | 5000         | 15   |
        | P1      | textile | 85000 | 5000         | 15   |
      Quand le monde avance jusqu'au tick 200
      Alors "Aube" décide d'attendre au tick 1
      Et aucun achat n'est enregistré
      Et "Aube" est à quai à "B1"

  Règle: À l'arrivée, la marchandise entre dans le stock de l'acheteuse, caisson par caisson (RS-S5)
    # Validée par JF le 2026-11-28

    Contexte:
      Étant donné le réservoir de "Aube" rempli de 24000 kg
      Et la caisse de "B1" ouverte avec 10000000 crédits
      Et la caisse de "P1" ouverte avec 10000000 crédits
      Et le service de ravitaillement de "Aube" entre "B1" et "P1", à 9810 mm/s² et 15 minutes par caisson
      Et ces marchés, de couverture 4, à échéance au tick 1
        | station | bien  | stock | consommation | prix |
        | B1      | sucre | 85000 | 5000         | 15   |
        | P1      | sucre | 10000 | 5000         | 15   |

    @simplification
    Exemple: Rien n'entre en stock avant la fin du premier déchargement
      Quand le monde avance jusqu'au tick 104
      Alors "Aube" est à quai à "P1"
      Et le stock de sucre à "P1" est 5000
      Et le caisson "C1" contient 10000 de sucre

    @simplification
    Exemple: Le premier caisson est déchargé, le second attend
      Quand le monde avance jusqu'au tick 105
      Alors le stock de sucre à "P1" est 15000
      Et le caisson "C1" est vide
      Et le caisson "C2" contient 5000 de sucre

    @simplification
    Exemple: Le second caisson suit, sans marchandise perdue
      Quand le monde avance jusqu'au tick 120
      Alors le stock de sucre à "P1" est 20000
      Et le caisson "C2" est vide
      Et la quantité totale de sucre est 85000

  Règle: Un porteur fait le plein et repart sans intervention (RS-S6)
    # Validée par JF le 2026-11-28

    Contexte:
      Étant donné le réservoir de "Aube" rempli de 5000 kg
      Et la caisse de "B1" ouverte avec 10000000 crédits
      Et la caisse de "P1" ouverte avec 10000000 crédits
      Et le service de ravitaillement de "Aube" entre "B1" et "P1", à 9810 mm/s² et 15 minutes par caisson

    @simplification
    Exemple: Le plein est fait au départ
      Étant donné ces marchés, de couverture 4, à échéance au tick 1
        | station | bien  | stock | consommation | prix |
        | B1      | sucre | 85000 | 5000         | 15   |
        | P1      | sucre | 15000 | 5000         | 15   |
      Quand le monde avance jusqu'au tick 16
      Alors "Aube" est en vol de "B1" vers "P1"
      Et le réservoir de "Aube" contient 24000 kg

    @simplification
    Exemple: Après la livraison, il rapporte l'autre marchandise
      Étant donné ces marchés, de couverture 4, à échéance au tick 1
        | station | bien    | stock | consommation | prix |
        | B1      | sucre   | 85000 | 5000         | 15   |
        | B1      | textile | 15000 | 5000         | 15   |
        | P1      | sucre   | 15000 | 5000         | 15   |
        | P1      | textile | 85000 | 5000         | 15   |
      Quand le monde avance jusqu'au tick 173
      Alors le stock de sucre à "P1" est 20000
      Et le stock de textile à "B1" est 20000
      Et "Aube" est à quai à "B1"

    @simplification
    Exemple: Sans rien à transporter, il reste à quai sans faire le plein
      Étant donné ces marchés, de couverture 4, à échéance au tick 1
        | station | bien  | stock | consommation | prix |
        | B1      | sucre | 25000 | 5000         | 15   |
        | P1      | sucre | 25000 | 5000         | 15   |
      Quand le monde avance jusqu'au tick 200
      Alors "Aube" est à quai à "B1"
      Et le réservoir de "Aube" contient 5000 kg
