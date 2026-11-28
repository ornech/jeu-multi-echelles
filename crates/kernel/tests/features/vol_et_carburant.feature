# language: fr
# Conventions : docs/decisions/2026-11-22-workflow-gherkin.md, section 9. Origine : specs/noyau/vol-et-carburant.md
# (validée par JF le 2026-11-28). Règles du vol, de la panne et de l'amarrage : docs/decisions/2026-11-28-vol-carburant-et-panne.md
# et docs/decisions/2026-11-28-arrivee-et-amarrage.md (DÉCISION DE CONCEPTION). Masses, poussée, vitesse d'éjection,
# réservoir et caissons : specs/noyau/calibrage-du-cargo-temoin.md (DÉCISION DE CONCEPTION, provisoire). Orbites : RÉEL
# (clé naifgenerickernels, a-verifier). Stations, stocks, prix, caisses et quantités de carburant des exemples : CHOIX
# FICTIF. Les résultats attendus sont calculés hors du noyau. Carburant et marchandises en kilogrammes, temps du monde
# en millisecondes, un tick par minute. Scénarios validés par JF
# le 2026-11-28 ; FL-S3 corrigée à sa demande : à la dérive, la destination reste programmable.

Fonctionnalité: Vol et carburant
  Un vaisseau programmé part, brûle son carburant au fil du vol, puis s'amarre à destination ou dérive à sec.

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

  Règle: Un vol brûle du carburant ; à l'arrivée, le vaisseau s'amarre automatiquement (FL-S1)
    # Validée par JF le 2026-11-28

    @simplification
    Exemple: En vol, le vaisseau a quitté le quai et son réservoir baisse
      Étant donné le réservoir de "Aube" rempli de 24000 kg
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Quand le carburant à bord de "Aube" est demandé au temps 1800000
      Alors le carburant demandé est 22529 kg, à 1 kg près
      Et "Aube" est en vol de "B1" vers "P1"
      Et la demande n'enregistre aucun fait

    @simplification
    Exemple: Un tick avant l'arrivée, le vaisseau vole encore
      Étant donné le réservoir de "Aube" rempli de 24000 kg
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Quand le monde avance jusqu'au tick 60
      Alors "Aube" est en vol de "B1" vers "P1"

    @simplification
    Exemple: Le vaisseau arrive et s'amarre au même tick
      Étant donné le réservoir de "Aube" rempli de 24000 kg
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Quand le monde avance jusqu'au tick 61
      Alors l'arrivée de "Aube" à "P1" est enregistrée au tick 61
      Et l'amarrage de "Aube" à "P1" est enregistré au tick 61
      Et "Aube" est à quai à "P1"
      Et le réservoir de "Aube" contient 21084 kg, à 1 kg près
      Et le carburant à bord et le carburant détruit de "Aube" totalisent 24000 kg

    @simplification
    Exemple: Chargé, le vaisseau brûle davantage
      Étant donné le réservoir de "Aube" rempli de 24000 kg
      Et à "B1" un stock de sucre de 228000
      Et 4 caissons de la soute de "Aube", chargés chacun de 10000 de sucre à "B1"
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Quand le monde avance jusqu'au tick 61
      Alors "Aube" est à quai à "P1"
      Et le réservoir de "Aube" contient 19696 kg, à 1 kg près
      Et la quantité totale de sucre est 228000

    @simplification
    Exemple: En vol, pas de plein
      Étant donné le réservoir de "Aube" rempli de 2028 kg
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Quand le plein de 1000 kg de "Aube" à "B1" est enregistré
      Alors le plein est refusé avec le motif "flight_not_moored_here"

  Règle: Un achat est reçu une fois le vaisseau amarré chez l'acheteuse (FL-S2)
    # Validée par JF le 2026-11-28

    Contexte:
      Étant donné le réservoir de "Aube" rempli de 24000 kg
      Et à "B1" un stock de sucre de 228000 affiché à 15 crédits
      Et à "P1" un stock de sucre de 5000 affiché à 20 crédits
      Et la caisse de "B1" ouverte avec 10000000 crédits
      Et la caisse de "P1" ouverte avec 10000000 crédits
      Et un caisson "C1" vide dans la soute de "Aube"
      Et l'achat par "P1" de 10000 de sucre à "B1" dans "C1" au prix de 15 crédits est enregistré
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²

    @simplification
    Exemple: L'acheteuse décharge sa marchandise après l'amarrage
      Étant donné le monde avancé jusqu'au tick 61
      Quand le déchargement de 10000 de sucre de "C1" à "P1" est enregistré
      Alors le stock de sucre à "P1" est 15000
      Et le caisson "C1" est vide
      Et la quantité totale de sucre est 233000

    @simplification
    Exemple: En vol, rien ne se décharge
      Quand le déchargement de 10000 de sucre de "C1" à "P1" est enregistré
      Alors le mouvement de cargaison est refusé avec le motif "cargo_not_docked"
      Et le stock de sucre à "P1" est 5000
      Et le caisson "C1" contient 10000 de sucre

  Règle: Avec trop peu de carburant, le vaisseau tombe en panne sèche et dérive en ligne droite (FL-S3)
    # Validée par JF le 2026-11-28

    @simplification
    Exemple: La panne a lieu en route et le vaisseau ne s'amarre pas
      Étant donné le réservoir de "Aube" rempli de 1000 kg
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Quand le monde avance jusqu'au tick 29
      Alors la panne sèche de "Aube" est enregistrée au tick 29, à l'heure 1684944 ms à 20 ms près
      Et la position à la panne est x = -11085316 m et y = -112147 m, à 500 m près
      Et la vitesse à la panne est x = 13066564 mm/s et y = 9323258 mm/s, à 1000 mm/s près
      Et le réservoir de "Aube" contient 0 kg
      Et "Aube" est à la dérive
      Et la destination programmée de "Aube" est "P1"

    @simplification
    Exemple: Une heure après la panne, le vaisseau a continué tout droit
      Étant donné le réservoir de "Aube" rempli de 1000 kg
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Et le monde avancé jusqu'au tick 200
      Quand la position de "Aube" est demandée au temps 5284945
      Alors la position est x = 35954316 m et y = 33451583 m, à 5000 m près
      Et "Aube" est à la dérive

    @simplification
    Plan du scénario: Au kilogramme près, le vaisseau arrive ou tombe en panne
      Étant donné le réservoir de "Aube" rempli de <plein> kg
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Quand le monde avance jusqu'au tick 61
      Alors "Aube" est <état>
      Et le réservoir de "Aube" contient 0 kg

      Exemples:
        | plein | état         |
        | 2158  | à quai à "P1" |
        | 2130  | à la dérive   |

    @simplification
    Exemple: À la dérive, la destination se programme et la route ne change pas
      Étant donné le réservoir de "Aube" rempli de 1000 kg
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Et le monde avancé jusqu'au tick 29
      Quand la destination "B1" est programmée pour "Aube" à 9810 mm/s²
      Alors la destination programmée de "Aube" est "B1"
      Et "Aube" est à la dérive
      Et au temps 5284945, la position de "Aube" est x = 35954316 m et y = 33451583 m, à 5000 m près

    @simplification
    Exemple: À la dérive, une accélération hors des bornes reste refusée
      Étant donné le réservoir de "Aube" rempli de 1000 kg
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Et le monde avancé jusqu'au tick 29
      Quand la destination "B1" est programmée pour "Aube" à 9811 mm/s²
      Alors la programmation est refusée avec le motif "flight_acceleration_too_high"
      Et la destination programmée de "Aube" est "P1"

  Règle: Un départ impossible est refusé (FL-S4)
    # Validée par JF le 2026-11-28

    Contexte:
      Étant donné le réservoir de "Aube" rempli de 24000 kg

    @simplification
    Exemple: L'accélération maximale est acceptée
      Quand la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Alors "Aube" est en vol de "B1" vers "P1"

    @simplification
    Plan du scénario: Une accélération hors des bornes est refusée
      Quand la destination "P1" est programmée pour "Aube" à <accélération> mm/s²
      Alors la programmation est refusée avec le motif "<motif>"
      Et "Aube" est à quai à "B1"
      Et le réservoir de "Aube" contient 24000 kg

      Exemples:
        | accélération | motif                        |
        | 0            | flight_bad_acceleration      |
        | 9811         | flight_acceleration_too_high |

    @simplification
    Exemple: En vol, la destination ne change pas
      Étant donné la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Quand la destination "B1" est programmée pour "Aube" à 9810 mm/s²
      Alors la programmation est refusée avec le motif "flight_not_moored"
      Et "Aube" est en vol de "B1" vers "P1"

  Règle: Le plein à quai remplit le réservoir sans dépasser sa capacité (FL-S5)
    # Validée par JF le 2026-11-28

    Contexte:
      Étant donné le réservoir de "Aube" rempli de 2000 kg

    @simplification
    Exemple: Le plein va jusqu'à la capacité
      Quand le plein de 22000 kg de "Aube" à "B1" est enregistré
      Alors le réservoir de "Aube" contient 24000 kg

    @simplification
    Plan du scénario: Un plein nul ou trop grand est refusé
      Quand le plein de <quantité> kg de "Aube" à "B1" est enregistré
      Alors le plein est refusé avec le motif "flight_bad_quantity"
      Et le réservoir de "Aube" contient 2000 kg

      Exemples:
        | quantité |
        | 0        |
        | 22001    |

    @simplification
    Exemple: Un vaisseau absent de la station n'y fait pas le plein
      Quand le plein de 1000 kg de "Aube" à "P1" est enregistré
      Alors le plein est refusé avec le motif "flight_not_moored_here"
      Et le réservoir de "Aube" contient 2000 kg

  Règle: À réservoir vide, la destination se programme et le vaisseau ne bouge pas (FL-S6)
    # Validée par JF le 2026-11-28

    @simplification
    Exemple: La destination est programmée et le vaisseau reste à quai
      Étant donné le réservoir de "Aube" rempli de 0 kg
      Quand la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Alors la destination programmée de "Aube" est "P1"
      Et "Aube" est à quai à "B1"

    @simplification
    Exemple: Un plein ne le fait pas partir
      Étant donné le réservoir de "Aube" rempli de 0 kg
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Et le plein de 24000 kg de "Aube" à "B1" est enregistré
      Quand le monde avance jusqu'au tick 61
      Alors "Aube" est à quai à "B1"
      Et le réservoir de "Aube" contient 24000 kg

    @simplification
    Exemple: Même à sec, une accélération hors des bornes est refusée
      Étant donné le réservoir de "Aube" rempli de 0 kg
      Quand la destination "P1" est programmée pour "Aube" à 9811 mm/s²
      Alors la programmation est refusée avec le motif "flight_acceleration_too_high"
