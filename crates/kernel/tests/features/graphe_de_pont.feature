# language: fr
# Conventions : docs/decisions/2026-11-22-workflow-gherkin.md, section 9. Origine : specs/noyau/graphe-de-pont.md et
# docs/decisions/2026-12-13-plan-de-pont-source-unique-client.md (DÉCISION DE CONCEPTION). Distances en millimètres,
# calculées hors du noyau. Les critères PG-T04 à PG-T06 (commande de génération) et PG-T08, PG-T09 (client) relèvent de
# tests de l'outil et du client, pas de ce fichier. Scénarios écrits par Claude sur délégation de JF du 2026-12-13 ; la
# marque de validation de JF reste à poser.

Fonctionnalité: Graphe de pont
  Le noyau ne connaît de l'intérieur d'un vaisseau que les pièces, leurs portes et le coût de marche de chaque porte.

  Contexte:
    Étant donné une classe de vaisseau dont le graphe de pont est
      | pièce    | genre    |
      | bridge   | bridge   |
      | corridor | corridor |
      | quarters | quarters |
      | common   | common   |
    Et ces portes du graphe
      | entre             | coût (mm) |
      | bridge,corridor   | 3000      |
      | corridor,quarters | 4000      |
      | corridor,common   | 5000      |
      | quarters,common   | 9000      |

  Règle: Le trajet se mesure en additionnant les coûts des portes franchies
    Exemple: Le plus court chemin additionne les coûts
      Quand la route de "bridge" à "common" est calculée
      Alors sa longueur est de 8000 millimètres

    Exemple: Deux chemins de même longueur donnent cette longueur
      Étant donné que la porte "quarters,common" coûte 1000 millimètres
      Quand la route de "corridor" à "common" est calculée
      Alors sa longueur est de 5000 millimètres

    Exemple: Un genre fermé n'est ni entré ni traversé
      Quand la route de "bridge" à "common" est calculée en fermant le genre "corridor"
      Alors aucune route n'existe

    Exemple: Une porte coûte autant dans les deux sens
      Quand la route de "corridor" à "bridge" est calculée
      Alors sa longueur est de 3000 millimètres

  @wip
  Règle: Une pièce de système sans système à bord est retirée avec ses portes
    Exemple: La pièce de catégorie absente disparaît du graphe de la vue
      Étant donné que "common" est une pièce de la catégorie "galley_systems"
      Et que le vaisseau n'a aucun système de la catégorie "galley_systems"
      Quand la vue du vaisseau est demandée
      Alors le graphe de la vue ne contient pas "common"
      Et aucune porte du graphe de la vue n'y mène

  @wip
  Règle: Les messages ne portent aucune géométrie
    Exemple: Le message du vaisseau porte la classe et pas le dessin
      Quand le message "vessel" du vaisseau est sérialisé
      Alors il contient l'identifiant de la classe
      Et il ne contient ni clé "rect", ni clé "hull", ni porte

    Exemple: Le message de bord porte la classe et pas le dessin
      Quand le message "aboard" du personnage est sérialisé
      Alors il contient l'identifiant de la classe
      Et il ne contient ni clé "rect", ni clé "hull", ni porte

  @wip
  Règle: Le graphe du Polo généré depuis sa scène égale celui des anciens rectangles
    # Test de non-régression transitoire (PG-T07), supprimé après la migration.
    Exemple: Les coûts du Polo sont inchangés
      Étant donné les coûts de porte du Polo calculés depuis les rectangles de l'ancien plan
      Quand le graphe du Polo est lu dans sa fiche de classe
      Alors chaque coût de porte égale celui de l'ancien plan
