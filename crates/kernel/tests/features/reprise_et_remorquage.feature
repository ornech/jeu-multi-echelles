# language: fr
# Conventions : docs/decisions/2026-11-22-workflow-gherkin.md, section 9. Origine : specs/noyau/reprise-et-remorquage.md et
# docs/decisions/2026-11-29-deroulement-du-secours.md (DÉCISION DE CONCEPTION). Corps, stations et modules : ceux de
# vol_et_carburant.feature. Quantités de carburant : CHOIX FICTIF. Les résultats attendus sont calculés hors du noyau.
# Carburant en kilogrammes, temps du monde en millisecondes, un tick par minute. Scénarios validés par Claude sur
# délégation de JF du 2026-11-29 ; la marque de validation de JF reste à poser.

Fonctionnalité: Reprise de vol et remorquage
  Un vaisseau à la dérive reprend son vol, reçoit du carburant d'un vaisseau à couple ou en est remorqué.

  Contexte:
    Étant donné ces propriétés de modules
      | propriété          | unité                  | agrégation | exigée |
      | mass               | unit.kilogram          | somme      | oui    |
      | thrust             | unit.newton            | somme      | non    |
      | exhaust_velocity   | unit.metre_per_second  | minimum    | non    |
      | fuel_capacity      | unit.kilogram          | somme      | non    |
      | container_slots    | unit.container         | somme      | non    |
      | container_capacity | unit.kilogram          | minimum    | non    |
    Et ces modules de vaisseau avec leurs valeurs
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
    Et un vaisseau "Secours" amarré à "B1" avec ces modules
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

  Règle: Un vaisseau à la dérive qui a du carburant reprend son vol (RT-S1)
    # Validée par JF le 2026-11-29

    Contexte:
      Étant donné le réservoir de "Aube" rempli de 24000 kg
      Et le réservoir de "Secours" rempli de 24000 kg
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Et le monde avancé jusqu'au tick 10
      Et la propulsion de "Aube" coupée
      Et le monde avancé jusqu'au tick 20

    @simplification
    Exemple: Le vaisseau repart vers la station choisie
      Quand la reprise de vol de "Aube" vers "B1" à 9810 mm/s² est programmée
      Et le monde avance jusqu'au tick 57
      Alors "Aube" vole vers "B1"
      Et la destination programmée de "Aube" est "B1"

    @simplification
    Exemple: Le vaisseau arrive et s'amarre comme après tout vol
      Étant donné la reprise de vol de "Aube" vers "B1" à 9810 mm/s² programmée
      Quand le monde avance jusqu'au tick 58
      Alors "Aube" est à quai à "B1"
      Et le réservoir de "Aube" contient 21668 kg, à 1 kg près

    @simplification
    Exemple: Un vaisseau à quai n'a pas de vol à reprendre
      Quand la reprise de vol de "Secours" vers "P1" à 9810 mm/s² est programmée
      Alors la reprise est refusée avec le motif "flight_not_adrift"

  Règle: Un vaisseau à couple transfère du carburant, et chacun repart (RT-S2)
    # Validée par JF le 2026-11-29

    Contexte:
      Étant donné le réservoir de "Aube" rempli de 1000 kg
      Et le réservoir de "Secours" rempli de 24000 kg
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Et le monde avancé jusqu'au tick 30
      Et le rendez-vous de "Secours" avec "Aube" à 9810 mm/s² programmé
      Et le monde avancé jusqu'au tick 118

    @simplification
    Exemple: Le carburant passe d'un réservoir à l'autre
      Quand 8000 kg de carburant sont transférés de "Secours" à "Aube"
      Alors le réservoir de "Aube" contient 8000 kg
      Et le réservoir de "Secours" contient 11873 kg, à 1 kg près

    @simplification
    Exemple: Le vaisseau ravitaillé repart et le donneur, laissé seul, dérive
      Étant donné 8000 kg de carburant transférés de "Secours" à "Aube"
      Quand la reprise de vol de "Aube" vers "B1" à 9810 mm/s² est programmée
      Alors "Aube" vole vers "B1"
      Et "Secours" est à la dérive

    @simplification
    Exemple: Les deux vaisseaux rentrent à la station
      Étant donné 8000 kg de carburant transférés de "Secours" à "Aube"
      Et la reprise de vol de "Aube" vers "B1" à 9810 mm/s² programmée
      Et la reprise de vol de "Secours" vers "B1" à 9810 mm/s² programmée
      Quand le monde avance jusqu'au tick 259
      Alors "Aube" est à quai à "B1"
      Et "Secours" est à quai à "B1"
      Et le réservoir de "Aube" contient 2597 kg, à 1 kg près
      Et le réservoir de "Secours" contient 6162 kg, à 1 kg près

    @simplification
    Exemple: Un donneur ne transfère pas plus qu'il n'a
      Quand 20000 kg de carburant sont transférés de "Secours" à "Aube"
      Alors le transfert est refusé avec le motif "flight_bad_quantity"

    @simplification
    Exemple: Le carburant ne passe que d'un vaisseau à couple vers sa cible
      Quand 100 kg de carburant sont transférés de "Aube" à "Secours"
      Alors le transfert est refusé avec le motif "flight_not_alongside"

  Règle: Un vaisseau à couple remorque sa cible jusqu'à une station (RT-S3)
    # Validée par JF le 2026-11-29

    Contexte:
      Étant donné le réservoir de "Aube" rempli de 24000 kg
      Et le réservoir de "Secours" rempli de 24000 kg
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Et le monde avancé jusqu'au tick 10
      Et la propulsion de "Aube" coupée
      Et le monde avancé jusqu'au tick 20
      Et le rendez-vous de "Secours" avec "Aube" à 9810 mm/s² programmé
      Et le monde avancé jusqu'au tick 60

    @simplification
    Exemple: Le remorqueur emmène sa cible
      Quand le remorquage de "Aube" par "Secours" vers "B1" à 7000 mm/s² est programmé
      Et le monde avance jusqu'au tick 70
      Alors "Secours" vole vers "B1"
      Et "Aube" est remorqué par "Secours"
      Et au temps 4200000, la position de "Aube" est x = -4122100 m et y = 1615992 m, à 500 m près

    @simplification
    Exemple: À l'arrivée les deux vaisseaux sont amarrés
      Étant donné le remorquage de "Aube" par "Secours" vers "B1" à 7000 mm/s² programmé
      Quand le monde avance jusqu'au tick 132
      Alors "Secours" est à quai à "B1"
      Et "Aube" est à quai à "B1"
      Et le réservoir de "Secours" contient 17263 kg, à 1 kg près
      Et le réservoir de "Aube" contient 23507 kg, à 1 kg près

    @simplification
    Exemple: La masse des deux vaisseaux borne l'accélération
      Quand le remorquage de "Aube" par "Secours" vers "B1" à 7500 mm/s² est programmé
      Alors le remorquage est refusé avec le motif "flight_acceleration_too_high"

    @simplification
    Exemple: Seul le vaisseau à couple remorque
      Quand le remorquage de "Secours" par "Aube" vers "B1" à 7000 mm/s² est programmé
      Alors le remorquage est refusé avec le motif "flight_not_alongside"
