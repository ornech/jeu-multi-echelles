# language: fr
# Conventions : docs/decisions/2026-11-22-workflow-gherkin.md, section 9. Origine :
# specs/regles/depart-pour-privation.md (validée par JF le 2026-11-27). Sources : epstein2001civil et granovetter1978threshold
# (a-verifier), pages et passage du texte au modèle dans la spécification. Toutes les valeurs : CHOIX FICTIF.
# Une période dure une semaine du monde. Privation, seuils et parts sont en pour mille.
# Scénarios validés par JF le 2026-11-27 ; la marque de validation suit le code et ses mutations.

Fonctionnalité: Départ des habitants privés
  Une cohorte privée au-delà de son seuil de cohésion perd des membres à chaque période ; les troubles
  commencent plus tôt.

  Contexte:
    Étant donné des lignes de marché ayant ces données communes
      | stock initial | consommation de référence | prix de référence | sensibilité de la consommation | couverture |
      | 0             | 60000                     | 15000             | 0                              | 4          |
    Et une organisation d'essai au pouvoir dans la station
    Et ces consommations de ses catégories pour 1000 habitants et par période
      | catégorie    | textile | sucre |
      | travailleurs | 1000    | 1000  |
      | cadres       | 1700    | 1700  |

  Règle: La privation mesure la part du besoin non consommée (DP-S1)
    # Validée par JF le 2026-11-27

    Contexte:
      Étant donné ces paramètres de départ
        | catégorie    | rang | seuil de troubles | seuil de départ | rythme | contagion |
        | travailleurs | 1    | 150               | 300             | 30     | 0         |
        | cadres       | 1    | 50                | 150             | 50     | 0         |

    @simplification
    Exemple: La privation est la moyenne de celle des biens
      Étant donné des poids égaux pour le textile et le sucre
      Et une ligne de textile au prix de 15000, de sensibilité de prix 100, qui produit 57000 par période
      Et une ligne de sucre au prix de 15000, de sensibilité de prix 300, qui produit 34200 par période
      Et une cohorte de 40000 travailleurs dans la station
      Et une cohorte de 10000 cadres dans la station
      Quand le temps du monde avance de 1 périodes
      Alors la privation des travailleurs est 200
      Et la privation des cadres est 200

    @simplification
    Exemple: Un bien plus lourd compte davantage
      Étant donné que les travailleurs pondèrent le textile à 1 et le sucre à 3
      Et une ligne de textile au prix de 15000, de sensibilité de prix 100, qui produit 40000 par période
      Et une ligne de sucre au prix de 15000, de sensibilité de prix 300, qui produit 24000 par période
      Et une cohorte de 40000 travailleurs dans la station
      Quand le temps du monde avance de 1 périodes
      Alors la privation des travailleurs est 300

    @simplification
    Exemple: Un prix élevé prive même quand le stock suffit
      Étant donné des poids égaux pour le textile et le sucre
      Et une ligne de textile au prix de 20000, de sensibilité de prix 100 et de consommation 1000, qui produit 57000 par période
      Et une ligne de sucre au prix de 20000, de sensibilité de prix 300 et de consommation 1000, qui produit 57000 par période
      Et une cohorte de 40000 travailleurs dans la station
      Et une cohorte de 10000 cadres dans la station
      Quand le temps du monde avance de 1 périodes
      Alors la privation des travailleurs est 333

    @simplification
    Exemple: Un bien que la station ne produit pas manque entièrement
      Étant donné des poids égaux pour le textile et le sucre
      Et une ligne de textile au prix de 15000, de sensibilité de prix 100, qui produit 0 par période
      Et une ligne de sucre au prix de 15000, de sensibilité de prix 300, qui produit 40000 par période
      Et une cohorte de 40000 travailleurs dans la station
      Quand le temps du monde avance de 1 périodes
      Alors la privation des travailleurs est 500

    Exemple: Un poids négatif est refusé
      Quand les travailleurs pondèrent le textile à -1
      Alors la déclaration est refusée avec le motif "population_bad_weight"

  Règle: Au-delà de son seuil, une cohorte perd des membres à chaque période (DP-S2)
    # Validée par JF le 2026-11-27

    Contexte:
      Étant donné ces paramètres de départ
        | catégorie    | rang | seuil de troubles | seuil de départ | rythme | contagion |
        | travailleurs | 1    | 150               | 300             | 30     | 0         |
        | cadres       | 1    | 50                | 150             | 50     | 0         |
      Et des poids égaux pour le textile et le sucre

    @simplification
    Exemple: Chaque catégorie part selon son seuil et son rythme
      Étant donné une ligne de textile au prix de 15000, de sensibilité de prix 100, qui produit 34200 par période
      Et une ligne de sucre au prix de 15000, de sensibilité de prix 300, qui produit 34200 par période
      Et une cohorte de 40000 travailleurs dans la station
      Et une cohorte de 10000 cadres dans la station
      Quand le temps du monde avance de 1 périodes
      Alors l'effectif des travailleurs est 39829
      Et l'effectif des cadres est 9853

    @simplification
    Exemple: Les départs se répètent tant que la privation dure
      Étant donné une ligne de textile au prix de 15000, de sensibilité de prix 100, qui produit 34200 par période
      Et une ligne de sucre au prix de 15000, de sensibilité de prix 300, qui produit 34200 par période
      Et une cohorte de 40000 travailleurs dans la station
      Et une cohorte de 10000 cadres dans la station
      Quand le temps du monde avance de 2 périodes
      Alors l'effectif des travailleurs est 39667
      Et l'effectif des cadres est 9712

    @simplification
    Exemple: Sous son seuil, une cohorte ne perd personne
      Étant donné une ligne de textile au prix de 15000, de sensibilité de prix 100, qui produit 42750 par période
      Et une ligne de sucre au prix de 15000, de sensibilité de prix 300, qui produit 42750 par période
      Et une cohorte de 40000 travailleurs dans la station
      Et une cohorte de 10000 cadres dans la station
      Quand le temps du monde avance de 1 périodes
      Alors l'effectif des travailleurs est 40000
      Et l'effectif des cadres est 9942

  Règle: Les troubles commencent avant les départs (DP-S3)
    # Validée par JF le 2026-11-27

    Contexte:
      Étant donné ces paramètres de départ
        | catégorie    | rang | seuil de troubles | seuil de départ | rythme | contagion |
        | travailleurs | 1    | 150               | 300             | 30     | 0         |
      Et des poids égaux pour le textile et le sucre

    @simplification
    Exemple: Des travailleurs grondent sans partir
      Étant donné une ligne de textile au prix de 15000, de sensibilité de prix 100, qui produit 30000 par période
      Et une ligne de sucre au prix de 15000, de sensibilité de prix 300, qui produit 30000 par période
      Et une cohorte de 40000 travailleurs dans la station
      Quand le temps du monde avance de 1 périodes
      Alors le niveau de troubles des travailleurs est 117
      Et l'effectif des travailleurs est 40000

    @simplification
    Exemple: Un besoin satisfait ne provoque aucun trouble
      Étant donné une ligne de textile au prix de 15000, de sensibilité de prix 100, qui produit 40000 par période
      Et une ligne de sucre au prix de 15000, de sensibilité de prix 300, qui produit 40000 par période
      Et une cohorte de 40000 travailleurs dans la station
      Quand le temps du monde avance de 1 périodes
      Alors le niveau de troubles des travailleurs est 0

  Règle: Le manque pèse d'abord sur les derniers servis (DP-S4)
    # Validée par JF le 2026-11-27

    Contexte:
      Étant donné ces paramètres de départ
        | catégorie    | rang | seuil de troubles | seuil de départ | rythme | contagion |
        | travailleurs | 2    | 150               | 300             | 30     | 0         |
        | cadres       | 1    | 50                | 150             | 50     | 0         |
      Et des poids égaux pour le textile et le sucre

    @simplification
    Exemple: Les cadres servis d'abord ne manquent de rien
      Étant donné une ligne de textile au prix de 15000, de sensibilité de prix 100, qui produit 34200 par période
      Et une ligne de sucre au prix de 15000, de sensibilité de prix 300, qui produit 34200 par période
      Et une cohorte de 40000 travailleurs dans la station
      Et une cohorte de 10000 cadres dans la station
      Quand le temps du monde avance de 1 périodes
      Alors la privation des cadres est 0
      Et la privation des travailleurs est 570
      Et l'effectif des travailleurs est 39538

    @simplification
    Exemple: Quand rien ne manque, le rang ne change rien
      Étant donné une ligne de textile au prix de 15000, de sensibilité de prix 100, qui produit 57000 par période
      Et une ligne de sucre au prix de 15000, de sensibilité de prix 300, qui produit 57000 par période
      Et une cohorte de 40000 travailleurs dans la station
      Et une cohorte de 10000 cadres dans la station
      Quand le temps du monde avance de 1 périodes
      Alors la privation des cadres est 0
      Et la privation des travailleurs est 0

  Règle: Les départs peuvent en entraîner d'autres (DP-S5)
    # Validée par JF le 2026-11-27

    Contexte:
      Étant donné des poids égaux pour le textile et le sucre
      Et une ligne de textile au prix de 15000, de sensibilité de prix 100, qui produit 24000 par période
      Et une ligne de sucre au prix de 15000, de sensibilité de prix 300, qui produit 24000 par période
      Et une cohorte de 40000 travailleurs dans la station

    @simplification
    Exemple: Avec la contagion, la deuxième période fait partir davantage
      Étant donné ces paramètres de départ
        | catégorie    | rang | seuil de troubles | seuil de départ | rythme | contagion |
        | travailleurs | 1    | 150               | 300             | 500    | 1000      |
      Quand le temps du monde avance de 2 périodes
      Alors l'effectif des travailleurs est 33854

    @simplification
    Exemple: Sans contagion, seule la privation compte
      Étant donné ces paramètres de départ
        | catégorie    | rang | seuil de troubles | seuil de départ | rythme | contagion |
        | travailleurs | 1    | 150               | 300             | 500    | 0         |
      Quand le temps du monde avance de 2 périodes
      Alors l'effectif des travailleurs est 35737

    Exemple: Un seuil de troubles au-dessus du seuil de départ est refusé
      Quand ces paramètres de départ sont déclarés
        | catégorie    | rang | seuil de troubles | seuil de départ | rythme | contagion |
        | cadres       | 1    | 400               | 300             | 50     | 0         |
      Alors la déclaration est refusée avec le motif "population_bad_departure"
