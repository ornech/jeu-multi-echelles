# language: fr
# Conventions : docs/decisions/2026-11-22-workflow-gherkin.md, section 9. Origine : specs/noyau/appels-de-detresse.md et
# docs/decisions/2026-11-29-appels-de-detresse.md (DÉCISION DE CONCEPTION, inspiration aéronautique non sourcée).
# Vaisseau, stations et orbites : ceux de vol_et_carburant.feature. Quantités de carburant : CHOIX FICTIF. Temps du monde
# en millisecondes, un tick par minute. Scénarios validés par Claude sur délégation de JF du 2026-11-29 ; la marque de
# validation de JF reste à poser.

Fonctionnalité: Appels de détresse
  Un vaisseau appelle à l'aide : il émet une nature de détresse et le code de transpondeur qui lui correspond.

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
    Et la limite de vol de 9810 mm/s²
    Et ces natures de détresse
      | nature          | code | transpondeur |
      | fuel_exhaustion | 1    | 7700         |
      | system_failure  | 2    | 7700         |
      | hull_leak       | 3    | 7700         |
      | boarding        | 4    | 7500         |
      | radio_failure   | 5    | 7600         |

  Règle: Un appel porte la nature déclarée et le code de transpondeur de cette nature (DS-S1)
    # Validée par JF le 2026-11-29

    @simplification
    Plan du scénario: Le transpondeur affiche le code de la nature
      Quand l'appel de détresse "<nature>" de "Aube" est déclaré
      Alors les appels en cours sont
        | vaisseau | nature   | transpondeur   | heure (ms) |
        | Aube     | <nature> | <transpondeur> | 0          |

      Exemples:
        | nature         | transpondeur |
        | system_failure | 7700         |
        | hull_leak      | 7700         |
        | boarding       | 7500         |
        | radio_failure  | 7600         |

    Exemple: Un lieu n'est pas un vaisseau et n'appelle pas
      Quand l'appel de détresse "hull_leak" de "B1" est déclaré
      Alors l'appel est refusé avec le motif "distress_unknown_vessel"

  Règle: La panne sèche émet l'appel d'elle-même (DS-S2)
    # Validée par JF le 2026-11-29

    @simplification
    Exemple: Le vaisseau à sec appelle au tick de sa panne
      Étant donné le réservoir de "Aube" rempli de 1000 kg
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Quand le monde avance jusqu'au tick 29
      Alors les appels en cours sont
        | vaisseau | nature          | transpondeur | heure (ms) |
        | Aube     | fuel_exhaustion | 7700         | 1740000    |
      Et l'appel de "Aube" a pour cause sa panne sèche
      Et "Aube" est à la dérive

    @simplification
    Exemple: Un appel déjà émis n'est pas remplacé par la panne
      Étant donné le réservoir de "Aube" rempli de 1000 kg
      Et l'appel de détresse "boarding" de "Aube" déclaré
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Quand le monde avance jusqu'au tick 29
      Alors les appels en cours sont
        | vaisseau | nature   | transpondeur | heure (ms) |
        | Aube     | boarding | 7500         | 0          |

    @simplification
    Exemple: Un vaisseau qui arrive n'appelle pas
      Étant donné le réservoir de "Aube" rempli de 24000 kg
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Quand le monde avance jusqu'au tick 61
      Alors aucun appel n'est en cours

  Règle: Un appel dure jusqu'à sa levée et peut changer de nature (DS-S3)
    # Validée par JF le 2026-11-29

    @simplification
    Exemple: L'amarrage ne lève pas l'appel
      Étant donné le réservoir de "Aube" rempli de 24000 kg
      Et l'appel de détresse "hull_leak" de "Aube" déclaré
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Quand le monde avance jusqu'au tick 61
      Alors "Aube" est à quai à "P1"
      Et les appels en cours sont
        | vaisseau | nature    | transpondeur | heure (ms) |
        | Aube     | hull_leak | 7700         | 0          |

    @simplification
    Exemple: Une autre nature remplace l'appel
      Étant donné l'appel de détresse "hull_leak" de "Aube" déclaré
      Et le monde avancé jusqu'au tick 10
      Quand l'appel de détresse "boarding" de "Aube" est déclaré
      Alors les appels en cours sont
        | vaisseau | nature   | transpondeur | heure (ms) |
        | Aube     | boarding | 7500         | 600000     |

    Exemple: La levée met fin à l'appel
      Étant donné l'appel de détresse "hull_leak" de "Aube" déclaré
      Quand l'appel de "Aube" est levé
      Alors aucun appel n'est en cours

    Exemple: La même nature n'est pas déclarée deux fois
      Étant donné l'appel de détresse "hull_leak" de "Aube" déclaré
      Quand l'appel de détresse "hull_leak" de "Aube" est déclaré
      Alors l'appel est refusé avec le motif "distress_already_declared"

    Exemple: Sans appel, il n'y a rien à lever
      Quand l'appel de "Aube" est levé
      Alors la levée est refusée avec le motif "distress_none"
