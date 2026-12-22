# language: fr
# Validée par JF le 2026-12-11 ; exécutée par crates/world/tests/acceptance.rs (monde de départ).
# Origine : specs/noyau/reception-et-paiement.md

@validated
Fonctionnalité: Réception automatique et paiement

  Règle: Décharger chez le destinataire suffit à livrer

    Scénario: Livraison complète par déchargement
      Étant donné un contrat accepté dont le conteneur est à bord, à la station destinataire
      Quand le conteneur est déchargé
      Alors le contrat est clôturé
      Et le paiement plein, frais de trajet et part d'équipage déduits, est versé une seule fois au compte personnel

    Scénario: Déchargement hors de la destination
      Étant donné un contrat accepté dont le conteneur est à bord, à une autre station
      Quand le conteneur est déchargé
      Alors le contrat reste actif
      Et aucun paiement n'est versé

  Règle: Une livraison partielle se paie proportionnellement

    Scénario: Marchandise perdue en manutention
      Étant donné un contrat accepté dont le conteneur a perdu une partie de son contenu
      Quand le conteneur est déchargé à la station destinataire
      Alors le contrat reste actif
      Et aucun paiement n'est versé
      Quand le joueur déclare la livraison partielle définitive
      Alors le contrat est clôturé
      Et le paiement, frais de trajet et part d'équipage déduits, est proportionnel à la quantité reçue

  Règle: Un contrat ne se paie qu'une fois

    Scénario: Seconde clôture
      Étant donné un contrat clôturé par réception
      Quand le joueur déclare la livraison partielle définitive
      Alors l'intention est refusée
      Et le compte personnel est inchangé
