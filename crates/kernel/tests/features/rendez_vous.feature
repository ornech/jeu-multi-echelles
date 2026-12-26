# language: fr
# Conventions : docs/decisions/2026-11-22-workflow-gherkin.md, section 9. Origine : specs/noyau/rendez-vous.md,
# docs/decisions/2026-11-29-secours-payant.md et docs/decisions/2026-11-28-vol-carburant-et-panne.md (DÉCISION DE
# CONCEPTION). Corps, stations et modules : ceux de vol_et_carburant.feature. Quantités de carburant : CHOIX FICTIF. Les
# résultats attendus sont calculés hors du noyau. Carburant en kilogrammes, temps du monde en millisecondes, un tick par
# minute. Scénarios validés par Claude sur délégation de JF du 2026-11-29 ; la marque de validation de JF reste à poser.

Fonctionnalité: Rendez-vous
  Un vaisseau en vol coupe sa propulsion et dérive ; un autre le rejoint et reste à couple.

  Contexte:
    Étant donné ces propriétés de modules
      | propriété          | unité                | agrégation | exigée |
      | fuel_flow          | unit.gram_per_second | somme      | non |
      | fuel_capacity      | unit.kilogram        | somme      | non |
      | container_slots    | unit.container       | somme      | non |
      | container_capacity | unit.kilogram        | minimum    | non |
    Et ces modules de vaisseau avec leurs valeurs
      | modèle          | fuel_flow | fuel_capacity | container_slots | container_capacity |
      | hull            |           |               |                 | |
      | fusion_reactor  |           |               |                 | |
      | thruster        | 608       |               |                 | |
      | radiator        |           |               |                 | |
      | hold            |           |               | 4               | 10000 |
      | generator       |           |               |                 | |
      | recycler        |           |               |                 | |
      | fuel_tank       |           | 24000         |                 | |
      | infirmary       |           |               |                 | |
      | airlock_control |           |               |                 | |
      | flight_computer |           |               |                 | |
      | antenna         |           |               |                 | |
    Et ces corps célestes
      | corps  | corps central | rayon d'orbite (m) | mouvement moyen (ndeg/jour) | phase initiale (ndeg) |
      | mars   |               |                    |                             | |
      | phobos | mars          | 9378562            | 1127970594380               | 42245105582 |
      | deimos | mars          | 23458413           | 285137431840                | 197050705314 |
    Et une station "B1" rattachée à "deimos"
    Et une station "P1" rattachée à "phobos"
    Et un vaisseau "Aube" amarré à "B1" avec ces modules
      | modèle          | quantité |
      | hull            | 1 |
      | fusion_reactor  | 1 |
      | thruster        | 2 |
      | radiator        | 1 |
      | hold            | 1 |
      | generator       | 1 |
      | recycler        | 1 |
      | fuel_tank       | 1 |
      | infirmary       | 1 |
      | airlock_control | 1 |
      | flight_computer | 1 |
      | antenna         | 1 |
    Et un vaisseau "Secours" amarré à "B1" avec ces modules
      | modèle          | quantité |
      | hull            | 1 |
      | fusion_reactor  | 1 |
      | thruster        | 2 |
      | radiator        | 1 |
      | hold            | 1 |
      | generator       | 1 |
      | recycler        | 1 |
      | fuel_tank       | 1 |
      | infirmary       | 1 |
      | airlock_control | 1 |
      | flight_computer | 1 |
      | antenna         | 1 |
    Et la limite de vol de 9810 mm/s²

  Règle: La coupure laisse le vaisseau dériver à la vitesse atteinte, avec son carburant restant (RV-S1)
    # Validée par JF le 2026-11-29

    Contexte:
      Étant donné le réservoir de "Aube" rempli de 24000 kg
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Et le monde avancé jusqu'au tick 10

    @simplification
    Exemple: La poussée s'arrête, le carburant reste à bord
      Quand la propulsion de "Aube" est coupée
      Alors "Aube" est à la dérive
      Et le réservoir de "Aube" contient 23633 kg, à 1 kg près
      Et la destination programmée de "Aube" est "P1"

    @simplification
    Exemple: Le vaisseau dérive en ligne droite
      Étant donné la propulsion de "Aube" coupée
      Quand le monde avance jusqu'au tick 60
      Alors au temps 600000, la position de "Aube" est x = -21843123 m et y = -7355120 m, à 500 m près
      Et au temps 3600000, la position de "Aube" est x = -13989309 m et y = -5380748 m, à 500 m près
      Et le réservoir de "Aube" contient 23633 kg, à 1 kg près

    @simplification
    Exemple: Un vaisseau qui ne vole pas n'a rien à couper
      Quand la propulsion de "Secours" est coupée
      Alors la coupure est refusée avec le motif "flight_not_flying"

  Règle: Un vaisseau à quai rejoint un vaisseau à la dérive et reste à couple (RV-S2)
    # Validée par JF le 2026-11-29

    Contexte:
      Étant donné le réservoir de "Aube" rempli de 24000 kg
      Et le réservoir de "Secours" rempli de 24000 kg
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Et le monde avancé jusqu'au tick 10
      Et la propulsion de "Aube" coupée
      Et le monde avancé jusqu'au tick 20

    @simplification
    Exemple: En route, le vaisseau vole vers sa cible
      Quand le rendez-vous de "Secours" avec "Aube" à 9810 mm/s² est programmé
      Et le monde avance jusqu'au tick 47
      Alors "Secours" est en vol de "B1" vers "Aube"

    @simplification
    Exemple: Le vaisseau se place à couple
      Étant donné le rendez-vous de "Secours" avec "Aube" à 9810 mm/s² programmé
      Quand le monde avance jusqu'au tick 48
      Alors "Secours" est à couple de "Aube"
      Et la fin du rendez-vous de "Secours" avec "Aube" est enregistrée au tick 48
      Et le réservoir de "Secours" contient 22340 kg, à 1 kg près

    @simplification
    Exemple: À couple, le vaisseau accompagne sa cible sans rien brûler
      Étant donné le rendez-vous de "Secours" avec "Aube" à 9810 mm/s² programmé
      Quand le monde avance jusqu'au tick 118
      Alors au temps 7080000, la position de "Aube" est x = -4878885 m et y = -3090476 m, à 500 m près
      Et au temps 7080000, la position de "Secours" est x = -4878885 m et y = -3090476 m, à 500 m près
      Et le réservoir de "Secours" contient 22340 kg, à 1 kg près

  Règle: Un rendez-vous impossible est refusé ou finit en panne sèche (RV-S3)
    # Validée par JF le 2026-11-29

    Contexte:
      Étant donné le réservoir de "Aube" rempli de 24000 kg
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Et le monde avancé jusqu'au tick 10

    @simplification
    Exemple: Un vaisseau sous poussée n'est pas rejoint
      Étant donné le réservoir de "Secours" rempli de 24000 kg
      Quand le rendez-vous de "Secours" avec "Aube" à 9810 mm/s² est programmé
      Alors le rendez-vous est refusé avec le motif "flight_target_not_adrift"

    @simplification
    Exemple: Sans carburant, pas de départ
      Étant donné la propulsion de "Aube" coupée
      Quand le rendez-vous de "Secours" avec "Aube" à 9810 mm/s² est programmé
      Alors le rendez-vous est refusé avec le motif "flight_empty_tank"

    @simplification
    Exemple: À court de carburant, le vaisseau n'atteint pas sa cible
      Étant donné la propulsion de "Aube" coupée
      Et le réservoir de "Secours" rempli de 1000 kg
      Et le monde avancé jusqu'au tick 20
      Et le rendez-vous de "Secours" avec "Aube" à 9810 mm/s² programmé
      Quand le monde avance jusqu'au tick 49
      Alors la panne sèche de "Secours" est enregistrée au tick 36, à l'heure 2101026 ms à 20 ms près
      Et "Secours" est à la dérive
