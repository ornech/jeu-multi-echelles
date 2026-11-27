# language: fr
# Conventions : docs/decisions/2026-11-22-workflow-gherkin.md, section 9. Origine :
# specs/regles/demographie.md (validée par JF le 2026-11-27). Règle : SOURCE À VÉRIFIER. Toutes les valeurs : CHOIX FICTIF.
# Une période dure une semaine du monde. Taux pour 1000 et par an ; parts et seuils en pour mille. Les taux des
# exemples sont plus forts que ceux du monde de référence, pour que les effets se lisent en une période.
# Scénarios validés par JF le 2026-11-27 (ordre de DM-S4 corrigé avec son accord) ; la marque de validation suit
# le code et ses mutations.

Fonctionnalité: Démographie des habitants d'une station
  Les habitants naissent, grandissent et meurent ; une crise fait baisser les naissances, qui se rattrapent
  ensuite en partie.

  Contexte:
    Étant donné des lignes de marché ayant ces données communes
      | stock initial | consommation de référence | prix de référence | sensibilité de la consommation | couverture |
      | 0             | 60000                     | 15000             | 0                              | 4          |
    Et une organisation d'essai au pouvoir dans la station
    Et ces consommations de ses catégories pour 1000 habitants et par période
      | catégorie    | textile | sucre |
      | travailleurs | 1000    | 1000  |
    Et des poids égaux pour le textile et le sucre

  Règle: Les habitants se renouvellent (DM-S1)
    # Validée par JF le 2026-11-27

    Contexte:
      Étant donné ces paramètres de départ
        | catégorie    | rang | seuil de troubles | seuil de départ | rythme | contagion |
        | travailleurs | 1    | 150               | 300             | 0      | 0         |

    @simplification
    Exemple: Une période de naissances, de morts et de passages à l'âge adulte
      Étant donné ces paramètres de démographie
        | catégorie    | naissances | morts | années d'enfance | consommation d'un enfant | seuil de crise | part rattrapable | rattrapage |
        | travailleurs | 520        | 104   | 10               | 500                      | 150            | 500              | 100        |
      Et une ligne de textile au prix de 15000, de sensibilité de prix 100, qui produit 45000 par période
      Et une ligne de sucre au prix de 15000, de sensibilité de prix 300, qui produit 45000 par période
      Et une cohorte de 36000 travailleurs dans la station
      Et 8000 enfants parmi les travailleurs
      Quand le temps du monde avance de 1 périodes
      Alors l'effectif des travailleurs est 35944
      Et le nombre d'enfants des travailleurs est 8328

    @simplification
    Exemple: Avec les taux du monde de référence, la population reste presque stable un an
      Étant donné ces paramètres de démographie
        | catégorie    | naissances | morts | années d'enfance | consommation d'un enfant | seuil de crise | part rattrapable | rattrapage |
        | travailleurs | 15         | 12    | 18               | 500                      | 150            | 500              | 10         |
      Et une ligne de textile au prix de 15000, de sensibilité de prix 100, qui produit 45000 par période
      Et une ligne de sucre au prix de 15000, de sensibilité de prix 300, qui produit 45000 par période
      Et une cohorte de 36000 travailleurs dans la station
      Et 8000 enfants parmi les travailleurs
      Quand le temps du monde avance de 52 périodes
      Alors l'effectif des travailleurs est 36012
      Et le nombre d'enfants des travailleurs est 8001

    Exemple: Un taux de mort impossible est refusé
      Quand ces paramètres de démographie sont déclarés
        | catégorie    | naissances | morts | années d'enfance | consommation d'un enfant | seuil de crise | part rattrapable | rattrapage |
        | travailleurs | 15         | 1001  | 18               | 500                      | 150            | 500              | 10         |
      Alors la déclaration est refusée avec le motif "population_bad_demography"

  Règle: Les enfants consomment et suivent les adultes qui partent (DM-S2)
    # Validée par JF le 2026-11-27

    @simplification
    Exemple: Un enfant compte pour sa part dans la consommation
      Étant donné ces paramètres de départ
        | catégorie    | rang | seuil de troubles | seuil de départ | rythme | contagion |
        | travailleurs | 1    | 150               | 300             | 30     | 0         |
      Et ces paramètres de démographie
        | catégorie    | naissances | morts | années d'enfance | consommation d'un enfant | seuil de crise | part rattrapable | rattrapage |
        | travailleurs | 0          | 0     | 1000             | 500                      | 150            | 0                | 0          |
      Et une ligne de textile au prix de 15000, de sensibilité de prix 100, qui produit 44000 par période
      Et une ligne de sucre au prix de 15000, de sensibilité de prix 300, qui produit 44000 par période
      Et une cohorte de 40000 travailleurs dans la station
      Et 8000 enfants parmi les travailleurs
      Quand le temps du monde avance de 1 périodes
      Alors la consommation de référence du textile à cette échéance est 44000

    @simplification
    Exemple: Les enfants partent dans la même proportion que les adultes
      Étant donné ces paramètres de départ
        | catégorie    | rang | seuil de troubles | seuil de départ | rythme | contagion |
        | travailleurs | 1    | 150               | 300             | 30     | 0         |
      Et ces paramètres de démographie
        | catégorie    | naissances | morts | années d'enfance | consommation d'un enfant | seuil de crise | part rattrapable | rattrapage |
        | travailleurs | 0          | 0     | 1000             | 500                      | 150            | 0                | 0          |
      Et une ligne de textile au prix de 15000, de sensibilité de prix 100, qui produit 26400 par période
      Et une ligne de sucre au prix de 15000, de sensibilité de prix 300, qui produit 26400 par période
      Et une cohorte de 40000 travailleurs dans la station
      Et 8000 enfants parmi les travailleurs
      Quand le temps du monde avance de 1 périodes
      Alors l'effectif des travailleurs est 39829
      Et le nombre d'enfants des travailleurs est 7966

    Exemple: Des enfants sans démographie sont refusés
      Étant donné une ligne de textile au prix de 15000, de sensibilité de prix 100, qui produit 40000 par période
      Et une ligne de sucre au prix de 15000, de sensibilité de prix 300, qui produit 40000 par période
      Et une cohorte de 40000 travailleurs dans la station
      Quand 8000 enfants sont déclarés parmi les travailleurs
      Alors la déclaration est refusée avec le motif "population_missing_demography"

  Règle: Une crise fait baisser les naissances (DM-S3)
    # Validée par JF le 2026-11-27

    Contexte:
      Étant donné ces paramètres de départ
        | catégorie    | rang | seuil de troubles | seuil de départ | rythme | contagion |
        | travailleurs | 1    | 150               | 300             | 0      | 0         |
      Et ces paramètres de démographie
        | catégorie    | naissances | morts | années d'enfance | consommation d'un enfant | seuil de crise | part rattrapable | rattrapage |
        | travailleurs | 520        | 104   | 10               | 500                      | 150            | 500              | 100        |

    @simplification
    Exemple: Sous le seuil de crise, les naissances sont normales
      Étant donné une ligne de textile au prix de 15000, de sensibilité de prix 100, qui produit 36000 par période
      Et une ligne de sucre au prix de 15000, de sensibilité de prix 300, qui produit 36000 par période
      Et une cohorte de 36000 travailleurs dans la station
      Et 8000 enfants parmi les travailleurs
      Quand le temps du monde avance de 1 périodes
      Alors les naissances des travailleurs à cette période sont 358

    @simplification
    Exemple: Au-delà du seuil, les naissances baissent avec la privation
      Étant donné une ligne de textile au prix de 15000, de sensibilité de prix 100, qui produit 24000 par période
      Et une ligne de sucre au prix de 15000, de sensibilité de prix 300, qui produit 24000 par période
      Et une cohorte de 36000 travailleurs dans la station
      Et 8000 enfants parmi les travailleurs
      Quand le temps du monde avance de 1 périodes
      Alors les naissances des travailleurs à cette période sont 253

  Règle: Les naissances manquées se rattrapent en partie après la crise (DM-S4)
    # Validée par JF le 2026-11-27

    Contexte:
      Étant donné ces paramètres de départ
        | catégorie    | rang | seuil de troubles | seuil de départ | rythme | contagion |
        | travailleurs | 1    | 150               | 300             | 0      | 0         |
      Et une ligne de textile au prix de 15000, de sensibilité de prix 100, qui produit 24000 par période
      Et une ligne de sucre au prix de 15000, de sensibilité de prix 300, qui produit 24000 par période

    @simplification
    Exemple: La crise finie, les naissances dépassent la normale
      Étant donné ces paramètres de démographie
        | catégorie    | naissances | morts | années d'enfance | consommation d'un enfant | seuil de crise | part rattrapable | rattrapage |
        | travailleurs | 520        | 104   | 10               | 500                      | 150            | 500              | 100        |
      Et une cohorte de 36000 travailleurs dans la station
      Et 8000 enfants parmi les travailleurs
      Et le temps du monde avancé de 4 périodes
      Et le départ du monde de 20000 travailleurs
      Quand le temps du monde avance de 1 périodes
      Alors les naissances des travailleurs à cette période sont 166

    @simplification
    Exemple: Sans part rattrapable, les naissances reviennent seulement à la normale
      Étant donné ces paramètres de démographie
        | catégorie    | naissances | morts | années d'enfance | consommation d'un enfant | seuil de crise | part rattrapable | rattrapage |
        | travailleurs | 520        | 104   | 10               | 500                      | 150            | 0                | 100        |
      Et une cohorte de 36000 travailleurs dans la station
      Et 8000 enfants parmi les travailleurs
      Et le temps du monde avancé de 4 périodes
      Et le départ du monde de 20000 travailleurs
      Quand le temps du monde avance de 1 périodes
      Alors les naissances des travailleurs à cette période sont 157
