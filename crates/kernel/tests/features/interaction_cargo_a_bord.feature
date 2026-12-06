# language: fr
@wip
Fonctionnalité: Interaction cargo depuis la soute
  Les deux caissons installés du Polo permettent un transfert instantané à quai,
  directement ou sur ordre du joueur.

  Règle: Le joueur transfère les marchandises à quai
    Exemple: charger un caisson vide depuis une ligne de marché
      Étant donné un joueur à bord d'un vaisseau amarré avec un caisson vide
      Et une ligne de marché fournissant le bien demandé
      Quand le joueur ordonne le chargement d'une quantité entière
      Alors un fait de chargement est produit par l'intention
      Et le stock de la station diminue de cette quantité
      Et le caisson contient ce bien dans cette quantité

    Exemple: décharger le contenu d'un caisson dans la station
      Étant donné un joueur à bord d'un vaisseau amarré avec un caisson plein
      Quand le joueur ordonne le déchargement de son contenu
      Alors un fait de déchargement est produit par l'intention
      Et le caisson devient vide
      Et le stock de la station augmente de cette quantité

    Exemple: décharger une partie du contenu d'un caisson
      Étant donné un joueur à bord d'un vaisseau amarré avec un caisson plein
      Quand le joueur ordonne le déchargement d'une partie de son contenu
      Alors un fait de déchargement est produit par l'intention
      Et la quantité restante demeure dans le caisson
      Et le stock de la station augmente de la quantité déchargée

    Exemple: déléguer le chargement à un membre d'équipage
      Étant donné un joueur à bord d'un vaisseau amarré avec un caisson vide
      Et un membre d'équipage choisi comme exécutant
      Quand le joueur ordonne le chargement d'une quantité entière
      Alors l'intention porte le joueur comme ordonnateur
      Et le fait porte le membre d'équipage comme exécutant

    Exemple: refuser le chargement d'un vaisseau non amarré
      Étant donné un joueur à bord d'un vaisseau en vol avec un caisson vide
      Quand le joueur ordonne le chargement d'une quantité entière
      Alors l'intention est refusée avec le motif "cargo_not_docked"
      Et aucun fait de chargement n'est produit

    Exemple: refuser une quantité supérieure au stock
      Étant donné un joueur à bord d'un vaisseau amarré avec un caisson vide
      Et une ligne de marché dont le stock est insuffisant
      Quand le joueur ordonne le chargement d'une quantité entière
      Alors l'intention est refusée avec le motif "cargo_stock_insufficient"
      Et le stock et le caisson restent inchangés
