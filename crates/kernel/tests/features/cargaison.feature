# language: fr
# Conventions : docs/decisions/2026-11-22-workflow-gherkin.md, section 9. Origine : specs/noyau/cargaison.md
# (validée par JF le 2026-11-28). Masses, poussée, vitesse d'éjection, réservoir et caissons :
# specs/noyau/calibrage-du-cargo-temoin.md (DÉCISION DE CONCEPTION, provisoire). Stations, stocks, second vaisseau et
# caissons des exemples : CHOIX FICTIF. Quantités en kilogrammes. Scénarios validés par JF le 2026-11-28.

Fonctionnalité: Propriétés des modules et cargaison
  Un vaisseau vaut ce que valent ses modules, et la marchandise passe d'une station à un caisson sans se créer ni se perdre.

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
    Et à "B1" un stock de sucre de 228000

  Règle: Les caractéristiques d'un vaisseau sont celles de ses modules (CG-S1)
    # Validée par JF le 2026-11-28

    @simplification
    Plan du scénario: Les caractéristiques du cargo témoin
      Quand la propriété "<propriété>" de "Aube" est demandée
      Alors la valeur de la propriété est <valeur>
      Et la demande n'enregistre aucun fait

      Exemples:
        | propriété          | valeur  |
        | mass               | 60000   |
        | thrust             | 1216440 |
        | exhaust_velocity   | 1000000 |
        | fuel_capacity      | 24000   |
        | container_slots    | 4       |
        | container_capacity | 10000   |

    @simplification
    Exemple: Avec un seul propulseur, la poussée est moitié moindre
      Étant donné un vaisseau "Remorqueur" amarré à "B1" avec ces modules
        | modèle   | quantité |
        | hull     | 1        |
        | thruster | 1        |
      Quand la propriété "thrust" de "Remorqueur" est demandée
      Alors la valeur de la propriété est 608220

    Exemple: Une propriété qu'aucun module ne porte est refusée
      Étant donné un vaisseau "Remorqueur" amarré à "B1" avec ces modules
        | modèle   | quantité |
        | hull     | 1        |
        | thruster | 1        |
      Quand la propriété "fuel_capacity" de "Remorqueur" est demandée
      Alors la requête est refusée avec le motif "vessel_property_absent"

  Règle: Charger puis décharger déplace la marchandise sans en créer ni en perdre (CG-S2)
    # Validée par JF le 2026-11-28

    @simplification
    Exemple: Charger retire la quantité du stock de la station
      Étant donné un caisson "C1" vide dans la soute de "Aube"
      Quand le chargement de 10000 de sucre dans "C1" à "B1" est enregistré
      Alors le stock de sucre à "B1" est 218000
      Et le caisson "C1" contient 10000 de sucre
      Et la quantité totale de sucre est 228000

    @simplification
    Exemple: Décharger rend la quantité au stock de la station
      Étant donné un caisson "C1" dans la soute de "Aube", chargé de 1400 de sucre à "B1"
      Quand le déchargement de 1400 de sucre de "C1" à "B1" est enregistré
      Alors le stock de sucre à "B1" est 228000
      Et le caisson "C1" est vide
      Et la quantité totale de sucre est 228000

    Exemple: Décharger un caisson vide est refusé
      Étant donné un caisson "C1" vide dans la soute de "Aube"
      Quand le déchargement de 1400 de sucre de "C1" à "B1" est enregistré
      Alors le mouvement de cargaison est refusé avec le motif "cargo_content_mismatch"
      Et le stock de sucre à "B1" est 228000

  Règle: Un chargement impossible est refusé (CG-S3)
    # Validée par JF le 2026-11-28

    @simplification
    Plan du scénario: Un caisson se remplit librement jusqu'à sa capacité
      Étant donné un caisson "C1" vide dans la soute de "Aube"
      Quand le chargement de <quantité> de sucre dans "C1" à "B1" est enregistré
      Alors le caisson "C1" contient <quantité> de sucre

      Exemples:
        | quantité |
        | 1        |
        | 10000    |

    Plan du scénario: Une quantité nulle ou trop grande est refusée
      Étant donné un caisson "C1" vide dans la soute de "Aube"
      Quand le chargement de <quantité> de sucre dans "C1" à "B1" est enregistré
      Alors le mouvement de cargaison est refusé avec le motif "cargo_bad_quantity"
      Et le stock de sucre à "B1" est 228000

      Exemples:
        | quantité |
        | 0        |
        | 10001    |

    Exemple: Un caisson déjà occupé est refusé
      Étant donné un caisson "C1" dans la soute de "Aube", chargé de 1400 de sucre à "B1"
      Quand le chargement de 100 de sucre dans "C1" à "B1" est enregistré
      Alors le mouvement de cargaison est refusé avec le motif "cargo_container_not_empty"
      Et le stock de sucre à "B1" est 226600
      Et le caisson "C1" contient 1400 de sucre

    Exemple: Un vaisseau qui n'est pas à quai dans la station ne charge pas
      Étant donné à "P1" un stock de sucre de 5000
      Et un caisson "C1" vide dans la soute de "Aube"
      Quand le chargement de 100 de sucre dans "C1" à "P1" est enregistré
      Alors le mouvement de cargaison est refusé avec le motif "cargo_not_docked"
      Et le stock de sucre à "P1" est 5000

    Exemple: Une station ne donne pas plus que son stock
      Étant donné à "P1" un stock de sucre de 5000
      Et un vaisseau "Navette" amarré à "P1" avec ces modules
        | modèle | quantité |
        | hull   | 1        |
        | hold   | 1        |
      Et un caisson "N1" vide dans la soute de "Navette"
      Quand le chargement de 6000 de sucre dans "N1" à "P1" est enregistré
      Alors le mouvement de cargaison est refusé avec le motif "cargo_stock_insufficient"
      Et le stock de sucre à "P1" est 5000

  Règle: Une soute ne reçoit pas plus de caissons qu'elle n'en admet (CG-S4)
    # Validée par JF le 2026-11-28

    Exemple: Le quatrième caisson est admis
      Étant donné 3 caissons vides dans la soute de "Aube"
      Quand un caisson "C4" est déclaré dans la soute de "Aube"
      Alors la soute de "Aube" porte 4 caissons

    Exemple: Le cinquième caisson est refusé
      Étant donné 4 caissons vides dans la soute de "Aube"
      Quand un caisson "C5" est déclaré dans la soute de "Aube"
      Alors le mouvement de cargaison est refusé avec le motif "cargo_hold_full"
      Et la soute de "Aube" porte 4 caissons

    Exemple: Un module qui n'est pas une soute ne reçoit aucun caisson
      Quand un caisson "C1" est déclaré dans le module "thruster" de "Aube"
      Alors le mouvement de cargaison est refusé avec le motif "cargo_not_a_hold"
