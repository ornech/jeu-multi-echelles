@economic @proposed
Feature: Boucle économique minimale d'une entreprise agricole

  Scenario: Produire après approvisionnement
    Given une organisation agricole avec un besoin accessible
    And les intrants et la caisse nécessaires sont disponibles
    When la règle de décision de son acteur décide l'approvisionnement
    And le cycle de production est accepté
    Then les intrants sont réservés une seule fois
    And la production ajoute la quantité déclarée au stock

  Scenario: Refuser un cycle sans intrant
    Given une organisation agricole sans un intrant nécessaire
    When sa règle de décision décide de produire
    Then la décision est refusée
    And aucun stock ni aucune caisse ne change

  Scenario: Protéger la réserve
    Given une organisation agricole avec une réserve minimale
    When une vente ferait passer le stock sous cette réserve
    Then la vente est refusée
    And la réserve reste intacte

  Scenario: Une publication ne déclenche pas seule un transport
    Given une entreprise agricole a publié un surplus
    When aucun acteur n'a connu ni accepté l'opportunité
    Then aucun contrat ni aucune livraison n'est produit

  Scenario: Une livraison conforme rémunère le transporteur
    Given un contrat accepté avec une rémunération fixe
    And la cargaison conforme est livrée à la destination
    When la livraison est validée
    Then le stock de destination reçoit la quantité du contrat
    And le compte du transporteur reçoit le paiement fixe

  Scenario: Une politique non optimale reste une décision valide
    Given une organisation agricole connaît une vente plus avantageuse
    When sa politique choisit une vente moins avantageuse mais faisable
    Then la vente choisie est exécutée
    And aucune optimisation de remplacement n'est appliquée
