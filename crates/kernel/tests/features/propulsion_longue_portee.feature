# language: fr
# Source : specs/noyau/propulsion-longue-portee.md, validée par JF le 2026-12-17, amendée le même jour (plafond par propulseur,
# sans masse : docs/decisions/2026-12-11-masse-sans-effet.md). Conventions : docs/decisions/2026-11-22-workflow-gherkin.md.
# CHOIX FICTIFS provisoires : débit 6 g/s et plafond 780 mm/s² du propulseur longue portée. Corps, stations, distances et
# modules : données de test. Carburant brûlé attendu calculé hors du noyau (section 5). Règles @wip jusqu'à l'implémentation.

Fonctionnalité: Propulsion longue portée
  Un vaisseau équipé du propulseur longue portée atteint des stations lointaines avec un plein, plus lentement ;
  le même trajet à pleine accélération avec le propulseur standard finit en panne sèche.

  Contexte:
    Étant donné ces propriétés de modules
      | propriété        | unité                   | agrégation | exigée |
      | fuel_flow        | unit.gram_per_second    | somme      | non |
      | fuel_capacity    | unit.kilogram           | somme      | non |
      | max_acceleration | unit.mm_per_second_sq   | minimum    | non |
    Et ces modules de vaisseau avec leurs valeurs
      | modèle              | fuel_flow | fuel_capacity | max_acceleration |
      | hull                |           |               | |
      | thruster            | 608       |               | |
      | thruster_long_range | 6         |               | 780 |
      | fuel_tank           |           | 24000         | |
    Et ces corps célestes
      | corps    | corps central | rayon d'orbite (m) | mouvement moyen (ndeg/jour) | phase initiale (ndeg) |
      | soleil   |               |                    |                             | |
      | proche   | soleil        | 149597870700       | 1                           | 0 |
      | lointain | soleil        | 598391482800       | 1                           | 0 |
    Et une station "M1" rattachée à "proche"
    Et une station "C3" rattachée à "lointain"
    Et la limite de vol de 9810 mm/s²

  @wip
  Règle: Le propulseur longue portée atteint une station à 3 ua avec un plein (PL-T1)

    @simplification
    Exemple: Le vaisseau longue portée arrive en brûlant environ 18 205 kg
      Étant donné un vaisseau "Brise" amarré à "M1" avec ces modules
        | modèle              | quantité |
        | hull                | 1 |
        | thruster_long_range | 2 |
        | fuel_tank           | 1 |
      Et le réservoir de "Brise" rempli de 24000 kg
      Et la destination "C3" est programmée pour "Brise" à 780 mm/s²
      Quand le monde avance jusqu'à l'amarrage de "Brise"
      Alors "Brise" est à quai à "C3"
      Et le carburant brûlé par "Brise" est 18205 kg, à 2 pour cent près
      Et le carburant à bord et le carburant brûlé de "Brise" totalisent 24000 kg

  @wip
  Règle: Le même trajet à pleine accélération avec le propulseur standard finit en panne sèche (PL-T2)

    Exemple: Le vaisseau standard part puis dérive à sec
      Étant donné un vaisseau "Brise" amarré à "M1" avec ces modules
        | modèle    | quantité |
        | hull      | 1 |
        | thruster  | 2 |
        | fuel_tank | 1 |
      Et le réservoir de "Brise" rempli de 24000 kg
      Et la destination "C3" est programmée pour "Brise" à 9810 mm/s²
      Quand le monde avance jusqu'à la panne sèche de "Brise"
      Alors "Brise" est à la dérive

  @wip
  Règle: Le plafond d'un vaisseau est le plus bas de la limite de vol et de ses modules (PL-I1, PL-T3)

    Plan du scénario: Au-dessus du plafond du vaisseau, la programmation est refusée, même sous la limite de vol
      Étant donné un vaisseau "Brise" amarré à "M1" avec ces modules
        | modèle              | quantité |
        | hull                | 1 |
        | thruster            | <standard> |
        | thruster_long_range | <longue portée> |
        | fuel_tank           | 1 |
      Et le réservoir de "Brise" rempli de 24000 kg
      Quand la destination "C3" est programmée pour "Brise" à <accélération> mm/s²
      Alors la programmation donne "<résultat>"

      Exemples:
        | standard | longue portée | accélération | résultat |
        | 0        | 2             | 780          | acceptée |
        | 0        | 2             | 781          | flight_acceleration_too_high |
        | 1        | 1             | 780          | acceptée |
        | 1        | 1             | 781          | flight_acceleration_too_high |
        | 2        | 0             | 9810         | acceptée |
        | 2        | 0             | 9811         | flight_acceleration_too_high |

