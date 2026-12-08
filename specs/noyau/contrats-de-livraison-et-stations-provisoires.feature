# Scénarios proposés ; à déplacer dans crates/kernel/tests/features/ après validation.

@simplification @proposed
Feature: Contrats de livraison et stations provisoires

  Scenario: Une station sans plan reçoit le plan provisoire
    Given une station sans plan déclaré
    When le détail de la station est demandé
    Then le plan contient une salle de contrôle de police
    And la salle de contrôle ouvre sur une rue
    And la rue mène à une boutique logistique

  Scenario: Une station avec plan conserve son plan déclaré
    Given une station avec un plan déclaré
    When le détail de la station est demandé
    Then le plan provisoire n'est pas utilisé

  Scenario: La boutique montre les contrats locaux
    Given un personnage dans la boutique logistique de la station A
    And un contrat local de A vers B
    And un contrat local de B vers A
    When le personnage consulte les contrats
    Then le contrat de A vers B est visible
    And le contrat de B vers A n'est pas visible

  Scenario: Un contrat accepté réserve un caisson
    Given un contrat local pour un bien et une quantité
    And un vaisseau amarré dispose d'un caisson libre
    When le personnage accepte le contrat
    Then le contrat est associé au personnage, au vaisseau et au caisson
    And le caisson ne peut pas être associé à un autre contrat

  Scenario: Des papiers réguliers ne déclenchent pas automatiquement une inspection
    Given un contrat et un manifeste cohérents
    When le personnage présente les papiers à l'arrivée
    Then le contrôle documentaire est accepté
    And aucune inspection physique n'est produite automatiquement

  Scenario: Des papiers irréguliers imposent une inspection
    Given un contrat et un manifeste incohérents
    When le personnage présente les papiers à l'arrivée
    Then la livraison n'est pas encore acceptée
    And une inspection physique est obligatoire

  Scenario: Une quantité dans la tolérance est conforme
    Given un bien dont la tolérance vaut 2 unités
    And une quantité déclarée de 100 unités
    And une quantité inspectée de 102 unités
    When l'inspection physique est terminée
    Then la quantité est conforme

  Scenario: Une quantité hors tolérance est non conforme
    Given un bien dont la tolérance vaut 2 unités
    And une quantité déclarée de 100 unités
    And une quantité inspectée de 103 unités
    When l'inspection physique est terminée
    Then la quantité est physiquement non conforme

  Scenario: Un bien différent est une infraction juridique
    Given un bien déclaré A
    And un bien inspecté B
    When l'inspection physique est terminée
    Then une infraction juridique est constatée

  Scenario: Une cargaison non conforme saisie devient la propriété de la station
    Given une inspection physique a établi une non-conformité
    When la police saisit la cargaison
    Then le contrat échoue
    And la station devient propriétaire du contenu
    And aucun paiement n'est versé au personnage

  Scenario: Une livraison conforme paie le personnage
    Given un contrat accepté
    And des papiers réguliers
    And une inspection éventuelle conforme
    When le caisson est livré à la station destinataire
    Then le contrat est terminé
    And le compte personnel du personnage reçoit le paiement fixe
    And le contenu rejoint le stock de la station destinataire

  Scenario: Un échec ne paie pas
    Given un contrat accepté
    When la livraison est refusée ou le contrat échoue
    Then le compte personnel du personnage ne reçoit aucun paiement
    And aucun transfert de contenu vers le stock destinataire n'est produit
