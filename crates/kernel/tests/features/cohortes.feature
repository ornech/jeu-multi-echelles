# language: fr
# Conventions : docs/decisions/2026-11-22-workflow-gherkin.md, section 9. Origine : specs/noyau/cohortes.md
# (validée par JF le 2026-11-27). Source de la forme de calcul : aucune ; sourçage écarté par JF le 2026-11-27 (DÉCISION DE CONCEPTION).
# Effectifs, quantités, prix et durées des exemples : CHOIX FICTIF. Une période dure une semaine du monde.
# Scénarios validés par JF le 2026-11-27 ; la marque de validation suit le code et ses mutations.

Fonctionnalité: Consommation d'un marché selon la population
  Les cohortes d'une station fixent la consommation de référence de son marché ; leurs effectifs ne changent que
  par des mouvements enregistrés.

  Contexte:
    Étant donné des lignes de marché ayant ces données communes
      | stock initial | consommation de référence | prix de référence | sensibilité de la consommation | couverture |
      | 228000        | 60000                     | 15000             | 500                            | 4          |
    Et une organisation d'essai au pouvoir dans la station
    Et ces consommations de ses catégories pour 1000 habitants et par période
      | catégorie    | textile | sucre |
      | travailleurs | 1000    | 1500  |
      | cadres       | 1700    | 1700  |
    Et une ligne de textile au prix de 15000, de sensibilité de prix 100, qui produit 57000 par période
    Et une ligne de sucre au prix de 15000, de sensibilité de prix 300, qui produit 57000 par période

  Règle: La population qui consomme un bien fixe sa consommation de référence (CH-S1)
    # Validée par JF le 2026-11-27

    @simplification
    Exemple: La somme des cohortes remplace la valeur de la ligne
      Étant donné une cohorte de 40000 travailleurs dans la station
      Et une cohorte de 10000 cadres dans la station
      Quand le temps du monde avance de 1 périodes
      Alors la consommation de référence du textile à cette échéance est 57000

    @simplification
    Exemple: Sans cohorte, la ligne garde sa valeur
      Quand le temps du monde avance de 1 périodes
      Alors la consommation de référence du textile à cette échéance est 60000

    @simplification
    Exemple: Une station vidée de ses habitants ne consomme plus
      Étant donné une cohorte de 0 travailleurs dans la station
      Quand le temps du monde avance de 1 périodes
      Alors la consommation de référence du textile à cette échéance est 0

    @simplification
    Exemple: Un seul arrondi, sur la somme
      Étant donné une cohorte de 1 travailleurs dans la station
      Et une cohorte de 1 cadres dans la station
      Quand le temps du monde avance de 1 périodes
      Alors la consommation de référence du sucre à cette échéance est 3

    Exemple: Une seconde cohorte de la même catégorie est refusée
      Étant donné une cohorte de 40000 travailleurs dans la station
      Quand une autre cohorte de 100 travailleurs est déclarée dans la station
      Alors la déclaration est refusée avec le motif "cohort_exists"

  Règle: La population ne change que par un mouvement enregistré (CH-S2)
    # Validée par JF le 2026-11-27

    @simplification
    Exemple: Une arrivée compte à l'échéance suivante
      Étant donné une cohorte de 40000 travailleurs dans la station
      Et une cohorte de 10000 cadres dans la station
      Et l'arrivée de 1000 travailleurs
      Quand le temps du monde avance de 1 périodes
      Alors la consommation de référence du textile à cette échéance est 58000

    @simplification
    Exemple: Un déplacement conserve le total
      Étant donné une cohorte de 40000 travailleurs dans la station
      Et une cohorte de 10000 cadres dans la station
      Quand 5000 travailleurs deviennent des cadres
      Alors l'effectif des travailleurs est 35000
      Et l'effectif des cadres est 15000

    Exemple: On ne peut pas partir plus nombreux qu'on n'est
      Étant donné une cohorte de 40000 travailleurs dans la station
      Quand 40001 travailleurs quittent le monde
      Alors le mouvement de population est refusé avec le motif "cohort_insufficient_headcount"
      Et l'effectif des travailleurs est 40000

  Règle: Une station ne compte que les catégories de l'organisation au pouvoir (CH-S3)
    # Validée par JF le 2026-11-27

    Exemple: Une catégorie de l'organisation au pouvoir est admise
      Quand une cohorte de 100 travailleurs est déclarée dans la station
      Alors l'effectif des travailleurs est 100

    Exemple: Une catégorie d'une autre organisation est refusée
      Étant donné une autre organisation qui définit des mineurs
      Quand une cohorte de 100 mineurs est déclarée dans la station
      Alors la déclaration est refusée avec le motif "cohort_foreign_category"

  Règle: Une station peuplée a une ligne pour chaque bien consommé (CH-S4)
    # Validée par JF le 2026-11-27

    Exemple: Une cohorte dont chaque bien a une ligne est admise
      Quand une cohorte de 100 cadres est déclarée dans la station
      Alors l'effectif des cadres est 100

    Exemple: Une cohorte dont un bien n'a pas de ligne est refusée
      Étant donné des foreurs de l'organisation qui consomment un bien sans ligne
      Quand une cohorte de 100 foreurs est déclarée dans la station
      Alors la déclaration est refusée avec le motif "cohort_missing_line"
