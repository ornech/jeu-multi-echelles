# language: fr
# Conventions : docs/decisions/2026-11-22-workflow-gherkin.md, section 9. Origine : specs/regles/prix-de-station.md,
# specs/regles/consommation-selon-le-prix.md et specs/noyau/marche-de-station.md (validées par JF le 2026-11-27).
# Source des deux règles : aucune ; sourçage écarté par JF le 2026-11-27 (DÉCISION DE CONCEPTION).
# Quantités, prix, sensibilités et durées des exemples : CHOIX FICTIF. Les résultats viennent de la forme de calcul.
# Une période dure une semaine du monde. Prix en millièmes de crédit. JF ajoute la marque de validation après relecture.

Fonctionnalité: Prix et consommation d'un marché de station
  Le prix d'un bien suit l'écart entre le stock et la réserve voulue, et la consommation recule quand le prix monte.

  Contexte:
    Étant donné des lignes de marché ayant ces données communes
      | stock initial | consommation de référence | prix de référence | sensibilité de la consommation | couverture |
      | 228000        | 57000                     | 15000             | 500                            | 4          |

  @wip
  Règle: Une coupure d'approvisionnement fait monter le prix (MP-S1)

    @simplification
    Exemple: Sans coupure, ni le prix ni le stock ne bougent
      Étant donné une ligne de textile au prix de 15000, de sensibilité de prix 100, qui produit 57000 par période
      Quand le temps du monde avance de 52 périodes
      Alors le prix affiché du textile est 15000
      Et le stock de textile est 228000

    @simplification
    Exemple: Avec une production réduite de moitié, le prix monte
      Étant donné une ligne de textile au prix de 15000, de sensibilité de prix 100, qui produit 28500 par période
      Quand le temps du monde avance de 4 périodes
      Alors le prix affiché du textile est 16120

  @wip
  Règle: Le prix revient quand l'approvisionnement revient (MP-S2)

    @simplification
    Exemple: Tant que la coupure dure, le prix reste élevé
      Étant donné une ligne de textile au prix de 15000, de sensibilité de prix 100, qui produit 28500 par période
      Quand le temps du monde avance de 52 périodes
      Alors le prix affiché du textile est 30150

    @simplification
    Exemple: Après le rétablissement, le prix retrouve le prix de référence
      Étant donné une ligne de textile au prix de 15000, de sensibilité de prix 100, qui produit 28500 par période
      Et la production de textile rétablie à 57000 après 52 périodes
      Quand le temps du monde avance de 572 périodes
      Alors le prix affiché du textile est 15000

  @wip
  Règle: À manque égal, le bien le plus sensible renchérit plus vite (MP-S3)

    @simplification
    Exemple: Le sucre monte plus vite que le textile
      Étant donné une ligne de textile au prix de 15000, de sensibilité de prix 100, qui produit 28500 par période
      Et une ligne de sucre au prix de 15000, de sensibilité de prix 300, qui produit 28500 par période
      Quand le temps du monde avance de 4 périodes
      Alors le prix affiché du textile est 16120
      Et le prix affiché du sucre est 18323

    @simplification
    Exemple: Sans manque, la sensibilité ne change rien
      Étant donné une ligne de textile au prix de 15000, de sensibilité de prix 100, qui produit 57000 par période
      Et une ligne de sucre au prix de 15000, de sensibilité de prix 300, qui produit 57000 par période
      Quand le temps du monde avance de 4 périodes
      Alors le prix affiché du textile est 15000
      Et le prix affiché du sucre est 15000

  @wip
  Règle: La consommation recule quand le prix monte (MP-S4)

    @simplification
    Exemple: Un prix supérieur de 10 pour cent réduit la demande de 5 pour cent
      Étant donné une ligne de textile au prix de 16500, de sensibilité de prix 100, qui produit 57000 par période
      Quand le temps du monde avance de 1 période
      Alors la demande de textile de la période est 54150

    @simplification
    Exemple: Au triple du prix de référence, plus rien n'est demandé
      Étant donné une ligne de textile au prix de 45000, de sensibilité de prix 100, qui produit 57000 par période
      Quand le temps du monde avance de 1 période
      Alors la demande de textile de la période est 0
