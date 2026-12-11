# language: fr
# Conventions : docs/decisions/2026-11-22-workflow-gherkin.md, section 9. Origine :
# specs/noyau/classes-et-prereglages.md (validée par JF le 2026-11-29), décisions
# docs/decisions/2026-11-29-module-et-systeme-embarque.md et
# docs/decisions/2026-11-29-prereglages-et-emplacements.md (acceptées). Masses, poussée et
# capacités : valeurs de conception provisoires (DÉCISION DE CONCEPTION). Classes, vaisseaux et
# préréglages d'essai : CHOIX FICTIF. Quantités en kilogrammes.
# Scénarios validés par JF le 2026-11-29 ; la marque de validation suit le code et ses mutations.

Fonctionnalité: Classes, préréglages et emplacements
  Une classe décrit ses emplacements et ses places de module ; un préréglage
  l'équipe ; un vaisseau se range dans les emplacements et les places de sa classe.

  Contexte:
    Étant donné ces propriétés de modules
      | propriété          | unité                | agrégation | exigée |
      | fuel_flow          | unit.gram_per_second | somme      | non |
      | container_slots    | unit.container       | somme      | non |
      | container_capacity | unit.kilogram        | minimum    | non |
    Et ces modules de vaisseau avec leurs valeurs
      | modèle          | fuel_flow | container_capacity |
      | fusion_reactor  |           | |
      | thruster        | 608       | |
      | fuel_tank       |           | |
      | generator       |           | |
      | radiator        |           | |
      | recycler        |           | |
      | antenna         |           | |
      | flight_computer |           | |
      | airlock_control |           | |
      | hold            |           | 10000 |
      | infirmary       |           | |
    Et une station "B1" sans rattachement

  Règle: Une caractéristique d'un vaisseau vient de sa classe, de ses systèmes embarqués et de
  ses modules, jamais d'un préréglage (CP-I1)
    # Validée par JF le 2026-11-29

    Exemple: Le débit de carburant du cargo témoin est celui de son équipement (PR-S1)
      Étant donné une classe "Cargo" avec 4 places de module et ces emplacements
        | sorte           | emplacements |
        | fusion_reactor  | 1 |
        | thruster        | 4 |
        | fuel_tank       | 1 |
        | generator       | 1 |
        | radiator        | 1 |
        | recycler        | 1 |
        | antenna         | 1 |
        | flight_computer | 1 |
        | airlock_control | 1 |
      Et un préréglage "standard" de la classe "Cargo" avec ces systèmes
        | système         | quantité |
        | fusion_reactor  | 1 |
        | thruster        | 2 |
        | fuel_tank       | 1 |
        | generator       | 1 |
        | radiator        | 1 |
        | recycler        | 1 |
        | antenna         | 1 |
        | flight_computer | 1 |
        | airlock_control | 1 |
      Et ce préréglage emporte ces modules
        | module |
        | hold |
        | infirmary |
      Et le préréglage "standard" est admis
      Et un vaisseau "Témoin" de la classe "Cargo" amarré à "B1" avec ces modules
        | modèle          | quantité |
        | fusion_reactor  | 1 |
        | thruster        | 2 |
        | fuel_tank       | 1 |
        | generator       | 1 |
        | radiator        | 1 |
        | recycler        | 1 |
        | antenna         | 1 |
        | flight_computer | 1 |
        | airlock_control | 1 |
        | hold            | 1 |
        | infirmary       | 1 |
      Quand la propriété "fuel_flow" de "Témoin" est demandée
      Alors la valeur de la propriété est 1216
      Et la demande n'enregistre aucun fait

    Exemple: Deux vaisseaux de la même classe, à deux et à quatre propulseurs (PR-S2)
      Étant donné une classe "Cargo" avec 4 places de module et ces emplacements
        | sorte           | emplacements |
        | fusion_reactor  | 1 |
        | thruster        | 4 |
        | fuel_tank       | 1 |
        | generator       | 1 |
        | radiator        | 1 |
        | recycler        | 1 |
        | antenna         | 1 |
        | flight_computer | 1 |
        | airlock_control | 1 |
      Et un vaisseau "Deux" de la classe "Cargo" amarré à "B1" avec ces modules
        | modèle   | quantité |
        | thruster | 2 |
      Et un vaisseau "Quatre" de la classe "Cargo" amarré à "B1" avec ces modules
        | modèle   | quantité |
        | thruster | 4 |
      Quand la propriété "fuel_flow" de "Deux" est demandée
      Alors la valeur de la propriété est 1216
      Quand la propriété "fuel_flow" de "Quatre" est demandée
      Alors la valeur de la propriété est 2432

  Règle: Aucun préréglage admis ne dépasse les emplacements ou les places de sa classe, ni
  n'emploie une catégorie absente (CP-I2)
    # Validée par JF le 2026-11-29

    Exemple: Cinq propulseurs pour quatre emplacements sont refusés, sur un vaisseau comme dans un préréglage (PR-S3)
      Étant donné une classe "Cargo" avec 4 places de module et ces emplacements
        | sorte           | emplacements |
        | fusion_reactor  | 1 |
        | thruster        | 4 |
        | fuel_tank       | 1 |
        | generator       | 1 |
        | radiator        | 1 |
        | recycler        | 1 |
        | antenna         | 1 |
        | flight_computer | 1 |
        | airlock_control | 1 |
      Et un préréglage "serré" de la classe "Cargo" avec ces systèmes
        | système  | quantité |
        | thruster | 5 |
      Quand le préréglage "serré" est défini
      Alors le préréglage est refusé avec le motif "vessel_preset_slots_exceeded"
      Quand un vaisseau "Cinq" est immatriculé dans la classe "Cargo" à "B1" avec ces modules
        | modèle   | quantité |
        | thruster | 5 |
      Alors le vaisseau est refusé avec le motif "vessel_slots_exceeded"

  Règle: Les caissons à bord ne dépassent jamais le nombre admis par le vaisseau (CP-I4)
    # Validée par JF le 2026-11-29

    Exemple: Le cinquième caisson d'un vaisseau à deux soutes est refusé, quelle que soit la soute (PR-S4)
      Étant donné une classe "Porte-caissons" avec 4 places de module et ces emplacements
        | sorte    | emplacements |
        | thruster | 4 |
      Et la classe "Porte-caissons" admet 4 caissons
      Et un vaisseau "DeuxSoutes" de la classe "Porte-caissons" amarré à "B1" avec ces modules
        | modèle   | quantité |
        | thruster | 2 |
        | hold     | 2 |
      Et un caisson "C1" vide dans la soute numéro 1 de "DeuxSoutes"
      Et un caisson "C2" vide dans la soute numéro 1 de "DeuxSoutes"
      Et un caisson "C3" vide dans la soute numéro 2 de "DeuxSoutes"
      Et un caisson "C4" vide dans la soute numéro 2 de "DeuxSoutes"
      Quand un caisson "C5" est déclaré dans la soute numéro 2 de "DeuxSoutes"
      Alors le mouvement de cargaison est refusé avec le motif "cargo_hold_full"
      Quand un caisson "C6" est déclaré dans la soute numéro 1 de "DeuxSoutes"
      Alors le mouvement de cargaison est refusé avec le motif "cargo_hold_full"
