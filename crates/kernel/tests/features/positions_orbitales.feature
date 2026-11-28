# language: fr
# Conventions : docs/decisions/2026-11-22-workflow-gherkin.md, section 9. Origine : specs/noyau/positions-orbitales.md
# (validée par JF le 2026-11-28). Orbites : RÉEL, dérivées des fichiers du NAIF (clé naifgenerickernels, a-verifier),
# admises au dépôt par docs/decisions/2026-11-28-orbites-derivees-au-depot.md. Stations, corps d'essai et
# accélérations autres que 9810 mm/s² (1 g) : CHOIX FICTIF. Les résultats attendus sont calculés hors du noyau à partir
# de ces valeurs. Temps du monde en millisecondes. Scénarios validés par JF le 2026-11-28.

Fonctionnalité: Positions orbitales et durée d'un trajet
  Deux stations portées par des lunes se déplacent l'une par rapport à l'autre ; la durée d'un trajet en tient compte.

  Contexte:
    Étant donné ces corps célestes
      | corps  | corps central | rayon d'orbite (m) | mouvement moyen (ndeg/jour) | phase initiale (ndeg) |
      | mars   |               |                    |                             |                       |
      | phobos | mars          | 9378562            | 1127970594380               | 42245105582           |
      | deimos | mars          | 23458413           | 285137431840                | 197050705314          |
    Et une station "B1" rattachée à "deimos"
    Et une station "P1" rattachée à "phobos"

  Règle: La distance entre deux stations change avec le temps (PO-S1)
    # Validée par JF le 2026-11-28

    @simplification
    Plan du scénario: La distance dépend de l'instant demandé
      Quand la distance de "B1" à "P1" est demandée au temps <temps>
      Alors la distance est <distance> m, à 20 m près
      Et la demande n'enregistre aucun fait

      Exemples:
        | temps    | distance |
        | 0        | 32193291 |
        | 3600000  | 29260544 |
        | 86400000 | 16278538 |

    Exemple: La distance vers un lieu inconnu est refusée
      Quand la distance de "B1" à "X9" est demandée au temps 0
      Alors la requête est refusée avec le motif "space_unknown_place"

  Règle: La durée tient compte de l'endroit où sera la destination à l'arrivée (PO-S2)
    # Validée par JF le 2026-11-28

    # Si la destination restait à sa place de départ, le trajet durerait 3623083 ms sur 32193 km.
    @simplification
    Exemple: La destination se rapproche pendant le trajet
      Quand un trajet de "B1" à "P1" est estimé, départ au temps 0, à 9810 mm/s²
      Alors la durée estimée est 3388389 ms, à 20 ms près
      Et l'arrivée estimée est au temps 3388389, à 20 ms près
      Et la longueur estimée est 28158 km, à 1 km près
      Et la demande n'enregistre aucun fait

    Exemple: Un départ avant le temps 0 est refusé
      Quand un trajet de "B1" à "P1" est estimé, départ au temps -1, à 9810 mm/s²
      Alors la requête est refusée avec le motif "travel_bad_time"

  Règle: Une accélération plus faible allonge le trajet (PO-S3)
    # Validée par JF le 2026-11-28

    @simplification
    Plan du scénario: Le même départ à des accélérations différentes
      Quand un trajet de "B1" à "P1" est estimé, départ au temps 0, à <accélération> mm/s²
      Alors la durée estimée est <durée> ms, à 20 ms près

      Exemples:
        | accélération | durée   |
        | 9810         | 3388389 |
        | 2943         | 5686718 |
        | 981          | 8531641 |

    Exemple: Une accélération nulle est refusée
      Quand un trajet de "B1" à "P1" est estimé, départ au temps 0, à 0 mm/s²
      Alors la requête est refusée avec le motif "travel_bad_acceleration"

  Règle: Un trajet reste possible quand la ligne droite traverse la planète (PO-S4)
    # Validée par JF le 2026-11-28

    # Pour ce départ, la ligne droite passe à environ 700 km du centre de Mars, dont le rayon dépasse 3300 km.
    @simplification
    Exemple: La ligne droite traverse Mars
      Quand un trajet de "B1" à "P1" est estimé, départ au temps 28800000, à 9810 mm/s²
      Alors la durée estimée est 3656996 ms, à 20 ms près

    Exemple: Un trajet vers la lune d'un autre corps central est refusé
      Étant donné ces corps célestes
        | corps       | corps central | rayon d'orbite (m) | mouvement moyen (ndeg/jour) | phase initiale (ndeg) |
        | essai       |               |                    |                             |                       |
        | essai_lune  | essai         | 1000000            | 360000000000                | 0                     |
      Et une station "E1" rattachée à "essai_lune"
      Quand un trajet de "B1" à "E1" est estimé, départ au temps 0, à 9810 mm/s²
      Alors la requête est refusée avec le motif "travel_different_center"

  Règle: Un trajet exige deux lieux rattachés à un corps (PO-S5)
    # Validée par JF le 2026-11-28

    Exemple: Un trajet vers un lieu non rattaché est refusé
      Étant donné une station "Q1" sans rattachement
      Quand un trajet de "B1" à "Q1" est estimé, départ au temps 0, à 9810 mm/s²
      Alors la requête est refusée avec le motif "travel_unattached_place"

    @simplification
    Exemple: Une fois la station rattachée, le trajet est estimé
      Étant donné une station "Q1" rattachée à "phobos"
      Quand un trajet de "B1" à "Q1" est estimé, départ au temps 0, à 9810 mm/s²
      Alors la durée estimée est 3388389 ms, à 20 ms près
