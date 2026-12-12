# Scénarios proposés ; à déplacer après validation.

@proposed
Feature: Marquages du tarmac au dock

  Scenario: Le cadre suit la coque
    Given deux vaisseaux de formes différentes à quai
    When la vue du bord dessine le tarmac
    Then chaque cadre entoure sa coque avec la même marge

  Scenario: Position identique d'un dock à l'autre
    Given un vaisseau amarré au dock 1 puis au dock 2
    When la vue du bord dessine le tarmac
    Then le cadre est à la même place relative à la coque

  Scenario: Barre d'arrêt au nez
    Given un vaisseau à quai
    When la vue du bord dessine le tarmac
    Then la barre d'arrêt est sur l'axe, au nez
    And la coque ne la dépasse pas

  Scenario: Zones de service balisées
    Given un vaisseau à quai
    When la vue du bord dessine le tarmac
    Then la zone de manutention est devant la porte de soute
    And la zone de passerelle est devant la porte d'accès
    And la bande interdite est derrière les tuyères

  Scenario: Numéro de dock inconnu
    Given un vaisseau à quai sans numéro de dock connu
    When la vue du bord dessine le tarmac
    Then aucun numéro n'est dessiné

  Scenario: Hors dock
    Given un vaisseau en vol
    When la vue du bord est affichée
    Then aucun marquage de tarmac n'est dessiné
